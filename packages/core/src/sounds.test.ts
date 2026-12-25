import { expect, test } from "bun:test";
import type { Sounds } from "./index";

type Tone = Sounds["instruments"]["tone"];

test("the types know the settings of a sound", () => {
  const swell = { keys: [{ at: 0, value: 0.1 }] };
  const right = { attackSeconds: swell, releaseSeconds: 0.2 } satisfies Tone;
  // @ts-expect-error The name is misspelt.
  const misspelt = { atackSeconds: 0.1 } satisfies Tone;
  // @ts-expect-error A knob takes a number or a curve.
  const text = { attackSeconds: "fast" } satisfies Tone;
  expect([right, misspelt, text]).toBeDefined();
});
