/**
 * Writes the TypeScript that follows from the Rust crates: the types of the score format from
 * `crates/score`, and from `crates/sounds` a function for every instrument and effect with the types
 * of its settings, and the format of an instrument that is made of many recordings. What the engine
 * tells about a song comes from `crates/player`. With `--check`, only reports whether what is written
 * is up to date.
 */

import { $ } from "bun";
import { compile, type JSONSchema } from "json-schema-to-typescript";
import type { Description, Moves, Values } from "../packages/engine/src/generated/told.ts";

/** What is said about the way in which a number moves, unless it is the usual way. */
const moving: Readonly<Record<Moves, string>> = {
  evenly: "",
  byRatio: " Moves by ratio.",
  inTicks: " Follows the tempo.",
  never: " Can't move.",
};

/** What the end of a name says about its numbers. */
const UNITS: Readonly<Record<string, string>> = {
  Hz: " Hz",
  Db: " dB",
  Seconds: " seconds",
  Ticks: " ticks",
  Semitones: " semitones",
  Cents: " cents",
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

function settingSchema({ name, about, values }: Description["settings"][number]): JSONSchema {
  if (values.kind === "recording") {
    return { description: `${about} The id of a recording in the score.`, type: "string" };
  }
  if (values.kind === "choice") {
    const [usual] = values.options;
    return { description: `${about} Usually "${usual}".`, enum: values.options };
  }
  const { usual, lowest, highest, moves } = values;
  const unit = Object.keys(UNITS).find((unit) => name.endsWith(unit)) ?? "";
  const range = `From ${lowest} to ${highest}${UNITS[unit] ?? ""}, usually ${usual}.`;
  return {
    description: `${about} ${range}${moving[moves]}`,
    tsType: moves === "never" ? "number" : "Knob",
  };
}

/** An object with the settings of a sound. */
function soundSchema({ about, settings }: Description): JSONSchema {
  if (settings.length === 0) {
    // Any value at all would fit an empty object type.
    return { description: about, tsType: "Record<string, never>" };
  }
  const properties = settings.map((setting) => [setting.name, settingSchema(setting)]);
  return {
    description: about,
    properties: Object.fromEntries(properties),
    required: settings.filter(needsValue).map(({ name }) => name),
  };
}

function needsValue({ values }: { values: Values }): boolean {
  return values.kind === "recording";
}

/** An object with the settings of each sound under its name. */
function soundsSchema(description: string, sounds: Description[]): JSONSchema {
  return {
    description,
    properties: Object.fromEntries(sounds.map((sound) => [sound.name, soundSchema(sound)])),
    required: sounds.map(({ name }) => name),
  };
}

/** A function for each sound, which a song calls with the settings that it changes. */
function functions(kind: "instrument" | "effect", sounds: Description[]): string {
  const written = sounds.map(({ name, about, settings, takesSidechain, needsSidechain }) => {
    const sidechain = needsSidechain ? " & Required<Sidechain>" : " & Sidechain";
    const type = `Sounds["${kind}s"]["${name}"]${takesSidechain ? sidechain : ""}`;
    const isNeeded = needsSidechain || settings.some(needsValue);
    const given = isNeeded ? `settings: ${type}` : `settings?: ${type}`;
    return `
/**
 * ${about}
 */
export function ${name}(${given}) {
  return ${kind}("${name}", settings);
}
`;
  });
  return written.join("");
}

async function write(path: string, crate: string, schema: JSONSchema, imports = "", code = "") {
  const types = await compile(schema, "", {
    additionalProperties: false,
    bannerComment: `// Generated from crates/${crate} by \`bun run generate\`. Do not edit.${imports}`,
  });
  const text = types + code;
  const file = Bun.file(new URL(`../packages/${path}`, import.meta.url));
  if (!process.argv.includes("--check")) {
    await file.write(text);
  } else if (!(await file.exists()) || (await file.text()) !== text) {
    console.error(`${path} is out of date. Run \`bun run generate\`.`);
    process.exitCode = 1;
  }
}

const score = await $`cargo run --quiet --package moonliner-score --example schema`.text();
await write("core/src/generated/score.ts", "score", JSON.parse(score, keepReference));

const described = await $`cargo run --quiet --package moonliner-sounds --example describe`.text();
const { instruments, effects, multisample, recorded } = JSON.parse(described, keepReference);
await write("core/src/generated/multisample.ts", "sounds", multisample);

const sounds: JSONSchema = {
  title: "Sounds",
  description:
    'The settings of everything that comes with Moonliner, such as `Sounds["instruments"]["synth"]`.',
  properties: {
    instruments: soundsSchema("The instruments, by name.", instruments),
    effects: soundsSchema("The effects, by name.", effects),
    multisample: soundSchema(recorded),
  },
  required: ["instruments", "effects", "multisample"],
};
const imports = `

import { effect, instrument, type Sidechain } from "../sounds.ts";
import type { Knob } from "./score.ts";`;
const code = functions("instrument", instruments) + functions("effect", effects);
await write("core/src/generated/sounds.ts", "sounds", sounds, imports, code);

const told = await $`cargo run --quiet --package moonliner-player --example told`.text();
// The comments are for Rust, which has `None` for `null`, and links to its own code.
const readable = told.replaceAll("`None`", "`null`").replace(/\[(`\w+`)\]\([\w:]+\)/g, "$1");
await write("engine/src/generated/told.ts", "player", JSON.parse(readable, keepReference));
