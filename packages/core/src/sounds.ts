/** Instruments and effects that a song uses. */

import type { Effect, Instrument, Setting } from "./generated/score.ts";
import type { Sounds } from "./generated/sounds.ts";

/** What every setting has to be. */
type Settings<Given> = { readonly [Name in keyof Given]: Setting };

/** What an effect can listen to. */
export interface Sidechain {
  /**
   * The id of a track or bus that the effect listens to, instead of the sound that it changes. It
   * hears it before its volume, so that can be turned down and still be heard here.
   */
  readonly sidechain?: string;
}

/**
 * An instrument by somebody else: `instrument("owner/organ", { drawbars: 0.5 })`. Those that come
 * with Moonliner have a function of their own, such as {@link synth}.
 */
export function instrument<Given extends Settings<Given>>(
  name: string,
  settings?: Given,
): Instrument {
  return { name, ...changed(settings) };
}

/** An instrument that is made of many recordings, such as `multisample("owner/grand-piano")`. */
export function multisample(name: string, settings?: Sounds["multisample"]): Instrument {
  return instrument(name, settings);
}

/**
 * An effect by somebody else: `effect("owner/crusher", { amount: 0.5 })`. Those that come with
 * Moonliner have a function of their own, such as {@link reverb}.
 */
export function effect<Given extends Settings<Given>>(
  name: string,
  given?: Given & Sidechain,
): Effect {
  const { sidechain, ...settings } = given ?? {};
  return { name, ...changed(settings), ...(sidechain !== undefined && { sidechain }) };
}

/** Leaves out the settings if there are none, so that a score stays short. */
function changed(settings: object = {}): Pick<Instrument, "settings"> {
  const entries = Object.entries(settings);
  return entries.length > 0 ? { settings: Object.fromEntries(entries) } : {};
}
