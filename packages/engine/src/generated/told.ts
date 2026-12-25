// Generated from crates/player by `bun run generate`. Do not edit.

/**
 * A kind of problem.
 */
export type Problem =
  | "silent"
  | "drowned"
  | "inaudible"
  | "partLostInMono"
  | "overFullLevel"
  | "pressed"
  | "loudness"
  | "lostInMono"
  | "noLift"
  | "silentEnd";
/**
 * What a track is for.
 */
export type Kind = "music" | "drums" | "bus";
/**
 * The values that a setting can have.
 */
export type Values =
  | {
      kind: "number";
      /**
       * The value if the score gives none.
       */
      usual: number;
      /**
       * The lowest value.
       */
      lowest: number;
      /**
       * The highest value.
       */
      highest: number;
      /**
       * How the value goes from one key of a curve to the next.
       */
      moves: Moves;
    }
  | {
      kind: "choice";
      /**
       * The names. The first is the value if the score gives none.
       */
      options: string[];
    }
  | {
      kind: "recording";
    };
/**
 * How a number moves along a curve. The easing of a key bends the way, but not the scale.
 */
export type Moves = "evenly" | "byRatio" | "inTicks" | "never";

/**
 * What the engine tells, each as JSON.
 */
export interface Told {
  report: Report;
  times: Times;
  sounds: Descriptions;
}
/**
 * What a song sounds like. As text, it is laid out for reading in one go. As JSON, it has more
 * details.
 *
 * Levels are in decibels, and all numbers are rounded to a tenth.
 */
export interface Report {
  /**
   * The name of the song.
   */
  title: string;
  /**
   * What is probably wrong with it.
   */
  remarks: Remark[];
  /**
   * The song as a whole.
   */
  song: Song;
  /**
   * The named parts of the song. A song without any has a single one.
   */
  sections: Section[];
  /**
   * All tracks and then all buses, in the order of the score.
   */
  tracks: Track[];
  /**
   * Every bar.
   */
  bars: Bar[];
}
/**
 * Something that is probably wrong.
 */
export interface Remark {
  /**
   * What kind of problem it is.
   */
  problem: Problem;
  /**
   * The track that it is about, unless it is about the whole mix.
   */
  track: string | null;
  /**
   * Where it is, or where it is worst.
   */
  at: Place[];
  /**
   * The number that shows it. The text says what it means.
   */
  measured: number | null;
  /**
   * What is wrong, in words.
   */
  text: string;
  /**
   * What usually helps.
   */
  advice: string;
}
/**
 * A stretch of a song.
 */
export interface Place {
  /**
   * The first and the last bar, counted from 1.
   *
   * @minItems 2
   * @maxItems 2
   */
  bars: [number, number];
  /**
   * Where it starts and ends, in seconds.
   *
   * @minItems 2
   * @maxItems 2
   */
  seconds: [number, number];
}
/**
 * A song as a whole.
 */
export interface Song {
  /**
   * Where the score ends.
   */
  seconds: number;
  /**
   * When the last sound has faded to less than -60 dB. It is `null` if there is no sound.
   */
  silentFromSeconds: number | null;
  /**
   * The loudness in LUFS. It is `null` if the song is silent or shorter than 0.4 seconds.
   */
  loudness: number | null;
  /**
   * How far the loudest 3 seconds are above that, and where they are. It is `null` if the song
   * is shorter than them.
   */
  loudest: Loudest | null;
  /**
   * The highest level between the samples, where 0 is full level.
   */
  truePeak: number | null;
  /**
   * How much quieter the song gets on a single speaker. If nothing is left, it is 100. It is
   * `null` if the song is silent.
   */
  monoLoss: number | null;
  /**
   * The highest sample before the effects and the volume of the master, where 0 is full level.
   */
  peakBeforeMaster: number | null;
  /**
   * The bars in which samples go over full level there.
   */
  overFullLevel: Place[];
  /**
   * Where the compressors and limiters of the master press a peak most, if they do.
   */
  pressed: Pressed | null;
}
/**
 * The loudest moment of a song.
 */
export interface Loudest {
  /**
   * How far it is above the average.
   */
  above: number;
  /**
   * Where it is.
   */
  at: Place;
}
/**
 * A peak that the master turns down.
 */
export interface Pressed {
  /**
   * How much lower it comes out than it would without compressing and limiting.
   */
  by: number;
  /**
   * Where it is.
   */
  at: Place;
}
/**
 * A named part of a song.
 */
export interface Section {
  /**
   * Its name in the score.
   */
  name: string;
  /**
   * Where it is.
   */
  at: Place;
  /**
   * Its loudness in LUFS, quiet moments included. It is `null` if it is silent.
   */
  loudness: number | null;
  /**
   * How much of the sound is in each range of frequencies. The ranges are the
   * `BANDS`. It is empty if the section is silent.
   */
  tone: Share[];
  /**
   * The loudness of everything from 300 to 3000 Hz that doesn't come from drums, relative to the
   * whole mix.
   */
  musicMids: number | null;
}
/**
 * How much of a sound is in a range of frequencies.
 */
export interface Share {
  /**
   * The name of the range, such as `low mids`.
   */
  range: string;
  /**
   * The level of what is in it, relative to the whole. It is `null` if there is nothing.
   */
  level: number | null;
}
/**
 * A track or a bus.
 */
export interface Track {
  /**
   * Its id in the score.
   */
  id: string;
  /**
   * What it is for.
   */
  kind: Kind;
  /**
   * How it does in each section.
   */
  sections: Part[];
  /**
   * How well it can be told from everything else. A bus has none.
   */
  clearance: Clearance | null;
  /**
   * How much quieter it gets on a single speaker, by itself or through the effects of a bus. If
   * nothing is left, it is 100. It is `null` if it can't be heard.
   */
  monoLoss: number | null;
  /**
   * How far effects that listen to another sound push it down at a typical hit, in decibels.
   * These can be its own effects or those of a bus that it goes through. It is `null` if there
   * are none, or if they do nothing.
   */
  ducked: number | null;
  /**
   * How far its balance swings to each side, in decibels. At 5, the left is sometimes 5 louder
   * than the right, and sometimes as much quieter. It is `null` if it can't be heard.
   */
  sways: number | null;
  /**
   * How loud its copies come out of buses that get nothing but copies, such as a reverb,
   * compared to itself. It is `null` if there are none.
   */
  echoes: number | null;
}
/**
 * A track in one section.
 */
export interface Part {
  /**
   * Whether a note or a clip starts there, or one from before can still be heard.
   */
  plays: boolean;
  /**
   * Its level relative to the mix, as loudness, where it arrives at the master. The levels
   * don't count echoes that come from other buses. It is `null` if there is nothing to hear.
   */
  level: number | null;
  /**
   * How well it can be told from everything else there.
   */
  clearance: Clearance | null;
}
/**
 * How well a track can be told from everything that plays at the same time.
 *
 * Its own echoes on other buses count neither for it nor against it. Every moment counts by how
 * loud the track is in it.
 */
export interface Clearance {
  /**
   * How far it is above everything else in the places where it has its sound, from -30 to 30.
   * At 0 both are equally loud there.
   */
  level: number;
  /**
   * How loud it is compared to the whole mix, only for the moments in which it sounds.
   */
  ofMix: number;
  /**
   * For how much of its time `level` is less than -10, in percent, where louder moments count
   * for more. There is little left of the track to notice then.
   */
  buried: number;
  /**
   * The track or the echo that hides it for most of that time.
   */
  hiddenBy: string | null;
}
/**
 * One bar.
 */
export interface Bar {
  /**
   * Where it is.
   */
  at: Place;
  /**
   * Its loudness in LUFS. It is `null` if it is silent.
   */
  loudness: number | null;
  /**
   * The loudness of its sub and bass, which are below 250 Hz, in LUFS.
   */
  lowEnd: number | null;
  /**
   * How many notes and clips start in it.
   */
  notes: number;
  /**
   * How many tracks play in it and are less than 40 dB quieter than the mix.
   */
  tracks: number;
  /**
   * The highest note of these tracks that isn't from a drum, as a MIDI note number.
   */
  highestPitch: number | null;
}
/**
 * When everything in a song happens, in seconds from its start, so that a video can cut there.
 */
export interface Times {
  /**
   * Where the song ends. Its last sounds can ring on.
   */
  seconds: number;
  /**
   * Where each bar starts.
   */
  bars: number[];
  /**
   * Where each beat is, as the time signatures count them.
   */
  beats: number[];
  /**
   * The named parts of the song.
   */
  sections: SectionTimes[];
  /**
   * The markers of the score.
   */
  markers: MarkerTime[];
}
/**
 * When a named part of a song starts and ends.
 */
export interface SectionTimes {
  /**
   * Its name in the score.
   */
  name: string;
  /**
   * Where it starts.
   */
  startSeconds: number;
  /**
   * Where the next one starts, or the song ends.
   */
  endSeconds: number;
}
/**
 * When a marker is.
 */
export interface MarkerTime {
  /**
   * Its name in the score.
   */
  name: string;
  /**
   * Where it is.
   */
  seconds: number;
}
/**
 * The instruments and effects that come with Moonliner.
 */
export interface Descriptions {
  /**
   * Every instrument, in the order of their names.
   */
  instruments: Description[];
  /**
   * Every effect, in the order of their names.
   */
  effects: Description[];
}
/**
 * Describes an instrument or an effect of a `Library`, for people and for
 * tools such as editors.
 */
export interface Description {
  /**
   * The name that a score uses.
   */
  name: string;
  /**
   * What it is or does, in a sentence.
   */
  about: string;
  /**
   * Everything that a score can set.
   */
  settings: SettingDescription[];
  /**
   * Whether it can listen to another sound. Only an effect can.
   */
  takesSidechain: boolean;
  /**
   * Whether it has to be given another sound to listen to.
   */
  needsSidechain: boolean;
}
/**
 * Describes a setting of an instrument or an effect.
 */
export interface SettingDescription {
  /**
   * The name that a score uses.
   */
  name: string;
  /**
   * What the setting does, in a sentence.
   */
  about: string;
  /**
   * What it can be set to.
   */
  values: Values;
}
