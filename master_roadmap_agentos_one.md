
# Master Roadmap - AgentOS One: Núcleo Inteligente Multicanal

---

## 1 · Visão Geral

O **AgentOS One** é a unificação evolutiva do AgentOS 20 com o Gateway Semântico de Integração LLM.  
Este roadmap reflete o novo estado do sistema e as próximas fases de ativação, mantendo a profundidade estratégica e o cuidado técnico em cada etapa.

---

## 2 · Fase 1 — Fundamentos e Consolidação

### 2.1 Arquitetura Backend

- Endpoint `/semantic` ativo e funcional.
- LLM Client estruturado (com Mock e suporte previsto a OpenAI, Gemini, Ollama).
- Dispatcher de intents integrado.
- Workers Celery prontos para tarefas assíncronas (WhatsApp, semantic tasks).
- MongoDB e Redis preparados.
- Estrutura modular:
  - API → Modules → Services → Core → Workers → WebSocket.

**Status:** 95% completo — falta apenas ativar Redis real para caching/rate-limiting.

---

## 3 · Fase 2 — Agente WhatsApp (Canal de Entrada Principal)

### 3.1 Setup do Agente WhatsApp

- WhatsApp API Webhook implementado.
- Controle de sessão de usuários via WhatsApp já existente.
- Mensagens enviadas e recebidas por task Celery assíncrona.

### 3.2 O que falta para produção:

- Amarrar fluxo WhatsApp → `/semantic`.
- Criar proteção extra para mensagens incompletas ou mal formatadas.
- Ativar fallback para respostas genéricas em caso de falha de interpretação.

### 3.3 Requisitos Específicos do Agente WhatsApp

- Alta Resiliência: Nunca quebrar o fluxo, mesmo com mensagens ruins.
- Conhecimento Corporativo: Saber responder perguntas comuns sobre a empresa.
- Correção de Erros: Implementar correção ortográfica básica antes do envio ao LLM.
- Acolhimento Inteligente: Sempre propor sugestões se a resposta for inconclusiva.

---

## 4 · Fase 3 — Refinamento Semântico e Experiência

### 4.1 Correção Ortográfica e Normalização de Texto

- Implementar pipeline de pré-processamento de texto:
  - Limpeza de stopwords desnecessárias.
  - Correção ortográfica leve.
  - Normalização de sinônimos comuns.

### 4.2 Personalização Contextual

- Incluir memória de sessão: lembrar perguntas anteriores (opcional via MongoDB).
- Ajustar respostas conforme histórico recente.

### 4.3 Tratamento de Erros

- Implementar fallback de intents desconhecidas:
  - "Desculpe, não entendi. Você quis dizer 'consultar vendas'?"
- Logging de falhas para aprendizado contínuo.

---

## 5 · Fase 4 — Expansão Multicanal e Observabilidade

### 5.1 Integração com Novos Canais

- Web Chatbot conectado ao mesmo Agente Central.
- Integrações previstas:
  - Telegram Bot
  - Slack App
  - Aplicativo Móvel

### 5.2 Observabilidade

- Subir Prometheus e Grafana.
- Monitorar:
  - Taxa de sucesso de intents.
  - Latência de chamadas ao LLM.
  - Taxa de erro de cache e backend.

---

## 6 · Fase 5 — Inteligência Avançada

### 6.1 Machine Learning

- Armazenar todas as entradas e saídas para análise futura.
- Treinar classificadores próprios para intents mais recorrentes.
- Implementar reconhecimento automático de padrões (ex: clientes que pedem o mesmo produto).

### 6.2 Agentes Autônomos

- Criação de módulos que podem agir sozinhos baseados em eventos internos.
- Exemplos:
  - "Se uma venda não é concluída em 48h, enviar follow-up automático."
  - "Detectar aumento de pedidos de um produto e gerar alerta para o time de estoque."

---

## 7 · Plano de Testes

### 7.1 Testes Unitários

- Testar dispatcher de intents.
- Testar chamadas do LLM Client.
- Testar rotas básicas (health, semantic).

### 7.2 Testes de Integração

- Simular usuários reais via WhatsApp.
- Testar fallback em intents desconhecidas.
- Medir latência de ida e volta no ciclo WhatsApp → AgentOS One → WhatsApp.

### 7.3 Testes de Estresse

- Bombardear a API com 1000+ requisições simultâneas para validar a resiliência do AgentOS One.

---

## 8 · Implantação e Operação

### 8.1 Docker Compose Final

- Services:
  - API FastAPI
  - Worker Celery
  - Redis (Cache/Rate Limit)
  - MongoDB
  - Prometheus + Grafana (Monitoramento)

### 8.2 Variáveis de Ambiente Principais

- `API_AUTH_TOKEN`
- `MONGO_URI`
- `REDIS_URI`
- `LLM_PROVIDER`
- `LLM_API_KEY`
- `CACHE_TTL`
- `RATE_LIMIT_TIMES`
- `RATE_LIMIT_SECONDS`
- `OPENAI_API_KEY`
- `GEMINI_API_KEY`

---

## 9 · Visão Final: O AgentOS One

> **"Uma inteligência central, acessível de qualquer canal, adaptável a qualquer linguagem, pronta para agir em nome da empresa."**

- Comando central semântico (via `/semantic`).
- Comunicação natural com humanos.
- Respostas rápidas, seguras e inteligentes.
- Plataforma evolutiva e viva.

---

## 📋 Resumo Rápido de Prioridades Imediatas

1. Amarrar WhatsApp → Gateway Semântico.
2. Ativar Redis para Cache e Rate Limiting.
3. Cobertura mínima de testes unitários e integração.
4. Deploy local completo via Docker Compose.
5. Observabilidade inicial com Prometheus.

---

**Este é o novo Roadmap Oficial para o AgentOS One.**
