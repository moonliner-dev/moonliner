/* tslint:disable */
/* eslint-disable */

/**
 * An instrument that is made of recordings.
 */
export class Instrument {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Takes the description as JSON, and its files by the names that it gives them.
     *
     * # Errors
     *
     * Returns everything that is wrong or missing.
     */
    constructor(description: string, recordings: Recordings);
}

/**
 * Plays a song a piece at a time.
 */
export class Player {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * The mix in the last piece, for the left and the right speaker in turn.
     */
    mix(): Float32Array;
    /**
     * Takes the score as JSON.
     *
     * # Errors
     *
     * Returns everything that is wrong with it, or that doesn't fit the sounds.
     */
    constructor(score: string, sounds: Sounds);
    /**
     * Plays the next piece. Returns whether there was one.
     */
    play(): boolean;
    /**
     * The report as text.
     */
    reportText(): string | undefined;
    /**
     * The report as JSON, once everything was played.
     */
    report(): string | undefined;
    /**
     * Plays what is left, and returns the mix.
     */
    rest(): Float32Array;
    /**
     * Goes to a frame.
     */
    seek(frame: number): void;
    /**
     * The same for a track or a bus.
     */
    source(id: string): Float32Array | undefined;
    /**
     * When everything in the song happens, as JSON.
     */
    times(): string;
    /**
     * Where the silence starts in what was played so far.
     */
    readonly heard: number;
    /**
     * Where the last piece of all ends.
     */
    readonly length: number;
    /**
     * Where the last piece ends.
     */
    readonly position: number;
}

/**
 * A recording at the sample rate of the engine.
 */
export class Recording {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Takes samples for the left and the right speaker in turn.
     */
    constructor(samples: Float32Array | number[]);
    /**
     * Reads a WAV file.
     *
     * # Errors
     *
     * Returns why it can't be played.
     */
    static readWav(file: Uint8Array | number[]): Recording;
    /**
     * How long it is.
     */
    readonly frames: number;
}

/**
 * Recordings by name.
 */
export class Recordings {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Adds one, which both then share.
     */
    add(name: string, recording: Recording): void;
    /**
     * None at first.
     */
    constructor();
}

/**
 * Everything that a score can use.
 */
export class Sounds {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Adds an instrument that is made of recordings.
     *
     * # Errors
     *
     * Returns everything that is wrong with it.
     */
    add(instrument: Instrument): void;
    /**
     * What comes with Moonliner, and the recordings of a score by their ids.
     */
    constructor(recordings: Recordings);
}

/**
 * Checks a score by itself, without its sounds.
 *
 * # Errors
 *
 * Returns everything that is wrong with it.
 */
export function checkScore(score: string): void;

/**
 * Describes everything that comes with Moonliner, as JSON.
 */
export function describeSounds(): string;

/**
 * The audio files that the description of an instrument needs.
 *
 * # Errors
 *
 * Returns why the description can't be read.
 */
export function filesOf(description: string): string[];

/**
 * Lets JavaScript know what went wrong if there is a mistake in the engine. It would only learn
 * that the engine stopped.
 */
export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_instrument_free: (a: number, b: number) => void;
    readonly __wbg_player_free: (a: number, b: number) => void;
    readonly __wbg_recording_free: (a: number, b: number) => void;
    readonly __wbg_recordings_free: (a: number, b: number) => void;
    readonly __wbg_sounds_free: (a: number, b: number) => void;
    readonly checkScore: (a: number, b: number) => [number, number];
    readonly describeSounds: () => [number, number];
    readonly filesOf: (a: number, b: number) => [number, number, number, number];
    readonly instrument_new: (a: number, b: number, c: number) => [number, number, number];
    readonly player_heard: (a: number) => number;
    readonly player_length: (a: number) => number;
    readonly player_mix: (a: number) => [number, number];
    readonly player_new: (a: number, b: number, c: number) => [number, number, number];
    readonly player_play: (a: number) => number;
    readonly player_position: (a: number) => number;
    readonly player_report: (a: number) => [number, number];
    readonly player_reportText: (a: number) => [number, number];
    readonly player_rest: (a: number) => [number, number];
    readonly player_seek: (a: number, b: number) => void;
    readonly player_source: (a: number, b: number, c: number) => [number, number];
    readonly player_times: (a: number) => [number, number];
    readonly recording_frames: (a: number) => number;
    readonly recording_new: (a: number, b: number) => number;
    readonly recording_readWav: (a: number, b: number) => [number, number, number];
    readonly recordings_add: (a: number, b: number, c: number, d: number) => void;
    readonly recordings_new: () => number;
    readonly sounds_add: (a: number, b: number) => [number, number];
    readonly sounds_new: (a: number) => number;
    readonly start: () => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
