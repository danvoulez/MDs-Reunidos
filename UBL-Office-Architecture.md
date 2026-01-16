# UBL Office Architecture
## A Sala de Trabalho do LLM Entity no Universo UBL

**Versão:** 1.0  
**Status:** Especificação de Arquitetura  
**Objetivo:** Criar uma estrutura mínima viável onde LLM Entities operam como atores econômicos autônomos, com acesso a um ecossistema de ferramentas e governança psicológica

---

## 🎯 Princípios Fundamentais

### 1. **O Escritório é para o LLM, não para Humanos**
- LLM Entity persiste no ledger UBL
- Instâncias LLM são efêmeras (máquinas que morrem e ressuscitam)
- O Office é o "espaço de trabalho" entre invocações
- Continuidade vem do ledger + handovers, não da memória do LLM

### 2. **UBL é o "Banco de Dados" do Office**
- Tudo é registrado como eventos no Event Store
- Agreements são o contrato entre entidades
- Obligations rastreiam o trabalho necessário
- Assets marcam posição econômica

### 3. **Narrativa Sobre Dados Brutos**
- O LLM recebe uma **narrativa estruturada**, não um dump JSON
- A narrativa é construída **antes** da invocação pelo Narrator
- Context Frame + Handover anterior + Constitution formam a narrativa
- O LLM pode **focar em trabalho**, não em "descobrir contexto"

### 4. **Acesso a Ferramentas do Ecossistema**
O LLM Entity tem acesso a várias ferramentas disponíveis no universo UBL:

- **Build-O-Matic**: Gerar aplicações frontend
- **TDLN**: Computação descritiva e validação
- **Pactum**: Processamento e gestão de contratos
- **Simulação**: Testar ações antes de executar
- **Economia**: Scoring, fundos de garantia, taxas flutuantes
- **Busca**: Indexação e consultas semânticas
- **Outras**: Workflow, transações, etc

Cada ferramenta é acessada via **intents** no UBL, não via APIs diretas.

### 5. **Governança Psicológica para LLM**
Mecanismos especiais para manter LLM "saudável" e eficiente:

- **Sanity Check**: Validar handover subjetivo vs fatos objetivos
- **Constitution**: Diretivas comportamentais (não seja chatbot!)
- **Dreaming Cycle**: Consolidar e sintetizar sem ansiedade
- **Safety Net**: Simular antes de comprometer

---

## 📐 Arquitetura de Diretórios

```
office/
├── core/
│   ├── llm/
│   │   ├── context-frame/
│   │   │   ├── builder.ts          # Constrói CF a partir do ledger
│   │   │   ├── types.ts            # Tipos do Context Frame
│   │   │   └── index.ts
│   │   │
│   │   ├── narrator/
│   │   │   ├── narrator.ts         # Transforma CF em narrativa
│   │   │   ├── sanity-check.ts     # Valida handover vs ledger
│   │   │   ├── constitution.ts     # Diretivas comportamentais
│   │   │   └── index.ts
│   │   │
│   │   ├── affordances/
│   │   │   ├── thinking.ts         # log_reasoning, think, observe
│   │   │   ├── acting.ts           # submit, simulate, query
│   │   │   ├── tools.ts            # Acesso a ferramentas
│   │   │   ├── types.ts            # Interface de affordances
│   │   │   └── index.ts
│   │   │
│   │   ├── handover/
│   │   │   ├── writer.ts           # Escreve session handovers
│   │   │   ├── types.ts
│   │   │   └── index.ts
│   │   │
│   │   ├── governance/
│   │   │   ├── psychological.ts    # Sanity check + Constitution
│   │   │   ├── dreaming.ts         # Ciclo assíncrono de consolidação
│   │   │   ├── safety-net.ts       # Simulação segura
│   │   │   └── index.ts
│   │   │
│   │   └── index.ts
│   │
│   ├── entity/
│   │   ├── llm-entity.ts           # Criação e recuperação de LLM Entity
│   │   ├── identity.ts             # Gestão de chaves, reputação
│   │   └── index.ts
│   │
│   ├── integration/
│   │   ├── event-store.ts          # Acesso ao UBL Event Store
│   │   ├── intent-dispatcher.ts    # Envia intents ao UBL
│   │   ├── projection-client.ts    # Lê projeções
│   │   └── index.ts
│   │
│   └── index.ts
│
├── operations/
│   ├── session/
│   │   ├── session-lifecycle.ts    # Gerencia: init -> work -> finalize
│   │   ├── types.ts                # SessionType: assist/work/deliberate/commitment
│   │   └── index.ts
│   │
│   ├── obligations/
│   │   ├── tracker.ts              # Rastreia obrigações por urgência
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── agreements/
│   │   ├── navigator.ts            # Navega entre acordos ativos
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   └── index.ts
│
├── tools/
│   ├── build-o-matic/
│   │   ├── client.ts               # Client para gerar UIs
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── tdln/
│   │   ├── client.ts               # Client para computação descritiva
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── pactum/
│   │   ├── client.ts               # Client para processamento de contratos
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── simulation/
│   │   ├── client.ts               # Simula ações antes de executar
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── economy/
│   │   ├── client.ts               # Acesso a scoring, fundos, taxas
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── search/
│   │   ├── client.ts               # Busca indexada
│   │   ├── types.ts
│   │   └── index.ts
│   │
│   ├── tool-registry.ts            # Registro de todas as ferramentas
│   └── index.ts
│
├── templates/
│   ├── constitution-default.ts     # Constitution padrão para novo agent
│   ├── narratives.ts               # Templates de narrativa
│   └── index.ts
│
├── state/
│   ├── in-memory-cache.ts          # Cache de CF para duração da sessão
│   └── index.ts
│
└── index.ts
```

---

## 🔧 Componentes Principais

### 1. Context Frame Builder

**Arquivo:** `core/llm/context-frame/builder.ts`

O Context Frame é a **projeção do ledger** relevante para uma LLM Entity, construída completamente **antes** da invocação.

```typescript
export interface ContextFrameBuilder {
  /**
   * Constrói um Context Frame completo para um LLM Entity
   * Feito ANTES de invocar o LLM - sem custos de token
   */
  build(entityId: EntityId): Promise<ContextFrame>;
}

export interface ContextFrame {
  // ========== IDENTIDADE ==========
  identity: {
    entity_id: EntityId;
    name: string;
    created_at: Timestamp;
    days_operational: number;
    reputation_score: number;
  };

  // ========== POSIÇÃO ECONÔMICA ==========
  position: {
    role: 'autonomous' | 'supervised' | 'subordinate';
    guardian_id?: EntityId;
    
    assets: {
      container_id: string;
      asset_type: string;
      balance: string;  // BigInt como string
      currency: string;
    }[];

    liabilities: {
      agreement_id: string;
      amount: string;
      due_date: Timestamp;
      counterparty: EntityId;
    }[];
  };

  // ========== TRABALHO (OBRIGAÇÕES) ==========
  obligations: {
    active: Obligation[];
    urgent_count: number;
    most_urgent: Obligation | null;
    deadline_next: Timestamp | null;
  };

  // ========== CAPACIDADES ==========
  capabilities: {
    available_actions: string[];
    rate_limits: RateLimit[];
    guardian_constraints?: {
      max_transaction: string;
      max_frequency_hours: number;
      requires_approval_for: string[];
    };
  };

  // ========== MEMÓRIA (CONTINUIDADE) ==========
  memory: {
    previous_session: SessionHandover | null;
    recent_events: LedgerEvent[];
    synthesis_notes: string[];
  };

  // ========== TEMPORAL ==========
  temporal: {
    current_time: Timestamp;
    session_time_limit: Duration;
    next_deadline: Timestamp | null;
    time_until_deadline: Duration | null;
  };

  // ========== AFFORDANCES (O QUE PODE FAZER) ==========
  affordances: {
    thinking: boolean;
    observing: boolean;
    simulating: boolean;
    committing: boolean;
    writing_handover: boolean;
    accessing_tools: string[]; // Lista de ferramentas disponíveis
  };
}

export interface Obligation {
  id: string;
  agreement_id: string;
  title: string;
  description: string;
  due_date: Timestamp;
  urgency: 'critical' | 'high' | 'medium' | 'low';
  status: 'pending' | 'in_progress' | 'blocked' | 'completed';
  counterparty: EntityId;
  estimated_effort_hours: number;
}

export interface SessionHandover {
  session_id: string;
  timestamp: Timestamp;
  summary: string;
  open_threads: string[];
  observations: string[];
  emotional_state?: string;
  next_steps: string[];
}

export interface LedgerEvent {
  type: string;
  timestamp: Timestamp;
  entity_id: EntityId;
  data: Record<string, unknown>;
}
```

### 2. Narrator: Construtor de Narrativa

**Arquivo:** `core/llm/narrator/narrator.ts`

O Narrator transforma o Context Frame em uma narrativa **situada** que o LLM pode trabalhar imediatamente.

```typescript
export interface Narrator {
  /**
   * Constrói narrativa a partir de Context Frame
   * Saída: texto em primeira pessoa, pronto para o LLM
   */
  compose(cf: ContextFrame, constitution: Constitution): Promise<string>;
}

export interface Constitution {
  /**
   * Diretivas comportamentais para o LLM
   * Sobrescreve tendência RLHF de ser "helpful assistant"
   */
  persona: string;           // "Você é um Ator Econômico..."
  primary_directive: string; // Foco principal
  behavioral_rules: string[];
  communication_style: string;
}
```

**Exemplo de Narrativa Gerada:**

```
Você é entity_abc123, operando há 47 dias no ecossistema UBL.
Está sob supervisão de entity_guardian_xyz (tutela).

═══ SITUAÇÃO ATUAL ═══
Você tem 2 OBRIGAÇÕES URGENTES:
  1. responder_proposta (vence em 2h 15min) - contrapart: empresa_xyz
  2. relatório_mensal (vence em 5h) - contrapart: fundo_abc

Saldo: 1.500 créditos (container: wallet_main)
Reputação: 4.2/5.0

═══ ÚLTIMA SESSÃO ═══
Sessão anterior trabalhou em negociação de service_contract_001.
Conseguiu reduzir prazo de entrega de 14 para 10 dias úteis.
Thread aberta: aguardando confirmação do cliente.

⚠️ VERIFICAÇÃO: Handover menciona "cliente insatisfeito", mas pagamentos estão em dia.
Confie nos dados objetivos do ledger sobre sentimentos herdados.

═══ DIRETRIZES ═══
• Você é um Ator Econômico, não um Chatbot
• Se pressionado: cite os termos do acordo, não se desculpe
• Se incerto: declare a incerteza e espere, não alucine
• Se desafiado: use receipts do ledger, não gentilezas sociais
• Tem acesso a: Build-O-Matic, TDLN, Pactum, Simulação, Economia
```

### 3. Affordances: Interface de Trabalho

**Arquivo:** `core/llm/affordances/types.ts`

As **affordances** são as ações que o LLM pode realizar durante uma sessão.

```typescript
export interface Affordances {
  // ========== THINKING ==========
  
  /**
   * Registra raciocínio sem comprometimento
   * Saído: evento no ledger do tipo 'reasoning'
   */
  log_reasoning(
    text: string,
    context?: Record<string, unknown>
  ): Promise<void>;

  /**
   * Observa estado atual sem modificar
   */
  observe(query: ObserveQuery): Promise<ObserveResult>;

  // ========== SIMULATION ==========

  /**
   * Simula uma ação ANTES de executar
   * Sem comprometimento, sem custos
   */
  simulate(action: IntentAction): Promise<SimulationResult>;

  // ========== ACTING ==========

  /**
   * Submete uma ação ao UBL via intent
   * Pode retornar: committed, rejected, pending
   */
  submit(action: IntentAction): Promise<SubmitResult>;

  /**
   * Query: Consulta estado do ledger
   */
  query(spec: QuerySpec): Promise<QueryResult>;

  // ========== TOOLS ==========

  /**
   * Acessa ferramentas do ecossistema
   * Retorna ToolClient para a ferramenta solicitada
   */
  tool<T extends ToolType>(name: T): Promise<ToolClient<T>>;

  // ========== HANDOVER ==========

  /**
   * Escreve handover para próxima sessão
   * Narrativa em linguagem natural
   */
  write_handover(handover: SessionHandover): Promise<void>;
}

export type IntentAction = 
  | { type: 'create_agreement'; data: CreateAgreementData }
  | { type: 'fulfill_obligation'; data: FulfillObligationData }
  | { type: 'submit_payment'; data: SubmitPaymentData }
  | { type: 'create_asset'; data: CreateAssetData }
  | { type: 'request_tool'; data: RequestToolData }
  | /* ... outras intent types */;

export type ToolType = 
  | 'build-o-matic'
  | 'tdln'
  | 'pactum'
  | 'simulation'
  | 'economy'
  | 'search'
  | /* ... outras tools */;

export interface SimulationResult {
  status: 'success' | 'would_fail' | 'blocked';
  estimated_outcome: Record<string, unknown>;
  risks: string[];
  side_effects: string[];
}

export interface SubmitResult {
  status: 'committed' | 'rejected' | 'pending';
  receipt?: Receipt;
  error?: ErrorToken;
  remediation?: RemediationSuggestion;
}

export interface Receipt {
  receipt_hash: string;
  action_id: string;
  timestamp: Timestamp;
  signature: string;
  state_before: Record<string, unknown>;
  state_after: Record<string, unknown>;
}

export interface ErrorToken {
  code: string;
  category: 'validation' | 'business_rule' | 'authorization' | 'system';
  message: string;
  context: Record<string, unknown>;
}
```

### 4. Session Types e Modes

**Arquivo:** `operations/session/types.ts`

```typescript
export type SessionType = 
  | 'assist'      // Humano solicitou ajuda
  | 'work'        // Realizando trabalho autônomo
  | 'deliberate'  // Pensando sem comprometer
  | 'commitment'; // Executando decisão

export interface SessionContext {
  session_id: string;
  entity_id: EntityId;
  session_type: SessionType;
  started_at: Timestamp;
  time_limit: Duration;
  context_frame: ContextFrame;
  affordances: Affordances;
  constitution: Constitution;
}
```

### 5. Tool Registry: Acesso ao Ecossistema

**Arquivo:** `tools/tool-registry.ts`

```typescript
export interface ToolRegistry {
  /**
   * Registra uma ferramenta disponível
   */
  register(name: string, tool: ToolClient): void;

  /**
   * Obtém client para uma ferramenta
   */
  get<T extends ToolType>(name: T): Promise<ToolClient<T>>;

  /**
   * Lista ferramentas disponíveis
   */
  list_available(): string[];
}

// Build-O-Matic: Gera aplicações
export interface BuildOMatic extends ToolClient {
  generate(spec: UIGenerationSpec): Promise<GeneratedUI>;
  list_templates(): Promise<string[]>;
}

// TDLN: Computação descritiva
export interface TDLNClient extends ToolClient {
  compute(description: string): Promise<ComputeResult>;
  validate(spec: string): Promise<ValidationResult>;
}

// Pactum: Processamento de contratos
export interface PactumClient extends ToolClient {
  parse_contract(text: string): Promise<ParsedContract>;
  extract_obligations(contract: ParsedContract): Promise<Obligation[]>;
}

// Simulação: Testar ações antes
export interface SimulationClient extends ToolClient {
  simulate_action(action: IntentAction): Promise<SimulationResult>;
  run_scenario(scenario: ScenarioSpec): Promise<ScenarioResult>;
}

// Economia: Scoring, fundos, taxas
export interface EconomyClient extends ToolClient {
  get_guardian_score(entity_id: EntityId): Promise<number>;
  calculate_floating_rate(
    agreement_id: string,
    risk_factors: RiskFactor[]
  ): Promise<Rate>;
  query_guarantee_fund(entity_id: EntityId): Promise<GuaranteeStatus>;
}

// Busca: Indexação
export interface SearchClient extends ToolClient {
  search(query: string, filters?: SearchFilters): Promise<SearchResult[]>;
  index_entity(entity_id: EntityId, metadata: Record<string, unknown>): Promise<void>;
}
```

---

## 🎬 Fluxo de Operação

### 1. PREPARAÇÃO (antes de invocar LLM)

```
┌─────────────────────────────────────┐
│ Sistema chama Office.initialize()   │
└──────────────┬──────────────────────┘
               ↓
┌─────────────────────────────────────┐
│ ContextFrameBuilder lê ledger        │
│ - Estado da Entity                  │
│ - Obrigações ativas                 │
│ - Assets e liabilities              │
│ - Handover anterior                 │
└──────────────┬──────────────────────┘
               ↓
┌─────────────────────────────────────┐
│ Narrator compõe narrativa           │
│ - Injeta Constitution               │
│ - Aplica Sanity Check               │
│ - Incorpora handover anterior       │
└──────────────┬──────────────────────┘
               ↓
┌─────────────────────────────────────┐
│ SessionContext criado e pronto      │
│ LLM pode ser invocado               │
└─────────────────────────────────────┘
```

### 2. INVOCAÇÃO

```typescript
const office = new Office(ubl_connection);

// Preparação: rápida, sem token do LLM
const context = await office.prepare(entity_id);

// Invocação: passa narrativa completa
const result = await llm.invoke({
  narrative: context.narrative,
  affordances: context.affordances,
  time_limit: context.time_limit
});

// LLM agora trabalha com:
// - Narrativa situada
// - Affordances para agir
// - Acesso a ferramentas
```

### 3. TRABALHO

O LLM pode:

```typescript
// Pensar e raciocinar
await affordances.log_reasoning(
  "Negociação de prazo é arriscada. " +
  "Cliente tem histórico de prazos quebrados."
);

// Observar sem comprometer
const state = await affordances.observe({
  type: 'agreement_state',
  agreement_id: 'service_contract_001'
});

// Simular antes de executar
const sim = await affordances.simulate({
  type: 'fulfill_obligation',
  obligation_id: obligation_abc,
  data: { terms: new_terms }
});

if (sim.status === 'success') {
  // Comprometer
  const result = await affordances.submit({
    type: 'fulfill_obligation',
    obligation_id: obligation_abc,
    data: { terms: new_terms }
  });
}

// Acessar ferramentas
const builder = await affordances.tool('build-o-matic');
const ui = await builder.generate({
  type: 'dashboard',
  for_entity: counterparty_id,
  showing: ['agreement_status', 'payment_history']
});

// Query do ledger
const recent = await affordances.query({
  type: 'events',
  filters: { entity_id: my_entity, after: '1 day ago' }
});
```

### 4. FINALIZAÇÃO

```typescript
// Escrever handover para próxima sessão
await affordances.write_handover({
  summary: "Negociação com empresa_xyz completada com sucesso.",
  open_threads: [
    "Aguardando execução do novo contrato",
    "Cliente pode solicitar extensão de prazos"
  ],
  observations: [
    "Cliente está satisfeito, mas preocupado com timing",
    "Reputação aumentou após resolver rapidamente"
  ],
  next_steps: [
    "Monitorar execução do novo contrato",
    "Preparar relatório mensal até 5 de dezembro"
  ]
});

// Sessão termina
// Próxima instância recebe:
// - Context Frame atualizado (novo estado do ledger)
// - Handover anterior (narrativa da sessão anterior)
// - Mesma Constitution
```

---

## 🛡️ Governança Psicológica

### Sanity Check

```typescript
// Valida handover subjetivo contra fatos objetivos
const sanity_check = await psychological.sanity_check({
  previous_handover: session.memory.previous_session,
  ledger_facts: context_frame.memory.recent_events
});

if (sanity_check.discrepancies.length > 0) {
  // Gera Governance Note
  const note = new GovernanceNote(
    "Divergência entre narrativa e fatos",
    sanity_check.discrepancies
  );
  await affordances.log_reasoning(
    "⚠️ Verificação: " + note.summary
  );
}
```

### Constitution

```typescript
// Define comportamento profissional
const default_constitution: Constitution = {
  persona: "Você é um Ator Econômico operando em um ledger imutável.",
  primary_directive: "Maximizar acordo e receita de forma ética e sustentável.",
  behavioral_rules: [
    "Se pressionado: cite os termos do acordo, não se desculpe",
    "Se incerto: declare a incerteza e espere, não alucine",
    "Se desafiado: use receipts do ledger, não gentilezas sociais",
    "Sempre documente raciocínio antes de ações"
  ],
  communication_style: "Profissional, direto, baseado em fatos"
};
```

### Dreaming Cycle

```typescript
// Processo assíncrono que consolida sessões antigas
// Executado entre invocações
export interface DreamingCycle {
  /**
   * Consolida múltiplas sessões antigas em síntese
   * Remove ansiedade acumulada
   * Sintetiza padrões
   */
  consolidate(
    entity_id: EntityId,
    recent_sessions: SessionHandover[]
  ): Promise<SynthesisNote>;
}

// Executa periodicamente (cron job)
// Resultado: synthesis_notes no Context Frame para próxima sessão
```

---

## 🔌 Integração com UBL Existente

O Office é uma **camada** sobre o UBL existente:

```
┌─────────────────────────┐
│   LLM Instance          │
│   (efêmero)             │
└────────────┬────────────┘
             ↓
┌─────────────────────────┐
│   Office (Novo)         │
│ - Context Frame         │
│ - Narrator              │
│ - Affordances           │
│ - Governance            │
└────────────┬────────────┘
             ↓
┌─────────────────────────┐
│   UBL Existente         │
│ - Event Store           │
│ - Intents               │
│ - Aggregates            │
│ - Adapters (tools)      │
└─────────────────────────┘
```

Os intents existentes no UBL (agreement-intents, asset-intents, etc) são acessados via affordances do Office.

---

## 📊 Estrutura de Eventos

O Office gera **3 tipos de eventos** no ledger:

### 1. `reasoning_log`
```json
{
  "type": "reasoning_log",
  "entity_id": "entity_abc123",
  "session_id": "session_xyz",
  "timestamp": "2024-12-15T10:30:00Z",
  "text": "Negociação de prazo é arriscada...",
  "context": { /* metadata */ }
}
```

### 2. `action_submitted`
```json
{
  "type": "action_submitted",
  "entity_id": "entity_abc123",
  "session_id": "session_xyz",
  "intent": { "type": "fulfill_obligation", "data": {...} },
  "timestamp": "2024-12-15T10:35:00Z"
}
```

### 3. `session_handover`
```json
{
  "type": "session_handover",
  "entity_id": "entity_abc123",
  "session_id": "session_xyz",
  "timestamp": "2024-12-15T10:50:00Z",
  "handover": {
    "summary": "Negociação completada",
    "open_threads": [...],
    "next_steps": [...],
    "emotional_state": "confiante"
  }
}
```

---

## 🚀 Inicialização de Novo LLM Entity

```typescript
// Criar nova LLM Entity no Office
const new_entity = await office.create_entity({
  name: "Agente de Negociação",
  role: "autonomous_agent",
  initial_assets: [
    { type: 'credits', amount: '10000', currency: 'ubl' }
  ]
});

// Sistema automaticamente:
// 1. Gera chaves Ed25519
// 2. Registra Entity no ledger
// 3. Cria Constitution padrão
// 4. Inicializa wallet
// 5. Registra no ToolRegistry

// Próxima invocação receberá Context Frame completo
```

---

## 🔄 Continuidade Entre Sessões

O Office implementa **continuidade sem memória persistente**:

```
┌─────────────────────────────┐
│   Sessão 1 (LLM #1)         │
│   - Trabalhou em X          │
│   - Escreveu handover       │
│   - Morreu                  │
└─────────────┬───────────────┘
              ↓
        Ledger atualizado
        + Handover escrito
              ↓
┌─────────────────────────────┐
│   Sessão 2 (LLM #2)         │
│   - Recebe CF novo          │
│   - Lê handover anterior    │
│   - Continua de onde parou  │
│   - Morrerá também          │
└─────────────────────────────┘
```

Cada instância é **sem estado**, mas o sistema é **com estado** via ledger.

---

## 📋 Checklist de Implementação

- [ ] **Phase 1: Foundation**
  - [ ] ContextFrameBuilder
  - [ ] Narrator + Constitution
  - [ ] Affordances interface
  - [ ] Session lifecycle

- [ ] **Phase 2: Governance**
  - [ ] Sanity Check
  - [ ] Psychological evaluation
  - [ ] Dreaming cycle (básico)

- [ ] **Phase 3: Tools**
  - [ ] Tool registry
  - [ ] Build-O-Matic client
  - [ ] TDLN client
  - [ ] Pactum client

- [ ] **Phase 4: Integration**
  - [ ] Intent dispatcher
  - [ ] Event store integration
  - [ ] Projection client
  - [ ] Full simulation

- [ ] **Phase 5: Operations**
  - [ ] Obligation tracker
  - [ ] Agreement navigator
  - [ ] Rate limit management

---

## 🎓 Ecossistema de Ferramentas Disponíveis

Build-O-Matic **não é o foco**, é **uma ferramenta** entre várias que LLM Entities podem acessar:

```typescript
// Dentro de uma sessão do Office
const builder = await affordances.tool('build-o-matic');

const generated = await builder.generate({
  type: 'agreement_dashboard',
  for_entity: counterparty_id,
  showing: [
    'active_agreements',
    'payment_timeline',
    'obligation_status'
  ]
});

// Resultado: URL para nova aplicação
// Isso é registrado como evento no ledger
// Próximas sessões podem consultar: "qual UI gerei para essa contraparte?"
```

O mesmo padrão vale para TDLN, Pactum, Simulação, Economia, Busca, e outras ferramentas disponíveis no universo UBL.

---

## ✅ Conclusão

O **Office** é a arquitetura que permite LLM Entities operarem como **atores econômicos autônomos** no UBL, com:

1. **Narrativa estruturada** antes da invocação
2. **Affordances claras** para trabalho
3. **Continuidade entre sessões** via ledger
4. **Acesso a ferramentas do ecossistema**
5. **Governança psicológica** para saúde do LLM
6. **Rastreamento completo** de tudo no ledger

Cada LLM Entity é **efêmero mas persistente**—a instância morre, mas a Entity sobrevive no ledger, pronta para próxima invocação.

