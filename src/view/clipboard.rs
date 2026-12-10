//! Copy and paste of the terminal. Cmd V and Cmd C on Apple systems. On
//! Windows and Linux Ctrl V pastes, as in every other app there, and Ctrl
//! Shift V and Ctrl Shift C are the keys a terminal has there. Ctrl C stays
//! the interrupt of the shell. Alt V and Alt C, the keys of the app there,
//! work too. With `set_copies_selection` a selection copies itself.

use hilen::{
    refs::Weak,
    system::Clipboard,
    ui::{KeyCombo, UIManager, ViewTouch},
};
use log::{debug, warn};

use super::TerminalView;
use crate::{keys, screen::Screen};

/// When a selection goes to the clipboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SelectionCopy {
    /// With a copy key only.
    #[default]
    OnKey,
    /// The moment a drag or a double click makes it.
    AsMade,
}

impl TerminalView {
    /// A selection goes to the clipboard the moment a drag or a double
    /// click makes it, with no key, the way the Alacritty fork does it.
    pub fn set_copies_selection(mut self: Weak<Self>, copies: bool) {
        self.selection_copy = if copies {
            SelectionCopy::AsMade
        } else {
            SelectionCopy::OnKey
        };
    }

    pub(super) fn bind_clipboard_keys(self: Weak<Self>) {
        let keymap = UIManager::keymap();
        let mut pastes = vec![KeyCombo::app('v')];
        let mut copies = vec![KeyCombo::app('c')];
        // A Ctrl binding matches Cmd too, and on Apple systems Ctrl with a
        // letter is a key of the shell.
        if !cfg!(target_vendor = "apple") {
            pastes.extend([KeyCombo::cmd('v'), KeyCombo::cmd_shift('v')]);
            copies.push(KeyCombo::cmd_shift('c'));
        }
        // A terminal without the keys lets the press go on, to the terminal
        // or the field that has them.
        for combo in pastes {
            keymap.take(self, combo, move || {
                if !self.has_keys() {
                    return false;
                }
                self.paste();
                true
            });
        }
        // A selection copies also after the shell or the program ended,
        // like the output of a build.
        for combo in copies {
            keymap.take(self, combo, move || {
                if !self.board.is_selected() {
                    return false;
                }
                self.copy();
                true
            });
        }
    }

    /// A drag or a double click made a selection.
    pub(super) fn selection_made(self: Weak<Self>) {
        if self.selection_copy == SelectionCopy::AsMade {
            self.copy();
        }
    }

    fn paste(self: Weak<Self>) {
        let text = match Clipboard::get_text() {
            Ok(text) => text,
            Err(err) => {
                warn!("the clipboard gave no text to paste: {err:#}");
                return;
            }
        };
        let Some(screen) = &self.screen else {
            return;
        };
        debug!("pasting {} bytes into the terminal", text.len());
        let keys = keys::pasted(&text, screen.bracketed_paste());
        self.follow_the_shell();
        self.send(keys);
    }

    fn copy(self: Weak<Self>) {
        let Some(text) = self.screen.as_ref().and_then(Screen::selected_text) else {
            return;
        };
        debug!("copying {} bytes of the terminal", text.len());
        if let Err(err) = Clipboard::set_text(text) {
            warn!("the selected text did not reach the clipboard: {err:#}");
        }
    }
}
