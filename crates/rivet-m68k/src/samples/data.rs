//! Recordings at the rate of the DAC, in the ROM.
//!
//! The Z80 sees the ROM through a window of 32 KiB. A sample is bytes without a
//! sign, and ends where a page of 256 does, as the Z80 looks only there. One that ends
//! by itself may go on in the next bank; a drum or one that repeats may not.

use rivet_mir::instruments::{NoteRange, Sample, Timbre};
use rivet_sample::{Fitted, at, fit, heard_rate};

use super::{Driver, MIDDLE, RATE};
use crate::tables::RECORD;

const BANK: usize = 0x8000;
const PAGE: usize = 0x100;
/// What repeats is a multiple of so many samples, and a drum begins at one.
const BLOCK: usize = 16;
/// The fewest bytes that repeat, if there is room for them: each time costs the Z80 up
/// to three slots.
const REPEATED: usize = 1024;
/// The largest step, for which `STEP_END` in `runtime/defs.s` allows.
const FASTEST: f64 = 4.0;
/// How many times as many bytes there are of a sample with several notes than the DAC
/// has use for.
const CLOSER: f64 = 2.0;
/// The pitch in the table of steps that plays every byte once: eight octaves.
const UNCHANGED: f64 = 8.0 * 192.0;
/// The samples between two turns of `fall` in `runtime/z80.s`, its `TICK`.
const TICK: f64 = 32.0;
/// How much of a volume step, of 65536 parts, each decibel per second is at every
/// turn: steps are 2 dB.
const FALL: f64 = 65_536.0 / 2.0 / (RATE / TICK);
/// All volumes at once.
const FASTEST_FALL: u32 = 0x0F_FFFF;
/// What a record begins with if it is that of a sample, or of a drum.
const KIND: u8 = 2;
const DRUM_KIND: u8 = 3;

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
            let record = if sample.is_drum(range) {
                put_drum(rom, sample, &drum(sample, range))
            } else {
                put(rom, driver, sample, &converted(sample, range))
            };
            places.push(Place { number, record });
        }
    }
    places
}

/// How many times as high as it was recorded a sample is played at `pitch`.
fn faster(sample: &Sample, pitch: u16) -> f64 {
    ((f64::from(pitch) - f64::from(sample.root)) / 192.0).exp2()
}

fn converted(sample: &Sample, range: NoteRange) -> Bytes {
    let own = f64::from(sample.rate);
    let heard = heard_rate(sample, range, RATE);
    // The Z80 takes the byte before the place it wants: the nearer they are, the less
    // that is off. A single note at the rate of the DAC has no such places.
    let steady = range.low == range.high && heard < own;
    let mut rate = if steady { heard } else { heard * CLOSER };
    rate = rate.min(RATE * FASTEST / faster(sample, range.high));
    if sample.repeat.is_some() {
        // With room for the blocks that `fit` adds, and the 0.25 % that it may exceed
        // the rate by.
        let seconds = sample.samples.len() as f64 / own;
        rate = rate.min((BANK - 12 * BLOCK) as f64 / seconds);
    }
    let fitted = fitted(sample, rate, heard);
    let mut samples = bytes(&fitted.samples);
    if let Some(from) = fitted.repeat {
        let round = samples[from..].to_vec();
        while samples.len() - from < REPEATED && samples.len() + round.len() <= BANK {
            samples.extend(&round);
        }
    }
    Bytes {
        samples,
        repeat: fitted.repeat,
        rate: fitted.rate,
    }
}

/// The bytes of a drum, one for each sample of the DAC.
fn drum(sample: &Sample, range: NoteRange) -> Vec<u8> {
    let rate = RATE / faster(sample, range.low);
    let heard = heard_rate(sample, range, RATE);
    bytes(&fitted(sample, rate, heard).samples)
}

/// Brings a sample to a rate, without the tones that are too high for the DAC, however
/// near the bytes are.
fn fitted(sample: &Sample, rate: f64, heard: f64) -> Fitted {
    let lowest = f64::from(sample.rate) / heard;
    fit(sample, rate, BLOCK, |samples, place, ratio| {
        at(samples, place, ratio.max(lowest))
    })
}

fn bytes(samples: &[f64]) -> Vec<u8> {
    let byte = |s: &f64| (s * 128.0 + f64::from(MIDDLE)).round().clamp(0.0, 255.0) as u8;
    samples.iter().map(byte).collect()
}

/// Puts a sample at the end of the ROM, and describes it.
fn put(rom: &mut Vec<u8>, driver: &Driver, sample: &Sample, bytes: &Bytes) -> [u8; RECORD] {
    if bytes.repeat.is_some() {
        // Silence before it lets it end with a page.
        let length = bytes.samples.len();
        let start = |from: usize| (from + length).next_multiple_of(PAGE) - length;
        let mut at = start(rom.len());
        if at / BANK != (at + length - 1) / BANK {
            at = start(rom.len().next_multiple_of(BANK));
        }
        rom.resize(at, MIDDLE);
    }
    let start = rom.len();
    rom.extend(&bytes.samples);
    rom.resize(rom.len().next_multiple_of(PAGE), MIDDLE);
    let parts = ((rom.len() - 1) / BANK - start / BANK) as u8;
    let last = end_page(rom.len());
    let (end, after) = match bytes.repeat {
        Some(_) => (last, "again"),
        None if parts > 0 => (0, "next_bank"),
        None => (last, "over"),
    };
    let back = bytes.repeat.map_or(0, |from| bytes.samples.len() - from);
    let offset = UNCHANGED + 192.0 * (bytes.rate / RATE).log2() - f64::from(sample.root);
    let mut record = [0; RECORD];
    record[0] = KIND;
    record[1] = (start / BANK) as u8;
    record[2..4].copy_from_slice(&window(start).to_le_bytes());
    record[4] = end;
    record[5..7].copy_from_slice(&driver.symbols[after].to_le_bytes());
    record[7..9].copy_from_slice(&(back as u16).wrapping_neg().to_le_bytes());
    record[9] = parts;
    record[10] = last;
    record[11..14].copy_from_slice(&fall(sample));
    record[14..16].copy_from_slice(&(offset.floor() as i16).to_be_bytes());
    let fine = 32_768.0 * ((offset - offset.floor()) / 192.0).exp2();
    record[16..18].copy_from_slice(&(fine.round() as u16).to_be_bytes());
    record
}

/// Puts a drum at the end of the ROM, and describes it.
fn put_drum(rom: &mut Vec<u8>, sample: &Sample, bytes: &[u8]) -> [u8; RECORD] {
    let mut start = rom.len().next_multiple_of(BLOCK);
    if start / BANK != (start + bytes.len() - 1) / BANK {
        start = start.next_multiple_of(BANK);
    }
    rom.resize(start, MIDDLE);
    rom.extend(bytes);
    rom.resize(rom.len().next_multiple_of(PAGE), MIDDLE);
    let mut record = [0; RECORD];
    record[0] = DRUM_KIND;
    record[1] = (start / BANK) as u8;
    record[2..4].copy_from_slice(&window(start).to_le_bytes());
    record[4] = end_page(rom.len());
    record[5..8].copy_from_slice(&fall(sample));
    record
}

/// How far the volume of a sample that is let go falls at every turn, lowest byte first.
fn fall(sample: &Sample) -> [u8; 3] {
    let fall = (sample.fall() * FALL).round() as u32;
    let [low, middle, high, _] = fall.clamp(1, FASTEST_FALL).to_le_bytes();
    [low, middle, high]
}

/// Where the Z80 sees an address of the ROM.
fn window(address: usize) -> u16 {
    (BANK + address % BANK) as u16
}

/// The page that the Z80 comes to at the end of what is before `address`: 0 after a bank.
fn end_page(address: usize) -> u8 {
    ((BANK + (address - 1) % BANK) / PAGE + 1) as u8
}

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
            assert!((BANK / 2..=BANK).contains(&length), "{cycle}: {length}");
        }
    }
}
