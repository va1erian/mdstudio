//! Recordings, played faster or slower for other notes.

use rivet_fm::RATE;
use rivet_mir::instruments::Sample;

/// What is left of a note when it is over: 60 dB below what it was.
const OVER: f32 = 0.001;

/// A recording that is being played.
pub(super) struct Recorded {
    sample: Sample,
    /// The sample that is next, and the fraction between it and the one after.
    place: f64,
    step: f64,
    /// What is left of it once it is let go, and of that after each sample.
    level: f32,
    fall: f32,
}

impl Recorded {
    pub(super) fn new(sample: &Sample) -> Recorded {
        Recorded {
            sample: sample.clone(),
            place: 0.0,
            step: 0.0,
            level: 1.0,
            fall: 1.0,
        }
    }

    pub(super) fn strike(&mut self) {
        (self.place, self.level, self.fall) = (0.0, 1.0, 1.0);
    }

    pub(super) fn tune(&mut self, pitch: u16) {
        let octaves = (f64::from(pitch) - f64::from(self.sample.root)) / 192.0;
        self.step = f64::from(self.sample.rate) / RATE * octaves.exp2();
    }

    pub(super) fn release(&mut self) {
        let per_sample = self.sample.fall() / RATE;
        self.fall = 10f64.powf(-per_sample / 20.0) as f32;
    }

    pub(super) fn is_over(&self) -> bool {
        self.level < OVER || self.place >= self.sample.samples.len() as f64
    }

    /// The next sample: on a curve through the four around it (Catmull-Rom).
    pub(super) fn sample(&mut self) -> f32 {
        let first = self.place as usize;
        let t = self.place.fract() as f32;
        let before = first.checked_sub(1).map_or(0.0, |at| self.at(at));
        let [a, b, c] = [first, first + 1, first + 2].map(|at| self.at(at));
        let curve = 3.0 * (a - b) + c - before;
        let bend = 2.0 * before - 5.0 * a + 4.0 * b - c;
        let value = a + 0.5 * t * (b - before + t * (bend + t * curve));
        self.level *= self.fall;
        self.advance();
        value * self.level
    }

    /// The sample with this number, of what is heard.
    fn at(&self, number: usize) -> f32 {
        let samples = &self.sample.samples;
        let number = match self.sample.repeat {
            Some(from) if number >= samples.len() => {
                let from = from as usize;
                from + (number - from) % (samples.len() - from)
            }
            _ => number,
        };
        samples
            .get(number)
            .map_or(0.0, |&s| f32::from(s) / 32_768.0)
    }

    fn advance(&mut self) {
        self.place += self.step;
        let end = self.sample.samples.len() as f64;
        if let Some(from) = self.sample.repeat
            && self.place >= end
        {
            let from = f64::from(from);
            self.place = from + (self.place - from) % (end - from);
        }
    }
}
