import { expect, test } from "bun:test";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { WavFile } from "./wav.ts";

/** Writes samples in two pieces, and returns the bytes of the file. */
async function write(bits: 24 | 32, samples: number[], frames: number) {
  const folder = await mkdtemp(join(tmpdir(), "moonliner-"));
  const path = join(folder, "new/sound.wav");
  const wav = await WavFile.create(path, bits);
  await wav.write(new Float32Array(samples.slice(0, 2)));
  await wav.write(new Float32Array(samples.slice(2)));
  await wav.end(frames);
  const bytes = Buffer.from(await Bun.file(path).bytes());
  await rm(folder, { recursive: true });
  return bytes;
}

test("24 bits hold everything up to full level", async () => {
  const file = await write(24, [0.5, -0.5, 1.5, -1.5, 0.1, 0.1], 2);
  const samples = [0, 1, 2, 3].map((i) => file.readIntLE(80 + i * 3, 3));
  expect(samples).toEqual([2 ** 22, -(2 ** 22), 2 ** 23 - 1, -(2 ** 23)]);
  // The last frame was left out, and the header says how long everything is.
  expect(file.length).toBe(80 + 12);
  expect(file.readUInt32LE(4)).toBe(file.length - 8);
  expect(file.readUInt32LE(76)).toBe(12);
});

test("floats also hold what is louder", async () => {
  const file = await write(32, [0.25, -0.5, 1.5, -2], 2);
  expect([0, 1, 2, 3].map((i) => file.readFloatLE(80 + i * 4))).toEqual([0.25, -0.5, 1.5, -2]);
});
