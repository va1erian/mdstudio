//! The tools in use: pointer presses, drags and releases in cell coordinates.

use rivet_assets::Map;

use super::tools::{self, corners};
use super::{Cell, Document, Stamp};

/// The tools of the map editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Stamp where the pointer goes.
    #[default]
    Pencil,
    /// Fill a dragged rectangle.
    Rectangle,
    /// Fill the region of equal tiles under the pointer.
    Fill,
    /// Empty the cells the pointer goes over.
    Eraser,
    /// Take the stamp from the map.
    Picker,
    /// Place, move and choose things.
    Things,
    /// Move the camera, to see what is there with it.
    Camera,
}

impl Tool {
    /// Every tool, in toolbar order.
    pub const ALL: [Tool; 7] = [
        Tool::Pencil,
        Tool::Rectangle,
        Tool::Fill,
        Tool::Eraser,
        Tool::Picker,
        Tool::Things,
        Tool::Camera,
    ];

    /// The name shown on the toolbar.
    pub fn label(self) -> &'static str {
        match self {
            Tool::Pencil => "Pencil",
            Tool::Rectangle => "Rectangle",
            Tool::Fill => "Fill",
            Tool::Eraser => "Eraser",
            Tool::Picker => "Picker",
            Tool::Things => "Things",
            Tool::Camera => "Camera",
        }
    }

    /// Whether it works on pixels of the level and not on the cells of the map.
    pub fn is_for_level(self) -> bool {
        matches!(self, Tool::Things | Tool::Camera)
    }
}

/// Which mouse button a drag uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    /// Uses the current tool.
    Primary,
    /// Always picks.
    Secondary,
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    tool: Tool,
    start: Cell,
    last: Cell,
}

/// A document with the current tool and stamp.
#[derive(Debug)]
pub struct Editor {
    /// The map and its history.
    pub document: Document,
    /// The tool the primary button uses.
    pub tool: Tool,
    /// What the pencil, rectangle and fill put down.
    pub stamp: Stamp,
    drag: Option<Drag>,
}

impl Editor {
    /// An editor with the pencil and tile 0.
    pub fn new(map: Map) -> Editor {
        Editor {
            document: Document::new(map),
            tool: Tool::default(),
            stamp: Stamp::single(0),
            drag: None,
        }
    }

    /// Whether a button is down.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// A button went down on `cell`. A second button during a drag is ignored.
    pub fn press(&mut self, cell: Cell, button: PointerButton) {
        if self.drag.is_some() {
            return;
        }
        let tool = match button {
            PointerButton::Primary => self.tool,
            PointerButton::Secondary => Tool::Picker,
        };
        self.drag = Some(Drag {
            tool,
            start: cell,
            last: cell,
        });
        match tool {
            Tool::Pencil => {
                tools::pencil(&mut self.document, &self.stamp, cell, cell, cell);
            }
            Tool::Eraser => {
                let empty = Stamp::single(Map::EMPTY);
                tools::pencil(&mut self.document, &empty, cell, cell, cell);
            }
            Tool::Fill => {
                tools::flood(&mut self.document, &self.stamp, cell);
            }
            Tool::Rectangle | Tool::Picker | Tool::Things | Tool::Camera => {}
        }
    }

    /// The pointer moved to `cell` with the button down.
    pub fn drag_to(&mut self, cell: Cell) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let (from, start) = (std::mem::replace(&mut drag.last, cell), drag.start);
        match drag.tool {
            Tool::Pencil => {
                tools::pencil(&mut self.document, &self.stamp, start, from, cell);
            }
            Tool::Eraser => {
                let empty = Stamp::single(Map::EMPTY);
                tools::pencil(&mut self.document, &empty, start, from, cell);
            }
            Tool::Rectangle | Tool::Fill | Tool::Picker | Tool::Things | Tool::Camera => {}
        }
    }

    /// The button came up: the drag takes effect as one undo step.
    pub fn release(&mut self) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag.tool {
            Tool::Rectangle => {
                tools::rectangle(&mut self.document, &self.stamp, drag.start, drag.last);
            }
            Tool::Picker => {
                if let Some(stamp) = tools::pick(&self.document, drag.start, drag.last) {
                    self.stamp = stamp;
                    // Picking from the toolbar is a step towards drawing.
                    if self.tool == Tool::Picker {
                        self.tool = Tool::Pencil;
                    }
                }
            }
            Tool::Pencil | Tool::Eraser | Tool::Fill | Tool::Things | Tool::Camera => {}
        }
        self.document.end_stroke();
    }

    /// The rectangle being dragged out, as its top left and bottom right cells.
    pub fn selection(&self) -> Option<(Cell, Cell)> {
        let drag = self.drag?;
        matches!(drag.tool, Tool::Rectangle | Tool::Picker).then(|| corners(drag.start, drag.last))
    }
}
