//! BioSynth Quality Metrics Integration
//! 
//! Integra o sistema de qualidade do BioSynth (5D Quality Meter) com o lllv
//! para que ambos "falem a mesma língua" em termos de scores e métricas.

use serde::{Deserialize, Serialize};

/// 5D Quality Meter - Sistema de qualidade do BioSynth
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Quality5D {
    /// Completude: Quão completo é o conteúdo
    pub completeness: f32,  // 0-100
    
    /// Proveniência: Rastreabilidade e origem
    pub provenance: f32,    // 0-100
    
    /// Impacto: Valor e utilidade
    pub impact: f32,        // 0-100
    
    /// Unicidade: Quão único é o conteúdo
    pub uniqueness: f32,   // 0-100
    
    /// Coerência: Consistência lógica
    pub coherence: f32,    // 0-100
    
    /// Score total (média das 5 dimensões)
    pub total_score: f32,  // 0-100
}

impl Quality5D {
    /// Calcula o score total a partir das 5 dimensões
    pub fn calculate_total(&mut self) {
        self.total_score = (
            self.completeness +
            self.provenance +
            self.impact +
            self.uniqueness +
            self.coherence
        ) / 5.0;
    }
    
    /// Cria um Quality5D a partir de um score total simples
    pub fn from_total_score(total: f32) -> Self {
        // Distribui o score igualmente nas 5 dimensões
        Self {
            completeness: total,
            provenance: total,
            impact: total,
            uniqueness: total,
            coherence: total,
            total_score: total,
        }
    }
    
    /// Verifica se é um "Diamond" (quality >= 80)
    pub fn is_diamond(&self) -> bool {
        self.total_score >= 80.0
    }
    
    /// Retorna bucket de qualidade para indexação
    pub fn quality_bucket(&self) -> QualityBucket {
        if self.total_score >= 90.0 {
            QualityBucket::Excellent
        } else if self.total_score >= 80.0 {
            QualityBucket::Diamond
        } else if self.total_score >= 70.0 {
            QualityBucket::Good
        } else if self.total_score >= 60.0 {
            QualityBucket::Fair
        } else {
            QualityBucket::Poor
        }
    }
}

/// Buckets de qualidade para indexação rápida
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QualityBucket {
    Excellent,  // 90-100
    Diamond,     // 80-89
    Good,        // 70-79
    Fair,        // 60-69
    Poor,        // 0-59
}

impl QualityBucket {
    pub fn as_str(&self) -> &'static str {
        match self {
            QualityBucket::Excellent => "excellent",
            QualityBucket::Diamond => "diamond",
            QualityBucket::Good => "good",
            QualityBucket::Fair => "fair",
            QualityBucket::Poor => "poor",
        }
    }
}

/// Métricas empíricas de qualidade (do EmpiricalQualityEvaluator)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmpiricalQuality {
    /// Clareza: Estrutura e organização
    pub clarity: f32,           // 0-100
    
    /// Coerência: Consistência lógica
    pub coherence: f32,        // 0-100
    
    /// Profundidade: Complexidade e profundidade
    pub depth: f32,            // 0-100
    
    /// Acionabilidade: Utilidade prática
    pub actionability: f32,    // 0-100
    
    /// Novidade: Originalidade
    pub novelty: f32,         // 0-100
    
    /// Precisão factual
    pub accuracy: f32,         // 0-100
    
    /// Score geral (weighted)
    pub overall: f32,         // 0-100
    
    /// Timestamp da avaliação
    pub evaluated_at: String,
}

impl EmpiricalQuality {
    /// Calcula score geral com pesos
    pub fn calculate_overall(&mut self) {
        let weights = [0.20, 0.15, 0.15, 0.20, 0.15, 0.15];
        self.overall = self.clarity * weights[0] +
            self.coherence * weights[1] +
            self.depth * weights[2] +
            self.actionability * weights[3] +
            self.novelty * weights[4] +
            self.accuracy * weights[5];
    }
}

/// Training weight - usado no prepare-trajectory-training
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingWeight {
    /// Peso de treinamento (multiplicador)
    pub weight: f32,
    
    /// Fatores que influenciam o peso
    pub factors: WeightFactors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightFactors {
    /// Boost por diálogo longo (>50 spans = 1.5x, >20 = 1.3x, >10 = 1.1x)
    pub dialog_length_boost: f32,
    
    /// Boost por qualidade alta (>=90 = 1.3x, >=85 = 1.2x, >=80 = 1.1x)
    pub quality_boost: f32,
    
    /// Boost por frustração resolvida (1.4x)
    pub frustration_resolved: bool,
    
    /// Boost por alta colaboração (>0.7 = 1.2x)
    pub high_collaboration: bool,
    
    /// Boost por boa adaptação (>0.8 = 1.15x)
    pub good_adaptation: bool,
    
    /// Boost por dinâmica colaborativa (1.1x)
    pub collaborative_power: bool,
}

impl TrainingWeight {
    /// Calcula peso de treinamento baseado em múltiplos fatores
    pub fn calculate(
        quality_score: f32,
        dialog_length: usize,
        frustration_resolved: bool,
        collaboration_depth: f32,
        style_match: f32,
        power_balance: &str,
    ) -> Self {
        let mut weight: f32 = 1.0;
        let mut factors = WeightFactors {
            dialog_length_boost: 1.0,
            quality_boost: 1.0,
            frustration_resolved: false,
            high_collaboration: false,
            good_adaptation: false,
            collaborative_power: false,
        };
        
        // Boost por diálogo longo
        if dialog_length > 50 {
            weight *= 1.5;
            factors.dialog_length_boost = 1.5;
        } else if dialog_length > 20 {
            weight *= 1.3;
            factors.dialog_length_boost = 1.3;
        } else if dialog_length > 10 {
            weight *= 1.1;
            factors.dialog_length_boost = 1.1;
        }
        
        // Boost por qualidade alta
        if quality_score >= 90.0 {
            weight *= 1.3;
            factors.quality_boost = 1.3;
        } else if quality_score >= 85.0 {
            weight *= 1.2;
            factors.quality_boost = 1.2;
        } else if quality_score >= 80.0 {
            weight *= 1.1;
            factors.quality_boost = 1.1;
        }
        
        // Boost por frustração resolvida
        if frustration_resolved {
            weight *= 1.4;
            factors.frustration_resolved = true;
        }
        
        // Boost por alta colaboração
        if collaboration_depth > 0.7 {
            weight *= 1.2;
            factors.high_collaboration = true;
        }
        
        // Boost por boa adaptação
        if style_match > 0.8 {
            weight *= 1.15;
            factors.good_adaptation = true;
        }
        
        // Boost por dinâmica colaborativa
        if power_balance == "collaborative" {
            weight *= 1.1;
            factors.collaborative_power = true;
        }
        
        // Cap em 3.0x
        weight = weight.min(3.0_f32);
        
        Self { weight, factors }
    }
}

/// Extensão do Lllv para incluir métricas BioSynth
pub trait BiosynthMetrics {
    /// Retorna quality_score (compatível com BioSynth)
    fn quality_score(&self) -> Option<f32>;
    
    /// Retorna Quality5D se disponível
    fn quality_5d(&self) -> Option<Quality5D>;
    
    /// Retorna training_weight se disponível
    fn training_weight(&self) -> Option<f32>;
    
    /// Verifica se é um Diamond (quality >= 80)
    fn is_diamond(&self) -> bool;
}

/// Helper para adicionar quality_score aos tags do Metadata
pub fn add_quality_tag(metadata: &mut crate::Metadata, quality_score: f32) {
    let bucket = Quality5D::from_total_score(quality_score).quality_bucket();
    let quality_tag = format!("quality:{}", bucket.as_str());
    
    if let Some(ref mut tags) = metadata.tags {
        if !tags.contains(&quality_tag) {
            tags.push(quality_tag);
        }
    } else {
        metadata.tags = Some(vec![quality_tag]);
    }
    
    // Adiciona também o score numérico como tag para indexação
    let score_tag = format!("quality_score:{}", quality_score as u32);
    if let Some(ref mut tags) = metadata.tags {
        if !tags.contains(&score_tag) {
            tags.push(score_tag);
        }
    }
}

