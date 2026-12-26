//! Samples on the Mega Drive: the program of the Z80 that plays them, and their data
//! in the ROM, behind everything else.

mod asm;
mod data;
#[cfg(test)]
mod tests;

use std::fmt::Write as _;

use asm::{SLOT, Symbols, assemble};
pub(crate) use data::place;

/// The cycles of the Z80 in a second: a fifteenth of the console's 53.693175 MHz
/// (jgenesis genesis-core/src/timing.rs).
const Z80_CLOCK: f64 = 53_693_175.0 / 15.0;
/// How long the Z80 waits when it reads the ROM, on average (jgenesis
/// genesis-core/src/timing.rs, `record_z80_68k_bus_access`). It reads one byte a slot.
const ROM_WAIT: f64 = 3.3;
/// The cycles of a picture: 262 lines of 228 (jgenesis genesis-core/src/timing.rs).
const PICTURE: f64 = 262.0 * 228.0;
/// Those of them that the driver does not get: an interrupt has 66, and the 68000 stops
/// the Z80 for some 400 of its own cycles while it reads the pads. Together they were
/// measured as 0.41 %. What it writes to the YM2612 comes on top, a fourteenth of this
/// each time.
const LOST: f64 = 243.0;
/// The samples the DAC gets in a second.
pub(crate) const RATE: f64 = Z80_CLOCK / (SLOT as f64 + ROM_WAIT) * (1.0 - LOST / PICTURE);

/// Where things are in the 8 KiB of the Z80. The queue has three pages: which half of
/// the YM2612, the register and the value.
const LAYOUT: [(&str, u16); 29] = [
    ("QUEUE", 0x0A00),
    ("RING", 0x0D00),
    ("SILENCE", 0x0E00),
    ("Q_HEAD", 0x0E80),
    ("Q_TAIL", 0x0E82),
    // What the 68000 says of a note, up to `M_FALL` in the order of its record.
    ("M_BANK", 0x0E90),
    ("M_START", 0x0E91),
    ("M_END", 0x0E93),
    ("M_AFTER", 0x0E94),
    ("M_JUMP", 0x0E96),
    ("M_PARTS", 0x0E98),
    ("M_LAST", 0x0E99),
    ("M_FALL", 0x0E9A),
    ("M_FRACTION", 0x0EA0),
    ("M_STEP", 0x0EA2),
    ("M_PAGE", 0x0EA3),
    ("M_STRIKE", 0x0EA4),
    ("M_TUNE", 0x0EA5),
    ("M_RELEASE", 0x0EA6),
    // And of a drum, up to `B_FALL` in the order of its record.
    ("B_BANK", 0x0EB0),
    ("B_START", 0x0EB1),
    ("B_END", 0x0EB3),
    ("B_FALL", 0x0EB4),
    ("B_PAGE", 0x0EB8),
    ("B_STRIKE", 0x0EB9),
    ("B_TUNE", 0x0EBA),
    ("B_RELEASE", 0x0EBB),
    // Above it is a word that `ex (sp),hl` may use.
    ("STACK", 0x0FFE),
    ("VOLUMES_PAGE", 0x10),
];
/// The end of the driver's own bytes.
const DRIVER_END: usize = 0x0A00;
const SILENCE: usize = 0x0E00;
const VOLUMES: usize = 0x1000;
/// Its parts.
const SOURCES: [(&str, &str); 4] = [
    ("z80.s", include_str!("../../runtime/z80.s")),
    ("z80_ring.s", include_str!("../../runtime/z80_ring.s")),
    ("z80_note.s", include_str!("../../runtime/z80_note.s")),
    ("z80_drum.s", include_str!("../../runtime/z80_drum.s")),
];

/// The byte of a sample that is silence.
const MIDDLE: u8 = 128;

/// What the Z80 has in its memory when it starts, and its names.
pub(crate) struct Driver {
    pub(crate) memory: Vec<u8>,
    symbols: Symbols,
}

/// Puts together the memory of the Z80.
pub(crate) fn driver() -> Result<Driver, String> {
    let mut symbols: Symbols = LAYOUT.map(|(name, at)| (name.to_owned(), at)).into();
    let mut memory = assemble(&SOURCES, &mut symbols)?;
    if memory.len() > DRIVER_END {
        return Err(format!("the driver has {} bytes", memory.len()));
    }
    memory.resize(VOLUMES, 0);
    memory[SILENCE] = MIDDLE;
    memory[usize::from(LAYOUT[4].1) + 1] = (LAYOUT[0].1 >> 8) as u8;
    memory.extend((0..16).flat_map(volume));
    Ok(Driver { memory, symbols })
}

/// What the ring gets for each byte of a sample, at a volume: a number with a sign. As on
/// the other machines, each step is 2 dB.
fn volume(volume: u8) -> impl Iterator<Item = u8> {
    let gain = match volume {
        0 => 0.0,
        _ => 10f64.powf(-f64::from(15 - volume) / 10.0),
    };
    let middle = f64::from(MIDDLE);
    (0..=255u8).map(move |sample| ((f64::from(sample) - middle) * gain).round() as i8 as u8)
}

impl Driver {
    /// The names that the runtime of the 68000 uses, as it sees them.
    pub(crate) fn constants(&self) -> String {
        let mut out = String::new();
        for (name, at) in LAYOUT {
            let _ = writeln!(out, "Z_{name} equ $00A00000+{at}");
        }
        let _ = writeln!(
            out,
            "Z_BLANK_SLOTS equ $00A00000+{}",
            self.symbols["blank_slots"]
        );
        let _ = writeln!(out, "VOLUME_PAGE equ {}", VOLUMES >> 8);
        out
    }
}
