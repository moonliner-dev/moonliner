# 3. Render the same audio everywhere

Date: 2026-12-24

## Context

People will render the same song again and again: on their laptop, on a server, and after
a small change. If the audio changed a little each time, nobody could tell a real change
from noise, and tests couldn't compare audio at all.

## Decision

One version of the engine gives exactly the same samples for the same score on every
64-bit computer. Maths functions such as sine come from the `libm` crate, never from the
operating system, and the linter refuses the others. The engine works with 64-bit numbers
at 48 kHz, which is what video uses. Whoever writes the audio to a file rounds them.

## Consequences

- A test compares a checksum of the audio. It runs on Linux, macOS and Windows, on Intel
  and ARM.
- Nothing in the engine may depend on time, on the order that threads finish in, or on
  chance without a fixed seed.
- A new version of the engine can still sound different.
