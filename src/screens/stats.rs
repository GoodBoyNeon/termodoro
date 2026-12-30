use chrono::NaiveDate;
use chrono::{Datelike, Days, Local};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::Stylize;
use ratatui::prelude::Widget;
use ratatui::text::{Line, Span};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Rect},
    style::{Color, Style},
};

use crate::app::App;

const LABEL_WIDTH: u16 = 4;

const MONTH_SQUARE: [&str; 2] = ["████"; 2];
const WEEK_SQUARE: [&str; 4] = ["████████"; 4];

static GRAY: ratatui::prelude::Style = Style::new().fg(Color::Gray);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatsView {
    Week,
    Month,
    Year,
}

pub fn handle_key(view: &mut StatsView, key: KeyEvent) {
    match key.code {
        KeyCode::Char('w') => *view = StatsView::Week,
        KeyCode::Char('m') => *view = StatsView::Month,
        KeyCode::Char('y') => *view = StatsView::Year,
        _ => {}
    }
}

fn color(minutes: u64) -> Color {
    match minutes {
        0 => Color::Rgb(45, 51, 59),
        1..=25 => Color::Rgb(14, 68, 41),
        26..=60 => Color::Rgb(0, 109, 50),
        61..=120 => Color::Rgb(38, 166, 65),
        _ => Color::Rgb(57, 211, 83),
    }
}

pub fn render(app: &App, view: StatsView, area: Rect, buf: &mut Buffer) {
    let [switch_area, view_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);

    let option = |name: &str, option_view: StatsView| {
        if view == option_view {
            format!("[{name}]").yellow().bold()
        } else {
            format!(" {name} ").gray()
        }
    };

    Line::from(vec![
        option("Week", StatsView::Week),
        option("Month", StatsView::Month),
        option("Year", StatsView::Year),
    ])
    .centered()
    .render(switch_area, buf);

    match view {
        StatsView::Week => render_week(app, view_area, buf),
        StatsView::Month => render_month(app, view_area, buf),
        StatsView::Year => render_year(app, view_area, buf),
    };
}

fn render_week(app: &App, area: Rect, buf: &mut Buffer) {
    let days = 7;

    if days == 0 || area.height < 3 {
        return;
    }

    let [area] = Layout::horizontal([Constraint::Length(7 * 8 + 6 * 2)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(8)])
        .flex(Flex::Center)
        .areas(area);

    let today = Local::now().date_naive();
    let start = today - Days::new(u64::from(days - 1));

    for day in 0..days {
        let x = area.x + day * 10;
        let date = start + Days::new(day.into());

        if date > today {
            break;
        }

        buf.set_string(x, area.y, date.format("%a").to_string(), GRAY);
        let minutes = app.history.get(&date).copied().unwrap_or(0);
        for (i, row) in (0u16..).zip(WEEK_SQUARE) {
            buf.set_string(x, area.y + 2 + i, row, Style::new().fg(color(minutes)));
        }
    }

    draw_summary(app, start, "in the last 7 days", area.x, area.y + 7, buf);
}

fn render_month(app: &App, area: Rect, buf: &mut Buffer) {
    let today = Local::now().date_naive();
    let first = today.with_day(1).unwrap();
    let days = today.num_days_in_month();

    let offset = first.weekday().num_days_from_sunday() as u16;
    let rows = (offset + days as u16).div_ceil(7);

    let [area] = Layout::horizontal([Constraint::Length(7 * 4 + 6 * 1)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(rows * 3 + 3)])
        .flex(Flex::Center)
        .areas(area);

    for (col, name) in (0u16..).zip(["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]) {
        buf.set_string(area.x + col * 5, area.y, name, GRAY);
    }

    for day in 1u16..(days as u16 + 1) {
        let box_number = offset + day - 1;
        let row = box_number / 7;
        let col = box_number % 7;

        let date = first + Days::new(u64::from(day) - 1);

        let (glyph, style) = if date > today {
            ("░░░░", GRAY)
        } else {
            let minutes = app.history.get(&date).copied().unwrap_or(0);
            ("████", Style::new().fg(color(minutes)))
        };

        for (i, txt) in (0u16..).zip(MONTH_SQUARE) {
            buf.set_string(area.x + col * 5, area.y + 2 + row * 3 + i, glyph, style);
        }
    }

    draw_summary(app, first, "this month", area.x, area.y + 2 + rows * 3, buf);
}

fn render_year(app: &App, area: Rect, buf: &mut Buffer) {
    let weeks = (area.width.saturating_sub(LABEL_WIDTH) / 2).min(53);
    if weeks == 0 || area.height < 10 {
        return;
    }

    let [area] = Layout::horizontal([Constraint::Length(LABEL_WIDTH + weeks * 2)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(10)])
        .flex(Flex::Center)
        .areas(area);

    let today = Local::now().date_naive();
    let this_sunday = today - Days::new(today.weekday().num_days_from_sunday().into());
    let start = this_sunday - Days::new(7 * u64::from(weeks - 1));

    for (row, name) in [(1, "Mon"), (3, "Wed"), (5, "Fri")] {
        buf.set_string(area.x, area.y + 1 + row, name, GRAY);
    }

    for week in 0..weeks {
        let sunday = start + Days::new(7 * u64::from(week));
        let x = area.x + LABEL_WIDTH + week * 2;

        // month name above the first week of each month
        if sunday.month() != (sunday - Days::new(7)).month() && x + 3 <= area.right() {
            buf.set_string(x, area.y, sunday.format("%b").to_string(), GRAY);
        }

        for day in 0..7u16 {
            let date = sunday + Days::new(day.into());
            if date > today {
                break;
            }
            let minutes = app.history.get(&date).copied().unwrap_or(0);
            buf.set_string(x, area.y + 1 + day, "■", Style::new().fg(color(minutes)));
        }
    }

    draw_summary(
        app,
        start,
        &format!("in the last {weeks} weeks"),
        area.x,
        area.y + 9,
        buf,
    );
}

fn draw_summary(app: &App, start: NaiveDate, period: &str, x: u16, y: u16, buf: &mut Buffer) {
    let total: u64 = app
        .history
        .iter()
        .filter(|(date, _)| **date >= start)
        .map(|(_, minutes)| *minutes)
        .sum();

    let text = format!("{}h {}m focused {period}", total / 60, total % 60);
    buf.set_string(x, y, text, GRAY);
}

pub fn hints() -> Vec<Span<'static>> {
    vec![" Week/Month/Year ".into(), "<W/M/Y>".blue().bold()]
}
