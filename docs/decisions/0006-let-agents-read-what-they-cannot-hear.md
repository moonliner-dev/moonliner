# 6. Let agents read what they can't hear

Date: 2026-12-25

## Context

An agent that writes a song can't hear it. We planted seven faults in songs and asked agents to
find them. With plain measurements or pictures of the sound they found two. With a readable
comparison of what was written with what came out, they found all seven.

## Decision

`crates/report` listens to every track and bus while a song is rendered, and writes a report. As
text it is short enough to read in one go, and as JSON it is for programs. It starts with a list
of what is probably wrong. A remark is only made about what is a mistake in nearly every song,
because an agent that can't check a remark has to be able to trust it.

Some remarks depend on what a part is meant to be. The score doesn't say this, so the report goes
by names: a track with `lead`, `melody` or `vocal` in its id has to be heard, and a section with
`drop`, `chorus` or `reveal` in its name can't be quieter than what comes before it.

How far a part is pushed down by a sidechain, and how far it swings between the speakers, is in
the table and not among the remarks. Both can spoil a song, and both are a style. We compared
songs that do it on purpose with songs that do it by mistake, and no limit told them apart.

The sound of a track tells what comes out of its effects, but not what went in. The report
therefore plays some effects a second time: those with a sidechain with a steady signal, and
those of the master with the mix.

The report doesn't guess pitches or the timing of notes. The engine plays every note where it is
written, and instruments are tested one by one.

## Consequences

- Whoever renders a song can get a report without a second render, for about a
  quarter of the time. With dozens of simple sounds it can be more than half of it.
- A track or a section with another name is watched less closely.
- The limits are rules of thumb. A remark that is wrong for more than one good song in ten has to
  go or become wider. One about missing mids went for that reason, and is a number in a table now.
