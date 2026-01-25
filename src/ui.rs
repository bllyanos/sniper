use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, Widget},
    prelude::Stylize,
};

use crate::app::{App, InputMode};
use crate::process::is_root;

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let chunks = Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Filter
                Constraint::Min(0),    // Table
                Constraint::Length(1), // Status bar
            ])
            .split(area);

        // Filter bar
        let filter_style = if self.input_mode == InputMode::Editing {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        };

        let filter_block = Block::default()
            .borders(Borders::ALL)
            .title(" Filter (Press '/' to edit, 'Esc' to stop) ")
            .style(filter_style);
        
        let filter_text = if self.input_mode == InputMode::Editing {
            format!("{}█", self.filter)
        } else {
            self.filter.clone()
        };
        Paragraph::new(filter_text)
            .block(filter_block)
            .render(chunks[0], buf);

        // Table
        let header_cells = ["Protocol", "Port", "PID", "Process Name"]
            .iter()
            .map(|h| Cell::from(*h).style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)));
        let header = Row::new(header_cells)
            .style(Style::default().bg(Color::Blue))
            .height(1)
            .bottom_margin(1);

        let rows = self.filtered_processes().map(|process| {
            let cells = vec![
                Cell::from(process.protocol.to_string()),
                Cell::from(process.port.to_string()),
                Cell::from(process.pid.to_string()),
                Cell::from(process.name.clone()),
            ];
            Row::new(cells).height(1)
        });

        let table = Table::new(
            rows,
            [
                Constraint::Percentage(15),
                Constraint::Percentage(15),
                Constraint::Percentage(15),
                Constraint::Percentage(55),
            ],
        )
        .header(header)
        .block(Block::default().borders(Borders::ALL).title(" Listening Processes "))
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">> ");

        ratatui::widgets::StatefulWidget::render(table, chunks[1], buf, &mut self.table_state);

        // Status bar
        let mut status_text = if self.input_mode == InputMode::Editing {
            " EDITING MODE | Press 'Enter' or 'Esc' to return to Normal mode ".to_string()
        } else {
            " NORMAL MODE | [/] Filter | [r] Refresh | [x] Kill | [Enter] Details | [j/k] Navigate | [q] Quit ".to_string()
        };

        if !is_root() {
            status_text.push_str(" | WARNING: Not running as root, some processes may be hidden");
        }

        let status_bar = Paragraph::new(status_text)
            .style(Style::default().bg(Color::DarkGray).fg(Color::White));
        status_bar.render(chunks[2], buf);

        // Process Details Modal
        if self.show_details {
            if let Some(index) = self.table_state.selected() {
                if let Some(process) = self.filtered_processes().nth(index) {
                    let area = centered_rect(80, 60, area);
                    Clear.render(area, buf);
                    let block = Block::default()
                        .title(format!(" Details: {} (PID: {}) ", process.name, process.pid))
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Cyan));

                    use sysinfo::{Pid, System};
                    let mut sys = System::new_all();
                    sys.refresh_all();
                    
                    let mut details = vec![
                        ratatui::text::Line::from(vec![" Name: ".into(), process.name.clone().yellow()]),
                        ratatui::text::Line::from(vec![" PID: ".into(), process.pid.to_string().yellow()]),
                        ratatui::text::Line::from(vec![" Protocol: ".into(), process.protocol.to_string().yellow()]),
                        ratatui::text::Line::from(vec![" Port: ".into(), process.port.to_string().yellow()]),
                        ratatui::text::Line::from(""),
                    ];

                    if let Some(p) = sys.process(Pid::from(process.pid as usize)) {
                        details.push(ratatui::text::Line::from(vec![" Parent PID: ".into(), p.parent().map(|id| id.to_string()).unwrap_or_else(|| "None".to_string()).yellow()]));
                        details.push(ratatui::text::Line::from(vec![" User: ".into(), p.user_id().map(|u| u.to_string()).unwrap_or_else(|| "Unknown".to_string()).yellow()]));
                        details.push(ratatui::text::Line::from(vec![" Memory: ".into(), format!("{:.2} MB", p.memory() as f64 / 1024.0 / 1024.0).yellow()]));
                        details.push(ratatui::text::Line::from(vec![" CPU Usage: ".into(), format!("{:.1}%", p.cpu_usage()).yellow()]));
                        details.push(ratatui::text::Line::from(""));
                        details.push(ratatui::text::Line::from(" Full Command:".bold()));
                        let cmd = p.cmd().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>().join(" ");
                        details.push(ratatui::text::Line::from(cmd.dim()));
                    } else {
                        details.push(ratatui::text::Line::from(" (Could not fetch additional process info)".red()));
                    }

                    details.push(ratatui::text::Line::from(""));
                    details.push(ratatui::text::Line::from(" Press 'Esc' or 'Enter' to close ".italic()).centered());

                    let paragraph = Paragraph::new(details)
                        .block(block)
                        .wrap(ratatui::widgets::Wrap { trim: true });
                    paragraph.render(area, buf);
                }
            }
        }

        // Confirmation Modal
        if self.show_confirm {
            if let Some(index) = self.table_state.selected() {
                if let Some(process) = self.filtered_processes().nth(index) {
                    let area = centered_rect(60, 20, area);
                    Clear.render(area, buf); // Clear the area before rendering the modal
                    let block = Block::default()
                        .title(" Confirmation ")
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Red));
                    
                    let text = vec![
                        ratatui::text::Line::from(""),
                        ratatui::text::Line::from(format!(" Kill process '{}' (PID: {})?", process.name, process.pid)).centered(),
                        ratatui::text::Line::from(""),
                        ratatui::text::Line::from(" [y] Yes / [n] No ").centered(),
                    ];
                    let paragraph = Paragraph::new(text)
                        .block(block)
                        .wrap(ratatui::widgets::Wrap { trim: true });
                    paragraph.render(area, buf);
                }
            }
        }
    }
}

/// helper function to create a centered rect using up certain percentage of the available rect `r`
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}