use crate::event::{AppEvent, Event, EventHandler};
use crate::process::{get_listening_processes, ProcessInfo};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    widgets::TableState,
};

#[derive(Debug, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Editing,
}

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// List of processes.
    pub processes: Vec<ProcessInfo>,
    /// Table state for selection.
    pub table_state: TableState,
    /// Filter query.
    pub filter: String,
    /// Current input mode.
    pub input_mode: InputMode,
    /// Show confirmation dialog for killing.
    pub show_confirm: bool,
    /// Show process details.
    pub show_details: bool,
    /// Event handler.
    pub events: EventHandler,
    /// Last refresh time.
    pub last_refresh: std::time::Instant,
}

impl Default for App {
    fn default() -> Self {
        let processes = get_listening_processes().unwrap_or_default();
        let mut table_state = TableState::default();
        if !processes.is_empty() {
            table_state.select(Some(0));
        }
        Self {
            running: true,
            processes,
            table_state,
            filter: String::new(),
            input_mode: InputMode::Normal,
            show_confirm: false,
            show_details: false,
            events: EventHandler::new(),
            last_refresh: std::time::Instant::now(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => self.tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        self.handle_key_events(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Refresh => self.refresh_processes(),
                    AppEvent::Quit => self.quit(),
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        if self.show_confirm {
            match key_event.code {
                KeyCode::Char('y' | 'Y') => {
                    self.kill_selected_process()?;
                    self.show_confirm = false;
                }
                KeyCode::Char('n' | 'N') | KeyCode::Esc => {
                    self.show_confirm = false;
                }
                _ => {}
            }
            return Ok(());
        }

        if self.show_details {
            match key_event.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => {
                    self.show_details = false;
                }
                _ => {}
            }
            return Ok(());
        }

        match self.input_mode {
            InputMode::Normal => match key_event.code {
                KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
                KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                    self.events.send(AppEvent::Quit)
                }
                KeyCode::Char('r') => self.events.send(AppEvent::Refresh),
                KeyCode::Char('/') => {
                    self.input_mode = InputMode::Editing;
                }
                KeyCode::Char('x') => {
                    if self.table_state.selected().is_some() {
                        self.show_confirm = true;
                    }
                }
                KeyCode::Enter => {
                    if self.table_state.selected().is_some() {
                        self.show_details = true;
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.next();
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.previous();
                }
                _ => {}
            },
            InputMode::Editing => match key_event.code {
                KeyCode::Enter | KeyCode::Esc => {
                    self.input_mode = InputMode::Normal;
                }
                KeyCode::Char(c) => {
                    self.filter.push(c);
                    self.table_state.select(Some(0));
                }
                KeyCode::Backspace => {
                    self.filter.pop();
                    self.table_state.select(Some(0));
                }
                _ => {}
            },
        }
        Ok(())
    }

    pub fn next(&mut self) {
        let i = match self.table_state.selected() {
            Some(i) => {
                if i >= self.filtered_processes().count().saturating_sub(1) {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        let i = match self.table_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.filtered_processes().count().saturating_sub(1)
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn filtered_processes(&self) -> impl Iterator<Item = &ProcessInfo> {
        self.processes.iter().filter(|p| {
            self.filter.is_empty()
                || p.name.to_lowercase().contains(&self.filter.to_lowercase())
                || p.port.to_string().contains(&self.filter)
                || p.pid.to_string().contains(&self.filter)
        })
    }

    pub fn refresh_processes(&mut self) {
        self.processes = get_listening_processes().unwrap_or_default();
        if self.table_state.selected().is_none() && !self.processes.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    pub fn kill_selected_process(&mut self) -> color_eyre::Result<()> {
        let pid = if let Some(index) = self.table_state.selected() {
            self.filtered_processes().nth(index).map(|p| p.pid)
        } else {
            None
        };

        if let Some(pid) = pid {
            // Use sysinfo or std to kill
            use sysinfo::{Pid, System};
            let mut sys = System::new_all();
            sys.refresh_all();
            if let Some(p) = sys.process(Pid::from(pid as usize)) {
                p.kill();
            }
            self.refresh_processes();
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&mut self) {
        if self.last_refresh.elapsed() >= std::time::Duration::from_secs(5) {
            self.refresh_processes();
            self.last_refresh = std::time::Instant::now();
        }
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}