//! SoundFonts (E-mu and Creative, "SoundFont Technical Specification 2.04"; the
//! sections in brackets are its own).
//!
//! Such a file can have hundreds of megabytes of recordings. Only the tables at
//! its end are read when it is opened, and then the recordings of one note.

mod note;
mod tables;
mod zones;

use crate::Problem;
use std::io::{Read, Seek, SeekFrom};
use tables::Tables;

pub use note::{Cut, Note};

/// The most bytes the tables can have; those of the largest fonts are a few
/// million long.
const MAX_TABLES: u32 = 1 << 26;

/// One of the instruments a font offers.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Preset {
    /// The bank; 128 is that of the drum kits.
    pub bank: u16,
    /// Its number there, from 0.
    pub program: u16,
    /// What the font calls it.
    pub name: String,
}

/// A SoundFont.
pub struct Font<R> {
    file: R,
    tables: Tables,
    recordings: Recordings,
}

/// Where the 16-bit samples of all recordings are.
#[derive(Clone, Copy)]
struct Recordings {
    /// The first byte.
    start: u64,
    /// How many samples there are.
    count: u32,
}

impl<R: Read + Seek> Font<R> {
    /// Opens a font.
    ///
    /// # Errors
    ///
    /// When it cannot be read or is damaged.
    pub fn open(mut file: R) -> Result<Font<R>, Problem> {
        let end = file.seek(SeekFrom::End(0))?;
        file.rewind()?;
        let mut head = [0; 12];
        file.read_exact(&mut head)
            .map_err(|_| Problem::from("this is not a SoundFont"))?;
        if &head[..4] != b"RIFF" || &head[8..] != b"sfbk" {
            return Err("this is not a SoundFont".into());
        }
        let (mut recordings, mut tables) = (None, None);
        let mut place = 12;
        while place + 8 <= end {
            let (name, size) = chunk(&mut file, place)?;
            let inside = place + 8;
            if &name == b"LIST" && size >= 4 {
                let mut kind = [0; 4];
                file.read_exact(&mut kind)?;
                match &kind {
                    // [5.3, "The sdta-list Chunk"]
                    b"sdta" => recordings = find_recordings(&mut file, inside + 4, end)?,
                    // [5.4, "The pdta-list Chunk"]
                    b"pdta" => tables = Some(read_tables(&mut file, size - 4, end)?),
                    _ => {}
                }
            }
            place = inside + u64::from(size) + u64::from(size % 2);
        }
        Ok(Font {
            file,
            tables: tables.ok_or("the SoundFont has no presets")?,
            recordings: recordings.ok_or("the SoundFont has no recordings")?,
        })
    }

    /// What it offers, by bank and number.
    pub fn presets(&self) -> Vec<Preset> {
        let mut presets = self.tables.presets();
        presets.sort();
        presets
    }

    /// Reads up to `count` samples from the one with this number.
    fn read(&mut self, from: u32, count: u32) -> Result<Vec<f64>, Problem> {
        let count = count.min(self.recordings.count.saturating_sub(from));
        let place = self.recordings.start + u64::from(from) * 2;
        self.file.seek(SeekFrom::Start(place))?;
        let mut bytes = Vec::new();
        let size = u64::from(count) * 2;
        self.file.by_ref().take(size).read_to_end(&mut bytes)?;
        let value = |b: &[u8; 2]| f64::from(i16::from_le_bytes(*b)) / 32_768.0;
        Ok(bytes.as_chunks().0.iter().map(value).collect())
    }
}

/// The name and the size of the chunk at `place`.
fn chunk(file: &mut (impl Read + Seek), place: u64) -> Result<([u8; 4], u32), Problem> {
    file.seek(SeekFrom::Start(place))?;
    let (mut name, mut size) = ([0; 4], [0; 4]);
    file.read_exact(&mut name)?;
    file.read_exact(&mut size)?;
    Ok((name, u32::from_le_bytes(size)))
}

/// The `smpl` chunk is the first of its list [6.1].
fn find_recordings(
    file: &mut (impl Read + Seek),
    place: u64,
    end: u64,
) -> Result<Option<Recordings>, Problem> {
    if place + 8 > end {
        return Ok(None);
    }
    let (name, size) = chunk(file, place)?;
    Ok((&name == b"smpl").then_some(Recordings {
        start: place + 8,
        count: size / 2,
    }))
}

fn read_tables(file: &mut (impl Read + Seek), size: u32, end: u64) -> Result<Tables, Problem> {
    let place = file.stream_position()?;
    if size > MAX_TABLES || place + u64::from(size) > end {
        return Err("the SoundFont is cut off or damaged".into());
    }
    let mut bytes = Vec::new();
    file.take(size.into()).read_to_end(&mut bytes)?;
    Tables::parse(&bytes).ok_or_else(|| "the tables of the SoundFont are damaged".into())
}
