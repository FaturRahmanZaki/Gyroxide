//! SQLite storage for Gyroxide. The database file is the only store for
//! proxies and dashboard settings — there is no `proxies.txt` and no
//! `settings.json` any more.
//!
//! Schema:
//! - `proxies`: one row per proxy. `raw` keeps the line exactly as the user
//!   wrote it (so the dashboard edit/delete still work on that text),
//!   `url` is the normalized URL used for matching. The health state
//!   (`is_alive`, `fail_count`, `health_fail_streak`) is persisted too.
//! - `settings`: key/value pairs, e.g. `rotation_mode`.

use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::Path;

use crate::proxy_manager::ProxyEntry;

/// One stored proxy row, as read back from the database.
#[derive(Debug, Clone)]
pub struct StoredProxy {
    pub raw: String,
    pub entry: ProxyEntry,
}

pub struct Db {
    conn: Connection,
}

impl Db {
    /// Open (and create if needed) the database at `path`, creating the
    /// schema when it is missing.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create directory '{}'", parent.display()))?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("cannot open database '{}'", path.display()))?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .context("cannot enable WAL mode")?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .context("cannot set synchronous mode")?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS proxies (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                raw TEXT NOT NULL,
                url TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                is_alive INTEGER NOT NULL DEFAULT 1,
                fail_count INTEGER NOT NULL DEFAULT 0,
                health_fail_streak INTEGER NOT NULL DEFAULT 0
             );
             CREATE INDEX IF NOT EXISTS idx_proxies_host_port ON proxies(host, port);
             CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
             );",
        )
        .context("cannot create database schema")?;
        Ok(Self { conn })
    }

    /// Open an in-memory database (used by tests).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().context("cannot open in-memory database")?;
        conn.execute_batch(
            "CREATE TABLE proxies (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                raw TEXT NOT NULL,
                url TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                is_alive INTEGER NOT NULL DEFAULT 1,
                fail_count INTEGER NOT NULL DEFAULT 0,
                health_fail_streak INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
             );",
        )
        .context("cannot create database schema")?;
        Ok(Self { conn })
    }

    pub fn proxy_count(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM proxies", [], |r| r.get(0))
            .context("cannot count proxies")
    }

    /// All proxies in insertion order.
    pub fn load_proxies(&self) -> Result<Vec<StoredProxy>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT raw, is_alive, fail_count, health_fail_streak FROM proxies ORDER BY id",
            )
            .context("cannot prepare proxy query")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)? != 0,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .context("cannot read proxies")?;

        let mut out = Vec::new();
        for row in rows {
            let (raw, is_alive, fail_count, streak) = row.context("cannot read proxy row")?;
            let Some(mut entry) = ProxyEntry::parse(&raw) else {
                continue;
            };
            entry.raw = raw.clone();
            entry.is_alive = is_alive;
            entry.fail_count = fail_count.max(0) as u32;
            entry.health_fail_streak = streak.max(0) as u32;
            out.push(StoredProxy { raw, entry });
        }
        Ok(out)
    }

    /// Replace the whole proxy list with `items` (raw line + parsed entry).
    pub fn replace_proxies(&mut self, items: &[(String, ProxyEntry)]) -> Result<()> {
        let tx = self.conn.transaction().context("cannot start transaction")?;
        tx.execute("DELETE FROM proxies", []).context("cannot clear proxies")?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO proxies (raw, url, host, port, is_alive, fail_count, health_fail_streak) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )
                .context("cannot prepare proxy insert")?;
            for (raw, e) in items {
                stmt.execute(params![
                    raw,
                    e.url,
                    e.host,
                    e.port as i64,
                    e.is_alive as i64,
                    e.fail_count as i64,
                    e.health_fail_streak as i64,
                ])
                .context("cannot insert proxy")?;
            }
        }
        tx.commit().context("cannot commit proxy replace")?;
        Ok(())
    }

    /// Append proxies whose host:port is not already stored. Returns how many
    /// were inserted.
    pub fn insert_new_proxies(&mut self, items: &[(String, ProxyEntry)]) -> Result<usize> {
        let tx = self.conn.transaction().context("cannot start transaction")?;
        let mut added = 0usize;
        {
            let mut exists = tx
                .prepare("SELECT EXISTS(SELECT 1 FROM proxies WHERE host = ?1 AND port = ?2)")
                .context("cannot prepare proxy lookup")?;
            let mut insert = tx
                .prepare(
                    "INSERT INTO proxies (raw, url, host, port, is_alive, fail_count, health_fail_streak) \
                     VALUES (?1, ?2, ?3, ?4, 1, 0, 0)",
                )
                .context("cannot prepare proxy insert")?;
            for (raw, e) in items {
                let present: bool = exists
                    .query_row(params![e.host, e.port as i64], |r| r.get(0))
                    .context("cannot look up proxy")?;
                if !present {
                    insert
                        .execute(params![raw, e.url, e.host, e.port as i64])
                        .context("cannot insert proxy")?;
                    added += 1;
                }
            }
        }
        tx.commit().context("cannot commit proxy insert")?;
        Ok(added)
    }

    /// Update the health state of one proxy, matched by its normalized URL.
    pub fn update_health(
        &self,
        url: &str,
        is_alive: bool,
        fail_count: u32,
        health_fail_streak: u32,
    ) -> Result<()> {
        self.conn
            .execute(
                "UPDATE proxies SET is_alive = ?1, fail_count = ?2, health_fail_streak = ?3 \
                 WHERE url = ?4",
                params![is_alive as i64, fail_count as i64, health_fail_streak as i64, url],
            )
            .context("cannot update proxy health")?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")
            .context("cannot prepare settings query")?;
        let mut rows = stmt.query(params![key]).context("cannot read setting")?;
        match rows.next().context("cannot read setting row")? {
            Some(row) => Ok(Some(row.get(0).context("cannot read setting value")?)),
            None => Ok(None),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) \
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .context("cannot save setting")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(raw: &str) -> ProxyEntry {
        ProxyEntry::parse(raw).expect("valid test proxy")
    }

    #[test]
    fn round_trips_proxies_and_settings() {
        let mut db = Db::open_in_memory().unwrap();
        db.replace_proxies(&[
            ("1.2.3.4:8080".into(), entry("1.2.3.4:8080")),
            (
                "socks5://u:p@5.6.7.8:1080".into(),
                entry("socks5://u:p@5.6.7.8:1080"),
            ),
        ])
        .unwrap();

        let stored = db.load_proxies().unwrap();
        assert_eq!(stored.len(), 2);
        assert_eq!(stored[0].raw, "1.2.3.4:8080");
        assert_eq!(stored[1].entry.host, "5.6.7.8");

        db.update_health(&entry("1.2.3.4:8080").url, false, 3, 1).unwrap();
        let stored = db.load_proxies().unwrap();
        assert!(!stored[0].entry.is_alive);
        assert_eq!(stored[0].entry.fail_count, 3);

        let added = db
            .insert_new_proxies(&[
                ("1.2.3.4:8080".into(), entry("1.2.3.4:8080")),
                ("9.9.9.9:3128".into(), entry("9.9.9.9:3128")),
            ])
            .unwrap();
        assert_eq!(added, 1);
        assert_eq!(db.proxy_count().unwrap(), 3);

        db.set_setting("rotation_mode", "fallback").unwrap();
        assert_eq!(db.get_setting("rotation_mode").unwrap().as_deref(), Some("fallback"));
    }
}
