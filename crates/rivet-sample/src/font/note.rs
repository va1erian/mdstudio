//! One note of a preset, played into a recording that a cartridge has room for.

use super::zones::{self, Layer};
use super::{Font, MAX_TABLES};
use crate::{Problem, Wave, at, repeat};
use std::io::{Read, Seek};

/// The rate of what is made: that of the Super Nintendo, the best of the consoles.
const RATE: f64 = 32_000.0;
/// The loudest sample, of 1.
const PEAK: f64 = 0.95;
/// What nobody hears any more, of the loudest sample.
const SILENT: f64 = 0.002;
/// A note whose envelope falls further than this dies away while it is held, in
/// decibels.
const DIES: f64 = 40.0;
/// The last part of a recording that is cut off before its end, which fades.
const FADE: f64 = 0.25;

/// Which note to make, and how.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// The bank and the number of the preset.
    pub preset: (u16, u16),
    /// The MIDI note, 0..=127; in a drum kit, which drum.
    pub key: u8,
    /// How hard it is struck, 1..=127.
    pub velocity: u8,
    /// The longest it can be.
    pub seconds: f64,
    /// Whether it goes on for as long as it is held. The font decides if this is
    /// `None`.
    pub held: Option<bool>,
}

/// What was made of a note.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    /// The recording.
    pub wave: Wave,
    /// How fast the font has it end once let go, in decibels per second.
    pub release: f64,
}

impl Note {
    /// The lengths that can be asked for, in seconds.
    pub const SECONDS: std::ops::RangeInclusive<f64> = 0.1..=20.0;

    fn check(&self) -> Result<(), Problem> {
        if self.key > 127 || !(1..=127).contains(&self.velocity) {
            return Err("notes go up to 127, and velocities from 1 to 127".into());
        }
        if !Note::SECONDS.contains(&self.seconds) {
            let (from, to) = (Note::SECONDS.start(), Note::SECONDS.end());
            return Err(Problem(format!("a note lasts {from} to {to} seconds")));
        }
        Ok(())
    }
}

impl<R: Read + Seek> Font<R> {
    /// Plays a note. All layers of it are mixed into one channel, with their
    /// volume envelopes; filters, vibrato and effects are not.
    ///
    /// # Errors
    ///
    /// When there is no such preset or note, or the font is damaged.
    pub fn note(&mut self, note: &Note) -> Result<Cut, Problem> {
        note.check()?;
        let layers = zones::layers(&self.tables, note.preset, note.key, note.velocity)?;
        let goes_on = |layer: &Layer| layer.repeat.is_some() && layer.envelope.sustain < DIES;
        let held = note.held.unwrap_or_else(|| layers.iter().any(goes_on));
        let mut mix = vec![0.0; (note.seconds * RATE) as usize];
        for layer in &layers {
            self.add(layer, &mut mix)?;
        }
        let repeat = if held {
            // Not of the silence after a recording that has an end.
            trim(&mut mix);
            repeat::close(&mut mix)
        } else {
            fade(&mut mix);
            trim(&mut mix);
            None
        };
        let peak = peak(&mix);
        if peak == 0.0 {
            return Err("the preset is silent at this note".into());
        }
        let sample = |s: &f64| (s / peak * PEAK * 32_767.0).round() as i16;
        let slowest = layers
            .iter()
            .map(|l| l.envelope.release)
            .fold(0.0, f64::max);
        Ok(Cut {
            wave: Wave {
                rate: RATE as u32,
                samples: mix.iter().map(sample).collect(),
                root: Some(u16::from(note.key) * 16),
                repeat,
            },
            release: 100.0 / slowest.max(0.001),
        })
    }

    /// Mixes a layer into what is there.
    fn add(&mut self, layer: &Layer, mix: &mut [f64]) -> Result<(), Problem> {
        let ratio = layer.rate / RATE * (layer.higher / 12.0).exp2();
        let needed = (mix.len() as f64 * ratio) as u32 + 64 * ratio.ceil() as u32;
        let last = layer.repeat.map_or(layer.end, |(_, to)| to);
        let count = last.saturating_sub(layer.start).min(needed).min(MAX_TABLES);
        let mut samples = self.read(layer.start, count)?;
        if let Some((from, to)) = layer.repeat
            && samples.len() == (to - layer.start) as usize
        {
            let cycle = samples[(from - layer.start) as usize..].to_vec();
            let missing = (needed as usize).saturating_sub(samples.len());
            samples.extend(cycle.iter().cycle().take(missing));
        }
        for (number, mixed) in mix.iter_mut().enumerate() {
            let place = number as f64 * ratio;
            if place > samples.len() as f64 {
                break;
            }
            let level = layer.envelope.level(number as f64 / RATE) * layer.gain;
            *mixed += at(&samples, place, ratio) * level;
        }
        Ok(())
    }
}

fn peak(samples: &[f64]) -> f64 {
    samples.iter().map(|s| s.abs()).fold(0.0, f64::max)
}

/// Leaves out the silence at the end.
fn trim(samples: &mut Vec<f64>) {
    let least = peak(samples) * SILENT;
    let last = samples.iter().rposition(|s| s.abs() > least);
    samples.truncate(last.map_or(0, |last| last + 1));
}

/// Fades the last part of what does not end by itself.
fn fade(samples: &mut [f64]) {
    let count = (samples.len() as f64 * FADE) as usize;
    let first = samples.len() - count;
    for (at, sample) in samples[first..].iter_mut().enumerate() {
        *sample *= 1.0 - at as f64 / count as f64;
    }
}
