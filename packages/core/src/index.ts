export { type CurvePoint, curve, type Easing, type Wave, wave } from "./curve.ts";
export type * from "./generated/multisample.ts";
export type * from "./generated/score.ts";
export * from "./generated/sounds.ts";
export {
  at,
  change,
  cut,
  fill,
  gate,
  type Humanize,
  humanize,
  join,
  louder,
  type Pattern,
  type Placed,
  repeat,
  stack,
  strum,
  swing,
  transpose,
} from "./pattern.ts";
export { audioTrack, bus, type Mix, type Song, song, track } from "./song.ts";
export { effect, instrument, multisample, type Sidechain } from "./sounds.ts";
export { arpeggio, chords, degrees, melody, pitch, steps } from "./text.ts";
export {
  bars,
  beats,
  type Layout,
  type LayoutSection,
  layout,
  type SectionLength,
  type Span,
  type TimeSignature,
} from "./time.ts";
