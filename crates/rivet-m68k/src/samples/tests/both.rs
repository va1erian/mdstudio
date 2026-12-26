//! A drum beside another sample.

use super::*;

/// The volumes of the driver are these, 2 dB a step, and it adds and clips.
fn mixed(sample: u8, volume: i32, drum: u8, drum_volume: i32) -> u8 {
    let at = |byte: u8, volume: i32| match volume {
        0 => 0,
        _ => ((f64::from(byte) - 128.0) * 10f64.powf(f64::from(volume - 15) / 10.0)).round() as i32,
    };
    let sum = at(sample, volume) + at(drum, drum_volume);
    (sum.clamp(-128, 127) + 128) as u8
}

/// Noise that is as loud as can be, always the same for a seed.
fn noise(length: usize, repeat: Option<u32>, mut seed: u32) -> Sample {
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as i16
    };
    Sample {
        samples: (0..length).map(|_| next()).collect(),
        ..counting(1, repeat)
    }
}

impl Console {
    /// The bytes of a sample as they come one after the other at `step`, and then silence.
    fn bytes(&self, number: usize, step: f64, count: usize) -> Vec<u8> {
        let record = &self.places[number].record;
        let word = |at: usize| usize::from(u16::from_le_bytes([record[at], record[at + 1]]));
        let start = usize::from(record[1]) * 0x8000 + word(2) - 0x8000;
        let (parts, last, back) = match record[0] {
            3 => (0, record[4], 0),
            _ => (usize::from(record[9]), record[10], word(7)),
        };
        let page = match last {
            0 => 0x80,
            page => usize::from(page) - 0x80,
        };
        let end = (start / 0x8000 + parts) * 0x8000 + page * 0x100;
        let step = (step * 65_536.0) as usize;
        let (mut place, mut part) = (start, 0);
        let mut bytes = Vec::new();
        while bytes.len() < count && place < end {
            bytes.push(self.bus.rom[place]);
            part += step;
            place += part >> 16;
            part &= 0xFFFF;
            if place >= end && back != 0 {
                place -= 0x1_0000 - back;
            }
        }
        bytes.resize(count, MIDDLE);
        bytes
    }
}

/// Checks that `heard` is exactly both of them from `skip` on. Each has a volume, and
/// begins somewhere within 200 samples of `near`.
fn assert_both(heard: &[u8], skip: usize, one: (&[u8], i32), drum: (&[u8], i32), near: [usize; 2]) {
    let at = |bytes: &[u8], start: usize, i: usize| {
        let place = i.checked_sub(start);
        let byte = place.and_then(|place| bytes.get(place));
        byte.copied().unwrap_or(MIDDLE)
    };
    let wrong = |a: usize, b: usize| {
        (skip..heard.len())
            .find(|&i| heard[i] != mixed(at(one.0, a, i), one.1, at(drum.0, b, i), drum.1))
    };
    let mut best = (0, [0; 2]);
    for a in near[0]..near[0] + 200 {
        for b in near[1]..near[1] + 200 {
            // Most are wrong soon.
            let Some(wrong) = wrong(a, b) else { return };
            best = best.max((wrong, [a, b]));
        }
    }
    panic!("wrong from {best:?} on, of {}", heard.len());
}

/// All that makes the Z80 busiest: a high note, over banks, a short loop, and most of it
/// too loud. Every sample has to be right, so none came late either.
#[test]
fn both_are_heard_exactly_whatever_there_is_to_do() {
    let samples = [
        noise(90_000, None, 1),
        noise(64, Some(0), 2),
        noise(9000, Some(77), 3),
    ];
    for lines in LINES {
        for (number, step) in [(0, 1.0), (0, 3.99), (1, 0.4), (1, 2.7), (2, 3.99)] {
            for volumes in [(15, 15), (15, 9), (6, 15)] {
                let drum = noise(9000, None, 4);
                let mut console = Console::with_drums(samples.to_vec(), vec![drum], 32_000);
                console.bus.lines = lines;
                console.run(0.05);
                console.heard();
                console.strike(number, step, volumes.0);
                console.run(0.03);
                let before = console.bus.dac.len();
                console.beat(3, volumes.1);
                console.run(0.02);
                for i in 0..250 {
                    console.write(0, 0x30 + i % 64, i);
                }
                console.run(1.0);
                let heard = console.heard();
                assert_both(
                    &heard,
                    0,
                    (&console.bytes(number, step, heard.len()), volumes.0.into()),
                    (&console.bytes(3, 1.0, 9200), volumes.1.into()),
                    [0, before],
                );
                assert_eq!(console.bus.registers.len(), 250);
            }
        }
    }
}

#[test]
fn a_drum_alone_is_played_byte_by_byte() {
    for (length, before) in [(1, 0), (5000, 30_000), (31_000, 40_000)] {
        let drum = noise(length, None, 5);
        let mut console = Console::with_drums(Vec::new(), vec![drum], before);
        console.run(0.05);
        console.heard();
        console.beat(0, 12);
        console.run(length as f64 / 10_000.0 + 0.1);
        let heard = console.heard();
        let bytes = console.bytes(0, 1.0, length + 300);
        assert_both(&heard, 0, (&[], 0), (&bytes, 12), [0, 0]);
    }
}

/// The samples of the held one come as fast with a drum as without.
#[test]
fn a_drum_does_not_slow_the_dac_down() {
    let samples = vec![noise(9000, Some(0), 6)];
    let mut console = Console::with_drums(samples, vec![noise(30_000, None, 7)], 0);
    console.run(0.05);
    console.strike(0, 2.0, 10);
    let rate = |console: &mut Console| {
        console.run(0.1);
        console.heard();
        console.run(2.0);
        console.heard().len() as f64 / 2.0
    };
    let alone = rate(&mut console);
    console.beat(1, 10);
    let both = rate(&mut console);
    println!("{alone} and {both} samples a second, of {RATE}");
    assert!((both / alone - 1.0).abs() < 0.001, "{alone} and {both}");
}

/// Writes to the YM2612 get what time is left: at the least some 30 of them in a picture,
/// so a chord of new instruments is late by no more than a few.
#[test]
fn the_fm_voices_still_get_their_turn() {
    let samples = vec![noise(9000, Some(0), 6)];
    let mut console = Console::with_drums(samples, vec![noise(30_000, None, 7)], 0);
    console.run(0.05);
    console.strike(0, 3.99, 15);
    let picture = (LINE * LINES[0]) as f64 / Z80_CLOCK;
    let pictures = |console: &mut Console| {
        console.run(0.1);
        console.bus.registers.clear();
        (0..240).for_each(|i| console.write(0, 0x30 + i % 64, i));
        let mut count = 0;
        while console.bus.registers.len() < 240 {
            console.run(picture);
            count += 1;
        }
        count
    };
    let alone = pictures(&mut console);
    console.beat(1, 15);
    let both = pictures(&mut console);
    println!("240 writes take {alone} pictures, and {both} with a drum");
    assert!(alone <= 4 && both <= 8, "{alone} and {both}");
}

#[test]
fn a_drum_changes_its_volume_and_falls_when_it_is_let_go() {
    let mut console = Console::with_drums(Vec::new(), vec![noise(30_000, None, 8)], 0);
    console.run(0.05);
    console.beat(0, 15);
    console.run(0.1);
    console.set("B_PAGE", 0x15);
    console.set("B_TUNE", 1);
    console.run(0.02);
    console.heard();
    console.run(0.1);
    // Ten steps of volume are 20 dB.
    assert!((11..=13).contains(&loudest(&console.heard())));
    console.beat(0, 15);
    console.run(0.1);
    console.set("B_RELEASE", 1);
    assert_falls(&mut console, 256.0);
}

#[test]
fn new_ones_take_the_place_of_their_own_kind_at_any_time() {
    let samples = vec![noise(70_000, None, 9), noise(1000, Some(200), 10)];
    let drums = vec![noise(20_000, None, 11), noise(700, None, 12)];
    let mut console = Console::with_drums(samples, drums, 20_000);
    for turn in 0..200 {
        if turn % 3 != 0 {
            console.strike(turn % 2, 1.7, 15);
        }
        if turn % 5 != 0 {
            console.beat(2 + turn / 2 % 2, 15);
        }
        console.run(0.0007 + 0.0031 * (turn * turn % 23) as f64);
    }
    console.heard();
    console.strike(1, 1.3, 14);
    console.beat(2, 13);
    console.run(0.8);
    let heard = console.heard();
    let one = console.bytes(1, 1.3, heard.len());
    let drum = console.bytes(2, 1.0, 20_300);
    // Until then the ring has what was before.
    assert_both(&heard, 200, (&one, 14), (&drum, 13), [0, 0]);
}
