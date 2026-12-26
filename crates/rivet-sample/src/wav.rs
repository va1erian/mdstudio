//! WAV files, with what the `smpl` chunk says about playing them (Microsoft and
//! IBM, "Multimedia Programming Interface and Data Specifications 1.0", "WAVE",
//! and "New Multimedia Data Types and Data Techniques", "Sample Chunk").

use crate::Problem;
use crate::bytes::Bytes;
use rivet_mir::instruments::{MAX_SAMPLES, SAMPLE_RATES};

/// The format tags of plain samples, and of a longer header that says the same.
const PCM: u16 = 1;
const EXTENSIBLE: u16 = 0xFFFE;

/// A recording of one voice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wave {
    /// Samples per second.
    pub rate: u32,
    /// The samples; at least one.
    pub samples: Vec<i16>,
    /// The note that was recorded, in sixteenths of a semitone from MIDI note 0,
    /// if the file says so.
    pub root: Option<u16>,
    /// Where it goes on from after its last sample, if it repeats.
    pub repeat: Option<usize>,
}

/// What the `fmt ` chunk says.
struct Format {
    channels: usize,
    rate: u32,
    /// Bytes of a sample, 1 to 3.
    width: usize,
}

/// What the `smpl` chunk says: the note, and the first and last sample that repeat.
type Playing = (Option<u16>, Option<(usize, usize)>);

impl Wave {
    /// Reads a file. Two channels are mixed into one.
    ///
    /// # Errors
    ///
    /// When it is damaged, or of a kind that is not supported.
    pub fn parse(file: &[u8]) -> Result<Wave, Problem> {
        let mut bytes = Bytes(file);
        if bytes.take(4) != Some(b"RIFF") || bytes.u32().is_none() || bytes.take(4) != Some(b"WAVE")
        {
            return Err("this is not a WAV file".into());
        }
        let (mut format, mut data, mut playing) = (None, None, (None, None));
        while let (Some(name), Some(size)) = (bytes.take(4), bytes.u32()) {
            let size = size as usize;
            // Programs that were interrupted leave a size that is too large.
            let content = bytes.take(size.min(bytes.0.len())).unwrap_or_default();
            bytes.take(size % 2);
            match name {
                b"fmt " => format = Some(read_format(content)?),
                b"data" => data = Some(content),
                b"smpl" => playing = read_playing(content),
                _ => {}
            }
        }
        let format = format.ok_or("the WAV file does not say its format")?;
        let samples = mixed(data.ok_or("the WAV file has no samples")?, &format)?;
        Ok(Wave::cut(samples, format.rate, playing))
    }

    /// What repeats ends the recording, as nothing after it is ever played.
    fn cut(mut samples: Vec<i16>, rate: u32, (root, repeat): Playing) -> Wave {
        let repeat = repeat.filter(|(first, last)| first <= last && *last < samples.len());
        if let Some((_, last)) = repeat {
            samples.truncate(last + 1);
        }
        Wave {
            rate,
            samples,
            root,
            repeat: repeat.map(|(first, _)| first),
        }
    }

    /// The file for it: one channel of 16 bits.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut chunks = Vec::new();
        let mut chunk = |name: &[u8; 4], content: &[u8]| {
            chunks.extend(name);
            chunks.extend((content.len() as u32).to_le_bytes());
            chunks.extend(content);
        };
        let mut format = Vec::new();
        format.extend([PCM, 1].map(u16::to_le_bytes).concat());
        format.extend([self.rate, self.rate * 2].map(u32::to_le_bytes).concat());
        format.extend([2u16, 16].map(u16::to_le_bytes).concat());
        chunk(b"fmt ", &format);
        let samples: Vec<u8> = self.samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        chunk(b"data", &samples);
        if self.root.is_some() || self.repeat.is_some() {
            chunk(b"smpl", &self.playing());
        }
        let size = chunks.len() as u32 + 4;
        [&b"RIFF"[..], &size.to_le_bytes(), b"WAVE", &chunks].concat()
    }

    fn playing(&self) -> Vec<u8> {
        let root = u32::from(self.root.unwrap_or(60 * 16));
        let mut words = vec![0, 0, 1_000_000_000 / self.rate.max(1)];
        // The part of a semitone above the note, of 2^32.
        words.extend([root / 16, (root % 16) << 28, 0, 0]);
        words.extend([u32::from(self.repeat.is_some()), 0]);
        if let Some(repeat) = self.repeat {
            words.extend([0, 0, repeat as u32, self.samples.len() as u32 - 1, 0, 0]);
        }
        words.into_iter().flat_map(u32::to_le_bytes).collect()
    }
}

fn read_format(content: &[u8]) -> Result<Format, Problem> {
    let mut bytes = Bytes(content);
    let mut read = || {
        let (tag, channels, rate) = (bytes.u16()?, bytes.u16()?, bytes.u32()?);
        bytes.take(6)?;
        let bits = bytes.u16()?;
        let plain = match tag {
            EXTENSIBLE => bytes.take(8).and_then(|_| bytes.u16()) == Some(PCM),
            _ => tag == PCM,
        };
        Some((plain, channels, rate, bits))
    };
    let (plain, channels, rate, bits) = read().ok_or("the WAV file is cut off")?;
    if !plain || !matches!(bits, 8 | 16 | 24) || !(1..=2).contains(&channels) {
        let help = "save it as PCM of 8, 16 or 24 bits, with one or two channels";
        return Err(Problem(format!(
            "this kind of WAV file cannot be read; {help}"
        )));
    }
    if !SAMPLE_RATES.contains(&rate) {
        return Err(Problem(format!(
            "{rate} samples a second are not supported"
        )));
    }
    Ok(Format {
        channels: channels.into(),
        rate,
        width: usize::from(bits / 8),
    })
}

fn read_playing(content: &[u8]) -> Playing {
    let mut bytes = Bytes(content);
    let mut read = || {
        bytes.take(12)?;
        let (note, above) = (bytes.u32()?, bytes.u32()?);
        bytes.take(8)?;
        let loops = bytes.u32()?;
        bytes.take(4)?;
        Some((note, above, loops))
    };
    let Some((note, above, loops)) = read() else {
        return (None, None);
    };
    let root = (note < 128).then(|| (note * 16 + (above >> 28)) as u16);
    let mut place = || {
        bytes.take(8)?;
        Some((bytes.u32()? as usize, bytes.u32()? as usize))
    };
    (root, if loops > 0 { place() } else { None })
}

fn mixed(data: &[u8], format: &Format) -> Result<Vec<i16>, Problem> {
    let sample = |bytes: &[u8]| -> i32 {
        match *bytes {
            // Only samples of 8 bits have no sign.
            [only] => (i32::from(only) - 128) << 8,
            [.., low, high] => i16::from_le_bytes([low, high]).into(),
            [] => 0,
        }
    };
    let frames = data.chunks_exact(format.width * format.channels);
    if frames.len() == 0 {
        return Err("the WAV file has no samples".into());
    }
    if frames.len() > MAX_SAMPLES {
        return Err(Problem(format!(
            "the recording is too long: it has {} samples, and there can be {MAX_SAMPLES}",
            frames.len()
        )));
    }
    let mix = |frame: &[u8]| {
        let sum: i32 = frame.chunks_exact(format.width).map(sample).sum();
        (sum / format.channels as i32) as i16
    };
    Ok(frames.map(mix).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave() -> Wave {
        Wave {
            rate: 32_000,
            samples: (0..100).map(|i| i * 300 - 15_000).collect(),
            root: Some(61 * 16 + 5),
            repeat: Some(40),
        }
    }

    #[test]
    fn a_wave_survives_its_file() {
        assert_eq!(Wave::parse(&wave().to_bytes()), Ok(wave()));
        let plain = Wave {
            root: None,
            repeat: None,
            ..wave()
        };
        assert_eq!(Wave::parse(&plain.to_bytes()), Ok(plain));
    }

    /// A file of `bits` with these bytes for samples.
    fn file(tag: u16, channels: u16, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut out = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
        out.extend([tag, channels].map(u16::to_le_bytes).concat());
        out.extend([8000u32, 0].map(u32::to_le_bytes).concat());
        out.extend([0, bits].map(u16::to_le_bytes).concat());
        out.extend(b"data");
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        out
    }

    #[test]
    fn other_widths_and_two_channels_become_one_of_16_bits() {
        let samples = |file: &[u8]| Wave::parse(file).map(|wave| wave.samples);
        assert_eq!(
            samples(&file(1, 1, 8, &[0, 128, 255])),
            Ok(vec![-32768, 0, 32512])
        );
        assert_eq!(
            samples(&file(1, 1, 24, &[9, 1, 0, 9, 0, 128])),
            Ok(vec![1, -32768])
        );
        assert_eq!(samples(&file(1, 2, 16, &[10, 0, 20, 0])), Ok(vec![15]));
    }

    #[test]
    fn what_cannot_be_read_is_reported() {
        for (file, part) in [
            (b"MThd".to_vec(), "not a WAV file"),
            (file(3, 1, 32, &[0; 8]), "cannot be read"),
            (file(1, 6, 16, &[0; 24]), "cannot be read"),
            (file(1, 1, 16, &[]), "no samples"),
            (file(1, 1, 8, &vec![0; MAX_SAMPLES + 1]), "too long"),
        ] {
            let problem = Wave::parse(&file).expect_err(part).0;
            assert!(problem.contains(part), "{problem}");
        }
    }

    #[test]
    fn no_damage_makes_it_panic() {
        let whole = wave().to_bytes();
        for end in 0..whole.len() {
            let _ = Wave::parse(&whole[..end]);
        }
        for at in 0..whole.len() {
            for value in [0, 1, 0x7F, 0xFF] {
                let mut damaged = whole.clone();
                damaged[at] = value;
                if let Ok(wave) = Wave::parse(&damaged) {
                    assert!(wave.repeat.is_none_or(|from| from < wave.samples.len()));
                }
            }
        }
    }
}
