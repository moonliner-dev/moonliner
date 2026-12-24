import { expect, test } from "bun:test";
import type { Score } from "./index";

/** The same score as the Rust tests read, written against the generated types. */
const score = {
  version: 0,
  title: "Tempo and meter changes",
  length: 17280,
  tempo: [
    { at: 0, bpm: 120 },
    { at: 7680, bpm: 90 },
  ],
  meter: [
    { at: 0, beats: 4, unit: 4 },
    { at: 7680, beats: 6, unit: 8 },
  ],
  sections: [
    { at: 0, name: "intro" },
    { at: 7680, name: "reveal" },
  ],
  tracks: [
    {
      id: "piano",
      instrument: "piano/grand@1",
      gainDb: -3.5,
      pan: -0.25,
      notes: [
        { at: 0, length: 1440, pitch: 57, velocity: 0.5 },
        { at: 0, length: 1440, pitch: 64, velocity: 0.6 },
        { at: 7680, length: 2880, pitch: 69.5, velocity: 0.9 },
      ],
    },
    {
      id: "low-bass",
      instrument: "bass/round-low@1",
      gainDb: 0,
      pan: 0,
      notes: [],
    },
  ],
} satisfies Score;

test("the types describe the scores that Rust accepts", async () => {
  const fixture = new URL("../../../crates/score/tests/fixtures/changes.json", import.meta.url);
  expect(await Bun.file(fixture).json()).toEqual(score);
});
