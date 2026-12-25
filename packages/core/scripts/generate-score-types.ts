/**
 * Writes the TypeScript types for the score format, which is defined in `crates/score`.
 * With `--check`, only reports whether the written types are up to date.
 */

import { $ } from "bun";
import { compile } from "json-schema-to-typescript";

/**
 * Moves each reference that has a description of its own into an `allOf`. The compiler would
 * otherwise write out the type again for each of them. The rest, such as a default value, has no
 * place in a TypeScript type.
 */
function keepReference(_key: string, value: unknown) {
  if (typeof value !== "object" || value === null) return value;
  if (!("$ref" in value && "description" in value)) return value;
  return { description: value.description, allOf: [{ $ref: value.$ref }] };
}

const text = await $`cargo run --quiet --package moonliner-score --example schema`.text();
const schema = JSON.parse(text, keepReference);
const types = await compile(schema, "Score", {
  additionalProperties: false,
  bannerComment: "// Generated from crates/score by `bun run generate`. Do not edit.",
});

const file = Bun.file(new URL("../src/generated/score.ts", import.meta.url));
if (!process.argv.includes("--check")) {
  await file.write(types);
} else if ((await file.text()) !== types) {
  console.error("The score types are out of date. Run `bun run generate`.");
  process.exit(1);
}
