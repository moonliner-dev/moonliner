import { expect, test } from "bun:test";
import {
  at,
  audioTrack,
  bars,
  beats,
  curve,
  cut,
  fill,
  join,
  layout,
  type Note,
  type Pattern,
  type Placed,
  repeat,
  song,
  stack,
  synth,
  track,
} from "./index.ts";

const form = layout({ intro: 1, drop: 2 });

function note(at: number, pitch: number, more: Partial<Note> = {}): Pattern {
  return { length: beats(4), notes: [{ at, length: beats(1), pitch, velocity: 0.8, ...more }] };
}

/** The notes that end up in the score. */
function played(...patterns: (Pattern | Placed)[]): Note[] {
  const tracks = [track("lead", synth(), patterns)];
  return song({ title: "Test", tempo: 120, layout: form, tracks }).tracks?.[0]?.notes ?? [];
}

/** Where each note starts, in beats, and its pitch. */
function starts(...patterns: (Pattern | Placed)[]) {
  return played(...patterns).map(({ at, pitch }) => [at / beats(1), pitch]);
}

test("patterns play one after the other or together, wherever they are put", () => {
  const [low, high] = [note(0, 40), note(beats(1), 70)];
  expect(starts(at(form.drop.start, join(low, high)))).toEqual([
    [4, 40],
    [9, 70],
  ]);
  // What has no place yet starts with the song.
  const placed = stack(high, at(beats(6), low), low);
  expect(starts(placed)).toEqual([
    [0, 40],
    [1, 70],
    [6, 40],
  ]);
  expect(placed.end).toBe(beats(10));
  expect(starts(repeat(high, 2)).map(([beat]) => beat)).toEqual([1, 5]);
  // The longer one says how long both last.
  const both = stack(low, { length: beats(6), notes: [] });
  expect(join(both, low).notes.map(({ at }) => at / beats(1))).toEqual([0, 6]);
  // What starts where it is cut isn't there any more.
  expect(starts(cut(join(low, low), low.length))).toEqual([[0, 40]]);
});

test("a pattern fills a section up to its end", () => {
  // It lasts three beats, so its last turn is cut off after two, in the middle of a note.
  const pattern = { length: beats(3), notes: note(beats(1.5), 60).notes };
  const { end, notes } = fill(form.drop, pattern);
  expect(notes.map(({ at }) => at / beats(1))).toEqual([5.5, 8.5, 11.5]);
  expect(notes.at(-1)?.length).toBe(beats(0.5));
  expect(end).toBe(form.drop.end);
  expect(() => fill(form.drop, { length: 0, notes: [] })).toThrow("fill: ");
});

test("a note stops at the end of the song, and what moves in it too", () => {
  const rising = curve([0, 0], [beats(2), 12]);
  const long = note(0, 60, { length: beats(2), bend: rising, gainDb: rising });
  const [last] = played(at(form.drop.end - beats(1), long));
  expect(last?.length).toBe(beats(1));
  const half = {
    keys: [
      { at: 0, value: 0 },
      { at: beats(1), value: 6 },
    ],
  };
  expect([last?.bend, last?.gainDb]).toEqual([half, half]);
});

test("times end up on whole ticks", () => {
  const notes = played(note(100.6, 60, { length: 0.2 }), note(300, 60, { length: 99.7 }));
  expect(notes.map(({ at, length }) => [at, length])).toEqual([
    [101, 1],
    [300, 100],
  ]);
});

test("a note that ends where the next one starts still does on whole ticks", () => {
  const [first, second] = played({
    length: 100,
    notes: [...note(10.4, 60, { length: 40.2 }).notes, ...note(50.6, 62).notes],
  });
  expect((first?.at ?? 0) + (first?.length ?? 0)).toBe(second?.at ?? 0);
});

test("nothing that has its place in the song is placed again", () => {
  const placed = at(form.drop.start, note(0, 60));
  // TypeScript refuses all of them, but an agent may not ask it.
  for (const again of [
    // @ts-expect-error It has no length.
    () => fill(form.drop, placed),
    // @ts-expect-error
    () => at(form.drop.start, placed),
    // @ts-expect-error
    () => join(note(0, 60), placed),
    // @ts-expect-error
    () => repeat(placed, 2),
    // @ts-expect-error
    () => cut(placed, 960),
  ]) {
    expect(again).toThrow("the pattern already has its place in the song");
  }
});

test("a place is the closest tick", () => {
  const place = beats(4 / 7); // 548.57
  const [first] = played(at(place, cut(note(0, 60), place)));
  expect([first?.at, first?.length]).toEqual([549, 548]);
});

test("a pattern can be repeated more often than anybody needs", () => {
  expect(repeat(note(0, 60), 1_000_000).notes.length).toBe(1_000_000);
});

test("a note can be a little early at the start of the song", () => {
  expect(starts(note(-119, 60))).toEqual([[0, 60]]);
  // A 32nd note is a pickup, and there is no place for it.
  expect(() => played(note(-120, 60))).toThrow("starts at beat -0.125");
});

test("the last digits of a number don't depend on how it was worked out", () => {
  const [first] = played(note(0, 60, { velocity: 0.1 + 0.2, gainDb: curve([0, 0.1 * 3]) }));
  expect(first?.velocity).toBe(0.3);
  const [third] = played(note(0, 60, { velocity: 1 / 3 }));
  expect(third?.velocity).toBe(0.333333333333);
  expect(first?.gainDb).toEqual({ keys: [{ at: 0, value: 0.3 }] });
});

test("a key is struck only once at a time, by the first pattern in the list", () => {
  const notes = played(note(0, 60, { velocity: 0.3 }), note(0, 60), note(0, 64));
  expect(notes.map(({ pitch, velocity }) => [pitch, velocity])).toEqual([
    [60, 0.3],
    [64, 0.8],
  ]);
});

test("explains a note that isn't in the song", () => {
  expect(() => played(note(form.drop.end, 60))).toThrow(
    "track lead: a note starts at beat 12, but the song is from 0 to 12.",
  );
  expect(() => played(at(-bars(1), note(0, 60)))).toThrow("starts at beat -4");
  expect(() => played(note(Number.NaN, 60))).toThrow("starts at beat NaN");
});

test("clips are in order and on whole ticks", () => {
  const clips = [2, 1].map((bar) => ({ at: bars(bar), length: beats(1), recording: "rain" }));
  expect(audioTrack("rain", clips).clips.map((clip) => clip.at)).toEqual([bars(1), bars(2)]);
  const [clip] = audioTrack("rain", [{ at: 0.4, length: 99.7, recording: "rain" }]).clips;
  expect([clip?.at, clip?.length]).toEqual([0, 100]);
});

test("the time signature only changes where it is another one", () => {
  const mixed = layout({ a: 2, b: 2, c: { bars: 1, meter: "7/8" }, d: 1 }, "3/4");
  expect(song({ title: "Test", tempo: 120, layout: mixed }).meter).toEqual([
    { at: 0, beats: 3, unit: 4 },
    { at: beats(12), beats: 7, unit: 8 },
    { at: beats(15.5), beats: 3, unit: 4 },
  ]);
});
