use crate::{
    data::{
        data::{CommandHistoryItem, Entry, EntryType},
        io::ConfigIO,
    },
    ui::enums::Mode,
};

const MAX_HISTORY: usize = 50;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CreationField {
    Type,
    Args,
    Name,
    Path,
}

pub struct State {
    pub current_mode: Mode,
    pub input_args: String,
    pub arguments: Vec<String>,
    pub selected_argument: usize,
    pub argument_cursor: usize,
    pub argument_error: Option<String>,
    pub creation_name: String,
    pub creation_path: String,
    pub creation_entry_type: EntryType,
    pub creation_has_args: bool,
    pub selected_creation_field: CreationField,
    pub creation_cursor: usize,
    pub creation_error: Option<String>,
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
            creation_name: String::new(),
            creation_path: String::new(),
            creation_entry_type: EntryType::Executable,
            creation_has_args: false,
            selected_creation_field: CreationField::Name,
            creation_cursor: 0,
            creation_error: None,
            config_io,
        })
    }

    pub fn add_entry(&mut self, new: Entry) -> () {
        self.entries.push(new);
    }

    pub fn write_entries(&self) -> std::io::Result<()> {
        self.config_io.write_entries(&self.entries)
    }

    pub fn start_creation(&mut self) {
        self.creation_name.clear();
        self.creation_path.clear();
        self.creation_entry_type = EntryType::Executable;
        self.creation_has_args = false;
        self.selected_creation_field = CreationField::Name;
        self.creation_cursor = 0;
        self.creation_error = None;
        self.current_mode = Mode::Create;
    }

    pub fn save_creation(&mut self) -> std::io::Result<bool> {
        let Some(entry) = self.validated_creation_entry() else {
            return Ok(false);
        };

        self.entries.push(entry);
        if let Err(error) = self.config_io.write_entries(&self.entries) {
            self.entries.pop();
            self.creation_error = Some(format!("Could not write config: {error}"));
            return Err(error);
        }

        self.creation_name.clear();
        self.creation_path.clear();
        self.creation_error = None;
        Ok(true)
    }

    pub fn select_next_creation_field(&mut self) {
        self.selected_creation_field = match self.selected_creation_field {
            CreationField::Type => CreationField::Args,
            CreationField::Args => CreationField::Name,
            CreationField::Name => CreationField::Path,
            CreationField::Path => CreationField::Type,
        };
        self.creation_cursor = self.current_creation_text_len();
    }

    pub fn select_previous_creation_field(&mut self) {
        self.selected_creation_field = match self.selected_creation_field {
            CreationField::Type => CreationField::Path,
            CreationField::Args => CreationField::Type,
            CreationField::Name => CreationField::Args,
            CreationField::Path => CreationField::Name,
        };
        self.creation_cursor = self.current_creation_text_len();
    }

    pub fn move_creation_cursor_left(&mut self) {
        if self.selected_creation_field == CreationField::Type {
            self.select_previous_creation_type();
        } else if self.selected_creation_field == CreationField::Args {
            self.toggle_creation_has_args();
        } else {
            self.creation_cursor = self.creation_cursor.saturating_sub(1);
        }
    }

    pub fn move_creation_cursor_right(&mut self) {
        if self.selected_creation_field == CreationField::Type {
            self.select_next_creation_type();
        } else if self.selected_creation_field == CreationField::Args {
            self.toggle_creation_has_args();
        } else {
            self.creation_cursor = (self.creation_cursor + 1).min(self.current_creation_text_len());
        }
    }

    pub fn insert_creation_char(&mut self, character: char) {
        let field = self.selected_creation_field;
        if matches!(field, CreationField::Type | CreationField::Args) {
            return;
        }

        let cursor = self.creation_cursor;
        let value = self.creation_text_mut(field);
        let byte_index = byte_index_at(value, cursor);
        value.insert(byte_index, character);
        self.creation_cursor += 1;
        self.creation_error = None;
    }

    pub fn insert_creation_text(&mut self, text: &str) {
        for character in text
            .chars()
            .filter(|character| *character != '\n' && *character != '\r')
        {
            self.insert_creation_char(character);
        }
    }

    pub fn paste_creation_text(&mut self, text: &str) {
        if matches!(
            self.selected_creation_field,
            CreationField::Type | CreationField::Args
        ) {
            return;
        }

        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines = normalized
            .lines()
            .map(clean_pasted_argument)
            .filter(|line| !line.is_empty());
        let Some(first) = lines.next() else {
            return;
        };

        if normalized.contains('\n') {
            if self.current_creation_text().trim().is_empty() {
                self.set_current_creation_text(first);
            } else {
                self.insert_creation_text(&first);
            }
        } else if self.current_creation_text().trim().is_empty() {
            self.set_current_creation_text(clean_pasted_argument(text));
        } else {
            self.insert_creation_text(text);
        }

        self.creation_error = None;
    }

    pub fn backspace_creation_char(&mut self) {
        let field = self.selected_creation_field;
        if matches!(field, CreationField::Type | CreationField::Args) || self.creation_cursor == 0 {
            return;
        }

        let cursor = self.creation_cursor;
        let value = self.creation_text_mut(field);
        let start = byte_index_at(value, cursor - 1);
        let end = byte_index_at(value, cursor);
        value.replace_range(start..end, "");
        self.creation_cursor -= 1;
        self.creation_error = None;
    }

    pub fn delete_creation_char(&mut self) {
        let field = self.selected_creation_field;
        if matches!(field, CreationField::Type | CreationField::Args)
            || self.creation_cursor >= self.current_creation_text_len()
        {
            return;
        }

        let cursor = self.creation_cursor;
        let value = self.creation_text_mut(field);
        let start = byte_index_at(value, cursor);
        let end = byte_index_at(value, cursor + 1);
        value.replace_range(start..end, "");
        self.creation_error = None;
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

    fn validated_creation_entry(&mut self) -> Option<Entry> {
        let name = self.creation_name.trim();
        if name.is_empty() {
            self.selected_creation_field = CreationField::Name;
            self.creation_cursor = self.creation_name.chars().count();
            self.creation_error = Some(String::from("Add a name before saving."));
            return None;
        }

        let path = clean_pasted_argument(&self.creation_path);
        if path.is_empty() {
            self.selected_creation_field = CreationField::Path;
            self.creation_cursor = self.creation_path.chars().count();
            self.creation_error = Some(String::from("Add a path before saving."));
            return None;
        }

        Some(Entry {
            name: name.to_string(),
            entry_type: self.creation_entry_type,
            path,
            has_args: Some(
                self.creation_entry_type == EntryType::Executable && self.creation_has_args,
            ),
        })
    }

    fn current_creation_text_len(&self) -> usize {
        match self.selected_creation_field {
            CreationField::Type | CreationField::Args => 0,
            CreationField::Name => self.creation_name.chars().count(),
            CreationField::Path => self.creation_path.chars().count(),
        }
    }

    fn current_creation_text(&self) -> &str {
        match self.selected_creation_field {
            CreationField::Type | CreationField::Args => "",
            CreationField::Name => &self.creation_name,
            CreationField::Path => &self.creation_path,
        }
    }

    fn set_current_creation_text(&mut self, value: String) {
        let field = self.selected_creation_field;
        if matches!(field, CreationField::Type | CreationField::Args) {
            return;
        }

        *self.creation_text_mut(field) = value;
        self.creation_cursor = self.current_creation_text_len();
    }

    fn creation_text_mut(&mut self, field: CreationField) -> &mut String {
        match field {
            CreationField::Type | CreationField::Args => {
                unreachable!("selection fields do not have editable text")
            }
            CreationField::Name => &mut self.creation_name,
            CreationField::Path => &mut self.creation_path,
        }
    }

    fn select_next_creation_type(&mut self) {
        let index = EntryType::ALL
            .iter()
            .position(|entry_type| *entry_type == self.creation_entry_type)
            .unwrap_or(0);
        self.creation_entry_type = EntryType::ALL[(index + 1) % EntryType::ALL.len()];
        if self.creation_entry_type == EntryType::Folder {
            self.creation_has_args = false;
        }
        self.creation_error = None;
    }

    fn select_previous_creation_type(&mut self) {
        let index = EntryType::ALL
            .iter()
            .position(|entry_type| *entry_type == self.creation_entry_type)
            .unwrap_or(0);
        self.creation_entry_type = if index == 0 {
            EntryType::ALL[EntryType::ALL.len() - 1]
        } else {
            EntryType::ALL[index - 1]
        };
        if self.creation_entry_type == EntryType::Folder {
            self.creation_has_args = false;
        }
        self.creation_error = None;
    }

    fn toggle_creation_has_args(&mut self) {
        if self.creation_entry_type == EntryType::Executable {
            self.creation_has_args = !self.creation_has_args;
        }
        self.creation_error = None;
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
