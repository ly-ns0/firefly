pub mod keybinds;
pub mod paste_event;

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        ExecutableCommand,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};
use std::{
    io::{Stdout, stdout},
    panic,
    sync::atomic::Ordering,
};

use std::time::Duration;

use color_eyre::eyre::Result;
use crossterm::event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind};

use crate::{
    app::App,
    global::message::Message,
    tui::{keybinds::handle_key_inputs, paste_event::handle_paste_event},
};

#[derive(Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub fn init_terminal() -> color_eyre::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    crossterm::execute!(std::io::stdout(), EnableBracketedPaste)?;
    let terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    Ok(terminal)
}

pub fn restore_terminal() -> color_eyre::Result<()> {
    stdout().execute(LeaveAlternateScreen)?;
    crossterm::execute!(std::io::stdout(), DisableBracketedPaste)?;
    disable_raw_mode()?;
    Ok(())
}

pub fn install_panic_hook() {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        stdout().execute(LeaveAlternateScreen).unwrap();
        disable_raw_mode().unwrap();
        original_hook(panic_info);
    }));
}

pub fn handle_events(app: &App) -> Result<Option<Message>> {
    let frame_time = match app.tick_rate_unlocked.load(Ordering::Relaxed) {
        true => Duration::ZERO,
        false => Duration::from_millis(30),
    };

    if event::poll(frame_time)? {
        match event::read()? {
            Event::Paste(text) => return Ok(handle_paste_event(text)),
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                return Ok(handle_key_inputs(key_event, app));
            }
            _ => {}
        };
    }
    Ok(None)
}
