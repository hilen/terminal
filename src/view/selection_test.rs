//! A drag over the cells of a terminal selects the text under it, in both
//! directions, the way Alacritty does: a cell counts once the pointer is
//! past its middle. The terminal sits in its window the way banda shows it,
//! 16 points from the sides, with a pad of 10 around the cells.

use anyhow::{Result, ensure};
use hilen::{
    dispatch::from_main,
    gm::{
        LossyConvert,
        color::{GREEN, RED},
    },
    refs::Weak,
    text::Font,
    ui::{Container, Label, Point, Setup, Size, ViewData, ViewFrame, ViewTest, view},
    ui_test::{checkpoint, inject_touches, system_input::wait_until},
};

use crate::{TerminalPalette, TerminalStyle, TerminalView, screen::Screen};

/// The lines the drags go over. `wide` is in the columns 6 to 9, with a
/// space in the column 5 before it and in the column 10 after it. The third
/// line is `ls` output, a tab to the next stop of 8 after each name, so
/// `hilen-mobile` is in the columns 24 to 35.
const TEXT: &[u8] = b"hello wide world\r\nsecond line\r\napps\tdeps\tforks\thilen-mobile\x1b[?25l";
/// The row of the `ls` output and the column `hilen-mobile` starts in.
const TABBED: (usize, f32) = (2, 24.0);

#[view]
struct TerminalSelection {
    #[init]
    /// What the step does and what it has to select.
    note:     Label,
    terminal: TerminalView,
    /// Where the press of the drag was.
    press:    Container,
    /// Where the pointer let go.
    release:  Container,
}

impl Setup for TerminalSelection {
    fn setup(self: Weak<Self>) {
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
        self.press.set_color(GREEN);
        self.press.set_hidden(true);
        self.release.set_color(RED);
        self.release.set_hidden(true);
    }
}

/// The cells of the terminal in the points of the window.
#[derive(Clone, Copy)]
struct Grid {
    origin: Point,
    cell:   Size,
}

impl Grid {
    /// A point on the middle of `row`, `column` cells right of the left edge
    /// of the cells, so 5.5 is the middle of the column 5.
    fn at(self, column: f32, row: f32) -> Point {
        Point::new(
            self.origin.x + column * self.cell.width,
            self.origin.y + (row + 0.5) * self.cell.height,
        )
    }
}

impl TerminalSelection {
    fn grid(self: Weak<Self>) -> Grid {
        from_main(move || {
            let frame = self.terminal.absolute_frame();
            let pad = self.terminal.pad();
            Grid {
                origin: Point::new(frame.origin.x + pad, frame.origin.y + pad),
                cell:   self.terminal.probe.cell_size(),
            }
        })
    }

    fn selected(self: Weak<Self>) -> Option<String> {
        from_main(move || self.terminal.screen.as_ref().and_then(Screen::selected_text))
    }

    /// A press at `from`, a drag over the line to `to` and a release there,
    /// with a mark at both ends. `what` says the step, the text it selects
    /// has to be `wanted`.
    fn drag(self: Weak<Self>, what: &str, from: Point, to: Point, wanted: &str) -> Result<()> {
        let note = format!("{what}, green press, red release, selects {wanted:?}");
        from_main(move || {
            self.note.set_text(&note);
            // The marks are views of this one, the points are of the window.
            let origin = self.absolute_frame().origin;
            let (from, to) = (from - origin, to - origin);
            self.press.set_frame((from.x - 1.0, from.y - 10.0, 2.0, 20.0));
            self.press.set_hidden(false);
            self.release.set_frame((to.x - 1.0, to.y - 10.0, 2.0, 20.0));
            self.release.set_hidden(false);
        });
        let middle = f32::midpoint(from.x, to.x);
        inject_touches(format!(
            "{} {} b\n{middle} {} m\n{} {} m\n{} {} e",
            from.x, from.y, from.y, to.x, to.y, to.x, to.y
        ));
        let selected = self.selected();
        ensure!(
            selected.as_deref() == Some(wanted),
            "{what}: selected {selected:?}, wanted {wanted:?}"
        );
        self.drawn()?;
        checkpoint(&format!("{what}: {wanted:?} is inverse"))
    }

    /// Where the label of `row` draws the first char of `word`, in cells from
    /// the left edge of the cells.
    fn drawn_column(self: Weak<Self>, row: usize, word: &'static str, cell: f32) -> Option<f32> {
        from_main(move || {
            let label = *self.terminal.labels.get(row)?;
            let text = label.text().to_string();
            let byte = text.find(word)?;
            Some(label.text_layout_for(&text).x_on_line(0, byte) / cell)
        })
    }

    /// The terminal draws once after everything of a turn was read, so the
    /// rows show the selection a frame after the drag.
    fn drawn(self: Weak<Self>) -> Result<()> {
        wait_until("the rows of the terminal drawn", move || !self.terminal.stale)
    }
}

impl ViewTest for TerminalSelection {
    fn perform_test(view: Weak<Self>) -> Result<()> {
        wait_until("the screen of the terminal", move || {
            view.terminal.screen.is_some()
        })?;
        from_main(move || view.terminal.feed(TEXT));
        wait_until("the text on the rows", move || {
            view.terminal.shown.first().is_some_and(|row| row.text == "hello wide world")
        })?;
        checkpoint("the text")?;

        let grid = view.grid();
        // The middle of a cell itself is the left side, as in Alacritty, so
        // the points are a little off it.
        view.drag(
            "a drag to the right from the left half of w to the right half of e",
            grid.at(6.4, 0.0),
            grid.at(9.6, 0.0),
            "wide",
        )?;
        // The failure this prevents: this drag lost the e it began on and
        // the w under the pointer, and selected `id`.
        view.drag(
            "a drag to the left from the right half of e to the left half of w",
            grid.at(9.6, 0.0),
            grid.at(6.4, 0.0),
            "wide",
        )?;
        // A press just before a word, on the right half of the space,
        // starts the selection at the word, and the end takes the e once the
        // pointer is past its middle.
        view.drag(
            "a drag to the right from the right half of the space before w",
            grid.at(5.75, 0.0),
            grid.at(9.75, 0.0),
            "wide",
        )?;
        // A press just after a word, on the left half of the space, ends the
        // selection at the word, and the w counts with the pointer on its
        // left half.
        view.drag(
            "a drag to the left from the left half of the space after e",
            grid.at(10.25, 0.0),
            grid.at(6.25, 0.0),
            "wide",
        )?;

        // The failure this prevents: Alacritty keeps a tab in the cell it
        // began in, the label gave it no cell, and the rest of the row was
        // drawn a cell left for each tab. The drag took the right cells and
        // the highlight showed 3 cells left of the pointer.
        let (row, column) = TABBED;
        let drawn = view.drawn_column(row, "hilen-mobile", grid.cell.width);
        ensure!(
            drawn.is_some_and(|drawn| (drawn - column).abs() < 0.05),
            "hilen-mobile after 3 tabs is drawn in the column {drawn:?}, its cells start in the column {column}"
        );
        let row: f32 = row.lossy_convert();
        view.drag(
            "a drag over hilen-mobile after 3 tabs, drawn on its own cells",
            grid.at(column + 0.4, row),
            grid.at(column + 11.6, row),
            "hilen-mobile",
        )?;
        Ok(())
    }
}
