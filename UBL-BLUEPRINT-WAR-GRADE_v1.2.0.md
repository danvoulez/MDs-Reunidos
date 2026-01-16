# UBL Blueprint — WAR‑Grade (Spec‑First, Projeto Global)
## Universal Business Ledger (UBL) como sistema soberano de execução, prova e responsabilidade

**Versão:** 1.2.0  
**Data:** 2025‑12‑24  
**Status:** FINAL (um documento, narrativa UBL)  
**Fontes (únicas):**
- `UBL-SPEC-001-CLEAN.md` (lei)
- `UBL-SPEC-001-READING-GUIDE.md` (interpretação oficial)
- `ChatGPT-Análise crítica técnica (2).md` (hardening / gargalos / hotfix)
- `UBL WAR.zip` (WAR doctrine + UBL-main: ARCHITECTURE/IMPLEMENTATION)
- `OFFICE-main.zip` (Office UX/UI: frames, handover, dreaming, simulation)

---

## 0. Declaração de Forma (UBL, não manifesto)
Este documento descreve **o projeto UBL** como um sistema que:
1) registra **verdade atômica** em ledger (append‑only),
2) restringe execução por **autoridade e prova**,
3) separa **cognição** (Office/LLM) de **execução** (Runner),
4) opera com **fail‑closed**,
5) é restaurável e observável.

O UBL é o sistema quando ele sobrevive:
- ao idiota honesto (duplicação, retry, rede instável),
- ao idiota maligno (replay, spam, permissão frouxa),
- ao operador cansado (debug sem xamanismo),
- ao desastre (restore provado).

---

## 1. WAR Doctrine (o “GRANDE” do UBL)
### 1.1 Superfície pequena, núcleo grande
superfície pequena**.

### Superfície pequena (o que o humano vê)

*   WhatsApp-like
*   cadeado “UBL Trust”
*   card de aprovação só quando necessário
*   nada de ontology talk, nada de “trajectory”, nada de “TDLN packet” na cara do usuário

* * *

Sobre o seu “Oi”
----------------

Simples assim:

### “Oi” (L0)

*   grava no ledger
*   assina
*   encadeia hash
*   entrega via websocket/stream
*   **zero Pactum**
*   **zero drama**

O usuário não vê nada disso. Só vê “Oi”.

* * *

Pra começar GRANDE amanhã sem pirar
-----------------------------------

Um único alvo (mas de alto calibre):

### **Deliverable: UBL Schema v1 (grande e congelado)**

Só isso. Mas completo.

Inclui:

*   `ubl_entities` (UBL ID)
*   `ubl_ledger` (Ledger)
*   `ubl_channels`
*   `ubl_policy_rules`
*   `ubl_pactum_proposals`
*   `ubl_shadow_nodes`
*   `ubl_wallets` + `ubl_finance_ledger`

E pronto. Sem UI. Sem agentes. Sem migração maluca. Só o **coração**.

Se você me der um “vai”, eu te devolvo em seguida (na mesma conversa) a **lista exata de tabelas + colunas** num padrão consistente `ubl_*`, preservando seus nomes e seu estilo.

## Prompt:
E tem que cair atirando achar defeito em tudo do google e da Aws

## Response:
Perfeito. Essa é a postura certa: **respeito zero por “brand halo”** e **paranoia produtiva**. Só tem um cuidado: “cair atirando” sem método vira ansiedade. Então vamos transformar isso num **protocolo de caça-defeito** que você usa contra Google, AWS, e contra a gente também.

O jeito certo de “achar defeito em tudo”
----------------------------------------

Pensa em 6 perguntas assassinas. Se qualquer uma falhar, você marcou um ponto:

### 1) Quem assina e quem paga o prejuízo?

*   Quando dá merda, **existe um responsável** identificável?
*   Dá pra provar “who did this when

### 1.2 As “8 peças” (lingo UBL)
1️⃣ UBL ENTITY (Identidade)

*   humano
*   agente
*   corp
*   system

Campos obrigatórios:

```
entity_id
type
guardian_id (se agente)
status
created_at
```

Sem isso, **nada escreve**.

* * *

### 2️⃣ UBL LEDGER (A Joia)

Uma única tabela / arquivo / stream lógico.

Campos **fixos** (sua Coca-Cola):

```
entry_id
prev_hash
entity_id
did
this
when
confirmed_by
if_ok
if_doubt
if_not
status
signature
```

Regras:

*   append-only
*   hash encadeado
*   assinatura obrigatória
*   **sem update**
*   **sem delete**
*   **sem migration criativa**

Se falhar aqui → sistema inteiro falhou.

* * *

### 3️⃣ UBL TRUST (View Mental)

Não é tabela.  
É **a forma como tudo é lido**.

Qualquer humano consegue responder:

*   quem fez?
*   quando?
*   isso foi confirmado?
*   por quem?
*   se deu errado, por quê?

Se não responder isso, **não existe**.

* * *

### 4️⃣ UBL POLICY (Sempre ligada, nem sempre bloqueando)

Toda ação passa por policy.

Mas:

*   “Oi” = L0 → passa direto
*   “Enviar externo” = L2/L3 → talvez card
*   “Dinheiro / deletar / mudar agente” = L4/L5 → Pactum obrigatório

👉 **Política sempre executa, mas só aparece quando precisa.**

* * *

### 5️⃣ PACTUM (Aprovação Humana)

*   só quando risco exige
*   card simples
*   passkey
*   assinatura
*   vira ledger entry

Sem UI bonita. Sem drama.  
**Clique → assinatura → efeito**.

* * *

🧨 COMO A GENTE MATA GOOGLE / AWS NA PRÁTICA
--------------------------------------------

### Ataque 1: Estado invisível

*   Nada de cache mágico
*   Nada de retry escondido
*   Tudo vira ledger entry

### Ataque 2: Permissão frouxa

*   Nada de “admin geral”
*   Tudo é escopo explícito
*   Chave vazou? Não adianta sem policy + guardian

### Ataque 3: Integração fake

*   Se não tiver:
    *   teste end-to-end
    *   prova no ledger  
        → **não existe**

### Ataque 4: “Deu pau, apaga”

*   Proibido por arquitetura
*   Se corrompeu, **é prova**
*   Se dói, melhor ainda: mostra verdade

* * *

🥩 O QUE VOCÊ COME AMANHÃ (DE VERDADE)
--------------------------------------

Você **não precisa implementar tudo amanhã**.  
Mas precisa **ter isso escrito, congelado e defendível**.

### Deliverable de guerra (1 dia):

*   Documento: **UBL Core v1 — Frozen**
*   Contém:
    *   Entities
    *   Ledger schema
    *   Policy levels
    *   Pactum flow
    *   Trust view

Com isso você:

*   explica em 5 minutos
*   vende em 1 frase
*   implementa em partes
*   dorme sem medo

* * *

FRASE DE GUERRA (GUARDA ESSA)
------------

**Leitura UBL:** o usuário só vê o “contrato Coca‑Cola”; o sistema é o nervo:
- Entity (quem assina / responde)
- Ledger (joia)
- Trust View (view mental)
- Policy (sempre ligada)
- Pactum (humano quando precisa)
- Permit (token bound, consumível)
- Runner (execução burra)
- Office (cognição governada)

---

## 2. Lei Soberana (SPEC)
### 2.1 Domínios fechados e hash canônico
Hash algorithm: **BLAKE3**
* Input: canonical byte representation
* Output: 32-byte digest, hex-encoded lowercase

No other hash algorithms are permitted for canonical identity.

### 4.4 Domain Separation

To prevent semantic collisions, all hashes MUST use **domain separation**.

Hash construction:

```
hash = BLAKE3( domain_prefix || canonical_bytes )
```

Where:

* `domain_prefix` is a UTF-8 string ending with `:`
* `canonical_bytes` is the canonical serialization of the Atomic Object

### 4.5 Canonical Domains

The following domains are defined and CLOSED:

| Domain | Purpose |
|--------|---------|
| `ubl:event:` | Ledger Events |
| `ubl:permit:` | Authorization tokens |
| `ubl:contract:` | Policies and rules |
| `ubl:artifact:` | External artifacts |
| `ubl:profile:` | Semantic overlays |
| `ubl:receipt:` | Execution results |

Implementations MUST NOT invent new domains at runtime.

New domains require a versioned specification update.

### 4.6 Signature Envelope

Atomic Objects MUST NOT be modified to include signatures.

Signatures MUST be applied using an **external envelope**.

Envelope rules:

* Payload remains unchanged
* Envelope references payload hash
* Signature covers `(domain_prefix + canonical_bytes)`
* Multiple signatures MAY exist for the same payload

This guarantees payload purity and reusability.

### 4.7 Identity Independence

Atomic Objects MUST NOT embed:

* User IDs
* Provider credentials
* Network locations
* Session identifiers

Identity and authority are expressed **outside** the Atomic Object via Profiles.

### 4.8 Referential Integrity

Atom

domains are defined and CLOSED:

| Domain | Purpose |
|--------|---------|
| `ubl:event:` | Ledger Events |
| `ubl:permit:` | Authorization tokens |
| `ubl:contract:` | Policies and rules |
| `ubl:artifact:` | External artifacts |
| `ubl:profile:` | Semantic overlays |
| `ubl:receipt:` | Execution results |

Implementations MUST NOT invent new domains at runtime.

New domains require a versioned specification update.

### 4.6 Signature Envelope

Atomic Objects MUST NOT be modified to include signatures.

Signatures MUST be applied using an **external envelope**.

Envelope rules:

* Payload remains unchanged
* Envelope references payload hash
* Signature covers `(domain_prefix + canonical_bytes)`
* Multiple signatures MAY exist for the same payload

This guarantees payload purity and reusability.

### 4.7 Identity Independence

Atomic Objects MUST NOT embed:

* User IDs
* Provider credentials
* Network locations
* Session identifiers

Identity and authority are expressed **outside** the Atomic Object via Profiles.

### 4.8 Referential Integrity

Atomic Objects MAY reference other Atomic Objects.

Reference rules:

* References MUST be by hash
* References MUST include domain
* No implicit references allowed

Example reference:

```
ubl:event:54d2bb332f...
```

### 4.9 Deterministic Equality

Two Atomic Objects are considered **identical** if and only if:

* Their canonical serialization is byte-identical
* Their domain-separated hashes are identical

Structural similarity without hash equality is insufficient.

### 4.10 Transport Neutrality

Atomic Objects are transport-agnostic.

They MAY be transported via:

* HTTP
* Files
* Message queues
* Offline storage

Transport MUST NOT alter canonical representation.

### 4.11 Minimality Constraint

Atomic Objects MUST contain only:

* Data strictly necessary for their semantic role
* No derived fields
* No cached values
* No presentation metadata

Derived information belongs in projections, not atoms.

### 4.12 Forward Com

### 2.2 Conjunto fechado de eventos e forma do evento
Closed Event Set Invariant

* The system defines a closed set of canonical Events.
* Implementations MUST NOT introduce new core Event types.
* All system behavior MUST be expressible using the canonical Event set.

### 3.6 Authority Attribution Invariant

* Every Execution MUST be attributable to exactly one Office.
* No Execution may occur without an Office context.
* Providers MUST NOT act without an Office assignment.

### 3.7 Separation of Cognition and Execution Invariant

* Planning, reasoning, and proposal generation MUST NOT cause Execution.
* Execution environments MUST NOT perform planning or authorization.
* No component may simultaneously decide and execute.

### 3.8 Intent-Precedes-Execution Invariant

* Every Execution MUST be preceded by a recorded Intent.
* Executions without a prior Intent MUST be rejected.
* Retroactive justification of Execution is forbidden.

### 3.9 Explicit Authorization Invariant

* Executions exceeding minimal risk MUST require explicit authorization.
* Authorization MUST be recorded as a Pactum-derived Permit.
* Implicit or inferred authorization is forbidden.

### 3.10 Fail-Closed Invariant

* All execution systems MUST fail closed.
* In absence of valid authorization, execution MUST NOT occur.
* Network failure, desynchronization, or ambiguity MUST default to rejection.

### 3.11 Provider Replaceability Invariant

* Providers MUST be replaceable without altering historical records.
* System history MUST be attributable to Offices, not Providers.
* Provider identity MUST NOT be embedded as authority.

### 3.12 Offline Validity Inv

MUST contain only:

* Data strictly necessary for their semantic role
* No derived fields
* No cached values
* No presentation metadata

Derived information belongs in projections, not atoms.

### 4.12 Forward Compatibility

Atomic Objects MAY include unknown fields.

Rules:

* Unknown fields MUST be preserved
* Unknown fields MUST NOT affect canonicalization
* Unknown fields MUST NOT alter verification

This allows evolution without breaking history.

---

## 5. CANONICAL EVENTS

This section defines the **only event types** that may exist in the UBL Ledger.

The event model is **closed**, **minimal**, and **irreducible**.

If an action cannot be expressed using these events, it MUST NOT exist in the system.

### 5.1 Event Ontology

An **Event** represents an irreversible fact that occurred in the system.

Events are:

* Immutable
* Append-only
* Totally ordered within a scope
* Cryptographically identifiable

Events do not represent state.  
State is always a **projection** over events.

### 5.2 Event Atomicity

Each event MUST be represented as a single Atomic Object.

Rules:

* One fact = one event
* No partial events
* No compound actions inside a single event

If something has multiple effects, it produces multiple events.

### 5.3 Event Identity

Each event MUST have a canonical hash.

* Domain: `ubl:event:`
* Hash computed from canonical serialization
* Hash is the event's immutable identity

Event IDs are derived, never assigned.

### 5.4 The Four Canonical Events (CLOSED SET)

UBL defines exactly **four** canonical event types.

No additional event types are allowed at the ledger level.

#### 5.4.1 `office.activate`

Represents the assumption of a role by an agent.

Purpose:

* Establishes accountability
* Opens a session of responsibility

Constraints:

* MUST be the first event in any execution sequence
* MUST reference an Office and a Provider
* DOES NOT grant power by itself

Example semantics:

> "Provider X is now acting under Office Y."

#### 5.4.2

**Regra UBL (prática):** tudo que não cabe no evento canônico vira **artefato** (`ubl:artifact:` / `ubl:receipt:` / `ubl:profile:`) e entra no ledger **por hash**.

---

## 3. Núcleo do UBL (o que o projeto *é*)
### 3.1 Ledger canônico (o único lugar de verdade)
O ledger é um store de eventos canônicos. Ele garante:
- ordem total **por aggregate** (não global),
- encadeamento por `prev_hash`,
- identidade do evento por `event_hash = BLAKE3(domain_prefix || canonical_bytes)`.

### 3.2 Chain Guard: concorrência por aggregate/group (hotfix vira lei)
A crítica marca o gargalo do chain guard global: o SELECT do último hash precisa ser **escopado** por aggregate/group para não travar o sistema sob paralelismo.

**UBL‑law:** `prev_hash` é sempre “último hash dentro do mesmo aggregate”.

**Prova:** deadlock‑free em 100 transações paralelas no mesmo DB, em aggregates distintos; e serialização correta dentro do mesmo aggregate.

### 3.3 Event Set fechado (os 4 fatos soberanos)
- `office.activate` (abre responsabilidade)
- `exec.start` (declara compromisso/intent)
- `exec.finish` (ancora resultado)
- `eval.record` (julga sem reescrever história)

---

## 4. Autoridade (Office/Provider/Guardian/Device)
### 4.1 Office é o “sujeito” do sistema
**Atribuição é por Office.** Provider é substituível.

### 4.2 Guardian é responsabilidade legal codificada
Agentes SILICON exigem Guardian (BIO/CORP), enforceado por constraint.

### 4.3 Device é confiança física
Device entra no **Permit** e em perfis/auditoria; não “polui” o evento canônico.

---

## 5. Governança de Execução (Policy → Pactum → Permit)
### 5.1 Policy: função determinística
Policy não “conversa”; policy decide. Saídas:
- `ALLOW_AUTO_PERMIT` (≤ L2)
- `REQUIRE_PERMIT` (L3)
- `REQUIRE_PACTUM` (L4/L5)
- `DENY`

### 5.2 Pactum: aprovação temporal (TTL) sem zumbi
Pactum é obrigatório quando risco soberano exige humano/coletivo.  
Sem TTL enforcement (cron), vira estado zumbi.

### 5.3 Permit: token bound e consumível
Permit é curto, bound e com `jti`.  
**Lei crítica:** anti‑replay persistido (nonce em memória é replay).

---

## 6. Muro de Execução (Command → Runner → Receipt)
### 6.1 CommandEnvelope é artefato assinado
O ledger registra `exec.start` referenciando o hash do comando/plano.  
O comando cruza o muro como artefato assinado.

### 6.2 Runner é executor burro (allowlist)
Runner:
- valida assinatura/permit,
- trava anti‑replay em transação,
- debita credits,
- executa allowlist,
- produz ReceiptEnvelope assinado.

### 6.3 ReceiptEnvelope é artefato (e vira prova no ledger)
`exec.finish` referencia `receipt_hash` (não inventa evento novo).

---

## 7. Economia (Compute Credits) — “dinheiro não pode ser bug”
Underflow é estado proibido:
- `CHECK (balance >= 0)`
- débito atômico: `UPDATE ... WHERE balance >= cost RETURNING`

Circuit breaker é policy, não opinião.

---

## 8. ShadowGraph (input externo sob controle)
Input externo entra via ShadowGraph:
- snapshot + hash
- bindings para TDLN
- verificação em batch (evita I/O explosivo)

---

## 9. Office (LLM UX) — cognição governada
Office define:
- Context Frames (estrutura),
- Narrator (narrativa 1ª pessoa),
- Handover (transferência de sessão),
- Dreaming (consolidação),
- Simulation (ensaio antes de agir),
- Approval UX (Pactum/Permit).

**Defaults (como aparecem no Office doc):**
```ts
// (defaults não encontrados literalmente; revisar Office doc)
```

---

## 10. Observabilidade mínima (que salva)
- `trace_id` end‑to‑end: intent → event → command → receipt
- `/metrics` (Prometheus)
- rate limiting na borda (DDoS/intent spam)

---

## 11. Disaster Recovery (backup que restaura)
DR é parte do UBL. Requisitos:
- basebackup/PITR,
- storage versionado,
- hash do backup,
- restore testado periodicamente,
- prova em `eval.record` referenciando `backup_hash`.

---

## 12. Projeto no Repositório (mapa real, não “powerpoint”)
Trecho do mapa arquitetural do `UBL-main` (da fonte WAR):

```text
├── aggregates/                 # RECONSTRUÇÃO DE ESTADO
│   ├── rehydrators.ts         # Event → State functions
│   ├── wallet-aggregate.ts    # Balance from events
│   ├── loan-aggregate.ts      # Loan status tracking
│   └── trajectory-aggregate.ts # Agent action history
│
├── api/                        # CAMADA DE INTERFACE
│   ├── intent-api.ts          # Intent-driven API
│   ├── http-server.ts         # Express server
│   ├── query-language.ts      # QueryBuilder
│   ├── realtime.ts            # WebSocket + SSE
│   ├── validators.ts          # Input validation
│   ├── errors.ts              # Error types
│   ├── intent-handlers/       # Handler implementations
│   └── intents/
│       └── agent-economy-intents.ts # 1000+ lines of intents
│
├── security/                   # AUTORIZAÇÃO
│   ├── authorization.ts       # ABAC engine
│   ├── authentication.ts      # JWT, API keys
│   ├── policies.ts            # Policy engine
│   ├── hash-chain.ts          # Cryptographic chain
│   ├── replay-prevention.ts   # Anti-replay
│   ├── signatures.ts          # Digital signatures
│   └── audit-integration.ts   # Security audit
│
```

```text
│   └── intents/
│       └── agent-economy-intents.ts # 1000+ lines of intents
│
├── security/                   # AUTORIZAÇÃO
│   ├── authorization.ts       # ABAC engine
│   ├── authentication.ts      # JWT, API keys
│   ├── policies.ts            # Policy engine
│   ├── hash-chain.ts          # Cryptographic chain
│   ├── replay-prevention.ts   # Anti-replay
│   ├── signatures.ts          # Digital signatures
│   └── audit-integration.ts   # Security audit
│
├── economy/                    # SISTEMA ECONÔMICO
│   ├── fitness.ts             # Multi-dimensional fitness scoring
│   ├── guardian-scoring.ts    # Guardian reputation + tiers
│   ├── circuit-breaker.ts     # Market circuit breakers
│   ├── gatekeeper.ts          # Economic gatekeeper
│   ├── guarantee-fund.ts      # Stabilization fund
│   ├── floating-rate.ts       # Dynamic interest rates
│   ├── macroeconomic-bands.ts # Economic bands
│   └── health-monitor.ts      # System health
│
├── enforcement/                # DETECÇÃO DE FRAUDE
```

```text
│
├── store/                      # PERSISTÊNCIA
│   ├── event-store.ts         # In-memory EventStore
│   ├── postgres-event-store.ts # PostgreSQL implementation
│   ├── create-event-store.ts  # Factory
│   ├── event-batcher.ts       # High-frequency batching
│   ├── snapshots.ts           # Temporal snapshots
│   ├── projection-cache.ts    # Read model cache
│   ├── projections-manager.ts # Projection lifecycle
│   └── postgres-schema.sql    # Database schema
│
├── aggregates/                 # RECONSTRUÇÃO DE ESTADO
│   ├── rehydrators.ts         # Event → State functions
```

**Leitura UBL:** API recebe intent, security decide (policy/pactum/permit), store escreve evento canônico, runner executa e devolve receipt.

---

## 13. Plano de Guerra (da crítica, não “roadmap de slide”)
Fase 0 — “Trava de Integridade” (1–2 dias)

**Objetivo:** definir a unidade de encadeamento e eliminar contenção.

*   Decidir **partition key** do Chain Guard: `group_id` (recomendado) ou `sender_did`.
*   Implementar **sequence por partição** (ex: `sequence_id` por group) e `SELECT ... WHERE group_id = NEW.group_id ORDER BY sequence_id DESC LIMIT 1`.
*   Garantir atomicidade sem briga de lock: índice composto (`(group_id, sequence_id DESC)`), e regra clara de “uma chain por conversa/canal”.

**Entrega:** Chain Guard “sharded” e testado com concorrência.

### Fase 1 — “Dinheiro não pode ser bug” (1–2 dias)

**Objetivo:** tornar credits impossíveis de quebrar por race condition.

*   Wallet debit **atômico** (update com condição) + constraint.
    *   Ex: `UPDATE wallets SET balance = balance - cost WHERE id = $1 AND balance >= cost;` e checar `rowcount==1`.
*   Definir o básico do modelo econômico (mínimo viável):
    *   provisionamento: top-up (Stripe pode vir depois, mas a interface já nasce)
    *   treasury: regras simples de redistribuição ou “fee sink” explícito (pra não virar buraco negro silencioso)

**Entrega:** debitar credits sem saldo negativo nem condição de corrida, com trilha no ledger.

### Fase 2 — “Pactum TTL sem zumbi” (meio dia)

**Objetivo:** enforcement real de `EXPIRED`.

*   Escolher mecanismo: **pg\_cron** (se Postgres gerenciado permitir) ou **worker externo** (poller/observer\_bot).
*   Implementar job: marca `PENDING_APPROVAL` vencidos → `EXPIRED` e emite span/entry de auditoria.

**Entrega:** nenhum pactum fica pendurado pra sempre.

### Fase 3 — “Execução com UX humana” (2–4 dias)

**Objetivo:** exec\_code sem cold-start de 2–5s.

*   Escolher caminho:
    *   **Pool de containers** (mais simples, ótimo custo/benefício), ou
    *   **Deno isolate** / **WASM** para exec curta (mais elegante, exige cuidado)
*   Definir SLO: ex. p95 < 250ms para exec curta; p95 < 1.5s para exec pesada.

**Entrega:** primeira versão do sandbox com latência aceitável e trilha auditável.

### Fase 4 — “TDLN Runtime v1” (2–3 dias)

**Objetivo:** validação determinística + loop de correção com limites.

*   Implementar **MAX\_CORRECTION\_ATTEMPTS** (3 é b

---

## 14. Definição final do projeto (uma frase UBL)
**UBL é o sistema onde execução só ocorre quando um Office assume responsabilidade, um Intent é selado em evento canônico, uma autorização válida existe (Permit/Pactum), um Runner allowlisted executa, e um Receipt assinado ancora a realidade — tudo em append‑only, com integridade criptográfica e restore provado.**

---

**FIM (v1.2.0)**
