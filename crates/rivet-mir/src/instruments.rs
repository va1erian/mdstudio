//! Instruments: what a voice plays its notes with.
//!
//! Some are written for the FM chip of the Mega Drive. The PC works out the same
//! sound as it goes, and the Super Nintendo plays recordings of it, made when the
//! program is built. Others are recordings, which every machine plays: the Mega
//! Drive two at a time, of which one is a drum ([`Sample::is_drum`]).

use std::sync::Arc;

/// One of the four sine generators of an FM voice. The names are those of the
/// language; the YM2612 manual's are in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operator {
    /// How fast a note starts, 0..=31 \[AR\].
    pub attack: u8,
    /// How fast it falls to `sustain`, 0..=31 \[D1R\].
    pub decay: u8,
    /// How far it falls, 0..=15 in steps of 3 dB \[SL\].
    pub sustain: u8,
    /// How fast it goes on falling from there, 0..=31 \[D2R\].
    pub fade: u8,
    /// How fast it ends once let go, 0..=15 \[RR\].
    pub release: u8,
    /// How much quieter than the loudest it is, 0..=127 in steps of 0.75 dB
    /// \[TL\].
    pub level: u8,
    /// Its frequency as a multiple of the note's, 0..=15; 0 is a half \[MUL\].
    pub multiple: u8,
    /// A little higher or lower than that, -3..=3 \[DT1\].
    pub detune: i8,
    /// How much faster the envelope of a high note is, 0..=3 \[KS\].
    pub scaling: u8,
}

/// The settings of an FM voice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FmPatch {
    /// How the operators are connected, 0..=7.
    pub algorithm: u8,
    /// How much the first operator bends its own phase, 0..=7.
    pub feedback: u8,
    /// The operators, in the order of the manual's diagrams.
    pub operators: [Operator; 4],
}

/// Which operators bend the phase of each, by algorithm, a bit each from the
/// first (YM2612 manual, "Algorithm"; jgenesis genesis-components/src/ym2612.rs,
/// `generate_sample`).
const BENT_BY: [[u8; 4]; 8] = [
    [0, 0b0001, 0b0010, 0b0100],
    [0, 0, 0b0011, 0b0100],
    [0, 0, 0b0010, 0b0101],
    [0, 0b0001, 0, 0b0110],
    [0, 0b0001, 0, 0b0100],
    [0, 0b0001, 0b0001, 0b0001],
    [0, 0b0001, 0, 0],
    [0, 0, 0, 0],
];

/// The operators that bend each of the four in an algorithm, a bit each from
/// the first.
pub fn bent_by(algorithm: u8) -> [u8; 4] {
    BENT_BY[usize::from(algorithm & 7)]
}

/// The operators of an algorithm that are heard, a bit each from the first: all
/// that do not bend another.
pub fn carriers(algorithm: u8) -> u8 {
    !bent_by(algorithm).iter().fold(0, |all, bits| all | bits) & 0b1111
}

/// An instrument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Timbre {
    /// The noise generator of the machine: on the Mega Drive, that of the PSG
    /// beside the FM chip.
    Noise,
    /// An FM voice.
    Patch(FmPatch),
    /// A recording.
    Sample(Sample),
}

/// A recorded sound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    /// Its samples; at least one, and at most [`MAX_SAMPLES`].
    pub samples: Arc<[i16]>,
    /// How many there are of them in a second, 2000..=192000.
    pub rate: u32,
    /// The note that was recorded, in sixteenths of a semitone.
    pub root: u16,
    /// Where it goes on from after its last sample; a sound that does not repeat
    /// ends there.
    pub repeat: Option<u32>,
    /// How fast it ends once let go, 0..=15: see [`Sample::fall`].
    pub release: u8,
}

/// The most samples of a recording.
pub const MAX_SAMPLES: usize = 1 << 20;
/// The rates of recordings that make sense, in samples per second.
pub const SAMPLE_RATES: std::ops::RangeInclusive<u32> = 2_000..=192_000;
/// The highest note there is, in sixteenths of a semitone.
const HIGHEST_NOTE: u16 = 127 * 16 + 15;
/// The longest drum there is: at the rate of a Mega Drive, 32 KiB are a little more.
const DRUM_SECONDS: f64 = 3.0;
/// How fast the slowest release falls, in decibels per second.
const SLOWEST_RELEASE: f64 = 1.0;

impl Sample {
    /// How fast it ends once let go, in decibels per second: each release is twice
    /// as fast as the one before.
    pub fn fall(&self) -> f64 {
        SLOWEST_RELEASE * f64::from(self.release).exp2()
    }

    /// The release that falls about as fast as this.
    pub fn release_for(fall: f64) -> u8 {
        (fall.max(SLOWEST_RELEASE) / SLOWEST_RELEASE)
            .log2()
            .round()
            .min(15.0) as u8
    }

    /// Whether a Mega Drive plays it as a drum, beside a sample of another kind: it is
    /// only struck at one note, which stays as it is, and soon over by itself.
    pub fn is_drum(&self, range: NoteRange) -> bool {
        let above = (f64::from(range.low) - f64::from(self.root)) / 192.0;
        let seconds = self.samples.len() as f64 / f64::from(self.rate) / above.exp2();
        range.low == range.high && !range.bends && self.repeat.is_none() && seconds <= DRUM_SECONDS
    }

    fn is_valid(&self) -> bool {
        (1..=MAX_SAMPLES).contains(&self.samples.len())
            && SAMPLE_RATES.contains(&self.rate)
            && self.root <= HIGHEST_NOTE
            && self
                .repeat
                .is_none_or(|from| (from as usize) < self.samples.len())
            && self.release < 16
    }
}

impl Operator {
    fn is_valid(&self) -> bool {
        self.attack < 32
            && self.decay < 32
            && self.sustain < 16
            && self.fade < 32
            && self.release < 16
            && self.level < 128
            && self.multiple < 16
            && (-3..=3).contains(&self.detune)
            && self.scaling < 4
    }
}

impl Timbre {
    /// Whether every value is within its limits.
    pub fn is_valid(&self) -> bool {
        match self {
            Timbre::Noise => true,
            Timbre::Patch(patch) => {
                patch.algorithm < 8
                    && patch.feedback < 8
                    && patch.operators.iter().all(Operator::is_valid)
            }
            Timbre::Sample(sample) => sample.is_valid(),
        }
    }
}

/// The most recordings the instruments of a Super Nintendo program have together:
/// so many short ones always fit in the memory of its sound processor.
pub const MAX_RECORDINGS: usize = 64;

/// The notes that a recording plays, at most: two octaves, in sixteenths of a
/// semitone.
const REACH: u16 = 24 * 16;

/// The notes an instrument is struck at, in sixteenths of a semitone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteRange {
    /// The lowest.
    pub low: u16,
    /// The highest, which is not below that.
    pub high: u16,
    /// Whether a note may slide away from where it was struck, or swing.
    pub bends: bool,
}

impl NoteRange {
    /// Only one note.
    pub fn of(pitch: u16) -> NoteRange {
        NoteRange {
            low: pitch,
            high: pitch,
            bends: false,
        }
    }

    /// The range with this note too.
    pub fn with(self, pitch: u16) -> NoteRange {
        NoteRange {
            low: self.low.min(pitch),
            high: self.high.max(pitch),
            ..self
        }
    }

    /// The parts of it that need a recording each, from the lowest.
    pub fn parts(self) -> Vec<NoteRange> {
        let width = self.high.saturating_sub(self.low);
        let count = width / (REACH + 1) + 1;
        let border = |part: u16| (u32::from(width) * u32::from(part) / u32::from(count)) as u16;
        let part = |number| NoteRange {
            low: self.low + border(number) + u16::from(number > 0),
            high: self.low + border(number + 1),
            ..self
        };
        (0..count).map(part).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_operators_that_are_heard_are_those_of_the_manual() {
        let heard = [
            0b1000, 0b1000, 0b1000, 0b1000, 0b1010, 0b1110, 0b1110, 0b1111,
        ];
        assert_eq!([0, 1, 2, 3, 4, 5, 6, 7].map(carriers), heard);
    }

    #[test]
    fn drums_have_one_note_and_an_end() {
        let sample = Sample {
            samples: vec![0; 30_000].into(),
            rate: 10_000,
            root: 960,
            repeat: None,
            release: 8,
        };
        let one = NoteRange::of(960);
        assert!(sample.is_drum(one) && sample.is_drum(NoteRange::of(1100)));
        // It takes longer than three seconds, or has other notes.
        assert!(!sample.is_drum(NoteRange::of(959)) && !sample.is_drum(one.with(961)));
        assert!(!sample.is_drum(NoteRange { bends: true, ..one }));
        let held = Sample {
            repeat: Some(0),
            ..sample
        };
        assert!(!held.is_drum(one));
    }

    #[test]
    fn wide_ranges_are_parted_without_gaps() {
        let one = NoteRange::of(900).with(900 + REACH);
        assert_eq!(one.parts(), [one]);
        for width in [REACH + 1, 1000, 95 * 16, u16::MAX - 100] {
            let whole = NoteRange::of(100).with(100 + width);
            let parts = whole.parts();
            assert_eq!(
                (parts[0].low, parts[parts.len() - 1].high),
                (100, 100 + width)
            );
            assert!(parts.iter().all(|p| p.high - p.low <= REACH), "{parts:?}");
            assert!(parts.windows(2).all(|p| p[0].high + 1 == p[1].low));
        }
    }
}
