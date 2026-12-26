//! Notes cut out of a small SoundFont that is made here.

use rivet_sample::{Cut, Font, Note, Problem, Wave};
use std::f64::consts::TAU;
use std::io::Cursor;

type Zones<'a> = &'a [&'a [(u16, i16)]];

const RATE: u32 = 22_050;
/// The recordings: a tone of A4 whose loop is its last part, and one of 1000 Hz
/// that ends.
const LENGTH: u32 = 11_025;

fn range(low: u8, high: u8) -> i16 {
    i16::from_le_bytes([low, high])
}

fn chunk(name: &[u8], content: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    out.extend((content.len() as u32).to_le_bytes());
    out.extend(content);
    out.resize(out.len().next_multiple_of(2), 0);
    out
}

fn words(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn name(text: &str) -> Vec<u8> {
    let mut field = text.as_bytes().to_vec();
    field.resize(20, 0);
    field
}

/// The bags and the generators of these zones.
fn bags(zones: Zones) -> (Vec<u8>, Vec<u8>) {
    let (mut bags, mut generators) = (Vec::new(), Vec::new());
    for zone in zones {
        bags.extend(words(&[(generators.len() / 4) as u16, 0]));
        for (number, value) in *zone {
            generators.extend(words(&[*number, *value as u16]));
        }
    }
    bags.extend(words(&[(generators.len() / 4) as u16, 0]));
    generators.extend([0; 4]);
    (bags, generators)
}

fn recording(start: u32, loops: (u32, u32), key: u8, kind: u16) -> Vec<u8> {
    let mut out = name("tone");
    for value in [
        start,
        start + LENGTH,
        start + loops.0,
        start + loops.1,
        RATE,
    ] {
        out.extend(value.to_le_bytes());
    }
    out.extend([key, 0]);
    out.extend(words(&[0, kind]));
    out
}

/// A font with one preset, 3:7, of these zones, whose instrument has those.
fn font(preset: Zones, instrument: Zones, kind: u16) -> Vec<u8> {
    let tone = |hertz: f64| {
        (0..LENGTH).map(move |i| {
            let phase = f64::from(i) * hertz / f64::from(RATE);
            ((phase * TAU).sin() * 12_000.0) as i16
        })
    };
    let samples: Vec<u8> = tone(441.0)
        .chain(tone(1000.0))
        .flat_map(i16::to_le_bytes)
        .collect();
    let head = |text: &str, bag: u16| [name(text), words(&[7, 3, bag, 0, 0, 0, 0, 0, 0])].concat();
    let (pbag, pgen) = bags(preset);
    let (ibag, igen) = bags(instrument);
    let tables = [
        b"pdta".to_vec(),
        chunk(
            b"phdr",
            &[head("Tone", 0), head("EOP", preset.len() as u16)].concat(),
        ),
        chunk(b"pbag", &pbag),
        chunk(b"pmod", &[0; 10]),
        chunk(b"pgen", &pgen),
        chunk(
            b"inst",
            &[
                name("Tone"),
                words(&[0]),
                name("EOI"),
                words(&[instrument.len() as u16]),
            ]
            .concat(),
        ),
        chunk(b"ibag", &ibag),
        chunk(b"imod", &[0; 10]),
        chunk(b"igen", &igen),
        chunk(
            b"shdr",
            &[
                recording(0, (5000, 11_000), 69, kind),
                recording(LENGTH, (0, 0), 60, kind),
                recording(0, (0, 0), 0, 0),
            ]
            .concat(),
        ),
    ];
    let body = [
        b"sfbk".to_vec(),
        chunk(
            b"LIST",
            &[b"INFO".to_vec(), chunk(b"INAM", b"Test")].concat(),
        ),
        chunk(
            b"LIST",
            &[b"sdta".to_vec(), chunk(b"smpl", &samples)].concat(),
        ),
        chunk(b"LIST", &tables.concat()),
    ];
    chunk(b"RIFF", &body.concat())
}

fn cut(font: &[u8], key: u8, seconds: f64) -> Result<Cut, Problem> {
    Font::open(Cursor::new(font))?.note(&Note {
        preset: (3, 7),
        key,
        velocity: 100,
        seconds,
        held: None,
    })
}

/// How often the sound goes up through 0 in a second.
fn hertz(wave: &Wave, samples: std::ops::Range<usize>) -> f64 {
    let part = &wave.samples[samples];
    let ups = part.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
    ups as f64 * f64::from(wave.rate) / part.len() as f64
}

const HELD: Zones = &[&[(54, 1), (53, 0)]];
const PLAIN: Zones = &[&[(41, 0)]];

#[test]
fn a_held_note_is_in_tune_and_repeats() {
    let font = font(PLAIN, HELD, 1);
    for (key, wanted) in [(69, 441.0), (81, 882.0), (57, 220.5)] {
        let wave = cut(&font, key, 1.0).expect("a note").wave;
        assert_eq!(
            (wave.root, wave.samples.len()),
            (Some(u16::from(key) * 16), 32_000)
        );
        assert!(
            (hertz(&wave, 0..32_000) / wanted - 1.0).abs() < 0.01,
            "{key}"
        );
        let from = wave.repeat.expect("it repeats");
        // Over the border, the tone makes no larger steps than within.
        let steps = wave.samples.windows(2).map(|w| w[1].abs_diff(w[0])).max();
        let border = wave.samples[31_999].abs_diff(wave.samples[from]);
        assert!(Some(border) <= steps, "{border} of {steps:?}");
    }
}

#[test]
fn a_recording_that_ends_is_as_long_as_it_was() {
    let font = font(PLAIN, &[&[(53, 1)]], 1);
    let cut_at = |key, seconds| cut(&font, key, seconds).expect("a note").wave;
    let wave = cut_at(60, 2.0);
    assert_eq!(wave.repeat, None);
    assert!((wave.samples.len() as f64 / 16_000.0 - 1.0).abs() < 0.01);
    assert!((hertz(&wave, 0..15_000) / 1000.0 - 1.0).abs() < 0.01);
    // One that has to be cut off fades.
    let short = cut_at(60, 0.2);
    let loud = |part: &[i16]| part.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    let end = &short.samples[short.samples.len() - 100..];
    assert!(loud(end) < loud(&short.samples[..1000]) / 10);
}

#[test]
fn zones_are_chosen_by_the_note_and_tuned() {
    // The global zone's tuning holds for all; the preset's is added to it.
    let zones: Zones = &[
        &[(51, 12)],
        &[(43, range(0, 64)), (53, 1)],
        &[(43, range(65, 127)), (58, 81), (54, 1), (53, 0)],
    ];
    let font = font(&[&[(51, -24)], &[(41, 0)]], zones, 1);
    let low = cut(&font, 60, 1.0).expect("a note").wave;
    assert!((hertz(&low, 0..16_000) / 500.0 - 1.0).abs() < 0.01);
    let high = cut(&font, 81, 1.0).expect("a note").wave;
    assert!((hertz(&high, 0..32_000) / 220.5 - 1.0).abs() < 0.01);
}

#[test]
fn a_note_that_dies_away_does_not_repeat() {
    // It falls by 100 dB in a second, for ever.
    let zones: Zones = &[&[(36, 0), (37, 1000), (38, 1200), (54, 1), (53, 0)]];
    let font = font(PLAIN, zones, 1);
    let cut = cut(&font, 69, 2.0).expect("a note");
    assert_eq!(cut.wave.repeat, None);
    assert!(
        cut.wave.samples.len() < 25_000,
        "{}",
        cut.wave.samples.len()
    );
    // Let go, it takes two seconds.
    assert!((cut.release - 50.0).abs() < 0.1);
}

#[test]
fn what_is_not_there_is_reported() {
    let whole = font(PLAIN, &[&[(43, range(60, 70)), (53, 0)]], 1);
    let mut opened = Font::open(Cursor::new(&whole)).expect("a font");
    assert_eq!(opened.presets()[0].name, "Tone");
    let note = Note {
        preset: (0, 0),
        key: 60,
        velocity: 100,
        seconds: 1.0,
        held: None,
    };
    let mut report = |note: Note| opened.note(&note).expect_err("a problem").0;
    assert!(report(note).contains("no preset 0:0"));
    let preset = (3, 7);
    assert!(
        report(Note {
            preset,
            key: 50,
            ..note
        })
        .contains("nothing for this note")
    );
    assert!(
        report(Note {
            preset,
            seconds: f64::NAN,
            ..note
        })
        .contains("seconds")
    );
    assert!(
        report(Note {
            preset,
            velocity: 0,
            ..note
        })
        .contains("velocities")
    );
    let packed = font(PLAIN, HELD, 0x11);
    assert!(
        cut(&packed, 60, 1.0)
            .expect_err("packed")
            .0
            .contains("compressed")
    );
}

#[test]
fn no_damage_makes_it_panic() {
    let whole = font(PLAIN, HELD, 1);
    let tables = whole.windows(4).position(|w| w == b"pdta").expect("tables");
    for end in (0..200).chain(tables..whole.len()) {
        let _ = cut(&whole[..end], 60, 0.1);
    }
    for at in (0..60).chain(tables..whole.len()) {
        for value in [0, 0x7F, 0xFF] {
            let mut damaged = whole.clone();
            damaged[at] = value;
            let _ = cut(&damaged, 60, 0.1);
        }
    }
}
