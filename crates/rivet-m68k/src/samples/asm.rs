//! A small assembler for the Z80 that counts cycles.
//!
//! It knows the instructions that `runtime/z80*.s` use, as the table below spells
//! them. The time at a label is that at the jumps to it, and it is an error if they
//! do not agree. For this:
//!
//! - `at <n>` says what the time is, after a jump through a register;
//! - `mark` begins to count anew, for the next `wait`;
//! - `wait <n>` does nothing until then;
//! - `finish` does nothing until it is time to jump to `slot`, or with a number until
//!   that is so once as many bytes of the ROM have been waited for;
//! - `bank` writes the nine bits of the bank in A.

use std::collections::HashMap;

use super::ROM_WAIT;

/// The cycles of a slot.
pub(super) const SLOT: u32 = 336;

/// Instructions: how they are written, their bytes and their cycles (Zilog, "Z80
/// CPU User Manual", "Z80 Instruction Set"). `#` is a byte, `@` an address and `%` one
/// that is near, which follow the others. A `jr` takes [`TAKEN`] more if it jumps.
const INSTRUCTIONS: &[(&str, &[u8], u32)] = &[
    ("nop", &[0x00], 4),
    ("di", &[0xF3], 4),
    ("ei", &[0xFB], 4),
    ("im 1", &[0xED, 0x56], 8),
    ("ret", &[0xC9], 10),
    ("push af", &[0xF5], 11),
    ("pop af", &[0xF1], 10),
    ("exx", &[0xD9], 4),
    ("ex (sp),hl", &[0xE3], 19),
    ("rrca", &[0x0F], 4),
    ("rla", &[0x17], 4),
    ("rrc e", &[0xCB, 0x0B], 8),
    ("xor a", &[0xAF], 4),
    ("or a", &[0xB7], 4),
    ("inc a", &[0x3C], 4),
    ("dec a", &[0x3D], 4),
    ("inc c", &[0x0C], 4),
    ("inc d", &[0x14], 4),
    ("inc e", &[0x1C], 4),
    ("inc h", &[0x24], 4),
    ("inc l", &[0x2C], 4),
    ("inc hl", &[0x23], 6),
    ("add a,e", &[0x83], 4),
    ("sbc a,a", &[0x9F], 4),
    ("sub c", &[0x91], 4),
    ("cp e", &[0xBB], 4),
    ("add hl,de", &[0x19], 11),
    ("ld a,c", &[0x79], 4),
    ("ld a,e", &[0x7B], 4),
    ("ld a,h", &[0x7C], 4),
    ("ld a,l", &[0x7D], 4),
    ("ld c,a", &[0x4F], 4),
    ("ld d,a", &[0x57], 4),
    ("ld e,a", &[0x5F], 4),
    ("ld h,a", &[0x67], 4),
    ("ld l,a", &[0x6F], 4),
    ("ld a,i", &[0xED, 0x57], 9),
    ("ld i,a", &[0xED, 0x47], 9),
    ("ld e,(hl)", &[0x5E], 7),
    ("ld (hl),h", &[0x74], 7),
    ("ld a,(bc)", &[0x0A], 7),
    ("ld a,(de)", &[0x1A], 7),
    ("ld (bc),a", &[0x02], 7),
    ("jp (ix)", &[0xDD, 0xE9], 8),
    ("jp (iy)", &[0xFD, 0xE9], 8),
    ("ld hl,(@)", &[0x2A], 16),
    ("ld de,(@)", &[0xED, 0x5B], 20),
    ("ld iy,(@)", &[0xFD, 0x2A], 20),
    ("ld a,(@)", &[0x3A], 13),
    ("ld (@),hl", &[0x22], 16),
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
    ("jp pe,@", &[0xEA], 10),
    ("jp @", &[0xC3], 10),
    ("jr nz,%", &[0x20], 7),
    ("jr z,%", &[0x28], 7),
    ("jr c,%", &[0x38], 7),
    ("ld a,#", &[0x3E], 7),
    ("ld d,#", &[0x16], 7),
    ("ld h,#", &[0x26], 7),
    ("add a,#", &[0xC6], 7),
    ("adc a,#", &[0xCE], 7),
    ("sbc a,#", &[0xDE], 7),
    ("sub #", &[0xD6], 7),
    ("cp #", &[0xFE], 7),
    ("and #", &[0xE6], 7),
    ("xor #", &[0xEE], 7),
];
/// What a `jr` takes longer when it jumps.
const TAKEN: u32 = 5;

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
    /// The cycles at the jumps to labels that are yet to come, and at labels that were.
    jumps: HashMap<String, u32>,
    labels: HashMap<String, u32>,
    /// Whether every symbol has to be known by now.
    strict: bool,
}

/// Assembles `files`, a name and a text each, one behind the other for address 0.
/// `symbols` has what is defined elsewhere, and then the labels and constants too.
/// Errors begin with the file and the line.
pub(super) fn assemble(files: &[(&str, &str)], symbols: &mut Symbols) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    for strict in [false, true] {
        let mut pass = Pass {
            symbols: std::mem::take(symbols),
            strict,
            ..Pass::default()
        };
        for (file, text) in files {
            for (number, line) in text.lines().enumerate() {
                let result = pass.line(line);
                result.map_err(|e| format!("{file}, line {}: {e}", number + 1))?;
            }
        }
        *symbols = pass.symbols;
        bytes = pass.bytes;
    }
    Ok(bytes)
}

/// How often `ex (sp),hl`, `ld a,0` and `nop` do nothing for so many cycles: 19, 7 and 4
/// each. The first is the shortest for its time, and twice it changes nothing; the
/// second only changes A.
fn idling(cycles: u32) -> Option<(u32, u32, u32)> {
    (0..=cycles / 38).rev().find_map(|pairs| {
        let left = cycles - pairs * 38;
        let sevens = (4 - left % 4) % 4;
        let nops = left.checked_sub(sevens * 7)? / 4;
        Some((pairs * 2, sevens, nops))
    })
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
                let read = if rest.is_empty() {
                    0
                } else {
                    self.value(rest)?
                };
                let waits = (f64::from(read) * ROM_WAIT).round() as u32;
                let time = self.known_time()?.slot;
                self.idle(SLOT - 10 - waits, time)?;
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
        if let Some(jumped) = self.jumps.remove(name) {
            let here = self.time.get_or_insert(Time {
                slot: jumped,
                since_mark: None,
            });
            if here.slot != jumped {
                return Err(format!("{} cycles here and {jumped} at a jump", here.slot));
            }
        }
        if let Some(time) = self.time {
            self.labels.insert(name.into(), time.slot);
        }
        Ok(())
    }

    /// Waits from the time `now` to `end`.
    fn idle(&mut self, end: u32, now: u32) -> Result<(), String> {
        let left = end
            .checked_sub(now)
            .ok_or(format!("{now} cycles are too many"))?;
        let (swaps, sevens, nops) =
            idling(left).ok_or(format!("{left} cycles cannot be waited for"))?;
        for (count, line) in [(swaps, "ex (sp),hl"), (sevens, "ld a,0"), (nops, "nop")] {
            for _ in 0..count {
                self.instruction(line)?;
            }
        }
        Ok(())
    }

    fn instruction(&mut self, line: &str) -> Result<(), String> {
        let exact = INSTRUCTIONS.iter().find(|i| i.0 == line);
        let found = exact.map(|i| (i, None)).or_else(|| {
            INSTRUCTIONS.iter().find_map(|i| {
                let (before, after) = i.0.split_once(['#', '@', '%'])?;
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
            } else if form.contains('%') {
                let far = i32::from(value) - (self.bytes.len() as i32 + 1);
                let near = i8::try_from(far);
                if self.strict && near.is_err() {
                    return Err(format!("`{operand}` is {far} bytes away"));
                }
                self.bytes.push(near.unwrap_or(0) as u8);
            } else {
                self.bytes.push(value as u8);
            }
        }
        if let Some(time) = &mut self.time {
            time.slot += cycles;
            time.since_mark = time.since_mark.map(|t| t + cycles);
        }
        if form.starts_with("jp") {
            self.jump(form, operand, 0)?;
        } else if form.starts_with("jr") {
            self.jump(form, operand, TAKEN)?;
        }
        Ok(())
    }

    /// A jump that takes `longer` than going on.
    fn jump(&mut self, form: &str, to: Option<&str>, longer: u32) -> Result<(), String> {
        if let (Some(to), Some(time)) = (to, self.time)
            && to != "slot"
        {
            let then = time.slot + longer;
            let before = match self.labels.get(to) {
                Some(label) => Some(*label),
                None => self.jumps.insert(to.into(), then),
            };
            if before.is_some_and(|before| before != then) {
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
        assemble(
            &[("a.s", text)],
            &mut Symbols::from([("slot".into(), 0x1234)]),
        )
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
        // One that jumps back, and one that takes 5 cycles for it.
        let near = "at 0\n jr z,far\n nop\n ld a,0\nfar: nop";
        assert_eq!(
            bytes(near).map(|_| ()),
            Err("a.s, line 5: 18 cycles here and 12 at a jump".into())
        );
        let near = bytes("at 0\n jr z,far\n jp slot\nfar: nop");
        assert_eq!(near, Ok(vec![0x28, 3, 0xC3, 0x34, 0x12, 0]));
        for (text, part) in [
            ("at 320\n or a\n or a\n finish", "too many"),
            ("at 5\n jp z,a\n nop\na: nop", "at a jump"),
            ("at 5\n jp z,a\n jp z,a\na: nop", "different times"),
            ("at 0\n wait 5", "cannot be waited"),
            ("at 5\n jr z,a\n nop\n nop\na: nop", "at a jump"),
            ("at 5\na: nop\n jp z,a", "different times"),
            ("at 320\n finish 2", "too many"),
            ("at 5\n jr z,a\n org 200\n at 17\na: nop", "bytes away"),
            ("finish", "not known"),
            ("ld b,c", "what is"),
            ("ld a,(q)", "no `q`"),
        ] {
            let problem = bytes(text).expect_err(text);
            assert!(problem.contains(part), "{text}: {problem}");
        }
    }
}
