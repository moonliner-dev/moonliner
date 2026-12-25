import { expect, test } from "bun:test";
import {
  audioTrack,
  bus,
  compressor,
  curve,
  instrument,
  layout,
  limiter,
  lowPass,
  type Pattern,
  reverb,
  song,
  track,
} from "./index.ts";

test("a song can have everything that the format has", async () => {
  const form = layout({ intro: 2, reveal: { bars: 10 / 3, meter: "6/8" } });
  const reveal = form.reveal.start;
  // Notes are plain data. Everything that makes them only saves work.
  const notes: Pattern = {
    length: form.reveal.end,
    notes: [
      {
        at: reveal,
        length: 2880,
        pitch: 69.5,
        velocity: 0.9,
        bend: curve([1920, 0], [2880, 2]),
        gainDb: curve([0, -18], [1440, 0]),
      },
      { at: 0, length: 1440, pitch: 64, velocity: 0.6 },
      { at: 0, length: 1440, pitch: 57, velocity: 0.5 },
    ],
  };
  const score = song({
    title: "A bit of everything",
    tempo: curve([0, 120, "hold"], [reveal, 90]),
    layout: form,
    markers: { logo: reveal },
    recordings: { rain: "sounds/rain.wav" },
    tracks: [
      track("piano", instrument("grand-piano"), notes, {
        gainDb: -3.5,
        pan: -0.25,
        sends: { hall: -12 },
      }),
      track("low-bass", instrument("owner/reese", { wave: "saw", drive: 0.4 }), [], {
        effects: [
          lowPass({ cutoffHz: curve([0, 200, [0.6, 0, 0.9, 0.5]], [reveal, 9000]) }),
          compressor({ sidechain: "piano" }),
        ],
      }),
    ],
    audioTracks: [
      audioTrack("weather", [{ at: 0, length: reveal, recording: "rain", skipSeconds: 1.5 }], {
        output: "hall",
      }),
    ],
    buses: [bus("hall", { effects: [reverb()] })],
    master: { effects: [limiter()], gainDb: -1 },
  });

  // The Rust tests read the same file.
  const fixture = new URL("../../../crates/score/tests/fixtures/song.json", import.meta.url);
  expect(score).toEqual(await Bun.file(fixture).json());
});
