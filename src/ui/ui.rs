use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState, Paragraph},
};

use crate::{
    data::data::{Entry, EntryType},
    ui::{
        state::{CreationField, State},
        theme,
    },
};

pub fn render_main_screen(frame: &mut Frame, state: &mut State, selected: usize) {
    render_backdrop(frame);

    let entries = state.entries();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)])
        .split(frame.area());

    if entries.is_empty() {
        let empty = Paragraph::new("No entries yet. Press Right to create one.")
            .style(theme::dim_style())
            .block(theme::active_panel_block("Programs (0)"));
        frame.render_widget(empty, chunks[0]);
    } else {
        let list_items: Vec<ListItem> = entries
            .iter()
            .map(|e| ListItem::new(e.to_list_line()))
            .collect();

        let list = List::new(list_items)
            .block(theme::active_panel_block(format!(
                "Programs ({})",
                entries.len()
            )))
            .highlight_style(theme::selected_style())
            .highlight_symbol(">> ");

        let mut list_state = ListState::default();
        list_state.select(Some(selected % entries.len()));

        frame.render_stateful_widget(list, chunks[0], &mut list_state);
    }

    let status = Paragraph::new(shortcut_line(&[
        ("Enter", "run"),
        ("Left", "history"),
        ("Right", "create"),
        ("Up/Down", "select"),
        ("Q", "quit"),
    ]))
    .block(theme::panel_block("Controls"));
    frame.render_widget(status, chunks[1]);
}

pub fn render_history_screen(frame: &mut Frame, state: &mut State, selected: usize) {
    render_backdrop(frame);

    let history = state.history();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)])
        .split(frame.area());

    if history.is_empty() {
        let empty = Paragraph::new("No commands have been run yet.")
            .style(theme::dim_style())
            .block(theme::active_panel_block("Command History"));
        frame.render_widget(empty, chunks[0]);
    } else {
        let list_items: Vec<ListItem> = history
            .iter()
            .map(|history_item| ListItem::new(history_item.to_list_line()))
            .collect();

        let list = List::new(list_items)
            .block(theme::active_panel_block(format!(
                "Command History ({})",
                history.len()
            )))
            .highlight_style(theme::selected_style())
            .highlight_symbol(">> ");

        let mut list_state = ListState::default();
        list_state.select(Some(selected.min(history.len() - 1)));

        frame.render_stateful_widget(list, chunks[0], &mut list_state);
    }

    let status = Paragraph::new(shortcut_line(&[("Enter", "run"), ("Right/Esc", "return")]))
        .block(theme::panel_block("Controls"));
    frame.render_widget(status, chunks[1]);
}

pub fn render_args_screen(frame: &mut Frame, state: &mut State, entry: &Entry) {
    render_backdrop(frame);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(frame.area());

    let input_width = chunks[0].width.saturating_sub(4) as usize;
    let cursor = state.argument_cursor;
    let display_start = cursor.saturating_sub(input_width.saturating_sub(1));
    let display_argument: String = state
        .current_argument()
        .chars()
        .skip(display_start)
        .take(input_width)
        .collect();

    let input = Paragraph::new(display_argument)
        .block(theme::active_panel_block(format!(
            "Argument {} for {}",
            state.selected_argument + 1,
            entry.name
        )))
        .style(Style::default().fg(theme::TEXT).bg(theme::SURFACE));

    frame.render_widget(input, chunks[0]);

    let items: Vec<ListItem> = state
        .arguments
        .iter()
        .enumerate()
        .map(|(index, argument)| {
            let (display, value_style) = if argument.is_empty() {
                (
                    String::from("<empty>"),
                    theme::subtle_style().add_modifier(Modifier::ITALIC),
                )
            } else {
                (argument.clone(), Style::default().fg(theme::TEXT))
            };

            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {:>2} ", index + 1),
                    theme::chip_style(if index == state.selected_argument {
                        theme::ACCENT
                    } else {
                        theme::SUBTLE
                    }),
                ),
                Span::raw("  "),
                Span::styled(display, value_style),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(theme::panel_block("Arguments"))
        .highlight_style(theme::selected_style())
        .highlight_symbol(">> ");

    let mut list_state = ListState::default();
    list_state.select(Some(state.selected_argument));

    frame.render_stateful_widget(list, chunks[1], &mut list_state);

    let status = match &state.argument_error {
        Some(error) => Paragraph::new(error.as_str()).style(
            Style::default()
                .fg(theme::DANGER)
                .add_modifier(Modifier::BOLD),
        ),
        None => Paragraph::new(shortcut_line(&[
            ("Enter", "run"),
            ("Ctrl+N", "add"),
            ("Ctrl+D", "remove"),
            ("Tab", "next"),
            ("Esc", "return"),
        ])),
    }
    .block(theme::panel_block("Controls"));

    frame.render_widget(status, chunks[2]);

    let cursor_x = chunks[0]
        .x
        .saturating_add(2)
        .saturating_add(cursor.saturating_sub(display_start) as u16)
        .min(chunks[0].x + chunks[0].width.saturating_sub(3));
    frame.set_cursor_position(Position::new(cursor_x, chunks[0].y + 1));
}

pub fn render_creation_screen(frame: &mut Frame, state: &mut State) {
    render_backdrop(frame);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(frame.area());

    let type_line = Line::from(
        EntryType::ALL
            .iter()
            .enumerate()
            .flat_map(|(index, entry_type)| {
                let style = if *entry_type == state.creation_entry_type {
                    theme::chip_style(theme::ACCENT)
                } else {
                    theme::dim_style()
                };
                let mut spans = vec![Span::styled(format!(" {} ", entry_type.label()), style)];
                if index < EntryType::ALL.len() - 1 {
                    spans.push(Span::raw("  "));
                }
                spans
            })
            .collect::<Vec<_>>(),
    );
    let type_block = if state.selected_creation_field == CreationField::Type {
        theme::active_panel_block("Type")
    } else {
        theme::panel_block("Type")
    };
    frame.render_widget(Paragraph::new(type_line).block(type_block), chunks[0]);

    let args_enabled =
        state.creation_entry_type == EntryType::Executable && state.creation_has_args;
    let args_style = if args_enabled {
        theme::chip_style(theme::ACCENT)
    } else if state.creation_entry_type == EntryType::Folder {
        theme::subtle_style().add_modifier(Modifier::ITALIC)
    } else {
        theme::dim_style()
    };
    let args_text = if state.creation_entry_type == EntryType::Folder {
        " unavailable for folders "
    } else if args_enabled {
        " yes "
    } else {
        " no "
    };
    let args_block = if state.selected_creation_field == CreationField::Args {
        theme::active_panel_block("Has Args")
    } else {
        theme::panel_block("Has Args")
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(args_text, args_style)])).block(args_block),
        chunks[1],
    );

    let name_cursor = if state.selected_creation_field == CreationField::Name {
        state.creation_cursor
    } else {
        0
    };
    let name_display = creation_text_window(&state.creation_name, name_cursor, chunks[2]);
    let name_style = if state.creation_name.is_empty() {
        theme::subtle_style().add_modifier(Modifier::ITALIC)
    } else {
        Style::default().fg(theme::TEXT)
    };
    let name_block = if state.selected_creation_field == CreationField::Name {
        theme::active_panel_block("Name")
    } else {
        theme::panel_block("Name")
    };
    frame.render_widget(
        Paragraph::new(if state.creation_name.is_empty() {
            "<entry name>".to_string()
        } else {
            name_display.value.clone()
        })
        .style(name_style)
        .block(name_block),
        chunks[2],
    );

    let path_cursor = if state.selected_creation_field == CreationField::Path {
        state.creation_cursor
    } else {
        0
    };
    let path_display = creation_text_window(&state.creation_path, path_cursor, chunks[3]);
    let path_style = if state.creation_path.is_empty() {
        theme::subtle_style().add_modifier(Modifier::ITALIC)
    } else {
        Style::default().fg(theme::TEXT)
    };
    let path_block = if state.selected_creation_field == CreationField::Path {
        theme::active_panel_block("Path")
    } else {
        theme::panel_block("Path")
    };
    frame.render_widget(
        Paragraph::new(if state.creation_path.is_empty() {
            "<path to executable, script, or folder>".to_string()
        } else {
            path_display.value.clone()
        })
        .style(path_style)
        .block(path_block),
        chunks[3],
    );

    let preview_entry = Entry {
        name: if state.creation_name.trim().is_empty() {
            String::from("<new entry>")
        } else {
            state.creation_name.trim().to_string()
        },
        entry_type: state.creation_entry_type,
        path: if state.creation_path.trim().is_empty() {
            String::from("<path>")
        } else {
            state.creation_path.trim().to_string()
        },
        has_args: Some(
            state.creation_entry_type == EntryType::Executable && state.creation_has_args,
        ),
    };
    let preview = Paragraph::new(preview_entry.to_list_line())
        .block(theme::panel_block("Preview"))
        .style(Style::default().fg(theme::TEXT));
    frame.render_widget(preview, chunks[4]);

    let status = match &state.creation_error {
        Some(error) => Paragraph::new(error.as_str()).style(
            Style::default()
                .fg(theme::DANGER)
                .add_modifier(Modifier::BOLD),
        ),
        None => Paragraph::new(shortcut_line(&[
            ("Enter", "save"),
            ("Tab", "next"),
            ("Left/Right", "edit"),
            ("Esc", "return"),
        ])),
    }
    .block(theme::panel_block("Controls"));
    frame.render_widget(status, chunks[5]);

    match state.selected_creation_field {
        CreationField::Name => set_creation_cursor(frame, chunks[2], &name_display),
        CreationField::Path => set_creation_cursor(frame, chunks[3], &path_display),
        CreationField::Type | CreationField::Args => {}
    }
}

fn render_backdrop(frame: &mut Frame) {
    frame.render_widget(Block::default().style(theme::screen_style()), frame.area());
}

fn shortcut_line(shortcuts: &[(&'static str, &'static str)]) -> Line<'static> {
    let mut spans = Vec::new();

    for (index, (key, action)) in shortcuts.iter().enumerate() {
        if index > 0 {
            spans.push(Span::styled("  ", theme::subtle_style()));
        }

        spans.push(Span::styled(
            format!(" {} ", key),
            Style::default()
                .fg(theme::BACKGROUND)
                .bg(theme::ACCENT_ALT)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(*action, theme::dim_style()));
    }

    Line::from(spans)
}

struct TextWindow {
    value: String,
    cursor_offset: usize,
}

fn creation_text_window(value: &str, cursor: usize, area: Rect) -> TextWindow {
    let input_width = area.width.saturating_sub(4) as usize;
    let display_start = cursor.saturating_sub(input_width.saturating_sub(1));
    let value = value
        .chars()
        .skip(display_start)
        .take(input_width)
        .collect();

    TextWindow {
        value,
        cursor_offset: cursor.saturating_sub(display_start),
    }
}

fn set_creation_cursor(frame: &mut Frame, area: Rect, display: &TextWindow) {
    let cursor_x = area
        .x
        .saturating_add(2)
        .saturating_add(display.cursor_offset as u16);
    frame.set_cursor_position(Position::new(
        cursor_x.min(area.x + area.width.saturating_sub(3)),
        area.y + 1,
    ));
}
