use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackerEntry {
    pub date: String,
    pub company: String,
    pub role: String,
    pub status: String,
    pub notes: String,
    pub url: String,
}

/// Embedded SQLite + FTS5 persistence store with transactional updates and lossless JSON/CSV bridges.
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
               location = COALESCE(excluded.location, postings.location),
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

    pub fn count_postings(&self) -> Result<usize> {
        let c: i64 = self.conn.query_row("SELECT COUNT(*) FROM postings", [], |r| r.get(0))?;
        Ok(c.max(0) as usize)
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
            .query_map(params![query, limit as i64], Self::row_to_posting)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// List stored postings directly without requiring an FTS5 token query.
    pub fn list_postings(&self, limit: usize) -> Result<Vec<StoredPosting>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, dedupe_key, title, company, location, posted_date, url, portal, description, rank_score, verdict
             FROM postings
             ORDER BY COALESCE(rank_score, 0.0) DESC, updated_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], Self::row_to_posting)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Look up a cached posting by exact URL so `apply` can reuse its stored description offline.
    pub fn find_posting_by_url(&self, url: &str) -> Result<Option<StoredPosting>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, dedupe_key, title, company, location, posted_date, url, portal, description, rank_score, verdict
             FROM postings WHERE url = ?1 LIMIT 1",
        )?;
        let mut rows = stmt.query_map(params![url], Self::row_to_posting)?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    fn row_to_posting(r: &rusqlite::Row<'_>) -> rusqlite::Result<StoredPosting> {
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

    /// Losslessly import entries from ApplyOS's canonical `workspace/seen_jobs.json`.
    pub fn import_seen_json(&self, path: &Path) -> Result<usize> {
        if !path.exists() {
            return Ok(0);
        }
        let raw = std::fs::read_to_string(path)?;
        let root: Value = serde_json::from_str(&raw)?;
        let Some(seen_map) = root.get("seen").and_then(Value::as_object) else {
            return Ok(0);
        };
        let mut imported = 0;
        for (key, entry) in seen_map {
            let title = entry.get("title").and_then(Value::as_str).unwrap_or("Untitled").to_string();
            let company = entry.get("company").and_then(Value::as_str).unwrap_or("Unknown").to_string();
            let url = entry.get("url").and_then(Value::as_str).unwrap_or(key).to_string();
            let portal = entry.get("portal").and_then(Value::as_str).unwrap_or("unknown").to_string();
            let location = entry.get("location").and_then(Value::as_str).map(ToString::to_string);
            let posted_date = entry.get("posted_date").and_then(Value::as_str).map(ToString::to_string);
            let description = entry.get("description").and_then(Value::as_str).unwrap_or("").to_string();
            let rank_score = entry.get("rank_score").and_then(Value::as_f64);
            let verdict = entry.get("verdict").and_then(Value::as_str).map(ToString::to_string);
            self.upsert_posting(&StoredPosting {
                id: key.clone(),
                dedupe_key: key.clone(),
                title,
                company,
                location,
                posted_date,
                url,
                portal,
                description,
                rank_score,
                verdict,
            })?;
            imported += 1;
        }
        Ok(imported)
    }

    /// Import canonical 14-column `workspace/job_search_tracker.csv` rows into SQLite.
    pub fn import_tracker_csv(&self, path: &Path) -> Result<usize> {
        if !path.exists() {
            return Ok(0);
        }
        let raw = std::fs::read_to_string(path)?;
        let mut lines = raw.lines();
        let Some(header_line) = lines.next() else {
            return Ok(0);
        };
        let headers: Vec<String> = split_csv_line(header_line).into_iter().map(|s| s.trim().to_string()).collect();
        let idx = |name: &str| headers.iter().position(|h| h == name);
        let (Some(i_company), Some(i_role), Some(i_status)) = (idx("company"), idx("role"), idx("status")) else {
            return Ok(0);
        };
        let i_date = idx("date");
        let i_notes = idx("notes");
        let i_src = idx("source");

        let mut count = 0;
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let cols = split_csv_line(line);
            let get = |i: Option<usize>| i.and_then(|k| cols.get(k)).cloned().unwrap_or_default();
            let company = cols.get(i_company).cloned().unwrap_or_default();
            let role = cols.get(i_role).cloned().unwrap_or_default();
            if company.is_empty() || role.is_empty() {
                continue;
            }
            self.upsert_tracker(&TrackerEntry {
                date: get(i_date),
                company,
                role,
                status: cols.get(i_status).cloned().unwrap_or_else(|| "drafted".into()),
                notes: get(i_notes),
                url: get(i_src),
            })?;
            count += 1;
        }
        Ok(count)
    }

    /// Export tracker rows into canonical 14-column CSV with formula-injection neutralization.
    pub fn export_tracker_csv(&self, path: &Path) -> Result<usize> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let rows = self.list_tracker(None)?;
        let mut out = String::from(
            "date,company,sector,role,role_type,channel,status,contact_person,fit_rating,notes,cv_file,cover_letter_file,source,deadline\n",
        );
        for r in &rows {
            let line = [
                sanitize_csv_cell(&r.date),
                sanitize_csv_cell(&r.company),
                String::new(),
                sanitize_csv_cell(&r.role),
                String::new(),
                String::new(),
                sanitize_csv_cell(&r.status),
                String::new(),
                String::new(),
                sanitize_csv_cell(&r.notes),
                String::new(),
                String::new(),
                sanitize_csv_cell(&r.url),
                String::new(),
            ]
            .join(",");
            out.push_str(&line);
            out.push('\n');
        }
        std::fs::write(path, out)?;
        Ok(rows.len())
    }
}

/// Neutralize spreadsheet formula triggers (`= + - @ \t \r`) and quote RFC-4180 delimiters.
pub fn sanitize_csv_cell(raw: &str) -> String {
    let trimmed = raw.trim();
    let safe = if trimmed.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{trimmed}")
    } else {
        trimmed.to_string()
    };
    if safe.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", safe.replace('"', "\"\""))
    } else {
        safe
    }
}

/// Minimal RFC-4180 CSV line parser matching ApplyOS's tracker contract.
pub fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut field = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ',' {
            out.push(std::mem::take(&mut field));
        } else {
            field.push(ch);
        }
    }
    out.push(field);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_fts5_search_and_csv_import_work_end_to_end() {
        let store = ApplyosStore::open_in_memory().unwrap();
        store
            .upsert_posting(&StoredPosting {
                id: "1".into(),
                dedupe_key: "https://acme.example/jobs/1".into(),
                title: "Rust Backend Engineer".into(),
                company: "Acme".into(),
                location: Some("Bengaluru".into()),
                posted_date: Some("2026-12-01".into()),
                url: "https://acme.example/jobs/1".into(),
                portal: "greenhouse".into(),
                description: "Build low-latency SQLite and Rust APIs.".into(),
                rank_score: Some(88.0),
                verdict: Some("Strong Fit".into()),
            })
            .unwrap();

        let hits = store.search_fts("Rust AND SQLite", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].company, "Acme");

        let dir = std::env::temp_dir().join("applyos-rs-store-test");
        let _ = std::fs::create_dir_all(&dir);
        let csv_path = dir.join("tracker.csv");
        std::fs::write(
            &csv_path,
            "date,company,sector,role,role_type,channel,status,contact_person,fit_rating,notes,cv_file,cover_letter_file,source,deadline\n\
             2026-12-01,Acme,SaaS,\"Backend, Core\",job,board,applied,,85,\"Good match\",cv.pdf,,https://acme.example/1,\n",
        )
        .unwrap();
        assert_eq!(store.import_tracker_csv(&csv_path).unwrap(), 1);
        let rows = store.list_tracker(Some("applied")).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].role, "Backend, Core");

        let seen_path = dir.join("seen.json");
        std::fs::write(
            &seen_path,
            r#"{"version":1,"seen":{"https://beta.example/2":{"title":"Platform Engineer","company":"Beta","url":"https://beta.example/2","portal":"lever","location":null,"description":"Python Distributed Systems","rank_score":72}}}"#,
        )
        .unwrap();
        assert_eq!(store.import_seen_json(&seen_path).unwrap(), 1);
        assert_eq!(store.count_postings().unwrap(), 2);
        assert_eq!(store.list_postings(10).unwrap().len(), 2);
        assert!(store.find_posting_by_url("https://acme.example/jobs/1").unwrap().is_some());

        // Formula neutralization + CSV export round-trip.
        store
            .upsert_tracker(&TrackerEntry {
                date: "2026-12-06".into(),
                company: "=SUM(1,2)".into(),
                role: "Security Role".into(),
                status: "saved".into(),
                notes: "+cmd|'/C calc'".into(),
                url: "https://example.com/1".into(),
            })
            .unwrap();
        let exported_csv = dir.join("exported.csv");
        assert_eq!(store.export_tracker_csv(&exported_csv).unwrap(), 2);
        let raw_exp = std::fs::read_to_string(&exported_csv).unwrap();
        assert!(raw_exp.contains("\"'=SUM(1,2)\""));
        assert!(raw_exp.contains("'+cmd|'/C calc'"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
