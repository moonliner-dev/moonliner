# 10. Install one package

Date: 2026-12-26

## Context

A song needs the functions that write it, and a command that renders it. Remotion has a package for
each, `remotion` and `@remotion/cli`, and a page about what happens if their versions differ. Vite and
Astro have one package with a command, and a configuration file imports from it.

If somebody only installs `moonliner`, npm and Bun usually let a song import `@moonliner/core` as well,
because they put it next to it. pnpm doesn't, because nobody asked for that package.

Node runs a song that is written in TypeScript, but refuses TypeScript in `node_modules`.

## Decision

- **`moonliner` is the only package that people install**, and a song imports everything from it. It
  passes on what `@moonliner/core` has. That package and `@moonliner/engine` are there for tools that
  need only one of them, and for web pages.
- **`tsc` turns each package into JavaScript and types**, file by file. Whoever builds a web page has a
  bundler already, so we don't need one.
- **CI follows the README** with the packed packages: in empty projects on three systems, with npm, pnpm
  and Bun.

## Consequences

- There is one import to learn, and one version.
- The packages have to be built before the command runs in this repository.
- A project without `"type": "module"` works, but Node warns about it. The first steps therefore
  set it.
