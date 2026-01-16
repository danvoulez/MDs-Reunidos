use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use lllv_core::{Lllv, Metadata, Origin, now_iso};
use sha2::{Digest, Sha256};

// Estruturas para o corpo da requisição e da resposta da API OpenAI
#[derive(Serialize)]
struct OpenAIRequest<'a> {
    input: &'a str,
    model: &'a str,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    data: Vec<EmbeddingObject>,
    model: String,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct EmbeddingObject {
    embedding: Vec<f32>,
    index: i32,
    object: String,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: i32,
    total_tokens: i32,
}

/// Busca um embedding de texto da API da OpenAI.
///
/// # Argumentos
/// * `api_key` - A chave da API da OpenAI.
/// * `text` - O texto a ser vetorizado.
/// * `model` - O nome do modelo a ser usado (ex: "text-embedding-3-small").
pub async fn fetch_openai_embedding(api_key: &str, text: &str, model: &str) -> Result<Vec<f32>> {
    let client = reqwest::Client::new();
    let request_body = OpenAIRequest {
        input: text,
        model,
    };

    let response = client
        .post("https://api.openai.com/v1/embeddings")
        .bearer_auth(api_key)
        .json(&request_body)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let error_body = response.text().await?;
        return Err(anyhow!(
            "Falha na API da OpenAI (status {}): {}",
            status,
            error_body
        ));
    }

    let openai_response = response.json::<OpenAIResponse>().await?;

    // Log de uso opcional
    if let Some(usage) = openai_response.usage {
        eprintln!("OpenAI API usage: {} tokens", usage.total_tokens);
    }

    // Extrai o primeiro (e único) vetor da resposta
    let embedding = openai_response
        .data
        .into_iter()
        .next()
        .map(|obj| obj.embedding)
        .ok_or_else(|| anyhow!("A resposta da API da OpenAI não continha um embedding."))?;

    Ok(embedding)
}

/// Cria um documento Lllv completo a partir de um embedding da OpenAI
pub fn create_lllv_from_embedding(
    text: &str,
    embedding: Vec<f32>,
    model: &str,
    metadata: Metadata,
    origin: Origin,
) -> Lllv {
    let content_hash = format!("sha256:{}", hex::encode(Sha256::digest(text.as_bytes())));
    let vector_id = format!(
        "vector:{}",
        blake3::hash(text.as_bytes())
            .to_hex()
            .chars()
            .take(12)
            .collect::<String>()
    );

    Lllv {
        vector_id,
        dim: embedding.len(),
        vector: embedding,
        content_hash,
        signature: None,
        public_key: None,
        origin,
        metadata,
        generator: format!("lllv_formats/openai"),
        model_version: model.to_string(),
        version: 1,
    }
}

/// Função helper para criar um Lllv a partir de texto usando OpenAI
pub async fn ingest_from_openai(
    api_key: &str,
    text: &str,
    model: &str,
    file_path: Option<String>,
    workflow: Option<String>,
    flow: Option<String>,
    tags: Option<Vec<String>>,
    user: Option<String>,
) -> Result<Lllv> {
    // Busca o embedding
    let embedding = fetch_openai_embedding(api_key, text, model).await?;
    
    // Cria os metadados
    let origin = Origin {
        file: file_path,
        span_id: None,
        line_range: None,
        timestamp: now_iso(),
        user,
    };
    
    let metadata = Metadata {
        workflow,
        flow,
        chunk_type: Some("full_document".to_string()),
        language: None,
        tags,
        quality_score: None,
        quality_5d: None,
        training_weight: None,
    };
    
    // Cria e retorna o documento Lllv
    Ok(create_lllv_from_embedding(text, embedding, model, metadata, origin))
}