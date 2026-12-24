/**
 * Writes the TypeScript types for the score format, which is defined in `crates/score`.
 * With `--check`, only reports whether the written types are up to date.
 */

import { $ } from "bun";
import { compile } from "json-schema-to-typescript";

const schema = await $`cargo run --quiet --package moonliner-score --example schema`.json();
const types = await compile(schema, "Score", {
  additionalProperties: false,
  bannerComment: "// Generated from crates/score by `bun run generate`. Do not edit.",
  ignoreMinAndMaxItems: true,
});

const file = Bun.file(new URL("../src/generated/score.ts", import.meta.url));
if (!process.argv.includes("--check")) {
  await file.write(types);
} else if ((await file.text()) !== types) {
  console.error("The score types are out of date. Run `bun run generate`.");
  process.exit(1);
}
