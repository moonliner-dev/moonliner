import { expect, test } from "bun:test";
import { bars, beats, layout } from "./index.ts";

test("sections follow each other, and move when one before them changes", () => {
  const places = (build: number) => {
    const form = layout({ intro: 4, build, drop: 8 });
    return [form.build.start, form.drop.start, form.drop.end].map((ticks) => ticks / bars(1));
  };
  expect(places(8)).toEqual([4, 12, 20]);
  expect(places(4)).toEqual([4, 8, 16]);
});

test("a bar is as long as its time signature says", () => {
  const form = layout({ verse: 8, bridge: { bars: 2, meter: "7/8" } }, "3/4");
  // In quarter notes.
  expect(form.verse.length / 960).toBe(24);
  expect(form.bridge.length / 960).toBe(7);
  expect(bars(2, "7/8")).toBe(form.bridge.length);
});

test("sections are on whole ticks, and parts of a bar add up to it", () => {
  const form = layout({ short: 1 / 7, long: 6 / 7 });
  expect([form.short.end, form.long.end]).toEqual([549, bars(1)]);
  expect(7 * beats(4 / 7)).toBeCloseTo(bars(1), 6);
});

test("explains a layout that can't be meant", () => {
  expect(() => layout({ drop: bars(8) })).toThrow("layout: `drop` lasts 30720 bars.");
  expect(() => layout({ drop: 0 })).toThrow("layout: `drop` lasts 0 bars.");
  expect(() => layout({ 1: 8 })).toThrow("the name of a section can't be a number");
  expect(() => layout({})).toThrow("at least one section");
});
