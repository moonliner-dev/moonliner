//! Reading the settings of an instrument or an effect.

use std::{collections::BTreeMap, ops::RangeInclusive};

use moonliner_score::{Knob, Problem, Setting, Timeline};

use crate::control::Control;

/// The settings that a score gives to an instrument or an effect.
///
/// An instrument asks for each setting that it has, with the value it usually has and the
/// values that make sense. If the score gives a value that doesn't, or a setting that
/// nothing asks for, the score can't be rendered, and the error lists every such mistake.
/// What is returned here is then the usual value.
///
/// Always ask for the same settings with the same ranges, whatever their values are. Names are
/// written in camel case, with the unit at the end if there is one, such as `cutoffHz`.
pub struct Settings<'a> {
    given: &'a BTreeMap<String, Setting>,
    timeline: &'a Timeline,
    /// Where the settings are in the score.
    path: String,
    has_sidechain: bool,
    uses_sidechain: bool,
    asked: Vec<&'static str>,
    problems: Vec<Problem>,
}

impl<'a> Settings<'a> {
    pub(crate) fn new(
        given: &'a BTreeMap<String, Setting>,
        has_sidechain: bool,
        path: &str,
        timeline: &'a Timeline,
    ) -> Self {
        Self {
            given,
            timeline,
            path: path.to_owned(),
            has_sidechain,
            uses_sidechain: false,
            asked: Vec::new(),
            problems: Vec::new(),
        }
    }

    /// A number that can move during the song.
    pub fn number(
        &mut self,
        name: &'static str,
        usual: f64,
        range: RangeInclusive<f64>,
    ) -> Control {
        let knob = self.knob(name, usual, &range);
        Control::number(&knob, 0, self.timeline)
    }

    /// A number above 0 that moves by the same ratio in the same time. This suits a
    /// frequency, which the ear hears in octaves.
    ///
    /// # Panics
    ///
    /// Panics if the range has anything in it that isn't above 0.
    pub fn ratio(&mut self, name: &'static str, usual: f64, range: RangeInclusive<f64>) -> Control {
        assert!(
            *range.start() > 0.0,
            "{name} moves by ratio, so it can't be 0"
        );
        let knob = self.knob(name, usual, &range);
        Control::ratio(&knob, 0, self.timeline)
    }

    /// A length in ticks that can move during the song. The value is in seconds, and follows
    /// the tempo. This suits an echo that repeats on the beat.
    pub fn ticks(&mut self, name: &'static str, usual: f64, range: RangeInclusive<f64>) -> Control {
        let knob = self.knob(name, usual, &range);
        Control::ticks(&knob, self.timeline)
    }

    /// A number that has to stay the same for the whole song. This is only for what can't
    /// change once the sound has started, such as the longest sound that has to fit in
    /// memory.
    pub fn fixed(&mut self, name: &'static str, usual: f64, range: RangeInclusive<f64>) -> f64 {
        match self.knob(name, usual, &range) {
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
    pub fn choice<T: Copy>(&mut self, name: &'static str, options: &[(&str, T)]) -> T {
        self.asked.push(name);
        let given = self.given.get(name);
        let chosen = options.iter().find(|(option, _)| match given {
            Some(Setting::Text(text)) => text == option,
            Some(Setting::Number(_)) => false,
            None => true,
        });
        if chosen.is_none() {
            let names: Vec<_> = options.iter().map(|(option, _)| *option).collect();
            match given {
                Some(Setting::Text(text)) => self.problems.push(Problem::unknown(
                    self.path_of(name),
                    text,
                    "options",
                    &names,
                )),
                _ => self.wrong(name, &format!("must be one of these: {}", names.join(", "))),
            }
        }
        chosen.unwrap_or(&options[0]).1
    }

    /// Says that the effect can listen to another sound, and returns whether the score gives
    /// it one.
    pub fn sidechain(&mut self) -> bool {
        self.uses_sidechain = true;
        self.has_sidechain
    }

    fn knob(&mut self, name: &'static str, usual: f64, range: &RangeInclusive<f64>) -> Knob {
        self.asked.push(name);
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

    /// Everything that is wrong, once the instrument or effect has read all it needs.
    pub(crate) fn finish(mut self) -> Vec<Problem> {
        for name in self.given.keys() {
            if !self.asked.contains(&name.as_str()) {
                let path = self.path_of(name);
                self.problems
                    .push(Problem::unknown(path, name, "settings", &self.asked));
            }
        }
        if self.has_sidechain && !self.uses_sidechain {
            self.problems.push(Problem {
                path: format!("{}.sidechain", self.path),
                message: "has no use here, because this effect only hears its own sound".to_owned(),
            });
        }
        self.problems
    }
}
