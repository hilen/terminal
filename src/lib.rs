//! A terminal for hilen apps: the screen of a shell with its colors, its
//! keys and a selection, and on a desktop a shell on this machine to show
//! in it.

#![allow(incomplete_features)]
#![feature(specialization)]
#![feature(arbitrary_self_types)]

#[cfg(feature = "ui-tests")]
use std::hint::black_box;

mod kept;
mod key_row;
mod keys;
mod link;
mod palette;
mod screen;
mod view;

/// A shell on this machine needs a pty, a phone and a browser have none.
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
mod local;
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
mod shell;

pub use kept::KeptScreen;
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
pub use local::LocalTerminal;
pub use palette::TerminalPalette;
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
pub use shell::LocalShell;
pub use view::{LineButton, TerminalSize, TerminalStyle, TerminalView};

/// Every test registers through a ctor that nothing calls by name, so a
/// linker drops the whole rlib and its tests with it, and the runner quietly
/// runs fewer. The runner calls this first.
#[cfg(feature = "ui-tests")]
pub fn keep_linked() {
    black_box(());
}
