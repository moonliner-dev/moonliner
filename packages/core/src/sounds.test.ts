import { expect, test } from "bun:test";
import { compressor, duck, effect, instrument, multisample, sampler, synth } from "./index.ts";

test("a wrong setting is an error in the editor", () => {
  const swell = { keys: [{ at: 0, value: 0.1 }] };
  synth({ attackSeconds: swell, releaseSeconds: 0.2 });
  // @ts-expect-error The name is misspelt.
  synth({ atackSeconds: 0.1 });
  // @ts-expect-error A knob takes a number or a curve.
  synth({ attackSeconds: "fast" });
  // @ts-expect-error There is no such wave.
  synth({ aTable: "sawtooth" });
  // @ts-expect-error A ducker does nothing without a track that it listens to.
  duck({ depthDb: 6 });
  // @ts-expect-error A sampler needs a recording.
  sampler();
  // @ts-expect-error All instruments that are made of recordings have the same settings.
  multisample("owner/piano", { atackSeconds: 0.1 });
  // @ts-expect-error A synth hears nothing.
  synth({ sidechain: "kick" });
  // @ts-expect-error No setting is a list.
  instrument("owner/organ", { drawbars: [8, 4] });
});

test("a sidechain is not a setting", () => {
  expect(compressor({ sidechain: "kick", ratio: 3 })).toEqual({
    name: "compressor",
    sidechain: "kick",
    settings: { ratio: 3 },
  });
  expect(effect("owner/crusher", { sidechain: "kick" })).toEqual({
    name: "owner/crusher",
    sidechain: "kick",
  });
});
