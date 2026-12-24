# 2. Define the score format in Rust

Date: 2026-12-24

## Context

TypeScript writes scores and Rust plays them. If each language had its own
definition, the two would drift apart.

## Decision

The format is defined once, as Rust types in `crates/score`. A JSON Schema is made
from those types, and the TypeScript types are made from the schema. CI fails if the
generated file is out of date.

## Consequences

- The format, its limits and its checks all change in one crate.
- TypeScript can't express every rule, such as the range of a number or the order of
  notes. The descriptions state them, and Rust checks them when it reads a score.
- Changing the format needs a Rust toolchain, even for people who only use TypeScript.
