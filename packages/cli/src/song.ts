/** Getting a score out of a song file. */

import { readFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { loadEngine, type Player } from "@moonliner/engine";
import { loadSounds } from "./files.ts";
import { attempt, Mistake } from "./mistake.ts";

/** An option of every command that opens a song. */
export const packs = {
  type: "string",
  value: "folder",
  about: "Where the packs of sounds are, usually packs next to the song",
} as const;

/** Opens the song in a file, ready to play. */
export async function openSong(file: string, packs?: string): Promise<Player> {
  const path = resolve(file);
  const [engine, exported] = await Promise.all([loadEngine(), load(path)]);
  const name = basename(path);
  const score = await attempt(name, () => engine.readScore(exported));
  const folder = dirname(path);
  const sounds = await loadSounds(engine, score, folder, packs ?? join(folder, "packs"));
  return attempt(name, () => engine.open(score, sounds));
}

/** What a song file exports, or what is in the JSON file of a score. */
async function load(path: string): Promise<unknown> {
  const name = basename(path);
  let score: unknown;
  try {
    score = path.endsWith(".json")
      ? JSON.parse(await readFile(path, "utf8"))
      : (await import(pathToFileURL(path).href)).default;
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    throw new Mistake(`${name}${position(path, error)}: ${error.message}`);
  }
  if (score === undefined) {
    throw new Mistake(`${name}: it exports no song. Write \`export default song({ ... })\``);
  }
  return score;
}

/** The line of a file that an error comes from, such as `:12:5`. */
function position(path: string, { stack = "" }: Error): string {
  // Node writes addresses in most errors, and paths in those about the syntax.
  const lines = [pathToFileURL(path).href, path].map((name) => {
    return stack.split(name)[1]?.match(/^(:\d+)+/)?.[0];
  });
  return lines.find((line) => line !== undefined) ?? "";
}
