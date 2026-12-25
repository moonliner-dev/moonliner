# Moonliner

Write a song as code, and render the same audio every time.

This project is at the very start. So far it has five parts:

- The **[song](packages/core)** is what you write, in TypeScript: melodies, chords and rhythms as text,
  and functions that put them together. It turns into a score.
- The **score** is a JSON file that holds a whole song: the notes, the instruments, the
  mixer, and how every knob moves.
- The **engine** turns a score into audio. It comes with a synthesiser, a sampler, drums
  and effects, and anybody can add their own. Instruments that are made of many
  recordings, such as a piano, come from a JSON file.
- The **report** tells an agent what its song sounds like, because it can't hear it: how loud
  each track is, what drowns, how the song builds, and what is probably wrong.
- The **[command](packages/cli)** `moonliner` finds the mistakes in a song, renders it and prints
  the report.

Until version 1.0, anything can change from one release to the next.

## Your first song

You need [Node](https://nodejs.org) 22.18 or later. Save this as `song.ts` in an empty folder:

```ts
import { at, chords, curve, layout, melody, song, synth, track } from "moonliner";

const form = layout({ question: 2, answer: 2 }); // in bars

export default song({
  title: "Two bars and two more",
  tempo: 96,
  layout: form,
  tracks: [
    track("pad", synth({ attackSeconds: 0.5 }), chords("Fm9:1 | Dbmaj7 | Bbm7 | C7"), {
      gainDb: curve([form.question.start, -20], [form.answer.start, -10]),
    }),
    track("lead", synth({ aTable: "square" }), [
      melody("C5:4. Ab4:8 Bb4:2 | C5:1"),
      at(form.answer.start, melody("r:4 Db5 F5 Ab5 | (G5:2 E5)")),
    ]),
  ],
});
```

Then run these there, or the same with pnpm or Bun:

```bash
npm install moonliner
npm pkg set type=module
npx moonliner render song.ts
```

This writes `song.wav`, and prints what the song sounds like. `npx moonliner check song.ts` finds the
mistakes in a song, and `npx moonliner sounds` lists all instruments and effects. See
[`packages/core`](packages/core) for all that a song can have.

### From a clone

Moonliner isn't on npm yet. Until then, follow [CONTRIBUTING.md](CONTRIBUTING.md) to set everything up,
save the song in [`packages/cli`](packages/cli), and run:

```bash
bun run build
bun run moonliner render packages/cli/song.ts
```

## What a score looks like

```json
{
  "version": 1,
  "title": "One note that slides",
  "length": 3840,
  "tempo": 120,
  "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
  "tracks": [
    {
      "id": "lead",
      "instrument": { "name": "synth" },
      "notes": [
        {
          "at": 0,
          "length": 3840,
          "pitch": 60,
          "velocity": 0.8,
          "bend": { "keys": [{ "at": 960, "value": 0 }, { "at": 1920, "value": 7 }] }
        }
      ],
      "channel": { "gainDb": -6 }
    }
  ]
}
```

Times are counted in ticks, with 960 in a quarter note. Every knob takes either a number
or a curve, such as the bend of the note above.

`moonliner render` takes such a file as well, if its name ends with `.json`.

## Where things are

| Folder                               | What it holds                                        |
| ------------------------------------ | ---------------------------------------------------- |
| [`crates/score`](crates/score)       | The score format: the only place it is defined       |
| [`crates/engine`](crates/engine)     | The engine: turns a score into audio                 |
| [`crates/sounds`](crates/sounds)     | The instruments and effects that come with Moonliner |
| [`crates/player`](crates/player)     | The player: plays a song from its files              |
| [`crates/report`](crates/report)     | The report: what an agent reads instead of hearing   |
| [`crates/meters`](crates/meters)     | Meters: measure sound, without knowing the song      |
| [`crates/wasm`](crates/wasm)         | The engine as WebAssembly, for JavaScript            |
| [`packages/core`](packages/core)     | The functions that songs are written with            |
| [`packages/cli`](packages/cli)       | The command `moonliner`                              |
| [`packages/engine`](packages/engine) | The engine for Node, Bun and browsers                |
| [`docs/decisions`](docs/decisions)   | Why things are the way they are                      |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

Licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever
you prefer. Unless you say otherwise, anything you contribute is licensed the same way.
