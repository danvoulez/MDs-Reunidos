use anyhow::{anyhow, Result};
use hnsw_rs::hnsw::Hnsw;
use hnsw_rs::hnswio::load_hnsw;
use hnsw_rs::dist::DistL2;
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
    let mut store = SqliteStore::open(sqlite_path)?;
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

pub fn search_pack_hnsw(idx: &IndexPack, query: &[f32], topk: usize) -> Result<Vec<(String, f32)>> {
    if idx.meta.dim == 0 { return Ok(vec![]); }
    if query.len() != idx.meta.dim {
        return Err(anyhow!("dimensão de query {} != índice {}", query.len(), idx.meta.dim));
    }

    let ef_c = 200;
    let m = 24usize;
    let nb_conn = 16usize;
    let max_elements = idx.data.len().max(1);
    let mut hnsw: Hnsw<f32, DistL2> = Hnsw::new(m, max_elements, nb_conn, ef_c, DistL2{});

    for (i, e) in idx.data.iter().enumerate() {
        hnsw.insert((&e.vec), i);
    }

    let mut qv = query.to_vec();
    if matches!(idx.meta.norm, NormMode::L2) { l2_normalize(&mut qv); }

    let res = hnsw.search(&qv, topk, ef_c);
    let mut out = Vec::with_capacity(res.len());
    for r in res {
        if let Some(entry) = idx.data.get(r.d_id) {
            let score = 1.0f32 / (1.0 + r.distance);
            out.push((entry.id.clone(), score));
        }
    }
    out.sort_by(|a,b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    Ok(out)
}

pub fn query_text(idx: &IndexPack, text: &str, dim: usize, topk: usize) -> Result<Vec<(String, f32)>> {
    let mut q = embed_text_placeholder(text, dim);
    if matches!(idx.meta.norm, NormMode::L2) { l2_normalize(&mut q); }
    search_pack_hnsw(idx, &q, topk)
}
