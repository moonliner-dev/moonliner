/** The audio files that a song uses, and the packs that its instruments come from. */

import { readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import type { Score } from "@moonliner/core";
import type { Engine, Recording, Sounds } from "@moonliner/engine";
import { attempt, Mistake } from "./mistake.ts";
import { Progress } from "./terminal.ts";

/** An audio file, the part of the score that needs it, and where its sound goes. */
interface AudioFile {
  path: string;
  place: string;
  name: string;
  recordings: Record<string, Recording>;
}

/** An instrument that is made of recordings, which are still to be loaded. */
interface Pack {
  path: string;
  place: string;
  description: string;
  recordings: Record<string, Recording>;
}

/**
 * Loads everything that a score needs. The instrument `owner/piano` is the folder `owner/piano` in
 * `packs`. It has a file `instrument.json`, and the audio files that this names.
 */
export async function loadSounds(
  engine: Engine,
  score: Score,
  folder: string,
  packs: string,
): Promise<Sounds> {
  const problems: string[] = [];
  async function load<T>(place: string, path: string, call: () => T | Promise<T>) {
    try {
      return await attempt(isAddress(path) ? path : relative("", path), call);
    } catch (error) {
      if (!(error instanceof Mistake)) throw error;
      problems.push(`${place}: ${error.message}`);
      return undefined;
    }
  }

  const recordings: Record<string, Recording> = {};
  const files: AudioFile[] = (score.recordings ?? []).map(({ id, file }, i) => ({
    path: isAddress(file) ? file : resolve(folder, file),
    place: `recordings[${i}] (${id})`,
    name: id,
    recordings,
  }));
  const loaded: Pack[] = [];
  for (const [name, place] of packsOf(score)) {
    const path = resolve(packs, name, "instrument.json");
    await load(place, path, async () => {
      const description = await readFile(path, "utf8");
      const pack: Pack = { path, place, description, recordings: {} };
      for (const name of engine.filesOf(description)) {
        files.push({ path: join(path, "..", name), place, name, recordings: pack.recordings });
      }
      loaded.push(pack);
    });
  }

  const progress = new Progress("Loading");
  for (const [i, { path, place, name, recordings }] of files.entries()) {
    progress.show(i / files.length);
    await load(place, path, async () => {
      recordings[name] = engine.readWav(await read(path));
    });
  }
  progress.end();

  const instruments = [];
  for (const { path, place, description, recordings } of problems.length > 0 ? [] : loaded) {
    const instrument = await load(place, path, () => engine.instrument(description, recordings));
    if (instrument) instruments.push(instrument);
  }
  if (problems.length > 0) {
    const list = problems.map((problem) => `\n- ${problem}`).join("");
    throw new Mistake(`the files of the song have ${problems.length} problem(s):${list}`);
  }
  return { recordings, instruments };
}

/** The instruments that don't come with Moonliner, each with the first track that plays it. */
function packsOf({ tracks = [] }: Score): Map<string, string> {
  const packs = new Map<string, string>();
  for (const [i, { id, instrument }] of tracks.entries()) {
    const { name } = instrument;
    if (name.includes("/") && !packs.has(name)) packs.set(name, `tracks[${i}] (${id}).instrument`);
  }
  return packs;
}

function isAddress(file: string): boolean {
  return /^https?:\/\//.test(file);
}

async function read(path: string): Promise<Uint8Array> {
  if (!isAddress(path)) return readFile(path);
  const response = await fetch(path);
  if (!response.ok) throw new Error(`the server says ${response.status} ${response.statusText}`);
  return response.bytes();
}
