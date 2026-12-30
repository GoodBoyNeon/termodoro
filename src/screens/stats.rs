use ratatui::prelude::Widget;
use ratatui::{buffer::Buffer, layout::Rect, text::Line};

use crate::app::App;

pub fn render(app: &App, area: Rect, buf: &mut Buffer) {
    Line::from("Heatmap coming soon")
        .centered()
        .render(area, buf);
}
