use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::App;

pub fn render_form(frame: &mut Frame, app: &App) {
    let container = Block::default()
        .title("Add MCP Server")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::LightBlue));
    let inner = container.inner(frame.area());
    frame.render_widget(container, frame.area());

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(0)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
        ])
        .split(inner);

    let placeholder_style = Style::default().fg(Color::DarkGray);
    let name_label_style = if app.field == FormField::Name {
        Style::default().fg(Color::Magenta)
    } else {
        Style::default()
    };
    let name_placeholder_style = if app.field == FormField::Name {
        Style::default()
    } else {
        placeholder_style
    };
    let name_input = if app.form_name.is_empty() {
        Span::styled("<name>", name_placeholder_style)
    } else {
        Span::styled(app.form_name.as_str(), Style::default())
    };
    let name_line = Line::from(vec![Span::styled("> Name: ", name_label_style), name_input]);
    frame.render_widget(Paragraph::new(name_line), chunks[0]);

    let url_label_style = if app.field == FormField::Url {
        Style::default().fg(Color::Magenta)
    } else {
        Style::default()
    };
    let url_placeholder_style = if app.field == FormField::Url {
        Style::default()
    } else {
        placeholder_style
    };
    let url_input = if app.form_url.is_empty() {
        Span::styled("<https://>", url_placeholder_style)
    } else {
        Span::styled(app.form_url.as_str(), Style::default())
    };
    let url_line = Line::from(vec![Span::styled("> URL: ", url_label_style), url_input]);
    frame.render_widget(Paragraph::new(url_line), chunks[1]);

    let confirm_label = if app.field == FormField::Confirm {
        Style::default().fg(Color::Magenta)
    } else {
        Style::default()
    };
    let confirm_paragraph = Paragraph::new("[Confirm]").style(confirm_label);
    frame.render_widget(confirm_paragraph, chunks[2]);

    let default_footer = "tab/shift+tab/↑↓ change fields • enter saves • esc back".to_string();
    let footer_text = app.status.as_deref().unwrap_or(&default_footer);
    let footer = Paragraph::new(footer_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(footer, chunks[3]);
}

pub fn handle_form_key(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Tab => {
            app.field = app.field.next();
        }
        KeyCode::BackTab => {
            app.field = app.field.previous();
        }
        KeyCode::Down => {
            app.field = app.field.next();
        }
        KeyCode::Up => {
            app.field = app.field.previous();
        }
        KeyCode::Enter => match app.field {
            FormField::Name => app.field = FormField::Url,
            FormField::Url => app.field = FormField::Confirm,
            FormField::Confirm => {
                app.submit_form()?;
            }
        },
        KeyCode::Char(c) => {
            if let Some(buffer) = app.active_field_mut() {
                buffer.push(c);
            }
        }
        KeyCode::Backspace => {
            if let Some(buffer) = app.active_field_mut() {
                buffer.pop();
            }
        }
        _ => {}
    };

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormField {
    Name,
    Url,
    Confirm,
}

impl FormField {
    pub fn next(self) -> Self {
        match self {
            FormField::Name => FormField::Url,
            FormField::Url => FormField::Confirm,
            FormField::Confirm => FormField::Name,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            FormField::Name => FormField::Confirm,
            FormField::Url => FormField::Name,
            FormField::Confirm => FormField::Url,
        }
    }
}
