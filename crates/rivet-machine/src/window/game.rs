//! The machine being played: its steps, its sound and why it stopped.

use super::message;
use crate::audio::Audio;
use crate::{Button, Machine, MachineError, Pad, SaveFile};

/// A screen that stays until Start has been pressed and let go.
struct Notice {
    picture: Vec<u8>,
    pressed: bool,
}

/// A machine and what becomes of its output, independent of any window.
pub(super) struct Game {
    machine: Box<dyn Machine>,
    sound: Option<Audio>,
    samples: Vec<[f32; 2]>,
    saves: Option<SaveFile>,
    /// What the player is to read before the game begins.
    notice: Option<Notice>,
    /// Why the machine stopped, and the picture that says so.
    stopped: Option<(MachineError, Vec<u8>)>,
}

impl Game {
    /// A game about to start, with what it saved before.
    pub(super) fn new(
        mut machine: Box<dyn Machine>,
        sound: Option<Audio>,
        mut saves: Option<SaveFile>,
    ) -> Game {
        let found = saves.as_mut().map(SaveFile::read).unwrap_or_default();
        if let Some(bytes) = &found.saved {
            machine.insert_save(bytes);
        }
        let notice = found.problem.map(|problem| {
            eprintln!("{problem}");
            Notice {
                picture: message::unread(machine.size(), &problem, found.saved.is_some()),
                pressed: false,
            }
        });
        Game {
            machine,
            sound,
            samples: Vec::new(),
            saves,
            notice,
            stopped: None,
        }
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    /// Runs one frame unless the machine has stopped. Returns the reason if it
    /// stopped just now.
    pub(super) fn step(&mut self, pads: [Pad; 2]) -> Option<&MachineError> {
        if self.stopped.is_some() || self.waits(pads) {
            return None;
        }
        let outcome = self.machine.step(pads);
        for line in self.machine.take_log() {
            println!("{line}");
        }
        self.machine.take_audio(&mut self.samples);
        if let Some(sound) = &self.sound {
            sound.push(&self.samples);
        }
        self.samples.clear();
        self.keep_save();
        let error = outcome.err()?;
        let shown = message::stopped(self.machine.size(), &error.to_string());
        Some(&self.stopped.insert((error, shown)).0)
    }

    /// Whether a notice still holds the game back. The press that ends it is not
    /// the game's.
    fn waits(&mut self, pads: [Pad; 2]) -> bool {
        let Some(notice) = &mut self.notice else {
            return false;
        };
        let held = pads.iter().any(|pad| pad.held(Button::Start));
        if notice.pressed && !held {
            self.notice = None;
        } else {
            notice.pressed |= held;
        }
        true
    }

    /// Whether the picture is a message rather than the game's.
    pub(super) fn shows_message(&self) -> bool {
        self.notice.is_some() || self.stopped.is_some()
    }

    fn keep_save(&mut self) {
        let saved = self.machine.take_save();
        if let Some(saves) = &mut self.saves
            && let Err(problem) = saves.keep(saved)
        {
            eprintln!("{problem}");
        }
    }

    /// Starts the program again; a stopped machine stays stopped.
    pub(super) fn reset(&mut self) {
        if self.stopped.is_none() {
            self.machine.reset();
        }
    }

    /// The machine's picture, or the one saying why it stopped.
    pub(super) fn picture(&self) -> &[u8] {
        match (&self.stopped, &self.notice) {
            (Some((_, message)), _) => message,
            (None, Some(notice)) => &notice.picture,
            (None, None) => self.machine.picture(),
        }
    }

    /// Ends the game: writes what it saved last, which some machines hand over only
    /// when they are reset.
    pub(super) fn close(&mut self) {
        // A game that never began has saved nothing, whatever its machine says.
        if self.notice.is_some() {
            return;
        }
        self.machine.reset();
        let saved = self.machine.take_save();
        if let Some(saves) = &mut self.saves
            && let Err(problem) = saves.finish(saved)
        {
            eprintln!("{problem}");
        }
    }

    /// The machine's failure, if it had one.
    pub(super) fn into_result(self) -> Result<(), MachineError> {
        self.stopped.map_or(Ok(()), |(error, _)| Err(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts its starts in what it saves, and like an emulator hands that over late.
    struct Counter {
        saved: Vec<u8>,
        ready: bool,
        picture: Vec<u8>,
    }

    impl Machine for Counter {
        fn size(&self) -> (u32, u32) {
            (64, 32)
        }

        fn step(&mut self, _: [Pad; 2]) -> Result<(), MachineError> {
            self.saved[0] += 1;
            Ok(())
        }

        fn picture(&self) -> &[u8] {
            &self.picture
        }

        fn take_audio(&mut self, _: &mut Vec<[f32; 2]>) {}

        fn reset(&mut self) {
            self.ready = true;
        }

        fn insert_save(&mut self, bytes: &[u8]) {
            self.saved = bytes.to_vec();
        }

        fn take_save(&mut self) -> Option<Vec<u8>> {
            std::mem::take(&mut self.ready).then(|| self.saved.clone())
        }
    }

    #[test]
    fn a_closed_window_leaves_the_last_save_for_the_next() {
        let path = std::env::temp_dir().join(format!("rivet-game-{}.sav", std::process::id()));
        for runs in 1..=3 {
            let machine = Counter {
                saved: vec![0],
                ready: false,
                picture: vec![0; 64 * 32 * 4],
            };
            let saves = Some(SaveFile::at(&path));
            let mut game = Game::new(Box::new(machine), None, saves);
            game.step([Pad::default(); 2]);
            game.close();
            assert_eq!(game.into_result(), Ok(()));
            assert_eq!(std::fs::read(&path).unwrap(), [runs]);
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_game_waits_until_an_unread_save_has_been_heard_of() {
        let path = std::env::temp_dir().join(format!("rivet-notice-{}.sav", std::process::id()));
        // A folder in the place of the file cannot be read.
        std::fs::create_dir_all(&path).unwrap();
        let counter = || {
            Box::new(Counter {
                saved: vec![0],
                ready: false,
                picture: vec![0; 64 * 32 * 4],
            })
        };
        let start = {
            let mut pad = Pad::default();
            pad.set(Button::Start, true);
            [pad, Pad::default()]
        };
        let released = [Pad::default(); 2];

        // Closed at the notice, nothing is written or even tried.
        let mut game = Game::new(counter(), None, Some(SaveFile::at(&path)));
        assert!(game.shows_message());
        game.close();
        assert!(path.is_dir());

        let mut game = Game::new(counter(), None, Some(SaveFile::at(&path)));
        std::fs::remove_dir(&path).unwrap();
        for pads in [released, start, start] {
            game.step(pads);
            assert!(game.shows_message());
        }
        assert!(!path.exists(), "no frame has run");
        game.step(released);
        assert!(!game.shows_message());
        game.step(released);
        game.close();
        assert_eq!(std::fs::read(&path).unwrap(), [1]);
        std::fs::remove_file(&path).unwrap();
    }

    /// Works for one frame, then fails.
    struct Fragile {
        frames: u32,
        picture: Vec<u8>,
    }

    impl Machine for Fragile {
        fn size(&self) -> (u32, u32) {
            (64, 32)
        }

        fn step(&mut self, _: [Pad; 2]) -> Result<(), MachineError> {
            self.frames += 1;
            if self.frames > 1 {
                return Err(MachineError(format!("broke in frame {}", self.frames)));
            }
            Ok(())
        }

        fn picture(&self) -> &[u8] {
            &self.picture
        }

        fn take_audio(&mut self, _: &mut Vec<[f32; 2]>) {}

        fn reset(&mut self) {
            self.frames = 0;
        }
    }

    #[test]
    fn a_failure_is_shown_once_and_returned_at_the_end() {
        let picture = vec![7; 64 * 32 * 4];
        let machine = Fragile {
            frames: 0,
            picture: picture.clone(),
        };
        let mut game = Game::new(Box::new(machine), None, None);
        assert_eq!(game.step([Pad::default(); 2]), None);
        assert_eq!(game.picture(), picture);
        let reason = game.step([Pad::default(); 2]).cloned();
        assert_eq!(reason, Some(MachineError("broke in frame 2".into())));
        assert_ne!(game.picture(), picture);
        game.reset();
        assert_eq!(game.step([Pad::default(); 2]), None);
        assert!(game.shows_message());
        assert_eq!(game.into_result().err(), reason);
    }
}
