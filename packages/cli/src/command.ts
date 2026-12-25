/** What a command is, and how its help is written. */

/** An option, either with a value or without one. */
export interface Option {
  type: "string" | "boolean";
  short?: string;
  /** What its value stands for, such as `file`. */
  value?: string;
  about: string;
}

type OptionsOf<Known extends Record<string, Option>> = {
  [Name in keyof Known]?: { string: string; boolean: boolean }[Known[Name]["type"]];
};

export interface Command<Known extends Record<string, Option> = Record<string, Option>> {
  /** What to write after its name, such as `<song>`. */
  usage: string;
  /** What it does, in a line. */
  about: string;
  /** Anything else that is good to know. */
  details: string;
  options: Known;
  /** How many words it takes, at least and at most. */
  words: [number, number];
  run(words: string[], options: OptionsOf<Known>): Promise<void>;
}

/** A command whose code knows the types of its options. */
export function command<const Known extends Record<string, Option>>(
  command: Command<Known>,
): Command {
  return command;
}

const HELP = ["-h, --help", "Shows this help"] as const;

/** The help for all commands. */
export function overview(commands: Record<string, Command>): string {
  return `Moonliner renders songs that are written as code.

Usage: moonliner <command> [options]

Commands:
${table(Object.entries(commands).map(([name, { usage, about }]) => [`${name} ${usage}`, about]))}

Options:
${table([HELP, ["-v, --version", "Shows the version"]])}

\`moonliner <command> --help\` tells more about a command.`;
}

/** The help for one command. */
export function help(name: string, { usage, about, details, options }: Command): string {
  const rows = Object.entries(options).map(([option, { short, value, about }]) => [
    `${short ? `-${short}, ` : ""}--${option}${value ? ` <${value}>` : ""}`,
    about,
  ]);
  return `${about}.

Usage: moonliner ${name} ${usage} [options]

${details}

Options:
${table([...rows, HELP])}`;
}

/** Rows with two columns. */
export function table(rows: readonly (readonly string[])[]): string {
  const width = Math.max(...rows.map(([first = ""]) => first.length));
  return rows.map(([first = "", second]) => `  ${first.padEnd(width)}  ${second}`).join("\n");
}
