use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Margin, Rect},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, Paragraph, Widget},
};
use std::{
    io,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Work,
    Break,
    LongBreak,
}

const MODES: [u64; 5] = [5 * 60, 10 * 60, 25 * 60, 30 * 60, 60 * 60]; // seconds
const BREAK_SECS: u64 = 5 * 60;
const LONG_BREAK_SECS: u64 = 15 * 60;

impl Default for App {
    fn default() -> Self {
        Self {
            mode: 2,
            secs: MODES[2],
            running: false,
            screen: Screen::Timer,
            initial_screen: true,
            phase: Phase::Work,
            work_count: 0,
            last_tick: Instant::now(),
            exit: false,
        }
    }
}

pub type Glyph = [&'static str; 5];

pub const DIGITS: [Glyph; 10] = [
    ["█████", "█   █", "█   █", "█   █", "█████"], // 0
    ["    █", "    █", "    █", "    █", "    █"], // 1
    ["█████", "    █", "█████", "█    ", "█████"], // 2
    ["█████", "    █", "█████", "    █", "█████"], // 3
    ["█   █", "█   █", "█████", "    █", "    █"], // 4
    ["█████", "█    ", "█████", "    █", "█████"], // 5
    ["█████", "█    ", "█████", "█   █", "█████"], // 6
    ["█████", "    █", "    █", "    █", "    █"], // 7
    ["█████", "█   █", "█████", "█   █", "█████"], // 8
    ["█████", "█   █", "█████", "    █", "█████"], // 9
];

pub const BAR_LENGTH: u8 = 67;
pub const BAR_FILLED: &str = "█";
pub const BAR_EMPTY: &str = "░";

pub const COLON: Glyph = ["     ", "  █  ", "     ", "  █  ", "     "];

#[derive(Debug)]
pub struct App {
    mode: usize, // index into MODES
    secs: u64,   // time left
    running: bool,
    screen: Screen,
    initial_screen: bool,
    phase: Phase,
    last_tick: Instant,
    work_count: u8,
    exit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Screen {
    Timer,
    Stats,
}

impl App {
    fn set_mode(&mut self, mode: usize) {
        self.mode = mode;
        self.secs = MODES[mode];
        self.running = false;
        self.work_count = 0;
        self.phase = Phase::Work;
        self.initial_screen = true;
    }

    fn tick(&mut self) {
        if self.running && self.last_tick.elapsed() >= Duration::from_secs(1) {
            self.secs = self.secs.saturating_sub(1);
            self.last_tick += Duration::from_secs(1);
            if self.secs == 0 {
                self.next_phase();
                // self.running = false;
            }
        }
    }

    fn next_phase(&mut self) {
        match self.phase {
            Phase::Break | Phase::LongBreak => {
                self.phase = Phase::Work;
                self.secs = MODES[self.mode];
            }
            Phase::Work => {
                self.work_count += 1;
                if self.work_count.is_multiple_of(4) {
                    self.phase = Phase::LongBreak;
                    self.secs = LONG_BREAK_SECS;
                } else {
                    self.phase = Phase::Break;
                    self.secs = BREAK_SECS;
                }
            }
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        self.set_mode(2);
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(Duration::from_millis(100))? {
                self.handle_events()?;
            }
            self.tick();
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: event::KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Tab => self.screen = self.next_screen(),

            KeyCode::Char(' ') if self.screen == Screen::Timer => {
                self.running = !self.running;
                self.last_tick = Instant::now();
                self.initial_screen = self.secs == MODES[self.mode];
            }
            KeyCode::Char(n @ '1'..='5') if self.screen == Screen::Timer && !self.running => {
                self.set_mode(n as usize - '1' as usize)
            }
            KeyCode::Char('r')
                if self.screen == Screen::Timer
                    && !self.running
                    && key_event.modifiers.contains(KeyModifiers::ALT) =>
            {
                self.set_mode(self.mode)
            }
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn render_timer(&self, area: Rect, buf: &mut Buffer) {
        let time = format!(
            "{:02}:{:02}:{:02}",
            self.secs / 3600,
            (self.secs / 60) % 60,
            self.secs % 60
        );

        let [main_area, mode_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);

        let [central_area, _, phase_area, paused_area] = Layout::vertical([
            Constraint::Length(8), // timer
            Constraint::Length(1), // gap
            Constraint::Length(1), // phase
            Constraint::Length(1), // paused status
        ])
        .flex(Flex::Center)
        .areas(main_area);

        let (phase, phase_color, timer_color) = match self.phase {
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

        Paragraph::new(progress_bar(
            self.secs,
            match self.phase {
                Phase::Work => MODES[self.mode],
                Phase::Break => BREAK_SECS,
                Phase::LongBreak => LONG_BREAK_SECS,
            },
        ))
        .fg(timer_color)
        .centered()
        .render(progress_bar_area, buf);

        Line::from(phase)
            .fg(phase_color)
            .bold()
            .centered()
            .render(phase_area, buf);

        if !self.running && !self.initial_screen {
            Line::from("(paused)".gray())
                .centered()
                .render(paused_area, buf);
        };

        if !self.running {
            Line::from(vec![
                "Current Mode: ".gray(),
                format!("{} min", MODES[self.mode] / 60).green(),
            ])
            .centered()
            .render(mode_area, buf);
        }
    }

    fn render_stats(&self, area: Rect, buf: &mut Buffer) {
        Line::from("Heatmap coming soon")
            .centered()
            .render(area, buf);
    }

    fn next_screen(&self) -> Screen {
        match self.screen {
            Screen::Timer => Screen::Stats,
            Screen::Stats => Screen::Timer,
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let tab = |name: &str, screen: Screen| {
            if self.screen == screen {
                format!("[{name}]").yellow().bold()
            } else {
                format!(" {name} ").gray()
            }
        };

        let title = Line::from(vec![
            "TERMODORO  ".bold(),
            tab("Timer", Screen::Timer),
            tab("Stats", Screen::Stats),
        ]);

        let mut hints = vec![" Switch ".into(), "<Tab>".blue().bold()];

        if self.screen == Screen::Timer {
            hints.extend([
                " Start/Pause ".into(),
                "<Space>".blue().bold(),
                " Restart ".into(),
                "<Alt + R>".blue().bold(),
                " Change Mode ".into(),
                "<1-5>".blue().bold(),
            ]);
        }
        hints.extend([" Quit ".into(), "<Q>".blue().bold()]);

        let block = Block::default()
            .title(title.centered())
            .title_bottom(Line::from(hints).centered());

        let area = area.inner(Margin::new(0, 1));
        let inner = block.inner(area);

        // still hidden while the timer runs, like before
        if !self.running || self.screen == Screen::Stats {
            block.render(area, buf);
        }

        match self.screen {
            Screen::Timer => self.render_timer(inner, buf),
            Screen::Stats => self.render_stats(inner, buf),
        }
    }
}

fn main() -> io::Result<()> {
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    App::default().run(terminal)
}

fn glyph(c: char) -> Option<&'static Glyph> {
    match c {
        ':' => Some(&COLON),
        _ => c.to_digit(10).map(|d| &DIGITS[d as usize]),
    }
}

pub fn glyph_format(s: &str) -> String {
    (0..5)
        .map(|row| {
            s.chars()
                .filter_map(glyph)
                .map(|g| g[row])
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn progress_bar(remaining_secs: u64, total_secs: u64) -> String {
    // let remaining_percent = remaining_secs / total_secs;
    let empty = (remaining_secs * BAR_LENGTH as u64 / total_secs) as usize;

    format!(
        "{}{}",
        BAR_FILLED.repeat(BAR_LENGTH as usize - empty),
        BAR_EMPTY.repeat(empty),
    )
}
