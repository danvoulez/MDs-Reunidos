# Análise Completa - Backend UBL (Cloudflare)

> **Análise profunda do backend UBL-Agreements-Cloudflare-main**

---

## 📋 Índice

1. [Visão Geral](#1-visão-geral)
2. [Arquitetura](#2-arquitetura)
3. [Stack Tecnológico](#3-stack-tecnológico)
4. [Funcionalidades Implementadas](#4-funcionalidades-implementadas)
5. [Durable Objects](#5-durable-objects)
6. [API Endpoints](#6-api-endpoints)
7. [MCP Integration](#7-mcp-integration)
8. [Ledger e Receipts](#8-ledger-e-receipts)
9. [Agreements e Policy Engine](#9-agreements-e-policy-engine)
10. [O Que Falta Implementar](#10-o-que-falta-implementar)
11. [Integração com Frontend](#11-integração-com-frontend)
12. [Gap Analysis](#12-gap-analysis)

---

## 1. Visão Geral

### 1.1. O Que É

O **UBL (Universal Business Ledger)** é um sistema de ledger imutável e verificável construído inteiramente na plataforma Cloudflare. É um sistema **receipt-based** onde cada ação produz um "receipt" (átomo com hash chain).

### 1.2. Princípios Fundamentais

1. **Agreement-First**: Toda ação requer um Agreement (autorização)
2. **Receipt-Based**: Cada ação produz um receipt (action.v1 + effect.v1)
3. **Hash Chain**: Ledger imutável com hash chain (tamper-proof)
4. **Container Primitive**: Circles, Rooms, Workspaces são Containers hierárquicos
5. **MCP-First**: Ferramentas expostas via MCP (Model Context Protocol)

### 1.3. Por Que Cloudflare?

- **Durable Objects**: Estado consistente e globalmente único (perfeito para ledgers ordenados)
- **Workers**: Edge functions que rodam em todo lugar
- **MCP Portals**: Marketplace de ferramentas com governança built-in
- **Zero Trust Access**: Identidade e enforcement de políticas
- **AI Gateway + Firewall**: Perímetro LLM hardened
- **Tudo em uma plataforma**: Sem gerenciamento de infraestrutura

---

## 2. Arquitetura

### 2.1. Arquitetura Atual (MVP-1)

```
┌─────────────────────────────────────────────────────────┐
│              Cloudflare Workers (Edge)                   │
│  ┌──────────────────────────────────────────────────┐    │
│  │         ubl-mvp1 Worker (TypeScript)             │    │
│  │  ┌──────────────┐  ┌──────────────┐             │    │
│  │  │   REST API   │  │   MCP Server │             │    │
│  │  │  Handlers    │  │  (JSON-RPC)  │             │    │
│  │  └──────────────┘  └──────────────┘             │    │
│  └──────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────┘
                          │
        ┌─────────────────┼─────────────────┐
        │                 │                 │
        ▼                 ▼                 ▼
┌──────────────┐  ┌──────────────┐  ┌──────────────┐
│ Durable      │  │   D1 Database│  │  R2 Bucket  │
│ Objects      │  │   (SQLite)    │  │  (Storage)  │
│              │  │               │  │             │
│ - Circle     │  │ - Circles     │  │ - Ledger     │
│ - Room       │  │ - Members     │  │   Atoms      │
│ - Ledger     │  │ - Rooms       │  │ - Documents  │
│ - Workspace  │  │ - Messages    │  │ - Archives  │
│              │  │ - Agreements │  │             │
└──────────────┘  └──────────────┘  └──────────────┘
```

### 2.2. Fluxo de Dados

```
Frontend Request
    ↓
Cloudflare Access (Auth)
    ↓
ubl-mvp1 Worker
    ↓
Identity Context (user_id, circle_id, role)
    ↓
Handler (messages.ts, rooms.ts, etc.)
    ↓
Durable Object (RoomObject, CircleObject, etc.)
    ↓
LedgerShardObject (append receipt)
    ↓
Response (with receipt)
```

---

## 3. Stack Tecnológico

### 3.1. Runtime

- **Cloudflare Workers**: Edge runtime (V8)
- **TypeScript**: Linguagem principal
- **Node.js Compat**: `nodejs_compat` flag habilitado

### 3.2. Dependências

```json
{
  "dependencies": {
    "uuid": "^9.0.0",
    "@simplewebauthn/server": "^8.2.0",
    "@simplewebauthn/typescript-types": "^8.2.0"
  }
}
```

### 3.3. Policy Engine (Rust)

- **Linguagem**: Rust
- **Compilação**: WASM (para Workers) + Native (para on-prem)
- **Localização**: `crates/policy-engine/`
- **Funcionalidades**:
  - Canonicalization
  - Hash (BLAKE3)
  - Policy evaluation (TDLN)
  - Deterministic evaluation

### 3.4. Storage

- **D1 Database**: SQLite (índices, queries rápidas)
- **R2 Bucket**: Object storage (ledger atoms, documentos)
- **KV Namespace**: Policies, cache, configuração
- **Durable Objects**: Estado consistente (rooms, circles, ledger)

---

## 4. Funcionalidades Implementadas

### 4.1. Autenticação e Identidade

#### ✅ WebAuthn (Passkey)

**Endpoints**:
- `POST /auth/passkey/register/start` - Iniciar registro
- `POST /auth/passkey/register/finish` - Completar registro
- `POST /auth/passkey/login/start` - Iniciar login
- `POST /auth/passkey/login/finish` - Completar login
- `GET /auth/session` - Obter sessão atual
- `POST /auth/logout` - Logout

**Features**:
- ✅ Registro com passkey
- ✅ Login com passkey
- ✅ Sessões (cookie `sid`)
- ✅ CSRF protection
- ✅ Device flow (para domínios externos)

#### ✅ UBL ID Fundamentals

**Regras Críticas**:
1. **Usuário SEM Circle = ERRO**: Usuário deve pertencer a pelo menos um Circle
2. **Onboarding obrigatório**: Após registro, pop-up de onboarding
3. **Botão único**: "UBL ID with Passkey" (serve para login e registro)

**Onboarding**:
- `GET /api/onboarding/status` - Verificar se precisa onboarding
- `POST /api/onboarding/join-circle` - Entrar em Circle via invite code
- `POST /api/onboarding/create-circle` - Criar novo Circle

### 4.2. Circles (Antes "Tenants")

#### ✅ Circle Management

**Endpoints**:
- `GET /api/circles` - Listar circles do usuário
- `GET /api/circles/:circle_id` - Obter detalhes do circle
- `POST /api/circles` - Criar circle (via onboarding)

**Features**:
- ✅ Hierarquia (parent_id, hierarchy_path, depth)
- ✅ Tipos: `platform` | `customer`
- ✅ Roles: `admin` | `member`
- ✅ CircleLicense Agreement (criado automaticamente)
- ✅ Auto-criação de room `r:general`

#### ✅ Invite Codes

**Endpoints**:
- `POST /api/circles/:circle_id/invites` - Criar invite code (admin only)
- `GET /api/circles/:circle_id/invites` - Listar invite codes (admin only)
- `DELETE /api/circles/:circle_id/invites/:code` - Revogar invite code (admin only)

**Features**:
- ✅ Códigos alfanuméricos únicos
- ✅ TTL (tempo de vida)
- ✅ Max uses (quantas vezes pode ser usado)
- ✅ Tracking de uso

### 4.3. Rooms (Chat)

#### ✅ Room Management

**Endpoints**:
- `GET /api/rooms` - Listar rooms
- `POST /api/rooms` - Criar room
- `GET /api/rooms/:roomId/history` - Histórico de mensagens
- `POST /api/rooms/:roomId/messages` - Enviar mensagem
- `GET /api/events/rooms/:roomId` - SSE stream (real-time)

**Features**:
- ✅ Rooms ordenados (room_seq)
- ✅ Hot cache (últimas 500 mensagens)
- ✅ Idempotency (client_request_id)
- ✅ SSE para real-time
- ✅ RoomGovernance Agreement
- ✅ Modes: `internal` | `external` | `e2ee`

### 4.4. Messages

#### ✅ Message Sending

**Features**:
- ✅ Tipos: `text` | `system`
- ✅ Reply to (respostas)
- ✅ Idempotency (client_request_id)
- ✅ Receipt (ledger seq, cid, head_hash)
- ✅ Max size: 8000 bytes (configurável)

#### ✅ Message History

**Features**:
- ✅ Cursor-based pagination
- ✅ Limit configurável (max 200)
- ✅ Ordem garantida (room_seq)

### 4.5. Ledger e Receipts

#### ✅ Ledger System

**Features**:
- ✅ Append-only ledger
- ✅ Hash chain (head_hash)
- ✅ CID (Content ID) = SHA256(canonical JSON)
- ✅ Deduplicação (por CID)
- ✅ Hot cache (últimos 2000 atoms)
- ✅ R2 storage (archived atoms)

**Receipt Structure**:
```typescript
{
  ledger_shard: string;
  seq: number;        // Sequence number
  cid: string;        // Content ID (hash)
  head_hash: string;  // Hash chain head
  time: string;      // ISO 8601 timestamp
}
```

#### ✅ Atom Types

- `action.v1`: Ação do usuário (ex: `messenger.send`)
- `effect.v1`: Efeito da ação (ex: `message.created`)

### 4.6. MCP (Model Context Protocol)

#### ✅ MCP Server

**Endpoints**:
- `POST /mcp` - JSON-RPC handler
- `GET /mcp?session_id=...` - SSE keepalive

**Methods**:
- `initialize` - Inicializar sessão MCP
- `tools/list` - Listar ferramentas disponíveis
- `tools/call` - Chamar ferramenta

#### ✅ MCP Tools Implementadas

**Messenger Tools**:
- `messenger.list_rooms` - Listar rooms
- `messenger.send` - Enviar mensagem
- `messenger.history` - Histórico de mensagens

**Office Tools**:
- `office.document.create` - Criar documento
- `office.document.get` - Obter documento
- `office.document.search` - Buscar documentos
- `office.llm.complete` - Completar com LLM (via AI Gateway)

### 4.7. OAuth 2.0 / OIDC

#### ✅ OAuth Endpoints

- `GET /oauth/authorize` - Authorization endpoint
- `POST /oauth/token` - Token endpoint
- `GET /oauth/userinfo` - UserInfo endpoint
- `GET /oauth/jwks.json` - JWKS endpoint
- `POST /oauth/introspect` - Token introspection
- `POST /oauth/revoke` - Token revocation

#### ✅ OAuth Client Management

- `POST /api/oauth/clients` - Criar OAuth client
- `GET /api/oauth/clients` - Listar OAuth clients
- `GET /api/oauth/clients/:client_id` - Obter OAuth client
- `PUT /api/oauth/clients/:client_id` - Atualizar OAuth client
- `DELETE /api/oauth/clients/:client_id` - Deletar OAuth client

**Features**:
- ✅ PKCE (code challenge)
- ✅ Scopes
- ✅ Redirect URIs
- ✅ Client credentials

---

## 5. Durable Objects

### 5.1. CircleObject

**Propósito**: Gerencia estado do Circle (members, rooms, settings)

**Storage**:
- `circle`: JSON blob (Circle record)
- `rooms`: JSON blob (array of room summaries)

**Métodos**:
- `ensure_tenant_and_member` - Garantir que tenant e member existem
- `list_rooms` - Listar rooms do circle
- `create_room` - Criar novo room

**Features**:
- ✅ Auto-criação de CircleLicense Agreement
- ✅ Auto-criação de room `r:general`
- ✅ Member management
- ✅ Hierarquia (parent_id, hierarchy_path)

### 5.2. RoomObject

**Propósito**: Gerencia estado do Room (messages, timeline, SSE subscribers)

**Storage**:
- `config`: JSON blob (Room config)
- `seq`: integer (room_seq)
- `hot`: JSON blob (array of messages, bounded to 500)
- `seen`: JSON blob (map request_id → {msg_id, room_seq, receipt_seq})

**Métodos**:
- `init` - Inicializar room
- `send_message` - Enviar mensagem
- `get_history` - Obter histórico
- `subscribe_events` - Inscrever em SSE events

**Features**:
- ✅ Ordem garantida (room_seq incrementa exatamente 1 por mensagem)
- ✅ Hot cache (últimas 500 mensagens)
- ✅ Idempotency map (seen)
- ✅ SSE subscribers (in-memory)
- ✅ Emite action.v1 + effect.v1 para LedgerShard

### 5.3. LedgerShardObject

**Propósito**: Gerencia ledger append-only com hash chain

**Storage**:
- `seq`: integer (global sequence number)
- `head`: string (current head_hash)
- `hot`: JSON blob (array of atoms, bounded to 2000)
- `dedupe`: JSON blob (map cid → seq)

**Métodos**:
- `append_atom` - Adicionar átomo ao ledger
- `get_atom` - Obter átomo por CID
- `get_receipt` - Obter receipt por seq

**Features**:
- ✅ Hash chain integrity (head_hash)
- ✅ CID = SHA256(canonical JSON)
- ✅ Deduplicação (por CID)
- ✅ Hot cache (últimos 2000 atoms)
- ✅ Genesis hash: `"h:genesis"`

### 5.4. WorkspaceObject

**Propósito**: Gerencia workspaces e documentos (Office)

**Storage**:
- `workspace`: JSON blob (Workspace config)
- `documents`: JSON blob (array of documents)

**Métodos**:
- `init` - Inicializar workspace
- `create_document` - Criar documento
- `get_document` - Obter documento
- `search_documents` - Buscar documentos
- `llm_complete` - Completar com LLM

**Features**:
- ✅ Document management
- ✅ LLM integration (via AI Gateway)
- ✅ WorkspaceAgreement

---

## 6. API Endpoints

### 6.1. REST API

#### Health & Status
- `GET /health` - Health check (sem auth)
- `GET /api/whoami` - Informações do usuário atual

#### Authentication
- `POST /auth/passkey/register/start` - Iniciar registro
- `POST /auth/passkey/register/finish` - Completar registro
- `POST /auth/passkey/login/start` - Iniciar login
- `POST /auth/passkey/login/finish` - Completar login
- `GET /auth/session` - Obter sessão
- `POST /auth/logout` - Logout

#### Onboarding
- `GET /api/onboarding/status` - Status de onboarding
- `POST /api/onboarding/join-circle` - Entrar em circle via invite
- `POST /api/onboarding/create-circle` - Criar novo circle

#### Circles
- `GET /api/circles` - Listar circles
- `GET /api/circles/:circle_id` - Obter circle
- `POST /api/circles/:circle_id/invites` - Criar invite code
- `GET /api/circles/:circle_id/invites` - Listar invite codes
- `DELETE /api/circles/:circle_id/invites/:code` - Revogar invite code

#### Rooms
- `GET /api/rooms` - Listar rooms
- `POST /api/rooms` - Criar room
- `GET /api/rooms/:roomId/history` - Histórico de mensagens
- `POST /api/rooms/:roomId/messages` - Enviar mensagem

#### Events (SSE)
- `GET /api/events/rooms/:roomId` - SSE stream de eventos

#### Receipts
- `GET /api/receipts/:seq` - Obter receipt por sequence

#### OAuth
- `GET /oauth/authorize` - Authorization endpoint
- `POST /oauth/token` - Token endpoint
- `GET /oauth/userinfo` - UserInfo endpoint
- `GET /oauth/jwks.json` - JWKS endpoint
- `POST /oauth/introspect` - Token introspection
- `POST /oauth/revoke` - Token revocation

#### OAuth Clients
- `POST /api/oauth/clients` - Criar OAuth client
- `GET /api/oauth/clients` - Listar OAuth clients
- `GET /api/oauth/clients/:client_id` - Obter OAuth client
- `PUT /api/oauth/clients/:client_id` - Atualizar OAuth client
- `DELETE /api/oauth/clients/:client_id` - Deletar OAuth client

### 6.2. MCP API

- `POST /mcp` - JSON-RPC handler
- `GET /mcp?session_id=...` - SSE keepalive

---

## 7. MCP Integration

### 7.1. MCP Tools Disponíveis

#### Messenger Tools
```typescript
messenger.list_rooms
  → Lista todos os rooms do usuário

messenger.send
  → Envia mensagem para room
  → Retorna mensagem completa com receipt

messenger.history
  → Histórico de mensagens de um room
  → Suporta cursor e limit
```

#### Office Tools
```typescript
office.document.create
  → Cria documento em workspace

office.document.get
  → Obtém documento por ID

office.document.search
  → Busca documentos em workspace

office.llm.complete
  → Completar com LLM (via AI Gateway)
```

### 7.2. MCP Flow

```
Agent/Client
    ↓
POST /mcp
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "messenger.send",
    "arguments": { ... }
  }
}
    ↓
Worker Handler
    ↓
Tool Implementation
    ↓
Durable Object
    ↓
Ledger Append
    ↓
Response with Receipt
```

---

## 8. Ledger e Receipts

### 8.1. Ledger Structure

**Ledger é Append-Only**:
- Cada ação produz um **action.v1** atom
- Cada ação produz um **effect.v1** atom
- Atoms são linkados via hash chain

**Hash Chain**:
```
Genesis: "h:genesis"
    ↓
Atom 1: CID1 → head_hash = SHA256("h:genesis" + ":" + CID1)
    ↓
Atom 2: CID2 → head_hash = SHA256(head_hash_1 + ":" + CID2)
    ↓
Atom 3: CID3 → head_hash = SHA256(head_hash_2 + ":" + CID3)
```

### 8.2. Receipt Structure

```typescript
interface Receipt {
  ledger_shard: string;  // Shard ID (atualmente "0")
  seq: number;           // Sequence number (monotonic)
  cid: string;           // Content ID (SHA256 of canonical JSON)
  head_hash: string;     // Hash chain head
  time: string;          // ISO 8601 timestamp
}
```

### 8.3. Atom Structure

**Action Atom**:
```typescript
{
  kind: 'action.v1',
  cid: string,              // Computed
  prev_hash: string,        // Previous head_hash
  tenant_id: string,        // Circle ID
  when: string,             // ISO 8601
  who: { user_id, email },
  did: string,              // Action DID (ex: 'messenger.send')
  agreement_id: string,     // Agreement reference
  params: any               // Action parameters
}
```

**Effect Atom**:
```typescript
{
  kind: 'effect.v1',
  cid: string,              // Computed
  action_cid: string,       // Reference to action
  tenant_id: string,
  when: string,
  result: any               // Effect result
}
```

---

## 9. Agreements e Policy Engine

### 9.1. Agreements

**Tipos de Agreements**:
- `circle_license` - Licença do Circle
- `room_governance` - Governança do Room
- `workspace_agreement` - Acordo do Workspace
- `wallet_governance` - Governança da Wallet
- `tool_access` - Acesso a ferramenta
- `workflow_approval` - Aprovação de workflow

**Storage**:
- Tabela `agreements` no D1
- Referenciado por `agreement_id` em actions

### 9.2. Policy Engine (Rust)

**Localização**: `crates/policy-engine/`

**Funcionalidades**:
- ✅ Canonicalization (JSON sorting)
- ✅ Hash (BLAKE3)
- ✅ Policy evaluation (TDLN)
- ✅ Deterministic evaluation
- ✅ Compila para WASM

**Policies (YAML)**:
- `policies/ubl_core_v1.yaml` - Políticas core
- Formato TDLN (To-Do Language for Nodes)

---

## 10. O Que Falta Implementar

### 10.1. Sistema de Jobs ❌

**Status**: Não implementado

**O que precisa**:
- API de jobs (create, list, get, approve, reject, cancel)
- Job Durable Object (gerencia estado do job)
- WebSocket para updates de jobs
- Job timeline
- Job artifacts

**Endpoints necessários**:
```
POST /api/jobs
GET /api/jobs
GET /api/jobs/:id
POST /api/jobs/:id/approve
POST /api/jobs/:id/reject
POST /api/jobs/:id/cancel
GET /api/jobs/:id/logs
GET /api/jobs/:id/artifacts
WS /ws (para job updates)
```

### 10.2. Agentes de IA ❌

**Status**: Não implementado

**O que precisa**:
- Entity management (agentes como entities)
- Agent capabilities
- Agent execution (sandbox)
- Agent status tracking

### 10.3. Documentos Avançados ⚠️

**Status**: Básico implementado (create, get, search)

**O que falta**:
- Edição de documentos via agentes
- Versionamento
- Comparação de versões
- Aprovação de edições

### 10.4. Real-time Messages ⚠️

**Status**: SSE implementado, mas não específico para mensagens

**O que falta**:
- SSE específico para mensagens (atualmente só para rooms)
- WebSocket para mensagens (opcional)
- Presence updates
- Typing indicators

---

## 11. Integração com Frontend

### 11.1. Endpoints Esperados pelo Frontend

**Baseado em `API-CONTRACT.md` e `README-INTEGRATION.md`**:

#### ✅ Implementados

- `GET /api/threads` → ✅ `GET /api/rooms`
- `GET /api/threads/:id` → ✅ `GET /api/rooms/:roomId/history`
- `GET /api/threads/:id/messages` → ✅ `GET /api/rooms/:roomId/history`
- `POST /api/threads/:id/messages` → ✅ `POST /api/rooms/:roomId/messages`
- `GET /sse/threads/:threadId` → ✅ `GET /api/events/rooms/:roomId`
- `GET /ledger/threads/:threadId` → ⚠️ Precisa implementar
- `POST /intent` → ⚠️ Precisa implementar (ou usar MCP)
- `GET /threads/:threadId/files` → ⚠️ Precisa implementar
- `POST /threads/:threadId/files/upload` → ⚠️ Precisa implementar
- `GET /files/:fileId/download` → ⚠️ Precisa implementar

#### ❌ Não Implementados

- `GET /api/wa/agents` → ❌ Não existe
- `POST /api/wa/agents` → ❌ Não existe
- Jobs API → ❌ Não existe
- Documentos (edição) → ❌ Não existe

### 11.2. Mapeamento de Conceitos

| Frontend (V16i) | Backend (UBL) | Status |
|-----------------|---------------|--------|
| Thread | Room | ✅ Mapeado |
| Message | Message | ✅ Mapeado |
| Agent | Entity (tipo 'agent') | ⚠️ Parcial |
| Job | ❌ Não existe | ❌ Falta |
| Ledger | LedgerShardObject | ✅ Existe |
| Tenant/Realm | Circle | ✅ Mapeado |

### 11.3. Diferenças de Nomenclatura

**Frontend usa**:
- `thread` → Backend usa `room`
- `tenant_id` → Backend usa `circle_id`
- `conversation` → Backend usa `room`

**Backend usa**:
- `circle` → Frontend pode usar `realm` ou `tenant`
- `room` → Frontend usa `thread` ou `conversation`

---

## 12. Gap Analysis

### 12.1. Funcionalidades Críticas Faltando

| Funcionalidade | Frontend Espera | Backend Tem | Gap |
|----------------|-----------------|-------------|-----|
| **Sistema de Jobs** | ✅ Esperado | ❌ Não existe | 🔴 CRÍTICO |
| **Agentes de IA** | ✅ Esperado | ⚠️ Parcial | 🟡 ALTO |
| **Documentos (Edição)** | ✅ Esperado | ⚠️ Básico | 🟡 ALTO |
| **Ledger Query** | ✅ Esperado | ⚠️ Básico | 🟢 MÉDIO |
| **Files API** | ✅ Esperado | ❌ Não existe | 🟡 ALTO |
| **Intent API** | ✅ Esperado | ⚠️ Via MCP | 🟢 MÉDIO |

### 12.2. Endpoints Faltando

#### Crítico
- `POST /api/jobs` - Criar job
- `GET /api/jobs` - Listar jobs
- `GET /api/jobs/:id` - Obter job
- `POST /api/jobs/:id/approve` - Aprovar job
- `POST /api/jobs/:id/reject` - Rejeitar job
- `POST /api/jobs/:id/cancel` - Cancelar job
- `WS /ws` - WebSocket para job updates

#### Importante
- `GET /api/agents` - Listar agentes
- `POST /api/agents` - Criar/atualizar agente
- `GET /api/agents/:id/capabilities` - Capacidades do agente
- `POST /api/agents/:id/execute` - Executar ação
- `GET /threads/:threadId/files` - Listar arquivos
- `POST /threads/:threadId/files/upload` - Upload arquivo
- `GET /files/:fileId/download` - Download arquivo

#### Médio
- `GET /ledger/threads/:threadId` - Query ledger
- `POST /intent` - Intent endpoint (ou usar MCP)
- `GET /api/agents/:id/status` - Status do agente

### 12.3. Durable Objects Faltando

- ❌ **JobObject**: Gerencia estado de jobs
- ❌ **AgentObject**: Gerencia estado de agentes (opcional)
- ⚠️ **FileObject**: Gerencia arquivos (opcional, pode usar R2 direto)

---

## 13. Arquitetura de Dados

### 13.1. Schema D1

**Tabelas Principais**:
- `circles` - Circles (antigos tenants)
- `circle_members` - Membros de circles
- `invite_codes` - Códigos de convite
- `agreements` - Agreements (CircleLicense, RoomGovernance, etc.)
- `spans` - Ledger atoms (action.v1, effect.v1)
- `rooms` - Room index
- `messages` - Message index
- `documents` - Document index
- `users` - Usuários
- `passkeys` - WebAuthn credentials
- `auth_sessions` - Sessões de autenticação
- `oauth_clients` - OAuth clients
- `oauth_authorization_codes` - OAuth codes
- `oauth_access_tokens` - OAuth tokens
- `wallets` - Wallets (MVP-2+)

### 13.2. R2 Storage

- **Ledger Atoms**: Append-only JSONL
- **Documents**: Conteúdo de documentos
- **Archives**: Snapshots e backups

### 13.3. KV Storage

- **Policies**: Policy packs (signed YAML)
- **Configuration**: Configurações
- **Cache**: Cache de políticas

---

## 14. Segurança

### 14.1. Autenticação

- ✅ **Cloudflare Access**: Zero Trust enforcement
- ✅ **WebAuthn**: Passkey authentication
- ✅ **Sessions**: Cookie-based (`sid`)
- ✅ **CSRF**: Protection via tokens

### 14.2. Autorização

- ✅ **Agreements**: Toda ação requer Agreement
- ✅ **Policy Engine**: TDLN policy evaluation
- ✅ **RBAC**: Roles (admin, member)
- ✅ **Container Access**: Verificação de acesso a containers

### 14.3. Ledger Integrity

- ✅ **Hash Chain**: Tamper-proof
- ✅ **CID**: Content ID (SHA256)
- ✅ **Deduplicação**: Previne duplicatas
- ✅ **Append-Only**: Imutável

---

## 15. Performance e Escalabilidade

### 15.1. Durable Objects

- **Strong Consistency**: Estado consistente globalmente
- **Hot Cache**: Mensagens e atoms em cache
- **Bounded Storage**: Limites configuráveis (500 msgs, 2000 atoms)

### 15.2. Edge Computing

- **Global Distribution**: Workers rodam no edge
- **Low Latency**: < 50ms p95
- **Auto-scaling**: Escala automática

### 15.3. Storage

- **D1**: Índices para queries rápidas
- **R2**: Storage imutável e escalável
- **KV**: Cache rápido

---

## 16. Observabilidade

### 16.1. Logging

- Request ID em todas as respostas
- Logs estruturados
- Error tracking

### 16.2. Metrics

- Cloudflare Analytics
- Worker metrics
- Durable Object metrics

### 16.3. Tracing

- Request ID correlation
- Durable Object calls
- Ledger operations

---

## 17. Roadmap de Implementação

### 17.1. Fase 1: Jobs (CRÍTICO)

**O que implementar**:
1. **JobObject Durable Object**
   - Estado do job (pending, running, completed, failed)
   - Progress tracking
   - Steps tracking
   - Timeline de eventos

2. **Jobs API**
   - `POST /api/jobs` - Criar job
   - `GET /api/jobs` - Listar jobs
   - `GET /api/jobs/:id` - Obter job
   - `POST /api/jobs/:id/approve` - Aprovar
   - `POST /api/jobs/:id/reject` - Rejeitar
   - `POST /api/jobs/:id/cancel` - Cancelar

3. **WebSocket para Jobs**
   - `WS /ws` - Updates em tempo real
   - Eventos: JobUpdate, JobComplete, ApprovalNeeded

4. **Job Timeline e Artifacts**
   - Timeline de eventos
   - Artifacts (arquivos, links, records)

### 17.2. Fase 2: Agentes

**O que implementar**:
1. **Entity Management**
   - Agentes como entities (tipo 'agent')
   - Capabilities de agentes
   - Status de agentes

2. **Agent Execution**
   - Sandbox para execução
   - Logs de execução
   - Timeouts e limites

3. **Agent API**
   - `GET /api/agents` - Listar agentes
   - `POST /api/agents` - Criar/atualizar agente
   - `GET /api/agents/:id/capabilities` - Capacidades
   - `POST /api/agents/:id/execute` - Executar ação

### 17.3. Fase 3: Documentos Avançados

**O que implementar**:
1. **Edição de Documentos**
   - Solicitação de edição
   - Processamento em sandbox
   - Aprovação de edições

2. **Versionamento**
   - Histórico de versões
   - Comparação de versões
   - Restauração

3. **Files API**
   - `GET /threads/:threadId/files` - Listar arquivos
   - `POST /threads/:threadId/files/upload` - Upload
   - `GET /files/:fileId/download` - Download

---

## 18. Comparação: Backend vs. Frontend

### 18.1. Conceitos

| Conceito | Backend (UBL) | Frontend (V16i) | Status |
|----------|---------------|-----------------|--------|
| **Container** | Circle, Room, Workspace | Thread, Conversation | ✅ Compatível |
| **Message** | Message (room_seq) | Message | ✅ Compatível |
| **Ledger** | LedgerShardObject | Ledger API | ⚠️ Precisa mapear |
| **Agent** | Entity (tipo 'agent') | Agent | ⚠️ Precisa implementar |
| **Job** | ❌ Não existe | Job | ❌ Falta implementar |
| **Receipt** | Receipt (seq, cid, head_hash) | Hash | ✅ Compatível |

### 18.2. APIs

| Frontend Espera | Backend Tem | Ação |
|------------------|-------------|------|
| `GET /api/threads` | `GET /api/rooms` | ✅ Mapear |
| `POST /api/threads/:id/messages` | `POST /api/rooms/:roomId/messages` | ✅ Mapear |
| `GET /sse/threads/:threadId` | `GET /api/events/rooms/:roomId` | ✅ Mapear |
| `GET /api/wa/agents` | ❌ Não existe | ❌ Implementar |
| `POST /api/jobs` | ❌ Não existe | ❌ Implementar |
| `GET /ledger/threads/:threadId` | ⚠️ Básico | ⚠️ Melhorar |

---

## 19. Insights Principais

### 19.1. Arquitetura Sólida

✅ **Pontos Fortes**:
- Arquitetura bem pensada (Agreement-first, Receipt-based)
- Durable Objects para estado consistente
- Ledger imutável com hash chain
- MCP integration para ferramentas
- Policy Engine em Rust (deterministic)

### 19.2. O Que Falta

❌ **Crítico**:
- Sistema de Jobs (core do produto)
- Agentes de IA completos
- Documentos (edição via agentes)

⚠️ **Importante**:
- Files API
- Ledger query avançada
- Real-time messages melhorado

### 19.3. Integração Frontend-Backend

**Compatibilidade**:
- ✅ Rooms/Threads: Compatível (só mapear nomes)
- ✅ Messages: Compatível
- ✅ Ledger: Compatível (precisa mapear endpoints)
- ❌ Jobs: Backend não tem, frontend espera
- ⚠️ Agentes: Backend tem parcial, frontend espera completo

---

## 20. Recomendações

### 20.1. Implementar Agora (Crítico)

1. **Sistema de Jobs**
   - JobObject Durable Object
   - Jobs API completa
   - WebSocket para updates
   - Timeline e artifacts

2. **Agentes de IA**
   - Entity management para agentes
   - Agent capabilities
   - Agent execution (sandbox)

3. **Files API**
   - Upload/download de arquivos
   - Listagem de arquivos por thread

### 20.2. Melhorar (Importante)

4. **Ledger Query**
   - Query avançada do ledger
   - Filtros e busca
   - Export

5. **Real-time Messages**
   - SSE específico para mensagens
   - Presence updates
   - Typing indicators

### 20.3. Considerar (Futuro)

6. **Gateway API Pattern**
   - Duas camadas de API (semantic + gateway)

7. **Client-Side Signing**
   - PRF extension
   - Ed25519 signing

---

## 21. Conclusão

### 21.1. Estado Atual

O backend UBL tem uma **arquitetura sólida e bem pensada**:
- ✅ Ledger imutável com hash chain
- ✅ Durable Objects para estado consistente
- ✅ MCP integration
- ✅ Policy Engine em Rust
- ✅ OAuth 2.0 / OIDC
- ✅ WebAuthn authentication
- ✅ Circles (multi-tenant)
- ✅ Rooms e Messages
- ✅ SSE para real-time

### 21.2. O Que Falta

**Crítico**:
- ❌ Sistema de Jobs (core do produto)
- ❌ Agentes de IA completos
- ❌ Documentos (edição via agentes)

**Importante**:
- ⚠️ Files API
- ⚠️ Ledger query avançada

### 21.3. Próximos Passos

1. **Implementar Sistema de Jobs** (Fase 1)
2. **Implementar Agentes de IA** (Fase 2)
3. **Implementar Files API** (Fase 3)
4. **Melhorar Ledger Query** (Fase 4)

---

**Última atualização**: 2024  
**Versão**: 1.0  
**Status**: Análise Completa
