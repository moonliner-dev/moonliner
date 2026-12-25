import type { Description, Moves } from "@moonliner/engine";

/** What the end of a name says about its numbers. */
const UNITS: Readonly<Record<string, string>> = {
  Hz: " Hz",
  Db: " dB",
  Seconds: " seconds",
  Ticks: " ticks",
  Semitones: " semitones",
  Cents: " cents",
};

/** What is said about the way in which a number moves, unless it is the usual way. */
const MOVING: Readonly<Record<Moves, string>> = {
  evenly: "",
  byRatio: " Moves by ratio.",
  inTicks: " Follows the tempo.",
  never: " Can't move.",
};

/**
 * Says what a setting can be, such as `From 20 to 20000 Hz, usually 1000. Moves by ratio.` Editors
 * show the same words, because `bun run generate` writes them into the types.
 */
export function limits({ name, values }: Description["settings"][number]): string {
  if (values.kind === "recording") return "The id of a recording in the score.";
  if (values.kind === "choice") return `Usually "${values.options[0]}".`;
  const unit = Object.keys(UNITS).find((unit) => name.endsWith(unit)) ?? "";
  const { usual, lowest, highest, moves } = values;
  return `From ${lowest} to ${highest}${UNITS[unit] ?? ""}, usually ${usual}.${MOVING[moves]}`;
}
