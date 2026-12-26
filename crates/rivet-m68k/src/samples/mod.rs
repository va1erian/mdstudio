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
/// Those of them that the driver does not get: an interrupt has 70, and the 68000 stops
/// the Z80 for some 400 of its own cycles while it reads the pads. Together they were
/// measured as 0.43 %. What it writes to the YM2612 comes on top, a fourteenth of this
/// each time.
const LOST: f64 = 255.0;
/// The samples the DAC gets in a second.
pub(crate) const RATE: f64 = Z80_CLOCK / (SLOT as f64 + ROM_WAIT) * (1.0 - LOST / PICTURE);

/// Where things are in the 8 KiB of the Z80. The queue has three pages: which half of
/// the YM2612, the register and the value.
const LAYOUT: [(&str, u16); 22] = [
    ("QUEUE", 0x0A00),
    ("RING", 0x0D00),
    ("SILENCE", 0x0E00),
    ("Q_HEAD", 0x0E80),
    ("Q_TAIL", 0x0E82),
    // What the 68000 says of a note, up to `M_FALL` in the order of its record.
    ("M_BANK", 0x0E90),
    ("M_START", 0x0E91),
    ("M_JUMP", 0x0E93),
    ("M_LAST", 0x0E95),
    ("M_AFTER", 0x0E97),
    ("M_PARTS", 0x0E99),
    ("M_FALL", 0x0E9A),
    ("M_FRACTION", 0x0EA0),
    ("M_STEP", 0x0EA2),
    ("M_PAGE", 0x0EA3),
    ("M_STRIKE", 0x0EA4),
    ("M_TUNE", 0x0EA5),
    ("M_RELEASE", 0x0EA6),
    ("STACK", 0x1000),
    ("VOLUMES_PAGE", 0x10),
    // The samples that are silence, and from their end back to their beginning.
    ("SILENCE_LENGTH", SILENCE as u16),
    ("SILENCE_JUMP", (SILENCE as u16).wrapping_neg()),
];
/// The end of the driver's own bytes.
const DRIVER_END: usize = 0x0A00;
const RING: usize = 0x0D00;
const SILENCE_AT: usize = 0x0E00;
const VOLUMES: usize = 0x1000;
const SILENCE: usize = 64;

/// The value of the DAC that is silence.
const MIDDLE: u8 = 128;
/// The bytes after a sample that mark its end: a step is below this.
const END: usize = 4;

/// What the Z80 has in its memory when it starts, and its names.
pub(crate) struct Driver {
    pub(crate) memory: Vec<u8>,
    symbols: Symbols,
}

/// Puts together the memory of the Z80.
pub(crate) fn driver() -> Result<Driver, String> {
    let mut symbols: Symbols = LAYOUT.map(|(name, at)| (name.to_owned(), at)).into();
    let mut memory = assemble(include_str!("../../runtime/z80.s"), &mut symbols)?;
    if memory.len() > DRIVER_END {
        return Err(format!("the driver has {} bytes", memory.len()));
    }
    memory.resize(VOLUMES, 0);
    memory[RING..RING + 0x100].fill(MIDDLE);
    memory[SILENCE_AT..SILENCE_AT + SILENCE].fill(MIDDLE);
    memory[usize::from(LAYOUT[4].1) + 1] = (LAYOUT[0].1 >> 8) as u8;
    memory.extend((0..16).flat_map(volume));
    Ok(Driver { memory, symbols })
}

/// What the DAC gets for each byte of a sample, at a volume: as on the other
/// machines, each step is 2 dB.
fn volume(volume: u8) -> impl Iterator<Item = u8> {
    let gain = match volume {
        0 => 0.0,
        _ => 10f64.powf(-f64::from(15 - volume) / 10.0),
    };
    let middle = f64::from(MIDDLE);
    (0..=255u8).map(move |sample| ((f64::from(sample) - middle) * gain + middle).round() as u8)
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
