use anyhow::Result;
use lllv_core::Lllv;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    pub workflow: Option<String>,
    pub flow: Option<String>,
    pub user: Option<String>,
    pub tags_any: Option<Vec<String>>,
    pub since: Option<String>,
    pub until: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

pub trait LllvStore {
    fn insert(&mut self, doc: &Lllv) -> Result<()>;
    fn get_by_id(&self, vector_id: &str) -> Result<Option<Lllv>>;
    fn get_by_content_hash(&self, content_hash: &str) -> Result<Option<Lllv>>;
    fn list(&self, filter: ListFilter) -> Result<Vec<Lllv>>;
    fn count(&self) -> Result<u64>;
    fn gc_dedup_by_content_hash(&mut self) -> Result<u64>;
}

pub struct SqliteStore {
    conn: Connection,
}

impl SqliteStore {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;

            CREATE TABLE IF NOT EXISTS lllv (
              vector_id     TEXT PRIMARY KEY,
              content_hash  TEXT NOT NULL,
              doc_json      TEXT NOT NULL,
              ts            TEXT,
              workflow      TEXT,
              flow          TEXT,
              user          TEXT,
              tags_json     TEXT
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_lllv_content_hash ON lllv(content_hash);
            CREATE INDEX IF NOT EXISTS idx_lllv_ts   ON lllv(ts DESC);
            CREATE INDEX IF NOT EXISTS idx_lllv_wf   ON lllv(workflow);
            CREATE INDEX IF NOT EXISTS idx_lllv_flow ON lllv(flow);
            CREATE INDEX IF NOT EXISTS idx_lllv_user ON lllv(user);
            "#,
        )?;
        Ok(Self { conn })
    }

    pub fn prune_older_than_days(&mut self, days: i64) -> Result<u64> {
        let sql = r#"
          DELETE FROM lllv
          WHERE ts < datetime('now', ?1)
        "#;
        let before = self.count()?;
        self.conn.execute(sql, [format!("-{} days", days)])?;
        Ok(before.saturating_sub(self.count()?))
    }

    pub fn prune_keep_latest_per_hash(&mut self, keep: usize) -> Result<u64> {
        let sql = format!(r#"
          WITH ranked AS (
            SELECT rowid AS rid, content_hash, ts,
              ROW_NUMBER() OVER(PARTITION BY content_hash ORDER BY ts DESC, rid DESC) rn
            FROM lllv
          )
          DELETE FROM lllv WHERE rowid IN (SELECT rid FROM ranked WHERE rn > {});
        "#, keep);
        let before = self.count()?;
        self.conn.execute_batch(&sql)?;
        Ok(before.saturating_sub(self.count()?))
    }
}

impl LllvStore for SqliteStore {
    fn insert(&mut self, doc: &Lllv) -> Result<()> {
        if self.get_by_content_hash(&doc.content_hash)?.is_some() {
            return Ok(());
        }
        let js = serde_json::to_string(doc)?;
        let ts = Some(doc.origin.timestamp.as_str());
        let wf = doc.metadata.workflow.as_deref();
        let fl = doc.metadata.flow.as_deref();
        let user = doc.origin.user.as_deref();
        let tags_json = serde_json::to_string(&doc.metadata.tags).unwrap_or_else(|_| "null".into());
        self.conn.execute(
            "INSERT INTO lllv(vector_id, content_hash, doc_json, ts, workflow, flow, user, tags_json)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![doc.vector_id, doc.content_hash, js, ts, wf, fl, user, tags_json],
        )?;
        Ok(())
    }

    fn get_by_id(&self, vector_id: &str) -> Result<Option<Lllv>> {
        let row: Option<String> = self.conn.query_row(
            "SELECT doc_json FROM lllv WHERE vector_id = ?1",
            params![vector_id],
            |r| r.get(0),
        ).optional()?;
        row.map(|s| serde_json::from_str(&s)).transpose()
    }

    fn get_by_content_hash(&self, content_hash: &str) -> Result<Option<Lllv>> {
        let row: Option<String> = self.conn.query_row(
            "SELECT doc_json FROM lllv WHERE content_hash = ?1",
            params![content_hash],
            |r| r.get(0),
        ).optional()?;
        row.map(|s| serde_json::from_str(&s)).transpose()
    }

    fn list(&self, filter: ListFilter) -> Result<Vec<Lllv>> {
        let mut sql = String::from("SELECT doc_json FROM lllv WHERE 1=1");
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![];

        if let Some(wf) = &filter.workflow { 
            sql.push_str(" AND workflow = ?{}?"); 
            params.push(Box::new(wf.clone())); 
        }
        if let Some(fl) = &filter.flow { 
            sql.push_str(" AND flow = ?{}?"); 
            params.push(Box::new(fl.clone())); 
        }
        if let Some(u)  = &filter.user { 
            sql.push_str(" AND user = ?{}?"); 
            params.push(Box::new(u.clone())); 
        }
        if let Some(s)  = &filter.since { 
            sql.push_str(" AND ts >= ?{}?"); 
            params.push(Box::new(s.clone())); 
        }
        if let Some(u)  = &filter.until { 
            sql.push_str(" AND ts < ?{}?"); 
            params.push(Box::new(u.clone())); 
        }

        sql.push_str(" ORDER BY ts DESC LIMIT ? OFFSET ?");
        params.push(Box::new(filter.limit as i64));
        params.push(Box::new(filter.offset as i64));

        // Fix the placeholder numbers
        let mut i = 1;
        let formatted_sql = sql.replace("{}", &|_| { let n = i; i += 1; n.to_string() });

        let mut stmt = self.conn.prepare(&formatted_sql)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())))?;
        
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let js: String = row.get(0)?;
            let doc: Lllv = serde_json::from_str(&js)?;
            if let Some(need_tags) = &filter.tags_any {
                if !need_tags.is_empty() {
                    let has_tags = doc.metadata.tags.as_ref().map_or(false, |doc_tags| {
                        need_tags.iter().any(|needed| doc_tags.contains(needed))
                    });
                    if !has_tags { continue; }
                }
            }
            out.push(doc);
        }
        Ok(out)
    }

    fn count(&self) -> Result<u64> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM lllv", [], |r| r.get(0))?)
    }

    fn gc_dedup_by_content_hash(&mut self) -> Result<u64> {
        let sql = r#"
          WITH ranked AS (
            SELECT
              rowid as rid, content_hash, ts,
              ROW_NUMBER() OVER(PARTITION BY content_hash ORDER BY ts DESC, rid DESC) as rn
            FROM lllv
          )
          DELETE FROM lllv WHERE rowid IN (
            SELECT rid FROM ranked WHERE rn > 1
          );
        "#;
        let before = self.count()?;
        self.conn.execute_batch(sql)?;
        let after = self.count()?;
        Ok(before.saturating_sub(after))
    }
}
