# 4. Read one version of the format

Date: 2026-12-25

## Context

The score format will change. Code that reads every old version would grow with each
change, and nobody would ever dare to delete it. The same goes for keeping old versions
of every instrument, so that old songs keep their sound.

## Decision

Moonliner reads one version of the format and has one version of each instrument and
effect. A song pins the version of Moonliner that it was made with, like any other
dependency, and then it opens and sounds the same for good.

All packages share one version number and are released together. Before 1.0, a change that
breaks songs raises the minor version. From 1.0 on, it raises the major version.

## Consequences

- There is no code for old formats, and names of instruments carry no version.
- A score of another version is refused, with a message that says so.
- Whoever updates Moonliner reads in the changelog what sounds different.
