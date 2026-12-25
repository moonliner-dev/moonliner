import { expect, test } from "bun:test";
import {
  arpeggio,
  beats,
  change,
  curve,
  gate,
  humanize,
  louder,
  melody,
  type Pattern,
  repeat,
  stack,
  steps,
  strum,
  swing,
  transpose,
} from "./index.ts";

function starts({ notes }: Pattern): number[] {
  return notes.map(({ at }) => at / beats(1));
}

test("changes every note by a value or by a function", () => {
  const line = melody("C4:4 D4 E4");
  expect(change(line, { velocity: 0.5 }).notes.every(({ velocity }) => velocity === 0.5)).toBe(
    true,
  );
  const rising = change(line, ({ pitch }, i) => ({ pitch: pitch + 12 * i }));
  expect(rising.notes.map(({ pitch }) => pitch)).toEqual([60, 74, 88]);
  expect(rising.length).toBe(line.length);
  expect(transpose(line, -12).notes.map(({ pitch }) => pitch)).toEqual([48, 50, 52]);
});

test("louder keeps accents and stays in range", () => {
  const roll = melody("C4:4@0.8 D4@0.5 E4@0.8 F4@0.5");
  const velocities = (pattern: Pattern) => pattern.notes.map(({ velocity }) => velocity.toFixed(2));
  expect(velocities(louder(roll, 0.3))).toEqual(["1.00", "0.80", "1.00", "0.80"]);
  expect(velocities(louder(roll, -0.6))).toEqual(["0.20", "0.00", "0.20", "0.00"]);
  const crescendo = louder(roll, curve([0, -0.4], [roll.length, 0]));
  expect(velocities(crescendo)).toEqual(["0.40", "0.20", "0.60", "0.40"]);
});

test("a gate shortens notes, but not those that are slurred", () => {
  const { notes } = gate(melody("[C4 E4]:4 (D4 E4) F4"), 0.5);
  const lengths = notes.map(({ length }) => length / beats(1));
  expect([lengths[0], lengths[1], lengths[3], lengths[4]]).toEqual([0.5, 0.5, 0.5, 0.5]);
  expect(lengths[2]).toBeGreaterThan(1);
  // The notes of a pattern can be in any order.
  const mixed = gate(stack(melody("r:2 C4:4"), melody("(D4:4 E4)")), 0.5).notes;
  expect(mixed.map(({ length }) => length > beats(1))).toEqual([false, true, false]);
});

test("an arpeggio finds its chord although it isn't played exactly", () => {
  const harmony = melody("[C4 E4 G4 B4 D5]:4 [D4 F4 A4 C5 E5] [E4 G4 B4 D5 F#5] [C4 E4 G4 B4 D5]");
  const order = "1:16 2 3 5";
  for (const loose of [strum(harmony, 30), humanize(harmony, { seed: 1, ticks: 20 })]) {
    expect(arpeggio(loose, order).notes).toEqual(arpeggio(harmony, order).notes);
  }
});

test("a gate knows a slur from notes that sound together", () => {
  const halves = (line: Pattern) => {
    const short = gate(line, 0.5).notes;
    return line.notes.map(({ length }, i) => (short[i]?.length ?? 0) / length);
  };
  const chord = strum(melody("[C4 E4 G4]:4 [D4 F4 A4]"), 30);
  for (const half of halves(chord)) expect(half).toBeCloseTo(0.5, 2);
  const people = humanize(melody("[C4 E4 G4]:4 [D4 F4 A4]"), { seed: 3 });
  for (const half of halves(people)) expect(half).toBeCloseTo(0.5, 2);
  expect(halves(stack(melody("C3:1"), melody("C5:4 D5 E5 F5")))).toEqual([0.5, 0.5, 0.5, 0.5, 0.5]);
  expect(halves(gate(chord, 1))).toEqual(halves(chord));
  expect(() => gate(chord, 50)).toThrow("gate: 50 isn't a share of a note");
});

test("many notes take no more than a moment", () => {
  const line = repeat(melody("[C4 E4]:16 G4"), 20_000);
  const started = performance.now();
  for (const change of [gate(line, 0.5), strum(line, 20), humanize(line, { seed: 1 })]) {
    expect(change.notes.length).toBe(60_000);
  }
  expect(performance.now() - started).toBeLessThan(3000);
});

test("swing moves every second step", () => {
  const eighths = melody("C4:8 D4 E4 F4");
  // Two thirds is the first and the last of three triplets.
  const jazz = swing(eighths, 2 / 3, beats(1 / 2));
  expect(starts(jazz).map((beat) => Math.round(beat * 3))).toEqual([0, 2, 3, 5]);
  expect(jazz.notes.map(({ length }) => Math.round(length))).toEqual([640, 320, 640, 320]);
  expect(starts(swing(eighths, 0.6))).toEqual(starts(eighths));
  expect(starts(swing(steps("xxxx", "C4"), 0.6))).toEqual([0, 0.3, 0.5, 0.8]);
  // What lies between two steps moves along.
  const thirtySeconds = swing(steps("xxxxx", "C4", beats(1 / 8)), 0.6);
  expect(starts(thirtySeconds).map((beat) => beat.toFixed(2))).toEqual([
    "0.00",
    "0.15",
    "0.30",
    "0.40",
    "0.50",
  ]);
  expect(starts(swing(eighths, 0.5, beats(1 / 2)))).toEqual(starts(eighths));
  expect(() => swing(eighths, 58)).toThrow("swing: 58 isn't a share of two steps");
});

test("a strum goes up or down and ends together", () => {
  const chord = melody("[G4 C4 E4]:4 C4");
  const ends = (pattern: Pattern) => pattern.notes.map(({ at, length }) => at + length);
  for (const [ticks, waits] of [
    [20, [40, 0, 20, 960]],
    [-20, [0, 40, 20, 960]],
  ] as const) {
    const played = strum(chord, ticks);
    expect(played.notes.map(({ at }) => at)).toEqual([...waits]);
    expect(ends(played)).toEqual(ends(chord));
  }
  expect(Math.min(...strum(chord, 2000).notes.map(({ length }) => length))).toBe(1);
});

test("the same seed gives the same notes on every computer", () => {
  const { notes } = humanize(steps("xx", "C4"), { seed: 1 });
  // Written down once, so that no change to the numbers goes unnoticed.
  expect(notes.map(({ at, velocity }) => [at, velocity])).toEqual([
    [7.728071679593995, 0.8069001632509754],
    [233.1864220427815, 0.8370697424095125],
  ]);
});

test("humanize moves notes a little to all sides, and no further than it says", () => {
  const beat = steps("x".repeat(400), "C4");
  const played = humanize(beat, { seed: 5, ticks: 20, velocity: 0.1 });
  const moved = played.notes.map((note, i) => note.at - (beat.notes[i]?.at ?? 0));
  const harder = played.notes.map((note) => note.velocity - 0.8);
  for (const [values, most] of [
    [moved, 20],
    [harder, 0.1],
  ] as const) {
    const average = values.reduce((sum, value) => sum + value, 0) / values.length;
    expect(Math.abs(average)).toBeLessThan(most / 10);
    expect(Math.max(...values.map(Math.abs))).toBeLessThan(most);
    expect(Math.max(...values)).toBeGreaterThan(most / 2);
    expect(Math.min(...values)).toBeLessThan(-most / 2);
  }
  const loudest = humanize(steps("X".repeat(50), "C4"), { seed: 5 }).notes;
  expect(Math.max(...loudest.map(({ velocity }) => velocity))).toBe(1);
  // A slur is still one, and lasts as long into the next note as before.
  const [first, second] = humanize(melody("(C4:4 D4)"), { seed: 4, ticks: 40 }).notes;
  expect((first?.at ?? 0) + (first?.length ?? 0) - (second?.at ?? 0)).toBeCloseTo(30, 6);
  expect(humanize(beat, { seed: 6 })).not.toEqual(humanize(beat, { seed: 5 }));
});
