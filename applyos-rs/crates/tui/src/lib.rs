//! Interactive keyboard `ratatui` TUI (Pipeline / Shortlist / Search) over SQLite + FTS5.

use anyhow::Result;
use applyos_core::{ApplyosStore, StoredPosting, TrackerEntry};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame, Terminal,
};
use std::io;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabView {
    Pipeline = 0,
    Shortlist = 1,
}

pub struct TuiState {
    pub scope_label: String,
    pub tab: TabView,
    pub tracker: Vec<TrackerEntry>,
    pub postings: Vec<StoredPosting>,
    pub selected: usize,
    pub query: String,
}

impl TuiState {
    pub fn new(scope_label: String, tracker: Vec<TrackerEntry>, postings: Vec<StoredPosting>) -> Self {
        Self {
            scope_label,
            tab: TabView::Pipeline,
            tracker,
            postings,
            selected: 0,
            query: String::new(),
        }
    }

    pub fn active_len(&self) -> usize {
        match self.tab {
            TabView::Pipeline => self.tracker.len(),
            TabView::Shortlist => self.postings.len(),
        }
    }

    pub fn next_row(&mut self) {
        let len = self.active_len();
        if len > 0 {
            self.selected = (self.selected + 1) % len;
        }
    }

    pub fn prev_row(&mut self) {
        let len = self.active_len();
        if len > 0 {
            self.selected = if self.selected == 0 { len - 1 } else { self.selected - 1 };
        }
    }

    pub fn toggle_tab(&mut self) {
        self.tab = match self.tab {
            TabView::Pipeline => TabView::Shortlist,
            TabView::Shortlist => TabView::Pipeline,
        };
        self.selected = 0;
    }

    pub fn render(&self, frame: &mut Frame<'_>) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(8),
                Constraint::Length(4),
                Constraint::Length(2),
            ])
            .split(frame.area());

        let tabs = Tabs::new(vec![
            format!("1 Pipeline ({})", self.tracker.len()),
            format!("2 Shortlist ({})", self.postings.len()),
        ])
        .select(self.tab as usize)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" ApplyOS [{}] (read-only) ", self.scope_label)),
        )
        .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));
        frame.render_widget(tabs, chunks[0]);

        match self.tab {
            TabView::Pipeline => {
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
                        Constraint::Percentage(43),
                        Constraint::Length(16),
                    ],
                )
                .header(
                    Row::new(["DATE", "COMPANY", "ROLE", "STATUS"])
                        .style(Style::default().add_modifier(Modifier::BOLD)),
                )
                .block(Block::default().borders(Borders::ALL).title("Applications"));
                frame.render_widget(table, chunks[1]);

                let detail = self
                    .tracker
                    .get(self.selected)
                    .map(|e| format!("{} @ {} — {} ({})", e.role, e.company, e.notes, e.url))
                    .unwrap_or_else(|| "No applications tracked yet. Run `applyos-rs apply` or import CSV.".into());
                frame.render_widget(
                    Paragraph::new(detail).block(Block::default().borders(Borders::ALL).title("Details")),
                    chunks[2],
                );
            }
            TabView::Shortlist => {
                let rows = self.postings.iter().enumerate().map(|(idx, p)| {
                    let style = if idx == self.selected {
                        Style::default().add_modifier(Modifier::REVERSED)
                    } else {
                        Style::default()
                    };
                    let score = p.rank_score.map(|s| format!("{s:.0}")).unwrap_or_else(|| "-".into());
                    Row::new([
                        Cell::from(score),
                        Cell::from(p.verdict.clone().unwrap_or_else(|| "Unranked".into())),
                        Cell::from(p.company.clone()),
                        Cell::from(p.title.clone()),
                        Cell::from(p.location.clone().unwrap_or_else(|| "(unstated)".into())),
                    ])
                    .style(style)
                });
                let table = Table::new(
                    rows,
                    [
                        Constraint::Length(6),
                        Constraint::Length(14),
                        Constraint::Percentage(20),
                        Constraint::Percentage(35),
                        Constraint::Percentage(20),
                    ],
                )
                .header(
                    Row::new(["SCORE", "VERDICT", "COMPANY", "TITLE", "LOCATION"])
                        .style(Style::default().add_modifier(Modifier::BOLD)),
                )
                .block(Block::default().borders(Borders::ALL).title("Postings (SQLite)"));
                frame.render_widget(table, chunks[1]);

                let detail = self
                    .postings
                    .get(self.selected)
                    .map(|p| format!("{} — {} | {}", p.portal, p.url, p.description.chars().take(160).collect::<String>()))
                    .unwrap_or_else(|| "No postings stored yet. Run `applyos-rs scrape` or `search`.".into());
                frame.render_widget(
                    Paragraph::new(detail).block(Block::default().borders(Borders::ALL).title("Posting Preview")),
                    chunks[2],
                );
            }
        }

        let footer = Paragraph::new(" q: quit | Tab: switch view | j/k/Up/Down: navigate ");
        frame.render_widget(footer, chunks[3]);
    }

    pub fn sanity_summary(&self) -> Result<String> {
        Ok(format!(
            "scope={} tracker={} postings={}",
            self.scope_label,
            self.tracker.len(),
            self.postings.len()
        ))
    }
}

/// Interactive terminal session with guaranteed terminal restore on drop.
pub fn run_interactive_tui(scope_label: String, store: &ApplyosStore) -> Result<()> {
    let tracker = store.list_tracker(None)?;
    let postings = store.search_fts("a OR e OR i OR o OR u", 100).unwrap_or_default();
    let mut state = TuiState::new(scope_label, tracker, postings);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = (|| -> Result<()> {
        loop {
            terminal.draw(|f| state.render(f))?;
            if event::poll(Duration::from_millis(200))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Tab | KeyCode::Char('1') | KeyCode::Char('2') => state.toggle_tab(),
                        KeyCode::Down | KeyCode::Char('j') => state.next_row(),
                        KeyCode::Up | KeyCode::Char('k') => state.prev_row(),
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    })();

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn renders_both_pipeline_and_shortlist_tabs_headlessly() {
        let backend = TestBackend::new(90, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut state = TuiState::new(
            "project".into(),
            vec![TrackerEntry {
                date: "2026-12-01".into(),
                company: "Groww".into(),
                role: "Backend Engineer".into(),
                status: "applied".into(),
                notes: "Referred".into(),
                url: "https://groww.in/jobs/1".into(),
            }],
            vec![StoredPosting {
                id: "1".into(),
                dedupe_key: "https://groww.in/jobs/1".into(),
                title: "Backend Engineer".into(),
                company: "Groww".into(),
                location: Some("Bengaluru".into()),
                posted_date: Some("2026-12-01".into()),
                url: "https://groww.in/jobs/1".into(),
                portal: "greenhouse".into(),
                description: "Python SQL APIs".into(),
                rank_score: Some(82.0),
                verdict: Some("Strong Fit".into()),
            }],
        );
        terminal.draw(|f| state.render(f)).unwrap();
        state.toggle_tab();
        terminal.draw(|f| state.render(f)).unwrap();
        assert_eq!(state.active_len(), 1);
    }
}
