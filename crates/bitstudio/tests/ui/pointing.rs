//! Ctrl+click and right click on a name.

use crate::common::{Driver, Fixture, drive, save};
use std::path::PathBuf;
use xui::Theme;
use xui::backend::Event;
use xui::message::{Key, Modifiers, MouseButton};

const SOURCE: &str = "\
system tick {
    front.number(1, 1, points(), 3);
}
";

fn two_files(fixture: &Fixture) -> PathBuf {
    let root = fixture.starter();
    std::fs::write(root.join("src/main.rv"), SOURCE).unwrap();
    let other = "// Points.\nfn points() -> i32 { 7 }\n";
    std::fs::write(root.join("src/points.rv"), other).unwrap();
    root
}

/// `points` on the second line, and the margin's blank below the text.
const NAME: (i32, i32) = (462, 125);
const BLANK: (i32, i32) = (600, 300);

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    ..Modifiers::NONE
};

/// Presses and releases a button at `at`.
fn press(d: &Driver, at: (i32, i32), button: MouseButton, modifiers: Modifiers) {
    let (x, y) = at;
    d.stage.inject(Event::MouseDown {
        x,
        y,
        button,
        modifiers,
    });
    d.stage.inject(Event::MouseUp {
        x,
        y,
        button,
        modifiers,
    });
}

/// Where the first entry of a menu opened at `at` is.
fn entry(at: (i32, i32)) -> (i32, i32) {
    (at.0 + 40, at.1 + 16)
}

#[test]
fn ctrl_click_follows_the_name_under_the_pointer() {
    let fixture = Fixture::new("point-ctrl");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        // The caret is on the first line, away from the name.
        press(d, NAME, MouseButton::Left, CTRL);
    });
    assert_eq!(state.current.as_deref(), Some("src/points.rv"));
    assert_eq!(state.caret, Some((2, 4)));
}

#[test]
fn ctrl_held_over_a_name_underlines_it() {
    let fixture = Fixture::new("point-hover");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (image, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        d.stage.inject(Event::MouseMove {
            x: NAME.0,
            y: NAME.1,
            modifiers: CTRL,
        });
    });
    assert_eq!(state.current.as_deref(), Some("src/main.rv"));
    save(&image, "point-hover");
}

#[test]
fn a_right_click_on_a_name_offers_its_definition() {
    let fixture = Fixture::new("point-menu");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (image, state) = drive(Theme::dark(), config, |d: &Driver| {
        d.checked();
        press(d, NAME, MouseButton::Right, Modifiers::NONE);
    });
    // Opening the menu goes nowhere and leaves the caret.
    assert_eq!(state.current.as_deref(), Some("src/main.rv"));
    assert_eq!(state.caret, Some((1, 1)));
    save(&image, "point-menu");
}

#[test]
fn the_menu_of_a_name_goes_to_its_definition() {
    let fixture = Fixture::new("point-choose");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        press(d, NAME, MouseButton::Right, Modifiers::NONE);
        press(d, entry(NAME), MouseButton::Left, Modifiers::NONE);
    });
    assert_eq!(state.current.as_deref(), Some("src/points.rv"));
    assert_eq!(state.caret, Some((2, 4)));
}

#[test]
fn off_a_name_there_is_no_menu_and_nowhere_to_go() {
    let fixture = Fixture::new("point-blank");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        press(d, BLANK, MouseButton::Right, Modifiers::NONE);
        press(d, entry(BLANK), MouseButton::Left, Modifiers::NONE);
        press(d, BLANK, MouseButton::Left, CTRL);
        // The keyboard is still the editor's.
        d.key(Key::F12, true);
    });
    assert_eq!(state.current.as_deref(), Some("src/main.rv"));
    assert_eq!(state.tabs.len(), 1);
}

/// The keyword `system`, and the built-in `number`.
const KEYWORD: (i32, i32) = (278, 109);
const BUILT_IN: (i32, i32) = (358, 125);
/// `PLUCK` where a sound uses it, below the sound file's switch of faces.
const INSTRUMENT: (i32, i32) = (465, 160);

/// The click's release lands on the page that the jump just showed, which must
/// not take it for a click of its own.
#[test]
fn a_click_on_a_keyword_opens_the_guide_and_stays_there() {
    for by_menu in [false, true] {
        let fixture = Fixture::new("point-keyword");
        let root = two_files(&fixture);
        let config = fixture.config(Some(&root));
        let (_, state) = drive(Theme::light(), config, move |d: &Driver| {
            d.checked();
            if by_menu {
                press(d, KEYWORD, MouseButton::Right, Modifiers::NONE);
                press(d, entry(KEYWORD), MouseButton::Left, Modifiers::NONE);
            } else {
                press(d, KEYWORD, MouseButton::Left, CTRL);
            }
        });
        assert_eq!(state.current.as_deref(), Some("//Guide"));
        assert_eq!(state.guide.as_deref(), Some("Keywords"));
    }
}

#[test]
fn a_click_on_a_built_in_name_opens_the_prelude() {
    let fixture = Fixture::new("point-prelude");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        press(d, BUILT_IN, MouseButton::Left, CTRL);
    });
    assert_eq!(state.current.as_deref(), Some("//prelude/playfields.rv"));
}

#[test]
fn a_name_in_a_sound_file_can_be_clicked_too() {
    let fixture = Fixture::new("point-sound");
    let root = two_files(&fixture);
    let sounds =
        "instrument PLUCK { note: \"C2\" }\nsound HIT { instrument: PLUCK, notes: \"C4\" }\n";
    std::fs::write(root.join("src/sound.snd"), sounds).unwrap();
    let config = fixture.config(Some(&root));
    let (image, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        d.open("src/sound.snd");
        press(d, INSTRUMENT, MouseButton::Left, CTRL);
    });
    save(&image, "point-sound");
    assert_eq!(state.current.as_deref(), Some("src/sound.snd"));
    assert_eq!(state.caret, Some((1, 12)));
}
