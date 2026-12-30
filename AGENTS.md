# Termodoro

Pomodoro TUI in Rust using ratatui and crossterm.

## How to work

- Keep answers concise.
- Prefer minimal abstraction. No new traits, layers or crates unless they are needed.

## Commands

- `cargo run`
- `cargo check`
- `cargo clippy`
- `cargo fmt`

## Layout

| File                   | Contents                                                           |
| ---------------------- | ------------------------------------------------------------------ |
| `src/main.rs`          | Module declarations and entry point                                |
| `src/app.rs`           | `App`, `Screen`, main loop, tick, phases, keys, tab bar and border |
| `src/data.rs`          | Empty, meant for saving and loading sessions                       |
| `src/screens/timer.rs` | `Phase`, `MODES`, break lengths, Timer tab drawing                 |
| `src/screens/stats.rs` | Stats tab (placeholder)                                            |
| `src/ui/widgets.rs`    | Digit glyphs, `glyph_format`, `progress_bar`                       |

## Behavior

- Modes are 5, 10, 25, 30 and 60 minutes, stored in seconds. Default is 25.
- Break is 5 minutes. Every 4th work session gets a 15 minute long break.
- The next phase starts automatically.
- The progress bar fills up as time passes. Its total is the current phase's length.
- The border, tabs and hints are hidden on the Timer tab while the timer runs.
- The timer keeps running while the Stats tab is open.

## Keys

| Key     | Action         | Where                   |
| ------- | -------------- | ----------------------- |
| `Tab`   | Switch tab     | Everywhere              |
| `q`     | Quit           | Everywhere              |
| `Space` | Start or pause | Timer                   |
| `1`-`5` | Change mode    | Timer, when not running |
| `Alt+R` | Restart        | Timer, when not running |
