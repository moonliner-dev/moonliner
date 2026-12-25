/** Musical lengths and places, in ticks. */

import type { Meter } from "./generated/score.ts";

/** A time signature, such as `3/4`. */
export type TimeSignature = `${number}/${Meter["unit"]}`;

/** A stretch of the song, in ticks from its start. */
export interface Span {
  readonly start: number;
  readonly end: number;
}

/** Where a section of the song is. */
export interface LayoutSection extends Span {
  readonly length: number;
  readonly meter: TimeSignature;
}

/** The sections of a song by name, one after the other. */
export type Layout<Name extends string = string> = Readonly<Record<Name, LayoutSection>>;

/** How many bars a section lasts, and its time signature if it isn't the one of the song. */
export type SectionLength = number | { readonly bars: number; readonly meter: TimeSignature };

/** Nobody writes a section of this many bars, so it must be a number of ticks. */
const TOO_MANY_BARS = 960;

/**
 * The length of some beats in ticks. A beat is a quarter note in every time signature, as in the
 * tempo: `beats(1 / 2)` is an eighth note, `beats(1.5)` a dotted quarter note and `beats(1 / 3)` an
 * eighth note of a triplet.
 *
 * It isn't rounded, so that seven times `beats(4 / 7)` is a bar. The song puts everything on whole
 * ticks at the end.
 */
export function beats(count: number): number {
  return count * 960;
}

/** The length of some bars in ticks. Name the time signature if it isn't 4/4: `bars(2, "3/4")`. */
export function bars(count: number, meter: TimeSignature = "4/4"): number {
  const { beats: beatsInBar, unit } = readMeter(meter);
  return beats((count * beatsInBar * 4) / unit);
}

/**
 * Lays out the sections of a song one after the other, each with its length in bars.
 *
 * Everything else takes its place from here, as in `form.drop.start` or
 * `form.drop.start + bars(2)`, so that it moves along when the length of a section changes.
 *
 * ```ts
 * const form = layout({ intro: 4, drop: 8, outro: 4 });
 * const waltz = layout({ verse: 16, bridge: { bars: 4, meter: "4/4" } }, "3/4");
 * ```
 */
export function layout<Name extends string>(
  sections: Readonly<Record<Name, SectionLength>>,
  meter: TimeSignature = "4/4",
): Layout<Name> {
  let start = 0;
  const placed = Object.entries<SectionLength>(sections).map(([name, given]) => {
    const section = typeof given === "number" ? { bars: given, meter } : given;
    if (!(section.bars > 0 && section.bars < TOO_MANY_BARS)) {
      throw new Error(
        `layout: \`${name}\` lasts ${section.bars} bars. Give the number of bars, such as 8.`,
      );
    }
    if (/^\d+$/.test(name)) {
      // JavaScript puts such names in front of all others.
      throw new Error(`layout: the name of a section can't be a number, such as \`${name}\`.`);
    }
    const length = tick(bars(section.bars, section.meter));
    const place = { start, end: start + length, length, meter: section.meter };
    start = place.end;
    return [name, place];
  });
  if (start === 0) throw new Error("layout: a song needs at least one section.");
  return Object.fromEntries(placed);
}

/**
 * The whole tick that is closest to a time. Two sums that should be the same can differ in their last
 * digits, which are cut off first, so that they end up on the same tick.
 */
export function tick(time: number): number {
  return Math.round(Math.round(time * 1e6) / 1e6);
}

/** The two numbers of a time signature. */
export function readMeter(meter: TimeSignature): Omit<Meter, "at"> {
  const [beats, unit] = meter.split("/").map(Number);
  return { beats, unit } as Omit<Meter, "at">;
}
