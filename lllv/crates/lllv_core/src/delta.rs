use crate::Lllv;
use anyhow::{anyhow, Result};
use serde::Serialize;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

#[derive(Debug, Clone, Serialize)]
pub struct Delta {
    pub id_a: String,
    pub id_b: String,
    pub distance_l2: f32,
    pub similarity_cosine: f32,
    pub time_diff_secs: i64,
    pub workflow_changed: bool,
    pub user_changed: bool,
    /// Score combinado que representa a "mudança significativa".
    /// Varia de -1.0 a 1.0. Próximo de 1.0 significa "muito similar e próximo no tempo".
    pub delta_score: f32,
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot_product: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x.powi(2)).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x.powi(2)).sum::<f32>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot_product / (norm_a * norm_b)
    }
}

fn l2_distance(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt()
}

/// Calcula o Delta Semântico (ΔS) entre dois documentos Lllv.
pub fn calculate_delta(a: &Lllv, b: &Lllv) -> Result<Delta> {
    if a.dim != b.dim {
        return Err(anyhow!("As dimensões dos vetores não correspondem ({} vs {})", a.dim, b.dim));
    }

    // Cálculos vetoriais
    let distance_l2 = l2_distance(&a.vector, &b.vector);
    let similarity_cosine = cosine_similarity(&a.vector, &b.vector);

    // Cálculos de tempo
    let ts_a = OffsetDateTime::parse(&a.origin.timestamp, &Rfc3339)?;
    let ts_b = OffsetDateTime::parse(&b.origin.timestamp, &Rfc3339)?;
    let time_diff_secs = (ts_b - ts_a).whole_seconds();

    // Cálculos de contexto
    let workflow_changed = a.metadata.workflow != b.metadata.workflow;
    let user_changed = a.origin.user != b.origin.user;

    // Cálculo do Score Delta
    // Fórmula: A similaridade decai exponencialmente com o tempo.
    // Uma "meia-vida" de 24 horas (86400 segundos).
    const HALF_LIFE_HOURS: f32 = 24.0;
    let time_decay_factor = (-((time_diff_secs.abs() as f32 / 3600.0) / HALF_LIFE_HOURS)).exp();
    
    // Penalização por mudança de contexto
    let context_penalty = if workflow_changed || user_changed {
        0.8 // Reduz 20% se o contexto mudou
    } else {
        1.0
    };
    
    let delta_score = similarity_cosine * time_decay_factor * context_penalty;

    Ok(Delta {
        id_a: a.vector_id.clone(),
        id_b: b.vector_id.clone(),
        distance_l2,
        similarity_cosine,
        time_diff_secs,
        workflow_changed,
        user_changed,
        delta_score,
    })
}

/// Calcula uma matriz de deltas entre múltiplos documentos
pub fn calculate_delta_matrix(docs: &[Lllv]) -> Result<Vec<Vec<Option<Delta>>>> {
    let n = docs.len();
    let mut matrix = vec![vec![None; n]; n];
    
    for i in 0..n {
        for j in i+1..n {
            if docs[i].dim == docs[j].dim {
                match calculate_delta(&docs[i], &docs[j]) {
                    Ok(delta) => {
                        matrix[i][j] = Some(delta.clone());
                        // Matriz simétrica com valores invertidos
                        matrix[j][i] = Some(Delta {
                            id_a: delta.id_b.clone(),
                            id_b: delta.id_a.clone(),
                            distance_l2: delta.distance_l2,
                            similarity_cosine: delta.similarity_cosine,
                            time_diff_secs: -delta.time_diff_secs,
                            workflow_changed: delta.workflow_changed,
                            user_changed: delta.user_changed,
                            delta_score: delta.delta_score,
                        });
                    }
                    Err(_) => {} // Ignora erros para continuar computando a matriz
                }
            }
        }
    }
    
    Ok(matrix)
}

/// Encontra os K deltas mais significativos (maior delta_score) em um conjunto de documentos
pub fn find_top_deltas(docs: &[Lllv], k: usize) -> Result<Vec<Delta>> {
    let mut all_deltas = Vec::new();
    
    for i in 0..docs.len() {
        for j in i+1..docs.len() {
            if docs[i].dim == docs[j].dim {
                if let Ok(delta) = calculate_delta(&docs[i], &docs[j]) {
                    all_deltas.push(delta);
                }
            }
        }
    }
    
    // Ordena por delta_score decrescente
    all_deltas.sort_by(|a, b| b.delta_score.partial_cmp(&a.delta_score).unwrap_or(std::cmp::Ordering::Equal));
    
    Ok(all_deltas.into_iter().take(k).collect())
}