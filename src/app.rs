use crate::data;
use crate::screens::timer::Phase;
use crate::screens::{
    stats,
    timer::{self, MODES},
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::prelude::Stylize;
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Margin, Rect},
    text::Line,
    widgets::{Block, Widget},
};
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
    pub last_tick: Instant,
    pub work_count: u8,
    pub exit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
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
            Phase::Break | timer::Phase::LongBreak => {
                self.phase = Phase::Work;
                self.secs = MODES[self.mode];
            }
            Phase::Work => {
                self.work_count += 1;

                let today = chrono::Local::now().date_naive();
                let _ = data::save_session(today, MODES[self.mode] / 60);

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
            Screen::Timer => timer::render(&self, inner, buf),
            Screen::Stats => stats::render(&self, inner, buf),
        }
    }
}
