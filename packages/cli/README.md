# moonliner

Find the mistakes in a song that is written as code, and the sounds that it can use.

```bash
moonliner check song.ts       # Finds the mistakes in a song without rendering it
moonliner sounds              # Lists all instruments and effects
moonliner sounds reverb       # Lists the settings of one of them
```

`moonliner <command> --help` shows the options. It needs Node 22.18 or later, or Bun.

## Check

```
error: song.ts: the score has 1 problem(s):
- tracks[0] (lead).instrument.settings.filter1CutoffHz: is 5, but must be from 20 to 20000
```

A mistake in a melody, a chord or the code has its line in the song. Everything else has the name of its
track. The command ends with 1 if there is a mistake, and with 2 if it was called in a wrong way.

## Sounds

`moonliner sounds reverb` prints the range, the usual value and the meaning of every setting:

```
  decaySeconds: From 0.1 to 20 seconds, usually 2.
      How long the room rings, until it is 60 dB quieter. 0.5 is a small room, 2 is a hall, and ...
```

A number can move along a curve, unless it says that it can't. One that moves by ratio is at 1000 halfway
from 100 to 10000. The synth has too many settings to read at once, so it shows only what they can be.
`moonliner sounds synth filter1` tells what those with "filter1" in their names do. `--json` prints all of
it for a program.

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
