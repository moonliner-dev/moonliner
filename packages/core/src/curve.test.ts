import { expect, test } from "bun:test";
import { curve, cutCurve, valueAt } from "./curve.ts";
import { type Curve, type Easing, wave } from "./index.ts";

/** The points of a CSS curve, from its definition. */
function* css([x1, y1, x2, y2]: readonly [number, number, number, number]) {
  for (let t = 0; t <= 1; t += 1 / 64) {
    const along = (a: number, b: number) =>
      3 * (1 - t) ** 2 * t * a + 3 * (1 - t) * t ** 2 * b + t ** 3;
    yield { x: along(x1, x2), y: along(y1, y2) };
  }
}

test("a value moves as in CSS", () => {
  const eases: [Easing, [number, number, number, number]][] = [
    ["linear", [0, 0, 1, 1]],
    ["easeIn", [0.42, 0, 1, 1]],
    ["easeOut", [0, 0, 0.58, 1]],
    ["easeInOut", [0.42, 0, 0.58, 1]],
    [
      [0.5, 0, 0.8, 0.6],
      [0.5, 0, 0.8, 0.6],
    ],
  ];
  for (const [ease, numbers] of eases) {
    const moving = curve([1000, -20, ease], [3000, 60]);
    for (const { x, y } of css(numbers)) {
      expect(valueAt(moving, 1000 + 2000 * x)).toBeCloseTo(-20 + 80 * y, 6);
    }
  }
});

test("a curve keeps its shape when its end is cut off", () => {
  const swell = curve(
    [0, -14, [0.5, 0, 0.8, 0.8]],
    [1000, 3, "easeOut"],
    [2000, -8, "hold"],
    [3000, 0],
  );
  for (const end of [400, 1000, 1700, 2500, 4000]) {
    const cut = cutCurve(swell, end) as Curve;
    expect(Math.max(...cut.keys.map((key) => key.at))).toBeLessThanOrEqual(end);
    for (let at = 0; at <= end; at += 50)
      expect(valueAt(cut, at)).toBeCloseTo(valueAt(swell, at), 6);
  }
});

test("a curve that starts after the end leaves its first value", () => {
  expect(valueAt(cutCurve(curve([500, 3], [900, 9]), 200), 200)).toBe(3);
});

test("the points of a curve are on whole ticks", () => {
  expect(curve([0.4, 1], [99.6, 2]).keys.map(({ at }) => at)).toEqual([0, 100]);
});

test("a wave is a sine wave in time with the song", () => {
  // It ends in the middle of a turn.
  const span = { start: 3840, end: 3840 + 960 * 7 - 300 };
  const moving = wave(span, { cycle: 1920, from: 200, to: 800 });
  for (let at = span.start; at <= span.end; at += 60) {
    const sine = 500 - 300 * Math.cos((2 * Math.PI * (at - span.start)) / 1920);
    expect(Math.abs(valueAt(moving, at) - sine)).toBeLessThan(0.2);
  }
  expect(moving.keys.at(-1)?.at).toBe(span.end);
});

test("a wave that holds jumps from one value to the other", () => {
  const gate = wave({ start: 0, end: 1920 }, { cycle: 960, from: 0, to: -60, ease: "hold" });
  expect([0, 479, 480, 959, 960, 1440, 5000].map((at) => valueAt(gate, at))).toEqual([
    0, 0, -60, -60, 0, -60, -60,
  ]);
  expect(() => wave({ start: 0, end: 1920 }, { cycle: 0, from: 0, to: 1 })).toThrow("wave: ");
});

test("curves join into one", () => {
  const span = { start: 960, end: 2880 };
  const all = curve([0, 1], [960, 5], wave(span, { cycle: 1920, from: 5, to: 7 }), [2880, 0]);
  expect([0, 960, 1920, 2879].map((at) => Math.round(valueAt(all, at)))).toEqual([1, 5, 7, 5]);
  expect(valueAt(all, 2880)).toBe(0);
});
