# 5. Let every knob move

Date: 2026-12-25

## Context

Songs live from movement: a filter that opens before a drop, a string note that swells, a
tempo that slows down at the end. Music software usually keeps these curves apart from the
knobs that they move, and points at a knob by a path. Such a path breaks when a track or
an effect is renamed or moved.

## Decision

Wherever the format has a knob, it takes either a number or a curve. The curve sits right
where the number would be, and has the same shape everywhere: the tempo, the volume of a
track, the bend of a note, and the settings of instruments and effects. Only what can't
change once the sound has started stays fixed, such as the length of an echo that is held
in memory.

The engine turns every curve into a straight line from corner to corner, and works out the
value for each sample.

## Consequences

- Whoever knows how to move one knob knows how to move all of them.
- A new setting can move without any extra work.
- A curve that drives two knobs has to be written twice. Song code can share it.
