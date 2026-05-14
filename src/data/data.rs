use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use serde::{Deserialize, Serialize};

use crate::ui::theme;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub entry_type: EntryType,
    pub path: String,
    pub has_args: Option<bool>,
}

impl Entry {
    pub fn to_list_line(&self) -> Line<'static> {
        let (label, color) = entry_presentation(self);

        Line::from(vec![
            Span::styled(format!(" {:<5} ", label), theme::chip_style(color)),
            Span::raw("  "),
            Span::styled(
                format!("{:<25}", self.name),
                Style::default()
                    .fg(theme::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("{:<20}", self.kind_label()), theme::dim_style()),
            Span::styled(self.path.clone(), Style::default().fg(theme::MUTED)),
        ])
    }

    pub fn requires_args(&self) -> bool {
        self.entry_type == EntryType::Executable && self.has_args.unwrap_or(false)
    }

    fn kind_label(&self) -> &'static str {
        match self.entry_type {
            EntryType::Executable if self.requires_args() => "Executable + args",
            EntryType::Executable => "Executable",
            EntryType::Folder => "Folder",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Eq, PartialEq)]
pub enum EntryType {
    Folder,
    #[serde(alias = "ExecutableWithArgs")]
    Executable,
}

impl EntryType {
    pub const ALL: [EntryType; 2] = [EntryType::Executable, EntryType::Folder];

    pub fn label(&self) -> &'static str {
        match self {
            EntryType::Executable => "Executable",
            EntryType::Folder => "Folder",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommandHistoryItem {
    pub entry: Entry,
    pub args: Vec<String>,
}

impl CommandHistoryItem {
    pub fn to_list_line(&self) -> Line<'static> {
        let (label, color) = entry_presentation(&self.entry);
        let args = if self.args.is_empty() {
            String::from("<no arguments>")
        } else {
            self.args
                .iter()
                .map(|arg| format!("\"{}\"", arg.replace('"', "\\\"")))
                .collect::<Vec<_>>()
                .join(" ")
        };

        Line::from(vec![
            Span::styled(format!(" {:<5} ", label), theme::chip_style(color)),
            Span::raw("  "),
            Span::styled(
                format!("{:<25}", self.entry.name),
                Style::default()
                    .fg(theme::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:<20}", self.entry.kind_label()),
                theme::dim_style(),
            ),
            Span::styled(args, Style::default().fg(theme::ACCENT_ALT)),
        ])
    }
}

fn entry_presentation(entry: &Entry) -> (&'static str, Color) {
    match entry.entry_type {
        EntryType::Executable if entry.requires_args() => ("ARGS", theme::EXECUTABLE_ARGS),
        EntryType::Executable => ("EXE", theme::EXECUTABLE),
        EntryType::Folder => ("DIR", theme::FOLDER),
    }
}
