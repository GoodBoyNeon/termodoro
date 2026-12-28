use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Margin, Rect},
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};
use std::io;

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

pub const COLON: Glyph = ["     ", "  █  ", "     ", "  █  ", "     "];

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

const MODES: [u64; 5] = [5, 10, 25, 30, 60]; // minutes

pub fn hms_to_s(h: u16, m: u16, s: u16) -> u16 {
    h * 3600 + m * 60 + s
}

#[derive(Debug, Default)]
pub struct App {
    mode: usize, // index into MODES
    secs: u64,   // time left
    exit: bool,
}

impl App {
    fn set_mode(&mut self, mode: usize) {
        self.mode = mode;
        self.secs = MODES[mode] * 60;
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            // it's important to check that the event is a key press event as
            // crossterm also emits key release and repeat events on Windows.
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
            KeyCode::Char(n @ '1'..='5') => self.set_mode(n as usize - '1' as usize),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" TERMODORO ").bold();

        let instructions = Line::from(vec![
            " Start/Pause ".into(),
            "<Space>".blue().bold(),
            " Restart ".into(),
            "<Alt + R>".blue().bold(),
            " Change Mode ".into(),
            "<1-5>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);

        let block = Block::default()
            .title(title.centered())
            .title_bottom(instructions.centered());

        let secs = 3600;
        let time = format!(
            "{:02}:{:02}:{:02}",
            secs / 3600,
            (secs / 60) % 60,
            secs % 60
        );

        let area = area.inner(Margin::new(0, 1)); // (horizontal, vertical)
        let inner = block.inner(area);
        block.render(area, buf);

        let [main_area, mode_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);

        let [timer_area] = Layout::vertical([Constraint::Length(5)])
            .flex(Flex::Center)
            .areas(main_area);

        Paragraph::new(glyph_format(&time))
            .centered()
            .render(timer_area, buf);

        Line::from(vec![
            "Current Mode: ".gray(),
            format!("{} min", MODES[self.mode]).green(),
        ])
        .centered()
        .render(mode_area, buf);
    }
}

fn main() -> io::Result<()> {
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    App::default().run(terminal)
}
