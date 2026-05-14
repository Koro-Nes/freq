use ratatui::{
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders, Padding},
};

pub const BACKGROUND: Color = Color::Rgb(10, 14, 24);
pub const SURFACE: Color = Color::Rgb(16, 22, 36);
pub const SURFACE_HIGHLIGHT: Color = Color::Rgb(33, 43, 65);
pub const BORDER: Color = Color::Rgb(69, 84, 116);
pub const BORDER_ACTIVE: Color = Color::Rgb(112, 203, 255);
pub const TEXT: Color = Color::Rgb(229, 236, 246);
pub const MUTED: Color = Color::Rgb(139, 152, 178);
pub const SUBTLE: Color = Color::Rgb(91, 105, 135);
pub const ACCENT: Color = Color::Rgb(125, 211, 252);
pub const ACCENT_ALT: Color = Color::Rgb(196, 181, 253);
pub const SUCCESS: Color = Color::Rgb(52, 211, 153);
pub const WARNING: Color = Color::Rgb(251, 191, 36);
pub const DANGER: Color = Color::Rgb(251, 113, 133);
pub const EXECUTABLE: Color = Color::Rgb(74, 222, 128);
pub const EXECUTABLE_ARGS: Color = Color::Rgb(45, 212, 191);
pub const FOLDER: Color = Color::Rgb(250, 204, 21);

pub fn screen_style() -> Style {
    Style::default().bg(BACKGROUND).fg(TEXT)
}

pub fn panel_block(title: impl Into<String>) -> Block<'static> {
    Block::default()
        .title(title.into())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .title_style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD))
        .style(Style::default().bg(SURFACE).fg(TEXT))
        .padding(Padding::horizontal(1))
}

pub fn active_panel_block(title: impl Into<String>) -> Block<'static> {
    panel_block(title).border_style(Style::default().fg(BORDER_ACTIVE))
}

pub fn selected_style() -> Style {
    Style::default()
        .bg(SURFACE_HIGHLIGHT)
        .fg(TEXT)
        .add_modifier(Modifier::BOLD)
}

pub fn dim_style() -> Style {
    Style::default().fg(MUTED)
}

pub fn subtle_style() -> Style {
    Style::default().fg(SUBTLE)
}

pub fn chip_style(color: Color) -> Style {
    Style::default()
        .bg(color)
        .fg(BACKGROUND)
        .add_modifier(Modifier::BOLD)
}
