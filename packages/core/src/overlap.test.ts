import { expect, test } from "bun:test";
import {
  at,
  bars,
  beats,
  curve,
  fill,
  gate,
  humanize,
  layout,
  louder,
  type Note,
  type Pattern,
  type Placed,
  song,
  steps,
  strum,
  swing,
  synth,
  track,
} from "./index.ts";

const form = layout({ intro: 1, drop: 3 });

/** Lines, chords and gaps on many grids. Every note has a pitch of its own, so that it can be found. */
function* patterns(): Generator<Pattern> {
  const grids = [beats(1), beats(1 / 2), beats(1 / 4), beats(1 / 3), beats(1 / 8), beats(4 / 7)];
  for (const grid of grids) {
    for (const rhythm of ["xxxxxxx", "x.xx.x..x", "xx.xxx"]) yield steps(rhythm, "C4", grid);
    for (const share of [1, 0.9, 0.5]) yield gate(steps("xxxx.xxx", "[C3 E3 G3]", grid), share);
  }
}

/** Gives each note a pitch of its own. */
function apart(pattern: Pattern): Pattern {
  return { ...pattern, notes: pattern.notes.map((note, pitch) => ({ ...note, pitch })) };
}

/** Which notes last into which other notes, by pitch. A synth with one voice ties those. */
function overlaps(notes: readonly Note[]): Set<string> {
  const pairs = notes.flatMap((first) => {
    const later = notes.filter(({ at }) => at > first.at && at < first.at + first.length);
    return later.map((second) => `${first.pitch} into ${second.pitch}`);
  });
  return new Set(pairs);
}

const changes: ((pattern: Pattern) => Pattern)[] = [
  (pattern) => pattern,
  (pattern) => swing(pattern, 0.58),
  (pattern) => swing(pattern, 2 / 3, beats(1 / 2)),
  (pattern) => gate(pattern, 0.93),
  (pattern) => strum(pattern, 20),
  (pattern) => strum(pattern, -12.5),
  (pattern) => louder(pattern, curve([0, -1], [pattern.length, 1])),
  ...[1, 2, 3].map((seed) => (pattern: Pattern) => humanize(pattern, { seed, ticks: 25 })),
];

/** The notes as they are in the score, which has to be one that Rust accepts. */
function scored(placed: Placed): Note[] {
  const tracks = [track("lead", synth(), placed)];
  const score = song({ title: "Test", tempo: 120, layout: form, tracks });
  const notes = score.tracks?.[0]?.notes ?? [];
  for (const [i, note] of notes.entries()) {
    const before = notes[i - 1] ?? { at: -1, pitch: 0 };
    expect(before.at < note.at || (before.at === note.at && before.pitch < note.pitch)).toBe(true);
    expect([note.at, note.length].every(Number.isInteger)).toBe(true);
    expect(note.at >= 0 && note.length >= 1 && note.at + note.length <= score.length).toBe(true);
  }
  return notes;
}

test("no function lets a note last into another one that it didn't last into before", () => {
  for (const loose of patterns()) {
    const pattern = apart(loose);
    const { notes } = pattern;
    const allowed = overlaps(notes);
    // Notes that start together can be moved apart.
    for (const { at, pitch } of notes) {
      for (const other of notes) if (other.at === at) allowed.add(`${pitch} into ${other.pitch}`);
    }
    for (const first of changes) {
      for (const second of changes) {
        const played = scored(at(form.drop.start, second(first(pattern))));
        expect(played.length).toBe(notes.length);
        expect([...overlaps(played)].filter((pair) => !allowed.has(pair))).toEqual([]);
      }
    }
  }
});

test("a pattern that fills a section leaves nothing out and no note on top of another", () => {
  for (const pattern of patterns()) {
    const filled = fill(form.drop, pattern);
    const turns = form.drop.length / pattern.length;
    expect(filled.notes.length).toBeGreaterThanOrEqual(Math.floor(turns) * pattern.notes.length);
    expect(filled.notes.length).toBeLessThanOrEqual(Math.ceil(turns) * pattern.notes.length);
    const notes = scored(filled);
    expect(notes.length).toBe(filled.notes.length);
    expect(overlaps(notes.map((note, pitch) => ({ ...note, pitch }))).size).toBe(0);
  }
  expect(fill(form.drop, steps("x".repeat(7), "C4", bars(1) / 7)).notes.length).toBe(21);
});
