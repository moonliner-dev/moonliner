# Contributing

## Set up

You need [Rust](https://rustup.rs), [Bun](https://bun.sh) and
[REUSE](https://reuse.software). Then run:

```bash
cargo install --locked wasm-bindgen-cli@0.2.130
bun install
bun run check
```

`bun run check` runs everything that CI runs on the code. A change is ready when it
passes.

## Pull requests

- **One change at a time.** Each pull request adds one finished part, with its tests
  and its docs.
- **Follow [Conventional Commits](https://www.conventionalcommits.org) in the title**,
  such as `feat(score): read a score from JSON`. Pull requests are squashed, so the
  title becomes the commit message on `main`, and a line in the changelog. CI checks it.
  Put code in backticks.

## Releases

All packages share one version number, `major.minor.patch`. Before 1.0, a breaking change or
a new feature raises the minor version, and a fix raises the patch version.

1. Run `bun run release` on an up-to-date `main` with all its tags (`git fetch --tags`). It
   works out the next version from the commit titles, and writes it and the changelog.
2. Open a pull request titled `chore: release 0.2.0`, with the version it printed.
3. If anything else was merged since, start again from step 1. Otherwise merge it. CI then
   makes the tag and the GitHub release.

## Changing the score format or a sound

The format is defined in `crates/score` and nowhere else, and the settings of an instrument
or an effect are where its code is. After a change to either, run `bun run generate` to
update the TypeScript types, and commit the result.

## The packages for JavaScript

`bun run build` writes what npm gets of each package into its `dist` folder. The packages use each
other from there, so build again after a change, or run `bun run check`, which does it too.

`packages/engine` has the engine as WebAssembly. Without Rust's `wasm32-unknown-unknown` target,
the build skips it, and the check skips the tests that need it, and says so. CI runs them all.
After a change to the functions in `crates/wasm`, commit the JavaScript that the build writes.

## Rules

- **One home for everything.** Copied code and unused code fail the check.
- **Test what it does, not how it does it.** A test should fail when a user would
  notice that something broke, and only then. To find Rust code that could break without
  a test failing, run [`cargo mutants`](https://mutants.rs).
- **Write down big decisions.** Add a short page to `docs/decisions`.
