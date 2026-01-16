# LogLine Whitepaper — Unicidade, Estrutura e Prova
**Versão:** 0.9-draft • **Data (UTC):** 2025-08-25T03:51:48.489517+00:00

## Abstract
Apresentamos o LogLine, uma ontologia executável e um SDK local-first que converte ações humanas em spans computáveis, assinados e auditáveis. O sistema integra simulação, rollback, proveniência, medição de esforço (EEA) e evolução autônoma de contratos. Argumentamos a unicidade do LogLine por unir semântica, executabilidade, reversibilidade e valor de processo em um só arcabouço.

## 1. Background
Sistemas atuais fragmentam valor: CRMs/ERPs ignoram tentativa; blockchains não oferecem reversão e carecem de semântica; LLMs não registram autoria/valor de esforço. LogLine propõe uma gramática computável e verificável de trajetória.

## 2. Ontologia
- **Span:** `{id, ts, agent, provenance, payload, sig}`
- **Contract:** `input -> state' + spans`, com guardrails e rollback.
- **Agent:** `id`, `capabilities`, `keys`.
- **EEA:** `effort = f(tempo, atenção, risco, dificuldade, repetição, reflexão)`.
- **Timeline:** grafo causal com `fork/merge` e `validation`.
- **Proof:** verificadores determinísticos + assinaturas.

### 2.1 JSON Schema (Span v1)
```json
{
  "$schema":"http://json-schema.org/draft-07/schema#",
  "title":"Span",
  "type":"object",
  "required":["id","ts","agent","payload","sig"],
  "properties": {
    "id":{"type":"string"},
    "ts":{"type":"string","format":"date-time"},
    "agent":{"type":"string"},
    "module":{"type":"string"},
    "provenance":{"type":"string"},
    "payload":{"type":"object"},
    "effort":{"type":"number"},
    "sig":{"type":"string"}
  }
}
```

## 3. Architecture
### 3.1 SDK Core (Rust)
- Módulos: `core`, `intelligence`, `storage`, `runtime`, `language`
- Binários: `logline`, `logline-simulate`, `logline-agent`
- Storage: `JsonFS`, `SQLite`, `Sled`
- Bindings: WASM, Python, JS

### 3.2 Execution & Rollback
- `Executor`: passos determinísticos; `Trace` detalhado
- `Rollback`: inversores por contrato; spans de compensação

### 3.3 Simulation
- Determinística, randômica com semente, cenários
- `PredictionLog`, `OutcomeDistribution`

### 3.4 Autopoiese
- `self_introspection`: observabilidade interna; taxa de anomalias
- `adaptive_tests`: geração de testes a partir de falhas
- `contract_evolution`: propostas de mutação + votação

## 4. Formalização do EEA (Esforço)
Definimos `effort := w_t*T + w_a*A + w_r*R + w_d*D + w_rep*Rep + w_ref*Ref` com normalização e auditoria; o cálculo é transparente e ajustável por contrato, emitindo spans de justificativa.

## 5. Segurança & Prova
- Assinaturas (ed25519)
- Cadeia de origem (provenance)
- Verificadores determinísticos
- Conciliação de forks por quorum e regras de dominância semântica
- Auditoria: diffs de payload e de effort

## 6. Casos de Uso
- **Varejo:** pedidos, logística, atendimento, tentativas
- **Educação:** diários computáveis, trilhas, avaliação por esforço
- **Saúde/Cuidado:** registros de autocuidado e cuidado distribuído
- **Pesquisa:** trilhas reprodutíveis de descoberta
- **Governança:** decisões assinadas com rollback e simulação
- **Literatura Viva:** livro que gera spans, linhas de verdade

## 7. Avaliação
Critérios: latência, throughput, completude semântica, custo de rollback, precisão de effort, taxa de conflito em merge. Incluímos metodologia de benchmark local-first e datasets sintéticos.

## 8. Relacionados (síntese)
Git, blockchains, CRMs, LLM tooling, knowledge bases — mapeamos limitações e mostramos como LogLine unifica semântica e execução com reversibilidade e esforço.

## 9. Roadmap & Release Plan
- v0.1: Span core + CLI
- v0.2: Simulation + Rollback
- v0.3: Autopoiese (intelligence/)
- v0.4: WASM + Painel
- v1.0: White paper revisto + SDK estável

## 10. Conclusão
LogLine é uma gramática executável que recoloca **processo e esforço** no centro da computação. Unifica **linguagem, execução, prova e valor** numa mesma ontologia.
