use std::io;
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};
use git2::Repository;

#[derive(Debug, Default)]
pub struct App {
    pub(crate) branch_name: String,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area())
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

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => {
                self.branch_name = Self::get_branch().unwrap()
            },
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn get_branch() -> Result<String, git2::Error> {
        let repo = Repository::discover(".")?;
        let head = repo.head()?;

        if head.is_branch() {
            Ok(head
                .shorthand()
                .unwrap_or("UNKNOWN")
                .to_string())
        } else {
            let oid = head
                .target()
                .or_else(|| repo.revparse_single("HEAD").ok().map(|o| o.id()));

            if let Some(oid) = oid {
                Ok(format!("DETACHED-{}", &oid.to_string()[..7]))
            } else {
                Ok("DETACHED".to_string())
            }
        }
    }
}