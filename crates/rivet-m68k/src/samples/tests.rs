//! The driver on an emulated Z80, with the test in the place of the 68000.

mod both;

use rivet_mir::instruments::{NoteRange, Sample, Timbre};
use z80_emu::Z80;
use z80_emu::traits::{BusInterface, InterruptLine};

use super::asm::SLOT;
use super::data::Place;
use super::*;

/// The cycles of a line and the lines of a picture, on NTSC and PAL, and those from its
/// end on in which the 68000 may have something copied (`BLANK` in runtime/sample.s).
const LINE: u64 = 228;
const LINES: [u64; 2] = [262, 313];
const BLANK: u64 = 38;
const DAC: u8 = 0x2A;
const PITCH: u16 = 60 * 16;

struct Bus {
    ram: Vec<u8>,
    rom: Vec<u8>,
    bank: usize,
    cycles: u64,
    lines: u64,
    /// The bytes read from the ROM, which the Z80 has to wait for.
    read: u64,
    /// The register that each half of the YM2612 was given last, which both share.
    address: (u8, u8),
    /// When the YM2612 got its last value.
    written: u64,
    dac: Vec<(u64, u8)>,
    registers: Vec<(u8, u8, u8)>,
}

impl Bus {
    fn line(&self) -> u64 {
        self.cycles / LINE % self.lines
    }
}

impl BusInterface for Bus {
    type DebugView<'a> = z80_emu::debug::DummyZ80Debugger;

    fn read_memory(&mut self, address: u16) -> u8 {
        match usize::from(address) {
            at @ 0..0x2000 => self.ram[at],
            at @ 0x8000.. => {
                // What was begun is finished: `z80_looks_away` waits for so long.
                let into_blank = self.cycles % (LINE * self.lines) > 400;
                assert!(
                    self.line() >= BLANK || !into_blank,
                    "the ROM is read in a blank"
                );
                self.read += 1;
                self.rom[self.bank * 0x8000 + at - 0x8000]
            }
            at => panic!("read of ${at:04X}"),
        }
    }

    fn write_memory(&mut self, address: u16, value: u8) {
        let ready = self.cycles - self.written >= 90 || self.written == 0;
        match address {
            0..0x2000 => self.ram[usize::from(address)] = value,
            0x4000 | 0x4002 => {
                assert!(ready, "the YM2612 is busy");
                self.address = ((address & 2) as u8, value);
            }
            0x4001 | 0x4003 => {
                assert!(ready, "the YM2612 is busy");
                self.written = self.cycles;
                let (half, register) = self.address;
                assert_eq!(half, (address & 2) as u8);
                match register {
                    DAC => self.dac.push((self.cycles, value)),
                    _ => self.registers.push((half, register, value)),
                }
            }
            // The register is there more than once (jgenesis genesis-core/src/bus.rs).
            0x6000..=0x60FF => self.bank = self.bank >> 1 | usize::from(value & 1) << 8,
            _ => panic!("write to ${address:04X}"),
        }
    }

    fn read_io(&mut self, _: u16) -> u8 {
        0
    }

    fn write_io(&mut self, _: u16, _: u8) {}

    fn nmi(&self) -> InterruptLine {
        InterruptLine::High
    }

    fn int(&self) -> InterruptLine {
        match self.line() {
            0 => InterruptLine::Low,
            _ => InterruptLine::High,
        }
    }

    fn busreq(&self) -> bool {
        false
    }

    fn reset(&self) -> bool {
        false
    }
}

struct Console {
    cpu: Z80,
    bus: Bus,
    places: Vec<Place>,
}

fn name(name: &str) -> usize {
    let found = LAYOUT.iter().find(|(known, _)| *known == name);
    found.expect("a name of the layout").1.into()
}

impl Console {
    /// With these samples behind so many other bytes. None of them is a drum.
    fn new(samples: Vec<Sample>, before: usize) -> Console {
        Console::with_drums(samples, Vec::new(), before)
    }

    fn with_drums(samples: Vec<Sample>, drums: Vec<Sample>, before: usize) -> Console {
        let driver = driver().expect("it assembles");
        let one = NoteRange::of(PITCH);
        let bent = NoteRange { bends: true, ..one };
        let mut ranges = vec![Some(bent); samples.len()];
        ranges.resize(samples.len() + drums.len(), Some(one));
        let all = samples.into_iter().chain(drums);
        let instruments: Vec<_> = all.map(Timbre::Sample).collect();
        let mut rom = vec![0x55; before];
        let places = place(&mut rom, &driver, &instruments, &ranges);
        rom.resize(rom.len().next_multiple_of(0x8000), 0xAA);
        let mut ram = driver.memory.clone();
        ram[usize::from(driver.symbols["blank_slots"])] = 27;
        let mut cpu = Z80::new();
        cpu.set_pc(0);
        let bus = Bus {
            ram,
            rom,
            bank: 0,
            // Right after a blank.
            cycles: LINE * BLANK,
            lines: LINES[0],
            read: 0,
            address: (0, 0),
            written: 0,
            dac: Vec::new(),
            registers: Vec::new(),
        };
        Console { cpu, bus, places }
    }

    fn run(&mut self, seconds: f64) {
        let end = self.bus.cycles + (seconds * Z80_CLOCK) as u64;
        while self.bus.cycles < end {
            let before = self.bus.read;
            let cycles = self.cpu.execute_instruction(&mut self.bus);
            let waited = |read: u64| (read as f64 * ROM_WAIT) as u64;
            self.bus.cycles += u64::from(cycles) + waited(self.bus.read) - waited(before);
        }
    }

    fn set(&mut self, at: &str, value: u8) {
        self.bus.ram[name(at)] = value;
    }

    fn settings(&mut self, step: f64, volume: u8) {
        let step = (step * 65_536.0) as u32;
        let [low, high, whole, _] = step.to_le_bytes();
        let at = name("M_FRACTION");
        self.bus.ram[at..at + 3].copy_from_slice(&[low, high, whole]);
        self.set("M_PAGE", 0x10 + volume);
    }

    fn strike(&mut self, number: usize, step: f64, volume: u8) {
        let at = name("M_BANK");
        let note = &self.places[number].record[1..14];
        self.bus.ram[at..at + 13].copy_from_slice(note);
        self.settings(step, volume);
        self.set("M_RELEASE", 0);
        self.set("M_STRIKE", 1);
    }

    fn beat(&mut self, number: usize, volume: u8) {
        let at = name("B_BANK");
        let record = &self.places[number].record;
        assert_eq!(record[0], 3, "it is no drum");
        self.bus.ram[at..at + 7].copy_from_slice(&record[1..8]);
        self.set("B_PAGE", 0x10 + volume);
        self.set("B_RELEASE", 0);
        self.set("B_STRIKE", 1);
    }

    fn write(&mut self, half: u8, register: u8, value: u8) {
        let head = self.bus.ram[name("Q_HEAD")];
        let at = name("QUEUE") + usize::from(head);
        for (page, byte) in [half, register, value].into_iter().enumerate() {
            self.bus.ram[at + page * 0x100] = byte;
        }
        self.set("Q_HEAD", head.wrapping_add(1));
    }

    /// What the DAC got since the last time.
    fn heard(&mut self) -> Vec<u8> {
        self.bus.dac.drain(..).map(|(_, value)| value).collect()
    }
}

/// So many samples that count up from 1 to 200, at the rate of the DAC.
fn counting(length: usize, repeat: Option<u32>) -> Sample {
    let value = |i: usize| (i % 200 + 1) as i16;
    Sample {
        samples: (0..length).map(|i| (value(i) - 128) << 8).collect(),
        rate: RATE.ceil() as u32,
        root: PITCH,
        repeat,
        release: 8,
    }
}

/// Where what counts up begins, and how long it does without a mistake.
fn counted(heard: &[u8]) -> (usize, usize) {
    let near = |a: u8, b: usize| usize::from(a).abs_diff(b) <= 2;
    let start = heard.iter().position(|&s| s < 10).expect("it begins");
    let part = &heard[start..];
    // The filter rounds the edges, where it falls from 200 to 1.
    let right = |(i, &s): (usize, &u8)| {
        let phase = i % 200;
        !(12..188).contains(&phase) || near(s, phase + 1)
    };
    let count = part.iter().enumerate().take_while(|&s| right(s)).count();
    (start, count)
}

#[test]
fn the_dac_gets_a_sample_every_slot() {
    let mut console = Console::new(vec![counting(40_000, None)], 100);
    console.run(0.05);
    console.strike(0, 1.0, 15);
    for i in 0..200 {
        console.write(i % 2 * 2, 0x30 + i / 4, i);
    }
    console.run(0.5);
    console.set("M_RELEASE", 1);
    console.run(0.5);
    let times = console.bus.dac.windows(2).map(|w| w[1].0 - w[0].0);
    // It waits for up to two bytes of the ROM.
    let near = u64::from(SLOT)..=u64::from(SLOT) + 7;
    let (even, odd): (Vec<u64>, Vec<u64>) = times.partition(|t| near.contains(t));
    // An interrupt takes a little longer, once a picture, or twice if it came right
    // before `ei`: it lasts a line.
    assert!(odd.len() <= 64 && odd.iter().all(|t| *t < 480), "{odd:?}");
    assert!(even.len() > 10_000);
}

#[test]
fn a_sample_is_played_byte_by_byte_over_banks_and_ends() {
    for length in [500, 40_000, 90_000] {
        let mut console = Console::new(vec![counting(length, None)], 30_000);
        console.run(0.05);
        console.heard();
        console.strike(0, 1.0, 15);
        console.run(length as f64 / 10_000.0 + 0.1);
        let heard = console.heard();
        let (start, count) = counted(&heard);
        assert!(start < 120, "{start} samples late");
        assert!(count + 20 > length, "{count} of {length}");
        assert!(heard[start + length + 20..].iter().all(|&s| s == MIDDLE));
    }
}

#[test]
fn one_that_repeats_goes_on_until_it_is_let_go() {
    let mut console = Console::new(vec![counting(1200, Some(400))], 32_000);
    console.run(0.05);
    console.heard();
    console.strike(0, 1.0, 15);
    console.run(2.0);
    let (_, count) = counted(&console.heard());
    assert!(count > 20_000, "{count}");
    console.set("M_RELEASE", 1);
    assert_falls(&mut console, 256.0);
}

/// The loudest of these.
fn loudest(heard: &[u8]) -> u8 {
    heard.iter().map(|s| s.abs_diff(MIDDLE)).max().unwrap_or(0)
}

/// Checks that what sounds falls by so many decibels a second, and then is silent.
fn assert_falls(console: &mut Console, wanted: f64) {
    console.run(0.02);
    console.heard();
    console.run(0.08);
    let heard = console.heard();
    let (first, last) = (&heard[..200], &heard[heard.len() - 200..]);
    let fallen = 20.0 * (f64::from(loudest(first)) / f64::from(loudest(last))).log10();
    let fall = fallen / (heard.len() - 200) as f64 * RATE;
    // A step of volume is 2 dB, which is as near as it can be.
    assert!(
        (fall / wanted - 1.0).abs() < 0.25,
        "{fall} dB/s, not {wanted}"
    );
    console.run(0.1);
    console.heard();
    console.run(0.1);
    assert_eq!(loudest(&console.heard()), 0);
}

#[test]
fn steps_and_volumes_change_while_it_plays() {
    let mut console = Console::new(vec![counting(1200, Some(400))], 0);
    console.strike(0, 2.5, 15);
    console.run(0.4);
    // How often it begins anew, in all of it: every 200 bytes.
    let cycles = |heard: &[u8]| {
        let starts = heard.windows(2).filter(|w| w[0] >= MIDDLE && w[1] < MIDDLE);
        starts.count() as f64 * 200.0 / heard.len() as f64
    };
    let heard = console.heard();
    let fast = cycles(&heard[200..]);
    assert!((fast - 2.5).abs() < 0.05, "{fast}");
    console.settings(0.25, 5);
    console.set("M_TUNE", 1);
    console.run(1.0);
    let heard = console.heard();
    let slow = cycles(&heard[200..]);
    let loudest = heard[200..].iter().map(|s| s.abs_diff(MIDDLE)).max();
    // Ten steps of volume are 20 dB.
    assert!((11..=14).contains(&loudest.unwrap_or(0)), "{loudest:?}");
    assert!((slow - 0.25).abs() < 0.03, "{slow}");
}

#[test]
fn what_the_68000_writes_gets_to_the_chip_in_order() {
    let mut console = Console::new(vec![counting(1000, None)], 0);
    let mut wanted = Vec::new();
    for round in 0..5 {
        for i in 0..100 {
            let write = (i / 7 % 2 * 2, 0x30 + i, i ^ round);
            console.write(write.0, write.1, write.2);
            wanted.push(write);
        }
        console.run(0.03);
    }
    assert_eq!(console.bus.registers, wanted);
}

#[test]
fn a_new_note_takes_the_place_of_the_last_at_any_time() {
    let samples = vec![counting(70_000, None), counting(1000, Some(200))];
    let mut console = Console::new(samples, 20_000);
    for turn in 0..60 {
        console.strike(turn % 2, 1.0, 15);
        console.run(0.0007 + 0.0031 * (turn * turn % 23) as f64);
    }
    console.strike(1, 1.0, 15);
    console.run(0.02);
    console.heard();
    console.run(0.3);
    let (start, count) = counted(&console.heard());
    assert!(start < 220 && count > 2000, "{start}, {count}");
}

/// The ROM may end anywhere before a sample.
#[test]
fn places_are_within_their_banks() {
    let driver = driver().expect("it assembles");
    for before in [0, 100, 32_500, 32_760, 32_767, 32_768] {
        for (length, repeat, bends) in [
            (1, None, true),
            (1, Some(0), false),
            (200_000, Some(3), false),
            (70_000, None, true),
            (1, None, false),
            (30_000, None, false),
        ] {
            let mut rom = vec![0x55; before];
            let instruments = [Timbre::Sample(counting(length, repeat))];
            let range = NoteRange::of(PITCH);
            let places = place(
                &mut rom,
                &driver,
                &instruments,
                &[Some(NoteRange { bends, ..range })],
            );
            let record = &places[0].record;
            let word = |at: usize| u16::from_le_bytes([record[at], record[at + 1]]);
            let start = usize::from(record[1]) * 0x8000 + usize::from(word(2)) - 0x8000;
            assert!(start >= before && rom.len().is_multiple_of(0x100));
            let banks = (rom.len() - 1) / 0x8000 - start / 0x8000;
            let drum = record[0] == 3;
            let last = if drum { record[4] } else { record[10] };
            assert_eq!(
                last,
                ((rom.len() % 0x8000 + 0x8000) >> 8) as u8
                    * u8::from(!rom.len().is_multiple_of(0x8000))
            );
            if drum {
                assert_eq!((start % 16, banks), (0, 0));
            } else {
                assert_eq!(usize::from(record[9]), banks);
            }
            if repeat.is_some() {
                let round = usize::from(word(7).wrapping_neg());
                assert!((1024..=rom.len() - start).contains(&round) && banks == 0);
            }
        }
    }
}
