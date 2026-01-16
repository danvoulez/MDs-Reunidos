# 🏛️ Minicontratos App

**Versão**: `v0.1.0-inicial`  
**Data**: `2025-07-08`  
**Base**: LogLineOS (kernel desacoplado)  
**Status**: Primeira release funcional — executável, auditável, modular

---

## 📘 Visão Geral

Minicontratos é uma aplicação institucional construída sobre o sistema operacional LogLineOS.

Seu princípio é radical: **toda interação, evento, intenção ou execução é registrada como um contrato simbólico em uma timeline auditável.**

Essa abordagem substitui bancos de dados tradicionais, interfaces imperativas e modelos de dados mutáveis por um fluxo imutável de spans registrados. A timeline é o contrato. O estado é derivado. O código é declarado.

---

## 🧱 Arquitetura Técnica

- **Runner**: LogLineOS (`logline-runner`)
- **Kernel**: WebAssembly (`kernel.wasm`) executado com sandbox
- **Contratos**: `.logline` (estrutura declarativa, com spans, steps, syscalls)
- **Tenants**: diretórios físicos isolados com timeline própria
- **Execução**: local-first, auditável, reversível, sem SaaS
- **Mocks incluídos**: LLM e WhatsApp via Flask

---

## 📁 Estrutura de Diretórios

```
minicontratos-app/
├── contracts/               # Contratos organizados por domínio
│   ├── business_logic/
│   ├── whatsapp_agent/
│   └── ui_helpers/
├── tenants/
│   └── loglinefoundation/
│       ├── main.jsonl
│       ├── history.chat.jsonl
│       └── auth.tokens.txt
├── ui/                      # Contratos visuais e de layout
├── scripts/                 # Mocks Flask para LLM e WhatsApp
├── config/
│   └── logline-runner.config.toml
├── Makefile                 # Comandos automáticos
├── docker-compose.yml       # Orquestração local
└── README.md                # Este documento
```

---

## 🔧 Comandos via Makefile

```bash
make docker-up      # Inicia runner + mocks
make run            # Executa contrato hello_world na timeline
make simulate       # Simula contrato localmente
make audit          # Audita a timeline completa
make logs           # Mostra os últimos spans
make docker-down    # Para os serviços
```

---

## 🧪 Tenant de Exemplo: `loglinefoundation`

- Timeline principal: `main.jsonl`
- Registro de conversa: `history.chat.jsonl`
- Autenticação via token flat-file: `auth.tokens.txt`

Token de exemplo:
```
Authorization: Bearer token-danvoulez-123
```

---

## 🤖 Syscalls simuladas

- `llm_reason`: responde a prompts via `/api/llm`
- `whatsapp_send_message`: simula envio de mensagens para clientes

Mocks implementados com Flask em `scripts/llm_mock.py` e `scripts/whatsapp_mock.py`.

---

## ✍️ Manifesto e Constituição

A aplicação está ancorada em:

- **Manifesto Minicontratos**: define que tudo é registro e que LLMs são cidadãos operacionais
- **Constituição LogLineOS**: define os tipos, regras e segurança da execução

---

## 🔮 Roadmap

- Integração com frontend Next.js ou renderizador WASM puro
- Autenticação simbólica com spans de `auth.logline`
- Criação de novos tenants dinamicamente via `provisioning.logline`
- Deploy no domínio `minicontratos.voulezvous.ai`
- Kernel LogLineOS extraído para repositório separado

---

## 👤 Autoridade

- **Coordenação**: @danvoulez
- **Infraestrutura**: LogLine Foundation
- **Protocolo de publicação**: sempre com tag, timeline, manifesto e README

---

## ✅ Como Começar

```bash
git clone <repo>
cd minicontratos-app
make docker-up

# Executar contrato hello_world
make run

# Verificar resultado
make logs
```

---

## 🧭 Filosofia Central

> "Cada ação é um contrato. Cada contrato é um registro. Cada registro é um ponto de consciência."  
> — Constituição Técnica LogLineOS v1.0