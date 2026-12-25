// Generated from crates/sounds by `bun run generate`. Do not edit.

import type {Knob} from "./score";

/**
 * The settings of everything that comes with Moonliner, such as `Sounds["instruments"]["tone"]`.
 */
export interface Sounds {
  /**
   * The instruments, by name.
   */
  instruments: {
    /**
     * Plays a plain sine wave, which has no overtones.
     */
    tone: {
      /**
       * How long a note takes to reach its full level. From 0.001 to 10, usually 0.005.
       */
      attackSeconds?: Knob;
      /**
       * How long a note takes to fade out after it is let go. From 0.001 to 10, usually 0.05.
       */
      releaseSeconds?: Knob;
    };
  };
  /**
   * The effects, by name.
   */
  effects: {
    /**
     * Leaves only what is around a cutoff, as if the sound came out of a small radio.
     */
    bandPass: {
      /**
       * The middle of what is left of the sound. From 20 to 20000, usually 1000. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      q?: Knob;
    };
    /**
     * Takes away what is below a cutoff, which makes the sound thinner.
     */
    highPass: {
      /**
       * Where the lows start to disappear. 30 takes away only rumble, 150 makes room for a bass, and from 500 up the sound gets thin. From 20 to 20000, usually 30. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How much quieter the sound gets with each octave beyond the cutoff. "24dB" cuts more clearly. Usually "12dB".
       */
      slope?: "12dB" | "24dB";
      /**
       * How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 is neutral, and from about 4 up the cutoff whistles. From 0.5 to 20, usually 0.707. Moves by ratio.
       */
      resonance?: Knob;
    };
    /**
     * Takes away what is above a cutoff, which makes the sound darker.
     */
    lowPass: {
      /**
       * Where the highs start to disappear. A low cutoff sounds dark and far away, and one that rises slowly opens the sound up. From 20 to 20000, usually 1000. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How much quieter the sound gets with each octave beyond the cutoff. "24dB" cuts more clearly. Usually "12dB".
       */
      slope?: "12dB" | "24dB";
      /**
       * How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 is neutral, and from about 4 up the cutoff whistles. From 0.5 to 20, usually 0.707. Moves by ratio.
       */
      resonance?: Knob;
    };
    /**
     * Takes away only what is around a cutoff, such as a hum.
     */
    notch: {
      /**
       * The middle of the gap. If it moves, it sweeps through the sound like a phaser. From 20 to 20000, usually 1000. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      q?: Knob;
    };
  };
}
