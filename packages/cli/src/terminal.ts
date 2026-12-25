/**
 * What is said while a command works. All of it goes to the standard error, so that the standard
 * output has only what was asked for.
 */

import { styleText } from "node:util";

/** How wide the bar is, in letters. */
const BAR = 30;

/** How often the bar moves, and how often a line is written where there is no terminal. */
const BAR_MILLISECONDS = 100;
const LINE_MILLISECONDS = 5000;

const isTerminal = process.stderr.isTTY === true;

/** Shows how far something is that can take a while. A terminal gets a bar, and a log gets lines. */
export class Progress {
  readonly #label: string;
  #shown = performance.now();

  constructor(label: string) {
    this.#label = label;
  }

  /** Takes how much is done, from 0 to 1. */
  show(done: number): void {
    const now = performance.now();
    if (now - this.#shown < (isTerminal ? BAR_MILLISECONDS : LINE_MILLISECONDS)) return;
    this.#shown = now;
    const percent = `${Math.floor(done * 100)}%`;
    if (isTerminal) {
      const bar = "█".repeat(Math.round(done * BAR)).padEnd(BAR, "░");
      process.stderr.write(`\r${this.#label} ${bar} ${percent.padStart(4)}`);
    } else {
      process.stderr.write(`${this.#label} ${percent}\n`);
    }
  }

  /** Takes the bar away. */
  end(): void {
    if (isTerminal) process.stderr.write("\r\x1b[K");
  }
}

export function done(message: string): void {
  console.error(`${styleText("green", "done:", { stream: process.stderr })} ${message}`);
}

export function failed(error: unknown): void {
  console.error(styleText("red", "error:", { stream: process.stderr }), error);
}
