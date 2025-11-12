use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

mod form;
use form::{FormField, handle_form_key, render_form};

const MCP_SERVER_FILE: &str = "mcp_servers.json";

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let mut app = App::load()?;
    let result = run(terminal, &mut app);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal, app: &mut App) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, app))?;
        if let Event::Key(key) = event::read()? {
            if app.handle_key(key)? {
                break Ok(());
            }
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Checklist => render_checklist(frame, app),
        Screen::Form => render_form(frame, app),
    }
}

fn render_checklist(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(4), Constraint::Length(3)])
        .split(frame.area());

    let mut server_items = Vec::with_capacity(app.servers.len() + 1);

    server_items.extend(app.servers.iter().map(|server| {
        let symbol = if server.enabled { "[✓]" } else { "[ ]" };
        ListItem::new(vec![Line::from(vec![
            Span::styled(symbol, Style::default().fg(Color::LightGreen)),
            Span::raw(" "),
            Span::styled(&server.name, Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" ("),
            Span::raw(&server.url),
            Span::raw(")"),
        ])])
    }));
    server_items.push(ListItem::new(vec![Line::from(vec![
        Span::styled("[ ]", Style::default().fg(Color::LightYellow)),
        Span::raw(" "),
        Span::styled("Add a new MCP server", Style::default().fg(Color::Gray)),
    ])]));

    let mut server_state = ListState::default();
    let total_entries = server_items.len();
    server_state.select(Some(
        app.server_selected.min(total_entries.saturating_sub(1)),
    ));

    let checklist = List::new(server_items)
        .highlight_style(Style::default().fg(Color::Magenta))
        .highlight_symbol("→ ");

    frame.render_stateful_widget(checklist, chunks[0], &mut server_state);

    let default_footer = "space/enter toggles items • q/esc to quit";
    let footer_text = app.status.as_deref().unwrap_or(&default_footer);
    let footer = Paragraph::new(footer_text)
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(footer, chunks[1]);
}

struct App {
    servers: Vec<McpServer>,
    server_selected: usize,
    form_name: String,
    form_url: String,
    screen: Screen,
    field: FormField,
    status: Option<String>,
    data_file: PathBuf,
}

impl App {
    fn load() -> Result<Self> {
        let data_file = std::env::current_dir()?.join(MCP_SERVER_FILE);
        let servers = load_servers(&data_file)?;
        Ok(Self {
            servers,
            server_selected: 0,
            form_name: String::new(),
            form_url: String::new(),
            screen: Screen::Checklist,
            field: FormField::Name,
            status: None,
            data_file,
        })
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<bool> {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Ok(true);
        }

        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc => {
                if self.screen == Screen::Form {
                    self.screen = Screen::Checklist;
                } else {
                    return Ok(true);
                }
            }
            KeyCode::Up => {
                if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                } else if self.screen == Screen::Checklist {
                    self.selection_previous();
                }
            }
            KeyCode::Down => {
                if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                } else if self.screen == Screen::Checklist {
                    self.selection_next();
                }
            }
            KeyCode::Char(' ') => {
                if self.screen == Screen::Checklist {
                    if self.server_selected < self.servers.len() {
                        self.toggle_selected_server()?;
                    }
                }
            }
            KeyCode::Tab => {
                if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                }
            }
            KeyCode::BackTab => {
                if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                }
            }
            KeyCode::Enter => {
                if self.screen == Screen::Checklist {
                    if self.server_selected >= self.servers.len() {
                        self.screen = Screen::Form;
                        self.field = FormField::Name;
                    } else {
                        self.toggle_selected_server()?;
                    }
                } else if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                }
            }
            KeyCode::Char(_) => {
                if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                }
            }
            KeyCode::Backspace => {
                if self.screen == Screen::Form {
                    handle_form_key(self, key)?;
                }
            }
            _ => {}
        }

        Ok(false)
    }

    pub(crate) fn active_field_mut(&mut self) -> Option<&mut String> {
        if self.screen != Screen::Form {
            return None;
        }

        match self.field {
            FormField::Name => Some(&mut self.form_name),
            FormField::Url => Some(&mut self.form_url),
            FormField::Confirm => None,
        }
    }

    fn selection_next(&mut self) {
        let total = self.servers.len() + 1;
        if total == 0 {
            return;
        }
        self.server_selected = (self.server_selected + 1) % total;
    }

    fn selection_previous(&mut self) {
        let total = self.servers.len() + 1;
        if total == 0 {
            return;
        }
        if self.server_selected == 0 {
            self.server_selected = total - 1;
        } else {
            self.server_selected -= 1;
        }
    }

    fn selected_server_index(&self) -> Option<usize> {
        if self.server_selected < self.servers.len() {
            Some(self.server_selected)
        } else {
            None
        }
    }

    fn toggle_selected_server(&mut self) -> Result<()> {
        if let Some(idx) = self.selected_server_index() {
            let enabled = {
                let server = &mut self.servers[idx];
                server.enabled = !server.enabled;
                server.enabled
            };

            let name = self.servers[idx].name.clone();
            self.save_servers()?;
            self.status = Some(format!(
                "{} {}",
                name,
                if enabled { "enabled" } else { "disabled" }
            ));
        }
        Ok(())
    }

    fn submit_form(&mut self) -> Result<()> {
        let name = self.form_name.trim().to_string();
        let url = self.form_url.trim().to_string();
        if name.is_empty() || url.is_empty() {
            self.status = Some("Name and URL are required".into());
            return Ok(());
        }

        let server = McpServer {
            name: name.clone(),
            url: url.clone(),
            enabled: true,
        };
        self.servers.push(server);
        self.server_selected = self.servers.len().saturating_sub(1);
        self.save_servers()?;
        self.form_name.clear();
        self.form_url.clear();
        self.screen = Screen::Checklist;
        self.field = FormField::Name;
        self.status = Some(format!("Saved MCP '{}'", name));
        Ok(())
    }

    fn save_servers(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.servers)?;
        fs::write(&self.data_file, json)?;
        Ok(())
    }
}

fn load_servers(path: &Path) -> Result<Vec<McpServer>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(serde_json::from_str(&contents)?),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(err.into()),
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct McpServer {
    name: String,
    url: String,
    #[serde(default = "default_enabled")]
    enabled: bool,
}

fn default_enabled() -> bool {
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Checklist,
    Form,
}
