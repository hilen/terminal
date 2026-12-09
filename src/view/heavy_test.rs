//! A program that prints a lot fills the terminal, and the drawn screen
//! ends on its last line. The shell is read on a thread, but each piece is
//! parsed and drawn on the main thread, so the run also prints how long the
//! parse alone takes next to how long the whole path takes.

use std::{
    env::temp_dir,
    thread::sleep,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use hilen::{
    dispatch::from_main,
    refs::Weak,
    text::Font,
    ui::{Label, Setup, ViewData, ViewTest, view},
    ui_test::{checkpoint, system_input::wait_until},
};

use crate::{
    LocalTerminal, TerminalPalette, TerminalStyle, TerminalView,
    screen::{Cells, Screen},
};

/// What `seq` prints, about 6.9 MB.
const LINES: u32 = 1_000_000;
/// A slow path is what this test measures, so it waits far longer than the
/// 20 s of `wait_until` and fails with the time it took.
const LIMIT: Duration = Duration::from_secs(120);
/// The piece the reader of a shell reads at once, `shell.rs`.
const CHUNK: usize = 64 * 1024;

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
struct TerminalHeavy {
    /// The exit code of seq, none when a signal ended it.
    code:     Option<u32>,
    ended_at: Option<Instant>,

    #[init]
    /// What the step does and what has to be seen.
    note:     Label,
    terminal: LocalTerminal,
}

impl Setup for TerminalHeavy {
    fn setup(mut self: Weak<Self>) {
        self.note.set_text_size(14).set_multiline(true);
        self.note.place().t(4).lr(16).h(44);
        self.terminal.set_style(style());
        self.terminal.place().t(56).lr(16).b(16);
        self.terminal.ended.val(move |code| {
            self.code = code;
            self.ended_at = Some(Instant::now());
        });
    }
}

impl TerminalHeavy {
    fn say(self: Weak<Self>, text: String) {
        from_main(move || {
            self.note.set_text(text);
        });
    }
}

/// What `seq 1 LINES` prints through a terminal, which turns each line
/// end into `\r\n`.
fn printed() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 * LINES as usize);
    for line in 1..=LINES {
        bytes.extend_from_slice(format!("{line}\r\n").as_bytes());
    }
    bytes
}

/// The last drawn row with text in it.
fn last_drawn(terminal: Weak<TerminalView>) -> Option<String> {
    terminal
        .shown
        .iter()
        .rev()
        .map(|row| row.text.trim_end())
        .find(|text| !text.is_empty())
        .map(str::to_string)
}

#[allow(clippy::cast_precision_loss)]
fn megabytes_a_second(bytes: usize, time: Duration) -> f64 {
    bytes as f64 / 1_000_000.0 / time.as_secs_f64()
}

impl ViewTest for TerminalHeavy {
    fn canvas() -> (u32, u32) {
        (640, 1000)
    }

    fn perform_test(view: Weak<Self>) -> Result<()> {
        let terminal = from_main(move || view.terminal.view);
        wait_until("the size of the terminal", move || terminal.size().is_some())?;
        let size = from_main(move || terminal.size()).context("the terminal has no size")?;
        let bytes = printed();

        view.say(format!(
            "the parse alone of {} bytes, on the test thread",
            bytes.len()
        ));
        let mut screen = Screen::new(
            Cells {
                columns: size.columns.into(),
                lines:   size.lines.into(),
            },
            (size.cell_width, size.cell_height),
        );
        let palette = TerminalPalette::default();
        let started = Instant::now();
        for chunk in bytes.chunks(CHUNK) {
            screen.feed(chunk, |index| palette.asked(index));
        }
        let parse = started.elapsed();

        view.say(format!(
            "seq 1 {LINES} in the terminal, the screen ends on {LINES}"
        ));
        // The `seq` of macOS writes 1000000 as `1e+06` without the format.
        let command = ["seq", "-f", "%.0f", "1", &LINES.to_string()].map(str::to_string);
        let started = Instant::now();
        from_main(move || view.terminal.run(&temp_dir(), &command));
        let last = LINES.to_string();
        loop {
            let last = last.clone();
            let done = from_main(move || {
                view.ended_at.is_some() && !terminal.stale && last_drawn(terminal) == Some(last)
            });
            if done {
                break;
            }
            if started.elapsed() > LIMIT {
                let seen = from_main(move || last_drawn(terminal));
                bail!("after {} s the screen ends on {seen:?}", LIMIT.as_secs());
            }
            sleep(Duration::from_millis(5));
        }
        let drawn = started.elapsed();
        let (code, ended) = from_main(move || (view.code, view.ended_at));
        ensure!(code == Some(0), "seq ended with {code:?}");
        let ended = ended.context("no end time")?.duration_since(started);

        println!(
            "terminal heavy output: {} bytes on {} by {} cells",
            bytes.len(),
            size.columns,
            size.lines
        );
        println!(
            "  parse alone       {:>8.1} ms  {:>7.1} MB/s",
            parse.as_secs_f64() * 1000.0,
            megabytes_a_second(bytes.len(), parse)
        );
        println!(
            "  pty to ended      {:>8.1} ms  {:>7.1} MB/s",
            ended.as_secs_f64() * 1000.0,
            megabytes_a_second(bytes.len(), ended)
        );
        println!(
            "  pty to last draw  {:>8.1} ms  {:>7.1} MB/s",
            drawn.as_secs_f64() * 1000.0,
            megabytes_a_second(bytes.len(), drawn)
        );
        view.say(format!("{LINES} on the last row after {} ms", drawn.as_millis()));
        checkpoint("the screen ends on the last line of seq")
    }
}
