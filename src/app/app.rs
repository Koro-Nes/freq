use std::{
    io::stdout,
    time::{Duration, Instant},
};

use ratatui::crossterm::{
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyModifiers},
    execute,
};

use crate::{
    app::inputs::Action,
    commands::commands::CommandHandler,
    data::data::Entry,
    ui::{self, enums::Mode, state::State},
};

pub struct App {
    state: State,
    exit: bool,
    selected: usize,
    history_selected: usize,
    pending_entry: Option<Entry>,
    last_args_text_input_at: Option<Instant>,
}

const PASTE_ENTER_LOOKAHEAD: Duration = Duration::from_millis(0);
const PASTE_TRAILING_ENTER_GRACE: Duration = Duration::from_millis(0);

impl App {
    pub fn init() -> std::io::Result<Self> {
        Ok(Self {
            state: State::default()?,
            exit: false,
            selected: 0,
            history_selected: 0,
            pending_entry: None,
            last_args_text_input_at: None,
        })
    }

    pub fn run(mut self) -> std::io::Result<()> {
        let mut terminal = ratatui::init();
        let _ = execute!(stdout(), EnableBracketedPaste);

        while !self.exit {
            match self.state.current_mode {
                Mode::List => {
                    terminal
                        .draw(|f| ui::ui::render_main_screen(f, &mut self.state, self.selected))?;
                }
                Mode::History => {
                    terminal.draw(|f| {
                        ui::ui::render_history_screen(f, &mut self.state, self.history_selected)
                    })?;
                }
                Mode::Args => {
                    let entry = self.current_argument_entry().clone();
                    terminal.draw(|f| ui::ui::render_args_screen(f, &mut self.state, &entry))?;
                }
                Mode::Create => {
                    terminal.draw(|f| ui::ui::render_creation_screen(f, &mut self.state))?;
                }
            }

            let chosen_action =
                get_action(self.state.current_mode, &mut self.last_args_text_input_at)?;
            if matches!(chosen_action, Action::Exit) {
                break;
            } else {
                self.execute_action(&chosen_action);
            }

            if matches!(chosen_action, Action::Enter) {
                match self.state.current_mode {
                    Mode::List => {
                        self.run_command();
                    }
                    Mode::History => {
                        self.run_history_command();
                    }
                    Mode::Args => {
                        self.run_command_with_args();
                    }
                    Mode::Create => {
                        self.save_created_entry();
                    }
                }
            }
        }

        let _ = execute!(stdout(), DisableBracketedPaste);
        terminal.clear()?;
        Ok(())
    }

    fn execute_action(&mut self, action: &Action) {
        match action {
            Action::NoAction => (),
            Action::Exit => self.exit = true,
            Action::BackToList => {
                self.state.current_mode = Mode::List;
                self.pending_entry = None;
            }
            Action::OpenHistory => self.state.current_mode = Mode::History,
            Action::OpenCreate => self.state.start_creation(),
            Action::Enter => (),
            Action::GoDown => {
                if self.state.current_mode == Mode::Args {
                    self.state.select_next_argument();
                } else if self.state.current_mode == Mode::Create {
                    self.state.select_next_creation_field();
                } else if self.state.current_mode == Mode::History {
                    self.select_next_history_item();
                } else if self.state.entries().is_empty()
                    || self.selected >= self.state.entries().len() - 1
                {
                    self.selected = 0;
                } else {
                    self.selected += 1;
                }
            }
            Action::GoUp => {
                if self.state.current_mode == Mode::Args {
                    self.state.select_previous_argument();
                } else if self.state.current_mode == Mode::Create {
                    self.state.select_previous_creation_field();
                } else if self.state.current_mode == Mode::History {
                    self.select_previous_history_item();
                } else if self.state.entries().is_empty() {
                    self.selected = 0;
                } else if self.selected == 0 {
                    self.selected = self.state.entries().len() - 1;
                } else {
                    self.selected -= 1;
                }
            }
            Action::AddArgument => self.state.add_argument(),
            Action::RemoveArgument => self.state.remove_selected_argument(),
            Action::NextArgument => self.state.select_next_argument(),
            Action::PreviousArgument => self.state.select_previous_argument(),
            Action::MoveCursorLeft => {
                if self.state.current_mode == Mode::Create {
                    self.state.move_creation_cursor_left();
                } else {
                    self.state.move_argument_cursor_left();
                }
            }
            Action::MoveCursorRight => {
                if self.state.current_mode == Mode::Create {
                    self.state.move_creation_cursor_right();
                } else {
                    self.state.move_argument_cursor_right();
                }
            }
            Action::Backspace => {
                if self.state.current_mode == Mode::Create {
                    self.state.backspace_creation_char();
                } else {
                    self.state.backspace_argument_char();
                }
            }
            Action::Delete => {
                if self.state.current_mode == Mode::Create {
                    self.state.delete_creation_char();
                } else {
                    self.state.delete_argument_char();
                }
            }
            Action::InsertChar(character) => {
                if self.state.current_mode == Mode::Create {
                    self.state.insert_creation_char(*character);
                } else {
                    self.state.insert_argument_char(*character);
                }
            }
            Action::Paste(text) => {
                if self.state.current_mode == Mode::Create {
                    self.state.paste_creation_text(text);
                } else {
                    self.state.paste_argument_text(text);
                }
            }
        }
    }

    fn run_command(&mut self) {
        if self.state.entries().is_empty() {
            return;
        }

        let entry = self.state.entries()[self.selected].clone();
        let command = CommandHandler::from_entry(&entry);
        if command.requires_args() {
            self.pending_entry = Some(entry);
            self.state.reset_arguments();
            self.state.current_mode = Mode::Args;
        } else if command.execute().is_ok() {
            let _ = self.state.record_command(&entry, Vec::new());
            self.exit = true;
        }
    }

    fn save_created_entry(&mut self) {
        let previous_len = self.state.entries().len();
        match self.state.save_creation() {
            Ok(true) => {
                self.selected = previous_len;
                self.state.current_mode = Mode::List;
            }
            Ok(false) => {}
            Err(_) => {}
        }
    }

    fn run_command_with_args(&mut self) {
        let args = self.state.collected_arguments();
        if args.is_empty() {
            self.state.argument_error =
                Some(String::from("Add at least one argument before running."));
            return;
        }

        let entry = self.current_argument_entry().clone();
        if CommandHandler::from_entry(&entry)
            .with_args(args.clone())
            .execute()
            .is_ok()
        {
            let _ = self.state.record_command(&entry, args);
            self.exit = true;
        }
    }

    fn run_history_command(&mut self) {
        let Some(history_item) = self.state.history().get(self.history_selected).cloned() else {
            return;
        };

        let command = CommandHandler::from_entry(&history_item.entry);
        if command.requires_args() {
            self.pending_entry = Some(history_item.entry);
            self.state.set_arguments(history_item.args);
            self.state.current_mode = Mode::Args;
        } else if command.execute().is_ok() {
            let _ = self
                .state
                .record_command(&history_item.entry, history_item.args);
            self.history_selected = 0;
            self.exit = true;
        }
    }

    fn current_argument_entry(&self) -> &Entry {
        self.pending_entry
            .as_ref()
            .unwrap_or_else(|| &self.state.entries()[self.selected])
    }

    fn select_next_history_item(&mut self) {
        let history_len = self.state.history().len();
        if history_len == 0 {
            self.history_selected = 0;
        } else if self.history_selected >= history_len - 1 {
            self.history_selected = 0;
        } else {
            self.history_selected += 1;
        }
    }

    fn select_previous_history_item(&mut self) {
        let history_len = self.state.history().len();
        if history_len == 0 {
            self.history_selected = 0;
        } else if self.history_selected == 0 {
            self.history_selected = history_len - 1;
        } else {
            self.history_selected -= 1;
        }
    }
}

fn get_action(
    mode: Mode,
    last_args_text_input_at: &mut Option<Instant>,
) -> std::io::Result<Action> {
    match event::read()? {
        Event::Key(key) => {
            if !key.is_press() {
                return Ok(Action::NoAction);
            }

            let ctrl = key.modifiers.intersects(KeyModifiers::CONTROL);

            if mode == Mode::Args {
                Ok(match key.code {
                    KeyCode::Char('c') if ctrl => Action::Exit,
                    KeyCode::Char('n') if ctrl => Action::AddArgument,
                    KeyCode::Char('d') if ctrl => Action::RemoveArgument,
                    KeyCode::Char('v') if ctrl => Action::NoAction,
                    KeyCode::Char(character) => {
                        *last_args_text_input_at = Some(Instant::now());
                        Action::InsertChar(character)
                    }
                    KeyCode::Backspace => Action::Backspace,
                    KeyCode::Delete => Action::Delete,
                    KeyCode::Left => Action::MoveCursorLeft,
                    KeyCode::Right => Action::MoveCursorRight,
                    KeyCode::Up => Action::PreviousArgument,
                    KeyCode::Down | KeyCode::Tab => Action::NextArgument,
                    KeyCode::BackTab => Action::PreviousArgument,
                    KeyCode::Esc => Action::BackToList,
                    KeyCode::Enter => args_enter_action(last_args_text_input_at)?,
                    _default => Action::NoAction,
                })
            } else if mode == Mode::History {
                Ok(match key.code {
                    KeyCode::Char('q') => Action::Exit,
                    KeyCode::Char('c') if ctrl => Action::Exit,
                    KeyCode::Up => Action::GoUp,
                    KeyCode::Down => Action::GoDown,
                    KeyCode::Right | KeyCode::Esc => Action::BackToList,
                    KeyCode::Enter => Action::Enter,
                    _default => Action::NoAction,
                })
            } else {
                if mode == Mode::Create {
                    return Ok(match key.code {
                        KeyCode::Char('c') if ctrl => Action::Exit,
                        KeyCode::Char('v') if ctrl => Action::NoAction,
                        KeyCode::Char(character) => Action::InsertChar(character),
                        KeyCode::Backspace => Action::Backspace,
                        KeyCode::Delete => Action::Delete,
                        KeyCode::Left => Action::MoveCursorLeft,
                        KeyCode::Right => Action::MoveCursorRight,
                        KeyCode::Up | KeyCode::BackTab => Action::GoUp,
                        KeyCode::Down | KeyCode::Tab => Action::GoDown,
                        KeyCode::Esc => Action::BackToList,
                        KeyCode::Enter => Action::Enter,
                        _default => Action::NoAction,
                    });
                }

                Ok(match key.code {
                    KeyCode::Char('q') => Action::Exit,
                    KeyCode::Char('c') if ctrl => Action::Exit,
                    KeyCode::Up => Action::GoUp,
                    KeyCode::Down => Action::GoDown,
                    KeyCode::Left => Action::OpenHistory,
                    KeyCode::Right => Action::OpenCreate,
                    KeyCode::Enter => Action::Enter,
                    _default => Action::NoAction,
                })
            }
        }
        Event::Paste(text) if mode == Mode::Args => {
            *last_args_text_input_at = Some(Instant::now());
            Ok(Action::Paste(text))
        }
        Event::Paste(text) if mode == Mode::Create => Ok(Action::Paste(text)),
        Event::Paste(_) => Ok(Action::NoAction),
        _default => Ok(Action::NoAction),
    }
}

fn args_enter_action(last_args_text_input_at: &mut Option<Instant>) -> std::io::Result<Action> {
    if event::poll(PASTE_ENTER_LOOKAHEAD)? {
        return Ok(Action::AddArgument);
    }

    if last_args_text_input_at
        .is_some_and(|instant| instant.elapsed() <= PASTE_TRAILING_ENTER_GRACE)
    {
        return Ok(Action::NoAction);
    }

    Ok(Action::Enter)
}
