//! The UI tests of the terminal, with every flag of the `ui-test` runner of
//! hilen: `--list`, `--headless`, `--test-name`, `--shots` and human mode.

use std::collections::BTreeMap;

use anyhow::Result;
use hilen::ui_test::{UITestEntry, runner::run_cli};

fn all_tests() -> BTreeMap<String, UITestEntry> {
    terminal::keep_linked();
    hilen::UI_TESTS.lock().clone()
}

fn main() -> Result<()> {
    run_cli(all_tests)
}
