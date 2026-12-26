//! What the pointer does to a name in an editor: Ctrl+click goes to where it is
//! declared, and a right click opens a menu that offers the same.

use super::msg::Msg;
use super::state::Studio;
use xui::Ui;
use xui::arrange::Handle;
use xui::geometry::Point;
use xui::widget::{Menu, MenuId};
use xui_code_editor::Editor;

const DEFINITION: MenuId = MenuId::new(1);

/// The menu a right-clicked name opens.
pub(super) fn menu(ui: &Ui<Msg>) -> Menu<Msg> {
    Menu::context(ui)
        .build(|menu| {
            menu.item(DEFINITION, "&Go to definition  (F12)");
        })
        .on_select(|id| (id == DEFINITION).then_some(Msg::SymbolMenuChosen))
}

/// Has `editor`, the one of the tab numbered `id`, report presses on names.
pub(super) fn report_names(editor: Editor<Msg>, id: u64) -> Editor<Msg> {
    editor
        .on_symbol_ctrl_click(move |symbol| Some(Msg::SymbolClicked(id, symbol.start)))
        .on_symbol_right_click(move |symbol, at| Some(Msg::SymbolMenu(id, symbol.start, at)))
}

impl Studio {
    /// The editor of the current tab, if that is the tab numbered `id`: a
    /// message may arrive after another tab was chosen.
    fn editor_of(&self, id: u64) -> Option<&Handle<Editor<Msg>>> {
        self.current_tab().filter(|tab| tab.id == id)?.editor()
    }

    /// Follows the name at the character `offset` of the tab numbered `id`.
    pub(super) fn follow_name(&mut self, id: u64, offset: usize) {
        if self.editor_of(id).is_some() {
            self.go_to_definition_at(offset);
        }
    }

    /// Opens the menu for a name, at `at` within its editor.
    pub(super) fn offer_name(&mut self, id: u64, offset: usize, at: Point) {
        let Some(editor) = self.editor_of(id).map(Handle::get) else {
            return;
        };
        let origin = self.ui.window_bounds(editor.id());
        self.pointed = Some((id, offset));
        self.symbol_menu
            .show_context(origin.left + at.x, origin.top + at.y);
    }

    /// Does what was chosen in the menu of a name.
    pub(super) fn follow_pointed(&mut self) {
        if let Some((id, offset)) = self.pointed.take() {
            self.follow_name(id, offset);
        }
    }
}
