import type { Score } from "@moonliner/core";
import * as wasm from "./generated/engine.js";
import type { Descriptions } from "./generated/told.ts";
import { Player } from "./player.ts";

/** Audio that songs can use. It is only in memory once, however many of them do. */
export interface Recording {
  /** How long it is. A second has 48,000 frames. */
  readonly frames: number;
  /** Gives its memory back at once. Otherwise that happens some time after its last use. */
  free(): void;
}

/** An instrument that is made of recordings. */
export interface Instrument {
  /** Gives its memory back at once. Otherwise that happens some time after its last use. */
  free(): void;
}

/** What a score uses that doesn't come with Moonliner. */
export interface Sounds {
  /** The recordings of the score, by their ids. */
  recordings?: Readonly<Record<string, Recording>>;
  instruments?: readonly Instrument[];
}

/** Checks a score by itself, without its sounds, and returns it. The error lists every mistake. */
function readScore(score: unknown): Score {
  withoutPlace(() => wasm.checkScore(JSON.stringify(score) ?? "null"));
  return score as Score;
}

/** Reads a WAV file with one or two channels and any usual sample rate. */
function readWav(file: Uint8Array): Recording {
  return wasm.Recording.readWav(file);
}

/** Takes samples at 48 kHz, for the left and the right speaker in turn. */
function recording(samples: Float32Array): Recording {
  return new wasm.Recording(samples);
}

/** The audio files that the description of an instrument names, which is the text of its JSON file. */
function filesOf(description: string): string[] {
  return wasm.filesOf(description);
}

/** Makes an instrument of its description, and of its files by the names that they have there. */
function instrument(description: string, files: Readonly<Record<string, Recording>>): Instrument {
  return new wasm.Instrument(description, collect(files));
}

/** Gets ready to play a score. The error lists everything that is wrong with it, or missing. */
function open(score: Score, { recordings = {}, instruments = [] }: Sounds = {}): Player {
  const sounds = new wasm.Sounds(collect(recordings));
  for (const instrument of instruments) sounds.add(instrument as wasm.Instrument);
  return new Player(
    withoutPlace(() => new wasm.Player(JSON.stringify(score), sounds)),
    score,
  );
}

/** Describes every instrument and effect that comes with Moonliner, with all of its settings. */
function describeSounds(): Descriptions {
  return JSON.parse(wasm.describeSounds());
}

export const engine = {
  readScore,
  readWav,
  recording,
  filesOf,
  instrument,
  open,
  describeSounds,
};

/** What the engine can do, once it is loaded. */
export type Engine = typeof engine;

function collect(recordings: Readonly<Record<string, Recording>>): wasm.Recordings {
  const collected = new wasm.Recordings();
  for (const [name, recording] of Object.entries(recordings)) {
    collected.add(name, recording as wasm.Recording);
  }
  return collected;
}

/** Takes the place in the JSON out of an error, because nobody ever sees that text. */
function withoutPlace<T>(call: () => T): T {
  try {
    return call();
  } catch (error) {
    if (error instanceof Error)
      error.message = error.message.replace(/ at line \d+ column \d+$/, "");
    throw error;
  }
}
