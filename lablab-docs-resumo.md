# LogLine Discovery Lab — Resumo dos Documentos

> **Objetivo do produto**: acelerar em **10x** a descoberta de medicamentos para **HIV** com **IA conversacional** e um **laboratório computável** baseado em spans, ledger append‑only e automação ponta‑a‑ponta.

## TL;DR (5 pontos)
1. **Produto técnico estável** (Rust 1.70+, múltiplos binários/crates) com **RAG**, **Slack Bot**, **API REST** e **Dashboard**.
2. **Arquitetura unificada**: *Warp* (ledger/rollback), *Fold* (motor científico), *Discovery Workspace* (crates + runners), *Automations* (watchers/schedules) e *Experience Layer* (dashboard/manuscrito).
3. **Workflow**: *subject → protocol → execution → analytics → manuscript*, com mapeamento estruturado para **Postgres** e trilha de auditoria.
4. **Decisão estratégica (01‑Nov‑2025)**: **Estratégia Híbrida** — Academia First + Open Source + Comercial — com **plano de 30 dias** e **roadmap** público.
5. **Operação**: guias de *setup Postgres*, *ingestão*, *scheduling (systemd)* e *deploy Railway* (nuvem + Mac Mini para cargas pesadas).

---

## Arquitetura (snapshot)
- **Runtime Spine (Warp)**: ledger NDJSON com **rollback/checkpoint** e contratos, espelhado em Postgres.
- **Scientific Engine (Fold)**: simulação/analytics (RMSD, energia, estabilidade) e **contratos `.lll`**.
- **Discovery Workspace**: crates como `spans_core`, `span_ingestor`, `folding_runtime`, `structural_similarity`, `digital_twin_bridge`, `causal_engine`, `manuscript_generator` e binários (`hiv_discovery_runner`).
- **Automation Layer**: watchers/schedulers (cron/systemd) e pipelines de ingestão para **LEDGER_PATH** e **DATABASE_URL**.
- **Experience Layer**: **Discovery Dashboard** (Vue/PWA), **Director** (agente conversacional com RAG, REST, Slack) e pipeline de **manuscrito**.

### Fluxo ponta‑a‑ponta
**Subject Initiation → Protocol Design → Input Acquisition → Simulation Execution → Analytics Pass → Manuscript/Publication**, com spans e tabelas espelhadas (`runs.subjects`, `runs.protocols`, `runs.executions`, `raw_spans`, etc.).

---

## Operação & DevEx
- **Postgres**: `createdb logline_discovery` + aplicar `db/migrations/0001_init.sql`.
- **Ingestão**: `.env` com `DATABASE_URL` e `LEDGER_PATH` → `./scripts/ingest_gp41.sh` e `hiv_discovery_runner ingest <span.json>`.
- **Ledger**: `ledger rollback --span-id ...` e `ledger checkpoint --label ...` (marca spans reversos e cria contratos de controle).
- **Folding Contracts**: `hiv_discovery_runner -- fold --contract contracts/... .lll --output ...` com instruções (`rotate`, `clash_check`, `commit`, `rollback`, etc.).
- **Scheduling**: serviços `systemd` (watcher, rotinas) com variáveis no `logline_discovery/.env`.
- **Deploy Railway (Híbrido)**: serviços sempre online (API/Slack, Dashboard, DB, Queue, Notifications, Metrics) + **Mac Mini Workers** (Ollama, simulações, datasets).

---

## Estratégia, Roadmap e Métricas
- **DECISION.md (01‑Nov‑2025)**: **Híbrido** (Academia → Open Source → Comercial).  
- **EXECUTIVE_SUMMARY.md / STRATEGIC_ROADMAP.md**: ativos/gaps, diferenciais (PT‑BR, científico), plano de marketing/funding e metas.  
- **QUICK_REFERENCE.md**: North Star, KPIs (WAU, GitHub Stars, etc.), rituais de atualização.  
- **STATUS.md**: fundação técnica ✅; validação e distribuição em andamento.

---

## Backlog & Ação de 30 dias
- **ACTION_PLAN.md**: polimento de demo, correções críticas, `STATUS.md` vivo, script `demo.sh`, testes em máquina limpa, quick wins de DX.
- **docs/task_backlog.md** + **logline_discovery/docs/task_backlog.md**: fases concluídas (plumbing) e próximas (automação, dashboard Vue/PWA, dados ao vivo, SSE/WebSocket, acessibilidade).
- **AGENTS.md**: personalidade do agente, guidelines de comunicação/cientificidade, comportamento técnico.

---

## Propostas & Notas
- **LLM Unificado** (`logline_discovery/docs/llm-unified-architecture.md`): *Unified Provider*, *Fallback Chain*, *Type‑Safe Streaming*, *Cost‑aware* e *cache* multi‑camadas, inspirados no Vercel AI SDK 5.
- **Digital Twin Bridge**: reconciliação físico↔digital com tipos `TwinObservation`, `TwinComparison` e spans de divergência.
- **HIV Landscape 2025**: placeholder para curadoria científica.

---

## Mapa dos Principais Docs (uma linha cada)


---

## Riscos & Atenções
- **Alguns placeholders** (p.ex., dashboard Vue/PWA e cadernos) ainda pendentes/incompletos.
- **Observabilidade/Job System** em progresso (OpenTelemetry, fila, retry/backoff).
- **Operação multi‑ambiente** (Railway ↔ Mac Mini) requer alinhamento de variáveis, tempo‑limite e segurança (tokens, HTTPS).

## Próximos 7 dias (sugestão objetiva)
1. Fechar **script `demo.sh`** com pipeline ponta‑a‑ponta.
2. Publicar **STATUS.md** atualizado e checklist de bugs priorizados.
3. Subir **API/Slack** no Railway + túnel seguro para Mac Mini.
4. Ativar watcher `systemd` e validar ingestão real (gp41).
5. Implementar **/executions/{id}** no dashboard e um **SpanCard** funcional.
6. Instrumentar **OpenTelemetry** básico (request, queue, fold).
7. Escrever **HOWTO.md** curto para novos contribuidores (5 min to first success).

—
*Gerado automaticamente a partir dos arquivos enviados (Nov 2025).*
