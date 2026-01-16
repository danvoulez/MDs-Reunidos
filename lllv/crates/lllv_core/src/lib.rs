pub mod delta;
pub mod encoder;
pub mod biosynth_quality;

use anyhow::Result;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Lllv {
    pub vector_id: String,
    pub dim: usize,
    pub vector: Vec<f32>,
    pub content_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    pub origin: Origin,
    pub metadata: Metadata,
    pub generator: String,
    pub model_version: String,
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Origin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_range: Option<String>,
    pub timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chunk_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    // BioSynth Quality Metrics
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_score: Option<f32>,  // 0-100, compatível com BioSynth
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_5d: Option<biosynth_quality::Quality5D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub training_weight: Option<f32>,  // Multiplicador de peso para treinamento
}

#[derive(Debug, thiserror::Error)]
pub enum LllvError {
    #[error("assinatura faltando")]
    MissingSignature,
    #[error("chave pública faltando")]
    MissingPublicKey,
    #[error("verificação de assinatura falhou: {0}")]
    SignatureVerification(String),
}

impl Lllv {
    pub fn from_text(text: &str, origin: Origin, metadata: Metadata, dim: usize, model: &str) -> Self {
        let content_hash = format!("sha256:{}", hex::encode(Sha256::digest(text.as_bytes())));
        // Usa o novo encoder lógico transparente
        let vector = encoder::encode_text(text, dim);
        let vector_id = format!("vector:{}", blake3::hash(text.as_bytes()).to_hex().chars().take(12).collect::<String>());

        Self {
            vector_id,
            dim,
            vector,
            content_hash,
            signature: None,
            public_key: None,
            origin,
            metadata,
            generator: "lllv_core/encoder".to_string(),
            model_version: model.to_string(),
            version: 1,
        }
    }

    fn payload_to_sign(&self) -> Result<Vec<u8>> {
        let s = format!(
            "{}\n{}\n{}\n{}",
            self.vector_id, self.content_hash, self.origin.timestamp, self.generator
        );
        Ok(s.into_bytes())
    }

    pub fn sign(&mut self, signing_key: &SigningKey) -> Result<()> {
        let payload = self.payload_to_sign()?;
        let signature = signing_key.sign(&payload);
        self.signature = Some(format!("ed25519:{}", hex::encode(signature.to_bytes())));
        Ok(())
    }

    pub fn verify(&self) -> Result<()> {
        let sig_hex = self.signature.as_ref().ok_or(LllvError::MissingSignature)?.strip_prefix("ed25519:").unwrap_or("");
        let pk_hex = self.public_key.as_ref().ok_or(LllvError::MissingPublicKey)?.strip_prefix("ed25519:").unwrap_or("");
        
        let sig_bytes = hex::decode(sig_hex).map_err(|e| LllvError::SignatureVerification(e.to_string()))?;
        let pk_bytes = hex::decode(pk_hex).map_err(|e| LllvError::SignatureVerification(e.to_string()))?;

        let sig_array: [u8; 64] = sig_bytes.try_into().map_err(|_| LllvError::SignatureVerification("assinatura inválida".into()))?;
        let pk_array: [u8; 32] = pk_bytes.try_into().map_err(|_| LllvError::SignatureVerification("chave pública inválida".into()))?;
        
        let signature = Signature::from_bytes(&sig_array);
        let verifying_key = VerifyingKey::from_bytes(&pk_array).map_err(|e| LllvError::SignatureVerification(e.to_string()))?;
        
        let payload = self.payload_to_sign()?;
        verifying_key.verify(&payload, &signature).map_err(|e| LllvError::SignatureVerification(e.to_string()))?;
        Ok(())
    }
}


/// Mantido para compatibilidade - agora usa o novo encoder
pub fn embed_text_placeholder(text: &str, dim: usize) -> Vec<f32> {
    encoder::encode_text(text, dim)
}

/// Re-exporta a função de encoding para uso externo
pub use encoder::encode_text;

/// Normaliza um vetor in-place para norma L2 ~= 1.0 (evita div/0).
pub fn l2_normalize(v: &mut [f32]) {
    let mut sum = 0f32;
    for &x in v.iter() { sum += x * x; }
    let n = sum.sqrt();
    if n > 1e-12 {
        for x in v.iter_mut() { *x /= n; }
    }
}

pub fn now_iso() -> String {
    OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default()
}

pub fn generate_keypair_hex() -> (String, String) {
    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let sk_hex = format!("ed25519:{}", hex::encode(signing_key.to_bytes()));
    let pk_hex = format!("ed25519:{}", hex::encode(signing_key.verifying_key().to_bytes()));
    (pk_hex, sk_hex)
}

// Implementação de BiosynthMetrics para Lllv
impl biosynth_quality::BiosynthMetrics for Lllv {
    fn quality_score(&self) -> Option<f32> {
        self.metadata.quality_score
            .or_else(|| self.metadata.quality_5d.as_ref().map(|q| q.total_score))
    }
    
    fn quality_5d(&self) -> Option<biosynth_quality::Quality5D> {
        self.metadata.quality_5d.clone()
    }
    
    fn training_weight(&self) -> Option<f32> {
        self.metadata.training_weight
    }
    
    fn is_diamond(&self) -> bool {
        self.quality_score()
            .map(|score| score >= 80.0)
            .unwrap_or(false)
    }
}