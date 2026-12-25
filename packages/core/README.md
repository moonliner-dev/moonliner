# @moonliner/core

Write a song in TypeScript. The result is a score, which is plain data that the engine plays.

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

## Patterns

| Write                                       | To get                                                                         |
| ------------------------------------------- | ------------------------------------------------------------------------------ |
| `at(form.drop.start, line)`                 | The pattern at a time, whole, even if the section ends before                  |
| `fill(form.drop, line)`                     | The pattern again and again. The end of the section cuts off what still sounds |
| `join(a, b)`, `stack(a, b)`, `repeat(a, 4)` | One after the other, together, several times in a row                          |
| `cut(line, bars(1))`                        | Only its start                                                                 |

`at` and `fill` give a pattern its place in the song. From then on its times count from the start of the
song, and it has an `end` and no `length`. It can still be changed, but not joined, repeated or placed again.

A pattern is plain data, `{ length, notes: [{ at, length, pitch, velocity, bend, gainDb }] }`, so you can
write your own functions. Its type is `Pattern`.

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
const lead = track("lead", synth(), line, {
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
