use crate::{
    app::App,
    ui::widgets::{glyph_format, progress_bar},
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Rect},
    prelude::{Stylize, Widget},
    style::Color,
    text::Line,
    text::Span,
    widgets::Paragraph,
};
use std::{iter, time::Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Work,
    Break,
    LongBreak,
}

pub const MODES: [u64; 5] = [5 * 60, 10 * 60, 25 * 60, 30 * 60, 60 * 60]; // seconds
pub const BREAK_SECS: u64 = 5 * 60;
pub const LONG_BREAK_SECS: u64 = 15 * 60;

pub fn render(app: &App, area: Rect, buf: &mut Buffer) {
    let time = format!(
        "{:02}:{:02}:{:02}",
        app.secs / 3600,
        (app.secs / 60) % 60,
        app.secs % 60
    );

    let [main_area, mode_area] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);

    let [central_area, _, phase_area, paused_area, dots_area] = Layout::vertical([
        Constraint::Length(8), // timer
        Constraint::Length(1), // gap
        Constraint::Length(1), // phase
        Constraint::Length(1), // paused status
        Constraint::Length(1), // cycle dots
    ])
    .flex(Flex::Center)
    .areas(main_area);

    let (phase, phase_color, timer_color) = match app.phase {
        Phase::Work => ("Work", Color::Yellow, Color::White),
        Phase::Break => ("Break", Color::Green, Color::Green),
        Phase::LongBreak => ("Long Break", Color::Blue, Color::Blue),
    };

    let [timer_area, _, progress_bar_area] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .flex(Flex::Center)
    .areas(central_area);

    Paragraph::new(glyph_format(&time))
        .fg(timer_color)
        .centered()
        .render(timer_area, buf);

    let (progress_filled, progress_empty) = progress_bar(
        app.secs,
        match app.phase {
            Phase::Work => MODES[app.mode],
            Phase::Break => BREAK_SECS,
            Phase::LongBreak => LONG_BREAK_SECS,
        },
    );

    Line::from(vec![progress_filled.fg(phase_color), progress_empty.gray()])
        .centered()
        .render(progress_bar_area, buf);

    Line::from(phase)
        .fg(phase_color)
        .bold()
        .centered()
        .render(phase_area, buf);

    if !app.running && !app.initial_screen {
        Line::from("(paused)".gray())
            .centered()
            .render(paused_area, buf);
    };

    let complete_cycles = if app.phase == Phase::LongBreak {
        4
    } else {
        (app.work_count % 4) as usize
    };

    let cycle_dots_text = format!(
        "{} {}/{}",
        iter::repeat_n("● ", complete_cycles)
            .chain(iter::repeat_n("○ ", 4 - complete_cycles))
            .collect::<String>(),
        complete_cycles,
        4
    );

    Line::from(cycle_dots_text.gray())
        .centered()
        .render(dots_area, buf);

    if !app.running {
        Line::from(vec![
            "Current Mode: ".gray(),
            format!("{} min", MODES[app.mode] / 60).green(),
        ])
        .centered()
        .render(mode_area, buf);
    }
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char(' ') => {
            app.running = !app.running;
            app.last_tick = Instant::now();
            app.initial_screen = app.secs == MODES[app.mode];
        }
        KeyCode::Char(n @ '1'..='5') if !app.running => app.set_mode(n as usize - '1' as usize),
        KeyCode::Char('r') if !app.running && key.modifiers.contains(KeyModifiers::ALT) => {
            app.set_mode(app.mode)
        }
        _ => {}
    }
}

pub fn hints() -> Vec<Span<'static>> {
    vec![
        " Start/Pause ".into(),
        "<Space>".blue().bold(),
        " Restart ".into(),
        "<Alt + R>".blue().bold(),
        " Change Mode ".into(),
        "<1-5>".blue().bold(),
    ]
}
