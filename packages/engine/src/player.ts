import type { Score } from "@moonliner/core";
import type * as wasm from "./generated/engine.js";
import type { Report, Times } from "./generated/told.ts";

/**
 * Plays a song a piece at a time, and listens to it.
 *
 * ```ts
 * while (player.play()) {
 *   write(player.mix());
 * }
 * console.log(player.reportText());
 * ```
 *
 * Every place and length is in frames, of which a second has 48,000. Audio comes as samples for the
 * left and the right speaker in turn, where 1 is full level, and belongs to whoever asked for it.
 */
export class Player {
  readonly #player: wasm.Player;
  /** The ids of all tracks and buses, in the order of the score. */
  readonly sources: readonly string[];
  /** When everything in the song happens. */
  readonly times: Times;

  /** Songs are opened by the engine. */
  constructor(player: wasm.Player, { tracks = [], audioTracks = [], buses = [] }: Score) {
    this.#player = player;
    this.sources = [...tracks, ...audioTracks, ...buses].map(({ id }) => id);
    this.times = JSON.parse(player.times());
  }

  /** Plays the next piece, which lasts 85 ms, or less at the end. Returns whether there was one. */
  play(): boolean {
    return this.#player.play();
  }

  /** The mix in the last piece. */
  mix(): Float32Array {
    return this.#player.mix();
  }

  /** What is heard of a track or a bus in the last piece, after its volume and pan. */
  source(id: string): Float32Array {
    const audio = this.#player.source(id);
    if (!audio) throw new Error(`there is no track or bus ${id}`);
    return audio;
  }

  /** Plays everything that is left, and returns the mix of it up to where the silence starts. */
  rest(): Float32Array {
    return this.#player.rest();
  }

  /**
   * Goes to a frame. The piece that has it is the next one to play.
   *
   * A sound depends on what came before it, so everything up to there is worked out, and going back
   * starts again from the beginning. To play a song live, keep what was played.
   */
  seek(frame: number): void {
    this.#player.seek(frame);
  }

  /** Where the last piece ends. */
  get position(): number {
    return this.#player.position;
  }

  /** Where the last piece of all ends, once no sound could last any longer. */
  get length(): number {
    return this.#player.length;
  }

  /** Where the silence starts in what was played so far. */
  get heard(): number {
    return this.#player.heard;
  }

  /** What the song sounds like, once everything was played. */
  report(): Report | undefined {
    const report = this.#player.report();
    return report && JSON.parse(report);
  }

  /** The report as a text that can be read in one go. */
  reportText(): string | undefined {
    return this.#player.reportText();
  }

  /** Gives its memory back at once. Otherwise that happens some time after its last use. */
  free(): void {
    this.#player.free();
  }
}
