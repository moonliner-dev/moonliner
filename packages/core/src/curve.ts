/** Values that move. */

import type { Curve, Ease, Key, Knob } from "./generated/score.ts";
import { type Span, tick } from "./time.ts";

/** The names of CSS for its usual curves. */
const EASES = {
  easeIn: [0.42, 0, 1, 1],
  easeOut: [0, 0, 0.58, 1],
  easeInOut: [0.42, 0, 0.58, 1],
} as const;

/**
 * How a value moves to the next key: `linear`, `hold` until it jumps, or a curve as in CSS, by name
 * or as the four numbers of `cubic-bezier()`.
 */
export type Easing =
  | "linear"
  | "hold"
  | keyof typeof EASES
  | readonly [x1: number, y1: number, x2: number, y2: number];

/** A time in ticks, the value at that time, and how it moves from there to the next one. */
export type CurvePoint = readonly [at: number, value: number, ease?: Easing];

/**
 * A value that moves from point to point. Give it to any knob in place of a number.
 *
 * Times count from the start of the song, as in `form.drop.start`, but in the `bend` and `gainDb` of
 * a note from the start of that note. Two points at the same time make it jump. Another curve can
 * stand in place of a point, and its points are then a part of this one.
 *
 * ```ts
 * curve([form.build.start, 200, "easeIn"], [form.build.end, 9000], wave(form.drop, sweep))
 * ```
 */
export function curve(...points: readonly (CurvePoint | Curve)[]): Curve {
  const keys = points.flatMap((point): Key[] => {
    if (!("length" in point)) return point.keys;
    const [at, value, ease] = point;
    return [{ at: tick(at), value, ...(ease && { ease: readEase(ease) }) }];
  });
  return { keys };
}

/** How a {@link wave} moves. */
export interface Wave {
  /** How long it takes to go from one value to the other and back, in ticks. */
  readonly cycle: number;
  /** The value that it starts with. */
  readonly from: number;
  /** The value that it reaches after half a cycle. */
  readonly to: number;
  /** How it moves. Usually as a sine wave. `linear` is a triangle, and `hold` jumps. */
  readonly ease?: Easing;
}

/** The bezier curve that is closest to half a cycle of a sine wave. */
const SINE: Ease = [0.3642, 0, 0.6358, 1];

/** A value that goes back and forth in time with the song, for as long as a section lasts. */
export function wave(span: Span, { cycle, from, to, ease = SINE }: Wave): Curve {
  if (!(cycle > 0)) throw new Error("wave: a cycle has to be longer than 0 ticks.");
  const halves = Math.ceil(((span.end - span.start) * 2) / cycle);
  // The last point is where the last half ends. A value that jumps would only jump again there.
  const points = Array.from({ length: ease === "hold" ? halves : halves + 1 }, (_, half) => {
    return [span.start + (half * cycle) / 2, half % 2 === 0 ? from : to, ease] as const;
  });
  const { keys } = curve(...points);
  return cutKeys(keys, span.end);
}

/** A knob without what comes after the end of the note that has it. */
export function cutCurve(knob: Knob, end: number): Knob {
  return typeof knob === "number" ? knob : cutKeys(knob.keys, end);
}

/** The value of a knob at a time. */
export function valueAt(knob: Knob, at: number): number {
  if (typeof knob === "number") return knob;
  const last = cutKeys(knob.keys, at).keys.at(-1);
  if (!last) throw new Error("curve: there has to be at least one point.");
  return last.value;
}

/** The curve up to a time, with a key there that has the value of the curve at that time. */
function cutKeys(keys: readonly Key[], end: number): Curve {
  const next = keys.findIndex((key) => key.at > end);
  const [before, after] = [keys[next - 1], keys[next]];
  const kept = keys.slice(0, next < 0 ? keys.length : next);
  if (!after) return { keys: kept };
  if (!before) return { keys: [{ at: end, value: after.value }] };
  if (before.at === end || before.ease === "hold") return { keys: kept };
  const [share, rise] = [(end - before.at) / (after.at - before.at), after.value - before.value];
  const { ease, height } = cutEase(before.ease ?? "linear", share);
  return {
    keys: [
      ...kept.slice(0, -1),
      { ...before, ...(ease && { ease }) },
      { at: end, value: before.value + rise * height },
    ],
  };
}

/** The first share of the way from one key to the next, and how high the value gets on it. */
function cutEase(ease: Ease, share: number): { ease?: Ease; height: number } {
  if (typeof ease === "string") return { height: share };
  const [x1, y1, x2, y2] = ease;
  let [low, high] = [0, 1];
  for (let step = 0; step < 50; step++) {
    const middle = (low + high) / 2;
    if (bezier(x1, x2, middle)[2] < share) low = middle;
    else high = middle;
  }
  const [firstX, secondX] = bezier(x1, x2, low);
  const [firstY, secondY, height] = bezier(y1, y2, low);
  const within = (part: number, whole: number) => (whole > 0 ? Math.min(1, part / whole) : 0);
  return {
    ease: [
      within(firstX, share),
      within(firstY, height),
      within(secondX, share),
      within(secondY, height),
    ],
    height,
  };
}

/**
 * Cuts one coordinate of a cubic bezier curve from 0 to 1 at a place on it, by the method of
 * [de Casteljau](https://en.wikipedia.org/wiki/De_Casteljau%27s_algorithm). Returns the two control
 * points of the part before the cut, and where it ends.
 */
function bezier(first: number, second: number, t: number): [number, number, number] {
  const mix = (a: number, b: number) => a + (b - a) * t;
  const [start, middle, end] = [mix(0, first), mix(first, second), mix(second, 1)];
  const [before, after] = [mix(start, middle), mix(middle, end)];
  return [start, before, mix(before, after)];
}

function readEase(ease: Easing): Ease {
  if (ease === "linear" || ease === "hold") return ease;
  const [x1, y1, x2, y2] = typeof ease === "string" ? EASES[ease] : ease;
  return [x1, y1, x2, y2];
}
