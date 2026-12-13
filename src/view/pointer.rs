//! The pointer over the screen of a shell. A press and a drag select text,
//! a click opens a link, the link under the pointer gets a line under it, a
//! double click takes a word, and the wheel scrolls or goes to the program.

use alacritty_terminal::index::Side;
use hilen::{
    gm::LossyConvert,
    refs::Weak,
    system::open_url,
    ui::{Keys, NamedKey, Point, Touch, UIManager, ViewData, ViewFrame},
};
use log::{debug, info, warn};

use super::TerminalView;
use crate::{keys, screen::Pick};

/// A point over the cells: the cell under it, and the half of that cell it
/// is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    column: usize,
    row:    usize,
    side:   Side,
}

impl TerminalView {
    /// The cell under a point of the board.
    fn cell_at(&self, point: Point) -> (usize, usize) {
        let cell = self.probe.cell_size();
        let origin = self.origin();
        let index = |at: f32, cell: f32| -> usize {
            if cell <= 0.0 {
                return 0;
            }
            (at / cell).floor().max(0.0).lossy_convert()
        };
        (
            index(point.x - origin.x, cell.width),
            index(point.y - origin.y, cell.height),
        )
    }

    /// The cell under a point of the board, and the side of its middle the
    /// point is on, the way Alacritty tells it. Right of the last column is
    /// the right side of that column.
    fn spot_at(&self, point: Point) -> Spot {
        let (column, row) = self.cell_at(point);
        let width = self.probe.cell_size().width;
        let columns = self.screen.as_ref().map_or(0, |screen| screen.size().columns);
        let past_middle = width > 0.0 && {
            let start: f32 = column.lossy_convert();
            (point.x - self.origin().x) / width - start > 0.5
        };
        let side = if past_middle || column >= columns {
            Side::Right
        } else {
            Side::Left
        };
        Spot { column, row, side }
    }

    /// A press and a drag select text, a plain click takes a selection
    /// away and keeps the link under it for `open_clicked`. A selection runs
    /// from the side of the pressed cell the press was on to the side of the
    /// cell under the pointer, so a cell counts once the pointer is past its
    /// middle, in both directions.
    pub(super) fn touched(mut self: Weak<Self>, touch: Touch) {
        let at = self.spot_at(touch.position);
        let mut pressed = self.pressed;
        let mut clicked = None;
        let mut tapped = false;
        let mut selected = false;
        let Some(screen) = &mut self.screen else {
            return;
        };
        if touch.is_began() {
            screen.clear_selection();
            pressed = Some(at);
            self.log_point("a press", touch.position, at);
        } else if touch.is_moved() {
            if let Some(from) = pressed.take_if(|from| *from != at) {
                debug!(
                    "a drag selects from column {} of row {}, {:?} of its middle",
                    from.column, from.row, from.side
                );
                screen.select_from(from.column, from.row, from.side, Pick::Cells);
            }
            if pressed.is_none() {
                screen.select_to(at.column, at.row, at.side);
            }
        } else {
            tapped = pressed.is_some();
            clicked = pressed.take().and_then(|from| screen.link_at(from.column, from.row));
            if !tapped {
                let chars = screen.selected_text().map_or(0, |text| text.chars().count());
                selected = chars > 0;
                self.log_point(&format!("a drag of {chars} chars ends"), touch.position, at);
            }
        }
        // A tap on a link opens the link and no keyboard.
        let opens_keyboard = tapped && clicked.is_none();
        self.pressed = pressed;
        self.clicked = clicked;
        self.draw_soon();
        if opens_keyboard {
            self.ask_for_keyboard();
        }
        if selected {
            self.selection_made();
        }
    }

    /// Where a press or the end of a drag was, in the points of the board
    /// and of the window, and the cell it took. With a picture of the
    /// screen it shows whether the cell under the pointer is the one drawn
    /// there.
    fn log_point(&self, what: &str, point: Point, spot: Spot) {
        let origin = self.board.absolute_frame().origin;
        let cell = self.probe.cell_size();
        debug!(
            "{what} at {:.1}, {:.1} of the board, {:.1}, {:.1} of the window: column {} of row {}, {:?}, cell {:.2} by {:.2}, pad {:.1}",
            point.x,
            point.y,
            point.x + origin.x,
            point.y + origin.y,
            spot.column,
            spot.row,
            spot.side,
            cell.width,
            cell.height,
            self.pad()
        );
    }

    /// A click with no drag and no second click after it: its link opens
    /// in the browser, a place in a file goes to the owner.
    pub(super) fn open_clicked(mut self: Weak<Self>) {
        let Some(link) = self.clicked.take() else {
            return;
        };
        if link.place {
            info!("the place {} of the terminal was clicked", link.url);
            self.place_tapped.trigger(link.url);
            return;
        }
        let url = link.url;
        // The query of an address can hold a token, it stays out of the log.
        let address = url.split(['?', '#']).next().unwrap_or_default();
        info!("opening the link {address} of the terminal");
        if let Err(err) = open_url(&url) {
            warn!("the link {address} of the terminal did not open: {err:#}");
        }
    }

    /// The pointer moved over the window. Over the cells the link under it
    /// gets a line under it.
    pub(super) fn pointer_moved(self: Weak<Self>, point: Point) {
        let frame = self.absolute_frame();
        let cell =
            (!self.is_hidden_in_tree() && frame.contains(point)).then(|| self.cell_at(point - frame.origin));
        self.hover(cell);
    }

    pub(super) fn hover(mut self: Weak<Self>, cell: Option<(usize, usize)>) {
        let Some(screen) = &mut self.screen else {
            return;
        };
        if screen.hover(cell) {
            self.draw_soon();
        }
    }

    /// A double click selects the word under it.
    pub(super) fn pick_word(mut self: Weak<Self>, touch: Touch) {
        let (column, row) = self.cell_at(touch.position);
        if let Some(screen) = &mut self.screen {
            screen.select_from(column, row, Side::Left, Pick::Words);
            self.draw_soon();
            self.selection_made();
        }
    }

    /// The wheel turned somewhere in the app. Over the terminal it moves
    /// the view over what scrolled away, and inside a program that draws
    /// the whole screen it is the arrow keys of that program.
    pub(super) fn wheeled(mut self: Weak<Self>, delta: Point) {
        if self.is_hidden_in_tree() || !self.absolute_frame().contains(UIManager::cursor_position()) {
            return;
        }
        if self.wheel_sideways(delta) {
            return;
        }
        let cell = self.probe.cell_size().height;
        if cell <= 0.0 {
            return;
        }
        self.wheel += delta.y;
        let lines = (self.wheel / cell).trunc();
        if lines == 0.0 {
            return;
        }
        self.wheel -= lines * cell;
        let lines: i32 = lines.lossy_convert();
        let cell_at = self.cell_at(UIManager::cursor_position() - self.absolute_frame().origin);
        let Some(screen) = &mut self.screen else {
            return;
        };
        let (column, row) = cell_at;
        let presses = usize::try_from(lines.unsigned_abs()).unwrap_or(1);
        if let Some(report) = screen.wheel_report(lines > 0, column, row) {
            self.send(report.repeat(presses));
        } else if screen.wheel_as_arrows() {
            let key = if lines > 0 {
                NamedKey::ArrowUp
            } else {
                NamedKey::ArrowDown
            };
            let Some(code) = keys::named(key, Keys::modifiers(), screen.application_cursor()) else {
                return;
            };
            self.send(code.repeat(presses));
        } else if !screen.full_screen() {
            screen.scroll(lines);
            self.draw_soon();
        }
    }
}
