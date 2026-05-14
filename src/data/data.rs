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
        let (label, color) = entry_type_presentation(&self.entry_type);

        Line::from(vec![
            Span::styled(format!(" {:<5} ", label), theme::chip_style(color)),
            Span::raw("  "),
            Span::styled(
                format!("{:<25}", self.name),
                Style::default()
                    .fg(theme::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:<20}", format!("{:?}", self.entry_type)),
                theme::dim_style(),
            ),
            Span::styled(self.path.clone(), Style::default().fg(theme::MUTED)),
        ])
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum EntryType {
    Folder,
    Executable,
    ExecutableWithArgs,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommandHistoryItem {
    pub entry: Entry,
    pub args: Vec<String>,
}

impl CommandHistoryItem {
    pub fn to_list_line(&self) -> Line<'static> {
        let (label, color) = entry_type_presentation(&self.entry.entry_type);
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
                format!("{:<20}", format!("{:?}", self.entry.entry_type)),
                theme::dim_style(),
            ),
            Span::styled(args, Style::default().fg(theme::ACCENT_ALT)),
        ])
    }
}

fn entry_type_presentation(entry_type: &EntryType) -> (&'static str, Color) {
    match entry_type {
        EntryType::Executable => ("EXE", theme::EXECUTABLE),
        EntryType::ExecutableWithArgs => ("ARGS", theme::EXECUTABLE_ARGS),
        EntryType::Folder => ("DIR", theme::FOLDER),
    }
}
