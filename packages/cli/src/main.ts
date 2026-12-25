#!/usr/bin/env node
import { parseArgs } from "node:util";
import packageJson from "../package.json" with { type: "json" };
import { check } from "./check.ts";
import { type Command, help, overview } from "./command.ts";
import { Mistake, WrongUsage } from "./mistake.ts";
import { render } from "./render.ts";
import { sounds } from "./sounds.ts";
import { failed } from "./terminal.ts";

const commands: Record<string, Command> = { check, render, sounds };

async function main([name, ...rest]: string[]): Promise<void> {
  if (name === undefined || name === "help" || name === "--help" || name === "-h") {
    console.log(overview(commands));
    return;
  }
  if (name === "--version" || name === "-v") {
    console.log(packageJson.version);
    return;
  }
  const command = Object.hasOwn(commands, name) ? commands[name] : undefined;
  if (!command) {
    const names = Object.keys(commands).join(", ");
    throw new WrongUsage(`there is no command ${name}, only ${names}`);
  }
  const { words, options } = parse(command, rest);
  if (options.help) {
    console.log(help(name, command));
    return;
  }
  const [least, most] = command.words;
  if (words.length < least || words.length > most) {
    throw new WrongUsage(
      `write \`moonliner ${name} ${command.usage}\`. \`moonliner ${name} --help\` tells more`,
    );
  }
  await command.run(words, options);
}

function parse(command: Command, args: string[]) {
  try {
    const { positionals, values } = parseArgs({
      args,
      allowPositionals: true,
      options: { ...command.options, help: { type: "boolean", short: "h" } },
    });
    return { words: positionals, options: values };
  } catch (error) {
    throw new WrongUsage(error instanceof Error ? error.message : String(error));
  }
}

try {
  await main(process.argv.slice(2));
} catch (error) {
  // Anything that isn't a mistake of the user is one of Moonliner, and its stack helps to find it.
  failed(error instanceof Mistake ? error.message : error);
  process.exitCode = error instanceof WrongUsage ? 2 : 1;
}
