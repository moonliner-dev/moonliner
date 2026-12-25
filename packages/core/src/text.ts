/** Notes that are written as text. */

import * as Chord from "@tonaljs/chord";
import * as Interval from "@tonaljs/interval";
import * as Pitch from "@tonaljs/note";
import * as Scale from "@tonaljs/scale";
import type { Note } from "./generated/score.ts";
import { lengthOf, type Pattern } from "./pattern.ts";
import { Bars, LONGEST_SLUR, read, report } from "./reader.ts";
import { beats, tick } from "./time.ts";

/**
 * Writes notes by name: `melody("G4:4 | C5:4 Eb5:8 G5 (Bb5:4. C6:8) | [C4 E4 G4]:2.~ | [C4 E4 G4]:2.")`.
 *
 * - `C#5` or `Bb3` is a pitch, and C4 is middle C. `[C4 E4 G4]` plays several together, and `r`
 *   is a rest.
 * - `:4` is the length, as a note value: `:1` is a whole note, `:4` a quarter, `:16` a sixteenth.
 *   `:4.` is dotted, `:8t` one of a triplet, and `:2~8` a half and an eighth tied together.
 * - `@0.6` is the velocity, from 0 to 1, which is 0.8 to begin with. It comes after the length.
 * - Both stay the same until another one is given.
 * - `~` at the end ties a note to the next one, which has to be the same: `C5:2~ | C5:4`.
 * - `( )` slurs notes: each lasts a little into the next. A synth with `mode: "mono"`,
 *   `glideMode: "tied"` and `glideSeconds` slides there.
 * - `|` ends a bar. Every bar has to be as long as the others, so that a wrong length is found. Only
 *   the first can be shorter, if it lasts less than half a bar. It is a pickup, and is played before
 *   the place where the melody is put.
 */
export function melody(text: string): Pattern {
  return read("melody", text, pitchesOf);
}

function pitchesOf(name: string): number[] | string {
  const pitch = Pitch.midi(name);
  return pitch === null ? "isn't a pitch, such as C#4." : [pitch];
}

/**
 * Writes notes as steps of a scale: `degrees("1:8 3 5 7:4 8 -2", "C4 minor")`. 1 is the note that
 * the scale starts on, 8 the one an octave above it if the scale has seven notes, and -1 the one
 * below it. Lengths, rests and all else are as in {@link melody}, where you write notes that aren't
 * in the scale.
 */
export function degrees(text: string, scale: string): Pattern {
  if (Pitch.midi(Scale.get(scale).tonic ?? "") === null) {
    throw new Error(
      `degrees: \`${scale}\` isn't a scale. Write a pitch and a name, such as \`C4 minor\`.`,
    );
  }
  const pitchOf = Scale.degrees(scale);
  return read("degrees", text, (name) => {
    const pitch = /^-?[1-9]\d*$/.test(name) ? Pitch.midi(pitchOf(Number(name))) : null;
    return pitch === null ? "isn't a step of a scale, such as 5 or -1." : [pitch];
  });
}

/**
 * Writes chords by symbol: `chords("Fm9:1 | Dbmaj7 | Ab/C:2 Eb7sus4")`. Lengths, rests and all else
 * are as in {@link melody}.
 *
 * Each chord is turned over so that it lies as close as it can around the middle, which is C4 unless
 * you give another pitch. So one chord leads smoothly to the next. A chord with a ninth or more keeps
 * its root at the bottom, and a bass after a slash is played below all of it. To choose every note
 * yourself, write `[F3 Ab3 C4]` in a {@link melody}.
 */
export function chords(text: string, middle = "C4"): Pattern {
  const center = pitch(middle);
  return read("chords", text, (name) => {
    const [, symbol = name, bass] = /^(.+)\/([A-G](?:#+|b+)?)$/i.exec(name) ?? [];
    // To the library, C4 is a chord of fourths. C5, C6 and so on are chords that people write.
    if (/^[A-G][#b]*[0-48]$/i.test(symbol)) {
      return "looks like a pitch. Write pitches in a melody, and chords such as C, Csus4 or Cadd9.";
    }
    const chord = findChord(symbol);
    if (!chord) return "isn't a chord, such as C#m7.";
    if (!bass) return voice(chord, center);
    // Everything else lies above the bass, which isn't played twice.
    const others = chord.notes.filter((note) => Pitch.chroma(note) !== Pitch.chroma(bass));
    const pitches = voice({ ...chord, notes: others }, center);
    const lowest = Math.min(...pitches);
    return [lowest - ((lowest - Pitch.chroma(bass)) % 12), ...pitches];
  });
}

/** The library knows some chords only with the short forms of `min` and `maj`, such as `Cm9`. */
function findChord(symbol: string) {
  const short = symbol.replace("min", "m").replace("maj", "M");
  return [symbol, short]
    .map((name) => Chord.get(name))
    .find(({ empty, tonic, bass }) => !empty && tonic && !bass);
}

/**
 * Plays the notes of chords one after the other: `arpeggio(harmony, "1:16 3 2 4")`. 1 is the lowest
 * note of the chord that plays at that time, 2 the next one, and what is above the highest goes on an
 * octave higher. The text repeats for as long as the chords last, and lengths, rests and all else are
 * as in {@link melody}.
 */
export function arpeggio(harmony: Pattern, text: string): Pattern {
  const length = lengthOf(harmony, "arpeggio");
  const order = read("arpeggio", text, (name) => {
    return /^[1-9]\d*$/.test(name) ? [Number(name)] : "isn't a note of a chord, such as 1 or 5.";
  });
  const chords = togetherAgain(harmony.notes);
  const notes: Note[] = [];
  for (let start = 0; start < length; start += order.length) {
    for (const step of order.notes) {
      const at = start + step.at;
      if (tick(at) >= tick(length)) continue;
      // A slurred chord lasts into the next one, so this listens a little later.
      const heard = at + Math.min(LONGEST_SLUR, step.length / 2);
      const held = chords.filter((note) => note.at <= heard && heard < note.at + note.length);
      const chord = held.map((note) => note.pitch).sort((a, b) => a - b);
      const lowest = chord[(step.pitch - 1) % chord.length];
      if (lowest === undefined) continue;
      const octaves = Math.floor((step.pitch - 1) / chord.length);
      const pitch = lowest + 12 * octaves;
      notes.push({ ...step, at, length: Math.min(step.length, length - at), pitch });
    }
  }
  return { length, notes };
}

/** Lets the notes of a chord start together again that were strummed or made to sound human. */
function togetherAgain(notes: readonly Note[]): Note[] {
  let [first, last] = [-Infinity, -Infinity];
  const sorted = [...notes].sort((a, b) => a.at - b.at);
  return sorted.map((note) => {
    if (note.at - last > LONGEST_SLUR) first = note.at;
    last = note.at;
    return { ...note, at: first, length: note.at + note.length - first };
  });
}

/**
 * Writes a rhythm, one character for each sixteenth note or for another step:
 * `steps("x..x..x. x..x..xX", "G1")`.
 *
 * - `x` plays the note, `X` plays it as hard as it can, and `1` to `9` play it from soft to hard.
 * - `o` holds it for a beat, which opens a hi-hat until its next note.
 * - `.` is nothing. Spaces only help to read, and `|` ends a bar as in a {@link melody}.
 *
 * The note is written as in a melody: `C4`, `C4:8@0.6` with a length and a velocity, or
 * `[F3 Ab3 C4]`. Without a length it lasts a step. Most drums sound as they are set at C4. A kick is
 * usually at G1, and toms are from F2 to D3.
 */
export function steps(text: string, note: string, step: number = beats(1 / 4)): Pattern {
  const hit = read("steps", note, pitchesOf, step).notes;
  if (hit.length === 0 || hit.some(({ at }) => at > 0)) {
    throw new Error(
      `steps: \`${note}\` isn't one note. Write C4, or [C4 E4] for several together.`,
    );
  }
  const bars = new Bars();
  const problems: string[] = [];
  const notes: Note[] = [];
  let count = 0;
  for (const character of text.replace(/\s/g, "")) {
    if (character === "|") {
      bars.end(count * step);
      continue;
    }
    if (/[xXo1-9]/.test(character)) {
      const change = {
        at: count * step,
        ...(character === "o" && { length: beats(1) }),
        ...(character === "X" && { velocity: 1 }),
        ...(Number(character) && { velocity: Number(character) / 10 }),
      };
      notes.push(...hit.map((note) => ({ ...note, ...change })));
    } else if (character !== ".") {
      problems.push(`${bars.name}\`${character}\` isn't a step. Write x, X, o, 1 to 9 or a dot.`);
    }
    count += 1;
  }
  const pickup = bars.finish(count * step, problems);
  report("steps", problems);
  return {
    length: count * step - pickup,
    notes: notes.map((note) => ({ ...note, at: note.at - pickup })),
  };
}

/** The MIDI number of a pitch by name: `pitch("C4")` is 60, and `pitch("Bb3")` 58. */
export function pitch(name: string): number {
  const midi = Pitch.midi(name);
  if (midi === null) {
    throw new Error(`pitch: \`${name}\` isn't a pitch. Write a letter and an octave, such as C#4.`);
  }
  return midi;
}

/** The notes of a chord close together, turned over so that their middle is closest to a pitch. */
function voice(chord: { notes: string[]; intervals: string[] }, center: number): number[] {
  const { notes, intervals } = chord;
  const isWide = intervals.some((interval) => Interval.semitones(interval) > 12);
  const turns = isWide ? [notes] : notes.map((_, i) => [...notes.slice(i), ...notes.slice(0, i)]);
  const voicings = turns.map((turn) => {
    const pitches: number[] = [];
    for (const note of turn) {
      const last = pitches.at(-1) ?? 0;
      pitches.push(last + 1 + ((Pitch.chroma(note) - last - 1 + 120) % 12));
    }
    const distance = center - pitches.reduce((sum, pitch) => sum + pitch, 0) / pitches.length;
    const octaves = 12 * Math.round(distance / 12);
    return { pitches: pitches.map((pitch) => pitch + octaves), miss: Math.abs(distance - octaves) };
  });
  return voicings.reduce((best, next) => (next.miss < best.miss ? next : best)).pitches;
}
