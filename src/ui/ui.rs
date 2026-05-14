use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Position},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState, Paragraph},
};

use crate::{
    data::data::Entry,
    ui::{state::State, theme},
};

pub fn render_main_screen(frame: &mut Frame, state: &mut State, selected: usize) {
    render_backdrop(frame);

    let entries = state.entries();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)])
        .split(frame.area());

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

    let status = Paragraph::new(shortcut_line(&[
        ("Enter", "run"),
        ("Left", "history"),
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
