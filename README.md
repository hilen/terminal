# Terminal

A terminal emulator and local shell session for Hilen on macOS ARM64. The
session uses `std.terminal` to open a pseudo-terminal and a C binding to give
it to the child process.

Use the `terminal` package at the repository root to own a session or feed
an existing stream into a screen. Use the `terminal_view` package in
[`view`](view/) to display a local session in Hilen UI. Declare `terminal`
as a direct dependency if you also use its types.

## Local sessions

`start_shell(folder, columns, rows)` starts the user's login shell.
`run_terminal(folder, command, columns, rows)` takes an executable and its
arguments as separate array entries. Both return a `TerminalSession`.

Call `poll(0)` from the UI loop to move input and output without waiting for
the child. A successful poll reports whether the screen or exit status changed.
Read `ended` for the exit code or signal after the session drains the output.
`screen.lines` returns the plain text with scrollback and joins wrapped rows.
`print_output` adds a message to the screen. Use carriage return and newline
together to start a new line at the left edge.

`key`, `paste`, and `interrupt` queue input. `resize` updates the screen and
the child's terminal size. `close` closes the terminal and stops its child.

For a remote session, set `TerminalSession.remote` with callbacks for input
and resize. Deliver output with `receive_output`. Set `kept` for replayed
output so the terminal does not answer old queries.

## Screens and views

`terminal.new(columns, rows)` creates a screen for an existing stream.
`feed` returns any replies the program expects. Use `feed_kept` to replay
stored output without sending replies. `frame` returns the cells, colors,
selection, and cursor for the viewport.

`TerminalView` sizes its grid to the available space. Use `start` for a login
shell and `run_command` for a program. `TerminalViewStyle` sets the font,
text size, padding, and light and dark palettes. A file-location click sets
`opened` to a path, line, and optional column. The caller opens the file and
uses the session's working folder to resolve a relative path.

Use `set_line_actions` to place buttons next to logical output lines.
Register `on_line_action` to receive the action number when a button
is pressed.

## Tests

From the repository root, `far hl test .` runs the emulator and session tests.
`far hl test tests` checks the package from a separate consumer. From
`view`, `far hl test . --filter terminal_view` checks pixels, pointer input,
selection, and keyboard input in a headless view.
