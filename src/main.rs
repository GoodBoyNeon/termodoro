mod app;
mod data;
mod screens;
mod ui;

use crate::app::App;

use ratatui::DefaultTerminal;
use std::io;

fn main() -> io::Result<()> {
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    App::default().run(terminal)
}
