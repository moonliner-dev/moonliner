// Generated from crates/score by `bun run generate`. Do not edit.

/**
 * A whole song. Every time in it is a whole number of ticks.
 */
export interface Score {
  /**
   * The version of the score format. Always 0 for now.
   */
  version: 0;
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
   * Every tempo in the song, in order. The first one starts at 0.
   *
   * @minItems 1
   */
  tempo: Tempo[];
  /**
   * Every time signature in the song, in order. The first one starts at 0.
   *
   * @minItems 1
   */
  meter: Meter[];
  /**
   * The named parts of the song, in order.
   */
  sections: Section[];
  /**
   * The parts that play.
   */
  tracks: Track[];
}
/**
 * A tempo, which holds until the next one.
 */
export interface Tempo {
  /**
   * Where the tempo starts, in ticks (960 in a quarter note). This must come before the
   * end of the song.
   */
  at: number;
  /**
   * Quarter notes per minute, from 20 to 400.
   */
  bpm: number;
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
 * One instrument and the notes it plays.
 */
export interface Track {
  /**
   * A name that no other track has. It is made of lowercase letters and digits, with
   * single hyphens only between them.
   */
  id: string;
  /**
   * The instrument, as `family/name@version`. For example, `bass/round-low@1`.
   */
  instrument: string;
  /**
   * The volume of the track, in decibels from -96 to 24. 0 leaves it unchanged.
   */
  gainDb: number;
  /**
   * The place between the speakers: -1 is left, 0 is the middle and 1 is right.
   */
  pan: number;
  /**
   * The notes, ordered by start and then by pitch. No two can share both.
   */
  notes: Note[];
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
}
