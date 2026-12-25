# @moonliner/core

Write a song in TypeScript. The result is a score, which is plain data that the engine plays.

A song imports all of this from [`moonliner`](../cli), which also finds its mistakes and renders it. If
you only need scores, `@moonliner/core` has the same.

```ts
import {
  bus,
  chords,
  clap,
  curve,
  duck,
  fill,
  hat,
  join,
  kick,
  layout,
  limiter,
  melody,
  reverb,
  song,
  steps,
  synth,
  track,
} from "moonliner";

const form = layout({ intro: 4, drop: 8, outro: 4 }); // in bars

const harmony = chords("Fm9:1 | Dbmaj7 | Abadd9 | Eb");
const roots = ["F1", "Db1", "Ab1", "Eb1"];
const bassline = join(...roots.map((root) => steps("x..x..x.x.x.x.x.", root)));
const tune = melody("C5:4. Ab4:8 Bb4 C5:4. | F5:4. Eb5:8 C5:2 | r:8 Eb5 C5 Bb4 C5:4. Ab4:8 | G4:1");

export default song({
  title: "First light",
  tempo: 122,
  layout: form,
  tracks: [
    track(
      "pad",
      synth({
        aTable: "saw",
        aUnison: 5,
        attackSeconds: 0.4,
        filter1Type: "lowPass24",
        filter1CutoffHz: curve([form.intro.start, 300, "easeIn"], [form.drop.start, 5000]),
      }),
      fill({ start: 0, end: form.outro.end }, harmony),
      { gainDb: -12, sends: { hall: -10 } },
    ),
    track("lead", synth({ aTable: "square" }), fill(form.drop, tune), { gainDb: -8 }),
    track("bass", synth({ aTable: "saw" }), fill(form.drop, bassline), {
      effects: [duck({ sidechain: "kick", depthDb: 6 })],
      gainDb: 3,
    }),
    track("kick", kick(), fill(form.drop, steps("x...x...x...x...", "G1")), { gainDb: -5 }),
    track("clap", clap(), fill(form.drop, steps("....x.......x...", "C4")), { gainDb: -3 }),
    track("hat", hat(), fill(form.drop, steps("..x...x...x...x.", "C4"))),
  ],
  buses: [bus("hall", { effects: [reverb({ mix: 1 })] })],
  master: { effects: [limiter({ gainDb: 5 })] },
});
```

`npx moonliner check song.ts` finds mistakes, such as a value that is out of its range, and `npx moonliner
render song.ts` writes a WAV file. Node (22.18 or later) and Bun run the file as it is, too. To save the
score, run this next to it:

```bash
node -e "import('./song.ts').then((file) => console.log(JSON.stringify(file.default)))" > song.json
```

## Time

Every time and every length is a number of ticks, so you can add them up.

| Write                                   | To get                                                                    |
| --------------------------------------- | ------------------------------------------------------------------------- |
| `beats(1.5)`                            | The length of beats. A beat is a quarter note, in every meter             |
| `bars(4)`, `bars(4, "3/4")`             | The length of bars, in 4/4 unless you say otherwise                       |
| `layout({ verse: 8, drop: 16 }, "3/4")` | The sections, in bars. `{ bars: 2, meter: "7/8" }` has a meter of its own |
| `form.drop.start`, `.end`, `.length`    | Where a section is, and how long it is                                    |

Place everything from the sections, as in `form.drop.start + bars(2)`. Then the rest of the song moves
along when a section gets longer or shorter.

## Notes

These return a pattern: notes, and how long they last together.

| Write                                        | To get                                                                         |
| -------------------------------------------- | ------------------------------------------------------------------------------ |
| `melody("C5:4 Eb5:8 G5 \| r:4 [C4 G4]")`     | Notes by name                                                                  |
| `degrees("1:8 3 5 8:4 -1", "C4 minor")`      | Steps of a scale. -1 is below 1, and 8 is its octave in a scale of seven notes |
| `chords("Fm9:1 \| Ab/C:2 Eb7sus4", "C4")`    | Chords by symbol, each in the inversion closest to C4                          |
| `arpeggio(harmony, "1:16 3 2 4")`            | The notes of chords one by one. 1 is the lowest                                |
| `steps("x..x..X. 4..o", "G1", beats(1 / 4))` | A rhythm on one note, here in sixteenths, which are usual                      |

The first four are written in the same way:

- **Pitches**: `C#5` or `Bb3`. C4 is middle C. `[C4 E4 G4]` plays together, and `r` is a rest.
- **Lengths** are note values after a colon: `:1` whole, `:2` half, `:4` quarter, `:8` eighth, `:16`
  sixteenth. `:4.` is dotted, `:8t` is one of a triplet, and `:2~8` ties a half to an eighth.
- **Velocities** come last: `C5:4@0.6`. They go from 0 to 1, and start at 0.8.
- **A length and a velocity last** until you write another one. The first note needs a length.
- **`~` at the end ties** a note to the next, which has to be the same: `C5:2~ | C5:4`.
- **`( )` slurs** notes, so that a synth can slide from one to the next.
- **`|` ends a bar.** All bars in a text have to be equally long, so a wrong length is an error. Only
  the first can be less than half as long. It is a pickup, as in `G4:4 | C5:1`, and is played before the
  place that the melody gets.

A chord with a ninth or more keeps its root at the bottom, and a bass after a slash goes below the chord.

In `steps`, `x` is a hit, `X` a hard one, `1` to `9` soft to hard, `o` one that lasts a beat and opens a
hi-hat, and `.` nothing. The note can have a length and a velocity too, as in `"C4:8@0.6"`. Play drums
at `C4`, a kick at `G1`, and toms from `F2` to `D3`.

## Patterns

| Write                                                    | To get                                                                           |
| -------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `at(form.drop.start, line)`                              | The pattern at a time, whole, even if the section ends before                    |
| `fill(form.drop, line)`                                  | The pattern again and again. The end of the section cuts off what still sounds   |
| `join(a, b)`, `stack(a, b)`, `repeat(a, 4)`              | One after the other, together, several times in a row                            |
| `cut(line, bars(1))`                                     | Only its start                                                                   |
| `transpose(line, 12)`                                    | The pattern higher, in semitones                                                 |
| `louder(line, -0.2)`                                     | The pattern louder or softer, by adding a number or a curve to the velocities    |
| `gate(line, 0.5)`                                        | Shorter notes, here half as long. Slurs stay                                     |
| `swing(line, 0.58, beats(1 / 4))`                        | Swing of sixteenths: 0.5 is straight. Jazz is `swing(line, 2 / 3, beats(1 / 2))` |
| `strum(line, 30)`                                        | Chords from low to high, 30 ticks apart                                          |
| `humanize(line, { seed: 1, ticks: 15, velocity: 0.06 })` | Small differences, the same ones for each seed                                   |
| `change(line, { velocity: 0.5 })`                        | Anything else, for every note. It also takes a function, as below                |

`at` and `fill` give a pattern its place in the song. From then on its times count from the start of the
song, and it has an `end` and no `length`. It can still be changed, but not joined, repeated or placed again.

A pattern is plain data, `{ length, notes: [{ at, length, pitch, velocity, bend, gainDb }] }`, so you can
write your own functions. Its type is `Pattern`, as in
`const octaves = (line: Pattern): Pattern => stack(line, transpose(line, 12))`. `pitch("C4")` is the number
of a pitch, 60.

## How do I …

| To                                                                | Write                                                                                  |
| ----------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| end something exactly with a section                              | `at(form.build.end - roll.length, roll)`                                               |
| play something once, and cut it where the section ends            | `at(form.build.start, cut(line, form.build.length))`                                   |
| fill a section up to its last bar                                 | `fill({ start: form.drop.start, end: form.drop.end - bars(1) }, line)`                 |
| hold one note for a section, as a riser or a drone                | `at(form.build.start, steps("x", "C4", form.build.length))`                            |
| play louder and louder                                            | `louder(fill(form.build, roll), curve([form.build.start, -0.5], [form.build.end, 0]))` |
| swell inside each note                                            | `change(line, (note) => ({ gainDb: curve([0, -14], [note.length, 0]) }))`              |
| slide where notes are slurred                                     | `synth({ mode: "mono", glideMode: "tied", glideSeconds: 0.08 })`                       |
| make room for the kick                                            | `duck({ sidechain: "kick", depthDb: 6 })`                                              |
| silence all, echoes and reverb too, as the `gainDb` of the master | `curve([0, 0, "hold"], [form.pause.start, -96, "hold"], [form.pause.end, 0])`          |

## Values that move

Every knob takes a number or a curve: the tempo, volumes, and the settings of instruments and effects.
Times count from the start of the song, but in the `bend` and `gainDb` of a note from its own start.

```ts
curve([form.intro.start, 300, "easeIn"], [form.drop.start, 9000]); // a sweep
curve([form.drop.start, 1], [form.drop.start, 4]); // two values at one time: a jump
wave(form.drop, { cycle: bars(1), from: -0.5, to: 0.5 }); // back and forth, in time
curve([form.intro.start, 0], wave(form.drop, { cycle: beats(1), from: -9, to: 0 })); // joined
```

A value goes to the next one in a straight line, or by `"hold"`, `"easeIn"`, `"easeOut"`, `"easeInOut"` or
the four numbers of a CSS `cubic-bezier()`, such as `[0.5, 0, 0.8, 0.6]`.

## The song

```ts
const lead = track("lead", synth(), melody("C5:1"), {
  effects: [distortion({ driveDb: 6 }), delay({ timeTicks: beats(3 / 4) })], // in this order
  gainDb: -6,
  pan: wave(form.drop, { cycle: bars(2), from: -0.3, to: 0.3 }),
  sends: { hall: -12 }, // copies to buses, with their volumes
  output: "leads", // where the rest goes. Usually to the master
});

song({
  title: "Everything",
  tempo: curve([form.drop.end - bars(1), 120], [form.drop.end, 90]),
  layout: form,
  markers: { logo: form.drop.start }, // for a video
  recordings: { rain: "sounds/rain.wav" }, // files, next to the score
  tracks: [lead],
  audioTracks: [
    audioTrack("weather", [{ at: 0, length: bars(4), recording: "rain" }], { gainDb: -9 }),
  ],
  buses: [bus("hall", { effects: [reverb({ mix: 1 })] }), bus("leads")],
  master: { effects: [limiter()], gainDb: -1 },
});
```

A track takes one pattern or a list of them, which play together. The song ends with its last section, and
a note that is held longer stops there.

Your editor finds misspelt names and settings. Ids that don't exist, such as `sidechain: "kik"`, and values
out of range are only found when the score is rendered. The error then says where they are, and what is
allowed.

## Sounds

Each instrument and effect has a function, and your editor shows what its settings do, from where to where
they go, and what is usual. A name ends with its unit, such as `Hz`, `Db` or `Ticks`.

- **Instruments**: `clap`, `cowbell`, `cymbal`, `hat`, `kick`, `rim`, `sampler`, `shaker`,
  `snare`, `synth`, `tom`.
- **Effects**: `bandPass`, `bitcrusher`, `chorus`, `compressor`, `delay`, `distortion`,
  `duck`, `equalizer`, `flanger`, `highPass`, `limiter`, `lowPass`, `notch`, `phaser`, `reverb`, `width`.
- **Made of recordings**: `multisample("owner/grand-piano", { attackSeconds: 0.1 })`.
- **By somebody else**: `instrument("owner/organ", { drawbars: 0.5 })` and `effect("owner/crusher")`.

`duck` and `compressor` listen to another track or bus: `sidechain` is its id. `duck` needs one.
