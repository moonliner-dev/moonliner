/** Notes, and how they are put together. */

import { cutCurve } from "./curve.ts";
import type { Note, Track } from "./generated/score.ts";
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
