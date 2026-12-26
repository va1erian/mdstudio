//! Building small programs for the tests that compare machines.

use rivet_machine::Machine;
use rivet_project::{Game, MANIFEST, Manifest, Project, Target, Unsaved};

/// Builds `source` as the program of the project in `tests/data`, with
/// `files` in place of the ones on disk, the manifest among them. Sounds go in
/// `src/sound.snd`.
pub fn machine(source: &str, files: &Unsaved, target: Target) -> Box<dyn Machine> {
    game(source, files, target).machine().expect("it loads")
}

/// The project in `tests/data`, with the manifest among `files` if there is one.
pub fn project(files: &Unsaved) -> Project {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut project = Project::open(root).expect("a manifest");
    if let Some(text) = files.get(MANIFEST) {
        let text = String::from_utf8_lossy(text);
        project.manifest = Manifest::parse(&text).expect("a manifest");
    }
    project
}

/// The game that [`machine`] runs.
pub fn game(source: &str, files: &Unsaved, target: Target) -> Game {
    let mut unsaved = files.clone();
    unsaved.insert("src/main.rv".into(), source.into());
    let program = project(files)
        .check(target, &unsaved)
        .unwrap_or_else(|problems| {
            let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
            panic!("{}", lines.join("\n"))
        });
    Game::build(&program).expect("it fits")
}
