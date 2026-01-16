use crate::l2_normalize;

pub struct Encoder {
    dim: usize,
}

impl Encoder {
    pub fn new(dim: usize) -> Self {
        Self { dim }
    }

    /// Codifica o texto em um vetor lógico de dimensão fixa usando a técnica do hashing.
    /// Este é um "glass box" encoder - cada dimensão é derivada de forma transparente e determinística.
    pub fn encode(&self, text: &str) -> Vec<f32> {
        let mut vector = vec![0.0f32; self.dim];

        // 1. Tokenização simples
        let text_lower = text.to_lowercase();
        let tokens: Vec<&str> = text_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect();

        if tokens.is_empty() {
            return vector;
        }

        // 2. Feature: Frequência de Termos (Bag-of-Words)
        for token in &tokens {
            let index = self.hash_feature(&format!("word:{}", token));
            vector[index] += 1.0;
        }

        // 3. Feature: Bigramas de palavras (captura relações entre palavras adjacentes)
        for window in tokens.windows(2) {
            let bigram = format!("{}_{}", window[0], window[1]);
            let index = self.hash_feature(&format!("bigram:{}", bigram));
            vector[index] += 0.7; // Peso menor que palavras individuais
        }

        // 4. Feature: N-gramas de Caracteres (Trigramas)
        let content = tokens.join(" ");
        let chars: Vec<char> = content.chars().collect();
        if chars.len() >= 3 {
            for i in 0..=chars.len().saturating_sub(3) {
                let trigram: String = chars[i..i+3].iter().collect();
                let index = self.hash_feature(&format!("char3:{}", trigram));
                vector[index] += 0.5; // Menor peso para n-gramas de caracteres
            }
        }
        
        // 5. Feature: Metadados Estatísticos
        // Comprimento do texto
        let word_count_index = self.hash_feature("stat:word_count");
        vector[word_count_index] = tokens.len() as f32;
        
        // Comprimento médio das palavras
        let avg_word_len = tokens.iter().map(|t| t.len()).sum::<usize>() as f32 / tokens.len() as f32;
        let avg_len_index = self.hash_feature("stat:avg_word_length");
        vector[avg_len_index] = avg_word_len;
        
        // Número de palavras únicas (vocabulário)
        let unique_words: std::collections::HashSet<_> = tokens.iter().collect();
        let vocab_size_index = self.hash_feature("stat:vocab_size");
        vector[vocab_size_index] = unique_words.len() as f32;

        // 6. Feature: Primeiras e últimas palavras (captura início e fim do contexto)
        if !tokens.is_empty() {
            let first_word_index = self.hash_feature(&format!("first:{}", tokens[0]));
            vector[first_word_index] += 2.0; // Peso maior para palavras de posição
            
            let last_word_index = self.hash_feature(&format!("last:{}", tokens[tokens.len() - 1]));
            vector[last_word_index] += 2.0;
        }

        // 7. Normalização L2 - garante que todos os vetores tenham magnitude 1
        l2_normalize(&mut vector);

        vector
    }

    /// Usa blake3 para hashear uma feature de string para um índice no vetor.
    /// Determinístico: a mesma feature sempre produz o mesmo índice.
    fn hash_feature(&self, feature: &str) -> usize {
        let hash = blake3::hash(feature.as_bytes());
        // Extrai os primeiros 8 bytes do hash para um u64
        let hash_u64 = u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap());
        // Mapeia para o intervalo de dimensão
        (hash_u64 % self.dim as u64) as usize
    }

    /// Retorna uma explicação legível de quais features contribuíram para o vetor
    pub fn explain(&self, text: &str) -> Vec<(String, f32)> {
        let mut explanations = Vec::new();
        let vector = self.encode(text);
        
        // Para fins de debug/explicação, recalcula as features e seus índices
        let text_lower = text.to_lowercase();
        let tokens: Vec<_> = text_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect();
        
        for token in &tokens {
            let feature = format!("word:{}", token);
            let index = self.hash_feature(&feature);
            if vector[index] > 0.0 {
                explanations.push((feature, vector[index]));
            }
        }
        
        explanations.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        explanations.truncate(10); // Top 10 features
        explanations
    }
}

/// Função de conveniência para uso externo.
pub fn encode_text(text: &str, dim: usize) -> Vec<f32> {
    Encoder::new(dim).encode(text)
}

/// Função para explicar as principais features de um texto
pub fn explain_encoding(text: &str, dim: usize) -> Vec<(String, f32)> {
    Encoder::new(dim).explain(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encoder_determinism() {
        let encoder = Encoder::new(384);
        let text = "LogLine é uma plataforma de vetores computáveis";
        
        let vec1 = encoder.encode(text);
        let vec2 = encoder.encode(text);
        
        // Vetores devem ser idênticos
        assert_eq!(vec1, vec2);
    }
    
    #[test]
    fn test_encoder_normalization() {
        let encoder = Encoder::new(384);
        let text = "Teste de normalização";
        
        let vec = encoder.encode(text);
        
        // Magnitude deve ser ~1.0 (normalizado)
        let magnitude: f32 = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((magnitude - 1.0).abs() < 0.001);
    }
}