#pragma once
#include <stddef.h>
#include <stdint.h>

typedef struct TerminalPty TerminalPty;
TerminalPty *terminal_pty_launch(int32_t, int32_t, const char *, const uint8_t *, size_t,
                               const uint8_t *, size_t, int32_t, int32_t);
void terminal_pty_retain(TerminalPty *);
void terminal_pty_drop(TerminalPty *);
const char *terminal_pty_error(void);
int64_t terminal_pty_read(TerminalPty *, uint8_t *, size_t, int32_t);
int64_t terminal_pty_write(TerminalPty *, const uint8_t *, size_t, int64_t);
int32_t terminal_pty_resize(TerminalPty *, int32_t, int32_t, int32_t, int32_t);
int32_t terminal_pty_status(TerminalPty *);
int32_t terminal_pty_pid(TerminalPty *);
