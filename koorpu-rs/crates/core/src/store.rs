use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Crash-safe atomic write via sibling temp file + `sync_all` + `rename`.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        ".{}.tmp.{}.{seq}",
        path.file_name().and_then(|s| s.to_str()).unwrap_or("applyos"),
        std::process::id()
    );
    let tmp_path = parent.join(tmp_name);
    {
        let mut f = std::fs::File::create(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

/// The 14 canonical tracker columns, in order (framework contract; TS
/// `TRACKER_COLUMNS` in packages/core/src/contract.ts is the oracle).
pub const TRACKER_COLUMNS: [&str; 14] = [
    "date",
    "company",
    "sector",
    "role",
    "role_type",
    "channel",
    "status",
    "contact_person",
    "fit_rating",
    "notes",
    "cv_file",
    "cover_letter_file",
    "source",
    "deadline",
];

/// Normalize a tracker status on read, mirroring TS `normalizeStatus`
/// (packages/core/src/tracker.ts): trim, map the two legacy space aliases
/// case-insensitively, and return anything else trimmed-but-unchanged —
/// except the 9 canonical statuses, which Rust also canonicalizes
/// case-insensitively (documented known diff, see
/// tests/fixtures/parity/tracker_status_cases.json). Legacy spellings are
/// normalized on read and never written to the tracker CSV.
pub fn normalize_tracker_status(raw: &str) -> String {
    let trimmed = raw.trim();
    match trimmed.to_lowercase().as_str() {
        "no response" => "no_response".into(),
        "offer declined" => "offer_declined".into(),
        low @ ("drafted" | "applied" | "interview" | "offer" | "hired" | "rejected"
        | "no_response" | "offer_declined" | "withdrawn") => low.to_string(),
        _ => trimmed.to_string(),
    }
}

/// Convert raw user search terms into safe FTS5 `MATCH` syntax (protecting `C++`, `Next.js`, `-`).
pub fn fts_sanitize_query(raw: &str) -> String {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .filter_map(|tok| {
            if tok == "AND" || tok == "OR" {
                Some(tok.to_string())
            } else {
                let clean = tok.replace('"', "");
                if clean.is_empty() {
                    None
                } else {
                    Some(format!("\"{clean}\""))
                }
            }
        })
        .collect();
    tokens.join(" ")
}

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TrackerEntry {
    pub date: String,
    pub company: String,
    #[serde(default)]
    pub sector: String,
    pub role: String,
    #[serde(default)]
    pub role_type: String,
    #[serde(default)]
    pub channel: String,
    pub status: String,
    #[serde(default)]
    pub contact_person: String,
    #[serde(default)]
    pub fit_rating: String,
    pub notes: String,
    #[serde(default)]
    pub cv_file: String,
    #[serde(default)]
    pub cover_letter_file: String,
    pub url: String,
    #[serde(default)]
    pub deadline: String,
}

/// Embedded SQLite + FTS5 persistence store with transactional updates and lossless JSON/CSV bridges.
pub struct ApplyosStore {
    conn: Connection,
}

/// `(company, role, deadline, url)` row returned by unified deadline queries.
pub type DeadlineRow = (String, String, Option<String>, String);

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
            PRAGMA busy_timeout = 5000;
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
                deadline    TEXT,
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

            CREATE TRIGGER IF NOT EXISTS postings_ad AFTER DELETE ON postings BEGIN
                INSERT INTO postings_fts(postings_fts, rowid, title, company, description)
                VALUES ('delete', old.rowid, old.title, old.company, old.description);
            END;

            CREATE TRIGGER IF NOT EXISTS postings_au AFTER UPDATE ON postings BEGIN
                INSERT INTO postings_fts(postings_fts, rowid, title, company, description)
                VALUES ('delete', old.rowid, old.title, old.company, old.description);
                INSERT INTO postings_fts(rowid, title, company, description)
                VALUES (new.rowid, new.title, new.company, new.description);
            END;

            CREATE TABLE IF NOT EXISTS tracker (
                id                INTEGER PRIMARY KEY AUTOINCREMENT,
                date              TEXT NOT NULL,
                company           TEXT NOT NULL,
                sector            TEXT NOT NULL DEFAULT '',
                role              TEXT NOT NULL,
                role_type         TEXT NOT NULL DEFAULT '',
                channel           TEXT NOT NULL DEFAULT '',
                status            TEXT NOT NULL,
                contact_person    TEXT NOT NULL DEFAULT '',
                fit_rating        TEXT NOT NULL DEFAULT '',
                notes             TEXT NOT NULL DEFAULT '',
                cv_file           TEXT NOT NULL DEFAULT '',
                cover_letter_file TEXT NOT NULL DEFAULT '',
                url               TEXT NOT NULL DEFAULT '',
                deadline          TEXT NOT NULL DEFAULT '',
                UNIQUE(company, role)
            );
            ",
        )?;
        for col in [
            "sector",
            "role_type",
            "channel",
            "contact_person",
            "fit_rating",
            "cv_file",
            "cover_letter_file",
            "deadline",
        ] {
            let _ = self.conn.execute(
                &format!("ALTER TABLE tracker ADD COLUMN {col} TEXT NOT NULL DEFAULT ''"),
                [],
            );
        }
        let _ = self
            .conn
            .execute("ALTER TABLE postings ADD COLUMN deadline TEXT", []);
        Ok(())
    }

    /// Return unified deadline rows from both `tracker` and `postings` tables.
    /// Each tuple is `(company, role, deadline, url)`.
    pub fn list_deadline_rows(&self) -> Result<Vec<DeadlineRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT company, role, NULLIF(TRIM(deadline), ''), url
               FROM tracker
              WHERE TRIM(deadline) != ''
             UNION
             SELECT company, title, NULLIF(TRIM(deadline), ''), url
               FROM postings
              WHERE deadline IS NOT NULL AND TRIM(deadline) != ''",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Set or clear a deadline on an existing posting by `dedupe_key`.
    pub fn set_posting_deadline(&self, dedupe_key: &str, deadline: Option<&str>) -> Result<usize> {
        let n = self.conn.execute(
            "UPDATE postings SET deadline = ?1, updated_at = datetime('now') WHERE dedupe_key = ?2",
            params![deadline, dedupe_key],
        )?;
        Ok(n)
    }

    pub fn upsert_posting(&self, p: &StoredPosting) -> Result<()> {
        self.conn.execute(
            "INSERT INTO postings (dedupe_key, id, title, company, location, posted_date, url, portal, description, rank_score, verdict)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(dedupe_key) DO UPDATE SET
               title = excluded.title,
               location = COALESCE(excluded.location, postings.location),
               posted_date = COALESCE(excluded.posted_date, postings.posted_date),
               url = excluded.url,
               description = CASE WHEN length(excluded.description) > length(postings.description) THEN excluded.description ELSE postings.description END,
               rank_score = CASE
                 WHEN excluded.rank_score IS NOT NULL THEN excluded.rank_score
                 WHEN length(excluded.description) > length(postings.description) THEN NULL
                 ELSE postings.rank_score
               END,
               verdict = CASE
                 WHEN excluded.verdict IS NOT NULL THEN excluded.verdict
                 WHEN length(excluded.description) > length(postings.description) THEN NULL
                 ELSE postings.verdict
               END,
               updated_at = datetime('now')",
            params![
                p.dedupe_key, p.id, p.title, p.company, p.location, p.posted_date, p.url, p.portal,
                p.description, p.rank_score, p.verdict
            ],
        )?;
        Ok(())
    }

    /// Execute bulk posting upserts in a single SQLite transaction.
    pub fn upsert_postings_batch(&mut self, postings: &[StoredPosting]) -> Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO postings (dedupe_key, id, title, company, location, posted_date, url, portal, description, rank_score, verdict)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(dedupe_key) DO UPDATE SET
                   title = excluded.title,
                   location = COALESCE(excluded.location, postings.location),
                   posted_date = COALESCE(excluded.posted_date, postings.posted_date),
                   url = excluded.url,
                   description = CASE WHEN length(excluded.description) > length(postings.description) THEN excluded.description ELSE postings.description END,
                   rank_score = CASE
                     WHEN excluded.rank_score IS NOT NULL THEN excluded.rank_score
                     WHEN length(excluded.description) > length(postings.description) THEN NULL
                     ELSE postings.rank_score
                   END,
                   verdict = CASE
                     WHEN excluded.verdict IS NOT NULL THEN excluded.verdict
                     WHEN length(excluded.description) > length(postings.description) THEN NULL
                     ELSE postings.verdict
                   END,
                   updated_at = datetime('now')",
            )?;
            for p in postings {
                stmt.execute(params![
                    p.dedupe_key, p.id, p.title, p.company, p.location, p.posted_date, p.url, p.portal,
                    p.description, p.rank_score, p.verdict
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn count_postings(&self) -> Result<usize> {
        let c: i64 = self.conn.query_row("SELECT COUNT(*) FROM postings", [], |r| r.get(0))?;
        Ok(c.max(0) as usize)
    }

    /// Safe full-text query powered by SQLite FTS5 (`C++`, `Next.js`, and symbols never crash syntax).
    pub fn search_fts(&self, query: &str, limit: usize) -> Result<Vec<StoredPosting>> {
        let safe = fts_sanitize_query(query);
        if safe.is_empty() {
            return self.list_postings(limit);
        }
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.dedupe_key, p.title, p.company, p.location, p.posted_date, p.url, p.portal, p.description, p.rank_score, p.verdict
             FROM postings_fts f
             JOIN postings p ON p.rowid = f.rowid
             WHERE postings_fts MATCH ?1
             ORDER BY COALESCE(p.rank_score, 0.0) DESC, bm25(postings_fts)
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![safe, limit as i64], Self::row_to_posting)?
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
        let norm_status = normalize_tracker_status(&e.status);
        self.conn.execute(
            "INSERT INTO tracker (date, company, sector, role, role_type, channel, status, contact_person, fit_rating, notes, cv_file, cover_letter_file, url, deadline)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
             ON CONFLICT(company, role) DO UPDATE SET
               date = excluded.date,
               sector = CASE WHEN excluded.sector != '' THEN excluded.sector ELSE tracker.sector END,
               role_type = CASE WHEN excluded.role_type != '' THEN excluded.role_type ELSE tracker.role_type END,
               channel = CASE WHEN excluded.channel != '' THEN excluded.channel ELSE tracker.channel END,
               status = excluded.status,
               contact_person = CASE WHEN excluded.contact_person != '' THEN excluded.contact_person ELSE tracker.contact_person END,
               fit_rating = CASE WHEN excluded.fit_rating != '' THEN excluded.fit_rating ELSE tracker.fit_rating END,
               notes = excluded.notes,
               cv_file = CASE WHEN excluded.cv_file != '' THEN excluded.cv_file ELSE tracker.cv_file END,
               cover_letter_file = CASE WHEN excluded.cover_letter_file != '' THEN excluded.cover_letter_file ELSE tracker.cover_letter_file END,
               url = CASE WHEN excluded.url != '' THEN excluded.url ELSE tracker.url END,
               deadline = CASE WHEN excluded.deadline != '' THEN excluded.deadline ELSE tracker.deadline END",
            params![
                e.date, e.company, e.sector, e.role, e.role_type, e.channel, norm_status,
                e.contact_person, e.fit_rating, e.notes, e.cv_file, e.cover_letter_file,
                e.url, e.deadline
            ],
        )?;
        Ok(())
    }

    pub fn list_tracker(&self, status_filter: Option<&str>) -> Result<Vec<TrackerEntry>> {
        let sql = if status_filter.is_some() {
            "SELECT date, company, sector, role, role_type, channel, status, contact_person, fit_rating, notes, cv_file, cover_letter_file, url, deadline FROM tracker WHERE status = ?1 ORDER BY date DESC"
        } else {
            "SELECT date, company, sector, role, role_type, channel, status, contact_person, fit_rating, notes, cv_file, cover_letter_file, url, deadline FROM tracker ORDER BY date DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            Ok(TrackerEntry {
                date: r.get(0)?,
                company: r.get(1)?,
                sector: r.get(2)?,
                role: r.get(3)?,
                role_type: r.get(4)?,
                channel: r.get(5)?,
                status: r.get(6)?,
                contact_person: r.get(7)?,
                fit_rating: r.get(8)?,
                notes: r.get(9)?,
                cv_file: r.get(10)?,
                cover_letter_file: r.get(11)?,
                url: r.get(12)?,
                deadline: r.get(13)?,
            })
        };
        let rows = if let Some(s) = status_filter {
            stmt.query_map(params![normalize_tracker_status(s)], mapper)?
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
        // Mirror TS migrate(): a future schema version is refused loudly,
        // never silently imported by an older build.
        if let Some(v) = root.get("schemaVersion").and_then(Value::as_i64) {
            if v > 1 {
                anyhow::bail!(
                    "the seen store is version {v}, but this build only understands version 1. \
                     A newer ApplyOS wrote it - update before reading."
                );
            }
        }
        // TS readSeenStore accepts both the {seen:{...}} wrapper and a bare
        // entry map. Non-object entries are reported by key (TS wording),
        // not defaulted into fake postings.
        let Some(seen_map) = root
            .get("seen")
            .and_then(Value::as_object)
            .or_else(|| root.as_object())
        else {
            return Ok(0);
        };
        let malformed: Vec<&String> = seen_map
            .iter()
            .filter(|(_, entry)| !entry.is_object())
            .map(|(k, _)| k)
            .collect();
        if !malformed.is_empty() {
            let shown: Vec<String> = malformed.iter().take(5).map(|k| format!("{k:?}")).collect();
            let more = if malformed.len() > 5 {
                format!(" (+{} more)", malformed.len() - 5)
            } else {
                String::new()
            };
            anyhow::bail!(
                "the seen store has {} {} that {} not an object: {}{}. \
                 Each key must map to a job-entry object.",
                malformed.len(),
                if malformed.len() == 1 { "entry" } else { "entries" },
                if malformed.len() == 1 { "is" } else { "are" },
                shown.join(", "),
                more,
            );
        }
        let mut imported = 0;
        for (key, entry) in seen_map {
            let title = entry.get("title").and_then(Value::as_str).unwrap_or("Untitled").to_string();
            let company = entry.get("company").and_then(Value::as_str).unwrap_or("Unknown").to_string();
            let url = entry.get("url").and_then(Value::as_str).unwrap_or(key).to_string();
            let portal = entry.get("portal").and_then(Value::as_str).unwrap_or("unknown").to_string();
            // TS normaliseLegacyLocation: a PASS/FAIL/FLAG verdict stored in
            // `location` is not a place — never import it as one. (The
            // verdict itself has no SQLite column; known diff, see fixture.)
            let location = entry
                .get("location")
                .and_then(Value::as_str)
                .filter(|loc| !matches!(*loc, "PASS" | "FAIL" | "FLAG"))
                .map(ToString::to_string);
            let posted_date = entry.get("posted_date").and_then(Value::as_str).map(ToString::to_string);
            let description = entry.get("description").and_then(Value::as_str).unwrap_or("").to_string();
            let rank_score = entry.get("rank_score").and_then(Value::as_f64);
            let verdict = entry
                .get("rank_verdict")
                .or_else(|| entry.get("verdict"))
                .and_then(Value::as_str)
                .map(ToString::to_string);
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

    /// Import canonical 14-column `workspace/job_search_tracker.csv` rows into SQLite (RFC-4180 multi-line safe).
    pub fn import_tracker_csv(&self, path: &Path) -> Result<usize> {
        if !path.exists() {
            return Ok(0);
        }
        let raw = std::fs::read_to_string(path)?;
        let records = split_csv_records(&raw);
        let Some(headers_raw) = records.first() else {
            return Ok(0);
        };
        let headers: Vec<String> = headers_raw.iter().map(|s| s.trim().to_string()).collect();
        // Mirror TS readTracker: the header must be the 14 canonical
        // columns in order — a renamed/reordered header is refused loudly
        // instead of silently importing nothing.
        if headers.iter().map(String::as_str).collect::<Vec<_>>() != TRACKER_COLUMNS.to_vec() {
            anyhow::bail!("tracker invalid: header must have the 14 canonical columns in order");
        }
        let idx = |name: &str| headers.iter().position(|h| h == name);
        let (Some(i_company), Some(i_role), Some(i_status)) = (idx("company"), idx("role"), idx("status")) else {
            return Ok(0);
        };
        let get = |cols: &[String], name: &str| -> String {
            idx(name)
                .and_then(|k| cols.get(k))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };

        let mut count = 0;
        for cols in records.iter().skip(1) {
            if cols.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            let company = cols.get(i_company).map(|s| s.trim().to_string()).unwrap_or_default();
            let role = cols.get(i_role).map(|s| s.trim().to_string()).unwrap_or_default();
            if company.is_empty() || role.is_empty() {
                continue;
            }
            let status_raw = cols.get(i_status).map(String::as_str).unwrap_or("drafted");
            self.upsert_tracker(&TrackerEntry {
                date: get(cols, "date"),
                company,
                sector: get(cols, "sector"),
                role,
                role_type: get(cols, "role_type"),
                channel: get(cols, "channel"),
                status: normalize_tracker_status(status_raw),
                contact_person: get(cols, "contact_person"),
                fit_rating: get(cols, "fit_rating"),
                notes: get(cols, "notes"),
                cv_file: get(cols, "cv_file"),
                cover_letter_file: get(cols, "cover_letter_file"),
                url: get(cols, "source"),
                deadline: get(cols, "deadline"),
            })?;
            count += 1;
        }
        Ok(count)
    }

    /// Deterministically export stored postings into schemaVersion-1 `seen_jobs.json`
    /// format using sorted keys and crash-safe `atomic_write`.
    /// This bridges authoritative SQLite WAL/FTS5 storage with git-diffable JSON snapshots.
    pub fn export_seen_json(&self, path: &Path) -> Result<usize> {
        let mut stmt = self.conn.prepare(
            "SELECT dedupe_key, id, title, company, location, posted_date, url, portal, description, rank_score, verdict, deadline
             FROM postings ORDER BY dedupe_key ASC",
        )?;
        let mut seen = serde_json::Map::new();
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, Option<f64>>(9)?,
                r.get::<_, Option<String>>(10)?,
                r.get::<_, Option<String>>(11)?,
            ))
        })?;
        let mut count = 0usize;
        for row in rows {
            let (dedupe_key, id, title, company, location, posted_date, url, portal, description, rank_score, verdict, deadline) = row?;
            let mut obj = serde_json::Map::new();
            obj.insert("id".into(), Value::String(id));
            obj.insert("title".into(), Value::String(title));
            obj.insert("company".into(), Value::String(company));
            obj.insert("location".into(), location.map_or(Value::Null, Value::String));
            obj.insert("posted_date".into(), posted_date.map_or(Value::Null, Value::String));
            obj.insert("url".into(), Value::String(url));
            obj.insert("portal".into(), Value::String(portal));
            obj.insert("description".into(), Value::String(description));
            obj.insert(
                "rank_score".into(),
                rank_score
                    .and_then(serde_json::Number::from_f64)
                    .map_or(Value::Null, Value::Number),
            );
            obj.insert("rank_verdict".into(), verdict.map_or(Value::Null, Value::String));
            obj.insert("deadline".into(), deadline.map_or(Value::Null, Value::String));
            seen.insert(dedupe_key, Value::Object(obj));
            count += 1;
        }
        let mut root = serde_json::Map::new();
        root.insert("schemaVersion".into(), Value::Number(1.into()));
        root.insert("seen".into(), Value::Object(seen));
        let rendered = serde_json::to_string_pretty(&Value::Object(root))?;
        atomic_write(path, rendered.as_bytes())?;
        Ok(count)
    }

    /// Export tracker rows into canonical 14-column CSV with formula-injection neutralization & atomic write.
    pub fn export_tracker_csv(&self, path: &Path) -> Result<usize> {
        let rows = self.list_tracker(None)?;
        let mut out = format!("{}\n", TRACKER_COLUMNS.join(","));
        for r in &rows {
            let line = [
                sanitize_csv_cell(&r.date),
                sanitize_csv_cell(&r.company),
                sanitize_csv_cell(&r.sector),
                sanitize_csv_cell(&r.role),
                sanitize_csv_cell(&r.role_type),
                sanitize_csv_cell(&r.channel),
                sanitize_csv_cell(&r.status),
                sanitize_csv_cell(&r.contact_person),
                sanitize_csv_cell(&r.fit_rating),
                sanitize_csv_cell(&r.notes),
                sanitize_csv_cell(&r.cv_file),
                sanitize_csv_cell(&r.cover_letter_file),
                sanitize_csv_cell(&r.url),
                sanitize_csv_cell(&r.deadline),
            ]
            .join(",");
            out.push_str(&line);
            out.push('\n');
        }
        atomic_write(path, out.as_bytes())?;
        Ok(rows.len())
    }
}

/// Full RFC-4180 multi-line CSV parser preserving embedded newlines inside quoted notes.
pub fn split_csv_records(raw: &str) -> Vec<Vec<String>> {
    let mut records = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = raw.chars().peekable();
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
            row.push(std::mem::take(&mut field));
        } else if ch == '\r' || ch == '\n' {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            if row.len() > 1 || !row[0].is_empty() {
                records.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            field.push(ch);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        records.push(row);
    }
    records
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
             2026-12-01,Acme,SaaS,\"Backend, Core\",job,board,no response,Alice,85,\"Good\nmulti-line match\",cv.pdf,,https://acme.example/1,2026-12-20\n",
        )
        .unwrap();
        assert_eq!(store.import_tracker_csv(&csv_path).unwrap(), 1);
        let rows = store.list_tracker(Some("no_response")).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].role, "Backend, Core");
        assert_eq!(rows[0].sector, "SaaS");
        assert_eq!(rows[0].cv_file, "cv.pdf");
        assert_eq!(rows[0].deadline, "2026-12-20");

        // FTS5 symbol queries (`C++`, `Next.js`) never fail with FTS syntax errors.
        assert_eq!(store.search_fts("C++", 10).unwrap().len(), 0);
        assert_eq!(store.search_fts("Next.js", 10).unwrap().len(), 0);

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

        // Formula neutralization + all-14-column CSV export round-trip.
        store
            .upsert_tracker(&TrackerEntry {
                date: "2026-12-06".into(),
                company: "=SUM(1,2)".into(),
                role: "Security Role".into(),
                status: "saved".into(),
                notes: "+cmd|'/C calc'".into(),
                url: "https://example.com/1".into(),
                ..Default::default()
            })
            .unwrap();
        let exported_csv = dir.join("exported.csv");
        assert_eq!(store.export_tracker_csv(&exported_csv).unwrap(), 2);
        let raw_exp = std::fs::read_to_string(&exported_csv).unwrap();
        assert!(raw_exp.contains("\"'=SUM(1,2)\""));
        assert!(raw_exp.contains("'+cmd|'/C calc'"));
        assert!(raw_exp.contains("cv.pdf"));
        assert!(raw_exp.contains("2026-12-20"));

        // Unified deadlines query spans both tracker and postings tables.
        assert_eq!(
            store
                .set_posting_deadline("https://acme.example/jobs/1", Some("2026-12-25"))
                .unwrap(),
            1
        );
        let dls = store.list_deadline_rows().unwrap();
        assert!(dls.iter().any(|r| r.2.as_deref() == Some("2026-12-20")));
        assert!(dls.iter().any(|r| r.2.as_deref() == Some("2026-12-25")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_seen_json_round_trips_deterministically() {
        let dir = std::env::temp_dir().join(format!("applyos-rs-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let store = ApplyosStore::open_in_memory().unwrap();
        for (k, company, score) in [
            ("https://z.example/2", "Zeta", 65.0),
            ("https://a.example/1", "Alpha", 90.0),
        ] {
            store
                .upsert_posting(&StoredPosting {
                    id: k.into(),
                    dedupe_key: k.into(),
                    title: "Engineer".into(),
                    company: company.into(),
                    location: Some("Remote".into()),
                    posted_date: Some("2026-12-20".into()),
                    url: k.into(),
                    portal: "greenhouse".into(),
                    description: "Build reliable systems.".into(),
                    rank_score: Some(score),
                    verdict: Some("Strong Fit".into()),
                })
                .unwrap();
        }
        let exp1 = dir.join("seen1.json");
        let exp2 = dir.join("seen2.json");
        assert_eq!(store.export_seen_json(&exp1).unwrap(), 2);
        assert_eq!(store.export_seen_json(&exp2).unwrap(), 2);
        let b1 = std::fs::read(&exp1).unwrap();
        let b2 = std::fs::read(&exp2).unwrap();
        assert_eq!(b1, b2, "repeated exports must be byte-identical");

        let reloaded = ApplyosStore::open_in_memory().unwrap();
        assert_eq!(reloaded.import_seen_json(&exp1).unwrap(), 2);
        assert_eq!(reloaded.count_postings().unwrap(), 2);
        let alpha = reloaded.find_posting_by_url("https://a.example/1").unwrap().unwrap();
        assert_eq!(alpha.company, "Alpha");
        assert_eq!(alpha.rank_score, Some(90.0));
        assert_eq!(alpha.verdict.as_deref(), Some("Strong Fit"));
        let exported_json: Value = serde_json::from_slice(&b1).unwrap();
        assert_eq!(
            exported_json["seen"]["https://a.example/1"]["rank_verdict"].as_str(),
            Some("Strong Fit"),
            "export_seen_json must use canonical rank_verdict from framework/seen_store.schema.json"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wal_concurrent_writes_lose_zero_records() {
        let dir = std::env::temp_dir().join(format!("applyos-rs-wal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("applyos.db");

        // Ensure schema is initialized before spawning writers.
        let _init = ApplyosStore::open(&db_path).unwrap();
        let mut handles = Vec::new();
        for i in 0..10 {
            let path = db_path.clone();
            handles.push(std::thread::spawn(move || {
                let s = ApplyosStore::open(&path).unwrap();
                let url = format!("https://concurrent.example/jobs/{i}");
                s.upsert_posting(&StoredPosting {
                    id: format!("job-{i}"),
                    dedupe_key: url.clone(),
                    title: format!("Role {i}"),
                    company: format!("Co-{i}"),
                    location: Some("Remote".into()),
                    posted_date: Some("2026-12-26".into()),
                    url,
                    portal: "lever".into(),
                    description: "Concurrent WAL test posting.".into(),
                    rank_score: Some(75.0),
                    verdict: Some("Strong Fit".into()),
                })
                .unwrap();
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let check = ApplyosStore::open(&db_path).unwrap();
        assert_eq!(check.count_postings().unwrap(), 10, "zero writes may be lost under 10 concurrent workers");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
