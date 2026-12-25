import { type Description, type Descriptions, loadEngine } from "@moonliner/engine";
import { command, table } from "./command.ts";
import { limits } from "./limits.ts";
import { Mistake } from "./mistake.ts";

type Setting = Description["settings"][number];

/** The most settings that are described in full at once, which is about a page. */
const PAGE = 40;

export const sounds = command({
  usage: "[name] [text]",
  about: "Lists all instruments and effects, or the settings of one of them",
  details: `Every setting comes with its values, its usual value and what it does:

  moonliner sounds                 All instruments and effects
  moonliner sounds reverb          The settings of the reverb
  moonliner sounds synth filter1   Those of the synth with "filter1" in their names`,
  options: { json: { type: "boolean", about: "Prints it as JSON, for a program" } },
  words: [0, 2],
  async run([name, text = ""], { json }) {
    const descriptions = (await loadEngine()).describeSounds();
    if (name === undefined) {
      console.log(json ? JSON.stringify(descriptions) : all(descriptions));
      return;
    }
    const sound = find(descriptions, name);
    const settings = named(sound, text);
    if (json) console.log(JSON.stringify({ ...sound, settings }));
    else if (text === "" && settings.length > PAGE) console.log(summary(sound));
    else console.log(full({ ...sound, settings }));
  },
});

function all({ instruments, effects }: Descriptions): string {
  const rows = (sounds: Description[]) => table(sounds.map(({ name, about }) => [name, about]));
  return `Instruments:
${rows(instruments)}

Effects:
${rows(effects)}

\`moonliner sounds <name>\` lists the settings of one.`;
}

function find({ instruments, effects }: Descriptions, name: string): Description {
  const sounds = [...instruments, ...effects];
  const found = sounds.find((sound) => sound.name === name);
  if (found) return found;
  const names = sounds.map(({ name }) => name).join(", ");
  throw new Mistake(`there is no instrument or effect ${name}. There are ${names}`);
}

/** The settings of a sound that have a text in their names. */
function named({ name, settings }: Description, text: string): Setting[] {
  const found = settings.filter((setting) => {
    return setting.name.toLowerCase().includes(text.toLowerCase());
  });
  if (found.length === 0) throw new Mistake(`${name} has no setting with "${text}" in its name`);
  return found;
}

/** A sound with everything about its settings. */
function full(sound: Description): string {
  const settings = sound.settings.map((setting) => `  ${values(setting)}\n      ${setting.about}`);
  return `${title(sound)}\n\n${settings.join("\n")}`;
}

/**
 * A sound with more settings than anybody reads at once. The synth has nearly 200, but more than
 * half of them only say how far one thing moves another, such as `lfo1ToLevel`.
 */
function summary(sound: Description): string {
  const { name, settings } = sound;
  const lines: string[] = [];
  const moves: { mover: string; target: string }[] = [];
  let before = "";
  for (const setting of settings) {
    const [, mover, target] = setting.name.match(/^([a-z]+\d?)To([A-Z]\w*)$/) ?? [];
    if (mover && target) {
      moves.push({ mover, target: target.charAt(0).toLowerCase() + target.slice(1) });
      continue;
    }
    // Settings that belong together start with the same word.
    const word = setting.name.match(/^[a-z]+\d?/)?.[0] ?? "";
    const isGroup = settings.filter((other) => other.name.startsWith(word)).length > 2;
    if (word !== before && isGroup) lines.push("");
    before = word;
    lines.push(`  ${values(setting)}`);
  }

  const movers = [...new Set(moves.map(({ mover }) => mover))];
  const targets = Map.groupBy(new Set(moves.map(({ target }) => target)), (target) => {
    const its = moves.filter((move) => move.target === target).map(({ mover }) => mover);
    return movers.filter((mover) => its.includes(mover)).join(", ");
  });
  const moved = [...targets].map(
    ([movers, targets]) => `  ${movers}:\n      ${targets.join(", ")}`,
  );
  return `${title(sound)}

${lines.join("\n").replace(/^\n/, "")}

The other settings say how far one thing moves another, such as \`lfo1ToLevel\`:

${moved.join("\n")}

\`moonliner sounds ${name} <text>\` tells what each setting with that text in its name does.`;
}

function title({ name, about, takesSidechain, needsSidechain }: Description): string {
  const sidechain = `
It ${needsSidechain ? "has to" : "can"} listen to another track: \`sidechain: "kick"\`.`;
  return `${name}: ${about}${takesSidechain ? sidechain : ""}
A number can move along a curve, unless it says otherwise.`;
}

/** A setting and what it can be, such as `mix: From 0 to 1, usually 1.` */
function values(setting: Setting): string {
  const { name, values } = setting;
  const options = values.kind === "choice" ? `${values.options.join(", ")}. ` : "";
  return `${name}: ${options}${limits(setting)}`;
}
