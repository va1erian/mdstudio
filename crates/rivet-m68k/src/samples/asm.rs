//! A small assembler for the Z80 that counts cycles.
//!
//! It knows the instructions that `runtime/z80.s` uses, as the table below spells
//! them. Jumps take as long whether they are taken or not, so the time at a label
//! is that at the jumps to it, and it is an error if they do not agree. For this:
//!
//! - `at <n>` says what the time is, after a jump through a register;
//! - `mark` begins to count anew, for the next `wait`;
//! - `wait <n>` does nothing until then;
//! - `finish` does nothing until it is time to jump to `slot`;
//! - `bank` writes the nine bits of the bank in A.

use std::collections::HashMap;

/// The cycles of a slot.
pub(super) const SLOT: u32 = 336;

/// Instructions: how they are written, their bytes and their cycles (Zilog, "Z80
/// CPU User Manual", "Z80 Instruction Set"). `#` is a byte and `@` an address, which
/// follow the others.
const INSTRUCTIONS: &[(&str, &[u8], u32)] = &[
    ("nop", &[0x00], 4),
    ("di", &[0xF3], 4),
    ("ei", &[0xFB], 4),
    ("im 1", &[0xED, 0x56], 8),
    ("ret", &[0xC9], 10),
    ("push af", &[0xF5], 11),
    ("pop af", &[0xF1], 10),
    ("exx", &[0xD9], 4),
    ("rrca", &[0x0F], 4),
    ("xor a", &[0xAF], 4),
    ("or a", &[0xB7], 4),
    ("inc a", &[0x3C], 4),
    ("dec a", &[0x3D], 4),
    ("inc c", &[0x0C], 4),
    ("inc d", &[0x14], 4),
    ("inc e", &[0x1C], 4),
    ("sub c", &[0x91], 4),
    ("cp e", &[0xBB], 4),
    ("add hl,de", &[0x19], 11),
    ("ld a,c", &[0x79], 4),
    ("ld a,e", &[0x7B], 4),
    ("ld a,h", &[0x7C], 4),
    ("ld a,l", &[0x7D], 4),
    ("ld d,a", &[0x57], 4),
    ("ld e,a", &[0x5F], 4),
    ("ld h,a", &[0x67], 4),
    ("ld l,a", &[0x6F], 4),
    ("ld a,(bc)", &[0x0A], 7),
    ("ld a,(de)", &[0x1A], 7),
    ("ld a,(hl)", &[0x7E], 7),
    ("ld (bc),a", &[0x02], 7),
    ("jp (ix)", &[0xDD, 0xE9], 8),
    ("jp (iy)", &[0xFD, 0xE9], 8),
    ("ld hl,(@)", &[0x2A], 16),
    ("ld de,(@)", &[0xED, 0x5B], 20),
    ("ld ix,(@)", &[0xDD, 0x2A], 20),
    ("ld iy,(@)", &[0xFD, 0x2A], 20),
    ("ld a,(@)", &[0x3A], 13),
    ("ld (@),hl", &[0x22], 16),
    ("ld (@),ix", &[0xDD, 0x22], 20),
    ("ld (@),iy", &[0xFD, 0x22], 20),
    ("ld (@),a", &[0x32], 13),
    ("ld bc,@", &[0x01], 10),
    ("ld de,@", &[0x11], 10),
    ("ld hl,@", &[0x21], 10),
    ("ld sp,@", &[0x31], 10),
    ("ld ix,@", &[0xDD, 0x21], 14),
    ("ld iy,@", &[0xFD, 0x21], 14),
    ("jp nz,@", &[0xC2], 10),
    ("jp z,@", &[0xCA], 10),
    ("jp nc,@", &[0xD2], 10),
    ("jp c,@", &[0xDA], 10),
    ("jp @", &[0xC3], 10),
    ("ld a,#", &[0x3E], 7),
    ("ld d,#", &[0x16], 7),
    ("add a,#", &[0xC6], 7),
    ("adc a,#", &[0xCE], 7),
    ("sbc a,#", &[0xDE], 7),
    ("sub #", &[0xD6], 7),
    ("cp #", &[0xFE], 7),
];

pub(super) type Symbols = HashMap<String, u16>;

/// The cycles so far on the way to where the assembler is.
#[derive(Clone, Copy, Default)]
struct Time {
    slot: u32,
    since_mark: Option<u32>,
}

#[derive(Default)]
struct Pass {
    bytes: Vec<u8>,
    symbols: Symbols,
    /// `None` right after what never goes on to the next line.
    time: Option<Time>,
    /// The cycles at the jumps to labels that are yet to come.
    jumps: HashMap<String, u32>,
    /// Whether every symbol has to be known by now.
    strict: bool,
}

/// Assembles `text` for address 0. `symbols` has what is defined elsewhere, and
/// then the labels and constants too. Errors begin with the line.
pub(super) fn assemble(text: &str, symbols: &mut Symbols) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    for strict in [false, true] {
        let mut pass = Pass {
            symbols: std::mem::take(symbols),
            strict,
            ..Pass::default()
        };
        for (number, line) in text.lines().enumerate() {
            let result = pass.line(line);
            result.map_err(|e| format!("z80.s, line {}: {e}", number + 1))?;
        }
        *symbols = pass.symbols;
        bytes = pass.bytes;
    }
    Ok(bytes)
}

impl Pass {
    fn line(&mut self, line: &str) -> Result<(), String> {
        let mut line = line.split(';').next().unwrap_or_default().trim();
        if let Some((name, value)) = line.split_once(" equ ") {
            let value = self.value(value)?;
            self.symbols.insert(name.trim().into(), value);
            return Ok(());
        }
        if let Some((name, rest)) = line.split_once(':') {
            self.label(name)?;
            line = rest.trim();
        }
        if line.is_empty() {
            return Ok(());
        }
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        match word {
            "org" => {
                let end = usize::from(self.value(rest)?);
                self.bytes.resize(end.max(self.bytes.len()), 0);
            }
            "db" => {
                let value = self.value(rest)?;
                self.bytes.push(value as u8);
            }
            "dw" => {
                let value = self.value(rest)?;
                self.bytes.extend(value.to_le_bytes());
            }
            "at" => {
                self.time = Some(Time {
                    slot: self.value(rest)?.into(),
                    since_mark: None,
                });
            }
            "mark" => self.known_time()?.since_mark = Some(0),
            "wait" => {
                let end = self.value(rest)?.into();
                let time = *self.known_time()?;
                self.idle(end, time.since_mark.unwrap_or(time.slot))?;
            }
            "finish" => {
                let time = self.known_time()?.slot;
                self.idle(SLOT - 10, time)?;
                self.instruction("jp slot")?;
            }
            "bank" => {
                for _ in 0..8 {
                    self.instruction("ld (BANK),a")?;
                    self.instruction("rrca")?;
                }
                self.instruction("xor a")?;
                self.instruction("ld (BANK),a")?;
            }
            _ => self.instruction(line)?,
        }
        Ok(())
    }

    fn known_time(&mut self) -> Result<&mut Time, String> {
        self.time.as_mut().ok_or("the time is not known".into())
    }

    fn label(&mut self, name: &str) -> Result<(), String> {
        self.symbols.insert(name.into(), self.bytes.len() as u16);
        let Some(jumped) = self.jumps.remove(name) else {
            return Ok(());
        };
        let here = self.time.get_or_insert(Time {
            slot: jumped,
            since_mark: None,
        });
        if here.slot != jumped {
            return Err(format!("{} cycles here and {jumped} at a jump", here.slot));
        }
        Ok(())
    }

    /// Waits from the time `now` to `end`.
    fn idle(&mut self, end: u32, now: u32) -> Result<(), String> {
        let left = end
            .checked_sub(now)
            .ok_or(format!("{now} cycles are too many"))?;
        // What 4 does not divide is made up with some of 7, which only change A.
        let sevens = (4 - left % 4) % 4;
        if sevens * 7 > left {
            return Err(format!("{left} cycles cannot be waited for"));
        }
        for _ in 0..sevens {
            self.instruction("ld a,0")?;
        }
        for _ in 0..(left - sevens * 7) / 4 {
            self.instruction("nop")?;
        }
        Ok(())
    }

    fn instruction(&mut self, line: &str) -> Result<(), String> {
        let exact = INSTRUCTIONS.iter().find(|i| i.0 == line);
        let found = exact.map(|i| (i, None)).or_else(|| {
            INSTRUCTIONS.iter().find_map(|i| {
                let (before, after) = i.0.split_once(['#', '@'])?;
                let operand = line.strip_prefix(before)?.strip_suffix(after)?;
                Some((i, Some(operand)))
            })
        });
        let ((form, bytes, cycles), operand) = found.ok_or(format!("what is `{line}`?"))?;
        self.bytes.extend(*bytes);
        if let Some(operand) = operand {
            let value = self.value(operand)?;
            if form.contains('@') {
                self.bytes.extend(value.to_le_bytes());
            } else {
                self.bytes.push(value as u8);
            }
        }
        if let Some(time) = &mut self.time {
            time.slot += cycles;
            time.since_mark = time.since_mark.map(|t| t + cycles);
        }
        if form.starts_with("jp") {
            self.jump(form, operand)?;
        }
        Ok(())
    }

    fn jump(&mut self, form: &str, to: Option<&str>) -> Result<(), String> {
        if let (Some(to), Some(time)) = (to, self.time)
            && to != "slot"
        {
            let before = self.jumps.insert(to.into(), time.slot);
            if before.is_some_and(|before| before != time.slot) {
                return Err(format!("two jumps to `{to}` at different times"));
            }
        }
        // Without a condition, it does not go on here.
        if !form.contains(",") {
            self.time = None;
        }
        Ok(())
    }

    /// A sum of numbers and symbols, or its low (`<`) or high (`>`) byte.
    fn value(&self, text: &str) -> Result<u16, String> {
        let text = text.trim();
        if let Some(rest) = text.strip_prefix('<') {
            return Ok(self.value(rest)? & 0xFF);
        }
        if let Some(rest) = text.strip_prefix('>') {
            return Ok(self.value(rest)? >> 8);
        }
        if let Some((left, right)) = text.rsplit_once('+') {
            return Ok(self.value(left)?.wrapping_add(self.value(right)?));
        }
        if let Some((left, right)) = text.rsplit_once('-') {
            return Ok(self.value(left)?.wrapping_sub(self.value(right)?));
        }
        let number = match text.strip_prefix('$') {
            Some(digits) => u16::from_str_radix(digits, 16).ok(),
            None => text.parse().ok(),
        };
        let value = number.or_else(|| self.symbols.get(text).copied());
        match value {
            Some(value) => Ok(value),
            None if self.strict => Err(format!("there is no `{text}`")),
            None => Ok(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(text: &str) -> Result<Vec<u8>, String> {
        assemble(text, &mut Symbols::from([("slot".into(), 0x1234)]))
    }

    #[test]
    fn instructions_and_operands_become_bytes() {
        let text =
            "K equ $10\n ld a,(K+2) ; why\nhere: ld hl,here\n adc a,>here-4\n jp (ix)\n db 7";
        let made = [0x3A, 0x12, 0, 0x21, 3, 0, 0xCE, 0xFF, 0xDD, 0xE9, 7];
        assert_eq!(bytes(text), Ok(made.to_vec()));
    }

    #[test]
    fn all_paths_take_as_long() {
        let made = bytes("at 300\n or a\n jp z,other\n finish\nother: nop\n finish").expect("text");
        // 314 cycles, so there are 12 to wait and then 8.
        assert_eq!(made.len(), 1 + 3 + 3 + 3 + 1 + 2 + 3);
        for (text, part) in [
            ("at 320\n or a\n or a\n finish", "too many"),
            ("at 5\n jp z,a\n nop\na: nop", "at a jump"),
            ("at 5\n jp z,a\n jp z,a\na: nop", "different times"),
            ("at 0\n wait 5", "cannot be waited"),
            ("finish", "not known"),
            ("ld b,c", "what is"),
            ("ld a,(q)", "no `q`"),
        ] {
            let problem = bytes(text).expect_err(text);
            assert!(problem.contains(part), "{text}: {problem}");
        }
    }
}
