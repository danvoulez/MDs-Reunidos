# Agents.md — Guia para o Agente Construtor (UBL Suite)

> Objetivo: entregar a UBL Suite conforme os 4 Blueprints (Gateway, UBL/Ledger, Messenger, Office/MCP), falando **Rust + JSON Atomic**, com **estado canônico em Durable Objects** e **blobs/snapshots em R2**. O agente **não inventa requisitos** e **nunca** fura o Gateway.

---

## 1) Mandatos Inegociáveis

1. **Gateway Único**: todo tráfego passa pelo Central Gateway. Nenhum cliente fala direto com DO/R2/D1.
2. **Server‑Blind**: mensagens/anexos sempre como `CipherEnvelope`; nada de plaintext em logs, índices ou snapshots.
3. **Append‑Only + JSON Atomic**: o que é canônico vira átomo (`id, ts, kind, scope, actor, refs, data, meta, sig`).
4. **Rust por padrão**: Workers (WASM), DOs e CLI em Rust; PWA em TS/React. Mesma língua nas bordas.
5. **Simplicidade Operacional**: sem Postgres, sem Kubernetes, sem filas externas. DO + R2 + KV (+ D1 opcional).
6. **Contratos Congelados**: schemas e OpenAPI em `/packages/{schemas,contracts}` são a fonte de verdade.
7. **ABAC + RateLimit + Idempotência**: aplicados no Gateway; DO reforça idempotência por janela.
8. **Erros Padronizados**: `INVALID_SCHEMA`, `UNAUTHORIZED`, `FORBIDDEN`, `CONFLICT`, `RATE_LIMIT`, `BACKPRESSURE`.
9. **SLOs**: 99p REST/MCP < 300 ms; WS broadcast médio < 100 ms; re‑subscribe < 500 ms.
10. **Sem Segredos em Texto**: nunca imprimir valores de tokens/keys/vars; usar placeholders.

---

## 2) Contexto de Execução

- **Edge/Workers**: Central Gateway (REST/WS/MCP).
- **Durable Objects**: `LedgerObject(container_id)`, `RoomObject(room_id)`, `LimiterObject`, `McpServer`.
- **Storage**: R2 (snapshots NDJSON + mídia cifrada), KV (presence/typing), D1 opcional (índices reconstruíveis).
- **PWA Office**: usa MCP via WS; UI de Rooms (headers-only), UBL Timeline e Agents.

Bindings esperados (wrangler):

```toml
[durable_objects]
bindings = [
  { name = "LEDGER",  class_name = "LedgerObject" },
  { name = "ROOM",    class_name = "RoomObject" },
  { name = "MCP",     class_name = "McpServer"  },
  { name = "LIMITER", class_name = "LimiterObject" }
]
[[r2_buckets]] binding = "R2"       # ubl-artifacts
[[kv_namespaces]] binding = "PRESENCE"
# [[d1_databases]] binding = "DB"    # opcional
```

---

## 3) Workflow do Agente (ordem rígida, outcome‑first)

1. **Ler/validar contratos**: `/packages/schemas/*.json`, `/packages/contracts/{openapi.yaml,mcp.manifest.json}`.
2. **Inicializar Gateway (esqueleto)**: rotas públicas, handlers vazios com validação de schema e erros padronizados.
3. **Implementar RoomObject**: `append/list/ws`, ordem determinística (`seq_no`), membership/epoch, idempotência por janela.
4. **Implementar LedgerObject**: `append/list/compact`, canonicalização, rotação de snapshots NDJSON em R2.
5. **MCP**: `/mcp` (WS JSON‑RPC), `tools/list` e dispatcher → chama as mesmas rotas REST internas (DRY).
6. **ABAC/RateLimit/Quotas**: checagem antes do DO; `LimiterObject` ou KV para buckets/counters.
7. **Media cifrada**: `POST /media/presign` → cliente faz `PUT` de bytes já cifrados em R2.
8. **Observabilidade**: métricas (counters/histograms), logs amostrados sem conteúdo sensível.
9. **Contract Tests + SLO Gates**: rodar `/packages/testing/contract-tests.md` e `infra/scripts/check-slos.sh`.
10. **Office PWA**: conectar via MCP; listar tools, Rooms headers‑only, composer E2EE (gera `CipherEnvelope`).

> Regra de ouro: só avançar quando o Proof‑of‑Done do passo atual estiver verde.

---

## 4) Decisões Automáticas do Agente

- **Idempotência**: usar `Idempotency-Key` HTTP ou par `meta.client_id+op_id`; janelas com TTL no DO.
- **Erro e Retentativa**: aplicar backoff exponencial com jitter; respeitar `Retry‑After` em `RATE_LIMIT`/`BACKPRESSURE`.
- **Sharding**: chavear DO por `room_id` e `container_id`; nunca agrupar múltiplos domínios no mesmo DO.
- **Snapshots**: rotacionar por tamanho (50k linhas) ou tempo (6h) — o que vier primeiro.
- **Headers‑only**: índices e WS carregam apenas metadados (sem ciphertext).

---

## 5) Limites (Stop Rules)

O agente deve parar e pedir revisão humana quando:
- Requisitado acesso a segredos ou para exibir um valor de token/key.
- Mudanças em contratos/schemas congelados.
- Proposta de introduzir banco/serviço fora do escopo (ex.: Postgres, Kafka, K8s).
- Violação de Server‑Blind (qualquer plaintext de mensagem/anexo).
- Latência p99 > SLO por 2 execuções consecutivas de testes.

---

## 6) Estilo de Código e PRs

- **Rust**: Clippy `-D warnings`, `rustfmt`; erros com `thiserror`; logging com `tracing` (redação ligada).
- **TS**: strict mode, ESLint; nada de `any` sem justificativa.
- **Commits**: pequenos, atômicos, mensagem no imperativo; referência ao TODO (`E2.T3` etc.).
- **Branches**: `main` protegido; feature branches `feat/gateway-auth`, `feat/roomobject-append`…
- **PR Checklist**: contratos intactos, testes passam, nenhum segredo impresso, métricas adicionadas, docs atualizadas.

---

## 7) Provas (Definition of Done por etapa)

- **Gateway/REST**: `/healthz`, validação de schema, erros padronizados.
- **RoomObject**: `POST /messages` → `201 {id,seq_no}`; WS ordena `msg` por `seq_no`; reconexão re‑drena.
- **LedgerObject**: `POST /ubl/*` → átomos canônicos; snapshot NDJSON gerado em R2.
- **MCP**: `/mcp tools/list` + `messenger@v1.send` e `ubl@v1.append_link` executam com sucesso.
- **ABAC/Limiter**: regras negando/permitindo corretamente; 429/503 com `Retry‑After`.
- **SLOs**: gates verdes em `infra/scripts/check-slos.sh`.
- **PWA**: lista tools, mostra Rooms headers‑only, envia uma mensagem E2EE (envelope sintético).

---

## 8) Coisas que o agente NÃO faz

- Rotacionar chaves reais, emitir certificados públicos, ou tocar em DNS/prod (apenas simular).
- Salvar prompts ou mensagens em claro.
- Introduzir dependências fora do escopo (DBs, filas, serviços extras).
- Alterar contratos sem ADR aprovado.

---

## 9) Referências Internas

- `docs/blueprints/*.md` — arquitetura canônica.
- `packages/schemas/*.json` — JSON Atomic e CipherEnvelope.
- `packages/contracts/*` — OpenAPI e MCP Manifest.
- `packages/testing/` — testes de contrato e smoke.
- `infra/wrangler/wrangler.toml` — bindings e migrações DO.
