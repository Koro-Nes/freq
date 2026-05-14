use crate::{
    data::{
        data::{CommandHistoryItem, Entry},
        io::ConfigIO,
    },
    ui::enums::Mode,
};

const MAX_HISTORY: usize = 50;

pub struct State {
    pub current_mode: Mode,
    pub input_args: String,
    pub arguments: Vec<String>,
    pub selected_argument: usize,
    pub argument_cursor: usize,
    pub argument_error: Option<String>,
    pub entries: Vec<Entry>,
    pub history: Vec<CommandHistoryItem>,
    config_io: ConfigIO,
}

impl State {
    pub fn default() -> std::io::Result<Self> {
        let config_io = ConfigIO::default();
        Ok(State {
            current_mode: Mode::List,
            entries: config_io.read_entries()?,
            history: config_io.read_history()?,
            input_args: String::new(),
            arguments: Vec::new(),
            selected_argument: 0,
            argument_cursor: 0,
            argument_error: None,
            config_io,
        })
    }

    pub fn add_entry(&mut self, new: Entry) -> () {
        self.entries.push(new);
    }

    pub fn write_entries(&self) -> std::io::Result<()> {
        self.config_io.write_entries(&self.entries)
    }

    pub fn entries(&self) -> &Vec<Entry> {
        &self.entries
    }

    pub fn history(&self) -> &Vec<CommandHistoryItem> {
        &self.history
    }

    pub fn record_command(&mut self, entry: &Entry, args: Vec<String>) -> std::io::Result<()> {
        self.history.insert(
            0,
            CommandHistoryItem {
                entry: entry.clone(),
                args,
            },
        );
        self.history.truncate(MAX_HISTORY);
        self.config_io.write_history(&self.history)
    }

    pub fn set_arguments(&mut self, arguments: Vec<String>) {
        self.arguments = if arguments.is_empty() {
            vec![String::new()]
        } else {
            arguments
        };
        self.selected_argument = 0;
        self.argument_cursor = self.current_argument_len();
        self.argument_error = None;
        self.sync_input_arg();
    }

    pub fn reset_arguments(&mut self) {
        self.input_args.clear();
        self.arguments = vec![String::new()];
        self.selected_argument = 0;
        self.argument_cursor = 0;
        self.argument_error = None;
    }

    pub fn add_argument(&mut self) {
        self.arguments.push(String::new());
        self.selected_argument = self.arguments.len() - 1;
        self.argument_cursor = 0;
        self.argument_error = None;
    }

    pub fn remove_selected_argument(&mut self) {
        if self.arguments.len() <= 1 {
            if let Some(argument) = self.arguments.first_mut() {
                argument.clear();
            }
            self.argument_cursor = 0;
        } else {
            self.arguments.remove(self.selected_argument);
            if self.selected_argument >= self.arguments.len() {
                self.selected_argument = self.arguments.len() - 1;
            }
            self.argument_cursor = self.current_argument_len();
        }
        self.argument_error = None;
        self.sync_input_arg();
    }

    pub fn select_next_argument(&mut self) {
        if self.arguments.is_empty() {
            self.reset_arguments();
            return;
        }
        self.selected_argument = (self.selected_argument + 1) % self.arguments.len();
        self.argument_cursor = self.current_argument_len();
        self.sync_input_arg();
    }

    pub fn select_previous_argument(&mut self) {
        if self.arguments.is_empty() {
            self.reset_arguments();
            return;
        }
        if self.selected_argument == 0 {
            self.selected_argument = self.arguments.len() - 1;
        } else {
            self.selected_argument -= 1;
        }
        self.argument_cursor = self.current_argument_len();
        self.sync_input_arg();
    }

    pub fn move_argument_cursor_left(&mut self) {
        self.argument_cursor = self.argument_cursor.saturating_sub(1);
    }

    pub fn move_argument_cursor_right(&mut self) {
        self.argument_cursor = (self.argument_cursor + 1).min(self.current_argument_len());
    }

    pub fn insert_argument_char(&mut self, character: char) {
        self.ensure_argument_slot();
        let selected_argument = self.selected_argument;
        let cursor = self.argument_cursor;
        let byte_index = byte_index_at(&self.arguments[selected_argument], cursor);
        self.arguments[selected_argument].insert(byte_index, character);
        self.argument_cursor += 1;
        self.argument_error = None;
        self.sync_input_arg();
    }

    pub fn insert_argument_text(&mut self, text: &str) {
        for character in text.chars() {
            self.insert_argument_char(character);
        }
    }

    pub fn paste_argument_text(&mut self, text: &str) {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines = normalized
            .lines()
            .map(clean_pasted_argument)
            .filter(|line| !line.is_empty());
        let Some(first) = lines.next() else {
            return;
        };

        if normalized.contains('\n') {
            if self.current_argument().trim().is_empty() {
                self.set_current_argument(first);
            } else {
                self.insert_argument_text(&first);
            }

            for line in lines {
                self.arguments.push(line);
            }

            self.selected_argument = self.arguments.len() - 1;
            self.argument_cursor = self.current_argument_len();
            self.argument_error = None;
            self.sync_input_arg();
        } else {
            let pasted_argument = clean_pasted_argument(text);
            if self.current_argument().trim().is_empty() {
                self.set_current_argument(pasted_argument);
                self.argument_error = None;
                self.sync_input_arg();
            } else {
                self.insert_argument_text(text);
            }
        }
    }

    pub fn backspace_argument_char(&mut self) {
        if self.argument_cursor == 0 || self.arguments.is_empty() {
            return;
        }

        let selected_argument = self.selected_argument;
        let start = byte_index_at(&self.arguments[selected_argument], self.argument_cursor - 1);
        let end = byte_index_at(&self.arguments[selected_argument], self.argument_cursor);
        self.arguments[selected_argument].replace_range(start..end, "");
        self.argument_cursor -= 1;
        self.argument_error = None;
        self.sync_input_arg();
    }

    pub fn delete_argument_char(&mut self) {
        if self.arguments.is_empty() || self.argument_cursor >= self.current_argument_len() {
            return;
        }

        let selected_argument = self.selected_argument;
        let start = byte_index_at(&self.arguments[selected_argument], self.argument_cursor);
        let end = byte_index_at(&self.arguments[selected_argument], self.argument_cursor + 1);
        self.arguments[selected_argument].replace_range(start..end, "");
        self.argument_error = None;
        self.sync_input_arg();
    }

    pub fn collected_arguments(&self) -> Vec<String> {
        self.arguments
            .iter()
            .map(|argument| argument.trim())
            .filter(|argument| !argument.is_empty())
            .map(String::from)
            .collect()
    }

    pub fn current_argument(&self) -> &str {
        self.arguments
            .get(self.selected_argument)
            .map(String::as_str)
            .unwrap_or("")
    }

    fn current_argument_len(&self) -> usize {
        self.current_argument().chars().count()
    }

    fn ensure_argument_slot(&mut self) {
        if self.arguments.is_empty() {
            self.arguments.push(String::new());
            self.selected_argument = 0;
            self.argument_cursor = 0;
        }
    }

    fn set_current_argument(&mut self, argument: String) {
        self.ensure_argument_slot();
        self.arguments[self.selected_argument] = argument;
        self.argument_cursor = self.current_argument_len();
    }

    fn sync_input_arg(&mut self) {
        self.input_args = self.current_argument().to_string();
    }
}

fn byte_index_at(value: &str, character_index: usize) -> usize {
    value
        .char_indices()
        .nth(character_index)
        .map(|(index, _)| index)
        .unwrap_or(value.len())
}

fn clean_pasted_argument(value: &str) -> String {
    let trimmed = value.trim();
    trimmed
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(trimmed)
        .to_string()
}
