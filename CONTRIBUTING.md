# Contributing

## Set up

You need [Rust](https://rustup.rs), [Bun](https://bun.sh) and
[REUSE](https://reuse.software). Then run:

```bash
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
  title becomes the commit message on `main`. CI checks it.

## Changing the score format

The format is defined in `crates/score` and nowhere else. After a change, run
`bun run generate` to update the TypeScript types, and commit the result.

## Rules

- **One home for everything.** Copied code and unused code fail the check.
- **Test what it does, not how it does it.** A test should fail when a user would
  notice that something broke, and only then. To find Rust code that could break without
  a test failing, run [`cargo mutants`](https://mutants.rs).
- **Write down big decisions.** Add a short page to `docs/decisions`.
