//! Walking keeps 60 frames a second on the consoles, and standing leaves time to spare.
//!
//! `cargo test -p rivet-project --test emberfall pace -- --nocapture` prints what was
//! measured.

use rivet_machine::{Machine, Pad};
use rivet_project::Target;

use super::saves::HEAD;
use super::{game, main_file};

/// A walk that scrolls all the way.
struct Walk {
    area: &'static str,
    /// What happened before, and where the walk begins.
    opening: &'static str,
    /// Directions of `enum Dir`, each with a number of cells.
    legs: &'static [(&'static str, i32)],
}

/// Along the road over the bridge, and between the hills and the pier.
const WORLD: Walk = Walk {
    area: "World",
    opening: "set(Flag::BanditBeaten); enter_area(Area::World, 23, 26, Dir::Down);",
    legs: &[("Right", 20), ("Left", 20), ("Down", 20), ("Up", 20)],
};

const VILLAGE: Walk = Walk {
    area: "Village",
    opening: "enter_area(Area::Village, 21, 17, Dir::Down);",
    legs: &[("Down", 10), ("Up", 10)],
};

/// With the fire in the brazier, which some tiles are drawn differently for.
const LIT_VILLAGE: Walk = Walk {
    area: "lit Village",
    opening: "set(Flag::FlameBack); set(Flag::NewsHeard); set(Flag::HasBoat);
        enter_area(Area::Village, 21, 17, Dir::Down);",
    legs: &[("Down", 10), ("Up", 10)],
};

const CASTLE: Walk = Walk {
    area: "Castle",
    opening: "enter_area(Area::Castle, 14, 9, Dir::Down);",
    legs: &[("Down", 10), ("Up", 10)],
};

/// No area at all: an empty frame, which is what there is to spend.
const NOWHERE: Walk = Walk {
    area: "no area",
    opening: "",
    legs: &[],
};

/// What a saved game begins with: `__SAVE_MARK` in `prelude/save.rv`.
const MARK: [u8; 2] = 0x5652_u16.to_le_bytes();

/// The game with the declarations of `pace.rv`, a walk for it, and the largest party
/// there is, which nobody attacks.
fn walking(target: Target, walk: &Walk) -> Box<dyn Machine> {
    let legs = walk.legs.iter();
    let dirs: String = legs.clone().map(|(d, _)| format!("Dir::{d}, ")).collect();
    let cells: String = legs.map(|(_, cells)| format!("{cells}, ")).collect();
    // The tables have an element more than there are legs, as none can be empty.
    let opening = format!(
        "{}
        let LEGS: u16 = {};
        let LEG_DIRS: [Dir; LEGS + 1] = [{dirs}Dir::Down];
        let LEG_CELLS: [i16; LEGS + 1] = [{cells}0];
        fn opening() {{
            party.size = 3;
            for i in 0..15 {{ hero.stats[i] = 11; }}
            for i in 0..3 {{ ready(i); }}
            set(Flag::MetCaptain);
            set(Flag::TrustWon);
            set(Flag::QuestGiven);
            peace = 30000;
            {}
            lights_on();
        }}
        fn first_opening() {{",
        include_str!("pace.rv"),
        walk.legs.len(),
        walk.opening,
    );
    game(target, main_file().replace("fn opening() {", &opening))
}

fn run(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step_unseen([Pad(0); 2]).expect("it runs");
    }
}

/// The late frames of each leg, and the turns of an empty loop that then fit into a frame.
fn measured(target: Target, walk: &Walk) -> (Vec<i16>, i16) {
    let mut machine = walking(target, walk);
    for _ in 0..100 {
        run(machine.as_mut(), 60);
        // The first that a Super Nintendo hands over is its new memory.
        let saved = machine.take_save();
        let Some(first) = saved.filter(|saved| saved.starts_with(&MARK)) else {
            continue;
        };
        // A machine may hand its memory over in the middle of what the game writes.
        run(machine.as_mut(), 60);
        machine.reset();
        let saved = machine.take_save().unwrap_or(first);
        let words = saved[HEAD..].chunks(2).take(walk.legs.len() + 1);
        let mut found: Vec<i16> = words.map(|w| i16::from_le_bytes([w[0], w[1]])).collect();
        let free = found.pop().expect("it comes last");
        return (found, free);
    }
    panic!("{} in {}: nothing told", target.title(), walk.area);
}

/// Walks, and allows this many late frames in all. While the party then stands, at least
/// so many percent of a frame have to be free.
fn keeps_pace(target: Target, walk: &Walk, most_late: i16, least_free: i32) {
    let (_, whole) = measured(target, &NOWHERE);
    let (late, free) = measured(target, walk);
    let percent = i32::from(free) * 100 / i32::from(whole);
    let place = format!("{} in {}", target.title(), walk.area);
    println!("{place}: late {late:?}, free {free} of {whole}, {percent}%");
    let all: i16 = late.iter().sum();
    assert!(all <= most_late, "{place}: {late:?} frames are late");
    assert!(percent >= least_free, "{place}: only {percent}% are free");
}

#[test]
fn a_mega_drive_keeps_pace_in_the_world() {
    keeps_pace(Target::MegaDrive, &WORLD, 120, 47);
}

#[test]
fn a_mega_drive_keeps_pace_in_the_village() {
    keeps_pace(Target::MegaDrive, &VILLAGE, 42, 33);
}

#[test]
fn a_mega_drive_keeps_pace_in_the_lit_village() {
    keeps_pace(Target::MegaDrive, &LIT_VILLAGE, 42, 31);
}

#[test]
fn a_mega_drive_keeps_pace_in_the_castle() {
    keeps_pace(Target::MegaDrive, &CASTLE, 43, 22);
}

#[test]
fn a_super_nintendo_keeps_pace_in_the_world() {
    keeps_pace(Target::Snes, &WORLD, 161, 44);
}

#[test]
fn a_super_nintendo_keeps_pace_in_the_village() {
    keeps_pace(Target::Snes, &VILLAGE, 52, 10);
}

#[test]
fn a_super_nintendo_keeps_pace_in_the_lit_village() {
    keeps_pace(Target::Snes, &LIT_VILLAGE, 52, 8);
}

#[test]
fn a_super_nintendo_keeps_pace_in_the_castle() {
    keeps_pace(Target::Snes, &CASTLE, 52, 11);
}
