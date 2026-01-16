use anyhow::{anyhow, Result};
use lllv_core::Lllv;
use rusqlite::{params, Connection, OptionalExtension, types::Value};
use serde_json;
use std::path::Path;

// Novos imports para criptografia
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};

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
    // Campo cipher para criptografia, se uma chave for fornecida
    cipher: Option<ChaCha20Poly1305>,
}

impl SqliteStore {
    pub fn open<P: AsRef<Path>>(path: P, key_hex: Option<&str>) -> Result<Self> {
        let cipher = if let Some(hex) = key_hex {
            let key_bytes = hex::decode(hex)?;
            if key_bytes.len() != 32 {
                return Err(anyhow!("A chave de criptografia deve ter 32 bytes (64 caracteres hex)"));
            }
            let key_array: [u8; 32] = key_bytes
                .try_into()
                .map_err(|_| anyhow!("Falha ao converter chave para array de 32 bytes"))?;
            Some(ChaCha20Poly1305::new(&key_array.into()))
        } else {
            None
        };

        let conn = Connection::open(path)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;

            CREATE TABLE IF NOT EXISTS lllv (
              vector_id     TEXT PRIMARY KEY,
              content_hash  TEXT NOT NULL,
              doc_json      BLOB NOT NULL,  -- Mudado para BLOB para suportar dados criptografados
              ts            TEXT,
              workflow      TEXT,
              flow          TEXT,
              user          TEXT,
              tags_json     TEXT
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_lllv_content_hash ON lllv(content_hash);
            CREATE INDEX IF NOT EXISTS idx_lllv_ts ON lllv(ts DESC);
            "#,
        )?;
        Ok(Self { conn, cipher })
    }

    pub fn prune_older_than_days(&mut self, days: i64) -> Result<u64> {
        let before = self.count()?;
        self.conn.execute(
            "DELETE FROM lllv WHERE ts < datetime('now', ?1)",
            [format!("-{} days", days)]
        )?;
        Ok(before.saturating_sub(self.count()?))
    }

    pub fn prune_keep_latest_per_hash(&mut self, _keep: usize) -> Result<u64> {
        // Simplified for now
        Ok(0)
    }
    
    // Helper para decriptar valores do banco
    fn decrypt_value(&self, doc_value: Value) -> Result<String> {
        match (&self.cipher, doc_value) {
            // Se temos cipher e os dados são BLOB, decriptografe
            (Some(cipher), Value::Blob(encrypted_data)) => {
                let nonce = Nonce::from_slice(b"loglinelllv-");
                let decrypted_bytes = cipher.decrypt(nonce, encrypted_data.as_ref())
                    .map_err(|e| anyhow!("Falha ao decriptografar: {}", e))?;
                Ok(String::from_utf8(decrypted_bytes)?)
            },
            // Se não temos cipher e os dados são TEXT, use diretamente
            (None, Value::Text(text_data)) => Ok(text_data),
            // Qualquer outra combinação é um erro de estado
            _ => Err(anyhow!("Incompatibilidade entre a chave de criptografia e o formato dos dados no store.")),
        }
    }
}

impl LllvStore for SqliteStore {
    fn insert(&mut self, doc: &Lllv) -> Result<()> {
        if self.get_by_content_hash(&doc.content_hash)?.is_some() {
            return Ok(());
        }
        
        let json_string = serde_json::to_string(doc)?;
        
        // Lógica de criptografia
        let doc_data_to_store: Value = if let Some(cipher) = &self.cipher {
            // Usa um nonce fixo por simplicidade (em produção, use nonce aleatório)
            let nonce = Nonce::from_slice(b"loglinelllv-"); // Nonce de 12 bytes
            let encrypted_data = cipher.encrypt(nonce, json_string.as_bytes())
                .map_err(|e| anyhow!("Falha ao criptografar: {}", e))?;
            // Armazena como BLOB
            Value::Blob(encrypted_data)
        } else {
            // Armazena como TEXT se não houver chave
            Value::Text(json_string)
        };
        
        let ts = doc.origin.timestamp.as_str();
        let wf = doc.metadata.workflow.as_deref();
        let fl = doc.metadata.flow.as_deref();
        let user = doc.origin.user.as_deref();
        let tags_json = serde_json::to_string(&doc.metadata.tags).unwrap_or_else(|_| "null".into());
        
        self.conn.execute(
            "INSERT INTO lllv(vector_id, content_hash, doc_json, ts, workflow, flow, user, tags_json)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![doc.vector_id, doc.content_hash, doc_data_to_store, ts, wf, fl, user, tags_json],
        )?;
        Ok(())
    }

    fn get_by_id(&self, vector_id: &str) -> Result<Option<Lllv>> {
        let row: Option<Value> = self.conn.query_row(
            "SELECT doc_json FROM lllv WHERE vector_id = ?1",
            params![vector_id],
            |r| r.get(0),
        ).optional()?;
        
        match row {
            Some(doc_value) => {
                let json_string = self.decrypt_value(doc_value)?;
                Ok(Some(serde_json::from_str(&json_string)?))
            },
            None => Ok(None),
        }
    }

    fn get_by_content_hash(&self, content_hash: &str) -> Result<Option<Lllv>> {
        let row: Option<Value> = self.conn.query_row(
            "SELECT doc_json FROM lllv WHERE content_hash = ?1",
            params![content_hash],
            |r| r.get(0),
        ).optional()?;
        
        match row {
            Some(doc_value) => {
                let json_string = self.decrypt_value(doc_value)?;
                Ok(Some(serde_json::from_str(&json_string)?))
            },
            None => Ok(None),
        }
    }

    fn list(&self, filter: ListFilter) -> Result<Vec<Lllv>> {
        // Very simple version - just get all and filter in memory
        let sql = "SELECT doc_json FROM lllv ORDER BY ts DESC LIMIT ? OFFSET ?";
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map(
            params![filter.limit as i64, filter.offset as i64],
            |row| row.get(0)
        )?;
        
        let mut out = Vec::new();
        for row in rows {
            let doc_value: Value = row?;
            let json_string = self.decrypt_value(doc_value)?;
            let doc: Lllv = serde_json::from_str(&json_string)?;
            
            // Apply filters in memory
            if let Some(wf) = &filter.workflow {
                if doc.metadata.workflow.as_ref() != Some(wf) { continue; }
            }
            if let Some(fl) = &filter.flow {
                if doc.metadata.flow.as_ref() != Some(fl) { continue; }
            }
            
            out.push(doc);
        }
        Ok(out)
    }

    fn count(&self) -> Result<u64> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM lllv", [], |r| r.get(0))?)
    }

    fn gc_dedup_by_content_hash(&mut self) -> Result<u64> {
        // Simplified for now
        Ok(0)
    }
}