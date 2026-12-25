// Generated from crates/sounds by `bun run generate`. Do not edit.

/**
 * What ends the sound of a recording that doesn't repeat.
 */
export type Stops = "byItself" | "withNote";
/**
 * What starts a recording.
 */
export type Trigger = "attack" | "release";

/**
 * Describes an instrument that is made of many recordings, such as a piano.
 *
 * A pack of sounds has this in a JSON file next to its audio files. Every setting that a score can
 * change has the same name here as there.
 */
export interface Multisample {
  /**
   * The name that a score uses, with that of its owner in front, such as `owner/piano`.
   */
  name: string;
  /**
   * What it is, in a sentence that ends with a full stop.
   */
  about: string;
  /**
   * How every note comes and goes, unless a score changes it.
   */
  envelope?: UsualEnvelope;
  /**
   * What ends the sound of a recording without a loop, unless a score changes it.
   */
  stops?: Stops;
  /**
   * How much quieter a soft note is, from 0 to 1, unless a score changes it. At 0 there is
   * only the difference that the recordings have. At 1 the level is the square of the
   * velocity.
   */
  velocityToLevel?: number;
  /**
   * How far recordings of soft and hard notes turn into each other, from 0 to 1. At 0.2 it
   * starts 0.1 below the velocity at which one ends and the other starts, and is over 0.1
   * above it. This suits strings and winds, which swell while a note is held. Leave it at 0 for
   * what is struck or plucked, because two strikes of the same string that sound together partly
   * cancel each other out.
   */
  velocityCrossfade?: number;
  /**
   * The recordings, and which notes play them. There is at least 1. A note plays all that it
   * fits. A key that has a recording needs one for every velocity and every turn, and all others
   * are silent.
   */
  zones: Zone[];
}
/**
 * How a sound comes and goes if a score doesn't change it. Each field is the usual value of the
 * setting with the same name.
 */
export interface UsualEnvelope {
  /**
   * How long the sound takes to rise when a note starts, from 0 to 20 seconds.
   */
  attackSeconds?: number;
  /**
   * How long it stays at its highest, from 0 to 20 seconds.
   */
  holdSeconds?: number;
  /**
   * How long it then takes to fall to the sustain, from 0.001 to 20 seconds.
   */
  decaySeconds?: number;
  /**
   * How long it takes to fade after the note is let go, from 0.002 to 20 seconds.
   */
  releaseSeconds?: number;
  /**
   * Where it stays for as long as the note is held, from 0 to 1.
   */
  sustain?: number;
  /**
   * How the decay and the release fall, from -1 to 1: in a straight line at 0, fast at first
   * above 0, and fast at the end below 0.
   */
  curve?: number;
}
/**
 * A recording, and which notes play it.
 */
export interface Zone {
  /**
   * The audio file, as a path from the description.
   */
  file: string;
  /**
   * The pitch that is heard in the recording, as a MIDI note number from 0 to 127. Fractions
   * tune a recording that is between two keys.
   */
  rootPitch: number;
  /**
   * The lowest key that plays it, from 0 to 127. A note between two keys belongs to the
   * closest.
   */
  loKey?: number;
  /**
   * The highest key that plays it, from 0 to 127.
   */
  hiKey?: number;
  /**
   * The softest velocity that plays it, from 0 to 1.
   */
  loVelocity?: number;
  /**
   * The velocity from which it is no longer played, from 0 to 1. At 1, the hardest notes
   * play it as well.
   */
  hiVelocity?: number;
  /**
   * How many recordings take turns when a key is played again and again, so that no two notes
   * in a row are the same.
   */
  seqLength?: number;
  /**
   * Which turn this one has, from 1 to `seqLength`.
   */
  seqPosition?: number;
  /**
   * How much louder it is than it was recorded, in decibels from -96 to 24.
   */
  gainDb?: number;
  /**
   * The part that repeats for as long as the note is held. Without one, the note is over when
   * the recording is.
   */
  loop?: Loop;
  /**
   * When it is played.
   */
  trigger?: Trigger;
}
/**
 * The part of a recording that repeats.
 */
export interface Loop {
  /**
   * Where in the recording the loop starts. It has to be above 0 to be smooth, because the end
   * of the loop turns into what comes before its start.
   */
  startSeconds: number;
  /**
   * Where in the recording the loop ends, and goes on from its start.
   */
  endSeconds: number;
  /**
   * How long the end takes to turn into the start, from 0 to 10 seconds. It can't be longer
   * than the loop, or than what comes before the loop in the recording.
   */
  crossfadeSeconds?: number;
}
