# LogLine Observer - Arquitetura & Roadmap

## Arquitetura Detalhada

### 1. Camada de Ingestão

```
┌─────────────────────────────────────┐
│   LogLine Backend                   │
│   (1.6MB TypeScript/NestJS)         │
└────────────┬────────────────────────┘
             │
             ↓ (JSON✯Atomic, assinado)
┌─────────────────────────────────────┐
│   REST API (logline-observer-api)   │
│   POST /spans (batch support)       │
│   POST /import/ndjson               │
└────────────┬────────────────────────┘
             │
             ↓ (HttpIncomingMessage + JSON parsing)
┌─────────────────────────────────────┐
│   JsonAtomicObserver                │
│   .appendSignedSpan()               │
└────────────┬────────────────────────┘
             │
             ↓ (sync)
        Verificação Criptográfica
        ├─ BLAKE3 hash canonical JSON
        ├─ Ed25519 signature verify
        ├─ Public key lookup (by domain)
        └─ Hash chain check (integrity)
             │
             ↓ (se OK)
┌─────────────────────────────────────┐
│   Ledger (append-only NDJSON)       │
│   [ span-1 ]                        │
│   [ span-2 ]                        │
│   [ span-N ]                        │
└─────────────────────────────────────┘
```

### 2. Camada de Processamento

```
┌──────────────────────────────────────────────────────┐
│        Após append ao ledger                         │
└──────────────────────────────────────────────────────┘
         │
         ├─ Extração de Métricas (automática)
         │  ├─ Counter: span_total{type}
         │  ├─ Gauge: cpu%, memory (se presentes)
         │  ├─ Histogram: duration ms
         │  └─ Custom: via body._metrics
         │
         ├─ Aplicação de Políticas
         │  ├─ Match: (span) => boolean
         │  ├─ Action: (span) => Promise<void>
         │  ├─ Auditoria: rastro em observabilidade
         │  └─ Async safe (try-catch, retry)
         │
         ├─ Emissão de Eventos
         │  ├─ 'span': novo span adicionado
         │  ├─ 'verification_failed': crypto error
         │  ├─ 'policy_error': execução de policy falhou
         │  └─ 'warning': public key não registrada
         │
         └─ Cache Invalidation
            └─ Limpar agregações relacionadas
```

### 3. Camada de Queries (Simétrica)

```
┌────────────────────────────────────────────────────┐
│   LogLine Studio / Ferramentas Externas            │
└──────────────┬───────────────────────────────────┘
               │
      ┌────────┼────────┬──────────┐
      ↓        ↓        ↓          ↓
   Query    Metrics  Tracing    Export
   ────     ──────   ───────     ──────

Query: GET /query?type=...&traceId=...
├─ Filtra ledger por tipo
├─ Filtra por domain
├─ Filtra por traceId (traces distribuídos)
├─ Filtra por timeRange
└─ Retorna: { count, spans[] }

Metrics: GET /metrics/prometheus (ou agregações)
├─ Lê ledger, extrai valores numéricos
├─ Agrupa por labels
├─ Formata como Prometheus text format
├─ Exporta como JSON também
└─ Cache automático se frequente

Tracing: GET /trace/:traceId
├─ Query ledger por traceId
├─ Ordena por timestamp
├─ Constrói DAG (parent-child relations)
├─ Calcula latência total
└─ Retorna timeline interativa

Export: GET /export/ndjson (ou /export/json)
├─ Serializa todo ledger
├─ Inclui signatures para verificação
├─ NDJSON é replicável (rsync, git, S3)
└─ Pode ser importado em outro Observer
```

### 4. Camada de Armazenamento

```
┌─────────────────────────────────────┐
│   Memory (Ledger)                   │
│   Array<JsonAtomicSpan>             │
│   Tipicamente: <1GB para 1M spans   │
│   Hot path: últimas 24-48h          │
└─────────────────────────────────────┘
         ↓ (persist periodically)
┌─────────────────────────────────────┐
│   NDJSON Files (Archiving)          │
│   ledger-2025-01-15.ndjson          │
│   ledger-2025-01-14.ndjson          │
│   ...                               │
│   (compressível com gzip)           │
└─────────────────────────────────────┘
         ↓ (backup)
┌─────────────────────────────────────┐
│   Cold Storage                      │
│   S3, GCS, Azure Blob, etc          │
│   Para auditoria compliance         │
└─────────────────────────────────────┘
```

### 5. Integração com LogLine Studio

```
┌─────────────────────────────┐
│   LogLine Studio            │
│   (Frontend)                │
└──────────┬──────────────────┘
           │
           ├─ GET /health (keep-alive)
           ├─ GET /stats (dashboard)
           │
           ├─ GET /query?type=... (tabela)
           ├─ GET /trace/:traceId (timeline)
           │
           ├─ GET /metrics/prometheus (Grafana-like)
           ├─ GET /metrics/aggregations (charts)
           │
           └─ GET /export/ndjson (download auditoria)
                    │
                    ↓
           LogLine Observer API
                    │
                    ├─ Valida criptografia
                    ├─ Filtra ledger
                    ├─ Agrega dados
                    └─ Serializa resposta
```

## Fluxo de Dados Completo

```
┌──────────────────────────────────────────────────────────────┐
│ FASE 1: GERAÇÃO                                              │
│ LogLine LLM Agent executa ação                               │
│ → Gera evento (decideiu aprovar transação, por ex)           │
│ → Cria JsonAtomicSpan { id, type, body, meta }              │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 2: ASSINATURA                                           │
│ JSON✯Atomic.signSpan(span, privateKey)                      │
│ → BLAKE3 hash canonical JSON                                 │
│ → Ed25519 signature of hash                                  │
│ → Retorna: SignedSpan { ...span, signature: {...} }         │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 3: TRANSMISSÃO                                          │
│ POST /spans com SignedSpan (JSON)                            │
│ Content-Type: application/json                               │
│ Authorization: Bearer API_KEY (opcional)                     │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 4: VERIFICAÇÃO                                          │
│ JsonAtomicObserver.appendSignedSpan()                        │
│ 1. Parse JSON → SignedSpan                                   │
│ 2. Lookup publicKey (by domain)                              │
│ 3. Verify signature (Ed25519)                                │
│ 4. Check hash mismatch                                       │
│ 5. Se falha: throw error, emit 'verification_failed'        │
│ 6. Se OK: continua                                           │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 5: APPEND                                               │
│ ledger.push(span)                                            │
│ Memory append-only                                           │
│ NDJSON serializable                                          │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 6: PROCESSAMENTO                                        │
│ Automático:                                                  │
│ 1. Extract metrics (counters, gauges, histograms)           │
│ 2. Apply policies (match + action)                          │
│ 3. Emit events (span, policy_executed, etc)                 │
│ 4. Invalidate related caches                                │
│ 5. Return verification result ao cliente                    │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 7: CONSULTORIA                                          │
│ Studio/Ferramentas externas consultam:                       │
│ GET /query?traceId=...                                       │
│ GET /metrics/prometheus                                      │
│ GET /export/ndjson (para replicação)                        │
│ GET /verify (para verificar integridade)                    │
└────────────────┬─────────────────────────────────────────────┘
                 │
┌────────────────▼─────────────────────────────────────────────┐
│ FASE 8: VISUALIZAÇÃO                                         │
│ LogLine Studio recebe dados do Observer                      │
│ Trata como "deitados" — agnósticos:                         │
│ - Como métricas (Prometheus-like)                            │
│ - Como traces (Jaeger-like)                                  │
│ - Como logs (estruturados)                                   │
│ - Como auditoria (verificável)                              │
│ Tudo é o **mesmo objeto**                                   │
└──────────────────────────────────────────────────────────────┘
```

## Roadmap

### V1.0 (Atual) ✅
- [x] Core LogLineObserver (append, query, aggregate)
- [x] JsonAtomicObserver (Ed25519, BLAKE3 integration)
- [x] Políticas computáveis
- [x] REST API básica
- [x] NDJSON export/import
- [x] Métricas automáticas
- [x] Documentação completa

### V1.1 (Próximo Mês)
- [ ] Índices automáticos
  - [ ] Index por traceId (O(1) lookups)
  - [ ] Index por type (cache hit optimization)
  - [ ] Index por domain (multi-tenant)
- [ ] Compressão automática
  - [ ] NDJSON gzip (80% menor)
  - [ ] Aged data archiving (>30 dias → cold storage)
- [ ] Partição por time
  - [ ] Ledger por hora automaticamente
  - [ ] Rotation policy (max 7 dias hot)

### V1.2 (6 Semanas)
- [ ] Streaming WebSocket
  - [ ] Cliente conecta, recebe spans em tempo real
  - [ ] Push metrics/aggregations
- [ ] Multi-tenant
  - [ ] Tenant isolamento (RBAC)
  - [ ] Quota por tenant
  - [ ] Public key per tenant
- [ ] Integração nativa
  - [ ] OpenTelemetry sink (recebe spans OT)
  - [ ] Prometheus scrape endpoint (não precisa chamar API)
  - [ ] Jaeger gRPC (ingestion)

### V1.3 (2 Meses)
- [ ] Dashboard Grafana built-in
  - [ ] Datasource plugin
  - [ ] Exemplo de dashboards (APM, errors, latency)
- [ ] Export to external
  - [ ] Datadog API
  - [ ] Honeycomb
  - [ ] NewRelic
- [ ] Clustering
  - [ ] Multi-observer setup
  - [ ] Ledger replication (consensus-free, CRDT?)
  - [ ] Load balancer

### V2.0 (4 Meses)
- [ ] LLM Decision Tracing
  - [ ] Prompt versioning
  - [ ] Model versioning
  - [ ] Decision audit trail
  - [ ] Confidence scoring
- [ ] Compliance Modules
  - [ ] SOC2 report generator
  - [ ] GDPR data export/deletion
  - [ ] ISO27001 audit trail
  - [ ] LGPD compliance
- [ ] Alerting
  - [ ] Rule-based (Prometheus-like)
  - [ ] Policy-based (built-in)
  - [ ] Integração Slack, PagerDuty, etc

## Escalabilidade

### Volumes

| Spans/dia | RAM | Storage (7d) | Storage (90d) |
|-----------|-----|--------------|---------------|
| 100K     | 100MB | 700MB | 8.4GB |
| 1M       | 1GB | 7GB | 84GB |
| 10M      | 10GB | 70GB | 840GB |
| 100M     | 100GB | 700GB | 8.4TB |

### Estratégia por Volume

**< 1M spans/dia:**
- Single Observer instance
- In-memory ledger (RAM)
- Daily NDJSON export (S3)
- No indexing needed

**1M - 10M spans/dia:**
- Sharding por domain
- Hot ledger (2-3 dias em RAM)
- Cold ledger (NDJSON + gzip em disk)
- Index por traceId
- Read replicas (async replication)

**> 10M spans/dia:**
- Distributed cluster (multiple Observers)
- Kafka input (stream processing)
- Cassandra/TimescaleDB backend
- Multi-region replication
- Separate read/write paths

### Performance Targets

| Operation | Target |
|-----------|--------|
| Append | < 1ms |
| Query (by type) | < 100ms (1M spans) |
| Query (by traceId) | < 10ms (indexed) |
| Aggregate (latency) | < 500ms (1M spans) |
| Export NDJSON | < 2s (1M spans) |
| Verify ledger | < 5s (1M spans) |

## Segurança

### Atualmente
- Ed25519 signatures
- BLAKE3 hashing
- Domain-based public key lookup
- Key rotation support
- No encryption (spans armazenadas em plain text)

### Roadmap
- [ ] Encryption at rest (AES-256)
- [ ] TLS in-flight
- [ ] HSM integration (key storage)
- [ ] Audit logging (quem acessou o quê)
- [ ] FIPS compliance
- [ ] Anomaly detection (unusual span patterns)

## Integração com LogLine Stack

```
┌─────────────────────────────────────────────────┐
│ LogLine Foundation Stack                        │
├─────────────────────────────────────────────────┤
│                                                 │
│  LogLine LLM World                              │
│  └─ LLM Agent OS                                │
│     └─ Decisions, Actions, Side Effects         │
│        └─ JSON✯Atomic assinado                  │
│           └─ POST /spans                        │
│              └─ LogLine Observer ←── (YOU ARE HERE)
│                 └─ Ledger append-only           │
│                    ├─ Prometheus metrics        │
│                    ├─ Jaeger traces             │
│                    └─ Compliance audit          │
│                       └─ LogLine Studio (visualiza)
│                                                 │
│  LogLine Registry Universal                    │
│  └─ Catálogo de agents, services, etc          │
│                                                 │
│  LogLine Merch Store                           │
│  └─ Física: LogLine branded gear               │
│                                                 │
│  LogLineCon Conferences                        │
│  └─ Community events                           │
│                                                 │
└─────────────────────────────────────────────────┘
```

Observer é a camada de **observabilidade nativa** do LogLine.
Sem ela, não há auditoria, não há compliance, não há transparência.

## Filosofia

**"Um ledger, uma linguagem, uma verdade."**

Observer não tenta ser Prometheus + Jaeger + Elasticsearch + Datadog.
Observer é a **origem** — o ledger verificável que todos consultam.

Ferramentas específicas (Prometheus, Jaeger) podem consumir dados do Observer,
mas a fonte de verdade é o ledger criptograficamente verificável.

---

**EU VOU FAZER TUDO!** 🇵🇹🚀

Feito com determinação para LogLine Foundation.
