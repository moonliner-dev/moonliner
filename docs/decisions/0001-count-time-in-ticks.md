# 1. Count time in ticks

Date: 2026-12-24

## Context

A score could store times in seconds, in fractions of a beat or in whole ticks.
Seconds would tie every note to one tempo, so a song couldn't be refitted to a new
length. Fractions such as a third of a beat have no exact decimal form.

## Decision

Times are whole numbers of ticks, with 960 in a quarter note. This divides evenly into
triplets, quintuplets and 128th notes. The engine works out seconds from the start of
each tempo, never by adding up small steps.

## Consequences

- Two scores can be compared exactly.
- Changing the tempo moves every note without touching any of them.
- Septuplets are rounded by up to half a tick, which is about a quarter of a
  millisecond at 120 beats per minute.
