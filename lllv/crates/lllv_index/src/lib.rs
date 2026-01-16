use anyhow::{anyhow, Result};
use lllv_core::{embed_text_placeholder, l2_normalize};
use lllv_store::{LllvStore, SqliteStore, ListFilter};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum NormMode { None, L2 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexMeta {
    pub dim: usize,
    pub norm: NormMode,
    pub count: usize,
    pub workflow: Option<String>,
    pub flow: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub vec: Vec<f32>,
    pub content_hash: String,
    pub workflow: Option<String>,
    pub flow: Option<String>,
    pub ts: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexPack {
    pub meta: IndexMeta,
    pub data: Vec<Entry>,
}

#[allow(clippy::too_many_arguments)]
pub fn build_index_pack<P: AsRef<Path>>(
    sqlite_path: P,
    dim_hint: Option<usize>,
    norm: NormMode,
    workflow: Option<String>,
    flow: Option<String>,
    limit: Option<usize>,
    since: Option<String>,
    until: Option<String>,
    user: Option<String>,
    tags_any: Option<Vec<String>>,
) -> Result<IndexPack> {
    // Support encryption key from environment
    let key_hex = std::env::var("LLLV_ENCRYPTION_KEY").ok();
    let mut store = SqliteStore::open(sqlite_path, key_hex.as_deref())?;
    let mut data: Vec<Entry> = Vec::new();
    let mut off = 0usize;

    loop {
        let page = store.list(ListFilter {
            workflow: workflow.clone(),
            flow: flow.clone(),
            user: user.clone(),
            tags_any: tags_any.clone(),
            since: since.clone(),
            until: until.clone(),
            limit: 2000,
            offset: off,
        })?;
        if page.is_empty() { break; }

        let mut entries: Vec<Entry> = page.into_par_iter().filter_map(|d| {
            if let Some(dh) = dim_hint {
                if d.dim != dh { return None; }
            }
            let mut v = d.vector.clone();
            if matches!(norm, NormMode::L2) { l2_normalize(&mut v); }
            Some(Entry {
                id: d.vector_id.clone(),
                vec: v,
                content_hash: d.content_hash.clone(),
                workflow: d.metadata.workflow.clone(),
                flow: d.metadata.flow.clone(),
                ts: d.origin.timestamp.clone(),
            })
        }).collect();

        data.append(&mut entries);
        off += 2000;
        if let Some(max) = limit { if data.len() >= max { break; } }
    }

    let dim = if let Some(dh) = dim_hint { dh } else { data.first().map(|e| e.vec.len()).unwrap_or(0) };
    let meta = IndexMeta { dim, norm, count: data.len(), workflow, flow };
    Ok(IndexPack { meta, data })
}

pub fn save_index_pack<P: AsRef<Path>>(idx: &IndexPack, path: P) -> Result<()> {
    let bytes = bincode::serialize(idx)?;
    fs::write(path, bytes)?;
    Ok(())
}

pub fn load_index_pack<P: AsRef<Path>>(path: P) -> Result<IndexPack> {
    let bytes = fs::read(path)?;
    let idx: IndexPack = bincode::deserialize(&bytes)?;
    Ok(idx)
}

// Simple cosine similarity search without HNSW
pub fn search_pack_hnsw(idx: &IndexPack, query: &[f32], topk: usize) -> Result<Vec<(String, f32)>> {
    if idx.meta.dim == 0 { return Ok(vec![]); }
    if query.len() != idx.meta.dim {
        return Err(anyhow!("dimensão de query {} != índice {}", query.len(), idx.meta.dim));
    }

    let mut qv = query.to_vec();
    if matches!(idx.meta.norm, NormMode::L2) { l2_normalize(&mut qv); }

    // Calculate cosine similarity with all vectors
    let mut scores: Vec<(usize, f32)> = idx.data
        .par_iter()
        .enumerate()
        .map(|(i, entry)| {
            let mut sim = 0.0f32;
            for j in 0..entry.vec.len() {
                sim += entry.vec[j] * qv[j];
            }
            (i, sim)
        })
        .collect();

    // Sort by similarity descending
    scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Take top-k
    let mut out = Vec::with_capacity(topk.min(scores.len()));
    for (i, score) in scores.iter().take(topk) {
        if let Some(entry) = idx.data.get(*i) {
            out.push((entry.id.clone(), *score));
        }
    }
    
    Ok(out)
}

pub fn query_text(idx: &IndexPack, text: &str, dim: usize, topk: usize) -> Result<Vec<(String, f32)>> {
    let mut q = embed_text_placeholder(text, dim);
    if matches!(idx.meta.norm, NormMode::L2) { l2_normalize(&mut q); }
    search_pack_hnsw(idx, &q, topk)
}