//! Reading the settings of an instrument or an effect.

use std::{collections::BTreeMap, ops::RangeInclusive};

use moonliner_score::{Knob, Problem, Setting, Timeline};

use crate::{
    control::Control,
    description::{Description, Moves, SettingDescription, Values},
    library::{Recording, Recordings},
};

/// The settings that a score gives to an instrument or an effect.
///
/// An instrument asks for each setting that it has, with a sentence about what it does, the
/// value it usually has and the values that make sense. If the score gives a value that
/// doesn't, or a setting that nothing asks for, the score can't be rendered, and the error
/// lists every such mistake. What is returned here is then the usual value.
///
/// Always ask for the same settings with the same ranges, whatever their values are and whether
/// or not there is a sidechain. Names are written in camel case, with the unit at the end if
/// there is one, such as `cutoffHz`.
///
/// Asking for a setting twice, or with a usual value that isn't in its range, is a mistake in
/// the instrument, and panics. Describing the library finds such mistakes.
pub struct Settings<'a> {
    given: &'a BTreeMap<String, Setting>,
    timeline: &'a Timeline,
    recordings: &'a Recordings,
    /// Where the settings are in the score.
    path: String,
    has_sidechain: bool,
    uses_sidechain: bool,
    needs_sidechain: bool,
    /// What was asked for.
    asked: Vec<SettingDescription>,
    problems: Vec<Problem>,
}

impl<'a> Settings<'a> {
    pub(crate) fn new(
        given: &'a BTreeMap<String, Setting>,
        has_sidechain: bool,
        path: &str,
        timeline: &'a Timeline,
        recordings: &'a Recordings,
    ) -> Self {
        Self {
            given,
            timeline,
            recordings,
            path: path.to_owned(),
            has_sidechain,
            uses_sidechain: false,
            needs_sidechain: false,
            asked: Vec::new(),
            problems: Vec::new(),
        }
    }

    /// A number that can move during the song.
    pub fn number(
        &mut self,
        name: &str,
        about: &str,
        usual: f64,
        range: RangeInclusive<f64>,
    ) -> Control {
        Control::number(
            &self.knob(name, about, usual, &range, Moves::Evenly),
            0,
            self.timeline,
        )
    }

    /// A number above 0 that moves by the same ratio in the same time. This suits a
    /// frequency, which the ear hears in octaves.
    ///
    /// # Panics
    ///
    /// Panics if the range has anything in it that isn't above 0.
    pub fn ratio(
        &mut self,
        name: &str,
        about: &str,
        usual: f64,
        range: RangeInclusive<f64>,
    ) -> Control {
        assert!(
            *range.start() > 0.0,
            "{name} moves by ratio, so it can't be 0"
        );
        Control::ratio(
            &self.knob(name, about, usual, &range, Moves::ByRatio),
            0,
            self.timeline,
        )
    }

    /// A length in ticks that can move during the song. The value is in seconds, and follows
    /// the tempo. This suits an echo that repeats on the beat.
    pub fn ticks(
        &mut self,
        name: &str,
        about: &str,
        usual: f64,
        range: RangeInclusive<f64>,
    ) -> Control {
        Control::ticks(
            &self.knob(name, about, usual, &range, Moves::InTicks),
            self.timeline,
        )
    }

    /// A number that has to stay the same for the whole song. This is only for what can't
    /// change once the sound has started, such as the longest sound that has to fit in
    /// memory.
    pub fn fixed(
        &mut self,
        name: &str,
        about: &str,
        usual: f64,
        range: RangeInclusive<f64>,
    ) -> f64 {
        match self.knob(name, about, usual, &range, Moves::Never) {
            Knob::Fixed(value) => value,
            Knob::Moving(_) => {
                self.wrong(name, "can't change during a song");
                usual
            }
        }
    }

    /// One of several options, each with its name. The first is the usual one.
    ///
    /// # Panics
    ///
    /// Panics if there are no options.
    pub fn choice<T: Copy>(&mut self, name: &str, about: &str, options: &[(&str, T)]) -> T {
        let names = options
            .iter()
            .map(|(option, _)| (*option).to_owned())
            .collect();
        self.ask(name, about, Values::Choice { options: names });
        let given = self.given.get(name);
        let chosen = options.iter().find(|(option, _)| match given {
            Some(Setting::Text(text)) => text == option,
            Some(Setting::Number(_)) => false,
            None => true,
        });
        if chosen.is_none() {
            let names = options.iter().map(|(option, _)| *option);
            if let Some(Setting::Text(text)) = given {
                let (path, names) = (self.path_of(name), names.collect::<Vec<_>>());
                self.problems
                    .push(Problem::unknown(path, text, "options", &names));
            } else {
                // The quotes tell the text "4" from the number.
                let names: Vec<_> = names.map(|name| format!("\"{name}\"")).collect();
                self.wrong(name, &format!("must be one of these: {}", names.join(", ")));
            }
        }
        chosen.unwrap_or(&options[0]).1
    }

    /// A recording of the score, which gives its id. It can't be left out. If it is
    /// wrong, an empty one is returned.
    pub fn recording(&mut self, name: &str, about: &str) -> Recording {
        self.ask(name, about, Values::Recording);
        let Some(Setting::Text(id)) = self.given.get(name) else {
            self.wrong(name, "must be the id of a recording");
            return Recording::default();
        };
        if let Some(recording) = self.recordings.get(id) {
            return recording.clone();
        }
        let known: Vec<_> = self.recordings.keys().map(String::as_str).collect();
        let path = self.path_of(name);
        self.problems
            .push(Problem::unknown(path, id, "recordings", &known));
        Recording::default()
    }

    /// Says that the effect can listen to another sound, and returns whether the score gives
    /// it one.
    pub fn sidechain(&mut self) -> bool {
        self.uses_sidechain = true;
        self.has_sidechain
    }

    /// Says that the effect does nothing unless it listens to another sound, so a score has to give
    /// it one.
    pub fn needs_sidechain(&mut self) {
        self.uses_sidechain = true;
        self.needs_sidechain = true;
    }

    fn ask(&mut self, name: &str, about: &str, values: Values) {
        let is_new = self.asked.iter().all(|setting| setting.name != name);
        assert!(is_new, "{name} is asked for twice");
        self.asked.push(SettingDescription {
            name: name.to_owned(),
            about: about.to_owned(),
            values,
        });
    }

    fn knob(
        &mut self,
        name: &str,
        about: &str,
        usual: f64,
        range: &RangeInclusive<f64>,
        moves: Moves,
    ) -> Knob {
        assert!(range.contains(&usual), "{name} is usually out of its range");
        let values = Values::Number {
            usual,
            lowest: *range.start(),
            highest: *range.end(),
            moves,
        };
        self.ask(name, about, values);
        let knob = match self.given.get(name) {
            None => return usual.into(),
            Some(Setting::Number(knob)) => knob,
            Some(Setting::Text(_)) => {
                self.wrong(name, "must be a number or a curve");
                return usual.into();
            }
        };
        let path = self.path_of(name);
        let problems_before = self.problems.len();
        match knob {
            Knob::Fixed(value) => self
                .problems
                .extend(Problem::out_of_range(value, range, || path)),
            Knob::Moving(curve) => {
                let keys = curve.keys.iter().enumerate();
                self.problems.extend(keys.filter_map(|(i, key)| {
                    Problem::out_of_range(&key.value, range, || format!("{path}.keys[{i}].value"))
                }));
            }
        }
        if self.problems.len() > problems_before {
            return usual.into();
        }
        knob.clone()
    }

    fn wrong(&mut self, name: &str, message: &str) {
        self.problems.push(Problem {
            path: self.path_of(name),
            message: message.to_owned(),
        });
    }

    fn path_of(&self, name: &str) -> String {
        format!("{}.settings.{name}", self.path)
    }

    /// Describes the instrument or effect, once it has read all it needs.
    pub(crate) fn describe(self, name: &str, about: &str) -> Description {
        Description {
            name: name.to_owned(),
            about: about.to_owned(),
            settings: self.asked,
            takes_sidechain: self.uses_sidechain,
            needs_sidechain: self.needs_sidechain,
        }
    }

    /// Everything that is wrong, once the instrument or effect has read all it needs.
    pub(crate) fn finish(mut self) -> Vec<Problem> {
        let asked: Vec<_> = self
            .asked
            .iter()
            .map(|setting| setting.name.as_str())
            .collect();
        for name in self.given.keys() {
            if !asked.contains(&name.as_str()) {
                let path = self.path_of(name);
                self.problems
                    .push(Problem::unknown(path, name, "settings", &asked));
            }
        }
        if self.has_sidechain && !self.uses_sidechain {
            self.problems.push(Problem {
                path: format!("{}.sidechain", self.path),
                message: "has no use here, because this effect only hears its own sound".to_owned(),
            });
        }
        if self.needs_sidechain && !self.has_sidechain {
            self.problems.push(Problem {
                path: format!("{}.sidechain", self.path),
                message: "must be the id of a track or bus, because this effect does nothing \
                          without one"
                    .to_owned(),
            });
        }
        self.problems
    }
}
