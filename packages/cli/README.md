# moonliner

Find the mistakes in a song that is written as code.

```bash
moonliner check song.ts
```

`moonliner check --help` shows the options. It needs Node 22.18 or later, or Bun.

## Check

```
error: song.ts: the score has 1 problem(s):
- tracks[0] (lead).instrument.settings.filter1CutoffHz: is 5, but must be from 20 to 20000
```

A mistake in a melody, a chord or the code has its line in the song. Everything else has the name of its
track. The command ends with 1 if there is a mistake, and with 2 if it was called in a wrong way.

## Recordings and packs

Recordings are WAV files with any usual sample rate. Their paths start at the folder of the song.

An instrument that is made of recordings, such as `multisample("owner/piano")`, comes from the folder
`packs/owner/piano` next to the song. Use `--packs` for another folder than `packs`.

```
song.ts
packs/
  owner/
    piano/
      instrument.json
      c4.wav
```
