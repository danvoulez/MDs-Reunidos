# LogLine: Eficiência Real no Controle de LLMs
> **Resumo**: O LogLine substitui o improviso de prompt/agente por **contratos computáveis**, **spans auditáveis** e **políticas centrais (Registry + SLO/penalties)**. Isso reduz tokens, retrabalho e incidentes, e aumenta reprodutibilidade e governança.

## Índice
- [Por que é mais eficiente](#por-que-é-mais-eficiente)
- [Mecanismos (o como, exatamente)](#mecanismos-o-como-exatamente)
  1. [Execução por Contratos (.logline)](#1-execução-por-contratos-logline--menos-tentativas-inúteis)
  2. [Spans com Reversibility](#2-spans-com-reversibility--rollback-rápido-e-barato)
  3. [LLM Registry com type](#3-llm-registry-com-type-gate-central--só-roda-o-que-cumpre-padrão)
  4. [Memória estratificada por referência](#4-memória-estratificada-localtenantglobal--referência-por-span-não-por-token)
  5. [Caching derivacional](#5-caching-derivacional-contractinputsenv-hash)
  6. [Penalties & SLOs computáveis](#6-penalidades--slos-computáveis-penalty-contracts)
  7. [Determinismo controlado](#7-determinismo-controlado-seed-tool-routing-fixo-versionamento)
  8. [Observabilidade unificada](#8-observabilidade-unificada-spanvault--status-do-registry)
  9. [Ambientes sandbox/simulação](#9-ambientes-sandboxsimulação-agent_mock-stress_agent)
  10. [RLS/tenant-aware por padrão](#10-rlstenant-aware-por-padrão-segurança--menos-vazamento-menos-retrabalho)
  11. [Orçamentação nativa](#11-orçamentação-nativa-peças--minicontratos)
- [Comparativo rápido](#comparativo-rápido)
- [KPIs para acompanhar](#kpis-para-acompanhar)
- [Adoção express](#adoção-express-72h)
- [Resultado prático](#resultado-prático)
- [Snippets](#snippets)

---

## Por que é mais eficiente
O LogLine é mais eficiente porque **tira o controle dos LLMs do improviso de prompt/agente** e coloca tudo sob **contratos computáveis + spans auditáveis + políticas centrais**. Isso reduz tokens, retrabalho e incidentes — e aumenta a reprodutibilidade.

---

## Mecanismos (o como, exatamente)

### 1) Execução por Contratos (.logline) ⇒ menos tentativas inúteis
**Como funciona:** cada chamada/fluxo vira um contrato com entradas/saídas declaradas, limites (`constraints`), políticas e side-effects explícitos.  
**Por que é mais eficiente:** evita “prompt drift”, elimina reexecuções sem controle e permite **idempotência** (mesmo contrato, mesmo resultado).  
**Métrica-alvo:** −30–50% de execuções repetidas por erro operacional.

```yaml
register.create:
  type: llm
  payload:
    id: "llm_runner"
    reversible: true
    constraints: { max_tokens: 8192, timeout_ms: 60000 }
    capabilities: ["span.log","span.rollback","span.audit","rls.tenant"]
```

### 2) Spans com **Reversibility** ⇒ rollback rápido e barato
**Como funciona:** todo passo emite `span_start/end/error` com diffs do estado; falhou? **rollback** automatizado.  
**Por que é mais eficiente:** você “desfaz” barato em vez de recomputar pipelines inteiros.  
**Métrica-alvo:** −40–70% de custo por falhas (MTTR ↓, recompute ↓).

### 3) **LLM Registry com type** (gate central) ⇒ só roda o que cumpre padrão
**Como funciona:** qualquer agente/LLM passa pelo **Registry** (status, capabilities, RLS, constraints). O que não é reversível ou não loga **não entra em Active**.  
**Por que é mais eficiente:** corta na origem agentes ruins/inconsistentes e padroniza telemetria.  
**Métrica-alvo:** −60% incidentes causados por agentes “soltos”.

```rust
// Gate Zero (pseudocódigo)
let e = registry.get("watcher_llm")?;
assert!(e.status=="Active" && e.reversible && e.capabilities.superset(["span.log","span.rollback","span.audit"]));
run_agent(e, input)?; // caso contrário, bloqueia
```

### 4) Memória estratificada (Local/Tenant/Global) + **referência por span**, não por token
**Como funciona:** o agente envia ponteiros para spans/artefatos em vez de despejar histórico no prompt.  
**Por que é mais eficiente:** **menos tokens por requisição** e mais contexto útil.  
**Métrica-alvo:** −30–70% de tokens/contexto sem perda de qualidade.

### 5) **Caching derivacional** (contract+inputs+env hash)
**Como funciona:** resultado de tool/LLM vira artefato indexado pelo contrato e hash dos inputs.  
**Por que é mais eficiente:** reaproveita respostas estáveis em pipelines longos.  
**Métrica-alvo:** 20–60% de *cache hit* em rotinas repetitivas.

### 6) Penalidades & SLOs computáveis (penalty contracts)
**Como funciona:** cada agente tem SLO (latência P95, erro, drift). Queda de qualidade dispara **penalty** (cutoff, redução de prioridade ou freeze).  
**Por que é mais eficiente:** evita gastar tokens em estados degradados.  
**Métrica-alvo:** −25–40% de custo em períodos de instabilidade.

### 7) **Determinismo controlado** (seed, tool-routing fixo, versionamento)
**Como funciona:** o contrato fixa `model@versão`, ferramentas autorizadas e seed.  
**Por que é mais eficiente:** facilita replay e auditoria; corta “sorte/azar” do sampling.  
**Métrica-alvo:** +80–95% de reprodutibilidade em execuções críticas.

### 8) Observabilidade unificada (SpanVault + status do Registry)
**Como funciona:** o mesmo painel mostra **conformidade**, SLOs, erros, custos e *contribuição por agent*.  
**Por que é mais eficiente:** o time age por evidência (onde mexer dá mais retorno).  
**Métrica-alvo:** MTTR ↓ 40–60%, *time-to-root-cause* ↓ drástico.

### 9) Ambientes **sandbox/simulação** (agent_mock, stress_agent)
**Como funciona:** todo agente novo primeiro passa por teste de carga e caos **sem tocar dados reais**.  
**Por que é mais eficiente:** previne incidentes caros no produtivo.  
**Métrica-alvo:** 0 incidentes de “primeiro deploy”; bugs pegos em pré.

### 10) **RLS/tenant-aware** por padrão (segurança ⇒ menos vazamento, menos retrabalho)
**Como funciona:** permissões em `permissions.tenants/roles` no próprio registro.  
**Por que é mais eficiente:** evita retrabalho jurídico/incidentes de dado (o mais caro de todos).  
**Métrica-alvo:** 0 vazamentos por confusão de escopo.

### 11) Orçamentação nativa (peças → minicontratos)
**Como funciona:** cada execução consome de um **orçamento computável**; relatórios por peça e agente.  
**Por que é mais eficiente:** **custo por resultado** vira KPI de produto, não só de infra.  
**Métrica-alvo:** custo/entrega ↓ 20–40% ao realocar verba para agentes mais eficientes.

---

## Comparativo rápido

| Dimensão | LogLine | “Soluções típicas” (frameworks de agente/prompt) |
|---|---|---|
| Governação | **Contratos + Registry + RLS** | Prompt + convenções por projeto |
| Reversão | **Rollback de spans** | Reexecução manual / parcial |
| Padrão de agente | **Type + capabilities obrigatórias** | Cada time inventa seu boilerplate |
| Memória | **Por referência (spans/artefatos)** | Contexto “na unha” (tokens) |
| Custo & SLO | **Budget + penalty computável** | Logs soltos / dashboards genéricos |
| Reprodutibilidade | **Seed + version lock** | Varia por ambiente |
| Caching | **Derivacional (contract hash)** | Cache ad-hoc (quando existe) |
| Segurança | **RLS tenant-aware nativo** | ACL fora do ciclo do agente |

---

## KPIs para acompanhar
- **Tokens/request** (meta: −30–70%)  
- **Cache hit (%)** em ferramentas e respostas (meta: 20–60%)  
- **MTTR** de pipeline LLM (meta: −40–60%)  
- **% de agentes em conformidade** (meta: 100% dos Ativos)  
- **Custo/entrega** por peça orçamentária (meta: −20–40%)  
- **Rollback vs recompute** (meta: ≥70% rollbacks em falhas, recompute ↓)

---

## Adoção express (72h)
1) **Ligar o Registry** e tornar obrigatório no runner.  
2) **Inventariar** todos agentes via `register.create` (onboarding, watcher, stress, mock, runner).  
3) **Ativar o Gate Zero**: `reversible=true` + `span.log|span.rollback|span.audit`; quem não cumpre ⇒ `Experimental/Disabled`.  
4) **Trocar memória “tokenizada” por referência** a spans/artefatos.  
5) **Habilitar cache derivacional** no runner.  
6) **Configurar SLO + penalty** por agente (latência, erro, drift).  
7) **Colar painel de conformidade** no SpanVault (score 0–100 por agente).

---

## Resultado prático
- **Menos tokens, menos retrabalho, menos incidentes** — porque tudo é contrato e *span-first*.  
- **Mais previsibilidade e custo controlado** — porque a execução é governada por Registry/SLO/penalty.  
- **Escalabilidade organizacional** — qualquer agente novo já nasce no padrão (type, capabilities, RLS, rollback).

---

## Snippets

**Gate Zero (pseudocódigo em Rust):**
```rust
let e = registry.get("watcher_llm")?;
assert!(e.status=="Active" && e.reversible && e.capabilities.superset(["span.log","span.rollback","span.audit"]));
run_agent(e, input)?;
```

**Contrato `.logline` mínimo para registro:**
```yaml
register.create:
  type: llm
  payload:
    id: "llm_runner"
    reversible: true
    constraints: { max_tokens: 8192, timeout_ms: 60000 }
    capabilities: ["span.log","span.rollback","span.audit","rls.tenant"]
```

---

> _Gerado automaticamente em: 2025-08-23T03:03:37_
