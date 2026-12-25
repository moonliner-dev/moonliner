import { expect, test } from "bun:test";
import {
  arpeggio,
  at,
  bars,
  beats,
  chords,
  degrees,
  melody,
  type Pattern,
  pitch,
  repeat,
  stack,
  steps,
} from "./index.ts";

/** The pitches that start together, with a slash between one start and the next. */
function pitches({ notes }: Pattern): string {
  const starts = Map.groupBy(notes, ({ at }) => at).values();
  return [...starts].map((chord) => chord.map(({ pitch }) => pitch).join(" ")).join(" / ");
}

/** Where each note starts and how long it lasts, in beats. */
function times({ notes }: Pattern) {
  return notes.map(({ at, length }) => [at / beats(1), length / beats(1)]);
}

test("reads pitches as MIDI does", () => {
  expect(pitches(melody("C4:4 C#4 Db4 A4 B3 Cb4 C-1 G9"))).toBe(
    "60 / 61 / 61 / 69 / 59 / 59 / 0 / 127",
  );
  expect(pitch("Bb3")).toBe(58);
  expect(() => pitch("H4")).toThrow("pitch: `H4`");
});

test("reads note values, which last until another one is given", () => {
  const line = melody("C4:4. D4:8 r E4:8t F4 G4 A4:2~8 B4:4..");
  expect(times(line)).toEqual([
    [0, 1.5],
    [1.5, 0.5],
    [2.5, 1 / 3],
    [2.5 + 1 / 3, 1 / 3],
    [2.5 + 2 / 3, 1 / 3],
    [3.5, 2.5],
    [6, 1.75],
  ]);
  expect(melody("C4:4 r:2").length).toBe(beats(3));
});

test("reads velocities, which last until another one is given", () => {
  const line = melody("C4:4 [D4 F4]:8@0.5 E4 F4@.25");
  expect(line.notes.map(({ velocity }) => velocity)).toEqual([0.8, 0.5, 0.5, 0.5, 0.25]);
  expect(pitches(line)).toBe("60 / 62 65 / 64 / 65");
  expect(melody("C4:4@0 D4@1").notes.map(({ velocity }) => velocity)).toEqual([0, 1]);
});

test("a slurred note lasts into the next one", () => {
  const { notes } = melody("C4:4 (D4 | [E4 G4] F4) | G4:2");
  const over = notes.map((note) => note.length % beats(1));
  expect(over).toEqual([0, 30, 30, 30, 0, 0]);
});

test("a bar line can also come first and last", () => {
  expect(melody("| C4:4 D4 | E4 F4 |").length).toBe(beats(4));
});

test("a tied note goes on, also over a bar line", () => {
  const line = melody("C4:2 D4:2~ | D4:4 [E4 G4]:4~ [E4 G4]:2~ | [E4 G4]:1");
  expect(pitches(line)).toBe("60 / 62 / 64 67");
  expect(times(line)).toEqual([
    [0, 2],
    [2, 3],
    [5, 7],
    [5, 7],
  ]);
  // The slur is at the end of the whole note.
  const [first, second] = melody("(C4:4~ C4:8 D4)").notes;
  expect([first?.length, second?.at]).toEqual([beats(1.5) + 30, beats(1.5)]);
});

test("a short first bar comes before the place of the melody", () => {
  const line = melody("G4:8 A4 | C5:1 | D5");
  expect(line.length).toBe(beats(8));
  expect(times(line).map(([at]) => at)).toEqual([-1, -0.5, 0, 4]);
  const beat = steps("xx | x...x...", "C4");
  expect([beat.notes[0]?.at, beat.length]).toEqual([-beats(0.5), beats(2)]);
  // Half a bar and more is more likely to be a mistake.
  expect(() => melody("G4:2 | C5:1")).toThrow("bar 2 lasts 4 beats, but bar 1 lasts 2.");
  expect(() => melody("G4:4 | C5:1 | D5:2")).toThrow("bar 3 lasts 2 beats, but bar 2 lasts 4.");
});

test("finds every mistake in a text", () => {
  const mistakes: [string, ...string[]][] = [
    ["H4:4 [C4 X4]", "`H4` isn't a pitch", "`X4` isn't a pitch"],
    ["C4 D4", "`C4` is the first note, so it needs a length"],
    ["C4:5 ~ D4", "`C4:5` needs a note value", "`~` isn't a note. A rest is written as r."],
    ["C4:4@3 D4@", "`C4:4@3` needs a velocity from 0 to 1", "`D4@` needs a velocity"],
    ["C4:4 D4 | E4 F4 | G4 A4 B4", "bar 3 lasts 3 beats, but bar 1 lasts 2."],
    ["C4:1 | H4 | X4", "bar 2: `H4`", "bar 3: `X4`"],
    ["(C4:4 D4", "never ends"],
    ["C4:4~ D4", "`D4` comes after a tie, so it has to be the same note"],
    ["[C4 E4]:4~ [C4 G4]", "`[C4 G4]` comes after a tie"],
    ["C4:4 D4~", "the last note is tied with ~ to nothing"],
    ["C4 :4", "`:4` can't be read. Write a note, its length and its velocity"],
    ["[C4 E4]4", "`[C4 E4]4` can't be read"],
    ["[C4 E4:4", "`[C4 E4:4` can't be read"],
    ["[]:4", "`[]:4` can't be read"],
    ["C4: D4", "`C4:` needs a note value"],
    ["C4:4 D4)", "`D4)` ends a slur that never starts"],
    ["(C4:4 (D4 E4)", "`(D4` starts a slur inside another"],
    ["", "there are no notes"],
  ];
  for (const [text, ...messages] of mistakes) {
    for (const message of messages) expect(() => melody(text)).toThrow(message);
  }
  expect(() => melody("H4:4 X4")).toThrow(
    "melody:\n- `H4` isn't a pitch, such as C#4.\n- `X4` isn't a pitch, such as C#4.",
  );
});

test("steps of a scale go on above and below it", () => {
  expect(pitches(degrees("1:4 3 5 7 8 10 -1 -2", "C4 minor"))).toBe(
    "60 / 63 / 67 / 70 / 72 / 75 / 58 / 56",
  );
  expect(pitches(degrees("1:4 5 6", "A3 minor pentatonic"))).toBe("57 / 67 / 69");
  expect(() => degrees("1:4", "C minor")).toThrow("degrees: `C minor` isn't a scale");
  expect(() => degrees("1:4", "C4 mnor")).toThrow("degrees: `C4 mnor` isn't a scale");
  expect(() => degrees("0:4", "C4 minor")).toThrow("degrees: `0` isn't a step");
});

test("chords stay close to the middle", () => {
  // Each is the inversion that a pianist would take: C/G, F/A, G and Am.
  expect(pitches(chords("C:1 | F | G | Am"))).toBe("55 60 64 / 57 60 65 / 55 59 62 / 57 60 64");
  expect(pitches(chords("C:1 | F", "C5"))).toBe("67 72 76 / 69 72 77");
  // Two turns of this one are equally close, and the first is the one that stands on its root.
  expect(pitches(chords("Cdim7:1", "F#4"))).toBe("60 63 66 69");
});

test("a wide chord stands on its root, and any chord on the bass after a slash", () => {
  expect(pitches(chords("Fm9:1 Dm9/A C/D C/G Cm(maj7)"))).toBe(
    "53 56 60 63 67 / 45 50 53 60 64 / 50 55 60 64 / 55 60 64 / 55 59 60 63",
  );
  // The bass doesn't have to be another note than those of the chord.
  expect(pitches(chords("C/C:1 C5/C C6/9/G am7/g"))).toBe(
    "48 55 64 / 48 55 / 43 48 52 57 62 / 55 57 60 64",
  );
  expect(() => chords("Cm7/Bb/G:1")).toThrow("chords: `Cm7/Bb/G` isn't a chord");
  expect(() => chords("Fm9:1 Xb7")).toThrow("chords: `Xb7` isn't a chord");
  expect(() => chords("Fm9:1 N.C.")).toThrow("chords: `N.C.` isn't a chord");
});

test("knows the long and the short names of chords", () => {
  for (const [long, short] of [
    ["Cmin6", "Cm6"],
    ["Cmin9", "Cm9"],
    ["Cmaj6", "C6"],
    ["Cmaj7", "CM7"],
  ]) {
    expect(chords(`${long}:1`)).toEqual(chords(`${short}:1`));
  }
});

test("doesn't take a pitch for a chord", () => {
  for (const pitch of ["C4", "Db4", "C0", "C2", "f#3", "C4/E"]) {
    expect(() => chords(`${pitch}:1`)).toThrow(`\`${pitch}\` looks like a pitch`);
  }
  expect(pitches(chords("C5:1 C6 C7 C9"))).toBe(
    "55 60 / 55 57 60 64 / 55 58 60 64 / 48 52 55 58 62",
  );
});

test("an arpeggio plays the chord that starts, not the one that is slurred to it", () => {
  const [plain, slurred] = ["[C4 E4 G4]:4 [D4 F4 A4]", "([C4 E4 G4]:4 [D4 F4 A4])"].map(melody);
  expect(arpeggio(slurred ?? melody(""), "1:16 2")).toEqual(
    arpeggio(plain ?? melody(""), "1:16 2"),
  );
});

test("an arpeggio follows the chords", () => {
  const harmony = melody("[G4 C4 E4]:2 [D4 A4] r");
  expect(pitches(arpeggio(harmony, "1:8 3 4 r"))).toBe("60 / 67 / 72 / 62 / 74 / 81");
  // The text is three eighths long, so it starts at another place in each chord.
  expect(pitches(arpeggio(harmony, "1:8 2 [1 3]"))).toBe(
    "60 / 64 / 60 67 / 60 / 69 / 62 74 / 62 / 69",
  );
  // The last turn is cut off where the chords end.
  expect(times(arpeggio(melody("[C4 E4]:2"), "1:4."))).toEqual([
    [0, 1.5],
    [1.5, 0.5],
  ]);
  // It doesn't matter in which order the notes are written.
  const [second, first] = [melody("r:4 [D4 F4]"), melody("[C4 E4]:4")];
  expect(pitches(arpeggio(stack(second, first), "1:8 2"))).toBe("60 / 64 / 62 / 65");
  // Nothing starts after the end, even if a chord is held for longer.
  const long = { length: beats(1), notes: melody("[C4 E4]:1").notes };
  expect(pitches(arpeggio(long, "1:4 2"))).toBe("60");
  // @ts-expect-error A pattern that has its place counts from the start of the song.
  expect(() => arpeggio(at(0, harmony), "1:8")).toThrow(
    "arpeggio: the pattern already has its place",
  );
  expect(() => arpeggio(harmony, "0:8")).toThrow("arpeggio: `0` isn't a note of a chord");
});

test("steps play a note in a rhythm", () => {
  const beat = steps("x.X. 3..o", "C4");
  expect(beat.length).toBe(beats(2));
  expect(times(beat)).toEqual([
    [0, 0.25],
    [0.5, 0.25],
    [1, 0.25],
    [1.75, 1],
  ]);
  expect(beat.notes.map(({ velocity }) => velocity)).toEqual([0.8, 1, 0.3, 0.8]);
});

test("steps can play any note, and be as long as you like", () => {
  const stabs = steps("x..x", "[C3 G3]:4@0.6", beats(1 / 3));
  expect(pitches(stabs)).toBe("48 55 / 48 55");
  expect(times(stabs).at(-1)).toEqual([1, 1]);
  expect(stabs.notes[0]?.velocity).toBe(0.6);
  expect(steps("x...|x...|x...|x...", "C4").length).toBe(bars(1));
});

test("steps that aren't whole ticks add up to a bar", () => {
  const seventh = beats(4 / 7);
  const line = repeat(steps("x", "C4", seventh), 7);
  for (const { length, notes } of [line, steps("xxxxxxx", "C4", bars(1) / 7)]) {
    expect(length).toBeCloseTo(bars(1), 6);
    expect(notes.at(-1)?.at).toBeCloseTo(6 * seventh, 6);
  }
  expect(steps("xxx|xxx|xxx", "C4", seventh).notes.length).toBe(9);
});

test("finds mistakes in steps", () => {
  expect(() => steps("x.y.", "C4")).toThrow("steps: `y` isn't a step");
  expect(() => steps("x...|x..", "C4")).toThrow(
    "steps: bar 2 lasts 0.75 beats, but bar 1 lasts 1.",
  );
  expect(() => steps("x...", "H2")).toThrow("steps: `H2` isn't a pitch");
  expect(() => steps("x...", "C4 E4")).toThrow("steps: `C4 E4` isn't one note");
  expect(() => steps("x...", "r")).toThrow("steps: `r` isn't one note");
});
