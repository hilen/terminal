//! A screen whose cell count comes from another machine, like the support
//! shell a friend only watches. The failure this prevents: the view fitted
//! the remote output to its own width, and a full screen program came out as
//! broken lines.

use anyhow::{Result, ensure};
use hilen::{
    dispatch::from_main,
    refs::Weak,
    text::Font,
    ui::{Label, Point, Setup, ViewData, ViewFrame, ViewTest, view},
    ui_test::{checkpoint, system_input::wait_until},
};

use crate::{TerminalPalette, TerminalStyle, TerminalView};

const TEXT: f32 = 16.0;
/// 200 columns with the tens of each tenth column, so a picture shows which
/// columns are in view.
const RULER: &str = "0.........1.........2.........3.........4.........5.........6.........7.........8.........9.........0.........1.........2.........3.........4.........5.........6.........7.........8.........9.........";

fn style() -> TerminalStyle {
    TerminalStyle {
        font:      Font::mono(),
        bold:      Font::mono_bold(),
        text_size: TEXT,
        palette:   TerminalPalette::default(),
        pad:       10.0,
    }
}

#[view]
struct TerminalFixed {
    #[init]
    /// What the step does and what has to be seen.
    note:     Label,
    terminal: TerminalView,
}

impl Setup for TerminalFixed {
    fn setup(self: Weak<Self>) {
        self.note.set_text_size(14).set_multiline(true);
        self.note.place().t(4).lr(16).h(44);
        self.terminal.set_style(style());
        self.terminal.place().t(56).l(16).size(420, 200);
    }
}

impl TerminalFixed {
    fn say(self: Weak<Self>, text: &'static str) {
        from_main(move || {
            self.note.set_text(text);
        });
    }
}

fn shows(terminal: Weak<TerminalView>, row: usize, text: &'static str) -> Result<()> {
    wait_until(&format!("{text:?} on the row {row}"), move || {
        from_main(move || {
            !terminal.stale && terminal.shown.get(row).is_some_and(|shown| shown.text.trim_end() == text)
        })
    })
}

/// The place of the label of `row`, in points of the board.
fn row_place(terminal: Weak<TerminalView>, row: usize) -> (f32, f32) {
    from_main(move || terminal.labels.get(row).map_or((0.0, 0.0), |label| (label.x(), label.y())))
}

impl ViewTest for TerminalFixed {
    fn perform_test(view: Weak<Self>) -> Result<()> {
        let terminal = view.terminal;
        wait_until("the screen of the terminal", move || {
            from_main(move || terminal.screen.is_some())
        })?;

        view.say("40 by 8 remote cells fit the view: the text keeps its size");
        from_main(move || {
            terminal.set_fixed_size(Some((40, 8)));
            terminal.feed(b"\x1b[?25lfirst row\r\nsecond row");
        });
        shows(terminal, 0, "first row")?;
        let (size, cells) = from_main(move || (terminal.text_size(), terminal.size()));
        ensure!(
            (size - TEXT).abs() < 0.01,
            "the text is {size} points, not {TEXT}"
        );
        ensure!(
            cells.is_some_and(|cells| cells.columns == 40 && cells.lines == 8),
            "the screen is {cells:?}, not 40 by 8"
        );
        checkpoint("40 by 8 at 16 points")?;

        view.say("80 columns shrink the text to fit the width of the view");
        from_main(move || terminal.set_fixed_size(Some((80, 8))));
        let size = from_main(move || terminal.text_size());
        ensure!(
            (9.0..TEXT).contains(&size),
            "the text is {size} points for 80 columns"
        );
        let (grid, room) = from_main(move || {
            (
                80.0 * terminal.probe.cell_size().width,
                terminal.board.width() - terminal.pad() * 2.0,
            )
        });
        ensure!(
            grid <= room + 0.5,
            "80 columns take {grid} points, the room is {room}"
        );
        shows(terminal, 1, "second row")?;
        checkpoint("80 columns, smaller text")?;

        view.say("200 columns stop at 9 points and move sideways with the wheel");
        from_main(move || {
            terminal.set_fixed_size(Some((200, 8)));
            terminal.feed(b"\r\n");
            terminal.feed(RULER.as_bytes());
        });
        shows(terminal, 2, RULER)?;
        let size = from_main(move || terminal.text_size());
        ensure!(
            (size - 9.0).abs() < 0.01,
            "the text is {size} points for 200 columns, not 9"
        );
        let (left, _) = row_place(terminal, 0);
        let moved = from_main(move || terminal.wheel_sideways(Point { x: -120.0, y: 0.0 }));
        ensure!(moved, "the sideways wheel did not move the screen");
        let (after, _) = row_place(terminal, 0);
        ensure!(
            after < left,
            "the rows stayed at {after} after the wheel, from {left}"
        );
        checkpoint("200 columns at 9 points, moved left")?;

        view.say("40 rows in a view for fewer show the last rows, where the cursor is");
        from_main(move || {
            terminal.set_fixed_size(Some((40, 40)));
            terminal.reset();
            for _ in 0..39 {
                terminal.feed(b"\r\n");
            }
            terminal.feed(b"last row");
        });
        shows(terminal, 39, "last row")?;
        let (_, top) = row_place(terminal, 39);
        let (bottom, cell) = from_main(move || (terminal.board.height(), terminal.probe.cell_size().height));
        ensure!(
            top >= 0.0 && top + cell <= bottom,
            "the last row is at {top} with a cell of {cell}, the board is {bottom} high"
        );
        checkpoint("the last of 40 rows shows")?;

        view.say("no fixed size fits the screen to the view again");
        from_main(move || terminal.set_fixed_size(None));
        let size = from_main(move || terminal.text_size());
        ensure!(
            (size - TEXT).abs() < 0.01,
            "the text is {size} points after the fixed size ended"
        );
        checkpoint("fitted to the view again")
    }
}
