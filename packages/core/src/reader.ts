/** Reads the text that notes are written in. */

import type { Note } from "./generated/score.ts";
import type { Pattern } from "./pattern.ts";
import { beats, tick } from "./time.ts";

/** How far a slurred note lasts into the next one, in ticks. */
const SLUR = 30;

/** Swing can stretch a slur, but never to more than this. What overlaps longer isn't a slur. */
export const LONGEST_SLUR = 2 * SLUR;

/** What stands for a rest in other notations. */
const FOREIGN_RESTS = ["~", "_", "-", ".", "z", "R"];

/** A note, a chord or a rest, with all that is written next to it. */
const WORD = /^(\[[^\]]+\]|[^:@~[\]]+)(?::([^:@~]*(?:~[^:@~]+)*))?(?:@([^~]*))?(~?)$/;

/**
 * Reads notes, rests, bars, slurs and ties. `melody` in `text.ts` says how they are written. What a
 * name such as `C#4` stands for is up to `pitchesOf`, which returns its pitches, or says what is wrong
 * with it. Without a usual length, the first note needs one.
 */
export function read(
  caller: string,
  text: string,
  pitchesOf: (name: string) => number[] | string,
  usualLength?: number,
): Pattern {
  const notes: Note[] = [];
  const problems: string[] = [];
  const bars = new Bars();
  let [at, velocity] = [0, 0.8];
  let length = usualLength;
  /** The number of notes before the slur that is open. */
  let slur: number | undefined;
  /** The notes that last on in what comes next. */
  let tied: Note[] | undefined;

  const readNote = (word: string) => {
    const problem = (message: string, name = word) => {
      problems.push(`${bars.name}\`${name}\` ${message}`);
    };
    const parts = FOREIGN_RESTS.includes(word) ? [word, word] : WORD.exec(word);
    if (!parts) {
      problem("can't be read. Write a note, its length and its velocity, such as C4:8@0.6.");
      return;
    }
    const [, name = "", given, hardness, tie] = parts;
    if (given !== undefined) {
      length = readLength(given);
      if (!length) {
        problem("needs a note value after the colon, such as :4, :8., :16t or :2~8.");
        length = beats(1);
      }
    }
    if (length === undefined) {
      problem("is the first note, so it needs a length, such as :4.");
      length = beats(1);
    }
    if (hardness !== undefined) {
      velocity = hardness.trim() === "" ? Number.NaN : Number(hardness);
      if (!(velocity >= 0 && velocity <= 1)) problem("needs a velocity from 0 to 1 after the @.");
    }
    const names = name.startsWith("[") ? name.slice(1, -1).trim().split(/\s+/) : [name];
    const pitches = names.flatMap((name) => {
      if (name === "r" && names.length === 1) return [];
      const found = FOREIGN_RESTS.includes(name)
        ? "isn't a note. A rest is written as r."
        : pitchesOf(name);
      if (typeof found !== "string") return found;
      problem(found, name);
      return [];
    });
    let played = pitches.map((pitch): Note => ({ at, length: length ?? 0, pitch, velocity }));
    if (tied) {
      if (tied.map((note) => note.pitch).join() !== pitches.join()) {
        problem("comes after a tie, so it has to be the same note. A slur is written as (C4 D4).");
      }
      for (const note of tied) note.length += length;
      played = tied;
    } else {
      notes.push(...played);
    }
    tied = tie ? played : undefined;
    at += length;
  };

  const endSlur = (first: number) => {
    const last = notes.at(-1)?.at ?? 0;
    for (const note of notes.slice(first)) {
      if (note.at < last) note.length += SLUR;
    }
  };

  // A bar line, or a note with all that belongs to it. Only the notes in brackets have spaces.
  for (const token of text.match(/\||\(?\[[^\]]*\]?[^\s|]*|[^\s|]+/g) ?? []) {
    if (token === "|") {
      bars.end(at);
      continue;
    }
    const opens = token.startsWith("(");
    let word = opens ? token.slice(1) : token;
    // The symbol of a chord, such as Cm(maj7), can have a pair of its own.
    const closes = word.endsWith(")") && word.split(")").length > word.split("(").length;
    if (closes) word = word.slice(0, -1);
    if (opens) {
      if (slur !== undefined) {
        problems.push(`${bars.name}\`${token}\` starts a slur inside another.`);
      }
      slur = notes.length;
    }
    if (word) readNote(word);
    if (closes) {
      if (slur === undefined) {
        problems.push(`${bars.name}\`${token}\` ends a slur that never starts.`);
      } else endSlur(slur);
      slur = undefined;
    }
  }
  if (slur !== undefined) problems.push("a slur starts with ( but never ends.");
  if (tied) problems.push("the last note is tied with ~ to nothing.");
  if (at === 0) problems.push("there are no notes in the text.");
  const pickup = bars.finish(at, problems);
  report(caller, problems);
  return { length: at - pickup, notes: notes.map((note) => ({ ...note, at: note.at - pickup })) };
}

/** The ticks of a note value such as `4.`, `8t` or `2~8`. */
function readLength(text: string): number | undefined {
  let ticks = 0;
  for (const part of text.split("~")) {
    const [, value, dots = "", triplet] = /^(1|2|4|8|16|32|64)(\.{0,2})(t?)$/.exec(part) ?? [];
    if (!value) return undefined;
    // Each dot adds half of what was added before.
    const dotted = 2 - 1 / 2 ** dots.length;
    ticks += tick(beats(((4 / Number(value)) * dotted * (triplet ? 2 : 3)) / 3));
  }
  return ticks;
}

/** Finds bars that are too long or too short. A wrong length would shift all that comes after. */
export class Bars {
  private readonly lengths: number[] = [];
  private start = 0;

  /** Where notes are, for a message. */
  get name(): string {
    return this.lengths.length > 0 ? `bar ${this.lengths.length + 1}: ` : "";
  }

  end(at: number) {
    if (at > this.start) this.lengths.push(at - this.start);
    this.start = at;
  }

  /**
   * Ends the last bar, and adds what is wrong with the bars to the problems. Returns the length of the
   * pickup, which is a first bar that lasts less than half of the second. One that lasts longer is more
   * likely to be a mistake.
   */
  finish(end: number, problems: string[]): number {
    this.end(end);
    const [first = 0, second = first] = this.lengths;
    const pickup = first < second / 2 ? first : 0;
    const [usual, number] = pickup > 0 ? [second, 2] : [first, 1];
    for (const [i, length] of this.lengths.entries()) {
      if (i < number || tick(length) === tick(usual)) continue;
      const [found, wanted] = [length, usual].map((ticks) => ticks / beats(1));
      problems.push(`bar ${i + 1} lasts ${found} beats, but bar ${number} lasts ${wanted}.`);
    }
    return pickup;
  }
}

/** Throws an error with everything that is wrong, if there is anything. */
export function report(caller: string, problems: readonly string[]) {
  if (problems.length === 0) return;
  throw new Error([`${caller}:`, ...problems].join(problems.length > 1 ? "\n- " : " "));
}
