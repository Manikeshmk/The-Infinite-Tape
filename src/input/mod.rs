use crossterm::event::{self, Event, KeyEvent, KeyCode};
use std::time::Duration;

pub struct InputHandler;

impl InputHandler {
    pub fn new() -> Self {
        InputHandler
    }

    pub fn poll_key(&self) -> Result<Option<char>, Box<dyn std::error::Error>> {
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                return Ok(Some(self.keycode_to_char(code)));
            }
        }
        Ok(None)
    }

    fn keycode_to_char(&self, code: KeyCode) -> char {
        match code {
            KeyCode::Char(c) => c,
            KeyCode::Esc => '\x1b',
            KeyCode::Enter => '\n',
            KeyCode::Tab => '\t',
            KeyCode::Backspace => '\x08',
            KeyCode::Space => ' ',
            _ => '\0',
        }
    }
}
