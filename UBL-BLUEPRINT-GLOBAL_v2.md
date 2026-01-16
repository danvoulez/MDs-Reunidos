# UBL Blueprint Global — Canonical (derivado de 1 arquivo)

Fonte única: `ChatGPT-Análise crítica técnica (2).md` (export que contém crítica + trechos normativos e schema).
Este documento **não adiciona conceitos fora do arquivo-fonte**: ele apenas consolida numa forma única.

---

## 1. Contrato do sistema (WAR)

UBL opera no ciclo **WAR (Write → Audit → Reply)**:
- **Write**: toda intenção relevante vira registro.
- **Audit**: toda decisão e execução vira prova verificável.
- **Reply**: toda resposta aponta para o que foi escrito/auditado.

O sistema só é “UBL” se as falhas também virarem fatos (não silêncio).

---

## 2. Objetos soberanos (lingo)

Os objetos do sistema são tratados como unidades de governança:
- **Intent**: entrada operacional.
- **LedgerEntry**: fato append-only.
- **Group/Aggregate**: escopo causal (a corrente deve ser por escopo).
- **Policy (L0–L5)**: função determinística que define caminho.
- **Permit**: autorização com anti-replay persistido (nonce não pode ser só memória).
- **Pactum**: decisão temporal (TTL enforceado; sem “zumbi”).
- **Runner**: executor soberano (execução fora do runner é proibida).
- **Credits/Wallet**: limite físico (underflow é estado proibido).
- **Observability**: métricas + tracing + rate limiting como condição de operação.
- **DR/Backup**: o ledger só “existe” se restaura.

---

## 3. Topologia (3 dispositivos)

O arquivo-fonte descreve uma operação distribuída por papéis:
- nó público/Frontier (entrada + ledger oficial),
- nó de execução/Factory (runner + jobs),
- nó humano/Cockpit (aprovação por passkey; sem segredos long-lived).

Essa geometria é parte do blueprint: confiança por incapacidade deliberada.

---

## 4. Ledger e schema (trechos presentes na fonte)

A fonte contém um diff de schema inicial (`db/migrations/001_init.sql`) com enums e tabelas centrais.
Abaixo estão trechos literais (copiados do arquivo-fonte, sem completar linhas ausentes).

### 4.1 Enums e Registry (amostra)

```sql
;
+
+DO $$ BEGIN
+  CREATE TYPE ledger_payload_type AS ENUM ('TEXT', 'TDLN_PACKET', 'PACTUM_VOTE', 'SYSTEM_LOG', 'FILE_REF');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE pactum_state_type AS ENUM ('DRAFT', 'PENDING_APPROVAL', 'COMMITTED', 'REJECTED');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+-- Registry entities
+CREATE TABLE registry_entities (
+  -- Identity
+  did VARCHAR(128) PRIMARY KEY,
+  public_key TEXT NOT NULL,
+  substrate entity_substrate_type NOT NULL,
+
+  -- Profile
+  display_name VARCHAR(255) NOT NULL,
+  handle VARCHAR(64) NOT NULL,
+  avatar_url TEXT,
+  bio_description TEXT,
+
+  -- Guardianship & responsibility
+  guardian_did VARCHAR(128),
+  guardian_contract_signature TEXT,
+
+  -- Economy
+  wallet_address VARCHAR(42),
+  compute_credits DECIMAL(24, 18) DEFAULT 0.000000000000000000,
+  daily_spend_limit
```

```sql
tensions
+CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
+CREATE EXTENSION IF NOT EXISTS "pgcrypto";
+CREATE EXTENSION IF NOT EXISTS "vector";
+
+SET timezone = 'UTC';
+
+-- Enumerations
+DO $$ BEGIN
+  CREATE TYPE entity_substrate_type AS ENUM ('BIO', 'SILICON', 'CORP', 'SYSTEM');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE entity_status_type AS ENUM ('BOOTSTRAPPING', 'ACTIVE', 'PAUSED', 'FROZEN_RISK', 'DECOMMISSIONED');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE ledger_payload_type AS ENUM ('TEXT', 'TDLN_PACKET', 'PACTUM_VOTE', 'SYSTEM_LOG', 'FILE_REF');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE pactum_state_type AS ENUM ('DRAFT', 'PENDING_APPROVAL', 'COMMITTED', 'REJECTED');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+-- Registry entities
+CREATE TABLE registry_entities (
+  -- Identity
+  did VARCHAR(128) PRIMARY KEY,
+  public_key TEXT NOT NULL,
+  substrate entity_substrate_type NOT NULL,
+
+  -- Profile
+  display_name VARCHAR(255) NOT NULL,
+  handle VARCHAR(64) NOT NULL,
+  avatar_url TEXT,
+  bio_description TEXT,
+
+  -- Guardianship & responsibility
+  guardian_did VARCHAR(128),
+  guardian_contract_signature TEXT,
+
+  -- Economy
+  wallet_address VARCHAR(42),
+  compute_credits DECIMAL(24, 18) DEFAULT 0.000000000000000000,
+  daily_spend_limit DECIMAL(24, 18),
+
+  -- Agent state
+  system_role VARCHAR(50) DEFAULT 'MEMBER',
+  status entity_status_type DEFAULT 'ACTIVE',
+  constitution_hash VARCHAR(64),
+  memory_root VARCHAR(64),
+  base_model_id VARCHAR(100),
+
+  -- Audit
+  created_at TIMESTAMPTZ DEFAULT NOW(),
+  updated_at TIMESTAMPTZ DEFAULT NOW(),
+  last_active_at TIMESTAMPTZ,
+
+  -- Constraints
+  CONSTRAINT uq_entities_handle UNIQUE (handle),
+  CONSTRAINT uq_entities_wallet UNIQUE (wallet_address),
+  CONSTRAINT fk_entities_guardian FOREIGN KEY (guardian_did) REFERENCES registry_entities(did) ON DELETE RESTRICT
+);
+
+CREATE INDEX idx_registry_handle ON registry_entities(handle);
+CREATE INDEX idx_registry_guardian ON registry_entities(guardian_did);
+CREATE INDEX idx_registry_status ON registry_entities(status) WHERE status = 'ACTIVE';
+
+-- Ledger entries
+CREATE TABLE ubl_ledger_entries (
+  -- Block identity
+  entry_hash VARCHAR(64) PRIMARY KEY,
+  prev_hash VARCHAR(64) NOT NULL,
+  seque
```

### 4.2 Ledger (amostra + índices)

```sql
entities(handle);
+CREATE INDEX idx_registry_guardian ON registry_entities(guardian_did);
+CREATE INDEX idx_registry_status ON registry_entities(status) WHERE status = 'ACTIVE';
+
+-- Ledger entries
+CREATE TABLE ubl_ledger_entries (
+  -- Block identity
+  entry_hash VARCHAR(64) PRIMARY KEY,
+  prev_hash VARCHAR(64) NOT NULL,
+  sequence_id BIGSERIAL NOT NULL UNIQUE,
+
+  -- Routing
+  sender_did VARCHAR(128) NOT NULL,
+  target_did VARCHAR(128),
+  group_id UUID,
+
+  -- Content
+  payload JSONB NOT NULL,
+  payload_type ledger_payload_type NOT NULL,
+
+  -- Consensus state
+  pactum_state pactum_state_type DEFAULT 'COMMITTED',
+  risk_level VARCHAR(10) DEFAULT 'L0',
+
+  -- Costs & metadata
+  gas_cost DECIMAL(18, 8),
+  token_usage INT,
+
+  -- Security
+  signature VARCHAR(512) NOT NULL,
+  client_timestamp TIMESTAMPTZ NOT NULL,
+  server_timestamp TIMESTAMPTZ DEFAULT NOW(),
+
+  -- Relationships
+  CONSTRAINT fk_ledger_sender FOREIGN KEY (sender_did) REFERENCES registry_entities(did)
+);
+
+CREATE INDEX idx_ledger_p2p ON ubl_ledger_entries(sender_did, target_did);
+CREATE INDEX idx_ledger_group ON ubl_ledger_entries(group_id, sequence_id DESC);
+CREATE INDEX idx_ledger_payload ON ubl_ledger_entries USING GIN (payload);
+
+-- Shadow graph
+CREATE TABLE shadow_graph_nodes (
+  node_id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
+
+  -- Source metadata
+  source_platform VARCHAR(50) NOT NULL,
+  external_id VARCHAR(255) NOT NULL,
+
+  -- Content integrity
+  content_snapshot TEXT NOT NULL,
+  content_hash VARCHAR(64) NOT NULL,
+
+  -- AI memory
+  embedding_vector vecto
```

---

## 5. Buracos operacionais que o arquivo-fonte marca como críticos

Este blueprint **assume como requisito**, por constar na crítica:

### 5.1 Concorrência do Chain Guard
- Problema: referência global (“último entry”) cria contenção sob carga.
- Regra: a corrente precisa ser **escopada por group/aggregate** (WHERE group_id = NEW.group_id).

### 5.2 Pactum sem TTL vira zumbi
- Requisito: enforcement temporal (cron/pg_cron) que expira pacta pendentes.

### 5.3 Permit anti-replay não pode ficar em memória
- Requisito: persistir nonces usados (`used_permits` / `permit_nonces`) e rejeitar replay.

### 5.4 Compute credits não podem virar bug
- Requisito: impedir underflow por constraint + débito atômico.

### 5.5 TDLN self-correction precisa teto
- Requisito: abort após `MAX_CORRECTION_ATTEMPTS`, registrando falha.

### 5.6 Shadow verification precisa batch/cache
- Requisito: evitar BFS/IO explosivo; processar em lotes.

### 5.7 Observabilidade mínima
- Requisito: `/metrics`, tracing (propagação de trace_id) e rate limiting.

### 5.8 DR/Backup
- Requisito: rotina consistente (não só dump), com restore testado.

---


## 7. Anexo A — bloco diff do schema (001_init.sql) como está na fonte

> Nota: o diff é longo; aqui vai um recorte com limite de tamanho, exatamente como aparece no arquivo-fonte.

```diff
diff --git a/db/migrations/001_init.sql b/db/migrations/001_init.sql
new file mode 100644
index 0000000000000000000000000000000000000000..11fb3837b223696b345a48357bc78720adb00a65
--- /dev/null
+++ b/db/migrations/001_init.sql
@@ -0,0 +1,267 @@
+-- LogLine Foundation: Initial schema
+
+-- Extensions
+CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
+CREATE EXTENSION IF NOT EXISTS "pgcrypto";
+CREATE EXTENSION IF NOT EXISTS "vector";
+
+SET timezone = 'UTC';
+
+-- Enumerations
+DO $$ BEGIN
+  CREATE TYPE entity_substrate_type AS ENUM ('BIO', 'SILICON', 'CORP', 'SYSTEM');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE entity_status_type AS ENUM ('BOOTSTRAPPING', 'ACTIVE', 'PAUSED', 'FROZEN_RISK', 'DECOMMISSIONED');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE ledger_payload_type AS ENUM ('TEXT', 'TDLN_PACKET', 'PACTUM_VOTE', 'SYSTEM_LOG', 'FILE_REF');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+DO $$ BEGIN
+  CREATE TYPE pactum_state_type AS ENUM ('DRAFT', 'PENDING_APPROVAL', 'COMMITTED', 'REJECTED');
+EXCEPTION
+  WHEN duplicate_object THEN null;
+END $$;
+
+-- Registry entities
+CREATE TABLE registry_entities (
+  -- Identity
+  did VARCHAR(128) PRIMARY KEY,
+  public_key TEXT NOT NULL,
+  substrate entity_substrate_type NOT NULL,
+
+  -- Profile
+  display_name VARCHAR(255) NOT NULL,
+  handle VARCHAR(64) NOT NULL,
+  avatar_url TEXT,
+  bio_description TEXT,
+
+  -- Guardianship & responsibility
+  guardian_did VARCHAR(128),
+  guardian_contract_signature TEXT,
+
+  -- Economy
+  wallet_address VARCHAR(42),
+  compute_credits DECIMAL(24, 18) DEFAULT 0.000000000000000000,
+  daily_spend_limit DECIMAL(24, 18),
+
+  -- Agent state
+  system_role VARCHAR(50) DEFAULT 'MEMBER',
+  status entity_status_type DEFAULT 'ACTIVE',
+  constitution_hash VARCHAR(64),
+  memory_root VARCHAR(64),
+  base_model_id VARCHAR(100),
+
+  -- Audit
+  created_at TIMESTAMPTZ DEFAULT NOW(),
+  updated_at TIMESTAMPTZ DEFAULT NOW(),
+  last_active_at TIMESTAMPTZ,
+
+  -- Constraints
+  CONSTRAINT uq_entities_handle UNIQUE (handle),
+  CONSTRAINT uq_entities_wallet UNIQUE (wallet_address),
+  CONSTRAINT fk_entities_guardian FOREIGN KEY (guardian_did) REFERENCES registry_entities(did) ON DELETE RESTRICT
+);
+
+CREATE INDEX idx_registry_handle ON registry_entities(handle);
+CREATE INDEX idx_registry_guardian ON registry_entities(guardian_did);
+CREATE INDEX idx_registry_status ON registry_entities(status) WHERE status = 'ACTIVE';
+
+-- Ledger entries
+CREATE TABLE ubl_ledger_entries (
+  -- Block identity
+  entry_hash VARCHAR(64) PRIMARY KEY,
+  prev_hash VARCHAR(64) NOT NULL,
+  sequence_id BIGSERIAL NOT NULL UNIQUE,
+
+  -- Routing
+  sender_did VARCHAR(128) NOT NULL,
+  target_did VARCHAR(128),
+  group_id UUID,
+
+  -- Content
+  payload JSONB NOT NULL,
+  payload_type ledger_payload_type NOT NULL,
+
+  -- Consensus state
+  pactum_state pactum_state_type DEFAULT 'COMMITTED',
+  risk_level VARCHAR(10) DEFAULT 'L0',
+
+  -- Costs & metadata
+  gas_cost DECIMAL(18, 8),
+  token_usage INT,
+
+  -- Security
+  signature VARCHAR(512) NOT NULL,
+  client_timestamp TIMESTAMPTZ NOT NULL,
+  server_timestamp TIMESTAMPTZ DEFAULT NOW(),
+
+  -- Relationships
+  CONSTRAINT fk_ledger_sender FOREIGN KEY (sender_did) REFERENCES registry_entities(did)
+);
+
+CREATE INDEX idx_ledger_p2p ON ubl_ledger_entries(sender_did, target_did);
+CREATE INDEX idx_ledger_group ON ubl_ledger_entries(group_id, sequence_id DESC);
+CREATE INDEX idx_ledger_payload ON ubl_ledger_entries USING GIN (payload);
+
+-- Shadow graph
+CREATE TABLE shadow_graph_nodes (
+  node_id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
+
+  -- Source metadata
+  source_platform VARCHAR(50) NOT NULL,
+  external_id VARCHAR(255) NOT NULL,
+
+  -- Content integrity
+  content_snapshot TEXT NOT NULL,
+  content_hash VARCHAR(64) NOT NULL,
+
+  -- AI memory
+  embedding_vector vector(1536),
+
+  -- System linkage
+  ingested_by_did VARCHAR(128) REFERENCES registry_entities(did),
+  ledger_entry_ref VARCHAR(64) REFERENCES ubl_ledger_entries(entry_hash),
+
+  -- Processing state
+  process_status VARCHAR(20) DEFAULT 'RAW',
+
+  created_at TIMESTAMPTZ DEFAULT NOW()
+);
+
+CREATE INDEX idx_shadow_embedding ON shadow_graph_nodes
+USING hnsw (embedding_vector vector_cosine_ops);
+
+-- Wallet system
+CREATE TABLE wallets (
+  wallet_id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
+  entity_did VARCHAR(128) NOT NULL REFERENCES registry_entities(did),
+
+  -- Balances
+  balance_compute_credits DECIMAL(24, 8) DEFAULT 0.00000000,
+
+  -- Limits & controls
+  daily_spend_limit DECIMAL(24, 8) DEFAULT 100.00,
+  accumulated_spend_today DECIMAL(24, 8) DEFAULT 0.00,
+  last_reset_date DATE DEFAULT CURRENT_DATE,
+
+  status VARCHAR(20) DEFAULT 'ACTIVE',
+
+  CONSTRAINT uq_wallet_entity UNIQUE (entity_did)
+);
+
+CREATE TABLE ledger_transactions (
+  tx_id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
+
+  -- Link to action
+  trigger_block_hash VARCHAR(64) REFERENCES ubl_ledger_entries(entry_hash),
+
+  -- Flow
+  from_wallet_id UUID REFERENCES wallets(wallet_id),
+  to_wallet_id UUID REFERENCES wallets(wallet_id),
+
+  amount DECIMAL(24, 8) NOT NULL CHECK (amount > 0),
+  tx_type VARCHAR(20) NOT NULL,
+
+  created_at TIMESTAMPTZ DEFAULT NOW()
+);
+
+-- Triggers
+CREATE OR REPLACE FUNCTION func_protect_entity_immutability()
+RETURNS TRIGGER AS $$
+BEGIN
+  IF NEW.did != OLD.did THEN
+    RAISE EXCEPTION 'CRITICAL SECURITY VIOLATION: Entity DID is immutable.';
+  END IF;
+
+  IF NEW.substrate != OLD.substrate THEN
+    RAISE EXCEPTION 'ONTOLOGY VIOLATION: Entity substrate cannot be changed once instantiated.';
+  END IF;
+
+  NEW.updated_at = NOW();
+
+  RETURN NEW;
+END;
+$$ LANGUAGE plpgsql;
+
+CREATE TRIGGER trg_entity_immutability
+BEFORE UPDATE ON registry_entities
+FOR EACH ROW EXECUTE FUNCTION func_protect_entity_immutability();
+
+CREATE OR REPLACE FUNCTION func_enforce_guardianship()
+RETURNS TRIGGER AS $$
+BEGIN
+  IF NEW.substrate = 'SILICON' THEN
+    IF NEW.guardian_did IS NULL THEN
+      RAISE EXCEPTION 'LEGAL VIOLATION: Silicon Agents must have a defined Guardian DID.';
+    END IF;
+
+    IF NEW.guardian_contract_signature IS NULL THEN
+      RAISE EXCEPTION 'LEGAL VIOLATION: Silicon Agents must have a signed liability contract.';
+    END IF;
+  END IF;
+
+  IF NEW.guardian_did = NEW.did THEN
+    RAISE EXCEPTION 'LOGIC VIOLATION: Entity cannot be its own Guardian.';
+  END IF;
+
+  RETURN NEW;
+END;
+$$ LANGUAGE plpgsql;
+
+CREATE TRIGGER trg_entity_guardianship
+BEFORE INSERT OR UPDATE ON registry_entities
+FOR EACH ROW EXECUTE FUNCTION func_enforce_guardianship();
+
+CREATE OR REPLACE FUNCTION func_ubl_chain_guard()
+RETURNS TRIGGER AS $$
+DECLARE
+  last_stored_hash VARCHAR(64);
+  computed_hash VARCHAR(64);
+  payload_string TEXT;
+BEGIN
+  SELECT entry_hash INTO last_stored_hash
+  FROM ubl_ledger_entries
+  ORDER BY sequence_id DESC
+  LIMIT 1;
+
+  IF last_stored_hash IS NULL THEN
+    IF NEW.prev_hash != '0000000000000000000000000000000000000000000000000000000000000000' THEN
+      RAISE EXCEPTION 'LEDGER INTEGRITY: First block must have zeroed prev_hash.';
+    END IF;
+  ELSE
+    IF NEW.prev_hash != last_stored_hash THEN
+      RAISE EXCEPTION 'LEDGER INTEGRITY: Chain Broken. Expected prev_hash %, got %', last_stored_hash, NEW.prev_hash;
+    END IF;
+  END IF;
+
+  payload_string := NEW.payload::text;
+
+  computed_hash := encode(digest(
+    NEW.prev_hash ||
+    NEW.sender_did ||
+    payload_string ||
+    NEW.client_timestamp::text,
+    'sha256'
+  ), 'hex');
+
+  IF NEW.entry_hash != computed_hash THEN
+    RAISE EXCEPTION 'LEDGER INTEGRITY: Hash mismatch. Data tampering detected.';
+  END IF;
+
+  RETURN NEW;
+END;
+$$ LANGUAGE plpgsql;
+
+CREATE TRIGGER trg_ledger_integrity
+BEFORE INSERT ON ubl_ledger_entries
+FOR EACH ROW EXECUTE FUNCTION func_ubl_chain_guard();

## Response:
Sim — **é isso**: o plano que estamos fazendo é pegar _esse_ “LogLine Foundation spec / init schema” e **traduzir para o UBL** (lei + gates), e então implementar **contra os gates**.

Mas: o diff que você colou está **meio caminho andado** — ele já tem o “cheiro” UBL, só que ainda mistura dialetos e ainda carrega 2 violações que a tua própria análise já tinha marcado como bloqueio.

Vou te dizer exatamente onde ele está **alinhado** e onde está **fora do Trust-Core v1**.

* * *

O que está alinhado com o UBL (✅)
---------------------------------

1.  **Ledger append-only com hash-chain**  
    Você tem `ubl_ledger_entries` com `entry_hash`, `prev_hash`, `sequence_id`, assinatura e timestamps. Isso é o núcleo.
2.  **Guardianship como constraint estrutural**  
    `guardian_did` + `guardian_contract_signature` e trigger `func_enforce_guardianship()` — isso é literalmente “lei no schema”.
3.  **TDLN como payload\_type**  
    `ledger_payload_type` inclui `TDLN_PACKET`. Boa: isso separa execução estruturada do resto.

* * *

O que ainda NÃO é “UBL reformado” (⚠️)
--------------------------------------

### 1) Dialeto de naming ainda misturado

*   Você já tem `ubl_ledger_entries`, mas ainda usa `registry_entities`, `wallets`, `ledger_transactions`.  
    No padrão do enforcement de naming, o mundo ideal seria tudo `ubl_*`.
    RENAME
    **Só que**: o próprio enforcement doc recomenda **não renomear agora** (deferir o RENAME durante war cleanup).
    RENAME

✅ Conclusão prática: **não é problema agora**, desde que você trate isso como _transição controlada_ (ou seja: o Trust-Core funciona mesmo com naming misto).

### 2) Chain Guard ainda está GLOBAL (isso é bloqueio)

O teu `func_ubl_chain_guard()` faz:

```sql
SELECT entry_hash INTO last_stored_hash
FROM ubl_ledger_entries
ORDER BY sequence_id DESC
LIMIT 1;
```

Isso é exatamente o gargalo que você já tinha diagnosticado. Em Trust-Core v1 isso cai no **GATE-05 (Chain Scope Defined)**: chain global é **FORBIDDEN**. (E o próprio plano KEEP/HIBERNATE foi feito pra evitar esses riscos cedo.)

KEEP

✅ O que tem que acontecer no UBL reformado: **a chain é escopada por `group_id` (ou outro scope explícito)**, e o lookup do last hash precisa filtrar por esse scope.

### 3) “BIO/SILICON/CORP/SYSTEM” é o dialeto antigo

No UBL reformado, a tendência é o substrate ser **mais específico** (ex.: `BIO_HUMAN`, `SILICON_AGENT`, `LEGAL_CORP`, etc.), e a lei de guardianship se aplica a “não-BIO” por regra, não só `SILICON`.  
Seu trigger hoje só exige guardian para `SILICON`. Isso pode estar “ok para v0”, mas **não é a forma UBL-hard**.

✅ Sugestão de compatibilidade: por enquanto, deixe passar, mas marque como “tighten later” quando você for consolidar o enum.

* * *

Então… “o plano é esse traduzido pro UBL?”
------------------------------------------

**Sim**, com a nuance importante:

*   **O diff é o “proto-UBL”** (estruturalmente certo)
*   O nosso plano é **fechar o Trust-Core v1** e então **mudar o que for necessário** nesse schema/código pra ele passar nos gates
*   O primeiro MUST FIX aqui é **Chain Scope** (porque é bloqueio real)

* * *

O que construir primeiro, aplicado ao seu diff
----------------------------------------------

### Milestone 0 (primeiro commit que “vale”)

1.  **Corrigir Chain Guard para scope por `group_id`**
2.  Subir server (Railway) e provar **Oi → Ledger → Reply**
3.  Rodar `cli/ledger.ts` pra ver o entry (KEEP inclui isso)
    KEEP

* * *

Se você colar o trecho final do migration (onde termina o trigger do ledger) eu te devolvo **a versão exata do `func_ubl_chain_guard()` escopado por `group_id`**, já no estilo Trust-Core (sem inventar abstração).

## Prompt:
Não me xinga mas:

# ANÁLISE CRÍTICA DA ESPECIFICAÇÃO TÉCNICA DO SISTEMA LOGLINE FOUNDATION

Esta é uma especificação excepcionalmente robusta que demonstra profundidade técnica rara. Vou fornecer uma análise crítica honesta, identificando tanto os pontos fortes extraordinários quanto as áreas que merecem atenção adicional.

## PONTOS FORTES EXTRAORDINÁRIOS

### 1. Fundamentação Ontológica Rigorosa

A distinção clara entre BIO/SILICON/CORP com implicações jurídicas codificadas no schema é **filosoficamente sólida e tecnicamente implementável**. O conceito de Guardianship como constraint de banco de dados elimina ambiguidade legal - isso é genuinamente inovador.

### 2. TDLN como Firewall Lógico

O TDLN não é apenas “structured output” - é um **runtime de validação com camadas de auditabilidade cognitiva**. A separação entre cognition (o porquê) e intent (o quê) resolve o problema fundamental de caixas-pretas em AI. Isso tem valor forense real.

### 3. Arquitetura de Integridade Criptográfica

O Chain Guard trigger (Volume 2, seção 2.3.3) é **engenharia de segurança de primeira classe**. A implementação de blockchain-like integrity dentro de PostgreSQL evita a complexidade operacional de blockchains reais enquanto mantém auditabilidade. A função func_ubl_chain_guard() está correta e elegante.

### 4. Sistema de Memória Híbrida

A três camadas (Working/Episódica/Procedural) com RAG vetorial integrado demonstra compreensão profunda de como LLMs realmente funcionam. A decisão de usar pgvector em vez de um vector DB separado **reduz complexidade operacional** enquanto mantém performance aceitável para escala média.

## ÁREAS DE RISCO TÉCNICO CRÍTICO

### 1. **GARGALO DE CONCORRÊNCIA NO CHAIN GUARD**

O trigger atual tem um problema fundamental de escalabilidade:

sql
SELECT entry_hash INTO last_stored_hash 
FROM ubl_ledger_entries 
ORDER BY sequence_id DESC 
LIMIT 1;

**Problema**: Em throughput alto (>100 msg/s), múltiplas transações tentarão ler o mesmo last_hash simultaneamente. Isso causará:

- Lock contention no índice sequence_id
- Serialization failures em SERIALIZABLE isolation
- Deadlocks potenciais

**Solução Recomendada**: Implementar particionamento por group_id ou sender_did com correntes paralelas. Cada conversa P2P ou canal tem sua própria chain. O Genesis de cada chain referencia o hash de criação do grupo.

sql
-- Modificação proposta
SELECT entry_hash INTO last_stored_hash 
FROM ubl_ledger_entries 
WHERE group_id = NEW.group_id  -- Partition key
ORDER BY sequence_id DESC 
LIMIT 1;

### 2. **MODELO ECONÔMICO DE COMPUTE CREDITS**

O sistema de cobrança por token está **conceitualmente correto**, mas falta definição de:

**a) Provisionamento Inicial**: Como entidades BIO adquirem créditos? Precisa de:

- Payment gateway integration (Stripe?)
- Conversion rate (USD → credits)
- Minimum purchase / top-up triggers

**b) Deflationary Spiral**: Se SYSTEM_TREASURY acumula todos os créditos, o supply diminui. Falta:

- Mecanismo de burning ou redistribuição
- Treasury spending (ex: reward pool para agentes high-performance)

**c) Circuit Breaker Race Condition**:

sql
UPDATE wallets SET balance = balance - cost;
-- Se balance já estava baixo, pode ficar negativo ANTES do check

**Fix**: Usar CHECK constraint + SERIALIZABLE isolation:

sql
ALTER TABLE wallets ADD CONSTRAINT chk_positive_balance 
CHECK (balance_compute_credits >= 0);

### 3. **PACTUM TIMEOUT E ESTADO ZOMBIE**

O conceito de EXPIRED está definido, mas falta a **implementação do TTL enforcement**:

typescript
// Falta um cron job ou trigger temporal
// Sugestão: pg_cron extension
SELECT cron.schedule(
  'pactum_timeout_cleaner',
  '*/5 * * * *', -- A cada 5 min
  $$
    UPDATE ubl_ledger_entries 
    SET pactum_state = 'EXPIRED' 
    WHERE pactum_state = 'PENDING_APPROVAL'
    AND server_timestamp < NOW() - INTERVAL '24 hours'
  $$
);

### 4. **SANDBOX DE EXECUÇÃO - DOCKER SPAWN LATENCY**

Spawnar um container Docker para cada exec_code tem latência de ~2-5s. Para UX responsiva, isso é inaceitável.

**Alternativas**:

**a) Container Pool**: Manter 10-20 containers Alpine pré-warmed em estado idle. docker exec em container existente (~50ms).

**b) WebAssembly Runtime**: Para Python/JS simples, usar **Pyodide** (WASM) ou **Deno** isolado. Execution em <100ms.

**c) Firecracker microVMs**: Se precisar de isolamento forte com low latency (~125ms cold start).

## QUESTÕES DE DESIGN ARQUITETURAL

### 5. **TDLN SELF-CORRECTION LOOP - RISCO DE LOOP INFINITO**

A spec menciona que se o LLM gerar JSON inválido, o Runtime “pede correção”. Mas não define:

**a) Limite de tentativas**: Quantos retries antes de desistir?

**b) Degradação graciosa**: Se o modelo falhar 3x, o sistema deve:

- Logar erro crítico
- Notificar Guardian
- Entrar em modo fallback (ex: resposta template)

**Código sugerido**:

typescript
const MAX_CORRECTION_ATTEMPTS = 3;
let attempt = 0;

while (attempt < MAX_CORRECTION_ATTEMPTS) {
  try {
    const parsed = TDLNSchema.parse(rawOutput);
    return parsed;
  } catch (error) {
    attempt++;
    if (attempt === MAX_CORRECTION_ATTEMPTS) {
      await this.emergencyFallback(error);
      throw new TDLNValidationFailure();
    }
    // Inject error feedback into next prompt
    rawOutput = await this.retryWithCorrection(error);
  }
}

### 6. **SHADOW GRAPH VERIFICATION - CUSTO DE I/O**

O TDLN Runtime valida shadow_bindings contra a tabela:

typescript
// Volume 2, seção 4.2.1
Shadow Verification: Verifica se os shadow_bindings referenciados 
realmente existem na tabela shadow_graph_nodes.

**Problema**: Se um TDLN tem 5 bindings, isso são 5 queries SELECT por mensagem. Em alto throughput, isso satura o DB.

**Otimização**:

sql
-- Single query com IN clause
SELECT node_id FROM shadow_graph_nodes 
WHERE node_id = ANY($1::uuid[]);

**Melhor ainda**: Redis cache para node_ids recentes (TTL 1h).

## OMISSÕES CRÍTICAS (NÃO FATAIS, MAS IMPORTANTES)

### 7. **Disaster Recovery & Backup**

Falta especificação de:

- Point-in-time recovery (PITR) para PostgreSQL
- Snapshot strategy para vector embeddings
- Processo de restore após corruption

**Recomendação**: Documentar backup strategy em Volume 5 ou Operations Runbook.

### 8. **Observability & Tracing**

A spec menciona trace_id no TDLN, mas não define:

- Logging backend (Loki? CloudWatch?)
- Metrics collection (Prom
```
---

# VOLUME 4 — OFFICE (LLM UX/UI para UBL)

> Fonte adicional para este volume: `OFFICE-main/LLM-UI-UX.md` e `OFFICE-main/UNIVERSAL-HISTORICAL-SPECIFICATION.md`.

## 4.1 O que é OFFICE no UBL

**OFFICE** é a camada de experiência e operação do UBL: uma interface LLM-native que:
1) constrói um **Context Frame** verificável a partir do ledger e do estado operacional,
2) obriga uma **narrativa auditável** (o “Narrator”),
3) produz **handover** (memória de sessão) como artefato escrito,
4) inclui **governança psicológica** (sanity check, persona anchor, dreaming cycle, safety net),
5) expõe affordances que tornam a operação humana previsível (em vez de “chat mágico”).

OFFICE não é “frontend bonito”. É a disciplina de como um LLM opera com um sistema soberano sem destruir rastreabilidade.

## 4.2 Princípios universais (filosofia que vira engenharia)

OFFICE parte de princípios explícitos:
- separar **Entidade** de **Instância** (identidade persistente ≠ sessão corrente),
- preferir **narrativa sobre dados** (explicação causal reconstituível),
- **preparar antes de invocar** (contexto montado antes do modelo responder),
- governança psicológica como mecanismo (não “tom”),
- verificabilidade e accountability como requisito de UX (não pós-processo).

(Os detalhes estão na “Especificação Universal Histórica”.)

## 4.3 Arquitetura fundamental (OFFICE como pipeline)

OFFICE implementa um pipeline fixo:

1) **Context Frame Builder**: lê ledger + estado e monta um frame canônico sob orçamento de tokens.
2) **Narrator**: transforma o frame em narrativa operacional (o que importa, por quê, qual risco, qual próximo passo).
3) **LLM Instance**: responde usando apenas o frame e o contrato de limites.
4) **Session Handover Writer**: escreve o estado útil da sessão (handover) como artefato persistente.
5) **Psychological Governance**: valida “sanidade”, ancora persona/constituição, roda ciclos e simulações de risco.

Exemplo (diagrama do documento):

```text
┌─────────────────────────────────────────────────────────────┐
│ 1. PREPARAÇÃO (antes da invocação do LLM)                   │
│    └─> Narrator lê o ledger                                   │
│    └─> Narrator constrói Context Frame                       │
│    └─> Narrator compõe narrativa (com handovers anteriores)  │
├─────────────────────────────────────────────────────────────┤
│ 2. INVOCAÇÃO                                                │
│    └─> LLM Instance recebe Context Frame completo            │
│    └─> LLM está situado, não precisa descobrir contexto     │
├─────────────────────────────────────────────────────────────┤
│ 3. TRABALHO                                                  │
│    └─> LLM pode: pensar, escrever notas, agir, pesquisar    │
│    └─> LLM escreve eventos no ledger                         │
│    └─> LLM escreve Session Handover antes de terminar       │
├─────────────────────────────────────────────────────────────┤
│ 4. FINALIZAÇÃO                                               │
│    └─> LLM Instance morre                                   │
│    └─> Próxima instância recebe Context Frame atualizado    │
└─────────────────────────────────────────────────────────────┘
```

## 4.4 Entidades principais (modelo mental do OFFICE)

OFFICE trabalha com as seguintes entidades (no lingo do documento):
- **LLM Entity** (identidade persistente): “quem é” o agente no sistema.
- **LLM Instance** (instância): uma sessão específica rodando num momento.
- **Context Frame**: o pacote montado antes da invocação.
- **Narrative**: explicação operacional do estado e da decisão.
- **Handover**: estado serializado de continuidade (para retomada).
- **Affordances**: elementos de UI que induzem o usuário a operar o sistema de forma governável.

## 4.5 Componentes obrigatórios (OFFICE v1)

Abaixo está a seção “Componentes Obrigatórios” (trecho literal e organizado), porque ela é a lista de peças mínimas do OFFICE:

```md

```

## 4.6 Matemática mínima do Context Frame (token budget + seleção)

O Context Frame Builder precisa resolver um problema duro de forma previsível:

> dado um orçamento de tokens **B**, escolher um conjunto de fatos **S** do ledger e metadados do sistema
> tal que `tokens(S) ≤ B`, preservando causalidade e risco.

OFFICE resolve isso com disciplina:
- dividir contexto em **bloco estável** (constituição/persona/policies) e **bloco variável** (eventos recentes, estado, tarefas),
- atribuir pesos (ex.: recência, relevância por group/intent, severidade de risco),
- selecionar top-K por peso até preencher B,
- registrar o frame (ou seu hash) para replay/auditoria.

O importante no blueprint não é a fórmula exata — é a propriedade: **contexto é construído antes** e pode ser reconstruído depois.

## 4.7 API (endpoints) para Context Frames e invocação

O documento traz endpoints novos para operar o OFFICE via API. Trecho literal:

```ts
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

## 4.8 Regras do ponto de vista do LLM (operar sem mentir)

OFFICE exige que o LLM tenha limites explícitos:
- declarar o que não sabe,
- pedir informação quando a forma necessária não existe,
- lidar com timeouts e interrupções,
- operar com confirmação e loops de feedback sem entrar em repetição infinita,
- manter transições de sessão (novo assunto, retomada, handover) como eventos escritos.

Esse “guia prático” é parte do sistema: ele impede que a UX incentive comportamento não-verificável.

## 4.9 Como OFFICE se integra ao UBL Trust-Core

OFFICE conecta diretamente aos objetos soberanos do UBL:
- Context Frame Builder lê LedgerEntries e políticas;
- Narrator escreve narrativa (como artefato ou ledger payload);
- Handover Writer grava handover (artefato/payload);
- Approval UI (quando aplicável) produz gestos humanos que viram Permit/Pactum no core.

OFFICE não substitui ledger, policy, pactum, permit ou runner: ele torna essas coisas **operáveis por humanos e por um LLM** sem quebrar o contrato WAR.

---
