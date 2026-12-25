/**
 * Writes the TypeScript types that follow from the Rust crates: the score format from
 * `crates/score`, and from `crates/sounds` the settings of every instrument and effect, and the
 * format of an instrument that is made of many recordings. With `--check`, only reports whether
 * the written types are up to date.
 */

import { $ } from "bun";
import { compile, type JSONSchema } from "json-schema-to-typescript";

interface Description {
  name: string;
  about: string;
  settings: { name: string; about: string; values: Values }[];
}

type Values =
  | { kind: "number"; usual: number; lowest: number; highest: number; moves: keyof typeof moving }
  | { kind: "choice"; options: string[] }
  | { kind: "recording" };

/** What is said about the way in which a number moves, unless it is the usual way. */
const moving = {
  evenly: "",
  byRatio: " Moves by ratio.",
  inTicks: " Follows the tempo.",
  never: " Can't move.",
};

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

function settingSchema(about: string, values: Values): JSONSchema {
  if (values.kind === "recording") {
    return { description: `${about} The id of a recording in the score.`, type: "string" };
  }
  if (values.kind === "choice") {
    const [usual] = values.options;
    return { description: `${about} Usually "${usual}".`, enum: values.options };
  }
  const { usual, lowest, highest, moves } = values;
  return {
    description: `${about} From ${lowest} to ${highest}, usually ${usual}.${moving[moves]}`,
    tsType: moves === "never" ? "number" : "Knob",
  };
}

/** An object with the settings of each sound under its name. */
function settingsSchema(description: string, sounds: Description[]): JSONSchema {
  const settings = sounds.map((sound) => {
    if (sound.settings.length === 0) {
      // Any value at all would fit an empty object type.
      return [sound.name, { description: sound.about, tsType: "Record<string, never>" }];
    }
    const properties = sound.settings.map(({ name, about, values }) => [
      name,
      settingSchema(about, values),
    ]);
    const required = sound.settings.filter(({ values }) => values.kind === "recording");
    return [
      sound.name,
      {
        description: sound.about,
        properties: Object.fromEntries(properties),
        required: required.map(({ name }) => name),
      },
    ];
  });
  return {
    description,
    properties: Object.fromEntries(settings),
    required: sounds.map(({ name }) => name),
  };
}

async function write(name: string, crate: string, schema: JSONSchema, imports = "") {
  const types = await compile(schema, "", {
    additionalProperties: false,
    bannerComment: `// Generated from crates/${crate} by \`bun run generate\`. Do not edit.${imports}`,
  });
  const file = Bun.file(new URL(`../src/generated/${name}.ts`, import.meta.url));
  if (!process.argv.includes("--check")) {
    await file.write(types);
  } else if (!(await file.exists()) || (await file.text()) !== types) {
    console.error(`The types in ${name}.ts are out of date. Run \`bun run generate\`.`);
    process.exitCode = 1;
  }
}

const score = await $`cargo run --quiet --package moonliner-score --example schema`.text();
await write("score", "score", JSON.parse(score, keepReference));

const described = await $`cargo run --quiet --package moonliner-sounds --example describe`.text();
const { instruments, effects, multisample } = JSON.parse(described, keepReference);
await write("multisample", "sounds", multisample);

const sounds: JSONSchema = {
  title: "Sounds",
  description:
    'The settings of everything that comes with Moonliner, such as `Sounds["instruments"]["synth"]`.',
  properties: {
    instruments: settingsSchema("The instruments, by name.", instruments),
    effects: settingsSchema("The effects, by name.", effects),
  },
  required: ["instruments", "effects"],
};
await write("sounds", "sounds", sounds, '\n\nimport type { Knob } from "./score";');
