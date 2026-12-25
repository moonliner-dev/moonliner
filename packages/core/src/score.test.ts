import { expect, test } from "bun:test";
import type { Score } from "./index.ts";

/** The same song as the Rust tests read, written against the generated types. */
const song = {
  version: 1,
  title: "A bit of everything",
  length: 17280,
  tempo: {
    keys: [
      { at: 0, value: 120, ease: "hold" },
      { at: 7680, value: 90 },
    ],
  },
  meter: [
    { at: 0, beats: 4, unit: 4 },
    { at: 7680, beats: 6, unit: 8 },
  ],
  sections: [
    { at: 0, name: "intro" },
    { at: 7680, name: "reveal" },
  ],
  markers: [{ at: 7680, name: "logo" }],
  recordings: [{ id: "rain", file: "sounds/rain.wav" }],
  tracks: [
    {
      id: "piano",
      instrument: { name: "grand-piano" },
      notes: [
        { at: 0, length: 1440, pitch: 57, velocity: 0.5 },
        { at: 0, length: 1440, pitch: 64, velocity: 0.6 },
        {
          at: 7680,
          length: 2880,
          pitch: 69.5,
          velocity: 0.9,
          bend: {
            keys: [
              { at: 1920, value: 0 },
              { at: 2880, value: 2 },
            ],
          },
          gainDb: {
            keys: [
              { at: 0, value: -18 },
              { at: 1440, value: 0 },
            ],
          },
        },
      ],
      channel: { gainDb: -3.5, pan: -0.25, sends: [{ to: "hall", gainDb: -12 }] },
    },
    {
      id: "low-bass",
      instrument: { name: "owner/reese", settings: { wave: "saw", drive: 0.4 } },
      notes: [],
      channel: {
        effects: [
          {
            name: "lowPass",
            settings: {
              cutoffHz: {
                keys: [
                  { at: 0, value: 200, ease: [0.6, 0, 0.9, 0.5] },
                  { at: 7680, value: 9000 },
                ],
              },
            },
          },
          { name: "compressor", sidechain: "piano" },
        ],
      },
    },
  ],
  audioTracks: [
    {
      id: "weather",
      clips: [{ at: 0, length: 7680, recording: "rain", skipSeconds: 1.5 }],
      channel: { output: "hall" },
    },
  ],
  buses: [{ id: "hall", channel: { effects: [{ name: "reverb" }] } }],
  master: { effects: [{ name: "limiter" }], gainDb: -1 },
} satisfies Score;

test("the types describe the scores that Rust accepts", async () => {
  const fixture = new URL("../../../crates/score/tests/fixtures/song.json", import.meta.url);
  expect(await Bun.file(fixture).json()).toEqual(song);
});
