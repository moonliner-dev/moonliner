import { expect, test } from "bun:test";
import type { Sounds } from "./index";

type Synth = Sounds["instruments"]["synth"];

test("the types know the settings of a sound", () => {
  const swell = { keys: [{ at: 0, value: 0.1 }] };
  const right = { attackSeconds: swell, releaseSeconds: 0.2 } satisfies Synth;
  // @ts-expect-error The name is misspelt.
  const misspelt = { atackSeconds: 0.1 } satisfies Synth;
  // @ts-expect-error A knob takes a number or a curve.
  const text = { attackSeconds: "fast" } satisfies Synth;
  expect([right, misspelt, text]).toBeDefined();
});
