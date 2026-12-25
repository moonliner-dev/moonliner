/**
 * Writing WAV files, in the [format](https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html)
 * for sound with more than 16 bits.
 */

import { type FileHandle, mkdir, open } from "node:fs/promises";
import { dirname } from "node:path";
import { SAMPLE_RATE } from "@moonliner/engine";

/** Samples in a frame. */
const CHANNELS = 2;

/** Bytes before the first sample. */
const HEADER = 80;

/** A WAV file that is written piece by piece, with whole numbers of 24 bits or floats of 32. */
export class WavFile {
  readonly #file: FileHandle;
  readonly #bits: 24 | 32;

  private constructor(file: FileHandle, bits: 24 | 32) {
    this.#file = file;
    this.#bits = bits;
  }

  static async create(path: string, bits: 24 | 32): Promise<WavFile> {
    await mkdir(dirname(path), { recursive: true });
    const file = await open(path, "w");
    // The header says how long the file is, so it is written last.
    await file.write(new Uint8Array(HEADER));
    return new WavFile(file, bits);
  }

  /** Adds samples, for the left and the right speaker in turn. */
  async write(samples: Float32Array): Promise<void> {
    const bytes = Buffer.alloc((samples.length * this.#bits) / 8);
    for (const [i, sample] of samples.entries()) {
      if (this.#bits === 32) bytes.writeFloatLE(sample, i * 4);
      else bytes.writeIntLE(whole(sample), i * 3, 3);
    }
    await this.#file.write(bytes);
  }

  /** Finishes the file, and leaves out what comes after some frames. */
  async end(frames: number): Promise<void> {
    const frameBytes = (CHANNELS * this.#bits) / 8;
    const size = frames * frameBytes;
    const header = Buffer.alloc(HEADER);
    header.write("RIFF", 0);
    header.writeUInt32LE(HEADER - 8 + size, 4);
    header.write("WAVEfmt ", 8);
    header.writeUInt32LE(40, 16);
    header.writeUInt16LE(0xfffe, 20); // The real format is further down.
    header.writeUInt16LE(CHANNELS, 22);
    header.writeUInt32LE(SAMPLE_RATE, 24);
    header.writeUInt32LE(SAMPLE_RATE * frameBytes, 28);
    header.writeUInt16LE(frameBytes, 32);
    header.writeUInt16LE(this.#bits, 34);
    header.writeUInt16LE(22, 36); // How much of the format is still to come.
    header.writeUInt16LE(this.#bits, 38);
    header.writeUInt32LE(0b11, 40); // The left and the right speaker.
    header.writeUInt16LE(this.#bits === 32 ? 3 : 1, 44); // Floats or whole numbers.
    header.write("000000001000800000aa00389b71", 46, "hex");
    header.write("fact", 60);
    header.writeUInt32LE(4, 64);
    header.writeUInt32LE(frames, 68);
    header.write("data", 72);
    header.writeUInt32LE(size, 76);
    await this.#file.write(header, 0, HEADER, 0);
    await this.#file.truncate(HEADER + size);
    await this.#file.close();
  }
}

/** A sample as a whole number of 24 bits. What is over full level is cut off there. */
function whole(sample: number): number {
  const full = 2 ** 23;
  return Math.max(-full, Math.min(full - 1, Math.round(sample * full)));
}
