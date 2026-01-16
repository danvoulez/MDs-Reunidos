# UBL Blueprint Global — FINAL
## Universal Business Ledger (UBL) + Office (LLM UX) — Sistema Completo Integrado

**Versão:** 1.0.1  
**Data:** 2025-12-24  
**Status:** FINAL (single-file, implementável)  
**Fontes (únicas):**
- `ChatGPT-Análise crítica técnica (2).md` (crítica técnica completa; prioridades de risco e lacunas)
- `OFFICE-main.zip` → `LLM-UI-UX.md` + `UNIVERSAL-HISTORICAL-SPECIFICATION.md` (Office UX/UI)

> Nota de honestidade: sempre que este blueprint precisar escolher entre duas implementações possíveis (ex.: hash no DB vs hash no app), o texto marca como **CHOICE**. Isso evita “parecer spec” quando é decisão.

---

## Sumário
1. Contrato e Invariantes
2. Modelo Ontológico (Entidades, Guardiões, Offices, Providers)
3. Ledger (Event Sourcing) e Chain Guard
4. Evento Canônico vs Payload Infra
5. TDLN Runtime (com teto de autocorreção)
6. Policy L0–L5 (função determinística)
7. Permit (anti-replay persistido)
8. Pactum (TTL sem zumbi)
9. Runner e Execução (muro Command→Receipt)
10. Economia e Credits (underflow impossível + circuit breaker)
11. ShadowGraph (ingestão + verificação em batch)
12. Office (LLM UX/UI): Context Frames, Handover, Dreaming, Simulation
13. Observabilidade e Rate Limiting (mínimo que salva)
14. Disaster Recovery (backup que restaura)
15. Bootstrap SQL (seeds mínimas coerentes)
16. Repositório: KEEP / CUT (contorno institucional)

---

# 1) Contrato e Invariantes

UBL é um sistema que transforma **intenção** em **história verificável** e história verificável em **execução governada**.

**Leis não-negociáveis (derivadas da crítica e do Office):**
- Append-only no ledger (sem UPDATE/DELETE em eventos aceitos)
- Canonical representation (JSON determinístico para hash/assinatura)
- Intent precede execução (toda execução tem antecedente registrado)
- Autorização explícita obrigatória para risco > L2
- Fail-closed (falha bloqueia; não “cai pra default allow”)
- Separação: cognição/planejamento ≠ execução
- O sistema só “existe” se for observável e restaurável

---

# 2) Modelo Ontológico

## 2.1 Entidades e substratos

Entidade é qualquer ator capaz de produzir assinatura verificável e iniciar transação no ledger.

```sql
CREATE TYPE entity_substrate_type AS ENUM ('BIO', 'SILICON', 'CORP', 'SYSTEM');
CREATE TYPE entity_status_type AS ENUM ('BOOTSTRAPPING', 'ACTIVE', 'PAUSED', 'FROZEN_RISK', 'DECOMMISSIONED');

CREATE TABLE registry_entities (
  did               VARCHAR(128) PRIMARY KEY,
  public_key        TEXT NOT NULL,
  substrate         entity_substrate_type NOT NULL,
  display_name      VARCHAR(255) NOT NULL,
  handle            VARCHAR(64) NOT NULL,

  guardian_did      VARCHAR(128),
  guardian_contract_signature TEXT,

  wallet_id         UUID,
  daily_spend_limit DECIMAL(24, 8),

  system_role       VARCHAR(50) DEFAULT 'MEMBER',
  status            entity_status_type DEFAULT 'ACTIVE',

  constitution_hash VARCHAR(64),
  memory_root       VARCHAR(64),
  base_model_id     VARCHAR(100),

  created_at        TIMESTAMPTZ DEFAULT NOW(),
  updated_at        TIMESTAMPTZ DEFAULT NOW(),
  last_active_at    TIMESTAMPTZ,

  CONSTRAINT uq_entities_handle UNIQUE (handle),
  CONSTRAINT fk_entities_guardian
    FOREIGN KEY (guardian_did) REFERENCES registry_entities(did) ON DELETE RESTRICT
);
```

**Guardianship (lei):** SILICON exige guardião (não pode ser auto-guardião).

```sql
CREATE OR REPLACE FUNCTION func_enforce_guardianship()
RETURNS TRIGGER AS $$
BEGIN
  IF NEW.substrate = 'SILICON' THEN
    IF NEW.guardian_did IS NULL THEN
      RAISE EXCEPTION 'LEGAL VIOLATION: Silicon Agents must have a defined Guardian DID.';
    END IF;
    IF NEW.guardian_contract_signature IS NULL THEN
      RAISE EXCEPTION 'LEGAL VIOLATION: Silicon Agents must have a signed liability contract.';
    END IF;
  END IF;

  IF NEW.guardian_did = NEW.did THEN
    RAISE EXCEPTION 'LOGIC VIOLATION: Entity cannot be its own Guardian.';
  END IF;

  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_entity_guardianship
BEFORE INSERT OR UPDATE ON registry_entities
FOR EACH ROW EXECUTE FUNCTION func_enforce_guardianship();
```

---

## 2.2 Office vs Provider (autoridade)

**Office** = posição formal de responsabilidade (auditoria e atribuição).  
**Provider** = executor substituível (LLM, humano, binário). Provider não tem autoridade inerente.

### 2.2.1 Schema mínimo implementável

```sql
CREATE TYPE office_status_type AS ENUM ('ACTIVE','SUSPENDED','RETIRED');

CREATE TABLE offices (
  office_id        TEXT PRIMARY KEY,
  display_name     TEXT NOT NULL,
  authority_scope  JSONB NOT NULL,
  status           office_status_type NOT NULL DEFAULT 'ACTIVE',
  created_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE office_sessions (
  session_id     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  office_id      TEXT NOT NULL REFERENCES offices(office_id),
  provider_did   VARCHAR(128) NOT NULL REFERENCES registry_entities(did),
  activated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
  deactivated_at TIMESTAMPTZ,
  activation_entry_hash CHAR(64) UNIQUE,
  CONSTRAINT chk_session_closed CHECK (deactivated_at IS NULL OR deactivated_at >= activated_at)
);

CREATE INDEX idx_office_sessions_active ON office_sessions(office_id)
WHERE deactivated_at IS NULL;
```

---

# 3) Ledger e Chain Guard

## 3.1 Tabela do ledger

**CHOICE:** manter `global_seq` opcional para paginação global e auditoria, sem destruir concorrência por group.

```sql
CREATE TYPE ledger_payload_type AS ENUM ('TEXT','TDLN_PACKET','PACTUM_VOTE','SYSTEM_LOG','FILE_REF','RECEIPT');

CREATE TABLE ubl_ledger_entries (
  entry_id      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  global_seq    BIGSERIAL,
  group_id      TEXT NOT NULL,
  sequence_id   BIGINT NOT NULL,
  payload_type  ledger_payload_type NOT NULL,
  payload       JSONB NOT NULL,
  prev_hash     CHAR(64) NOT NULL,
  entry_hash    CHAR(64) NOT NULL,
  actor_id      VARCHAR(128),
  office_id     TEXT,
  office_session_id UUID,
  trace_id      TEXT,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),

  CONSTRAINT uq_group_seq UNIQUE (group_id, sequence_id),
  CONSTRAINT uq_entry_hash UNIQUE (entry_hash),
  CONSTRAINT fk_actor FOREIGN KEY (actor_id) REFERENCES registry_entities(did),
  CONSTRAINT fk_office FOREIGN KEY (office_id) REFERENCES offices(office_id),
  CONSTRAINT fk_office_session FOREIGN KEY (office_session_id) REFERENCES office_sessions(session_id)
);

CREATE INDEX idx_group_seq ON ubl_ledger_entries(group_id, sequence_id);
CREATE INDEX idx_actor_time ON ubl_ledger_entries(actor_id, created_at);
CREATE INDEX idx_trace ON ubl_ledger_entries(trace_id);
```

## 3.2 Chain Guard (concorrência por group)

A crítica sinaliza que o gargalo vem de chain guard global. A lei é:

> `prev_hash` deve referenciar o último hash **dentro do mesmo group**.

### 3.2.1 Trigger mínimo (encadeamento + contiguidade)
**CHOICE recomendada (robusta):** DB valida encadeamento; hash canônico é calculado no app (JSON Atomic). Assim você não depende de `payload::text` nem de formatação de timestamp do Postgres.

```sql
CREATE OR REPLACE FUNCTION func_ubl_chain_guard_prev_only()
RETURNS TRIGGER AS $$
DECLARE
  last_hash CHAR(64);
  last_seq  BIGINT;
BEGIN
  SELECT entry_hash, sequence_id
  INTO last_hash, last_seq
  FROM ubl_ledger_entries
  WHERE group_id = NEW.group_id
  ORDER BY sequence_id DESC
  LIMIT 1;

  IF last_hash IS NULL THEN
    IF NEW.prev_hash <> repeat('0', 64) THEN
      RAISE EXCEPTION 'LEDGER INTEGRITY: genesis prev_hash must be zeros';
    END IF;
    IF NEW.sequence_id <> 1 THEN
      RAISE EXCEPTION 'LEDGER INTEGRITY: genesis sequence_id must be 1';
    END IF;
  ELSE
    IF NEW.prev_hash <> last_hash THEN
      RAISE EXCEPTION 'LEDGER INTEGRITY: chain broken (expected %, got %)', last_hash, NEW.prev_hash;
    END IF;
    IF NEW.sequence_id <> last_seq + 1 THEN
      RAISE EXCEPTION 'LEDGER INTEGRITY: non-contiguous sequence_id';
    END IF;
  END IF;

  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_chain_guard
BEFORE INSERT ON ubl_ledger_entries
FOR EACH ROW EXECUTE FUNCTION func_ubl_chain_guard_prev_only();
```

---

# 4) Event Set Canônico vs Payload Infra

## 4.1 Exec Layer (fechado): 4 eventos canônicos
- `office.activate`
- `exec.start`
- `exec.finish`
- `eval.record`

## 4.2 Infra/Audit Layer (extensível)
Payloads como `SYSTEM_LOG`, `FILE_REF`, `RECEIPT` existem para observabilidade/auditoria e **sempre** devem referenciar a execução canônica quando aplicável (ex.: `RECEIPT` referencia `exec.start`).

---

# 5) TDLN Runtime (com teto)

TDLN é a fronteira tipada entre cognição e execução. A crítica exige teto de autocorreção e registro de falha.

```ts
const MAX_CORRECTION_ATTEMPTS = 3;

async function validateTDLN(raw: string, attempt = 0): Promise<TDLNPacket> {
  if (attempt >= MAX_CORRECTION_ATTEMPTS) {
    // registrar falha como fato (SYSTEM_LOG + trace_id)
    throw new Error("TDLN validation failed after maximum attempts");
  }
  try {
    return TDLNSchema.parse(JSON.parse(raw));
  } catch (err) {
    const corrected = await llm.correctTDLN(raw, err);
    return validateTDLN(corrected, attempt + 1);
  }
}
```

---

# 6) Policy L0–L5

Policy é função determinística que escolhe:
- auto-permit (L0–L2, se permitido)
- require permit (L3)
- require pactum (L4–L5)
- deny

(Implementação conforme seu texto canônico — não repito aqui.)

---

# 7) Permit (anti-replay persistido)

A crítica é explícita: nonce só em memória = replay.

```sql
CREATE TABLE permit_nonces (
  jti       CHAR(64) PRIMARY KEY,
  used_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
  expires_at TIMESTAMPTZ
);
```

---

# 8) Pactum (TTL sem zumbi)

```sql
CREATE TABLE pacta (
  pactum_id     UUID PRIMARY KEY,
  subject_hash  CHAR(64) NOT NULL,
  quorum        INT NOT NULL,
  decision      TEXT CHECK (decision IN ('APPROVE','REJECT')),
  expires_at    TIMESTAMPTZ NOT NULL,
  signed_at     TIMESTAMPTZ DEFAULT now(),
  pactum_state  TEXT CHECK (pactum_state IN ('PENDING','EXPIRED','USED'))
);

CREATE EXTENSION IF NOT EXISTS pg_cron;

SELECT cron.schedule(
  'pactum-expiry-cleaner',
  '*/5 * * * *',
  $$
  UPDATE pacta
  SET pactum_state = 'EXPIRED'
  WHERE pactum_state = 'PENDING'
    AND expires_at < now();
  $$
);
```

---

# 9) Runner e Execução (muro)

## 9.1 CommandEnvelope → ReceiptEnvelope
(Conforme a forma canônica do seu texto — não repito aqui.)

## 9.2 Executor daemon (poll/cursor)
A crítica pede reduzir latência de cold-start: **CHOICE**:
- pool de containers (pré-aquecidos)
- runtime WASM (quando aplicável)
- híbrido (pool + fallback)

---

# 10) Economia e Credits

**Underflow proibido** + **débito atômico**.

```sql
CREATE TABLE wallets (
  wallet_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  entity_did VARCHAR(128) NOT NULL REFERENCES registry_entities(did),
  balance_compute_credits DECIMAL(24,8) NOT NULL DEFAULT 0.0,
  daily_spend_limit DECIMAL(24,8),
  status VARCHAR(20) DEFAULT 'ACTIVE',
  CONSTRAINT uq_wallet_entity UNIQUE (entity_did),
  CONSTRAINT chk_non_negative_credits CHECK (balance_compute_credits >= 0)
);
```

Débito:
```sql
UPDATE wallets
SET balance_compute_credits = balance_compute_credits - $cost
WHERE entity_did = $actor_id
  AND balance_compute_credits >= $cost
RETURNING balance_compute_credits;
```

Receipts econômicos (para circuit breaker):
```sql
CREATE TABLE exec_receipts (
  receipt_id   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  actor_id     VARCHAR(128) NOT NULL REFERENCES registry_entities(did),
  office_id    TEXT REFERENCES offices(office_id),
  group_id     TEXT NOT NULL,
  action_name  TEXT NOT NULL,
  cost_credits DECIMAL(24,8) NOT NULL CHECK (cost_credits >= 0),
  status       TEXT NOT NULL CHECK (status IN ('SUCCESS','FAILURE')),
  created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
  receipt_entry_hash CHAR(64) UNIQUE
);
CREATE INDEX idx_exec_receipts_actor_time ON exec_receipts(actor_id, created_at);
```

---

# 11) ShadowGraph (ingestão + verificação em batch)

Se usar embeddings, declarar extensão:

```sql
CREATE EXTENSION IF NOT EXISTS vector;
```

Cursor de verificação (batch):
```sql
CREATE TABLE shadow_verify_cursors (
  cursor_id TEXT PRIMARY KEY,
  last_node_id UUID,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

---

# 12) Office (LLM UX/UI)

Office define a experiência do “trabalhador LLM” de forma governável:
- Context Frame Builder (estrutura)
- Narrator (narrativa 1ª pessoa)
- Handover Writer (transferência entre instâncias)
- Sanity Check (higiene emocional/factual)
- Dreaming (consolidação assíncrona)
- Simulation policy (pré-execução em sandbox)

## 12.1 Defaults (literais do Office)
Abaixo, trechos do Office doc para defaults (copiados do arquivo do zip; não inventados):

```ts
DEFAULT_MEMORY_STRATEGY: MemoryStrategy = {
  recentEvents: {
    count: 20,
    maxAge: { amount: 7, unit: 'days' },
  },
  synthesizedPeriods: {
    enabled: true,
    maxSummaries: 3,  // last 3 weeks sintetizadas
  },
  bookmarkedEvents: {
    enabled: true,
    maxCount: 10,
  },
  baseline: {
    enabled: true,
    maxAge: { amount: 30, unit: 'days' },
  },
};

// ============================================================================
// TOKEN MANAGEMENT (DECISÃO #10)
// ============================================================================

export interface TokenQuota {
  readonly entity_id: EntityId;
  readonly daily_limit: number;      // tokens por dia
  readonly per_session_limit: number; // tokens por sessão
  readonly used_today: number;
  readonly resets_at: Timestamp;
}

export interface TokenBudget {
  readonly total: number;
  readonly allocated: {
    readonly narrative: number;      // ~1700
    readonly system_prompt: number;  // ~500
    readonly response: number;       // ~2000
    readonly buffer: number;         // ~800
  };
}

// ============================================================================
// CONSTITUTION (DECISÃO #5)
// =========
```

```ts
DEFAULT_DREAMER_CONFIG: DreamerConfig = {
  model: 'claude-sonnet-4',  // default: mesmo modelo
  temperature: 0.3,
  max_tokens: 4000,
};

// ============================================================================
// SIMULATION (DECISÃO #6)
// ============================================================================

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

export const DEFAULT_SIMULATION_POLICY: SimulationPolicy = {
  required_if: {
    risk_score_above: 0.7,
    action_types: [
      'terminate_agreement',
      'escalate_to_arbitration',
      'declare_b
```

```ts
DEFAULT_SIMULATION_POLICY: SimulationPolicy = {
  required_if: {
    risk_score_above: 0.7,
    action_types: [
      'terminate_agreement',
      'escalate_to_arbitration',
      'declare_breach',
    ],
  },
  recommended_if: {
    risk_score_above: 0.5,
    first_time_action: true,
  },
  skip_if: {
    risk_score_below: 0.3,
    action_types: [
      'query',
      'write_note',
      'bookmark',
      'flag',
    ],
  },
};

// ============================================================================
// INTEGRATION (DECISÃO #8)
// ============================================================================

export interface SessionConfig {
  readonly useContextFrame?: boolean; // default: false (feature flag)
  readonly entityId: EntityId;
  readonly sessionType?: SessionType;
  readonly sessionMode?: SessionMode;
}

// ============================================================================
// IDENTITY - "Who am I?"
// ============================================================================

export interface Identity {
  /** My unique identifier in UBL */
  readonly entity_id: EntityId;
  
  /** My cryptographic identity */
  readonly keys: {
    readonly signing:
```

---

# 13) Observabilidade e Rate Limiting

A crítica exige visibilidade mínima e proteção contra spam/DDoS.

Métricas mínimas (`/metrics`) + `trace_id` propagado end-to-end.
Rate limiting: **contrato de infra** (Redis obrigatório se usar koa-ratelimit driver redis).

---

# 14) Disaster Recovery (backup que restaura)

Requisito: basebackup (ou PITR) + versionamento + hash + restore testado por cron.
O blueprint define interface S3-compatível (MinIO/S3), sem amarrar fornecedor.

---

# 15) Bootstrap SQL (seeds coerentes)

```sql
-- Office raiz
INSERT INTO offices (office_id, display_name, authority_scope)
VALUES (
  'office:system:root',
  'System Root Office',
  '{"realm":"primordial","permissions":["*:*"]}'::jsonb
);

-- Entidade sistema (tesouraria) deve existir em registry_entities antes
INSERT INTO wallets (entity_did, balance_compute_credits, status)
VALUES ('did:system:treasury', 1000000.00000000, 'ACTIVE')
ON CONFLICT (entity_did) DO NOTHING;
```

---

# 16) KEEP / CUT (contorno)

KEEP: core, runner, db, cli, docs, infra  
CUT: dist, node_modules, archived, experimentos fora do Trust-Core

---

## FIM (v1.0.1 FINAL)
O UBL está definido por:
- objetos soberanos (ledger/policy/permit/pactum/runner/wallet/office),
- invariantes (fail-closed, canonical, intent-before-exec),
- e mecanismos inevitáveis (anti-replay persistido, TTL enforcer, underflow impossível, observabilidade, DR).

