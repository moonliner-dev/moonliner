//! Things that change sound.

mod bitcrusher;
mod chorus;
mod compressor;
mod delay;
mod distortion;
mod duck;
mod equalizer;
mod filter;
mod flanger;
mod limiter;
mod phaser;
mod reverb;
mod width;

pub(crate) use bitcrusher::Bitcrusher;
pub(crate) use chorus::Chorus;
pub(crate) use compressor::Compressor;
pub(crate) use delay::Delay;
pub(crate) use distortion::Distortion;
pub(crate) use duck::Duck;
pub(crate) use equalizer::Equalizer;
pub(crate) use filter::Filter;
pub(crate) use flanger::Flanger;
pub(crate) use limiter::Limiter;
pub(crate) use phaser::Phaser;
pub(crate) use reverb::Reverb;
pub(crate) use width::Width;
