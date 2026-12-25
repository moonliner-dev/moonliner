import { file } from "#file";
import { type Engine, engine } from "./engine.ts";
import init from "./generated/engine.js";

export type { Engine, Instrument, Recording, Sounds } from "./engine.ts";
export type { Description, Descriptions, Moves, Report, Times } from "./generated/told.ts";
export type { Player } from "./player.ts";

/** Frames in one second. */
export const SAMPLE_RATE = 48_000;

/**
 * Loads the engine. It is the same file in Node, in Bun and in every browser, so that a song is the
 * same audio everywhere, sample for sample.
 *
 * @param from Where the engine is, if it isn't next to this code, or the engine itself. A module that
 *   is compiled already can be sent to a worker, which then starts faster.
 */
export async function loadEngine(from?: URL | Uint8Array | WebAssembly.Module): Promise<Engine> {
  await init({ module_or_path: from ?? (await file()) });
  return engine;
}
