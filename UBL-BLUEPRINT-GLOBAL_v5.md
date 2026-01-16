# UBL Blueprint Global — Canonical (consolidado)

**Data:** 2025-12-23



## Fontes (sem invenção)

- `ChatGPT-Análise crítica técnica (2).md`

- `OFFICE-main.zip` (LLM-UI-UX.md, UNIVERSAL-HISTORICAL-SPECIFICATION.md)



## Inventário do OFFICE-main.zip (unzip confirmado)

- `OFFICE-main/LLM UX/LLM-UI-UX.md`
- `OFFICE-main/UNIVERSAL-HISTORICAL-SPECIFICATION.md`



## Volumes 1–3

Os Volumes 1–3 permanecem como já estavam: Trust-Core, Muro/Executor, Governança Viva. Este arquivo só adiciona os volumes novos e os gates normativos, sem reexplicar.



## Volume 4 — OFFICE (LLM UX/UI como subsistema do UBL)

OFFICE descreve o “cockpit” lógico do UBL: como uma **Entidade LLM** vira operável e governável através de sessões, handovers e governança psicológica, sem quebrar o ciclo WAR.

### 4.1 Princípios universais (a camada filosófica que vira engenharia)
- **Entidade ≠ Instância**: a entidade é estável (identidade/constituição), a instância é sessão (estado, contexto, duração).
- **Narrativa sobre dados**: o sistema prepara fatos e estados, e o modelo retorna narrativa e decisões; o sistema mantém coerência e rastreio.
- **Preparar antes de invocar**: toda chamada LLM nasce de um **Context Frame**.
- **Governança psicológica**: sanity check + âncora de persona + dreaming + safety net por simulação.
- **Verificabilidade**: handover e receipts como objetos de accountability.

### 4.2 Objetos centrais (tipos que fixam o “milímetro”)

#### LLMContextFrame
```typescript
export interface LLMContextFrame {
  /** Schema version for compatibility */
  readonly schema_version: '0.1';

  /** When this frame was generated */
  readonly generated_at: Timestamp;

  /** Hash of entire frame for integrity */
  readonly frame_hash: Hash;

  /** The narrative - MUST be ready before LLM invocation */
  readonly narrative: string;

  /** Session type and mode (DECISÃO #9) */
  readonly session_type: SessionType;
  readonly session_mode: SessionMode;

  /** Token budget for this session (DECISÃO #10) */
  readonly token_budget: TokenBudget;

  // The six pillars of the office
  readonly identity: Identity;
  readonly position: Position;
  readonly state: State;
  readonly obligations: Obligations;
  readonly capabilities: Capabilities;
  readonly memory: Memory;
  readonly temporal: Temporal;

  // How I act
  readonly affordances: Affordances;
}
```

#### TokenBudget / TokenQuota
```typescript
export interface TokenBudget {
  readonly total: number;
  readonly allocated: {
    readonly narrative: number;      // ~1700
    readonly system_prompt: number;  // ~500
    readonly response: number;       // ~2000
    readonly buffer: number;         // ~800
  };
}

export interface TokenQuota {
  readonly entity_id: EntityId;
  readonly daily_limit: number;      // tokens por dia
  readonly per_session_limit: number; // tokens por sessão
  readonly used_today: number;
  readonly resets_at: Timestamp;
}
```

#### Constitution (âncora de persona)
```typescript
export interface Constitution {
  readonly entity_id: EntityId;
  readonly version: number;
  readonly created_at: Timestamp;
  readonly core_directive: string;
  readonly behavioral_overrides: BehavioralOverride[];
  readonly negotiation_stance: NegotiationStance;
  readonly risk_tolerance: RiskTolerance;
}
```

#### SimulationPolicy + Dreaming (governança)
```typescript
export interface SimulationPolicy {
  /** Quando simulação é obrigatória */
  readonly required_if: {
    readonly risk_score_above: number;    // > 0.7
    readonly action_types: string[];  // ["terminate_agreement"]
    readonly amount_above?: number;       // transferências > 10k
  };

  /** Quando simulação é recomendada */
  readonly recommended_if: {
    readonly risk_score_above: number;    // > 0.5
    readonly first_time_action: boolean;  // nunca fez este tipo antes
  };

  /** Quando pular simulação */
  readonly skip_if: {
    readonly risk_score_below: number;    // < 0.3
    readonly action_types: string[];  // ["query", "write_note"]
  };
}

export interface DreamerConfig {
  readonly model: string;           // "claude-opus-4", "gpt-4"
  readonly temperature: number;     // 0.3 (mais determinístico)
  readonly max_tokens: number;      // 4000 (pode sintetizar mais)
}

export interface DreamingSchedule {
  /** Trigger baseado em tempo */
  readonly time_based: {
    readonly enabled: boolean;
    readonly frequency: 'daily' | 'weekly';
    readonly run_at: string;  // "02:00" (horário)
  };

  /** Trigger baseado em número de sessões */
  readonly session_based: {
    readonly enabled: boolean;
    readonly threshold: number;  // rodar a cada N sessões
  };

  /** Trigger baseado em eventos críticos */
  readonly event_based: {
    readonly enabled: boolean;
    readonly triggers: string[];  // ["agreement_breached", "guardian_escalation"]
  };
}
```

#### SessionHandover (continuidade verificável)
```typescript
export interface SessionHandover {
  readonly entity_id: EntityId;
  readonly session_id: string;
  readonly written_at: Timestamp;
  readonly content: string; // Freeform narrative text (DECISÃO #7: pode ser vazio, mínimo 50 chars se não vazio)
  readonly tags?: string[];
  readonly validation?: {
    readonly valid: boolean;
    readonly warnings: string[];  // DECISÃO #7: avisos sobre conteúdo mínimo
  };
}
```

### 4.3 Componentes obrigatórios (arquitetura)
1) **Context Frame Builder**: compõe o frame, aplica orçamento de tokens, seleciona memória e constraints.
2) **Narrator**: transforma saída em resposta humana consistente e amarrada ao estado auditável.
3) **Session Handover Writer**: materializa handovers (compactos + verificáveis) para reentrada futura.
4) **Psychological Governance**: executa checks e políticas psicológicas (sanity/persona/dreaming/simulation).

### 4.4 API mínima (trecho literal)
```typescript
// antenna/llm/api.ts

/**
 * New endpoints for LLM Context Frame system
 */
export interface LLMAPI {
  /**
   * Prepare Context Frame for an entity
   * Called before LLM invocation
   */
  prepareContextFrame(entityId: EntityId): Promise<LLMContextFrame>;

  /**
   * Invoke LLM with Context Frame
   * Replaces or complements existing chat endpoint
   */
  invokeWithContextFrame(
    entityId: EntityId,
    sessionId: EntityId,
    message: UserMessage,
    sessionType?: SessionType
  ): Promise<AgentResponse>;

  /**
   * Write session handover
   * Called when session ends or before timeout
   */
  writeHandover(
    entityId: EntityId,
    sessionId: EntityId,
    content: string,
    tags?: string[]
  ): Promise<void>;

  /**
   * Query handovers for an entity
   */
  queryHandovers(
    entityId: EntityId,
    limit?: number
  ): Promise<SessionHandover[]>;
}
```



## Volume 5 — Omissões normativas convertidas em “lei”

As omissões abaixo são **gates**: se não existirem, não há operação contínua.

### UBL-OMISSION-01
### Regra Normativa

*   Todo deployment UBL MUST possuir estratégia explícita de backup.
*   O sistema MUST suportar recuperação até um ponto temporal conhecido.
*   A ausência de plano de recovery invalida a operação contínua.

### UBL-OMISSION-02
### Regra Normativa

*   Todo `trace_id` MUST corresponder a dados observáveis persistidos.
*   Execuções MUST ser rastreáveis de ponta a ponta.
*   Um erro sem trilha auditável é operacionalmente inválido.

### UBL-OMISSION-03
### Regra Normativa

*   Toda entidade emissora MUST estar sujeita a limites de taxa.
*   Limites MUST ser aplicados antes da persistência no ledger.
*   Entradas que violam limites MUST ser rejeitadas.

### UBL-OMISSION-04
### Regra Normativa

*   Toda falha MUST resultar em estado conhecido.
*   Falhas repetidas MUST escalar para entidade responsável.
*   O sistema MUST possuir caminhos explícitos de degradação graciosa.

### UBL-OMISSION-05
### Regra Normativa

*   Interfaces públicas MUST possuir proteção contra abuso.
*   Tentativas repetidas de acesso inválido MUST ser mitigadas.
*   O sistema MUST diferenciar falha legítima de ataque.



## Volume 6 — Bootstrap SQL (migrations + seeds mínimas)

**Objetivo (da crítica):** “migrations + seeds mínimas” para conseguir debugar sem arqueologia.

### 6.1 Conteúdo obrigatório do bootstrap
- schema completo + triggers de imutabilidade + índices (incluindo o hotfix de concorrência do chain guard por group/aggregate)
- seeds mínimas:
  - `SYSTEM_TREASURY`
  - entidades base (registry_entities fundamentais)
  - permissões mínimas (role bindings / permissions)

### 6.2 Regra de implementação
Seeds devem ser rastreáveis: ou entram como LedgerEntries iniciais, ou produzem estado equivalente e verificável.



## Volume 7 — Contrato de execução (allowlist + latência + sandbox)

A crítica marca dois pontos: (1) allowlist hard-coded e (2) latência de spawn de sandbox (Docker cold-start).

### 7.1 Allowlist como contrato versionado
- Ações executáveis existem como **ActionSpec**: nome estável, risk_level (L0–L5), needs_approval, limites e schema de params.
- Mudança de allowlist é governança (L4/L5): precisa Pactum/Permit.

### 7.2 Caminho de performance (sem prometer tecnologia)
- Se Docker spawn por job gera latência, o blueprint admite dois caminhos:
  - **pool/warm containers** para reduzir p95
  - **runtime alternativo** (ex.: WASM) para jobs interativos/curtos

### 7.3 Regra
Execução que não consegue provar “comando válido → receipt válido” não é execução UBL.



## Volume 8 — DR/Backup como protocolo (restore é a prova)

A crítica exige: backup explícito + recuperação até ponto temporal conhecido + plano de recovery como condição de operação.

### 8.1 Runbook mínimo (testável)
1) escolher ponto temporal de recuperação
2) restaurar DB + artefatos
3) revalidar integridade do ledger (chain por group)
4) validar observabilidade (trace/metrics)
5) rodar prova de carga: 100+ inserts/s distribuídos em N groups, sem deadlock, credits não negativos, pactum expira sozinho