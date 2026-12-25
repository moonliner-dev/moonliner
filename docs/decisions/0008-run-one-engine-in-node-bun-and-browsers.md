# 8. Run one engine in Node, Bun and browsers

Date: 2026-12-26

## Context

A song is TypeScript, and whoever writes one has Node or Bun, but hardly ever Rust. A browser has to
play it too, and everybody has to get the same audio. A native module would need a file for each
kind of computer, and wouldn't run in a browser.

WebAssembly runs in all of them, and its numbers follow the same standard as ours. We measured a song
of 33 seconds on one computer, with its report. It was the same audio, sample for sample.

| Engine                         | Time  | Size   | Size over the network |
| ------------------------------ | ----- | ------ | --------------------- |
| Native                         | 4.4 s |        |                       |
| WebAssembly, built to be fast  | 5.5 s | 1.5 MB | 415 kB                |
| WebAssembly, built to be small | 8.1 s | 0.9 MB | 316 kB                |

## Decision

`crates/wasm` only passes things on, and `packages/engine` is what people use.

- **[wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen)** connects the two. Plain functions
  would save 22 kB of JavaScript, but need code that Rust can't check, and this repository has none.
  It is by far the most used, has our licences, and needs nothing when it runs.
- **It is built to be fast**, because a song spends seconds in it and 100 kB load in no time. SIMD
  would make it 4% faster, and `wasm-opt` 1% smaller over the network. Neither is worth another
  thing to look after.
- **Audio is copied** when JavaScript asks for it. This takes no time next to the rendering, and
  nobody can be left with samples that change or disappear.
- **WAV files are read in Rust.** Browsers can read more kinds, but each of them does it, and changes
  the sample rate, in its own way.
- **The JavaScript that wasm-bindgen writes is kept** in the repository, so that types can be
  checked without the tools that build it. The engine itself is built by whoever needs it.

## Consequences

- An engine can run in a worker, and send its audio on without another copy. An `AudioWorklet` isn't
  the place for it. Going to a place in a song means rendering all that comes before it, so
  something has to be ahead of the speakers.
- A page can only have one engine, and its memory never shrinks. A server that renders many songs
  should use a worker for each.
- An error in a score comes with its full text. If the engine itself fails, the error starts
  with `panicked at` and says where.
- The versions of the crate and of the command `wasm-bindgen` have to be the same.
