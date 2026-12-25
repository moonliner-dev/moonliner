# @moonliner/core

Functions for songs in TypeScript. They return parts of a score, which is plain data that the engine
plays.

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
