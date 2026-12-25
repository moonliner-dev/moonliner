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
  effects: {};
}
