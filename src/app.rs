use crate::data;
use crate::screens::stats::StatsView;
use crate::screens::timer::Phase;
use crate::screens::{
    stats,
    timer::{self, MODES},
};

use chrono::NaiveDate;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::prelude::Stylize;
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Margin, Rect},
    text::Line,
    widgets::{Block, Widget},
};
use std::collections::HashMap;
use std::io;
use std::time::{Duration, Instant};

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
            history: data::load_sessions(),
            exit: false,
        }
    }
}

#[derive(Debug)]
pub struct App {
    pub mode: usize, // index into MODES
    pub secs: u64,   // time left
    pub running: bool,
    pub screen: Screen,
    pub initial_screen: bool,
    pub phase: Phase,
    pub history: HashMap<NaiveDate, u64>,
    pub last_tick: Instant,
    pub work_count: u8,
    pub exit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    Timer,
    Stats(StatsView),
}

impl App {
    pub fn set_mode(&mut self, mode: usize) {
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
            Phase::Break | timer::Phase::LongBreak => {
                self.phase = Phase::Work;
                self.secs = MODES[self.mode];
            }
            Phase::Work => {
                self.work_count += 1;

                let today = chrono::Local::now().date_naive();
                let _ = data::save_session(today, MODES[self.mode] / 60);

                self.history = data::load_sessions();

                if self.work_count.is_multiple_of(4) {
                    self.phase = Phase::LongBreak;
                    self.secs = timer::LONG_BREAK_SECS;
                } else {
                    self.phase = Phase::Break;
                    self.secs = timer::BREAK_SECS;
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
            _ => match self.screen {
                Screen::Timer => timer::handle_key(self, key_event),
                Screen::Stats(ref mut view) => stats::handle_key(view, key_event),
            },
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn next_screen(&self) -> Screen {
        match self.screen {
            Screen::Timer => Screen::Stats(StatsView::Year),
            Screen::Stats(_) => Screen::Timer,
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let tab = |name: &str, active: bool| {
            if active {
                format!("[{name}]").yellow().bold()
            } else {
                format!(" {name} ").gray()
            }
        };

        let title = Line::from(vec![
            "TERMODORO  ".bold(),
            tab("Timer", matches!(self.screen, Screen::Timer)),
            tab("Stats", matches!(self.screen, Screen::Stats(_))),
        ]);

        let mut hints = vec![" Switch ".into(), "<Tab>".blue().bold()];

        hints.extend(match self.screen {
            Screen::Timer => timer::hints(),
            Screen::Stats(_) => stats::hints(),
        });

        hints.extend([" Quit ".into(), "<Q>".blue().bold()]);

        let block = Block::default()
            .title(title.centered())
            .title_bottom(Line::from(hints).centered());

        let area = area.inner(Margin::new(0, 1));
        let inner = block.inner(area);

        let focus_mode = self.running && matches!(self.screen, Screen::Timer);

        if !focus_mode {
            block.render(area, buf);
        }

        match self.screen {
            Screen::Timer => timer::render(self, inner, buf),
            Screen::Stats(view) => stats::render(self, view, inner, buf),
        }
    }
}
