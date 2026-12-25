# @moonliner/engine

Play a song in Node, Bun or a browser. The engine is one file of WebAssembly, and gives the same audio
everywhere, sample for sample.

```ts
import { loadEngine } from "@moonliner/engine";
import score from "./song.ts";

const engine = await loadEngine();
const player = engine.open(score);
const audio = player.rest(); // Left and right in turn, at 48 kHz
console.log(player.reportText());
```

## The engine

| Write                                             | To get                                                   |
| ------------------------------------------------- | -------------------------------------------------------- |
| `engine.readScore(json)`                          | A score that was read from somewhere, once it is checked |
| `engine.readWav(bytes)`                           | A recording, from a WAV file of any usual sample rate    |
| `engine.recording(samples)`                       | A recording, from samples at 48 kHz                      |
| `engine.filesOf(description)`                     | The names of the audio files that an instrument needs    |
| `engine.instrument(description, files)`           | An instrument that is made of recordings                 |
| `engine.open(score, { recordings, instruments })` | A player                                                 |
| `engine.describeSounds()`                         | Every instrument and effect, with all of its settings    |

The engine never opens files. If a song has recordings, load them first. An error says everything
that is wrong with a score, and where.

```ts
const rain = engine.readWav(await readFile("sounds/rain.wav"));
const player = engine.open(score, { recordings: { rain } });
```

## The player

A player goes through the song in pieces of 85 ms, or shorter at the end. Places and lengths are in
frames, of which a second has 48,000 (`SAMPLE_RATE`).

| Write                              | To get                                                      |
| ---------------------------------- | ----------------------------------------------------------- |
| `player.play()`                    | The next piece. Returns whether there was one               |
| `player.mix()`                     | The mix in that piece                                       |
| `player.source("lead")`            | A track or a bus in that piece, after its volume and pan    |
| `player.sources`                   | The ids of all of these                                     |
| `player.rest()`                    | The whole mix from here on                                  |
| `player.seek(frame)`               | Another place. This renders everything that comes before it |
| `player.position`, `.length`       | Where the last piece ends, and where the last of all will   |
| `player.heard`                     | Where the silence starts. Leave out what comes after it     |
| `player.times`                     | The seconds of every bar, beat, section and marker          |
| `player.report()`, `.reportText()` | What the song sounds like, once everything was played       |

Rendering takes a while, so do it in a worker. `loadEngine` takes a compiled `WebAssembly.Module` too, so
that a page has to load it only once. Recordings, instruments and players give their memory back some
time after their last use, or at once with `.free()`.
