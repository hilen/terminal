//! The keys a screen keyboard lacks, in a row that rides on top of it: Esc,
//! Tab, Ctrl, the 4 arrows and a key that sends the keyboard away.

use hilen::{
    Event,
    gm::LossyConvert,
    refs::Weak,
    ui::{Container, NamedKey, Rect, Setup, ToolButton, ViewData, ViewFrame, ViewSubviews, ViewTouch, view},
};

use crate::view::TerminalStyle;

/// The height of the row, a finger needs that much.
pub(crate) const ROW_HEIGHT: f32 = 44.0;

/// What a key of the row is.
#[derive(Clone, Copy)]
pub(crate) enum RowKey {
    /// A key the shell gets, like Esc or an arrow.
    Named(NamedKey),
    /// Lit by a tap, it counts for the next key only.
    Ctrl,
    /// Sends the screen keyboard away.
    Hide,
}

/// What a key shows: a word, or a Lucide icon the crate carries.
#[derive(Clone, Copy)]
enum Face {
    Text(&'static str),
    Icon(&'static [u8], &'static str),
}

const KEYS: [(RowKey, Face); 8] = [
    (RowKey::Named(NamedKey::Escape), Face::Text("esc")),
    (RowKey::Named(NamedKey::Tab), Face::Text("tab")),
    (RowKey::Ctrl, Face::Text("ctrl")),
    (
        RowKey::Named(NamedKey::ArrowLeft),
        Face::Icon(include_bytes!("icons/arrow-left.svg"), "terminal-arrow-left.svg"),
    ),
    (
        RowKey::Named(NamedKey::ArrowDown),
        Face::Icon(include_bytes!("icons/arrow-down.svg"), "terminal-arrow-down.svg"),
    ),
    (
        RowKey::Named(NamedKey::ArrowUp),
        Face::Icon(include_bytes!("icons/arrow-up.svg"), "terminal-arrow-up.svg"),
    ),
    (
        RowKey::Named(NamedKey::ArrowRight),
        Face::Icon(
            include_bytes!("icons/arrow-right.svg"),
            "terminal-arrow-right.svg",
        ),
    ),
    (
        RowKey::Hide,
        Face::Icon(
            include_bytes!("icons/keyboard-off.svg"),
            "terminal-keyboard-off.svg",
        ),
    ),
];

/// The row of keys. The terminal shows it while the screen keyboard is up
/// for it and places it on top of the keyboard.
#[view]
pub(crate) struct KeyRow {
    /// A key of the row was tapped.
    pub tapped: Event<RowKey>,

    buttons: Vec<Weak<ToolButton>>,
    ctrl:    Weak<ToolButton>,

    /// A thin line between the screen of the shell and the keys.
    #[init]
    line: Container,
}

impl Setup for KeyRow {
    fn setup(mut self: Weak<Self>) {
        self.line.place().t(0).lr(0).h(1);

        let count: f32 = KEYS.len().lossy_convert();
        for (index, (key, face)) in KEYS.into_iter().enumerate() {
            let button = self.add_view::<ToolButton>();
            match face {
                Face::Text(text) => button.set_text(text),
                Face::Icon(data, name) => button.set_icon_data(data, name),
            };
            button.set_centered(true);
            // A press on a key leaves the keys with the terminal. Without
            // this the press takes the selection, and the keyboard leaves.
            button.set_keeps_selection(true);
            button.on_tap(move || self.tapped.trigger(key));

            let index: f32 = index.lossy_convert();
            button.place().custom(move |frame: &mut Rect| {
                let size = self.size();
                let width = size.width / count;
                *frame = (width * index, 1.0, width, (size.height - 1.0).max(0.0)).into();
            });

            if matches!(key, RowKey::Ctrl) {
                self.ctrl = button;
            }
            self.buttons.push(button);
        }
    }
}

impl KeyRow {
    /// The font and the colors of the terminal, so the keys look like a
    /// part of it. A pressed key gets the bright black of the palette, the
    /// lit Ctrl key is inverse.
    pub(crate) fn set_style(self: Weak<Self>, style: &TerminalStyle) {
        let palette = style.palette;
        self.set_color(palette.background);
        self.line.set_color(palette.named[8]);
        for button in &self.buttons {
            button.set_font(style.font).set_text_size(style.text_size);
            button.set_tint(palette.text);
            button.set_hover_color(palette.background);
            button.set_pressed_color(palette.named[8]);
            button.set_on_color(palette.text);
            button.set_on_hover_color(palette.text);
            button.set_on_tint(palette.background);
        }
    }

    /// The Ctrl key is lit: the next key goes out with Ctrl.
    pub(crate) fn ctrl_lit(&self) -> bool {
        self.ctrl.is_on()
    }

    /// Lights the Ctrl key, or puts it out.
    pub(crate) fn set_ctrl(self: Weak<Self>, on: bool) {
        self.ctrl.set_on(on);
    }
}
