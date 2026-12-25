import { beforeAll, describe, expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { layout, melody, multisample, song, synth, track } from "@moonliner/core";
import { type Engine, loadEngine } from "./index.ts";

/** What `bun run build` makes, for which Rust needs another target. */
const isBuilt = existsSync(new URL("./generated/engine_bg.wasm", import.meta.url));

/** The song that the tests of `crates/player` render, with its files. */
const fixtures = new URL("../../../crates/player/tests/fixtures/", import.meta.url);
const read = (path: string) => Bun.file(new URL(path, fixtures));

describe.skipIf(!isBuilt)("the engine", () => {
  let engine: Engine;
  beforeAll(async () => {
    engine = await loadEngine();
  });

  async function openFixture() {
    const bell = engine.readWav(await read("packs/owner/bell/c5.wav").bytes());
    const description = await read("packs/owner/bell/instrument.json").text();
    expect(engine.filesOf(description)).toEqual(["c5.wav"]);
    return engine.open(engine.readScore(await read("song.json").json()), {
      recordings: { bell },
      instruments: [engine.instrument(description, { "c5.wav": bell })],
    });
  }

  test("gives the same audio as in Rust", async () => {
    const player = await openFixture();
    let checksum = 0xcbf29ce484222325n;
    while (player.play()) {
      for (const byte of new Uint8Array(player.mix().buffer)) {
        checksum = BigInt.asUintN(64, (checksum ^ BigInt(byte)) * 0x100000001b3n);
      }
    }
    const expected = await read("checksum.txt").text();
    expect(checksum.toString(16).padStart(16, "0")).toBe(expected.trim());
  });

  test("plays from any place, with every track and bus", async () => {
    const player = await openFixture();
    expect(player.sources).toEqual(["pad", "bells", "kick", "hat", "found", "hall"]);
    const whole = player.rest();
    expect(player.heard * 2).toBe(whole.length);
    expect(player.position).toBe(player.length);

    player.seek(50_000);
    const start = player.position;
    expect(player.play()).toBeTrue();
    const mix = player.mix();
    expect(mix).toEqual(whole.slice(start * 2, player.position * 2));
    const pad = player.source("pad");
    expect(pad.length).toBe(mix.length);
    expect(pad.some((sample) => sample !== 0)).toBeTrue();
    // What was given out stays as it was.
    player.play();
    expect(mix).toEqual(whole.slice(start * 2, start * 2 + mix.length));
    expect(() => player.source("nobody")).toThrow("there is no track or bus nobody");
  });

  test("tells what a song sounds like and when everything happens", async () => {
    const player = await openFixture();
    expect(player.times.markers.map(({ name }) => name)).toEqual(["logo"]);
    expect(player.times.sections[1]?.startSeconds).toBe(player.times.bars[1]);
    expect(player.report()).toBeUndefined();
    player.rest();
    expect(player.report()?.tracks.map(({ id }) => id)).toEqual([...player.sources]);
    expect(player.reportText()).toStartWith("Everything that a render goes through: ");
  });

  test("errors say everything that is wrong, and where", () => {
    const form = layout({ a: 1 });
    const tracks = [
      track("lead", synth({ aTable: "saw", filter1CutoffHz: 1e6 }), melody("C4:1")),
      track("piano", multisample("owner/piano"), melody("C4:1")),
    ];
    const score = song({ title: "Test", tempo: 120, layout: form, tracks });
    expect(() => engine.open(score)).toThrow(
      /tracks\[0\] \(lead\)\.instrument\.settings\.filter1CutoffHz: is 1000000.*\n.*tracks\[1\] \(piano\)/,
    );
    expect(() => engine.readScore({ ...score, tempo: 1000 })).toThrow("tempo: is 1000");
    expect(() => engine.readScore({ ...score, tempo: "fast" })).toThrow(/tempo: (?!.* at line)/);
    expect(() => engine.readScore(undefined)).toThrow("the score can't be read");
    expect(() => engine.readWav(new Uint8Array(100))).toThrow("ffmpeg");
    expect(() => engine.instrument('{ "name": 1 }', {})).toThrow("line 1");
  });

  test("describes every sound", () => {
    const { instruments, effects } = engine.describeSounds();
    expect(instruments.map(({ name }) => name)).toContain("synth");
    expect(effects.find(({ name }) => name === "limiter")?.settings[0]?.values.kind).toBe("number");
  });

  test("takes samples from elsewhere", () => {
    const recording = engine.recording(new Float32Array(96_000).fill(0.5));
    expect(recording.frames).toBe(48_000);
    recording.free();
  });
});
