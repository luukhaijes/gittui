use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::prelude::{Line, Stylize, Text};
use ratatui::symbols::border;
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;

impl ratatui::prelude::Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" GitTui ".bold());
        let instructions = Line::from(vec![
            " Show current branch ".into(),
            "<Left>".blue().bold()
        ]);

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions)
            .border_set(border::THICK);

        let branch_name_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.branch_name.to_string().yellow()
        ])]);

        Paragraph::new(branch_name_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}