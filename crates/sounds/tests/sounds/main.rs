//! What the instruments and effects sound like, measured from the audio of a score.

#![expect(
    clippy::float_cmp,
    reason = "the same input gives exactly the same samples, so some are compared exactly"
)]

mod bitcrusher;
mod compressor;
mod delay;
mod distortion;
mod drums;
mod duck;
mod equalizer;
mod filter;
mod knobs;
mod limiter;
mod measure;
mod multisample;
mod phaser;
mod reverb;
mod same_audio;
mod sampler;
mod studio;
mod sweep;
mod synth;
mod width;
