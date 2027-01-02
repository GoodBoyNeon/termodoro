<div align="center">

# 🍅 Termodoro

**A Pomodoro timer that lives in your terminal.**

Built with [Rust](https://www.rust-lang.org/) and [Ratatui](https://ratatui.rs/).

<img src="assets/timer.png" alt="Termodoro timer screen" width="700">

</div>

---

## ✨ Features

- ⏱️ **Big block digits** you can read from across the room
- 📊 **Progress bar** that fills as you go
- 🔁 **Automatic cycle** of work and breaks, with a long break after every 4th session
- 🎛️ **Five work lengths:** 5, 10, 25, 30 and 60 minutes
- 🧘 **Distraction-free:** the border and hints disappear while the timer runs
- 💾 **Session history** saved locally as CSV

## 🚀 Getting started

You need a recent stable [Rust toolchain](https://rustup.rs/). Clone this repository, then from its folder run:

```sh
cargo run --release
```

To install it on your system:

```sh
cargo install --path .
```

## ⌨️ Keys

| Key                 | Action                                     |
| ------------------- | ------------------------------------------ |
| `Space`             | Start or pause                             |
| `1` `2` `3` `4` `5` | 5, 10, 25, 30 or 60 minutes (while paused) |
| `Alt` + `R`         | Restart (while paused)                     |
| `Tab`               | Switch between Timer and Stats             |
| `q`                 | Quit                                       |

Start, mode and restart keys work on the Timer tab.

## 🔄 The cycle

```
Work → Break (5 min) → Work → Break → Work → Break → Work → Long Break (15 min)
```

## 💾 Your data

Each finished work session adds one `date,minutes` line to `termodoro/sessions.csv` in your data directory:

| OS      | Data directory                                         |
| ------- | ------------------------------------------------------ |
| Linux   | `~/.local/share/termodoro/sessions.csv`                |
| macOS   | `~/Library/Application Support/termodoro/sessions.csv` |
| Windows | `<%APPDATA%>/termodoro/sessions.csv`                   |

Everything stays on your machine.

## 🗺️ Roadmap

- [x] Timer with work and break phases
- [x] Tabs
- [x] Save sessions
- [x] GitHub-style focus heatmap
