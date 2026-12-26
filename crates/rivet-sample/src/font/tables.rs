//! The tables of a SoundFont: presets, instruments, their zones and recordings
//! [7, "The Preset, Instrument, and Sample Header"].

use super::Preset;
use crate::bytes::Bytes;

/// A setting of a zone: its number and its value [8.1].
pub(super) type Generator = (u16, i16);

/// Everything but the recordings.
pub(super) struct Tables {
    presets: Vec<(Preset, usize)>,
    preset_bags: Vec<usize>,
    preset_generators: Vec<Generator>,
    /// The first zone of each instrument.
    instruments: Vec<usize>,
    instrument_bags: Vec<usize>,
    instrument_generators: Vec<Generator>,
    pub(super) recordings: Vec<Recording>,
}

/// Where a recording is among all samples, and how it was made [7.10].
#[derive(Clone, Copy, Debug)]
pub(super) struct Recording {
    pub(super) start: u32,
    pub(super) end: u32,
    pub(super) loop_start: u32,
    pub(super) loop_end: u32,
    pub(super) rate: u32,
    /// The MIDI note, and cents to add when it is played.
    pub(super) key: u8,
    pub(super) correction: i8,
    kind: u16,
}

/// Bits of a recording's kind: in the memory of a sound card, and, which is not in
/// the specification but in the files of MuseScore ("SF3"), compressed.
const IN_ROM: u16 = 0x8000;
const COMPRESSED: u16 = 0x10;

impl Recording {
    /// Whether the file has its samples as they are.
    pub(super) fn is_readable(&self) -> bool {
        self.kind & (IN_ROM | COMPRESSED) == 0
    }
}

impl Tables {
    pub(super) fn parse(bytes: &[u8]) -> Option<Tables> {
        let find = |name: &[u8; 4]| {
            let mut bytes = Bytes(bytes);
            loop {
                let (this, size) = (bytes.take(4)?, bytes.u32()? as usize);
                let content = bytes.take(size)?;
                bytes.take(size % 2);
                if this == name {
                    return Some(content);
                }
            }
        };
        let bag = |b: &mut Bytes| Some(usize::from(b.u16()?));
        let generator = |b: &mut Bytes| Some((b.u16()?, b.u16()? as i16));
        Some(Tables {
            presets: records(find(b"phdr")?, 38, preset)?,
            preset_bags: records(find(b"pbag")?, 4, bag)?,
            preset_generators: records(find(b"pgen")?, 4, generator)?,
            instruments: records(find(b"inst")?, 22, |b| {
                b.name()?;
                Some(b.u16()?.into())
            })?,
            instrument_bags: records(find(b"ibag")?, 4, bag)?,
            instrument_generators: records(find(b"igen")?, 4, generator)?,
            recordings: records(find(b"shdr")?, 46, recording)?,
        })
    }

    /// The last record of each table only ends the one before.
    pub(super) fn presets(&self) -> Vec<Preset> {
        let real = self.presets.len().saturating_sub(1);
        self.presets[..real].iter().map(|p| p.0.clone()).collect()
    }

    /// The zones of a preset, if there is one with these numbers.
    pub(super) fn preset(&self, bank: u16, program: u16) -> Option<Vec<&[Generator]>> {
        let pairs = self.presets.windows(2);
        let pair = pairs
            .into_iter()
            .find(|pair| (pair[0].0.bank, pair[0].0.program) == (bank, program))?;
        let bags = self.preset_bags.get(pair[0].1..=pair[1].1)?;
        zones(bags, &self.preset_generators)
    }

    /// The zones of an instrument.
    pub(super) fn instrument(&self, number: usize) -> Option<Vec<&[Generator]>> {
        let (from, to) = (
            self.instruments.get(number)?,
            self.instruments.get(number + 1)?,
        );
        let bags = self.instrument_bags.get(*from..=*to)?;
        zones(bags, &self.instrument_generators)
    }
}

fn zones<'a>(bags: &[usize], generators: &'a [Generator]) -> Option<Vec<&'a [Generator]>> {
    let zone = |pair: &[usize]| generators.get(pair[0]..pair[1]);
    bags.windows(2).map(zone).collect()
}

fn records<T>(bytes: &[u8], size: usize, read: impl Fn(&mut Bytes) -> Option<T>) -> Option<Vec<T>> {
    let records = bytes.chunks_exact(size);
    records.map(|record| read(&mut Bytes(record))).collect()
}

fn preset(bytes: &mut Bytes) -> Option<(Preset, usize)> {
    let (name, program, bank) = (bytes.name()?, bytes.u16()?, bytes.u16()?);
    let preset = Preset {
        bank,
        program,
        name,
    };
    Some((preset, bytes.u16()?.into()))
}

fn recording(bytes: &mut Bytes) -> Option<Recording> {
    bytes.name()?;
    Some(Recording {
        start: bytes.u32()?,
        end: bytes.u32()?,
        loop_start: bytes.u32()?,
        loop_end: bytes.u32()?,
        rate: bytes.u32()?,
        key: bytes.u8()?,
        correction: bytes.i8()?,
        kind: bytes.take(2).and_then(|_| bytes.u16())?,
    })
}
