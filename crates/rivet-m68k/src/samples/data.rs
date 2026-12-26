//! Recordings at the rate of the DAC, in the ROM.
//!
//! The Z80 sees the ROM through a window of 32 KiB. A sample is bytes without a
//! sign, of which 0 stands for its end. One that ends by itself may go on in the next
//! bank; one that repeats may not.

use rivet_mir::instruments::{NoteRange, Sample, Timbre};
use rivet_sample::{at, fit, heard_rate};

use super::{Driver, END, MIDDLE, RATE, SILENCE};
use crate::tables::RECORD;

const BANK: usize = 0x8000;
/// The most bytes of a sample in one bank.
const PART: usize = BANK - END;
/// What repeats is a multiple of so many samples: enough to be longer than a step.
const BLOCK: usize = 16;
/// The largest step, which `END` allows for.
const FASTEST: f64 = 4.0;
/// How many times as many bytes there are of a sample with several notes than the DAC
/// has use for.
const CLOSER: f64 = 2.0;
/// The pitch in the table of steps that plays every byte once: eight octaves.
const UNCHANGED: f64 = 8.0 * 192.0;
/// How much of a volume step, of 65536 parts, each decibel per second is at every
/// turn of `fall`: steps are 2 dB, and there is a turn in a quarter of all slots.
const FALL: f64 = 65_536.0 / 2.0 / (RATE / 4.0);
/// What a record begins with if it is that of a sample.
const KIND: u8 = 2;

/// Where a sample went.
pub(crate) struct Place {
    /// The number of its instrument.
    pub(crate) number: usize,
    /// What the runtime needs to know, as `runtime/sample.s` has it.
    pub(crate) record: [u8; RECORD],
}

/// A sample in bytes, without its end.
struct Bytes {
    samples: Vec<u8>,
    repeat: Option<usize>,
    rate: f64,
}

/// Appends the samples among `instruments` to `rom`.
pub(crate) fn place(
    rom: &mut Vec<u8>,
    driver: &Driver,
    instruments: &[Timbre],
    ranges: &[Option<NoteRange>],
) -> Vec<Place> {
    let mut places = Vec::new();
    for (number, instrument) in instruments.iter().enumerate() {
        // Without a range nobody plays it.
        let range = ranges.get(number).copied().flatten();
        if let (Timbre::Sample(sample), Some(range)) = (instrument, range) {
            let bytes = converted(sample, range);
            let record = put(rom, driver, sample, &bytes);
            places.push(Place { number, record });
        }
    }
    places
}

fn converted(sample: &Sample, range: NoteRange) -> Bytes {
    let above = (f64::from(range.high) - f64::from(sample.root)) / 192.0;
    let own = f64::from(sample.rate);
    let heard = heard_rate(sample, range, RATE);
    // The Z80 takes the byte before the place it wants: the nearer they are, the less
    // that is off. Drums, which are played byte by byte, have no such places.
    let steady = range.low == range.high && heard < own;
    let mut rate = if steady { heard } else { heard * CLOSER };
    rate = rate.min(RATE * FASTEST / above.exp2());
    if sample.repeat.is_some() {
        // With room for the blocks that `fit` adds, and the 0.25 % that it may exceed
        // the rate by.
        let seconds = sample.samples.len() as f64 / own;
        rate = rate.min((PART - 12 * BLOCK) as f64 / seconds);
    }
    // Tones that are too high for the DAC are left out however near the bytes are.
    let lowest = own / heard;
    let fitted = fit(sample, rate, BLOCK, |samples, place, ratio| {
        at(samples, place, ratio.max(lowest))
    });
    let byte = |s: &f64| (s * 128.0 + f64::from(MIDDLE)).round().clamp(1.0, 255.0) as u8;
    Bytes {
        samples: fitted.samples.iter().map(byte).collect(),
        repeat: fitted.repeat,
        rate: fitted.rate,
    }
}

/// Puts a sample at the end of the ROM, and describes it.
fn put(rom: &mut Vec<u8>, driver: &Driver, sample: &Sample, bytes: &Bytes) -> [u8; RECORD] {
    let length = bytes.samples.len();
    let left = PART.saturating_sub(rom.len() % BANK);
    if left == 0 || (bytes.repeat.is_some() && length > left) {
        rom.resize(rom.len().next_multiple_of(BANK), 0);
    }
    let start = rom.len();
    let mut parts = 0u8;
    let first = length.min(PART - start % BANK);
    rom.extend(&bytes.samples[..first]);
    for part in bytes.samples[first..].chunks(PART) {
        rom.resize(rom.len().next_multiple_of(BANK), 0);
        rom.extend(part);
        parts += 1;
    }
    let end = window(rom.len());
    rom.extend([0; END]);
    let to_silence = driver.symbols["SILENCE"].wrapping_sub(end);
    // From the end of a bank to the beginning of the next.
    let on = (BANK as u16).wrapping_sub(window(BANK - END));
    let (jump, after) = match bytes.repeat {
        Some(from) => (((length - from) as u16).wrapping_neg(), "fill"),
        None if parts > 0 => (on, "next_bank"),
        None => (to_silence, "over"),
    };
    let after = driver.symbols[after];
    let fall = ((sample.fall() * FALL).round() as u32).max(1).to_le_bytes();
    let offset = UNCHANGED + 192.0 * (bytes.rate / RATE).log2() - f64::from(sample.root);
    let mut record = [0; RECORD];
    record[0] = KIND;
    record[1] = (start / BANK) as u8;
    let words = [window(start), jump, to_silence, after];
    for (at, word) in (2..).step_by(2).zip(words) {
        record[at..at + 2].copy_from_slice(&word.to_le_bytes());
    }
    record[10] = parts;
    record[11..14].copy_from_slice(&fall[..3]);
    record[14..16].copy_from_slice(&(offset.floor() as i16).to_be_bytes());
    let fine = 32_768.0 * ((offset - offset.floor()) / 192.0).exp2();
    record[16..18].copy_from_slice(&(fine.round() as u16).to_be_bytes());
    record
}

/// Where the Z80 sees an address of the ROM.
fn window(address: usize) -> u16 {
    (BANK + address % BANK) as u16
}

const _: () = assert!(SILENCE > 8 * END);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_repeats_fits_in_a_bank() {
        let range = NoteRange::of(960).with(1000);
        for cycle in 1..300 {
            let sample = Sample {
                samples: vec![0; 88_200].into(),
                rate: 44_100,
                root: 960,
                repeat: Some(88_200 - cycle),
                release: 8,
            };
            let length = converted(&sample, range).samples.len();
            assert!((PART / 2..=PART).contains(&length), "{cycle}: {length}");
        }
    }
}
