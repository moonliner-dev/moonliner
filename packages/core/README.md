# @moonliner/core

Functions for songs in TypeScript. They return parts of a score, which is plain data that the engine
plays.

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
