//! What a preset plays for a note: the zones of its instruments that have it.

use super::tables::{Generator, Recording, Tables};
use crate::Problem;

/// The generators that matter here [8.1.2, "Generator Enumerators Defined"].
/// Filters, vibrato and effects are left out: they are not part of a recording.
mod number {
    pub const START: u16 = 0;
    pub const END: u16 = 1;
    pub const LOOP_START: u16 = 2;
    pub const LOOP_END: u16 = 3;
    pub const START_COARSE: u16 = 4;
    pub const END_COARSE: u16 = 12;
    pub const DELAY: u16 = 33;
    pub const ATTACK: u16 = 34;
    pub const HOLD: u16 = 35;
    pub const DECAY: u16 = 36;
    pub const SUSTAIN: u16 = 37;
    pub const RELEASE: u16 = 38;
    pub const HOLD_BY_KEY: u16 = 39;
    pub const DECAY_BY_KEY: u16 = 40;
    pub const INSTRUMENT: u16 = 41;
    pub const KEYS: u16 = 43;
    pub const VELOCITIES: u16 = 44;
    pub const LOOP_START_COARSE: u16 = 45;
    pub const KEY: u16 = 46;
    pub const ATTENUATION: u16 = 48;
    pub const LOOP_END_COARSE: u16 = 50;
    pub const COARSE_TUNE: u16 = 51;
    pub const FINE_TUNE: u16 = 52;
    pub const SAMPLE: u16 = 53;
    pub const SAMPLE_MODES: u16 = 54;
    pub const SCALE_TUNING: u16 = 56;
    pub const ROOT: u16 = 58;
}

/// A recording and how it is played for one note.
pub(super) struct Layer {
    pub(super) rate: f64,
    /// The first sample of it, and the one after its last.
    pub(super) start: u32,
    pub(super) end: u32,
    /// The samples that repeat while the note is held, likewise.
    pub(super) repeat: Option<(u32, u32)>,
    /// How much higher than recorded it is, in semitones.
    pub(super) higher: f64,
    /// How loud, as a factor.
    pub(super) gain: f64,
    pub(super) envelope: Envelope,
}

/// The volume envelope [8.1.2, 33 to 40], in seconds and decibels.
pub(super) struct Envelope {
    delay: f64,
    attack: f64,
    hold: f64,
    /// How long falling by 100 dB takes.
    decay: f64,
    /// How far it falls.
    pub(super) sustain: f64,
    /// How long falling by 100 dB takes once let go.
    pub(super) release: f64,
}

/// The settings of a zone, and of the global zone that comes before it.
struct Settings<'a> {
    own: &'a [Generator],
    global: &'a [Generator],
}

impl Settings<'_> {
    fn get(&self, number: u16) -> Option<i16> {
        // The last one counts [8.1, "Generator ... supersedes"].
        let last = |list: &[Generator]| list.iter().rev().find(|g| g.0 == number).map(|g| g.1);
        last(self.own).or_else(|| last(self.global))
    }

    fn has(&self, ranges: u16, value: u8) -> bool {
        self.get(ranges).is_none_or(|range| {
            let [low, high] = range.to_le_bytes();
            (low..=high).contains(&value)
        })
    }

    fn plays(&self, key: u8, velocity: u8) -> bool {
        self.has(number::KEYS, key) && self.has(number::VELOCITIES, velocity)
    }
}

/// The zones that end in `link`, each with the global one, which is the first if
/// it has none [7.3, 7.7].
fn local<'a>(zones: &[&'a [Generator]], link: u16) -> Vec<(usize, Settings<'a>)> {
    let linked = |zone: &[Generator]| {
        let last = zone.iter().rev().find(|g| g.0 == link);
        last.map(|g| usize::from(g.1 as u16))
    };
    let first = zones.first().filter(|zone| linked(zone).is_none());
    let global = first.copied().unwrap_or_default();
    let settings = |own: &&'a [Generator]| Some((linked(own)?, Settings { own, global }));
    zones.iter().filter_map(settings).collect()
}

/// What a preset plays for a note.
pub(super) fn layers(
    tables: &Tables,
    (bank, program): (u16, u16),
    key: u8,
    velocity: u8,
) -> Result<Vec<Layer>, Problem> {
    let missing = || Problem(format!("the SoundFont has no preset {bank}:{program}"));
    let zones = tables.preset(bank, program).ok_or_else(missing)?;
    let mut layers = Vec::new();
    for (instrument, outer) in local(&zones, number::INSTRUMENT) {
        let damaged = "an instrument of the SoundFont is damaged";
        let zones = tables.instrument(instrument).ok_or(damaged)?;
        for (sample, inner) in local(&zones, number::SAMPLE) {
            if outer.plays(key, velocity) && inner.plays(key, velocity) {
                let recording = tables.recordings.get(sample).ok_or(damaged)?;
                layers.push(layer(recording, &inner, &outer, key)?);
            }
        }
    }
    if layers.is_empty() {
        return Err("the preset has nothing for this note".into());
    }
    Ok(layers)
}

fn layer(
    recording: &Recording,
    inner: &Settings,
    outer: &Settings,
    key: u8,
) -> Result<Layer, Problem> {
    if !recording.is_readable() {
        return Err("the recordings are compressed or not in the file; use a plain SF2".into());
    }
    if !(400..=192_000).contains(&recording.rate) {
        return Err("a recording of the SoundFont has an impossible rate".into());
    }
    // A preset adds to what its instruments say [9.4].
    let sum = |number, default: i16| {
        let inner = inner.get(number).unwrap_or(default);
        f64::from(inner) + f64::from(outer.get(number).unwrap_or(0))
    };
    let key = inner
        .get(number::KEY)
        .map_or(key, |k| k.clamp(0, 127) as u8);
    let root = inner.get(number::ROOT).filter(|r| (0..128).contains(r));
    // 255 is for sounds without a pitch, to be taken for 60 [7.10].
    let own = if recording.key < 128 {
        recording.key
    } else {
        60
    };
    let root = root.map_or(f64::from(own), f64::from);
    let cents = (f64::from(key) - root) * sum(number::SCALE_TUNING, 100)
        + sum(number::COARSE_TUNE, 0) * 100.0
        + sum(number::FINE_TUNE, 0)
        + f64::from(recording.correction);
    let (start, end, repeat) = places(recording, inner);
    Ok(Layer {
        rate: recording.rate.into(),
        start,
        end,
        repeat,
        higher: (cents / 100.0).clamp(-72.0, 72.0),
        gain: 10f64.powf(-sum(number::ATTENUATION, 0).clamp(-400.0, 1440.0) / 200.0),
        envelope: envelope(&sum, key),
    })
}

/// The samples of a recording, moved as a zone says.
fn places(recording: &Recording, zone: &Settings) -> (u32, u32, Option<(u32, u32)>) {
    let moved = |place: u32, fine, coarse| {
        let by = |number, unit| i64::from(zone.get(number).unwrap_or(0)) * unit;
        let place = i64::from(place) + by(fine, 1) + by(coarse, 32_768);
        place.clamp(0, u32::MAX.into()) as u32
    };
    let start = moved(recording.start, number::START, number::START_COARSE);
    let end = moved(recording.end, number::END, number::END_COARSE);
    let from = moved(
        recording.loop_start,
        number::LOOP_START,
        number::LOOP_START_COARSE,
    );
    let to = moved(
        recording.loop_end,
        number::LOOP_END,
        number::LOOP_END_COARSE,
    );
    // 1 repeats for ever, and 3 until the note is let go [8.1.2, 54].
    let repeats = matches!(zone.get(number::SAMPLE_MODES).unwrap_or(0) & 3, 1 | 3);
    let valid = repeats && start <= from && from < to && to <= end;
    (start, end, valid.then_some((from, to)))
}

fn envelope(sum: &impl Fn(u16, i16) -> f64, key: u8) -> Envelope {
    let from_middle = 60.0 - f64::from(key);
    // Times are in cents of an octave of a second [8.1.2, 33].
    let seconds = |cents: f64| (cents.clamp(-12_000.0, 8_000.0) / 1200.0).exp2();
    let time = |number| sum(number, -12_000);
    let by_key = |number| sum(number, 0) * from_middle;
    Envelope {
        delay: seconds(time(number::DELAY)),
        attack: seconds(time(number::ATTACK)),
        hold: seconds(time(number::HOLD) + by_key(number::HOLD_BY_KEY)),
        decay: seconds(time(number::DECAY) + by_key(number::DECAY_BY_KEY)),
        sustain: sum(number::SUSTAIN, 0).clamp(0.0, 1440.0) / 10.0,
        release: seconds(time(number::RELEASE)),
    }
}

impl Envelope {
    /// How loud a note is `seconds` after it was struck, as a factor.
    pub(super) fn level(&self, seconds: f64) -> f64 {
        let struck = seconds - self.delay;
        if struck < 0.0 {
            return 0.0;
        }
        let falling = struck - self.attack - self.hold;
        if falling < 0.0 {
            return (struck / self.attack).min(1.0);
        }
        let fallen = (falling / self.decay * 100.0).min(self.sustain);
        10f64.powf(-fallen / 20.0)
    }
}
