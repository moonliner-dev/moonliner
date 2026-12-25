# 7. Write songs in plain TypeScript

Date: 2026-12-25

## Context

A score is meant for the engine: it counts ticks, numbers its pitches and repeats nothing. The first
agent that wrote one by hand began with 30 lines of helpers for bars, pitches and curves. Agents
will write most songs, and can't hear their mistakes, so a mistake has to become an error.

We wrote the same songs in several ways before we chose.

- **Notes.** Tone.js has a list of times and lengths for each note, which is long. Strudel divides a
  cycle by the number of notes in it, so one note more changes all others. Letters for steps, as in a
  tracker, need 14 signs for a long note. Note values as in LilyPond are short, exact and known to
  everybody who reads music.
- **Places.** Sections that hold their tracks tear a track apart. A track as a chain of patterns and
  rests has to be counted again when a section changes. Bar numbers do too, and nobody agrees whether
  they start at 0 or 1.
- **Changes.** Chained methods read well, but the functions of other people don't fit in.
- **Tracks.** One object with everything needs a name for each part. A sidechain could take a track
  instead of its name, but then a track has to be written before all that listen to it.

## Decision

`@moonliner/core` has plain functions that return plain data, and a song file exports a score.

- Notes are text with note values, velocities and slurs. Chords, steps of a scale and arpeggios are
  written the same way, and only drums have a sign for each step. Bars in a text have to be equally
  long.
- A layout gives each section its length in bars. All else takes its place from the sections:
  `at(form.drop.start, line)`.
- A pattern is a list of notes and a length. Functions take one and return another. Once it has its
  place in the song, it has an end and no length, so TypeScript refuses to place it twice.
- A track is `track(id, instrument, notes, mixer)`. Others name it by its id, as in the score.
- There is a function for each sound, generated from Rust with the types of its settings.
- Four packages of [Tonal](https://github.com/tonaljs/tonal) know the chords and scales.

## Consequences

- A song runs in Node and Bun without a build, and works for any video tool.
- A song can be a function of its layout, so that a tool can fit it to a video.
- Texts are only checked when they run. TypeScript checks the rest in the editor, and Rust checks
  the whole score, such as whether an id exists.
- The usual note of a kick isn't the one of other drums, so each rhythm has to name its note.
- `song` rounds numbers to twelve digits, because Node and Bun work out some of them differently.
