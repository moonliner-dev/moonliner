# Moonliner

Write a song as code, and render the same audio every time.

This project is at the very start. So far it has two parts:

- The **score** is a JSON file that holds every note, tempo and section of a song.
- The **engine** turns a score into audio. For now it plays every instrument as the same
  plain tone.

## What a score looks like

```json
{
  "version": 0,
  "title": "One note",
  "length": 3840,
  "tempo": [{ "at": 0, "bpm": 120 }],
  "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
  "sections": [{ "at": 0, "name": "intro" }],
  "tracks": [
    {
      "id": "piano",
      "instrument": "piano/grand@1",
      "gainDb": 0,
      "pan": 0,
      "notes": [{ "at": 0, "length": 960, "pitch": 60, "velocity": 0.8 }]
    }
  ]
}
```

Times are counted in ticks, with 960 in a quarter note.

## Where things are

| Folder                             | What it holds                                     |
| ---------------------------------- | ------------------------------------------------- |
| [`crates/score`](crates/score)     | The score format: the only place it is defined    |
| [`crates/engine`](crates/engine)   | The engine: turns a score into audio              |
| [`crates/meters`](crates/meters)   | Meters: measure what a song sounds like           |
| [`packages/core`](packages/core)   | TypeScript types, generated from the score format |
| [`docs/decisions`](docs/decisions) | Why things are the way they are                   |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

Licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever
you prefer. Unless you say otherwise, anything you contribute is licensed the same way.
