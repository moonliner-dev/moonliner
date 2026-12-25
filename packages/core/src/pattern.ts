/** Notes, and how they are put together and changed. */

import { cutCurve, valueAt } from "./curve.ts";
import type { Knob, Note, Track } from "./generated/score.ts";
import { LONGEST_SLUR } from "./reader.ts";
import { beats, type Span, tick } from "./time.ts";

/**
 * Notes, and how long they last together. Times count from the start of the pattern. What comes
 * before it, at a time below 0, is a pickup.
 *
 * It is plain data, so that you can write your own functions that make or change one.
 */
export interface Pattern {
  /** In ticks. It can be longer than the notes, which leaves silence at the end. */
  readonly length: number;
  readonly notes: readonly Note[];
}

/**
 * Notes that have their place in the song, from {@link at} or {@link fill}. Times count from the
 * start of the song. It has an end and no length, so that nobody can place it twice, or take its
 * times for those of a pattern.
 */
export interface Placed {
  /** Where the notes end, in ticks. */
  readonly end: number;
  readonly notes: readonly Note[];
}

/** Puts a pattern at a time in ticks, such as `at(form.drop.start + bars(2), fall)`. */
export function at(time: number, pattern: Pattern): Placed {
  return { end: time + lengthOf(pattern, "at"), notes: moved(pattern.notes, time) };
}

/**
 * Repeats a pattern from the start of a section to its end, where notes that still sound are cut
 * off: `fill(form.drop, steps("x...", "G1"))`.
 */
export function fill(span: Span, pattern: Pattern): Placed {
  const length = span.end - span.start;
  const once = lengthOf(pattern, "fill");
  if (!(once > 0)) throw new Error("fill: the pattern has no length.");
  return at(span.start, cut(repeat(pattern, Math.ceil(length / once)), length));
}

/** Plays patterns one after the other. */
export function join(...patterns: readonly Pattern[]): Pattern {
  return joined(patterns, "join");
}

/**
 * Plays patterns at the same time, as if they were one. Those that have their place in the song keep
 * it, and one that has none starts with the song.
 */
export function stack(...patterns: readonly Pattern[]): Pattern;
export function stack(...patterns: readonly (Pattern | Placed)[]): Placed;
export function stack(...patterns: readonly (Pattern | Placed)[]): Pattern | Placed {
  const notes = patterns.flatMap((pattern) => pattern.notes);
  const ends = patterns.map((pattern) => ("end" in pattern ? pattern.end : pattern.length));
  const end = Math.max(0, ...ends);
  return patterns.some((pattern) => "end" in pattern) ? { end, notes } : { length: end, notes };
}

/** Plays a pattern several times in a row. */
export function repeat(pattern: Pattern, times: number): Pattern {
  return joined(
    Array.from({ length: times }, () => pattern),
    "repeat",
  );
}

/** Leaves only the first ticks of a pattern. A note that lasts longer is cut off. */
export function cut(pattern: Pattern, length: number): Pattern {
  lengthOf(pattern, "cut");
  const notes = pattern.notes
    .filter((note) => tick(note.at) < tick(length))
    .map((note) => ({ ...note, length: Math.min(note.length, length - note.at) }));
  return { length, notes };
}

function joined(patterns: readonly Pattern[], caller: string): Pattern {
  const notes: Note[] = [];
  let length = 0;
  for (const pattern of patterns) {
    for (const note of moved(pattern.notes, length)) notes.push(note);
    length += lengthOf(pattern, caller);
  }
  return { length, notes };
}

function moved(notes: readonly Note[], ticks: number): Note[] {
  return notes.map((note) => ({ ...note, at: note.at + ticks }));
}

/** The length of a pattern that has no place yet. TypeScript knows, but Node doesn't look. */
export function lengthOf(pattern: Pattern, caller: string): number {
  if ("end" in pattern) {
    throw new Error(
      `${caller}: the pattern already has its place in the song. Use the one from before at or fill.`,
    );
  }
  return pattern.length;
}

/**
 * Changes every note: `change(line, { velocity: 0.5 })`. A function gets each note and its number,
 * which counts from 0, and returns what is different:
 *
 * ```ts
 * change(strings, (note) => ({ gainDb: curve([0, -14], [note.length, 0]) }))
 * ```
 */
export function change<Line extends Pattern | Placed>(
  line: Line,
  by: Partial<Note> | ((note: Note, index: number) => Partial<Note>),
): Line {
  const notes = line.notes.map((note, index) => {
    return { ...note, ...(typeof by === "function" ? by(note, index) : by) };
  });
  return { ...line, notes };
}

/** Moves notes up by semitones, or down below 0. 12 is an octave. */
export function transpose<Line extends Pattern | Placed>(line: Line, semitones: number): Line {
  return change(line, ({ pitch }) => ({ pitch: pitch + semitones }));
}

/**
 * Plays notes louder, or softer below 0, by adding to the velocities, which stay from 0 to 1.
 *
 * A curve makes a crescendo. It counts from the start of the pattern, or of the song if the pattern
 * already has its place:
 *
 * ```ts
 * louder(roll, curve([0, -0.5], [roll.length, 0]))
 * louder(fill(form.build, roll), curve([form.build.start, -0.5], [form.build.end, 0]))
 * ```
 */
export function louder<Line extends Pattern | Placed>(line: Line, by: Knob): Line {
  return change(line, ({ at, velocity }) => ({
    velocity: Math.min(1, Math.max(0, velocity + valueAt(by, at))),
  }));
}

/**
 * Holds each note for only a share of its length: 0.5 is staccato. Notes that are slurred to the
 * next one stay as they are.
 */
export function gate<Line extends Pattern | Placed>(line: Line, share: number): Line {
  if (!(share > 0 && share <= 1)) {
    throw new Error(`gate: ${share} isn't a share of a note. Write 0.5 to hold half of it.`);
  }
  const starts = sortedStarts(line.notes);
  return change(line, (note) => {
    const next = firstIndex(starts, (start) => start >= tick(note.at + note.length));
    return isSlurred(note, starts[next - 1]) ? {} : { length: note.length * share };
  });
}

/**
 * Makes notes swing. Of every two steps, the first takes this share of the time: 0.5 is straight, and
 * 0.56 a light swing. A step is a sixteenth note, unless you give another length: the swing of jazz is
 * `swing(line, 2 / 3, beats(1 / 2))`.
 */
export function swing<Line extends Pattern | Placed>(
  line: Line,
  share: number,
  step: number = beats(1 / 4),
): Line {
  if (!(share > 0 && share < 1)) {
    throw new Error(`swing: ${share} isn't a share of two steps. Write 0.58, not 58.`);
  }
  const swung = (time: number) => {
    const pair = Math.floor(time / (2 * step));
    const place = time / (2 * step) - pair;
    const later = place < 0.5 ? place * 2 * share : share + (place - 0.5) * 2 * (1 - share);
    return (pair + later) * 2 * step;
  };
  return change(line, ({ at, length }) => ({
    at: swung(at),
    length: swung(at + length) - swung(at),
  }));
}

/**
 * Plays the notes that start together one after the other, from the lowest to the highest, with
 * this many ticks from each to the next. Below 0 it starts with the highest.
 */
export function strum<Line extends Pattern | Placed>(line: Line, ticks: number): Line {
  const chords = Map.groupBy(line.notes, ({ at }) => at);
  return change(line, ({ at, length, pitch }) => {
    const chord = chords.get(at) ?? [];
    const before = chord.filter((note) => (ticks < 0 ? note.pitch > pitch : note.pitch < pitch));
    const wait = Math.min(before.length * Math.abs(ticks), length - 1);
    return { at: at + wait, length: length - wait };
  });
}

/** How far {@link humanize} moves notes. */
export interface Humanize {
  /** Any whole number. The same one always gives the same notes. */
  readonly seed: number;
  /** The furthest that a note moves, earlier or later. Usually 15, which is hardly heard. */
  readonly ticks?: number;
  /** The most that a velocity changes, up or down. Usually 0.06. */
  readonly velocity?: number;
}

/**
 * Plays notes less exactly, as a person would. Most only move a little. A note that ended before
 * another one started still does, and one that was slurred still is.
 */
export function humanize<Line extends Pattern | Placed>(
  line: Line,
  { seed, ticks = 15, velocity = 0.06 }: Humanize,
): Line {
  const random = randomNumbers(seed);
  // The difference of two chances is mostly close to 0.
  const chance = () => random() - random();
  const played = change(line, (note) => ({
    at: note.at + chance() * ticks,
    velocity: Math.min(1, Math.max(0, note.velocity + chance() * velocity)),
  }));
  const starts = sortedStarts(line.notes);
  const firsts = firstStarts(line.notes, played.notes, starts);
  return change(played, (note, i) => {
    const before = line.notes[i] ?? note;
    const end = tick(before.at + before.length);
    const next = firstIndex(starts, (start) => start >= end);
    const slurredTo = starts[next - 1] ?? before.at;
    if (isSlurred(before, slurredTo)) {
      return { length: (firsts[next - 1] ?? 0) + end - slurredTo - note.at };
    }
    return { length: Math.max(1, Math.min(note.length, (firsts[next] ?? Infinity) - note.at)) };
  });
}

/**
 * Whether a note is slurred to the one that starts last before it ends. Other notes that sound with
 * it, such as those of a strummed chord, start soon after it or end long after they started.
 */
function isSlurred({ at, length }: Note, start: number = at): boolean {
  const over = at + length - start;
  return over <= LONGEST_SLUR && over < start - at;
}

/**
 * For each of the sorted starts, where the first note starts now that started there or later. A synth
 * with `mode: "mono"` ties a note to the next one if it lasts longer than this.
 */
function firstStarts(before: readonly Note[], now: readonly Note[], starts: readonly number[]) {
  const firsts = starts.map(() => Infinity);
  for (const [i, { at }] of before.entries()) {
    const place = firstIndex(starts, (start) => start >= tick(at));
    firsts[place] = Math.min(firsts[place] ?? Infinity, now[i]?.at ?? Infinity);
  }
  for (let place = firsts.length - 2; place >= 0; place--) {
    firsts[place] = Math.min(firsts[place] ?? Infinity, firsts[place + 1] ?? Infinity);
  }
  return firsts;
}

/** The ticks at which notes start, in order and each only once. */
function sortedStarts(notes: readonly Note[]): number[] {
  return [...new Set(notes.map((note) => tick(note.at)))].sort((a, b) => a - b);
}

/** The index of the first number that passes, if all after it pass as well. */
function firstIndex(sorted: readonly number[], passes: (value: number) => boolean): number {
  let [low, high] = [0, sorted.length];
  while (low < high) {
    const middle = Math.floor((low + high) / 2);
    if (passes(sorted[middle] ?? Infinity)) high = middle;
    else low = middle + 1;
  }
  return low;
}

/**
 * Numbers from 0 to 1 that look random, and are the same on every computer.
 *
 * This is SplitMix by G. L. Steele, D. Lea and C. H. Flood, [*Fast Splittable Pseudorandom Number
 * Generators*](https://doi.org/10.1145/2660193.2660195), with 32 bits: a counter that goes up by the
 * golden ratio, mixed by the last step of MurmurHash3.
 */
function randomNumbers(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x9e3779b9) | 0;
    let mixed = Math.imul(state ^ (state >>> 16), 0x85ebca6b);
    mixed = Math.imul(mixed ^ (mixed >>> 13), 0xc2b2ae35);
    return ((mixed ^ (mixed >>> 16)) >>> 0) / 2 ** 32;
  };
}

/**
 * The notes of a track as a score wants them: on whole ticks, in order, each key struck only once at
 * a time, and none that lasts longer than the song.
 */
export function finish({ id, notes }: Track, end: number): Note[] {
  const taken = new Set<string>();
  const finished: Note[] = [];
  for (const note of notes) {
    // At the very start, a note can be a little early, such as one that was made to sound human. A
    // 32nd note or more is a pickup that has no place.
    const at = note.at > -beats(1 / 8) ? Math.max(0, tick(note.at)) : note.at;
    if (!(at >= 0 && at < end)) {
      const [beat, last] = [at, end].map((ticks) => Number((ticks / beats(1)).toFixed(3)));
      throw new Error(
        `track ${id}: a note starts at beat ${beat}, but the song is from 0 to ${last}.`,
      );
    }
    const key = `${at} ${note.pitch}`;
    if (taken.has(key)) continue;
    taken.add(key);
    // The end is rounded and not the length, or a note could last a tick into the next one.
    const length = Math.min(Math.max(1, tick(note.at + note.length) - at), end - at);
    finished.push({
      ...note,
      at,
      length,
      ...(note.bend !== undefined && { bend: cutCurve(note.bend, length) }),
      ...(note.gainDb !== undefined && { gainDb: cutCurve(note.gainDb, length) }),
    });
  }
  return finished.sort((a, b) => a.at - b.at || a.pitch - b.pitch);
}
