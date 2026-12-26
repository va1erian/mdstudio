//! The file a host keeps a game's saved memory in.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The folder for the saves of games whose own folder cannot be written.
const FOLDER: &str = "Rivet games";

/// A file with what a game saved, in the first of some places that takes it.
#[derive(Clone, Debug)]
pub struct SaveFile {
    places: Vec<PathBuf>,
}

impl SaveFile {
    /// The file `path`.
    pub fn at(path: impl Into<PathBuf>) -> SaveFile {
        SaveFile {
            places: vec![path.into()],
        }
    }

    /// `<program>.sav` beside a program, or in the user's folder for the data of
    /// programs when that cannot be written.
    pub fn beside(program: &Path) -> SaveFile {
        let beside = program.with_extension("sav");
        let own = data_folder().zip(beside.file_name());
        let own = own.map(|(folder, name)| folder.join(FOLDER).join(name));
        SaveFile {
            places: std::iter::once(beside).chain(own).collect(),
        }
    }

    /// What was saved last, if anything was.
    pub fn read(&self) -> Option<Vec<u8>> {
        let written = |path: &PathBuf| -> io::Result<SystemTime> { path.metadata()?.modified() };
        let there = self.places.iter().filter(|path| path.is_file());
        // The place may have changed since: a folder can become read-only.
        let newest = there.max_by_key(|path| written(path).unwrap_or(SystemTime::UNIX_EPOCH));
        std::fs::read(newest?).ok()
    }

    /// Keeps `saved`, the result of [`Machine::take_save`](crate::Machine::take_save).
    ///
    /// # Errors
    ///
    /// When no place takes it, for people.
    pub fn keep(&self, saved: Option<Vec<u8>>) -> Result<(), String> {
        let Some(bytes) = saved else { return Ok(()) };
        let mut problem = Ok(());
        for place in &self.places {
            match replace(place, &bytes) {
                Ok(()) => return Ok(()),
                Err(e) => problem = Err(format!("cannot save to {}: {e}", place.display())),
            }
        }
        problem
    }
}

/// Writes a file whole or not at all: the old one stays until the new one is there.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("sav.new");
    std::fs::write(&new, bytes)?;
    std::fs::rename(&new, path)
}

/// Where programs keep the data of the user.
fn data_folder() -> Option<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        folder("APPDATA")
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        folder("XDG_DATA_HOME").or_else(|| folder("HOME").map(|home| home.join(".local/share")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_goes_to_the_first_place_that_takes_it() {
        let root = std::env::temp_dir().join(format!("rivet-saved-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        // A file where the folder should be: nothing can be written in there.
        std::fs::write(root.join("blocked"), "").unwrap();
        let good = root.join("deep/game.sav");
        let file = SaveFile {
            places: vec![root.join("blocked/game.sav"), good.clone()],
        };
        assert_eq!(file.read(), None);
        assert_eq!(file.keep(None), Ok(()));
        assert!(!good.exists());
        for bytes in [vec![1, 2, 3], vec![4]] {
            assert_eq!(file.keep(Some(bytes.clone())), Ok(()));
            assert_eq!(file.read(), Some(bytes));
        }
        assert_eq!(std::fs::read_dir(root.join("deep")).unwrap().count(), 1);
        let nowhere = SaveFile::at(root.join("blocked/game.sav"));
        let problem = nowhere.keep(Some(vec![1])).unwrap_err();
        assert!(problem.contains("game.sav"), "{problem}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_exported_game_saves_beside_itself_first() {
        let file = SaveFile::beside(Path::new("games/storm.exe"));
        assert_eq!(file.places[0], Path::new("games/storm.sav"));
        assert!(
            file.places[1..]
                .iter()
                .all(|p| p.ends_with("Rivet games/storm.sav"))
        );
    }
}
