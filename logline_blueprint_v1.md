
# LogLine Motor — Blueprint v1 (100% Orquestrado e 100% LogLine)
**Data:** 2025-08-10
**Autor:** Dan + Assistente
**Objetivo:** Documento único para chocar o mundo: visão, arquitetura, DSL, kernel, execução, simulate, concorrência, segurança, SLOs, testes e roadmap.

---

## 0. Manifesto
> Tudo é LogLine. O host é um kernel mínimo de efeitos. O plano é declarativo, a execução é determinística e auditável, e o aprendizado é contínuo. “O que” (DSL) é soberano; “como” (host) é commodity.

**SLOs de abertura:**
- P95 POST→ACK ≤ 60 ms (local).
- Replay == snapshot+delta (byte-a-byte).
- Top3 do scheduler determinístico (com modo probabilístico reprodutível por seed).
- Simulação (overlay) desvio < 1% vs produção para janelas equivalentes.

---

## 1. Arquitetura (visão macro)
```mermaid
flowchart LR
  subgraph N1["Nível 1 – Plano (DSL/LSL)"]
    DSL[.lll: ruleset, scheduler, budget, watcher, contracts, simulate]
    CONTRACTS[Contracts & Guardrails]
  end
  subgraph N2["Nível 2 – Execução (Host/KERNEL)"]
    PARSER[Loader/Parser LSL]
    VM[VM LSL (spawn/race/speculate/prob_choice)]
    KERNEL[Kernel: clock, kv, fs, net, cron, overlay, txn, rand, metrics]
    TL[Timeline append-only + hash]
    SNAP[Snapshots (full/delta)]
    PROJ[Projections/State]
  end
  subgraph N3["Nível 3 – Aprendizado (Adaptativo)"]
    MET[Metrics/Mining]
    LLM[LLM Trainer]
    VIDX[VectorIndex]
  end
  DSL --> PARSER --> VM --> KERNEL
  VM --> TL
  TL --> PROJ
  SNAP --> PROJ
  PROJ --> MET --> DSL
  MET --> LLM --> VIDX --> VM
```
**Princípios:** acoplamento fraco (DSL ↔ host), idempotência, causalidade explícita, política de capacidades, hot-reload seguro.

---

## 2. Modelo de Dados e Wire Format
**Span (canônico):**
- `id: Uuid`, `causal_parent: Option<Uuid>`, `timestamp_ms: i64`,
- `kind: Event|Snapshot`, `payload: Json`, `causal_context: Option<[CausalLink]>`.

**Linha text/v1:**  
`v1|id:<uuid>|parent:<uuid|null>|ts:<unix_ms>|kind:<event|snapshot>|payload:<json>|h:<u64>`  
- `h` = DefaultHasher(prev, encode_without_h). Cadeia de hash = integridade e ordem.

**Snapshot:** estado `Projections` serializado determinístico (byte-a-byte).

---

## 3. Semântica de Execução (FTC)
**Loop Fazer–Testar–Conferir (FTC)** em cada contrato-span:
1. _Fazer_ (efeitos via Kernel).
2. _Testar_ (regras determinísticas).
3. _Conferir_ (verificação redundante).  
4. _Registrar_ (span + métricas na timeline).  
5. _Decidir_ (avançar, retry, rollback ou bypass).

**Idempotência:** `apply(ev)` é puro; re-aplicar não muda o estado.  
**Causalidade:** `causal_parent` define dependência mínima de ordem.

---

## 4. Kernel (Host) — Capacidades e Política
**Capacidades mínimas:**
- `clock.now_ms()`, `kv.get/put`, `fs.read/write_atomic`, `net.fetch`, `schedule.cron`,
- `overlay.start/commit/abort`, `txn.begin/commit/abort`,
- `rand.f32()`, `metrics.count/timing`.

**Policy (exemplo):**
```yaml
capabilities:
  allow:
    - clock.now
    - kv.get @scope=tenant
    - kv.put @scope=tenant
    - fs.read @paths: ["artifacts/**"]
    - fs.write @paths: ["artifacts/**"]
    - net.fetch @domains: ["api.voulezvous.*"]
    - schedule.cron
    - overlay.*
    - metrics.*
  deny:
    - net.fetch @domains: ["*"]
auditing:
  log: true
  sample_rate: 1.0
```

**Regras:** deny-by-default; auditoria por chamada; escopos/paths/domínios revisados em PR.

---

## 5. DSL — LSL (Primitivas)
**Concorrência/Probabilístico:**
- `spawn {{ ... }}` → tarefa paralela (retorna `task_id`).
- `race {{ pathA {{ ... }} pathB {{ ... }} }}` → compromete o primeiro sucesso; perdedores rolam rollback.
- `speculate {{ ... }} commit_when rule(..) timeout "1s"` → efetiva se condição ocorrer.
- `prob_choice([{{w, do{{...}}}}, ...], seed=optional)` → seleção proporcional e reprodutível.

**Checkpoints e Diretrizes:**
- `directive Checkpoint {{ checkpoint when events>=N or bytes>=M or on {{ flow X }} }}`

**Simulação (overlay):**
- `simulate overlay "name" from snapshot latest {{ with kv_overrides {{...}} run {{ ... }} collect metrics {{ ... }} }}`

---

## 6. LSL — Flows de Referência
### 6.1 Scheduler (determinístico + prob. via flag)
```lll
rule ScoreSmall(urg, imp, age, has_budget) -> f32 {{
  let base = urg * 0.6 + imp * 0.4
  let aging = min(age/30.0, 1.0) * 0.2
  return base + aging + (has_budget ? 0.5 : 0.0)
}}

flow TickQueueSmall {{
  on cron("*/1 * * * *") {{
    let ideas = kv.get("ideas:ready") ?? []
    let scored = map ideas as i -> {{ id: i.id, score: ScoreSmall(i.urg, i.imp, i.age_days, i.has_budget) }}
    let ordered = sort_desc(scored, by=score)
    if kv.get("flags:prob_sched") == true {{
      let topk = take(ordered, 5)
      let winner = prob_choice(map topk as t -> {{ {{ w: t.score, do {{ t }} }} }}, seed=kv.get("seed") ?? 42)
      emit QueuePromoted {{ items: [winner] }}
    }} else {{
      emit QueuePromoted {{ items: take(ordered, 3) }}
    }}
  }}
}}
```

### 6.2 Budget (race de envelopes)
```lll
rule CanReserve(env, ask) -> bool {{
  let e = find env as x -> x.name == (ask.envelope_hint ?? "default")
  if e == null {{ return false }}
  let ok_money  = (ask.money == null)  || (e.money_avail  >= ask.money)
  let ok_tokens = (ask.tokens == null) || (e.tokens_avail >= ask.tokens)
  let ok_time   = (ask.time_min==null) || (e.time_avail   >= ask.time_min)
  return ok_money && ok_tokens && ok_time
}}

flow TryReserve(idea_id, ask) {{  // determinístico
  let env = kv.get("budget:envelopes") ?? []
  if CanReserve(env, ask) {{ let rid = uuid(); kv.put(format("res:{rid}",rid=rid), {{idea_id,ask}}); emit BudgetReserved {{ idea_id, reservation_id: rid }} }}
  else {{ emit BudgetInsufficient {{ idea_id, ask }} }}
}}

flow ReserveBudgetQuantum(idea) {{
  race {{ pathA {{ call TryReserve(idea.id, {{ envelope_hint: "default", money: idea.ask.money }}) }}
        pathB {{ call TryReserve(idea.id, {{ envelope_hint: "backup",  money: idea.ask.money }}) }} }}
}}
```

### 6.3 Watcher
```lll
flow RetryApprovedNoFunds {{
  on cron("*/5 * * * *") {{
    let waiting = kv.get("ideas:approved_no_funds") ?? []
    for idea in waiting {{ call TryReserve(idea.id, idea.ask) }}
  }}
}}
```

### 6.4 Contracts (rollback + checkpoint)
```lll
flow ExecuteContract(id, call) {{
  emit ContractRun {{ id }}
  let resp = net.fetch({{ url: call.url, method: call.method ?? "POST", body: call.body ?? "" }})
  if resp.status != 200 {{
    rollback {{ emit ContractRolledBack {{ id, reason: "http_status", status: resp.status }} }}
  }} else {{
    let artifact_hash = hash(resp.body)
    fs.write_atomic(format("artifacts/{id}.bin", id=id), resp.body)
    emit ContractConfirmed {{ id, artifact_hash }}
  }}
}}
```

### 6.5 Simulate (tuning de scheduler)
```lll
flow SimTuneScheduler(weights) {{
  simulate overlay "sched-tune" from snapshot latest {{
    with kv_overrides {{ "ruleset:weights": weights }}
    run {{ call TickQueueSmall() for 60 ticks }}
    collect metrics {{ output "p95_wait", hist(queue.wait_ms); output "success_rate", ratio(events.ContractConfirmed, events.ContractRun) }}
  }}
  emit SimReport {{ weights, p95_wait: metrics.p95_wait, success: metrics.success_rate }}
}}
```

---

## 7. Performance & Eficiência
- **Append buffer** (1–4 spans por fsync).  
- **SSE ACK antecipado** (após append, antes de apply; replay garante consistência).  
- **Delta-apply** por domínio; índices preguiçosos.  
- **Backpressure** (bounded channel + HTTP 429 + métricas P50/P95).  
- **Checkpoints dirigidos** por DSL (eventos/bytes/flow).

---

## 8. Observabilidade & Auditoria
- Eventos: `MetricCount`, `MetricTiming`, `SimReport`, `Checkpoint`.  
- Tracing causal via `causal_context`.  
- Auditoria por capability (policy.yaml).  
- Dump determinístico do `Projections` por sprint/PR.

---

## 9. API e CLI (Superfície)
- **API**: `POST /dsl` (enfileira comando/flow), `GET /core-stream` (SSE), `GET /health`, `GET /metrics`.
- **CLI**: `lll dev` (carrega LSL, simula cron, tail da timeline), `lll simulate` (overlay a partir de snapshot), `lll migrate` (rehash/repair).

---

## 10. Segurança
- Guardrails de recursos + quotas diárias.
- Failback automático para modos leves (thermal_mode).
- Watchdog duplo (local+externo) e auto-recovery.
- Sandbox de efeitos via policy + auditoria.

---

## 11. Testes de Conformidade
1. **Replay ≡ snapshot+delta** (byte-a-byte).  
2. **Scheduler determinístico** (seed → sequência fixa).  
3. **Quantum race**: exatamente 1 `BudgetReserved`; perdedor → `BudgetInsufficient`.  
4. **Simulate**: ±1% de desvio em métricas chave.  
5. **Rollback**: falha HTTP → `ContractRolledBack` sem artefatos residuais.

---

## 12. Empacotamento & Deploy
**Estrutura de diretórios:**
```
kernel/           # host (traits, policy, enforcer)
runtime_lsl/      # VM + loader LSL + timeline + snapshots
lsl/              # *.lll (ruleset, scheduler, budget, watcher, contracts, simulate)
packs/            # receitas reutilizáveis (tenants/ambientes)
docs/             # specs, whitepaper, blueprint
cli/              # lll dev/simulate/migrate
```

**Targets de build:** host Rust, host WASM (browser/edge), serverless worker.  
**Packs:** `compat: [host_rust, host_wasm]` no manifest.

---

## 13. Migração (Seguro e Rápido)
1. **Fase 1:** portar `ruleset`, `scheduler`, `watcher`, `budget` para LSL; host vira kernel.  
2. **Fase 2:** `contracts` + `simulate` + checkpoints dirigidos.  
3. **Fase 3:** prob_choice/race/speculate + overlay + métricas.  
**Aceite:** testes de conformidade verdes; P95 ≤ 60 ms; simulate ±1%.

---

## 14. Roadmap (3 marcos para “chocar o mundo”)
- **M1 (2 semanas):** LogLine-only rodando com scheduler/budget/watchers + SSE ACK + buffer + snapshot; demo pública com replays e métricas.  
- **M2 (4 semanas):** Simulate overlay + tuning automático; “prob scheduler” por seed; whitepaper e docs no ar.  
- **M3 (8 semanas):** Host WASM + packs portáveis; showcase: substituir 2 SaaS (fila + orçamento) por LogLine; benchmark aberto.

---

## 15. DoD Global
- Todos os testes de conformidade e e2e verdes.  
- Documentação com diagramas e exemplos `.lll`.  
- Política auditável; logs estruturados; reprodutibilidade via seeds.  
- Benchmarks publicados (latência, throughput, replay, simulate).

---

## 16. Apêndice — Glossário de Eventos
- `QueuePromoted`, `BudgetReserved`, `BudgetInsufficient`, `ContractRun`, `ContractConfirmed`, `ContractRolledBack`,  
  `Checkpoint`, `MetricCount`, `MetricTiming`, `SimReport`.
