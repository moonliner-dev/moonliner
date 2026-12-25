/** The song, its tracks and its mixer. */

import type {
  AudioTrack,
  Bus,
  Channel,
  Clip,
  Instrument,
  Knob,
  Master,
  Meter,
  Score,
  Track,
} from "./generated/score.ts";
import { finish, type Pattern, type Placed } from "./pattern.ts";
import { type Layout, readMeter, tick } from "./time.ts";

/** The way of a sound through the mixer, which is a {@link Channel} with shorter sends. */
export interface Mix extends Omit<Channel, "sends"> {
  /** The buses that get a copy of the sound, each with its volume in decibels: `{ hall: -12 }`. */
  sends?: Readonly<Record<string, Knob>>;
}

/** Everything that a song is made of. */
export interface Song {
  /** The name of the song. */
  title: string;
  /** Quarter notes per minute, from 20 to 400. */
  tempo: Knob;
  /** The sections of the song. It ends with the last of them. */
  layout: Layout;
  /** Moments that something outside the song can line up with: `{ logo: form.drop.start }`. */
  markers?: Readonly<Record<string, number>>;
  /** The audio files that the song uses, each with an id: `{ rain: "sounds/rain.wav" }`. */
  recordings?: Readonly<Record<string, string>>;
  tracks?: Track[];
  audioTracks?: AudioTrack[];
  buses?: Bus[];
  /** What happens to the whole mix at the end. */
  master?: Master;
}

/**
 * Puts a song together. The result is a score, which is plain data: what a song file exports, what
 * is saved as JSON, and what the engine plays.
 *
 * Notes that are held over the end of the song stop there.
 */
export function song({ layout, tracks = [], markers = {}, recordings = {}, ...rest }: Song): Score {
  const sections = Object.entries(layout);
  const length = Math.max(...sections.map(([, section]) => section.end));
  const meter: Meter[] = [];
  let before: string | undefined;
  for (const [, section] of sections) {
    if (section.meter !== before) meter.push({ at: section.start, ...readMeter(section.meter) });
    before = section.meter;
  }
  return rounded({
    version: 1,
    length,
    meter,
    sections: sections.map(([name, section]) => ({ at: section.start, name })),
    markers: Object.entries(markers).map(([name, at]) => ({ at: tick(at), name })),
    recordings: Object.entries(recordings).map(([id, file]) => ({ id, file })),
    tracks: tracks.map((track) => ({ ...track, notes: finish(track, length) })),
    ...rest,
  });
}

/**
 * Rounds every number to twelve digits. `Math.log10`, `Math.sin` and `**` can end in another last
 * digit in Node than in Bun, and the same song has to give the same score in both.
 */
function rounded(score: Score): Score {
  return JSON.parse(JSON.stringify(score), (_, value) => {
    return typeof value === "number" ? Number(value.toPrecision(12)) : value;
  });
}

/**
 * A track: an instrument, the notes that it plays, and its way through the mixer.
 *
 * ```ts
 * track("bass", synth({ aTable: "saw" }), fill(form.drop, line), {
 *   effects: [distortion({ driveDb: 6 })], gainDb: -6, pan: -0.2, sends: { hall: -12 }, output: "low",
 * })
 * ```
 *
 * Several patterns in a list play at the same time. If two notes start together at the same pitch,
 * only the first one in the list is kept, because a key can't be struck twice at once.
 *
 * @param id Lowercase letters and digits, with hyphens between them. No other track or bus has it.
 */
export function track(
  id: string,
  instrument: Instrument,
  notes: Pattern | Placed | readonly (Pattern | Placed)[],
  mix: Mix = {},
): Track {
  const patterns = "notes" in notes ? [notes] : notes;
  const all = patterns.flatMap((pattern) => pattern.notes);
  return { id, instrument, notes: all, channel: channel(mix) };
}

/**
 * A track that plays recordings as they are. Each clip says where it starts, how long it lasts, and
 * the id of its recording: `{ at: form.intro.start, length: bars(4), recording: "rain" }`.
 */
export function audioTrack(id: string, clips: readonly Clip[], mix: Mix = {}): AudioTrack {
  const whole = clips.map((clip) => {
    const at = tick(clip.at);
    return { ...clip, at, length: tick(clip.at + clip.length) - at };
  });
  return { id, clips: whole.sort((a, b) => a.at - b.at), channel: channel(mix) };
}

/**
 * A place in the mixer where sounds come together, by `output` or by `sends`:
 * `bus("hall", { effects: [reverb({ mix: 1 })] })`.
 */
export function bus(id: string, mix: Mix = {}): Bus {
  return { id, channel: channel(mix) };
}

function channel({ sends, ...rest }: Mix): Channel {
  if (!sends) return rest;
  return { ...rest, sends: Object.entries(sends).map(([to, gainDb]) => ({ to, gainDb })) };
}
