//! What a shell printed before a view shows it, like what a holder of the
//! shell kept and a new stream starts with, has questions in it that got
//! their answers long ago. The failure this prevents: banda answered them
//! again on every open, and the shell got `11;rgb:fefe/fbfb/ecec` as typed
//! text. A screen also moves into another view with all it showed, and a
//! shell with no view still gets its answers.

use anyhow::{Result, ensure};
use hilen::{
    dispatch::from_main,
    refs::Weak,
    text::Font,
    ui::{Label, Setup, ViewData, ViewFrame, ViewTest, view},
    ui_test::{checkpoint, system_input::wait_until},
};

use crate::{TerminalPalette, TerminalStyle, TerminalView};

/// The color question, the device question and where the cursor is.
const QUESTIONS: &[u8] = b"\x1b]11;?\x07\x1b[c\x1b[6n";
/// The cursor would be 1 more cell of the text of its row.
const NO_CURSOR: &[u8] = b"\x1b[?25l";
const ROLE_WIDTH: f32 = 150.0;
const TERMINAL_HEIGHT: f32 = 110.0;

fn style() -> TerminalStyle {
    TerminalStyle {
        font:      Font::mono(),
        bold:      Font::mono_bold(),
        text_size: 16.0,
        palette:   TerminalPalette::default(),
        pad:       10.0,
    }
}

#[view]
struct TerminalKept {
    /// What each terminal sent to its shell: first, second, late.
    sent:           [Vec<u8>; 3],
    /// How often the second terminal got a new size.
    second_resized: usize,

    #[init]
    /// What the step does and what has to be seen.
    note:        Label,
    first:       TerminalView,
    first_role:  Label,
    second:      TerminalView,
    second_role: Label,
    /// No size until the last step, its bytes wait for one.
    late:        TerminalView,
    late_role:   Label,
}

impl Setup for TerminalKept {
    fn setup(mut self: Weak<Self>) {
        self.note.set_text_size(14).set_multiline(true);
        self.note.place().t(4).lr(16).h(44);
        let rows = [
            (self.first, self.first_role, "first view"),
            (self.second, self.second_role, "second view"),
            (self.late, self.late_role, "view with no size at first"),
        ];
        let mut top = 56.0;
        for (index, (terminal, role, name)) in rows.into_iter().enumerate() {
            terminal.set_style(style());
            terminal.keys.val(move |keys| self.sent[index].extend(keys));
            // The last one gets its frame in the last step.
            if index < 2 {
                terminal.place().t(top).l(16).r(ROLE_WIDTH + 16.0).h(TERMINAL_HEIGHT);
            }
            role.set_text(name).set_text_size(14).set_multiline(true);
            role.place().t(top).r(8).w(ROLE_WIDTH).h(TERMINAL_HEIGHT);
            top += TERMINAL_HEIGHT + 10.0;
        }
        self.second.resized.val(move |_| self.second_resized += 1);
    }
}

impl TerminalKept {
    fn say(self: Weak<Self>, text: &'static str) {
        from_main(move || {
            self.note.set_text(text);
        });
    }

    fn sent(self: Weak<Self>, index: usize) -> String {
        from_main(move || String::from_utf8_lossy(&self.sent[index]).into_owned())
    }
}

/// The text a row of `terminal` shows, drawn.
fn row_text(terminal: Weak<TerminalView>, row: usize) -> String {
    from_main(move || terminal.shown.get(row).map_or_default(|row| row.text.clone()))
}

fn shows(terminal: Weak<TerminalView>, row: usize, text: &'static str) -> Result<()> {
    wait_until(&format!("{text:?} on the row {row}"), move || {
        !terminal.stale && row_text(terminal, row) == text
    })
}

impl ViewTest for TerminalKept {
    fn perform_test(mut view: Weak<Self>) -> Result<()> {
        wait_until("the screens of the terminals", move || {
            view.first.screen.is_some() && view.second.screen.is_some()
        })?;

        view.say("kept bytes with 3 questions in the first view: no answer goes out");
        from_main(move || {
            view.first.feed_kept(NO_CURSOR);
            view.first.feed_kept(b"kept line\r\n");
            view.first.feed_kept(QUESTIONS);
        });
        shows(view.first, 0, "kept line")?;
        let sent = view.sent(0);
        ensure!(sent.is_empty(), "the kept questions got answers: {sent:?}");
        checkpoint("kept line, no answer")?;

        view.say("a live question in the first view gets its answer");
        from_main(move || view.first.feed(b"\r\nlive line\x1b]11;?\x07"));
        shows(view.first, 2, "live line")?;
        let sent = view.sent(0);
        ensure!(sent.contains("rgb:"), "the live question got no answer: {sent:?}");
        checkpoint("live line, 1 answer")?;

        view.say("the screen of the first view moves into the second one of the same size");
        from_main(move || {
            view.second_resized = 0;
            if let Some(kept) = view.first.take_screen() {
                view.second.put_screen(kept);
            }
        });
        shows(view.second, 0, "kept line")?;
        shows(view.second, 2, "live line")?;
        // A new empty screen, with only its cursor on the first row.
        let first = view.first;
        wait_until("an empty first view", move || {
            !first.stale && row_text(first, 0).trim().is_empty()
        })?;
        let resized = from_main(move || view.second_resized);
        ensure!(resized == 0, "the second view got a new size {resized} times");
        checkpoint("the lines in the second view, the first is empty")?;

        view.say("while no view shows the screen, a live question gets its answer and a kept one none");
        let answer = from_main(move || {
            let mut kept = view.second.take_screen()?;
            let palette = TerminalPalette::default();
            kept.feed_kept(QUESTIONS);
            let answer = kept.feed(b"\r\nno view\x1b[6n", &palette);
            view.second.put_screen(kept);
            Some(answer)
        });
        let answer = String::from_utf8_lossy(&answer.unwrap_or_default()).into_owned();
        ensure!(answer.ends_with('R'), "the cursor question got {answer:?}");
        shows(view.second, 3, "no view")?;
        let sent = view.sent(1);
        ensure!(sent.is_empty(), "the second view answered itself: {sent:?}");
        checkpoint("no view on the second view, answered once")?;

        view.say("kept and live bytes before the view has a size: only the live question gets an answer");
        from_main(move || {
            view.late.feed_kept(NO_CURSOR);
            view.late.feed_kept(b"kept late\r\n");
            view.late.feed_kept(QUESTIONS);
            view.late.feed(b"\r\nlive late\x1b[6n");
            let top = 56.0 + (TERMINAL_HEIGHT + 10.0) * 2.0;
            let width = view.width() - ROLE_WIDTH - 32.0;
            view.late.set_frame((16.0, top, width, TERMINAL_HEIGHT));
        });
        shows(view.late, 0, "kept late")?;
        shows(view.late, 2, "live late")?;
        let sent = view.sent(2);
        ensure!(
            !sent.contains("rgb:") && !sent.contains("[?") && sent.matches('R').count() == 1,
            "the late view sent {sent:?}, only the answer to the live cursor question"
        );
        checkpoint("kept late, live late, 1 answer")
    }
}
