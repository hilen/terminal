//! The emulator of a terminal out of its view, for a shell that runs on
//! while no view shows it.

use hilen::system::Clipboard;
use log::warn;

use crate::{TerminalPalette, screen::Screen};

/// What a `TerminalView` showed, taken out with `take_screen`: the screen,
/// what scrolled away and the modes of the program in it. `put_screen`
/// shows it in the next view as it was, with no build from the first byte.
pub struct KeptScreen {
    pub(crate) screen: Screen,
}

impl KeptScreen {
    /// What the shell printed while no view shows it. Gives the answers to
    /// the questions in it, for the shell, as the view would.
    pub fn feed(&mut self, bytes: &[u8], palette: &TerminalPalette) -> Vec<u8> {
        let asked = self.screen.feed(bytes, |index| palette.asked(index));
        copy_asked(asked.copied);
        asked.replies
    }

    /// What the shell printed before, see `TerminalView::feed_kept`: no
    /// answer and nothing for the clipboard, so no color is asked for.
    pub fn feed_kept(&mut self, bytes: &[u8]) {
        self.screen.feed(bytes, |_| (0, 0, 0));
    }
}

/// A text a program put into the clipboard goes into the clipboard of
/// this device.
pub(crate) fn copy_asked(copied: Option<String>) {
    if let Some(text) = copied
        && let Err(err) = Clipboard::set_text(text)
    {
        warn!("a text the shell copied did not reach the clipboard: {err:#}");
    }
}
