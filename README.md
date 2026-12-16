# terminal

A terminal for apps on [hilen](https://github.com/hilen/test-engine): the screen of a shell
with its colors and its cursor, the keys, a selection with the mouse, copy and paste,
the wheel over what scrolled away, and links that open in the browser. On a desktop it also starts the login shell of
the user in a pty, or runs another program there. `vim`, `htop` and `ssh` work in it.

The emulator is the [alacritty_terminal](https://github.com/alacritty/alacritty/tree/master/alacritty_terminal)
crate. Each row of the screen is 1 hilen label on a cell grid, with a color behind its
cells.

## Use

```toml
terminal = { git = "https://github.com/hilen/terminal", rev = "<full sha>" }
```

- `TerminalView` shows a shell that runs anywhere. The app feeds it what the shell
  prints with `feed`, and sends what its `keys` event gives out to that shell. Its
  `resized` event fires when the screen gets a size, the first one too, and the shell
  has to hear of it. `reset` gives an empty screen of the same size, for a stream that
  starts again from its first byte. banda shows its shells on other machines this way.
- `feed_kept` reads bytes a shell printed before the view, like what a holder of the
  shell kept and a new stream starts with. A question in them got its answer when it
  was asked, so no answer goes out and nothing reaches the clipboard. An answer sent
  again reaches the shell as typed text, like `11;rgb:fefe/fbfb/ecec` for a color
  question. Bytes that come before the view has a size wait, and keep their kind.
- A shell can run on while no view shows it. `take_screen` takes the screen out of a
  view as a `KeptScreen`, with what scrolled away and the modes of the program in it,
  and `put_screen` shows it in the next view at once, with no build from the first
  byte. `resized` fires only when the new view fits another count of cells. While no
  view has it, the owner feeds it with `KeptScreen::feed`, which gives back the answers
  for the shell, or with `KeptScreen::feed_kept`. banda keeps a terminal this way while
  another tab is open.
- `set_fixed_size(Some((columns, lines)))` keeps the screen at that count of cells,
  whatever the size of the view, like a shell that runs at another size on another
  machine. `resized` fires only when that count changes. The text shrinks until every
  column fits the width, down to 9 points, and below that a sideways turn of the wheel,
  or Shift with the wheel, moves the rows. A screen taller than the view shows its last
  rows. `None` fits the screen to the view again. Remote Admin shows a support session
  this way.
- `LocalTerminal` is a `TerminalView` with the login shell of this machine in it, made
  by `LocalShell`. `start(folder)` starts the shell in that folder once the view has a
  size. Dropping it closes the pty, which hangs the shell up, like a closed terminal
  window. codeloom shows its terminal panel this way. A phone and a browser build have
  no `LocalTerminal` and no `LocalShell`.
- `LocalTerminal` also runs a program in place of the shell: `run(folder, command)`
  takes the program and its arguments and finds it on the `PATH` of the app. The pty is
  its terminal, so it prints its colors and reads the keys. `ended` fires with the exit
  code of the shell or the program, with none when a signal ended it. `interrupt()`
  sends Ctrl C to what runs, the way the key does. `print(text)` puts a text of the app
  on the screen, like a note on how the program ended. It takes the escape codes a
  program prints, and a new line is `\r\n`. codeloom runs the program of the open file
  this way.
- `lines()` of `LocalTerminal` and `TerminalView` gives every line printed so far, the
  scrollback first, as plain text with no escape codes. A line the terminal wrapped onto
  more rows comes back whole. Everything is there when `ended` fires, so the app can
  read what the program said at its end. codeloom finds the first error of a build this
  way.
- `set_line_buttons` puts buttons right after the text of printed lines. Each
  `LineButton` names its line in `lines()`, its title and its color. A button is text of
  the terminal, in its font and size on the cell grid, in that color with nothing
  behind it, and inverse under the pointer with a hand cursor. It moves with its line
  when the view scrolls, and hides while the line is out of view. A tap fires
  `line_button_tapped` with the place of the button in the list, and an empty list
  takes them all away. codeloom puts `[Apply]` after a fix the compiler suggests this
  way.
- `TerminalStyle` holds a mono font, the bold font, the text size, the gap to the edge
  and a `TerminalPalette`. The default palette is Atelier Dune Light in the light theme
  and Bamboo in the dark one.
- On a phone a tap on the terminal brings the screen keyboard up, with
  `ScreenKeyboard::open_for` of hilen. A row of keys rides on top of it, the keys a
  screen keyboard lacks: Esc, Tab, Ctrl and the 4 arrows, and at the right end a key
  that sends the keyboard away. Ctrl counts for 1 key: a tap lights it, the next key
  goes out with Ctrl, a letter of the keyboard or an arrow of the row, then it is off.
  The row has the font and the colors of the `TerminalStyle`, a pressed key gets the
  bright black of the palette and the lit Ctrl key is inverse. While the keyboard is up
  the screen of the shell ends above the row, and the shell hears of its new size once,
  when the keyboard stands still. A tap on a link opens the link and no keyboard, and
  `focus` brings none either. The row is `src/key_row.rs`, its icons are Lucide files in
  `src/icons`, built into the crate.
- A click on a link opens it in the browser, with `open_url` of hilen, which works on
  every platform. A link is an `http` or `https` address a program printed, found by
  [linkify](https://github.com/robinst/linkify) in the whole line, so an address the
  terminal wrapped onto more rows opens whole. A link a program marked with OSC 8, the
  escape code of a link in a terminal, opens its own address. Any other kind, like
  `javascript:` or `file:`, does not open. The link opens only when no second click
  follows, about 250 ms later, so a double click still selects a word, and a drag still
  selects text. The link under the pointer gets a line under it and a hand cursor.
- A place in a file a program printed, like `src/main.rs:3:7` of a compiler error or a
  panic, is a link too: a path with a dot or a slash in it, a line number and maybe a
  column. A click on it fires `place_tapped` with that text, and the app finds the file,
  it does not open in the browser. codeloom opens it in its editor this way.
- A drag selects the cells under it, in both directions. A cell counts once the
  pointer is past its middle, the way Alacritty selects. A double click takes a word.
  A tab a program printed stays in the cell it began in, so a copy has the tab, and
  the label draws that cell as a space, so the columns of `ls` stay in their places.
- Copy is Cmd C and paste Cmd V on Apple systems, where Ctrl with a letter stays a key
  of the shell. On Windows and Linux Ctrl V and Ctrl Shift V paste, as in every other
  app there, and Ctrl Shift C copies. Ctrl C stays the interrupt of the shell, also
  over a selection. Alt C and Alt V, `KeyCombo::app` of hilen, work there too. The code
  is `src/view/clipboard.rs`. A selection copies also after the shell or the program
  ended, paste needs one that runs. All are `Keymap::take` bindings: they keep the
  press, so the shell never gets it, and a terminal that does not have the keys,
  `has_keys`, lets the press go on to the view that has them.
- `set_copies_selection(true)` puts a selection on the clipboard the moment a drag or
  a double click makes it, with no key, like `save_to_clipboard` of Alacritty. It is
  off by default. term turns it on.

## Tests

`cargo test` runs the unit tests. The UI tests drive a `TerminalView` with real
touches, through the runner of hilen with all its flags:

```sh
cargo run --features ui-tests --bin terminal-ui-test -- --list
cargo run --features ui-tests --bin terminal-ui-test -- --headless --test-name "Terminal kept"
cargo run --features ui-tests --bin terminal-ui-test -- --test-name "Terminal selection" --shots /abs/dir
```

The runner also holds the tests of hilen itself, so a run of the crate names its
tests, `Terminal kept`, `Terminal selection`, `Terminal clipboard`, `Terminal fixed` and `Terminal heavy`. `Terminal heavy` runs
`seq` with about 7.9 MB of output in a `LocalTerminal` and prints how long the parse
alone takes next to the whole path from the pty to the last drawn row, the place to
look when the drawing gets slower. `--shots` saves a picture of every
checked state. On a machine with no Rust, each command runs through `far`.

## The hilen pin

The views of this crate are hilen views, so an app that uses it pins the same hilen
commit as this crate. Two commits give Cargo 2 copies of hilen, and the views of this
crate then fit in none of the windows of the app. A hilen update moves this crate
first, then the apps.
