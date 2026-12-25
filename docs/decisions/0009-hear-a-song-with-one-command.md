# 9. Hear a song with one command

Date: 2026-12-26

## Context

Whoever writes a song has a file `song.ts`. An agent needs to know what is wrong with it, what it sounds
like, and where its beats are. A person wants a file to listen to. We looked at how Remotion, Vite,
Biome and esbuild do this, and at the [guidelines](https://clig.dev) that most tools follow.

## Decision

The command is `moonliner`, with `check`, `render` and `sounds`. It needs no other library than ours,
because Node reads options itself.

- **What was asked for goes to the standard output**, such as the report. Progress and errors go to the
  standard error. A terminal gets a bar and colours, and a log gets a line every 5 seconds.
- **A mistake in a song is told in words**, with the line in the file or the name of the track, and all
  of them at once where that is possible. A stack is only shown if Moonliner itself fails.
- **It ends with 1 for a mistake in a song and 2 for a wrong call.** What the report finds isn't an
  error, because the song can still be heard.
- **The mix is a WAV file with 24 bits.** This is what video tools and music software take, and is finer
  than anybody hears. Tracks have 32-bit floats, because one of them alone can go over full level.
- **`moonliner sounds` reads the settings from the engine**, so it can't be out of date. The synth
  shows a page first, because its nearly 200 settings are too many to read.
- **An instrument `owner/piano` is the folder `packs/owner/piano`** next to the song, with a file
  `instrument.json` and the audio files that it names. `--packs` looks in another folder.

## Consequences

- An agent can work with a song without knowing anything but the command's help.
- Songs run with the rights of whoever renders them, as any other code does.
- Packs have to be copied by hand. A pack could also be a package on npm, `@owner/piano`, which would
  bring versions, licences and a place to find them. That is for when there are packs to share.
- Types aren't checked. An editor or `tsc` does that, and the engine finds wrong values.
