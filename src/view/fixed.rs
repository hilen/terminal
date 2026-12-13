//! A screen whose cell count comes from elsewhere, like the shell of another
//! machine that a view only shows. The text shrinks until every column fits
//! the width, down to `MIN_TEXT`, and below that the rows move sideways with
//! the wheel. A screen taller than the view shows its last rows, where the
//! cursor is.

use hilen::{
    gm::LossyConvert,
    refs::Weak,
    ui::{Keys, Point, Size, ViewFrame},
};
use log::debug;

use super::TerminalView;
use crate::screen::Cells;

const MIN_TEXT: f32 = 9.0;

impl TerminalView {
    /// Keeps the screen at `columns` by `lines`, whatever the size of the
    /// view. None fits the screen to the view again.
    pub fn set_fixed_size(mut self: Weak<Self>, size: Option<(u16, u16)>) {
        self.fixed = size.map(|(columns, lines)| Cells {
            columns: columns.max(1).into(),
            lines:   lines.max(1).into(),
        });
        self.shift = 0.0;
        debug!("the terminal keeps the size {:?}", self.fixed);
        self.fitted = Size::default();
        self.fit();
    }

    /// The text size of the rows now.
    pub(super) fn text_size(&self) -> f32 {
        match self.style {
            Some(_) if self.fixed.is_some() && self.fixed_text > 0.0 => self.fixed_text,
            Some(style) => style.text_size,
            None => 0.0,
        }
    }

    /// The text size a fixed screen fits the width of the view with, set on
    /// every row.
    pub(super) fn fit_fixed_text(mut self: Weak<Self>) {
        let (Some(style), Some(fixed)) = (self.style, self.fixed) else {
            return;
        };
        self.probe.set_text_size(style.text_size);
        let base = self.probe.cell_size().width;
        let columns: f32 = fixed.columns.lossy_convert();
        let room = self.board.width() - self.pad() * 2.0;
        let size = if base <= 0.0 || room <= 0.0 {
            style.text_size
        } else {
            (style.text_size * room / (columns * base)).clamp(MIN_TEXT.min(style.text_size), style.text_size)
        };
        self.fixed_text = size;
        self.probe.set_text_size(size);
        for label in self.labels.clone() {
            label.set_text_size(size);
        }
        self.shown.clear();
    }

    /// Where the first cell is, in points of the board.
    pub(super) fn origin(&self) -> Point {
        let pad = self.pad();
        let Some(fixed) = self.fixed else {
            return (pad, pad).into();
        };
        let cell = self.probe.cell_size();
        let lines: f32 = fixed.lines.lossy_convert();
        let tall = (lines * cell.height + pad * 2.0 - self.board.height()).max(0.0);
        (pad - self.shift.clamp(0.0, self.max_shift()), pad - tall).into()
    }

    /// How far a fixed screen wider than the view can move left.
    fn max_shift(&self) -> f32 {
        let Some(fixed) = self.fixed else {
            return 0.0;
        };
        let columns: f32 = fixed.columns.lossy_convert();
        (columns * self.probe.cell_size().width + self.pad() * 2.0 - self.board.width()).max(0.0)
    }

    /// A sideways turn of the wheel, or Shift with the wheel, moves a fixed
    /// screen wider than the view. True when the turn is used up here.
    pub(super) fn wheel_sideways(mut self: Weak<Self>, delta: Point) -> bool {
        if self.fixed.is_none() {
            return false;
        }
        let sideways = delta.x.abs() > f32::EPSILON;
        let along = if sideways {
            delta.x
        } else if Keys::modifiers().shift() {
            delta.y
        } else {
            return false;
        };
        let max = self.max_shift();
        if max <= 0.0 {
            return sideways;
        }
        self.shift = (self.shift - along).clamp(0.0, max);
        let (cells, cell) = self.cells();
        self.place_rows(cells, cell);
        self.place_buttons();
        true
    }
}
