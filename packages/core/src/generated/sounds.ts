// Generated from crates/sounds by `bun run generate`. Do not edit.

import {effect, instrument, type Sidechain} from "../sounds.ts";
import type {Knob} from "./score.ts";

/**
 * The settings of everything that comes with Moonliner, such as `Sounds["instruments"]["synth"]`.
 */
export interface Sounds {
  /**
   * The instruments, by name.
   */
  instruments: {
    /**
     * Plays clapping hands, from one hard smack to a small crowd. Note 60 plays them as they are set, and other notes higher or lower.
     */
    clap: {
      /**
       * How many hands clap one after the other, as a whole number. 1 is a single clap, 4 the one of drum machines, and 8 a small crowd. Each hit keeps the value that it starts with. From 1 to 12, usually 4.
       */
      hands?: Knob;
      /**
       * How long it is from one hand to the next. 0.005 is a tight smack, 0.011 usual, and from 0.02 up each hand is heard by itself. Each hit keeps the value that it starts with. From 0.002 to 0.06 seconds, usually 0.011.
       */
      spreadSeconds?: Knob;
      /**
       * How long the last hand rings. 0.1 is dry, 0.3 usual, and 1 sounds like a hall. Each hit keeps the value that it starts with. From 0.02 to 4 seconds, usually 0.3.
       */
      decaySeconds?: Knob;
      /**
       * What the hands sound like. 700 is hollow, 1200 usual, and 2500 a sharp snap. From 200 to 8000 Hz, usually 1200. Moves by ratio.
       */
      toneHz?: Knob;
      /**
       * How narrow the sound of the hands is. 0.5 is airy, and from 4 up it whistles like a tone. From 0.1 to 20, usually 1.2. Moves by ratio.
       */
      q?: Knob;
      /**
       * How far the hands are apart from left to right. At 0 they are all in the middle. From 0 to 1, usually 0.3.
       */
      width?: Knob;
      /**
       * How hard the clap is driven. 6 makes it dense, and from 18 up it crunches. From 0 to 48 dB, usually 6.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.1.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays cowbells, which can also play the melodies of phonk. Note 60 plays the bell as it is set, and other notes higher or lower.
     */
    cowbell: {
      /**
       * The pitch of the bell, which is the lower of its two tones. The usual one is an octave above the note, so that a melody is in tune. 540 is an 808, 400 a large bell, and 800 a small one. From 100 to 4000 Hz, usually 523.251. Moves by ratio.
       */
      tuneHz?: Knob;
      /**
       * What the bell sounds like. 600 is dull and hollow, 850 usual, and 2500 thin and sharp. From 200 to 8000 Hz, usually 850. Moves by ratio.
       */
      toneHz?: Knob;
      /**
       * How much the stick stands out at the start. Little of it lets the bell sing like a lead, and much of it is short and dry. From 0 to 1, usually 0.8.
       */
      strikeLevel?: Knob;
      /**
       * How long the bell rings. 0.2 is muted, 0.8 usual, and 2 rings through the bar. Each hit keeps the value that it starts with. From 0.02 to 6 seconds, usually 0.8.
       */
      decaySeconds?: Knob;
      /**
       * How hard the bell is driven. 6 makes it fuller, and from 18 up it is the distorted bell of phonk. From 0 to 48 dB, usually 3.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays crash and ride cymbals. Note 60 plays them as they are set, and other notes higher or lower.
     */
    cymbal: {
      /**
       * The pitch of the metal, which is the lowest of its six tones. 210 is the dense metal of an 808, and from 500 up it sounds like small bells. From 60 to 2000 Hz, usually 210. Moves by ratio.
       */
      tuneHz?: Knob;
      /**
       * How much of it is noise and not metal. 0 sounds electronic like an 808, 0.5 like a real cymbal, and 1 is only hiss. From 0 to 1, usually 0.6.
       */
      noise?: Knob;
      /**
       * Takes away what is below this, which leaves only the shimmer. 3000 is thick and full, 7000 clean, and 11000 only air. From 500 to 16000 Hz, usually 2000. Moves by ratio.
       */
      lowCutHz?: Knob;
      /**
       * How long the cymbal rings. 1.5 is a splash, 5 a crash, and 8 a large one at the start of a chorus. Each hit keeps the value that it starts with. From 0.05 to 15 seconds, usually 5.
       */
      decaySeconds?: Knob;
      /**
       * How much the stick stands out at the start. Little of it lets the cymbal come in softly, and much of it cuts through the mix. From 0 to 1, usually 0.25.
       */
      strikeLevel?: Knob;
      /**
       * How loud the bell in the middle of the cymbal is. At 0 it is a crash, and from 0.5 up a ride with a clear ping. From 0 to 1, usually 0.
       */
      bellLevel?: Knob;
      /**
       * The pitch of the bell. 2000 is a heavy ride, and 5000 a small one. From 300 to 12000 Hz, usually 3300. Moves by ratio.
       */
      bellHz?: Knob;
      /**
       * How far the cymbal spreads from left to right. At 0 it is in the middle. From 0 to 1, usually 0.4.
       */
      width?: Knob;
      /**
       * How hard the cymbal is driven. More of it is louder, denser and rougher. From 0 to 48 dB, usually 3.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.1.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays hi-hats. A short note plays a closed one, and a quarter note or longer an open one, which the next note stops. Note 60 plays them as they are set, and other notes higher or lower.
     */
    hat: {
      /**
       * The pitch of the metal, which is the lowest of its six tones. 210 is the dense metal of an 808, and from 500 up it sounds like small bells. From 60 to 2000 Hz, usually 210. Moves by ratio.
       */
      tuneHz?: Knob;
      /**
       * How much of it is noise and not metal. 0 sounds electronic like an 808, 0.5 like a real cymbal, and 1 is only hiss. From 0 to 1, usually 0.4.
       */
      noise?: Knob;
      /**
       * Takes away what is below this, which leaves only the shimmer. 3000 is thick and full, 7000 clean, and 11000 only air. From 500 to 16000 Hz, usually 7000. Moves by ratio.
       */
      lowCutHz?: Knob;
      /**
       * How long a closed hat rings. 0.05 is a tick, 0.12 usual, and 0.25 loose. Each hit keeps the value that it starts with. From 0.01 to 1 seconds, usually 0.12.
       */
      closedDecaySeconds?: Knob;
      /**
       * How long an open hat rings. 0.3 is short and tight, and 1 washes over the beat. The next note always stops it. Each hit keeps the value that it starts with. From 0.05 to 5 seconds, usually 0.7.
       */
      openDecaySeconds?: Knob;
      /**
       * How long a note has to be to open the hat, where 960 is a quarter note. A quarter note or a longer one usually opens it, and shorter ones play it closed. Each hit keeps the value that it starts with. From 1 to 3840 ticks, usually 960. Follows the tempo.
       */
      openTicks?: Knob;
      /**
       * How hard the hat is driven. More of it is denser and rougher. From 0 to 48 dB, usually 6.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.25.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays bass drums and 808 basses. The drum ends on the pitch of the note, which is 31 for a usual kick, and slides with it.
     */
    kick: {
      /**
       * How far above the note the drum starts before its pitch falls, which is what punches. 0 is a plain bass, 22 the round thump of an 808, 36 a house or techno kick, and from 60 up it zaps like a laser. Each hit keeps the value that it starts with. From 0 to 84 semitones, usually 36.
       */
      dropSemitones?: Knob;
      /**
       * How long the pitch takes to fall to the note. 0.03 is a short knock, 0.1 a punch, and from 0.3 up the fall is heard as a dive. Each hit keeps the value that it starts with. From 0.002 to 2 seconds, usually 0.07.
       */
      dropSeconds?: Knob;
      /**
       * How the pitch falls. At 1 it falls fast at first, which is tight and hard. At 0 it falls evenly, which is rounder, and below 0 it stays up and falls late. Each hit keeps the value that it starts with. From -1 to 1, usually 1.
       */
      dropCurve?: Knob;
      /**
       * How long the drum rings. 0.2 is dry, 0.5 fills the time to the next beat, and an 808 bass needs 1 or more. Each hit keeps the value that it starts with. From 0.02 to 10 seconds, usually 0.5.
       */
      decaySeconds?: Knob;
      /**
       * How the drum fades. At 1 it falls fast at first and rings out softly, like an 808. At 0 it falls evenly, and below 0 it stays loud and stops suddenly, like the kicks of hard dance music. Each hit keeps the value that it starts with. From -1 to 1, usually 0.4.
       */
      decayCurve?: Knob;
      /**
       * How loud the click is at the start. It helps the drum to be heard on small speakers and in a full mix. From 0 to 1, usually 0.875.
       */
      clickLevel?: Knob;
      /**
       * What the click sounds like. 1000 is a knock on wood, 3000 the snap of a stick, and 10000 only a tick. From 200 to 16000 Hz, usually 3000. Moves by ratio.
       */
      clickHz?: Knob;
      /**
       * Takes away what is above this, which matters most if the drum is driven hard. 300 leaves a deep thud, and 20000 leaves all of its bite. From 50 to 20000 Hz, usually 10000. Moves by ratio.
       */
      highCutHz?: Knob;
      /**
       * What ends the drum. `byItself` lets it ring for as long as it decays, however short the note is. `withNote` also stops it when the note ends, so that an 808 bass can have rests. Usually "byItself".
       */
      stops?: "byItself" | "withNote";
      /**
       * How many notes can play at once. `poly` lets any number ring over each other. In `choke`, each note starts the sound again and stops the ones before, as a closed hi-hat does with an open one. In `mono`, a note that starts while another is held is tied to it: the sound goes on and only its pitch changes, with the envelopes and the `gainDb` of the first. If it is let go before the other, the voice goes back to that one. Usually "choke".
       */
      mode?: "choke" | "poly" | "mono";
      /**
       * How long a note takes to slide in from the pitch of the one before. From 0 to 10 seconds, usually 0.
       */
      glideSeconds?: Knob;
      /**
       * Whether every note slides, or only one that starts while the one before is held. Usually "always".
       */
      glideMode?: "always" | "tied";
      /**
       * How hard the drum is driven. 6 makes it fuller, 18 rough and louder, and from 30 up it is the distorted tone of hardtekk and gabber. From 0 to 48 dB, usually 4.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays a stick on the rim of a drum, and claves and wood blocks as well. Note 60 plays it as it is set, and other notes higher or lower.
     */
    rim: {
      /**
       * The pitch of the stick. 800 is a wood block, 1700 a rim shot, and 2500 claves. From 200 to 8000 Hz, usually 1700. Moves by ratio.
       */
      tuneHz?: Knob;
      /**
       * The pitch of the drum below the stick. 250 is a deep snare drum, and 450 a small one. From 80 to 2000 Hz, usually 450. Moves by ratio.
       */
      shellHz?: Knob;
      /**
       * How much of the drum is heard. At 0 only the stick is left, like claves or a wood block. From 0 to 1, usually 0.5.
       */
      shellLevel?: Knob;
      /**
       * How long it rings. 0.02 is a dry tick, and from 0.15 up the tones can be heard as notes. Each hit keeps the value that it starts with. From 0.005 to 1 seconds, usually 0.035.
       */
      decaySeconds?: Knob;
      /**
       * How loud the click is at the start. It helps the drum to be heard on small speakers and in a full mix. From 0 to 1, usually 0.75.
       */
      clickLevel?: Knob;
      /**
       * What the click sounds like. 1000 is a knock on wood, 3000 the snap of a stick, and 10000 only a tick. From 200 to 16000 Hz, usually 4000. Moves by ratio.
       */
      clickHz?: Knob;
      /**
       * How hard the rim is driven. More of it is louder, harder and more metallic. From 0 to 48 dB, usually 6.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.1.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays a recording at any pitch, such as a drum, a voice or a note of a piano.
     */
    sampler: {
      /**
       * The sound to play. The id of a recording in the score.
       */
      recording: string;
      /**
       * The pitch that is heard in the recording. A note of this pitch plays it as it is, and all others play it higher or lower, and so faster or slower. Fractions tune a recording that is between two keys. From 0 to 127, usually 60.
       */
      rootPitch?: Knob;
      /**
       * How far the sound is above the note. From -48 to 48, usually 0.
       */
      semitones?: Knob;
      /**
       * Where in the recording a note starts. What comes before is left out. From 0 to 3600 seconds, usually 0.
       */
      startSeconds?: Knob;
      /**
       * Where in the recording a note stops, if it is before the end of the recording. From 0 to 3600 seconds, usually 3600.
       */
      endSeconds?: Knob;
      /**
       * Which way the recording is played. `backward` starts at `endSeconds` and goes back to `startSeconds`, so that a drum swells up and then stops. Usually "forward".
       */
      direction?: "forward" | "backward";
      /**
       * What ends the sound. `byItself` plays the recording to its end, however short the note is, which suits drums. `withNote` lets it fade when the note ends, which suits chords and melodies. A loop always stops with the note. Usually "byItself".
       */
      stops?: "byItself" | "withNote";
      /**
       * Whether a part of the recording repeats for as long as the note is held, so that a short recording can play a long note. `forward` starts the part again and again, and `pingPong` plays it forwards and backwards in turn. Usually "off".
       */
      loop?: "off" | "forward" | "pingPong";
      /**
       * Where in the recording the loop starts. After the attack, where the sound has settled, it is heard the least. A `forward` loop has to start above 0 to be smooth, because its end turns into what comes before its start. From 0 to 3600 seconds, usually 0.
       */
      loopStartSeconds?: Knob;
      /**
       * Where in the recording the loop ends, if it is before `endSeconds`. Nothing repeats if this isn't after the start of the loop. From 0 to 3600 seconds, usually 3600.
       */
      loopEndSeconds?: Knob;
      /**
       * How long the end of a `forward` loop takes to turn into its start, which hides the place where it repeats. It can't be longer than the loop, or than what comes before the loop in the recording. From 0 to 10 seconds, usually 0.05.
       */
      loopCrossfadeSeconds?: Knob;
      /**
       * How many notes can play at once. `poly` lets any number ring over each other. In `choke`, each note starts the sound again and stops the ones before, as a closed hi-hat does with an open one. In `mono`, a note that starts while another is held is tied to it: the sound goes on and only its pitch changes, with the envelopes and the `gainDb` of the first. If it is let go before the other, the voice goes back to that one. Usually "poly".
       */
      mode?: "poly" | "choke" | "mono";
      /**
       * How long a note takes to slide in from the pitch of the one before. From 0 to 10 seconds, usually 0.
       */
      glideSeconds?: Knob;
      /**
       * Whether every note slides, or only one that starts while the one before is held. Usually "always".
       */
      glideMode?: "always" | "tied";
      /**
       * How long the sound takes to rise when a note starts. At 0 it is there at once. From 0 to 20 seconds, usually 0.
       */
      attackSeconds?: Knob;
      /**
       * How long the sound stays at its highest. From 0 to 20 seconds, usually 0.
       */
      holdSeconds?: Knob;
      /**
       * How long the sound then takes to fall to the sustain. From 0.001 to 20 seconds, usually 0.3.
       */
      decaySeconds?: Knob;
      /**
       * How long the sound takes to fade after the note is let go. From 0.002 to 20 seconds, usually 0.05.
       */
      releaseSeconds?: Knob;
      /**
       * How the decay and the release fall: in a straight line at 0, fast at first above 0, and fast at the end below 0. From -1 to 1, usually 0.5.
       */
      curve?: Knob;
      /**
       * Where the sound stays for as long as the note is held. 1 is the highest. From 0 to 1, usually 1.
       */
      sustain?: Knob;
      /**
       * How much quieter a soft note is. At 0 all notes are equally loud, and at 1 the level is the square of the velocity. From 0 to 1, usually 1.
       */
      velocityToLevel?: Knob;
      /**
       * Where the highs start to disappear. A low cutoff sounds dark and far away, and one that rises slowly opens the sound up. At 20000 for the whole song, nothing is changed. From 20 to 20000 Hz, usually 20000. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 is neutral, and from about 4 up the cutoff whistles. From 0.5 to 20, usually 0.707. Moves by ratio.
       */
      resonance?: Knob;
    };
    /**
     * Plays shakers, maracas and tambourines. Note 60 plays them as they are set, and other notes higher or lower.
     */
    shaker: {
      /**
       * What the beads sound like. 3000 is a cabasa or a wooden shaker, 8000 usual, and 12000 fine sand. From 500 to 16000 Hz, usually 8000. Moves by ratio.
       */
      toneHz?: Knob;
      /**
       * How many beads fall. 100 rattles like a few dry peas, 3000 is usual, and from 8000 up it is a smooth hiss. From 20 to 20000, usually 3000. Moves by ratio.
       */
      beadsPerSecond?: Knob;
      /**
       * How long the beads take to get to the other side. 0 is a hard shake that is right on time, and 0.05 a lazy one that is loudest a little later. Each hit keeps the value that it starts with. From 0 to 0.5 seconds, usually 0.
       */
      swellSeconds?: Knob;
      /**
       * How long it then takes to fade. 0.06 is a tight maraca, 0.12 usual, and 0.5 a tambourine that rings. Each hit keeps the value that it starts with. From 0.01 to 3 seconds, usually 0.12.
       */
      decaySeconds?: Knob;
      /**
       * How much of it is metal and not beads. 0 is a shaker, and from 0.5 up it is a tambourine or sleigh bells. From 0 to 1, usually 0.
       */
      jingles?: Knob;
      /**
       * How far the beads spread from left to right. At 0 they are all in the middle. From 0 to 1, usually 0.
       */
      width?: Knob;
      /**
       * How hard the shaker is driven. More of it is denser and rougher. From 0 to 48 dB, usually 6.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.3.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays snare drums. Note 60 plays the drum as it is set, and other notes higher or lower.
     */
    snare: {
      /**
       * The pitch of the drum itself. 140 is deep and fat, 190 usual, and 300 tight and high. From 60 to 1000 Hz, usually 190. Moves by ratio.
       */
      tuneHz?: Knob;
      /**
       * How far the pitch falls at the start. More of it punches harder, and from 24 up it sounds like a laser. Each hit keeps the value that it starts with. From 0 to 48 semitones, usually 7.
       */
      dropSemitones?: Knob;
      /**
       * How loud the drum itself is. Without it, only the hiss of the wires is left. From 0 to 1, usually 0.8.
       */
      bodyLevel?: Knob;
      /**
       * How long the drum itself rings. 0.1 is a dry knock, and 0.4 an open drum. Each hit keeps the value that it starts with. From 0.01 to 2 seconds, usually 0.18.
       */
      bodyDecaySeconds?: Knob;
      /**
       * How loud the wires are that rattle below the drum. Without them, it is a tom. From 0 to 1, usually 0.8.
       */
      snapLevel?: Knob;
      /**
       * How long the wires rattle. 0.1 is tight, 0.3 usual, and 0.6 a big snare for slow songs. Each hit keeps the value that it starts with. From 0.01 to 3 seconds, usually 0.3.
       */
      snapDecaySeconds?: Knob;
      /**
       * What the wires sound like. 2000 is dark and papery, 5000 crisp, and 9000 thin and sharp. From 500 to 14000 Hz, usually 4500. Moves by ratio.
       */
      snapHz?: Knob;
      /**
       * How hard the whole snare is driven. 6 glues the drum and the wires together, and from 18 up it crunches. From 0 to 48 dB, usually 3.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.1.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
    };
    /**
     * Plays basses, leads, pads and all other sounds of electronic music.
     */
    synth: {
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
      /**
       * How many notes can play at once. `poly` lets any number ring over each other. In `choke`, each note starts the sound again and stops the ones before, as a closed hi-hat does with an open one. In `mono`, a note that starts while another is held is tied to it: the sound goes on and only its pitch changes, with the envelopes and the `gainDb` of the first. If it is let go before the other, the voice goes back to that one. Usually "poly".
       */
      mode?: "poly" | "choke" | "mono";
      /**
       * How long a note takes to slide in from the pitch of the one before. From 0 to 10 seconds, usually 0.
       */
      glideSeconds?: Knob;
      /**
       * Whether every note slides, or only one that starts while the one before is held. Usually "always".
       */
      glideMode?: "always" | "tied";
      /**
       * The waves of oscillator a. `sine`, `triangle`, `saw` and `square` are one wave each. In the others, `aPosition` goes from wave to wave. `shapes`: a sine at 0, a triangle at 0.333, a saw at 0.667 and a square at 1. `pulse`: up for 50% of the time at 0, like a square, and for 5% at 1. This is the choice for 8-bit music, whose thin pulses are at 0.556 (25%) and 0.833 (12.5%). `vowels`: a, e, i, o and u, every 0.25. `bells`: from soft to bright. `organ`: one drawbar after the other. `digital`: a sine in fewer and fewer steps, which gets gritty. Usually "shapes".
       */
      aTable?: "shapes" | "sine" | "triangle" | "saw" | "square" | "pulse" | "vowels" | "bells" | "organ" | "digital";
      /**
       * Where in the wave a note starts: at a random place, which is the same in every render, or always at the same one. Many voices that start the same are louder at first, like a hit. Usually "random".
       */
      aStart?: "random" | "same";
      /**
       * How many voices oscillator a has. All together are as loud as one. From 1 to 16, usually 1. Can't move.
       */
      aUnison?: number;
      /**
       * Where oscillator a is, from the left at -1 to the right at 1. From -1 to 1, usually 0.
       */
      aPan?: Knob;
      /**
       * How far into the wave oscillator a is, where 1 is a whole turn. This is on top of a random start. From 0 to 1, usually 0.
       */
      aPhase?: Knob;
      /**
       * How far the voices are spread between the left and the right. At 0 they are all in the middle. Needs an `aUnison` of more than 1. From 0 to 1, usually 0.5.
       */
      aWidth?: Knob;
      /**
       * Where oscillator a is in its table, from the first wave at 0 to the last at 1. Between two waves it is a mix of both. Does nothing if `aTable` is a single wave. From 0 to 1, usually 0.
       */
      aPosition?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToAPosition?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToAPosition?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToAPosition?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToAPosition?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToAPosition?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToAPosition?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToAPosition?: Knob;
      /**
       * How loud oscillator a is. From 0 to 1, usually 1.
       */
      aLevel?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToALevel?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToALevel?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToALevel?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToALevel?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToALevel?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToALevel?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToALevel?: Knob;
      /**
       * How far oscillator a is above the note. Fractions tune it finely. From -48 to 48 semitones, usually 0.
       */
      aSemitones?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -48 to 48 semitones, usually 0.
       */
      keyToASemitones?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -48 to 48 semitones, usually 0.
       */
      chanceToASemitones?: Knob;
      /**
       * What envelope 1 adds at its highest. From -48 to 48 semitones, usually 0.
       */
      envelope1ToASemitones?: Knob;
      /**
       * What envelope 2 adds at its highest. From -48 to 48 semitones, usually 0.
       */
      envelope2ToASemitones?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -48 to 48 semitones, usually 0.
       */
      lfo1ToASemitones?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -48 to 48 semitones, usually 0.
       */
      lfo2ToASemitones?: Knob;
      /**
       * How far the outer voices are out of tune. The others are evenly between them. Needs an `aUnison` of more than 1. From 0 to 100 cents, usually 12.
       */
      aDetuneCents?: Knob;
      /**
       * What envelope 1 adds at its highest. From -100 to 100 cents, usually 0.
       */
      envelope1ToADetuneCents?: Knob;
      /**
       * What envelope 2 adds at its highest. From -100 to 100 cents, usually 0.
       */
      envelope2ToADetuneCents?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -100 to 100 cents, usually 0.
       */
      lfo1ToADetuneCents?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -100 to 100 cents, usually 0.
       */
      lfo2ToADetuneCents?: Knob;
      /**
       * The waves of oscillator b. `sine`, `triangle`, `saw` and `square` are one wave each. In the others, `bPosition` goes from wave to wave. `shapes`: a sine at 0, a triangle at 0.333, a saw at 0.667 and a square at 1. `pulse`: up for 50% of the time at 0, like a square, and for 5% at 1. This is the choice for 8-bit music, whose thin pulses are at 0.556 (25%) and 0.833 (12.5%). `vowels`: a, e, i, o and u, every 0.25. `bells`: from soft to bright. `organ`: one drawbar after the other. `digital`: a sine in fewer and fewer steps, which gets gritty. Usually "shapes".
       */
      bTable?: "shapes" | "sine" | "triangle" | "saw" | "square" | "pulse" | "vowels" | "bells" | "organ" | "digital";
      /**
       * Where in the wave a note starts: at a random place, which is the same in every render, or always at the same one. Many voices that start the same are louder at first, like a hit. Usually "random".
       */
      bStart?: "random" | "same";
      /**
       * How many voices oscillator b has. All together are as loud as one. From 1 to 16, usually 1. Can't move.
       */
      bUnison?: number;
      /**
       * Where oscillator b is, from the left at -1 to the right at 1. From -1 to 1, usually 0.
       */
      bPan?: Knob;
      /**
       * How far into the wave oscillator b is, where 1 is a whole turn. This is on top of a random start. From 0 to 1, usually 0.
       */
      bPhase?: Knob;
      /**
       * How far the voices are spread between the left and the right. At 0 they are all in the middle. Needs an `bUnison` of more than 1. From 0 to 1, usually 0.5.
       */
      bWidth?: Knob;
      /**
       * Where oscillator b is in its table, from the first wave at 0 to the last at 1. Between two waves it is a mix of both. Does nothing if `bTable` is a single wave. From 0 to 1, usually 0.
       */
      bPosition?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToBPosition?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToBPosition?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToBPosition?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToBPosition?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToBPosition?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToBPosition?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToBPosition?: Knob;
      /**
       * How loud oscillator b is. From 0 to 1, usually 0.
       */
      bLevel?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToBLevel?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToBLevel?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToBLevel?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToBLevel?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToBLevel?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToBLevel?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToBLevel?: Knob;
      /**
       * How far oscillator b is above the note. Fractions tune it finely. From -48 to 48 semitones, usually 0.
       */
      bSemitones?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -48 to 48 semitones, usually 0.
       */
      keyToBSemitones?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -48 to 48 semitones, usually 0.
       */
      chanceToBSemitones?: Knob;
      /**
       * What envelope 1 adds at its highest. From -48 to 48 semitones, usually 0.
       */
      envelope1ToBSemitones?: Knob;
      /**
       * What envelope 2 adds at its highest. From -48 to 48 semitones, usually 0.
       */
      envelope2ToBSemitones?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -48 to 48 semitones, usually 0.
       */
      lfo1ToBSemitones?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -48 to 48 semitones, usually 0.
       */
      lfo2ToBSemitones?: Knob;
      /**
       * How far the outer voices are out of tune. The others are evenly between them. Needs an `bUnison` of more than 1. From 0 to 100 cents, usually 12.
       */
      bDetuneCents?: Knob;
      /**
       * What envelope 1 adds at its highest. From -100 to 100 cents, usually 0.
       */
      envelope1ToBDetuneCents?: Knob;
      /**
       * What envelope 2 adds at its highest. From -100 to 100 cents, usually 0.
       */
      envelope2ToBDetuneCents?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -100 to 100 cents, usually 0.
       */
      lfo1ToBDetuneCents?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -100 to 100 cents, usually 0.
       */
      lfo2ToBDetuneCents?: Knob;
      /**
       * How far oscillator b pushes the wave of a back and forth, where 1 is a whole turn. This is known as frequency modulation, and 0.16 is a modulation index of 1. b needs no level for it. The tone is harmonic if b is a whole number of times as high as a: `bSemitones` at 12 is 2:1 and 19.02 is 3:1. From 0 to 1, usually 0.
       */
      fmAmount?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToFmAmount?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToFmAmount?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToFmAmount?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToFmAmount?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToFmAmount?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToFmAmount?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToFmAmount?: Knob;
      /**
       * How much oscillator a is multiplied by b, which is known as ring modulation. b needs no level for it. From 0 to 1, usually 0.
       */
      ringAmount?: Knob;
      /**
       * Whether oscillator a starts its wave again with every turn of b. Its pitch then changes the colour of the sound, and b sets the pitch. Usually "off".
       */
      sync?: "off" | "on";
      /**
       * How loud the sub is. From 0 to 1, usually 0.
       */
      subLevel?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToSubLevel?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToSubLevel?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToSubLevel?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToSubLevel?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToSubLevel?: Knob;
      /**
       * How far the sub is below the note. -12 is an octave. Only used if there is a sub. From -48 to 0 semitones, usually -12.
       */
      subSemitones?: Knob;
      /**
       * The wave of the sub. Usually "sine".
       */
      subShape?: "sine" | "triangle" | "saw" | "square";
      /**
       * Whether the sub goes through the filters, or around them, which keeps the bass firm however the filters move. Usually "filters".
       */
      subRouting?: "filters" | "direct";
      /**
       * How loud the noise is. From 0 to 1, usually 0.
       */
      noiseLevel?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToNoiseLevel?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToNoiseLevel?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToNoiseLevel?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToNoiseLevel?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToNoiseLevel?: Knob;
      /**
       * The colour of the noise, from dark at -1 to bright at 1. At 0 it is white, which has as much of every frequency. Only used if there is noise. From -1 to 1, usually 0.
       */
      noiseColor?: Knob;
      /**
       * How far the sound is above the note. From -48 to 48, usually 0.
       */
      semitones?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -48 to 48 semitones, usually 0.
       */
      keyToSemitones?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -48 to 48 semitones, usually 0.
       */
      chanceToSemitones?: Knob;
      /**
       * What envelope 1 adds at its highest. From -48 to 48 semitones, usually 0.
       */
      envelope1ToSemitones?: Knob;
      /**
       * What envelope 2 adds at its highest. From -48 to 48 semitones, usually 0.
       */
      envelope2ToSemitones?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -48 to 48 semitones, usually 0.
       */
      lfo1ToSemitones?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -48 to 48 semitones, usually 0.
       */
      lfo2ToSemitones?: Knob;
      /**
       * What the filter takes away. The low passes take what is above the cutoff, and the high passes what is below it. They fall by 12 or 24 dB per octave. `bandPass` takes what is far from the cutoff, and `notch` what is close to it. `comb` lets the cutoff and all its overtones ring, like a string. It gets no higher than 16 kHz, and the higher it is, the shorter it rings. `vowel` is a mouth, which is deeper below 1000 Hz and higher above it. It gets quieter as the resonance rises. Usually "off".
       */
      filter1Type?:
        "off" | "lowPass12" | "lowPass24" | "highPass12" | "highPass24" | "bandPass" | "notch" | "comb" | "vowel";
      /**
       * The vowel: a, e, i, o and u, every 0.25. Only used if `filter1Type` is `vowel`. From 0 to 1, usually 0.
       */
      filter1Vowel?: Knob;
      /**
       * What full velocity adds. From -1 to 1, usually 0.
       */
      velocityToFilter1Vowel?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToFilter1Vowel?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToFilter1Vowel?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToFilter1Vowel?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToFilter1Vowel?: Knob;
      /**
       * Where the filter starts to work. `keyToFilter1Semitones` at 12 lets it follow the note. Does nothing while `filter1Type` is `off`. From 20 to 20000 Hz, usually 1000. Moves by ratio.
       */
      filter1CutoffHz?: Knob;
      /**
       * What full velocity adds. From -120 to 120 semitones, usually 0.
       */
      velocityToFilter1Semitones?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -120 to 120 semitones, usually 0.
       */
      keyToFilter1Semitones?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -120 to 120 semitones, usually 0.
       */
      chanceToFilter1Semitones?: Knob;
      /**
       * What envelope 1 adds at its highest. From -120 to 120 semitones, usually 0.
       */
      envelope1ToFilter1Semitones?: Knob;
      /**
       * What envelope 2 adds at its highest. From -120 to 120 semitones, usually 0.
       */
      envelope2ToFilter1Semitones?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -120 to 120 semitones, usually 0.
       */
      lfo1ToFilter1Semitones?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -120 to 120 semitones, usually 0.
       */
      lfo2ToFilter1Semitones?: Knob;
      /**
       * How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 is neutral, and from about 4 up the cutoff whistles. A band-pass and a notch get narrower instead, and a comb rings for longer. Does nothing while `filter1Type` is `off`. From 0.5 to 20, usually 0.707. Moves by ratio.
       */
      filter1Resonance?: Knob;
      /**
       * What full velocity adds. From -20 to 20, usually 0.
       */
      velocityToFilter1Resonance?: Knob;
      /**
       * What envelope 1 adds at its highest. From -20 to 20, usually 0.
       */
      envelope1ToFilter1Resonance?: Knob;
      /**
       * What envelope 2 adds at its highest. From -20 to 20, usually 0.
       */
      envelope2ToFilter1Resonance?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -20 to 20, usually 0.
       */
      lfo1ToFilter1Resonance?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -20 to 20, usually 0.
       */
      lfo2ToFilter1Resonance?: Knob;
      /**
       * How hard the filter is driven. This adds overtones and makes quiet sounds louder. It also presses the resonance down, so a filter that is driven hard whistles less. Does nothing while `filter1Type` is `off`. From 0 to 24 dB, usually 0.
       */
      filter1DriveDb?: Knob;
      /**
       * What the filter takes away. The low passes take what is above the cutoff, and the high passes what is below it. They fall by 12 or 24 dB per octave. `bandPass` takes what is far from the cutoff, and `notch` what is close to it. `comb` lets the cutoff and all its overtones ring, like a string. It gets no higher than 16 kHz, and the higher it is, the shorter it rings. Usually "off".
       */
      filter2Type?: "off" | "lowPass12" | "lowPass24" | "highPass12" | "highPass24" | "bandPass" | "notch" | "comb";
      /**
       * Where the filter starts to work. `keyToFilter2Semitones` at 12 lets it follow the note. Does nothing while `filter2Type` is `off`. From 20 to 20000 Hz, usually 1000. Moves by ratio.
       */
      filter2CutoffHz?: Knob;
      /**
       * What full velocity adds. From -120 to 120 semitones, usually 0.
       */
      velocityToFilter2Semitones?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -120 to 120 semitones, usually 0.
       */
      keyToFilter2Semitones?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -120 to 120 semitones, usually 0.
       */
      chanceToFilter2Semitones?: Knob;
      /**
       * What envelope 1 adds at its highest. From -120 to 120 semitones, usually 0.
       */
      envelope1ToFilter2Semitones?: Knob;
      /**
       * What envelope 2 adds at its highest. From -120 to 120 semitones, usually 0.
       */
      envelope2ToFilter2Semitones?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -120 to 120 semitones, usually 0.
       */
      lfo1ToFilter2Semitones?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -120 to 120 semitones, usually 0.
       */
      lfo2ToFilter2Semitones?: Knob;
      /**
       * How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 is neutral, and from about 4 up the cutoff whistles. A band-pass and a notch get narrower instead, and a comb rings for longer. Does nothing while `filter2Type` is `off`. From 0.5 to 20, usually 0.707. Moves by ratio.
       */
      filter2Resonance?: Knob;
      /**
       * What full velocity adds. From -20 to 20, usually 0.
       */
      velocityToFilter2Resonance?: Knob;
      /**
       * What envelope 1 adds at its highest. From -20 to 20, usually 0.
       */
      envelope1ToFilter2Resonance?: Knob;
      /**
       * What envelope 2 adds at its highest. From -20 to 20, usually 0.
       */
      envelope2ToFilter2Resonance?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -20 to 20, usually 0.
       */
      lfo1ToFilter2Resonance?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -20 to 20, usually 0.
       */
      lfo2ToFilter2Resonance?: Knob;
      /**
       * How hard the filter is driven. This adds overtones and makes quiet sounds louder. It also presses the resonance down, so a filter that is driven hard whistles less. Does nothing while `filter2Type` is `off`. From 0 to 24 dB, usually 0.
       */
      filter2DriveDb?: Knob;
      /**
       * Whether the sound goes through one filter after the other, or through both side by side. Then each gets half of the sound, and one that is `off` lets its half through as it is. Usually "series".
       */
      filterRouting?: "series" | "parallel";
      /**
       * How long the sound takes to rise when a note starts. From 0.0005 to 20 seconds, usually 0.005.
       */
      attackSeconds?: Knob;
      /**
       * How long the sound stays at its highest. From 0 to 20 seconds, usually 0.
       */
      holdSeconds?: Knob;
      /**
       * How long the sound then takes to fall to the sustain. From 0.001 to 20 seconds, usually 0.3.
       */
      decaySeconds?: Knob;
      /**
       * How long the sound takes to fade after the note is let go. From 0.002 to 20 seconds, usually 0.05.
       */
      releaseSeconds?: Knob;
      /**
       * How the decay and the release fall: in a straight line at 0, fast at first above 0, and fast at the end below 0. From -1 to 1, usually 0.5.
       */
      curve?: Knob;
      /**
       * Where the sound stays for as long as the note is held. 1 is the highest. From 0 to 1, usually 1.
       */
      sustain?: Knob;
      /**
       * How loud every note is. Notes that play at once add up, and at the usual level four of them have room. From 0 to 1, usually 0.25.
       */
      level?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToLevel?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToLevel?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToLevel?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToLevel?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToLevel?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToLevel?: Knob;
      /**
       * How much quieter a soft note is. At 0 all notes are equally loud, and at 1 the level is the square of the velocity. From 0 to 1, usually 1.
       */
      velocityToLevel?: Knob;
      /**
       * Where the whole synth is, from the left at -1 to the right at 1. From -1 to 1, usually 0.
       */
      pan?: Knob;
      /**
       * What each octave above middle C adds and each below takes away. From -1 to 1, usually 0.
       */
      keyToPan?: Knob;
      /**
       * What chance adds or takes away at most, for each note. From -1 to 1, usually 0.
       */
      chanceToPan?: Knob;
      /**
       * What envelope 1 adds at its highest. From -1 to 1, usually 0.
       */
      envelope1ToPan?: Knob;
      /**
       * What envelope 2 adds at its highest. From -1 to 1, usually 0.
       */
      envelope2ToPan?: Knob;
      /**
       * What LFO 1 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo1ToPan?: Knob;
      /**
       * What LFO 2 adds at its highest and takes away at its lowest. From -1 to 1, usually 0.
       */
      lfo2ToPan?: Knob;
      /**
       * How long envelope 1 takes to rise when a note starts. At 0 it is there at once. From 0 to 20 seconds, usually 0.005.
       */
      envelope1AttackSeconds?: Knob;
      /**
       * How long envelope 1 stays at its highest. From 0 to 20 seconds, usually 0.
       */
      envelope1HoldSeconds?: Knob;
      /**
       * How long envelope 1 then takes to fall to the sustain. From 0.001 to 20 seconds, usually 0.3.
       */
      envelope1DecaySeconds?: Knob;
      /**
       * How long envelope 1 takes to fade after the note is let go. From 0.002 to 20 seconds, usually 0.3.
       */
      envelope1ReleaseSeconds?: Knob;
      /**
       * How the decay and the release fall: in a straight line at 0, fast at first above 0, and fast at the end below 0. From -1 to 1, usually 0.5.
       */
      envelope1Curve?: Knob;
      /**
       * Where envelope 1 stays for as long as the note is held. 1 is the highest. From 0 to 1, usually 0.
       */
      envelope1Sustain?: Knob;
      /**
       * How long envelope 2 takes to rise when a note starts. At 0 it is there at once. From 0 to 20 seconds, usually 0.005.
       */
      envelope2AttackSeconds?: Knob;
      /**
       * How long envelope 2 stays at its highest. From 0 to 20 seconds, usually 0.
       */
      envelope2HoldSeconds?: Knob;
      /**
       * How long envelope 2 then takes to fall to the sustain. From 0.001 to 20 seconds, usually 0.3.
       */
      envelope2DecaySeconds?: Knob;
      /**
       * How long envelope 2 takes to fade after the note is let go. From 0.002 to 20 seconds, usually 0.3.
       */
      envelope2ReleaseSeconds?: Knob;
      /**
       * How the decay and the release fall: in a straight line at 0, fast at first above 0, and fast at the end below 0. From -1 to 1, usually 0.5.
       */
      envelope2Curve?: Knob;
      /**
       * Where envelope 2 stays for as long as the note is held. 1 is the highest. From 0 to 1, usually 0.
       */
      envelope2Sustain?: Knob;
      /**
       * How it moves. The random shapes take another height with each turn, and `randomSmooth` glides there. Usually "sine".
       */
      lfo1Shape?: "sine" | "triangle" | "sawUp" | "sawDown" | "square" | "randomSteps" | "randomSmooth";
      /**
       * What sets the speed of the movement: `lfo1RateHz`, or `lfo1CycleTicks`, which follows the tempo. Usually "hertz".
       */
      lfo1Timing?: "hertz" | "tempo";
      /**
       * How often it moves up and down in a second. Below 1 it drifts, and from about 4 up it wobbles. It only counts if `lfo1Timing` is "hertz". From 0.01 to 50 Hz, usually 4. Moves by ratio.
       */
      lfo1RateHz?: Knob;
      /**
       * How long it takes to move up and down once, where 960 is a quarter note. It only counts if `lfo1Timing` is "tempo". From 30 to 61440 ticks, usually 960. Follows the tempo.
       */
      lfo1CycleTicks?: Knob;
      /**
       * Whether it starts again with every note, or runs through the whole song. Notes that are tied to another one don't start it again. Usually "note".
       */
      lfo1Start?: "note" | "song";
      /**
       * Where in its shape it starts, where 1 is a whole turn. From 0 to 1, usually 0.
       */
      lfo1Phase?: Knob;
      /**
       * How long after the start of a note it begins to move anything, which suits a vibrato. From 0 to 20 seconds, usually 0.
       */
      lfo1DelaySeconds?: Knob;
      /**
       * How long it then takes to move all the way. From 0 to 20 seconds, usually 0.
       */
      lfo1FadeSeconds?: Knob;
      /**
       * How it moves. The random shapes take another height with each turn, and `randomSmooth` glides there. Usually "sine".
       */
      lfo2Shape?: "sine" | "triangle" | "sawUp" | "sawDown" | "square" | "randomSteps" | "randomSmooth";
      /**
       * What sets the speed of the movement: `lfo2RateHz`, or `lfo2CycleTicks`, which follows the tempo. Usually "hertz".
       */
      lfo2Timing?: "hertz" | "tempo";
      /**
       * How often it moves up and down in a second. Below 1 it drifts, and from about 4 up it wobbles. It only counts if `lfo2Timing` is "hertz". From 0.01 to 50 Hz, usually 4. Moves by ratio.
       */
      lfo2RateHz?: Knob;
      /**
       * How long it takes to move up and down once, where 960 is a quarter note. It only counts if `lfo2Timing` is "tempo". From 30 to 61440 ticks, usually 960. Follows the tempo.
       */
      lfo2CycleTicks?: Knob;
      /**
       * Whether it starts again with every note, or runs through the whole song. Notes that are tied to another one don't start it again. Usually "note".
       */
      lfo2Start?: "note" | "song";
      /**
       * Where in its shape it starts, where 1 is a whole turn. From 0 to 1, usually 0.
       */
      lfo2Phase?: Knob;
      /**
       * How long after the start of a note it begins to move anything, which suits a vibrato. From 0 to 20 seconds, usually 0.
       */
      lfo2DelaySeconds?: Knob;
      /**
       * How long it then takes to move all the way. From 0 to 20 seconds, usually 0.
       */
      lfo2FadeSeconds?: Knob;
    };
    /**
     * Plays toms, congas and other drums that are tuned. The drum plays the pitch of the note, which is 41 for a low tom and 50 for a high one.
     */
    tom: {
      /**
       * How far above the note the drum starts before its pitch falls. 2 is an 808 or a conga, 5 a tom that is hit hard, and from 12 up it sounds like the electronic drums of the eighties. Each hit keeps the value that it starts with. From 0 to 48 semitones, usually 4.
       */
      dropSemitones?: Knob;
      /**
       * How long the pitch takes to fall to the note. 0.05 only adds a knock, and from 0.2 up the fall can be heard as a slide. Each hit keeps the value that it starts with. From 0.002 to 2 seconds, usually 0.1.
       */
      dropSeconds?: Knob;
      /**
       * How long the drum rings. 0.3 is a conga or a damped tom, 0.8 usual, and 2 an open floor tom. Each hit keeps the value that it starts with. From 0.02 to 6 seconds, usually 0.8.
       */
      decaySeconds?: Knob;
      /**
       * How much of the skin is heard next to the note. At 0 it is as pure as an 808, 0.3 sounds like a real drum, and 1 hollow like a barrel. More of it leaves less of the note, which is a little quieter. From 0 to 1, usually 0.3.
       */
      overtones?: Knob;
      /**
       * How loud the click is at the start. It helps the drum to be heard on small speakers and in a full mix. From 0 to 1, usually 0.5.
       */
      clickLevel?: Knob;
      /**
       * What the click sounds like. 1000 is a knock on wood, 3000 the snap of a stick, and 10000 only a tick. From 200 to 16000 Hz, usually 2500. Moves by ratio.
       */
      clickHz?: Knob;
      /**
       * How hard the drum is driven. 6 makes it fuller, and from 18 up it growls. From 0 to 48 dB, usually 3.
       */
      driveDb?: Knob;
      /**
       * How different each hit is from the others in level, pitch and noise. At 0 they are all the same, as on a drum machine that plays recordings. More of it keeps fast notes from sounding like a machine gun. Each hit keeps the value that it starts with. From 0 to 1, usually 0.1.
       */
      variation?: Knob;
      /**
       * Any whole number. Another one gives the sound other chances, so that the same notes on two tracks don't sound exactly the same. From 0 to 9999, usually 0. Can't move.
       */
      seed?: number;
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
       * The middle of what is left of the sound. From 20 to 20000 Hz, usually 1000. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      q?: Knob;
    };
    /**
     * Makes the sound rough and digital, like an early sampler or a game console.
     */
    bitcrusher: {
      /**
       * How finely the level is measured. At 8 there is a little grit, and below 4 the sound breaks up and quiet parts disappear. From 1 to 16, usually 8.
       */
      bits?: Knob;
      /**
       * How many samples there are in a second. The fewer, the duller the sound and the louder the tones that don't belong to it. 12000 is like an old sampler, and below 4000 it is like a broken toy. From 100 to 48000 Hz, usually 12000. Moves by ratio.
       */
      sampleRateHz?: Knob;
      /**
       * How much of the result is crushed. Below 1 the clean sound is heard as well. From 0 to 1, usually 1.
       */
      mix?: Knob;
    };
    /**
     * Adds a second sound that drifts slightly out of tune, as if two people played. It makes a sound wide and warm.
     */
    chorus: {
      /**
       * What sets the speed of the movement: `rateHz`, or `cycleTicks`, which follows the tempo. Usually "hertz".
       */
      timing?: "hertz" | "tempo";
      /**
       * How often it moves up and down in a second. Below 1 it drifts, and from about 4 up it wobbles. It only counts if `timing` is "hertz". From 0.01 to 10 Hz, usually 0.6. Moves by ratio.
       */
      rateHz?: Knob;
      /**
       * How long it takes to move up and down once, where 960 is a quarter note. It only counts if `timing` is "tempo". From 240 to 61440 ticks, usually 3840. Follows the tempo.
       */
      cycleTicks?: Knob;
      /**
       * How differently the two speakers move. At 0 the sound stays in the middle, and at 1 one side goes up while the other goes down, which sounds the widest. From 0 to 1, usually 0.5.
       */
      width?: Knob;
      /**
       * How late the second sound is. Around 0.01 both melt into one, and from about 0.03 up the start of each note is heard twice. From 0.005 to 0.05 seconds, usually 0.012.
       */
      delaySeconds?: Knob;
      /**
       * How far out of tune the second sound gets. A little is warm, and a lot is seasick. The faster it moves, the less it needs. From 0 to 1, usually 0.2.
       */
      depth?: Knob;
      /**
       * Keeps the second sound out of everything below this, so that the bass stays firm. Lower it only for a sound without bass. From 20 to 2000 Hz, usually 200. Moves by ratio.
       */
      lowCutHz?: Knob;
      /**
       * How loud the second sound is. Up to 0.5 it is added to the sound that came in, which only then gets quieter. On a bus, set it to 1. From 0 to 1, usually 0.3.
       */
      mix?: Knob;
    };
    /**
     * Turns down what is loud, which evens a sound out. With a sidechain it reacts to how loud another track is instead. To make room for a kick, use `duck`.
     */
    compressor: {
      /**
       * How loud a sound has to be to be turned down, where 0 is full level. The lower this is, the more of the sound is evened out. From -60 to 0 dB, usually -18.
       */
      thresholdDb?: Knob;
      /**
       * How firmly loud sound is held down. At 4, what is 4 dB over the threshold comes out 1 dB over it. 2 is gentle, and from 10 up it hardly gets any louder. From 1 to 100, usually 4. Moves by ratio.
       */
      ratio?: Knob;
      /**
       * How gradually this sets in around the threshold. 0 is sudden and easy to hear, and a wide knee is smooth. From 0 to 40 dB, usually 6.
       */
      kneeDb?: Knob;
      /**
       * How long it takes to turn the sound down. A slow attack lets the start of each hit through, which adds punch, and a fast one flattens it. From 0 to 1 seconds, usually 0.01.
       */
      attackSeconds?: Knob;
      /**
       * How long it takes to turn the sound up again. A short release is dense, and one that takes about a beat pumps. From 0.001 to 5 seconds, usually 0.1.
       */
      releaseSeconds?: Knob;
      /**
       * Turns the compressed sound up, to make up for what it lost. From 0 to 40 dB, usually 0.
       */
      makeUpDb?: Knob;
      /**
       * How much of the result is compressed. Below 1, the sound that came in is heard as well, which keeps the punch of drums. From 0 to 1, usually 1.
       */
      mix?: Knob;
      /**
       * Makes the compressor deaf to what is below this, without taking it out of the sound. At about 120, a kick no longer makes everything else pump. From 20 to 2000 Hz, usually 20. Moves by ratio.
       */
      sidechainLowCutHz?: Knob;
    };
    /**
     * Repeats the sound on the beat, a little quieter each time.
     */
    delay: {
      /**
       * The time from one repeat to the next, where 960 is a quarter note. 720 falls between the beats, and 960 right on them. When it moves, the repeats slide in pitch like on a tape machine. From 30 to 7680 ticks, usually 720. Follows the tempo.
       */
      timeTicks?: Knob;
      /**
       * Whether the repeats stay where the sound is, or jump from the left to the right speaker and back. Usually "straight".
       */
      mode?: "straight" | "pingPong";
      /**
       * How loud each repeat is next to the one before. At 0 there is a single repeat, at 0.4 about four are heard, and near the top they go on and on. From 0 to 0.95, usually 0.4.
       */
      feedback?: Knob;
      /**
       * Takes away what is below this, again with every repeat. Raise it if the repeats make the bass muddy. From 20 to 2000 Hz, usually 150. Moves by ratio.
       */
      lowCutHz?: Knob;
      /**
       * Takes away what is above this, again with every repeat. The lower it is, the darker and further away the repeats get, like on old tape. From 200 to 20000 Hz, usually 6000. Moves by ratio.
       */
      highCutHz?: Knob;
      /**
       * How loud the repeats are. Up to 0.5 they are added to the sound that came in, which only then gets quieter. On a bus, set it to 1. From 0 to 1, usually 0.2.
       */
      mix?: Knob;
    };
    /**
     * Pushes the sound until it changes its shape, which makes it thicker, brighter and rougher.
     */
    distortion: {
      /**
       * What happens to a sound that is too loud. "soft" gets thick and warm, "tube" also adds octaves, "hard" is harsh and buzzes, and "fold" gets metallic and changes with the level. Usually "soft".
       */
      shape?: "soft" | "tube" | "hard" | "fold";
      /**
       * How far the sound is pushed into the shape. Up to 6 only its peaks change, 12 is clearly distorted, and from 24 up little of the original is left. Half of it is taken off again, so that the sound gets denser rather than louder. From 0 to 48 dB, usually 12.
       */
      driveDb?: Knob;
      /**
       * Takes away what is above this, once the sound is distorted. Lower it if the sound fizzes. From 200 to 20000 Hz, usually 8000. Moves by ratio.
       */
      highCutHz?: Knob;
      /**
       * Turns the distorted sound up or down. From -96 to 24 dB, usually 0.
       */
      gainDb?: Knob;
      /**
       * How much of the result is distorted. Below 1 the clean sound is heard as well, which keeps the bass and the punch. From 0 to 1, usually 1.
       */
      mix?: Knob;
    };
    /**
     * Turns the sound down by a set amount at each hit of its sidechain and lets it come back, so that a kick has room in a bass. The sidechain can be a whole drum kit: all drums and cymbals count as hits, and only hats and shakers don't. Let it listen to dry drums, because reverb or very heavy distortion adds hits or hides them.
     */
    duck: {
      /**
       * How far the sound goes down at each hit, however loud the hit is. 2 is felt more than heard, 6 makes room for a kick, and from about 12 up the sound pumps. From 0 to 60 dB, usually 6.
       */
      depthDb?: Knob;
      /**
       * What sets how long the sound takes to come back: `releaseSeconds`, or `releaseTicks`, which follows the tempo. Usually "seconds".
       */
      timing?: "seconds" | "tempo";
      /**
       * How long after the start of a hit the sound is all the way back. If the next hit comes first, it goes down again from where it is. It only counts if `timing` is "seconds". From 0.02 to 5 seconds, usually 0.2.
       */
      releaseSeconds?: Knob;
      /**
       * The same in ticks, where 960 is a quarter note. With a kick on every beat, 480 is back halfway to the next, and 960 never rests. It only counts if `timing` is "tempo". From 60 to 7680 ticks, usually 480. Follows the tempo.
       */
      releaseTicks?: Knob;
      /**
       * How the sound comes back: in a straight line at 0, fast at first above 0, and fast at the end below 0, which leaves more room for a long kick. From -1 to 1, usually 0.
       */
      curve?: Knob;
    };
    /**
     * Turns five parts of the sound up or down, from the bass to the air.
     */
    equalizer: {
      /**
       * Where the shelf starts. Everything below it is turned up or down. From 20 to 20000 Hz, usually 100. Moves by ratio.
       */
      lowShelfHz?: Knob;
      /**
       * Turns the bass up or down, for a fuller or a thinner sound. From -24 to 24 dB, usually 0.
       */
      lowShelfGainDb?: Knob;
      /**
       * How suddenly the shelf starts. Above 0.707, the sound right next to it is turned the other way. From 0.1 to 20, usually 0.707. Moves by ratio.
       */
      lowShelfQ?: Knob;
      /**
       * The middle of the band. From 20 to 20000 Hz, usually 300. Moves by ratio.
       */
      lowMidHz?: Knob;
      /**
       * Turns the warmth up or down. Too much of it sounds muddy. From -24 to 24 dB, usually 0.
       */
      lowMidGainDb?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      lowMidQ?: Knob;
      /**
       * The middle of the band. From 20 to 20000 Hz, usually 1000. Moves by ratio.
       */
      midHz?: Knob;
      /**
       * Turns the body of voices and instruments up or down. Too much of it sounds like a telephone. From -24 to 24 dB, usually 0.
       */
      midGainDb?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      midQ?: Knob;
      /**
       * The middle of the band. From 20 to 20000 Hz, usually 3000. Moves by ratio.
       */
      highMidHz?: Knob;
      /**
       * Turns the bite and the clarity up or down. Too much of it sounds harsh. From -24 to 24 dB, usually 0.
       */
      highMidGainDb?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      highMidQ?: Knob;
      /**
       * Where the shelf starts. Everything above it is turned up or down. From 20 to 20000 Hz, usually 10000. Moves by ratio.
       */
      highShelfHz?: Knob;
      /**
       * Turns the air up or down, for a brighter or a duller sound. From -24 to 24 dB, usually 0.
       */
      highShelfGainDb?: Knob;
      /**
       * How suddenly the shelf starts. Above 0.707, the sound right next to it is turned the other way. From 0.1 to 20, usually 0.707. Moves by ratio.
       */
      highShelfQ?: Knob;
    };
    /**
     * Sweeps a row of gaps through the sound, like a jet that flies past.
     */
    flanger: {
      /**
       * What sets the speed of the movement: `rateHz`, or `cycleTicks`, which follows the tempo. Usually "hertz".
       */
      timing?: "hertz" | "tempo";
      /**
       * How often it moves up and down in a second. Below 1 it drifts, and from about 4 up it wobbles. It only counts if `timing` is "hertz". From 0.01 to 10 Hz, usually 0.2. Moves by ratio.
       */
      rateHz?: Knob;
      /**
       * How long it takes to move up and down once, where 960 is a quarter note. It only counts if `timing` is "tempo". From 240 to 61440 ticks, usually 15360. Follows the tempo.
       */
      cycleTicks?: Knob;
      /**
       * How differently the two speakers move. At 0 the sound stays in the middle, and at 1 one side goes up while the other goes down, which sounds the widest. From 0 to 1, usually 0.25.
       */
      width?: Knob;
      /**
       * How late the second sound is in the middle of the movement. Short is bright and like a jet, and long is hollow and like a pipe. From 0.0005 to 0.01 seconds, usually 0.003.
       */
      delaySeconds?: Knob;
      /**
       * How far the sound sweeps. At 0 it stands still and only sounds hollow, and at 1 it sweeps all the way to the top. From 0 to 1, usually 0.9.
       */
      depth?: Knob;
      /**
       * How sharply the sweep stands out. At 0 it is soft, and near the top it rings like metal. From 0 to 0.95, usually 0.5.
       */
      feedback?: Knob;
      /**
       * Which tones ring. With "negative" the sound is thinner and more hollow, and with "positive" it is fuller. Usually "positive".
       */
      polarity?: "positive" | "negative";
      /**
       * How much of the second sound is heard. The effect is the strongest at 0.5, because the two sounds need each other. From 0 to 1, usually 0.5.
       */
      mix?: Knob;
    };
    /**
     * Takes away what is below a cutoff, which makes the sound thinner.
     */
    highPass: {
      /**
       * Where the lows start to disappear. 30 takes away only rumble, 150 makes room for a bass, and from 500 up the sound gets thin. From 20 to 20000 Hz, usually 30. Moves by ratio.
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
     * Keeps a sound under a ceiling without cutting off its peaks. It belongs at the end of the master.
     */
    limiter: {
      /**
       * Turns the sound up before it is limited. A few dB make a mix louder and denser, and more than about 6 dB flatten its drums. From 0 to 24 dB, usually 0.
       */
      gainDb?: Knob;
      /**
       * The highest level that comes out, where 0 is full level. True peaks can go 0.2 dB over it. -1 leaves the room that an MP3 needs. From -24 to 0 dB, usually -1.
       */
      ceilingDb?: Knob;
      /**
       * How long it takes to turn the sound up again after a peak. A short release is louder but can make the bass rough, and a long one is clean but can pump. From 0.001 to 5 seconds, usually 0.1.
       */
      releaseSeconds?: Knob;
    };
    /**
     * Takes away what is above a cutoff, which makes the sound darker.
     */
    lowPass: {
      /**
       * Where the highs start to disappear. A low cutoff sounds dark and far away, and one that rises slowly opens the sound up. From 20 to 20000 Hz, usually 1000. Moves by ratio.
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
       * The middle of the gap. If it moves, it sweeps through the sound like a phaser. From 20 to 20000 Hz, usually 1000. Moves by ratio.
       */
      cutoffHz?: Knob;
      /**
       * How narrow the band is. 1 is about an octave and a half, and 20 is little more than a single tone. From 0.1 to 20, usually 1. Moves by ratio.
       */
      q?: Knob;
    };
    /**
     * Sweeps a few gaps through the sound, which makes it swirl. It is softer than a flanger.
     */
    phaser: {
      /**
       * How many gaps the sound gets: one for every two stages. "4" is the classic swirl, and more sounds richer and more like a machine. Usually "4".
       */
      stages?: "4" | "6" | "8" | "12";
      /**
       * What sets the speed of the movement: `rateHz`, or `cycleTicks`, which follows the tempo. Usually "hertz".
       */
      timing?: "hertz" | "tempo";
      /**
       * How often it moves up and down in a second. Below 1 it drifts, and from about 4 up it wobbles. It only counts if `timing` is "hertz". From 0.01 to 10 Hz, usually 0.4. Moves by ratio.
       */
      rateHz?: Knob;
      /**
       * How long it takes to move up and down once, where 960 is a quarter note. It only counts if `timing` is "tempo". From 240 to 61440 ticks, usually 7680. Follows the tempo.
       */
      cycleTicks?: Knob;
      /**
       * How differently the two speakers move. At 0 the sound stays in the middle, and at 1 one side goes up while the other goes down, which sounds the widest. From 0 to 1, usually 0.25.
       */
      width?: Knob;
      /**
       * The middle of the range that the gaps move through. Low is dark and deep, and high is airy. From 100 to 5000 Hz, usually 800. Moves by ratio.
       */
      centerHz?: Knob;
      /**
       * How far the gaps go up and down from the center. At 0 they stand still, and at 3 they sweep through almost all of the sound. From 0 to 3, usually 1.5.
       */
      depthOctaves?: Knob;
      /**
       * How sharply the sweep stands out. At 0 it is soft, and near the top it whistles and lifts the bass. From 0 to 0.95, usually 0.3.
       */
      feedback?: Knob;
      /**
       * How much of the second sound is heard. The gaps are the deepest at 0.5, because the two sounds need each other. From 0 to 1, usually 0.5.
       */
      mix?: Knob;
    };
    /**
     * Puts the sound into a room, from a small chamber to a cathedral.
     */
    reverb: {
      /**
       * How long the room rings, until it is 60 dB quieter. 0.5 is a small room, 2 is a hall, and from 5 up it is a cathedral that blurs all notes into each other. From 0.1 to 20 seconds, usually 2. Moves by ratio.
       */
      decaySeconds?: Knob;
      /**
       * How large the room is. A small one is dense and close, and a large one is open and takes longer to fill. It doesn't change how long the room rings. From 0.3 to 2, usually 1. Can't move.
       */
      size?: number;
      /**
       * How long the room waits before it answers. At 0.02 or more, the start of each note stays clear, which suits a voice. From 0 to 0.5 seconds, usually 0.02. Can't move.
       */
      preDelaySeconds?: number;
      /**
       * Keeps what is below this out of the room, so that a kick or a bass doesn't rumble on. Lower it for thunder. From 20 to 2000 Hz, usually 150. Moves by ratio.
       */
      lowCutHz?: Knob;
      /**
       * Where the highs ring only half as long as the rest, and shorter still above that. Low values sound like a room full of curtains, and high ones like tiles. From 500 to 20000 Hz, usually 6000. Moves by ratio.
       */
      fasterDecayAboveHz?: Knob;
      /**
       * Where the lows ring only half as long as the rest, and shorter still below that. Raise it if a long reverb gets boomy. From 20 to 1000 Hz, usually 100. Moves by ratio.
       */
      fasterDecayBelowHz?: Knob;
      /**
       * How far the room spreads around the listener. At 0 it comes from the middle, and at 1 it is all around. From 0 to 1, usually 1.
       */
      width?: Knob;
      /**
       * How loud the room is. Up to 0.5 it is added to the sound that came in, which only then gets quieter. On a bus, set it to 1. From 0 to 1, usually 0.25.
       */
      mix?: Knob;
    };
    /**
     * Makes a sound narrower or wider, and keeps its bass in the middle.
     */
    width: {
      /**
       * How wide the sound is. 0 puts everything in the middle, 1 leaves it as it is, and more makes it wider. A sound that is the same in both speakers stays so. From 0 to 2, usually 1.5.
       */
      width?: Knob;
      /**
       * Moves what is below this into the middle, where bass sounds firm on any speaker. At 20 nothing is moved that anybody hears. From 20 to 500 Hz, usually 120. Moves by ratio.
       */
      bassMonoHz?: Knob;
    };
  };
  /**
   * An instrument that is made of many recordings. Its own description says what its usual attack, release and stops are, and which pitches it has. It has the pitches from 0 to 127.
   */
  multisample: {
    /**
     * How far the sound is above the note. From -48 to 48, usually 0.
     */
    semitones?: Knob;
    /**
     * What ends the sound. `byItself` plays the recording to its end, however short the note is, which suits drums. `withNote` lets it fade when the note ends, which suits chords and melodies. A loop always stops with the note. Usually "withNote".
     */
    stops?: "withNote" | "byItself";
    /**
     * How many notes can play at once. `poly` lets any number ring over each other. In `choke`, each note starts the sound again and stops the ones before, as a closed hi-hat does with an open one. In `mono`, a note that starts while another is held is tied to it: the sound goes on and only its pitch changes, with the envelopes and the `gainDb` of the first. If it is let go before the other, the voice goes back to that one. Usually "poly".
     */
    mode?: "poly" | "choke" | "mono";
    /**
     * How long a note takes to slide in from the pitch of the one before. From 0 to 10 seconds, usually 0.
     */
    glideSeconds?: Knob;
    /**
     * Whether every note slides, or only one that starts while the one before is held. Usually "always".
     */
    glideMode?: "always" | "tied";
    /**
     * How long the sound takes to rise when a note starts. At 0 it is there at once. From 0 to 20 seconds, usually 0.
     */
    attackSeconds?: Knob;
    /**
     * How long the sound stays at its highest. From 0 to 20 seconds, usually 0.
     */
    holdSeconds?: Knob;
    /**
     * How long the sound then takes to fall to the sustain. From 0.001 to 20 seconds, usually 0.3.
     */
    decaySeconds?: Knob;
    /**
     * How long the sound takes to fade after the note is let go. From 0.002 to 20 seconds, usually 0.05.
     */
    releaseSeconds?: Knob;
    /**
     * How the decay and the release fall: in a straight line at 0, fast at first above 0, and fast at the end below 0. From -1 to 1, usually 0.5.
     */
    curve?: Knob;
    /**
     * Where the sound stays for as long as the note is held. 1 is the highest. From 0 to 1, usually 1.
     */
    sustain?: Knob;
    /**
     * How much quieter a soft note is. At 0 all notes are equally loud, and at 1 the level is the square of the velocity. From 0 to 1, usually 1.
     */
    velocityToLevel?: Knob;
    /**
     * How much harder all notes are played, or softer below 0. This is added to the velocity, and changes the tone as well as the level if there are recordings of soft and hard notes. It can move while a note is held, so that strings swell. From -1 to 1, usually 0.
     */
    dynamics?: Knob;
    /**
     * Where the highs start to disappear. A low cutoff sounds dark and far away, and one that rises slowly opens the sound up. At 20000 for the whole song, nothing is changed. From 20 to 20000 Hz, usually 20000. Moves by ratio.
     */
    cutoffHz?: Knob;
    /**
     * How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 is neutral, and from about 4 up the cutoff whistles. From 0.5 to 20, usually 0.707. Moves by ratio.
     */
    resonance?: Knob;
  };
}

/**
 * Plays clapping hands, from one hard smack to a small crowd. Note 60 plays them as they are set, and other notes higher or lower.
 */
export function clap(settings?: Sounds["instruments"]["clap"]) {
  return instrument("clap", settings);
}

/**
 * Plays cowbells, which can also play the melodies of phonk. Note 60 plays the bell as it is set, and other notes higher or lower.
 */
export function cowbell(settings?: Sounds["instruments"]["cowbell"]) {
  return instrument("cowbell", settings);
}

/**
 * Plays crash and ride cymbals. Note 60 plays them as they are set, and other notes higher or lower.
 */
export function cymbal(settings?: Sounds["instruments"]["cymbal"]) {
  return instrument("cymbal", settings);
}

/**
 * Plays hi-hats. A short note plays a closed one, and a quarter note or longer an open one, which the next note stops. Note 60 plays them as they are set, and other notes higher or lower.
 */
export function hat(settings?: Sounds["instruments"]["hat"]) {
  return instrument("hat", settings);
}

/**
 * Plays bass drums and 808 basses. The drum ends on the pitch of the note, which is 31 for a usual kick, and slides with it.
 */
export function kick(settings?: Sounds["instruments"]["kick"]) {
  return instrument("kick", settings);
}

/**
 * Plays a stick on the rim of a drum, and claves and wood blocks as well. Note 60 plays it as it is set, and other notes higher or lower.
 */
export function rim(settings?: Sounds["instruments"]["rim"]) {
  return instrument("rim", settings);
}

/**
 * Plays a recording at any pitch, such as a drum, a voice or a note of a piano.
 */
export function sampler(settings: Sounds["instruments"]["sampler"]) {
  return instrument("sampler", settings);
}

/**
 * Plays shakers, maracas and tambourines. Note 60 plays them as they are set, and other notes higher or lower.
 */
export function shaker(settings?: Sounds["instruments"]["shaker"]) {
  return instrument("shaker", settings);
}

/**
 * Plays snare drums. Note 60 plays the drum as it is set, and other notes higher or lower.
 */
export function snare(settings?: Sounds["instruments"]["snare"]) {
  return instrument("snare", settings);
}

/**
 * Plays basses, leads, pads and all other sounds of electronic music.
 */
export function synth(settings?: Sounds["instruments"]["synth"]) {
  return instrument("synth", settings);
}

/**
 * Plays toms, congas and other drums that are tuned. The drum plays the pitch of the note, which is 41 for a low tom and 50 for a high one.
 */
export function tom(settings?: Sounds["instruments"]["tom"]) {
  return instrument("tom", settings);
}

/**
 * Leaves only what is around a cutoff, as if the sound came out of a small radio.
 */
export function bandPass(settings?: Sounds["effects"]["bandPass"]) {
  return effect("bandPass", settings);
}

/**
 * Makes the sound rough and digital, like an early sampler or a game console.
 */
export function bitcrusher(settings?: Sounds["effects"]["bitcrusher"]) {
  return effect("bitcrusher", settings);
}

/**
 * Adds a second sound that drifts slightly out of tune, as if two people played. It makes a sound wide and warm.
 */
export function chorus(settings?: Sounds["effects"]["chorus"]) {
  return effect("chorus", settings);
}

/**
 * Turns down what is loud, which evens a sound out. With a sidechain it reacts to how loud another track is instead. To make room for a kick, use `duck`.
 */
export function compressor(settings?: Sounds["effects"]["compressor"] & Sidechain) {
  return effect("compressor", settings);
}

/**
 * Repeats the sound on the beat, a little quieter each time.
 */
export function delay(settings?: Sounds["effects"]["delay"]) {
  return effect("delay", settings);
}

/**
 * Pushes the sound until it changes its shape, which makes it thicker, brighter and rougher.
 */
export function distortion(settings?: Sounds["effects"]["distortion"]) {
  return effect("distortion", settings);
}

/**
 * Turns the sound down by a set amount at each hit of its sidechain and lets it come back, so that a kick has room in a bass. The sidechain can be a whole drum kit: all drums and cymbals count as hits, and only hats and shakers don't. Let it listen to dry drums, because reverb or very heavy distortion adds hits or hides them.
 */
export function duck(settings: Sounds["effects"]["duck"] & Required<Sidechain>) {
  return effect("duck", settings);
}

/**
 * Turns five parts of the sound up or down, from the bass to the air.
 */
export function equalizer(settings?: Sounds["effects"]["equalizer"]) {
  return effect("equalizer", settings);
}

/**
 * Sweeps a row of gaps through the sound, like a jet that flies past.
 */
export function flanger(settings?: Sounds["effects"]["flanger"]) {
  return effect("flanger", settings);
}

/**
 * Takes away what is below a cutoff, which makes the sound thinner.
 */
export function highPass(settings?: Sounds["effects"]["highPass"]) {
  return effect("highPass", settings);
}

/**
 * Keeps a sound under a ceiling without cutting off its peaks. It belongs at the end of the master.
 */
export function limiter(settings?: Sounds["effects"]["limiter"]) {
  return effect("limiter", settings);
}

/**
 * Takes away what is above a cutoff, which makes the sound darker.
 */
export function lowPass(settings?: Sounds["effects"]["lowPass"]) {
  return effect("lowPass", settings);
}

/**
 * Takes away only what is around a cutoff, such as a hum.
 */
export function notch(settings?: Sounds["effects"]["notch"]) {
  return effect("notch", settings);
}

/**
 * Sweeps a few gaps through the sound, which makes it swirl. It is softer than a flanger.
 */
export function phaser(settings?: Sounds["effects"]["phaser"]) {
  return effect("phaser", settings);
}

/**
 * Puts the sound into a room, from a small chamber to a cathedral.
 */
export function reverb(settings?: Sounds["effects"]["reverb"]) {
  return effect("reverb", settings);
}

/**
 * Makes a sound narrower or wider, and keeps its bass in the middle.
 */
export function width(settings?: Sounds["effects"]["width"]) {
  return effect("width", settings);
}
