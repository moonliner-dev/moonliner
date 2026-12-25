# 6. Let agents read what they can't hear

Date: 2026-12-25

## Context

An agent that writes a song can't hear it. We planted seven faults in songs and asked agents to
find them. With plain measurements or pictures of the sound they found two. With a readable
comparison of what was written with what came out, they found all seven.

## Decision

`crates/report` listens to every track and bus while a song is rendered, and writes a report. As
text it is short enough to read in one go, and as JSON it is for programs.

The sound of a track tells what comes out of its effects, but not what went in. The report
therefore plays some effects a second time: those with a sidechain with a steady signal, and
those of the master with the mix.

The report doesn't guess pitches or the timing of notes. The engine plays every note where it is
written, and instruments are tested one by one.

## Consequences

- Whoever renders a song can get a report without a second render, for about a quarter
  of the time. With dozens of simple sounds it can be more than half of it.
