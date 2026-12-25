import { command } from "./command.ts";
import { openSong, packs } from "./song.ts";

export const check = command({
  usage: "<song>",
  about: "Finds the mistakes in a song without rendering it",
  details: `Lists every note, setting, id and file of the song that can't be played, with its place.
The song is a .ts or .js file that exports a score, or a score as .json.`,
  options: { packs },
  words: [1, 1],
  async run([file = ""], options) {
    const { times } = await openSong(file, options.packs);
    const bars = times.bars.length === 1 ? "1 bar" : `${times.bars.length} bars`;
    console.log(`${file}: no mistakes. ${bars}, ${times.seconds.toFixed(1)} s`);
  },
});
