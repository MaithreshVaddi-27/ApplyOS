//! Read-only interactive `ratatui` pipeline & shortlist terminal UI over ApplyOS SQLite state.

use anyhow::Result;
use applyos_core::TrackerEntry;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

pub struct TuiState {
    pub scope_label: String,
    pub tracker: Vec<TrackerEntry>,
    pub selected: usize,
}

impl TuiState {
    pub fn render(&self, frame: &mut Frame<'_>) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(6), Constraint::Length(2)])
            .split(frame.area());

        let header = Paragraph::new(format!(
            " ApplyOS Pipeline [{}] — {} tracked application(s) (read-only)",
            self.scope_label,
            self.tracker.len()
        ))
        .block(Block::default().borders(Borders::ALL).title("ApplyOS"))
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));
        frame.render_widget(header, chunks[0]);

        let rows = self.tracker.iter().enumerate().map(|(idx, e)| {
            let style = if idx == self.selected {
                Style::default().add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            };
            Row::new([
                Cell::from(e.date.clone()),
                Cell::from(e.company.clone()),
                Cell::from(e.role.clone()),
                Cell::from(e.status.clone()),
            ])
            .style(style)
        });

        let table = Table::new(
            rows,
            [
                Constraint::Length(12),
                Constraint::Percentage(25),
                Constraint::Percentage(40),
                Constraint::Length(16),
            ],
        )
        .header(
            Row::new(["DATE", "COMPANY", "ROLE", "STATUS"])
                .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(Block::default().borders(Borders::ALL).title("Applications"));
        frame.render_widget(table, chunks[1]);

        let footer = Paragraph::new(" q: quit | up/down: select | SQLite + FTS5 native core ");
        frame.render_widget(footer, chunks[2]);
    }

    pub fn sanity_summary(&self) -> Result<String> {
        Ok(format!(
            "scope={} entries={}",
            self.scope_label,
            self.tracker.len()
        ))
    }
}
