//! The memory that outlasts the program.

use rivet_mir::SAVE_BYTES;

/// [`SAVE_BYTES`] bytes, and whether they changed since they were last taken.
pub(super) struct Saved {
    bytes: Vec<u8>,
    changed: bool,
}

impl Default for Saved {
    fn default() -> Saved {
        Saved {
            bytes: vec![0; SAVE_BYTES],
            changed: false,
        }
    }
}

impl Saved {
    /// Memory with `bytes` in it; new memory if they are not of its size.
    pub fn holding(bytes: &[u8]) -> Saved {
        let mut saved = Saved::default();
        if bytes.len() == SAVE_BYTES {
            saved.bytes.copy_from_slice(bytes);
        }
        saved
    }

    pub fn read(&self, at: usize) -> i32 {
        i32::from(self.bytes[at % SAVE_BYTES])
    }

    pub fn write(&mut self, at: usize, value: u8) {
        self.bytes[at % SAVE_BYTES] = value;
        self.changed = true;
    }

    /// The bytes, if they changed since the last call.
    pub fn take(&mut self) -> Option<Vec<u8>> {
        std::mem::take(&mut self.changed).then(|| self.bytes.clone())
    }
}
