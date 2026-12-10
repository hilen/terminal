//! Copy and paste with the keys and with a selection. On Windows and Linux
//! Ctrl V and Ctrl Shift V paste, Ctrl Shift C copies and Ctrl C goes to
//! the shell. On Apple systems Cmd V pastes and Ctrl V goes to the shell.
//! The terminal copies a selection as it is made, so a drag over `wide`
//! puts it on the clipboard. A headless run has a clipboard of its own, the
//! one of the system stays as it is.

use anyhow::{Result, ensure};
use hilen::{
    dispatch::from_main,
    refs::Weak,
    system::Clipboard,
    text::Font,
    ui::{Label, Modifiers, Point, Setup, Size, ViewData, ViewFrame, ViewTest, view},
    ui_test::{checkpoint, inject_key, inject_modifiers, inject_touches, system_input::wait_until},
};

use crate::{TerminalPalette, TerminalStyle, TerminalView};

const TEXT: &[u8] = b"hello wide world\x1b[?25l";
const CLIPBOARD: &str = "from the clipboard";
const APPLE: bool = cfg!(target_vendor = "apple");

#[view]
struct TerminalClipboard {
    /// What the terminal sent to the shell since the last key.
    sent: Vec<u8>,

    #[init]
    /// The key of the step and what it has to do.
    note:     Label,
    terminal: TerminalView,
}

impl Setup for TerminalClipboard {
    fn setup(mut self: Weak<Self>) {
        self.note.set_text_size(14).set_multiline(true);
        self.note.place().t(4).lr(16).h(44);
        self.terminal.place().t(56).lr(16).h(120);
        self.terminal.set_style(TerminalStyle {
            font:      Font::mono(),
            bold:      Font::mono_bold(),
            text_size: 16.0,
            palette:   TerminalPalette::default(),
            pad:       10.0,
        });
        self.terminal.set_copies_selection(true);
        self.terminal.keys.val(move |keys| self.sent.extend(keys));
    }
}

impl TerminalClipboard {
    /// A point on the middle of the row `row`, `column` cells right of the
    /// left edge of the cells, in the points of the window.
    fn cell(self: Weak<Self>, column: f32, row: f32) -> Point {
        from_main(move || {
            let frame = self.terminal.absolute_frame();
            let pad = self.terminal.pad();
            let cell: Size = self.terminal.probe.cell_size();
            Point::new(
                frame.origin.x + pad + column * cell.width,
                frame.origin.y + pad + (row + 0.5) * cell.height,
            )
        })
    }

    /// Presses `key` with `modifiers` held and gives back what the shell
    /// got from it. The note shows the key and what the shell got.
    fn press(mut self: Weak<Self>, what: &str, modifiers: Modifiers, key: char) -> Vec<u8> {
        from_main(move || self.sent.clear());
        inject_modifiers(modifiers);
        inject_key(key);
        inject_modifiers(Modifiers::empty());
        let sent = from_main(move || self.sent.clone());
        self.show(format!(
            "{what}: the shell got {:?}",
            String::from_utf8_lossy(&sent)
        ));
        sent
    }

    fn show(self: Weak<Self>, note: String) {
        from_main(move || {
            self.note.set_text(&note);
        });
    }
}

fn clipboard() -> Result<String> {
    Clipboard::get_text()
}

fn expect_paste(view: Weak<TerminalClipboard>, what: &str, modifiers: Modifiers, key: char) -> Result<()> {
    let sent = view.press(what, modifiers, key);
    ensure!(
        sent == CLIPBOARD.as_bytes(),
        "{what} sent {:?}, not the clipboard",
        String::from_utf8_lossy(&sent)
    );
    checkpoint(&format!("{what} pasted {CLIPBOARD:?}"))
}

fn expect_shell(
    view: Weak<TerminalClipboard>,
    what: &str,
    modifiers: Modifiers,
    key: char,
    byte: u8,
) -> Result<()> {
    let sent = view.press(what, modifiers, key);
    ensure!(sent == [byte], "{what} sent {sent:?}, not the key {byte:#04x}");
    checkpoint(&format!("{what} went to the shell"))
}

impl ViewTest for TerminalClipboard {
    fn perform_test(view: Weak<Self>) -> Result<()> {
        wait_until("the screen of the terminal", move || {
            view.terminal.screen.is_some()
        })?;
        from_main(move || view.terminal.feed(TEXT));
        wait_until("the text on the rows", move || {
            view.terminal.shown.first().is_some_and(|row| row.text == "hello wide world")
        })?;
        // A click on the cells gives the terminal the keys.
        let empty = view.cell(4.0, 2.0);
        inject_touches(format!("{0} {1} b\n{0} {1} e", empty.x, empty.y));
        Clipboard::set_text(CLIPBOARD)?;
        view.show(format!("the clipboard holds {CLIPBOARD:?}"));
        checkpoint("the terminal has the keys, the clipboard holds a text")?;

        let command = if APPLE {
            Modifiers::META
        } else {
            Modifiers::CONTROL
        };
        let command_shift = command | Modifiers::SHIFT;
        if APPLE {
            expect_shell(view, "Ctrl V", Modifiers::CONTROL, 'v', 0x16)?;
            expect_paste(view, "Cmd V", command, 'v')?;
        } else {
            expect_paste(view, "Ctrl V", command, 'v')?;
            expect_paste(view, "Ctrl Shift V", command_shift, 'V')?;
        }

        let from = view.cell(6.4, 0.0);
        let to = view.cell(9.6, 0.0);
        let middle = f32::midpoint(from.x, to.x);
        inject_touches(format!(
            "{} {} b\n{middle} {} m\n{} {} m\n{} {} e",
            from.x, from.y, from.y, to.x, to.y, to.x, to.y
        ));
        let copied = clipboard()?;
        ensure!(copied == "wide", "the drag put {copied:?} on the clipboard");
        view.show(format!("a drag over wide: the clipboard holds {copied:?}"));
        // The terminal draws the selection a frame after the drag.
        wait_until("the rows of the terminal drawn", move || !view.terminal.stale)?;
        checkpoint("the drag over wide put it on the clipboard")?;

        Clipboard::set_text("other")?;
        let (what, modifiers, key) = if APPLE {
            ("Cmd C", command, 'c')
        } else {
            ("Ctrl Shift C", command_shift, 'C')
        };
        let sent = view.press(what, modifiers, key);
        let copied = clipboard()?;
        ensure!(
            sent.is_empty() && copied == "wide",
            "{what} sent {sent:?} and left {copied:?} on the clipboard"
        );
        view.show(format!("{what}: the clipboard holds {copied:?} again"));
        checkpoint(&format!("{what} copied wide again"))?;

        expect_shell(view, "Ctrl C over the selection", Modifiers::CONTROL, 'c', 0x03)?;
        let copied = clipboard()?;
        ensure!(copied == "wide", "Ctrl C changed the clipboard to {copied:?}");
        Ok(())
    }
}
