//! BioSynth Quality Filtering for lllv_index
//! 
//! Permite filtrar índices por quality_score e buckets de qualidade

use crate::{Entry, IndexPack};
use anyhow::Result;

/// Filtra entries por quality_score mínimo
pub fn filter_by_quality(entries: &[Entry], min_quality: f32) -> Vec<Entry> {
    entries
        .iter()
        .filter(|entry| {
            // Extrai quality_score dos tags
            if let Some(quality_tag) = entry.workflow.as_ref()
                .and_then(|_| extract_quality_from_tags(&entry.workflow.clone().unwrap_or_default()))
            {
                quality_tag >= min_quality
            } else {
                false
            }
        })
        .cloned()
        .collect()
}

/// Extrai quality_score dos tags (formato: "quality_score:85")
fn extract_quality_from_tags(tags_str: &str) -> Option<f32> {
    // Procura por "quality_score:XX" nos tags
    tags_str
        .split(',')
        .find_map(|tag| {
            if tag.starts_with("quality_score:") {
                tag.strip_prefix("quality_score:")
                    .and_then(|s| s.parse::<f32>().ok())
            } else {
                None
            }
        })
}

/// Filtra apenas Diamonds (quality >= 80)
pub fn filter_diamonds(entries: &[Entry]) -> Vec<Entry> {
    filter_by_quality(entries, 80.0)
}

/// Filtra por bucket de qualidade
pub fn filter_by_bucket(entries: &[Entry], bucket: &str) -> Vec<Entry> {
    entries
        .iter()
        .filter(|entry| {
            // Verifica se tem tag de bucket (ex: "quality:diamond")
            entry.workflow.as_ref()
                .map(|w| w.contains(&format!("quality:{}", bucket)))
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

/// Adiciona quality_score ao IndexPack para busca rápida
pub fn enrich_index_with_quality(pack: &mut IndexPack) {
    // Extrai quality_score de cada entry e adiciona como metadado
    for entry in &mut pack.data {
        if let Some(quality) = extract_quality_from_tags(
            &entry.workflow.clone().unwrap_or_default()
        ) {
            // Pode adicionar quality como campo separado se necessário
            // Por enquanto, mantém nos tags
        }
    }
}

