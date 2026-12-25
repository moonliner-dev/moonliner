import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, parse } from "node:path";
import { SAMPLE_RATE } from "@moonliner/engine";
import { command } from "./command.ts";
import { openSong, packs } from "./song.ts";
import { done, Progress } from "./terminal.ts";
import { WavFile } from "./wav.ts";

export const render = command({
  usage: "<song>",
  about: "Writes a song as a WAV file, and tells what it sounds like",
  details: `The file has 24 bits at 48 kHz, and ends where the last sound has faded. The report says how
loud everything is, what drowns, and what is probably wrong.

  moonliner render song.ts
  moonliner render song.ts -o out/song.wav --tracks out/tracks --times out/times.json`,
  options: {
    output: {
      type: "string",
      short: "o",
      value: "file",
      about: "Where to write the song, usually song.wav for song.ts",
    },
    tracks: {
      type: "string",
      value: "folder",
      about: "Writes each track and bus as well, as heard and with 32-bit floats",
    },
    times: {
      type: "string",
      value: "file",
      about: "Writes the seconds of each bar, beat, section and marker as JSON",
    },
    packs,
  },
  words: [1, 1],
  async run([file = ""], { output = `${parse(file).name}.wav`, tracks, times, packs }) {
    const start = performance.now();
    const player = await openSong(file, packs);

    const mix = await WavFile.create(output, 24);
    const sources = new Map<string, WavFile>();
    for (const id of tracks === undefined ? [] : player.sources) {
      sources.set(id, await WavFile.create(join(tracks ?? "", `${id}.wav`), 32));
    }
    const progress = new Progress("Rendering");
    while (player.play()) {
      progress.show(player.position / player.length);
      await mix.write(player.mix());
      for (const [id, wav] of sources) await wav.write(player.source(id));
    }
    progress.end();
    for (const wav of [mix, ...sources.values()]) await wav.end(player.heard);
    if (times !== undefined) {
      await mkdir(dirname(times), { recursive: true });
      await writeFile(times, `${JSON.stringify(player.times)}\n`);
    }

    console.log(player.reportText()?.trimEnd());
    const [length, took] = [player.heard / SAMPLE_RATE, (performance.now() - start) / 1000];
    done(`${output} has ${length.toFixed(1)} s of audio, and took ${took.toFixed(1)} s`);
  },
});
