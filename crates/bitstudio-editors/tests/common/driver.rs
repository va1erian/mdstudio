//! A map editor window without a real window, driven through injected input.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bitstudio_editors::{MapFile, MapMsg, MapView, MapWindow, MapWindowMsg};
use rivet_assets::Map;
use xui_canvas::snapshot::{Snapshot, SnapshotError, Stage, render_with};
use xui_core::app::{App, Ui};
use xui_core::backend::{BackendError, Event};
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_core::{Dip, Theme};

use super::snapshot_path;

pub type Window = Rc<RefCell<Option<MapWindow>>>;

/// Lets a test ask the running window where things are.
pub struct Shared(Window);

impl App for Shared {
    type Msg = MapWindowMsg;

    fn update(&mut self, msg: MapWindowMsg, ui: &mut Ui<MapWindowMsg>) {
        if let Some(window) = self.0.borrow_mut().as_mut() {
            window.update(msg, ui);
        }
    }
}

pub struct Driver<'a, 'b> {
    pub stage: &'a Stage<'b, MapWindowMsg>,
    window: Window,
}

impl Driver<'_, '_> {
    pub fn view<T>(&self, ask: impl FnOnce(&MapView<MapWindowMsg>) -> T) -> T {
        ask(self.window.borrow().as_ref().unwrap().view())
    }

    pub fn cell(&self, x: u16, y: u16) -> (i32, i32) {
        self.view(|view| view.cell_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("cell {x},{y} is not on screen"))
    }

    pub fn tile(&self, x: u16, y: u16) -> (i32, i32) {
        self.view(|view| view.palette_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("tile {x},{y} is not on screen"))
    }

    /// The pixel `x`, `y` of the level.
    pub fn spot(&self, x: i32, y: i32) -> (i32, i32) {
        self.view(|view| view.spot_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("pixel {x},{y} is not on screen"))
    }

    pub fn key(&self, key: Key, ctrl: bool) {
        self.stage.inject(Event::KeyDown {
            key,
            modifiers: Modifiers {
                ctrl,
                ..Modifiers::NONE
            },
            repeat: 1,
            system: false,
        });
    }

    pub fn drag(&self, button: MouseButton, from: (i32, i32), to: (i32, i32)) {
        let modifiers = Modifiers::NONE;
        let (x, y) = from;
        self.stage.inject(Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        });
        let (x, y) = to;
        self.stage.inject(Event::MouseMove { x, y, modifiers });
        self.stage.inject(Event::MouseUp {
            x,
            y,
            button,
            modifiers,
        });
    }

    pub fn click(&self, at: (i32, i32)) {
        self.drag(MouseButton::Left, at, at);
    }

    pub fn send(&self, msg: MapMsg) {
        self.stage.emit(MapWindowMsg::View(msg));
    }
}

/// Runs `script` against a window on `maps/level.map` of `root`, returning the
/// paths reported saved.
pub fn drive(
    root: &Path,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> Vec<PathBuf> {
    drive_in((1100.0, 720.0), root, "maps/level.map", theme, shot, script)
}

/// Like [`drive`], in a window of this size and with this map.
pub fn drive_in(
    (width, height): (f32, f32),
    root: &Path,
    map: &str,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> Vec<PathBuf> {
    let saves: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
    let window: Window = Rc::default();
    let file = MapFile::load(root, root.join(map)).unwrap();
    let (report, slot, driven) = (Rc::clone(&saves), Rc::clone(&window), Rc::clone(&window));
    let outcome = render_with(
        Snapshot::new(Dip(width), Dip(height)).theme(theme),
        move |ui| {
            let built = MapWindow::build(ui, file, move |path| {
                report.borrow_mut().push(path.to_path_buf());
            })
            .map_err(|error| BackendError::Other(error.to_string()))?;
            *slot.borrow_mut() = Some(built);
            Ok(Shared(slot))
        },
        move |stage| {
            // A first frame, so that the grids know their sizes.
            stage.ui().capture().unwrap();
            script(&Driver {
                stage,
                window: driven,
            });
        },
    );
    match (outcome, shot) {
        (Ok(image), Some(name)) => image.save_png(snapshot_path(&name)).unwrap(),
        (Ok(_) | Err(SnapshotError::NoFrame), None) => {}
        (outcome, _) => panic!("{outcome:?}"),
    }

    saves.borrow().clone()
}

pub fn saved_map(root: &Path) -> Map {
    Map::parse(&fs::read_to_string(root.join("maps/level.map")).unwrap()).unwrap()
}
