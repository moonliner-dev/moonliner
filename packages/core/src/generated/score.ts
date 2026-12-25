// Generated from crates/score by `bun run generate`. Do not edit.

/**
 * A value: either a number, or a curve that it follows.
 */
export type Knob = number | Curve;
/**
 * How a value moves from one key to the next.
 */
export type Ease = "linear" | "hold" | [number, number, number, number];
/**
 * The value of one setting of an instrument or an effect.
 */
export type Setting = Knob | string;

/**
 * A whole song. Every time in it is a whole number of ticks, unless it says otherwise.
 */
export interface Score {
  /**
   * The version of the score format, which is not the version of Moonliner. Always 1.
   */
  version: 1;
  /**
   * The name of the song.
   */
  title: string;
  /**
   * Where the song ends, in ticks (960 in a quarter note). It is at least 1, and a song
   * can last an hour at most. Echoes and reverb may ring on after it.
   */
  length: number;
  /**
   * Quarter notes per minute, from 20 to 400.
   */
  tempo: Knob;
  /**
   * Every time signature in the song, in order. There is at least 1, and it starts at 0.
   */
  meter: Meter[];
  /**
   * The named parts of the song, in order.
   */
  sections?: Section[];
  /**
   * Moments that something outside the song can line up with, such as a cut in a video.
   */
  markers?: Marker[];
  /**
   * The audio files that the song uses.
   */
  recordings?: Recording[];
  /**
   * The tracks that play notes.
   */
  tracks?: Track[];
  /**
   * The tracks that play recordings.
   */
  audioTracks?: AudioTrack[];
  /**
   * Places in the mixer where several tracks come together.
   */
  buses?: Bus[];
  /**
   * What happens to the whole mix at the end.
   */
  master?: Master;
}
/**
 * A value that moves from key to key. It stays at the first key until that key is
 * reached, and at the last one from there on. To have another value until then, start with a key
 * at 0 for it.
 */
export interface Curve {
  /**
   * The values to pass through, in order. There is at least 1. Two keys at the same
   * tick make the value jump.
   */
  keys: Key[];
}
/**
 * A value at one moment.
 */
export interface Key {
  /**
   * When the value is reached, in ticks (960 in a quarter note).
   */
  at: number;
  /**
   * The value.
   */
  value: number;
  /**
   * How the value moves from here to the next key.
   */
  ease?: Ease;
}
/**
 * A time signature, which holds until the next one.
 */
export interface Meter {
  /**
   * Where the time signature starts, in ticks (960 in a quarter note). This must be the
   * start of a bar and come before the end of the song.
   */
  at: number;
  /**
   * Beats in a bar, from 1 to 32. This is the 6 in 6/8.
   */
  beats: number;
  /**
   * The note that counts as one beat. This is the 8 in 6/8.
   */
  unit: 1 | 2 | 4 | 8 | 16 | 32;
}
/**
 * A named part of the song, which lasts until the next one.
 */
export interface Section {
  /**
   * Where the section starts, in ticks (960 in a quarter note). This must come before
   * the end of the song.
   */
  at: number;
  /**
   * A name that no other section has. It can't be empty.
   */
  name: string;
}
/**
 * A named moment.
 */
export interface Marker {
  /**
   * The moment, in ticks (960 in a quarter note). It can't be after the end of the song.
   */
  at: number;
  /**
   * A name that no other marker has. It can't be empty.
   */
  name: string;
}
/**
 * An audio file.
 */
export interface Recording {
  /**
   * A name that no other recording has. It is made of lowercase letters and digits,
   * with single hyphens only between them.
   */
  id: string;
  /**
   * Where the file is, as a path from the score or as a URL.
   */
  file: string;
}
/**
 * An instrument and the notes it plays.
 */
export interface Track {
  /**
   * A name that no other track or bus has. It is made of lowercase letters and digits,
   * with single hyphens only between them, and can't be `master`.
   */
  id: string;
  /**
   * What plays the notes.
   */
  instrument: Instrument;
  /**
   * The notes, ordered by start and then by pitch. No two can share both.
   */
  notes: Note[];
  /**
   * Where the sound goes from here.
   */
  channel?: Channel;
}
/**
 * Something that makes sound from notes.
 */
export interface Instrument {
  /**
   * The name of an instrument that comes with Moonliner, such as `synth`, or of one by
   * somebody else, such as `owner/organ`. The names of Moonliner are in camel case, as
   * everything else that a score is made of.
   */
  name: string;
  /**
   * The settings that differ from the usual ones. Each instrument has its own. The keys of a
   * curve count from the start of the song. A setting that says that it moves by ratio is at
   * 1000 halfway from 100 to 10000, and the others move evenly.
   */
  settings?: {
    [k: string]: Setting;
  };
}
/**
 * One note.
 */
export interface Note {
  /**
   * Where the note starts, in ticks (960 in a quarter note).
   */
  at: number;
  /**
   * How long the note is held, in ticks (960 in a quarter note). It is at least 1, and
   * the note must finish by the end of the song.
   */
  length: number;
  /**
   * The MIDI note number from 0 to 127, where 60 is middle C. Fractions fall between
   * the keys.
   */
  pitch: number;
  /**
   * How hard the note is played, from 0 to 1.
   */
  velocity: number;
  /**
   * How far the note slides from its pitch, from -48 to 48 semitones. The keys of a
   * curve count from the start of the note.
   */
  bend?: Knob;
  /**
   * How much louder or softer the note gets, in decibels from -96 to 24. The keys of a
   * curve count from the start of the note.
   */
  gainDb?: Knob;
}
/**
 * The way of a sound through the mixer: first the effects, then volume and pan, and from
 * there to other places. Where a volume or a pan jumps, it fades just before that,
 * within 2 milliseconds, so that it doesn't click.
 */
export interface Channel {
  /**
   * The effects, in the order that the sound goes through them.
   */
  effects?: Effect[];
  /**
   * The volume, in decibels from -96 to 24. 0 leaves it unchanged.
   */
  gainDb?: Knob;
  /**
   * The balance between the speakers, from -1 to 1: at -1 only the left one plays, at 0
   * nothing changes, and at 1 only the right one plays. The side that is left gets up to 3
   * decibels louder, so that a sound in the middle keeps its power as it moves.
   */
  pan?: Knob;
  /**
   * Buses that get a copy of the sound, such as one with a reverb.
   */
  sends?: Send[];
  /**
   * The id of the bus that the sound goes to. Without one it goes to the master.
   */
  output?: string;
}
/**
 * Something that changes the sound of a track, a bus or the whole mix.
 */
export interface Effect {
  /**
   * The name of an effect that comes with Moonliner, such as `lowPass`, or of one by
   * somebody else, such as `owner/crusher`.
   */
  name: string;
  /**
   * The settings that differ from the usual ones. Each effect has its own. The keys of a curve
   * count from the start of the song. A setting that says that it moves by ratio is at 1000
   * halfway from 100 to 10000, and the others move evenly.
   */
  settings?: {
    [k: string]: Setting;
  };
  /**
   * The id of a track or bus that the effect listens to. A compressor on the bass that
   * listens to the kick makes room for it, for example. The effect hears it after its
   * effects and before its volume, so it can be turned down and still be heard here.
   */
  sidechain?: string;
}
/**
 * A copy of a sound, taken after its volume and pan.
 */
export interface Send {
  /**
   * The id of the bus that gets the copy.
   */
  to: string;
  /**
   * The volume of the copy, in decibels from -96 to 24.
   */
  gainDb?: Knob;
}
/**
 * Recordings that play one after the other, or over each other.
 */
export interface AudioTrack {
  /**
   * A name that no other track or bus has. It is made of lowercase letters and digits,
   * with single hyphens only between them, and can't be `master`.
   */
  id: string;
  /**
   * The pieces of recordings, ordered by start.
   */
  clips: Clip[];
  /**
   * Where the sound goes from here.
   */
  channel?: Channel;
}
/**
 * A piece of a recording, played as it was recorded. Where it cuts into the recording, it
 * fades in just before its start and out just before its end, within 2 milliseconds.
 */
export interface Clip {
  /**
   * Where the clip starts, in ticks (960 in a quarter note).
   */
  at: number;
  /**
   * How long the clip lasts, in ticks (960 in a quarter note). It is at least 1, and the
   * clip must finish by the end of the song. If the recording ends first, silence
   * follows.
   */
  length: number;
  /**
   * The id of the recording.
   */
  recording: string;
  /**
   * How much to leave out at the start of the recording, from 0 to 3600 seconds.
   */
  skipSeconds?: number;
  /**
   * How much louder or softer the clip gets, in decibels from -96 to 24. The keys of a
   * curve count from the start of the clip.
   */
  gainDb?: Knob;
}
/**
 * A place in the mixer where several sounds come together, such as all the drums.
 */
export interface Bus {
  /**
   * A name that no other track or bus has. It is made of lowercase letters and digits,
   * with single hyphens only between them, and can't be `master`.
   */
  id: string;
  /**
   * Where the sound goes from here.
   */
  channel?: Channel;
}
/**
 * The last stop of the whole mix.
 */
export interface Master {
  /**
   * The effects, in the order that the sound goes through them.
   */
  effects?: Effect[];
  /**
   * The volume after the effects, in decibels from -96 to 24. 0 leaves it unchanged.
   */
  gainDb?: Knob;
}
