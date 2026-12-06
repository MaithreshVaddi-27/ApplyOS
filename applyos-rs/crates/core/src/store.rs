use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPosting {
    pub id: String,
    pub dedupe_key: String,
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub posted_date: Option<String>,
    pub url: String,
    pub portal: String,
    pub description: String,
    pub rank_score: Option<f64>,
    pub verdict: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerEntry {
    pub date: String,
    pub company: String,
    pub role: String,
    pub status: String,
    pub notes: String,
    pub url: String,
}

/// Embedded SQLite + FTS5 persistence store with transactional updates.
pub struct ApplyosStore {
    conn: Connection,
}

impl ApplyosStore {
    pub fn open(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)
            .with_context(|| format!("failed opening sqlite database at {}", db_path.display()))?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS postings (
                dedupe_key  TEXT PRIMARY KEY,
                id          TEXT NOT NULL,
                title       TEXT NOT NULL,
                company     TEXT NOT NULL,
                location    TEXT,
                posted_date TEXT,
                url         TEXT NOT NULL,
                portal      TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                rank_score  REAL,
                verdict     TEXT,
                updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS postings_fts USING fts5(
                title, company, description,
                content='postings',
                content_rowid='rowid'
            );

            CREATE TRIGGER IF NOT EXISTS postings_ai AFTER INSERT ON postings BEGIN
                INSERT INTO postings_fts(rowid, title, company, description)
                VALUES (new.rowid, new.title, new.company, new.description);
            END;

            CREATE TRIGGER IF NOT EXISTS postings_au AFTER UPDATE ON postings BEGIN
                INSERT INTO postings_fts(postings_fts, rowid, title, company, description)
                VALUES ('delete', old.rowid, old.title, old.company, old.description);
                INSERT INTO postings_fts(rowid, title, company, description)
                VALUES (new.rowid, new.title, new.company, new.description);
            END;

            CREATE TABLE IF NOT EXISTS tracker (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                date        TEXT NOT NULL,
                company     TEXT NOT NULL,
                role        TEXT NOT NULL,
                status      TEXT NOT NULL,
                notes       TEXT NOT NULL DEFAULT '',
                url         TEXT NOT NULL DEFAULT '',
                UNIQUE(company, role)
            );
            ",
        )?;
        Ok(())
    }

    pub fn upsert_posting(&self, p: &StoredPosting) -> Result<()> {
        self.conn.execute(
            "INSERT INTO postings (dedupe_key, id, title, company, location, posted_date, url, portal, description, rank_score, verdict)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(dedupe_key) DO UPDATE SET
               title = excluded.title,
               location = excluded.location,
               description = CASE WHEN length(excluded.description) > length(postings.description) THEN excluded.description ELSE postings.description END,
               rank_score = COALESCE(excluded.rank_score, postings.rank_score),
               verdict = COALESCE(excluded.verdict, postings.verdict),
               updated_at = datetime('now')",
            params![
                p.dedupe_key, p.id, p.title, p.company, p.location, p.posted_date, p.url, p.portal,
                p.description, p.rank_score, p.verdict
            ],
        )?;
        Ok(())
    }

    /// Fast full-text query powered by SQLite FTS5.
    pub fn search_fts(&self, query: &str, limit: usize) -> Result<Vec<StoredPosting>> {
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.dedupe_key, p.title, p.company, p.location, p.posted_date, p.url, p.portal, p.description, p.rank_score, p.verdict
             FROM postings_fts f
             JOIN postings p ON p.rowid = f.rowid
             WHERE postings_fts MATCH ?1
             ORDER BY COALESCE(p.rank_score, 0.0) DESC, bm25(postings_fts)
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![query, limit as i64], |r| {
                Ok(StoredPosting {
                    id: r.get(0)?,
                    dedupe_key: r.get(1)?,
                    title: r.get(2)?,
                    company: r.get(3)?,
                    location: r.get(4)?,
                    posted_date: r.get(5)?,
                    url: r.get(6)?,
                    portal: r.get(7)?,
                    description: r.get(8)?,
                    rank_score: r.get(9)?,
                    verdict: r.get(10)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_tracker(&self, e: &TrackerEntry) -> Result<()> {
        self.conn.execute(
            "INSERT INTO tracker (date, company, role, status, notes, url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(company, role) DO UPDATE SET
               date = excluded.date,
               status = excluded.status,
               notes = excluded.notes,
               url = CASE WHEN excluded.url != '' THEN excluded.url ELSE tracker.url END",
            params![e.date, e.company, e.role, e.status, e.notes, e.url],
        )?;
        Ok(())
    }

    pub fn list_tracker(&self, status_filter: Option<&str>) -> Result<Vec<TrackerEntry>> {
        let sql = if status_filter.is_some() {
            "SELECT date, company, role, status, notes, url FROM tracker WHERE status = ?1 ORDER BY date DESC"
        } else {
            "SELECT date, company, role, status, notes, url FROM tracker ORDER BY date DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            Ok(TrackerEntry {
                date: r.get(0)?,
                company: r.get(1)?,
                role: r.get(2)?,
                status: r.get(3)?,
                notes: r.get(4)?,
                url: r.get(5)?,
            })
        };
        let rows = if let Some(s) = status_filter {
            stmt.query_map(params![s], mapper)?
                .collect::<std::result::Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], mapper)?
                .collect::<std::result::Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }
}
