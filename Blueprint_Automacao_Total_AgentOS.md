
# Blueprint de Automação Total e Orquestração do AgentOS

Este documento consolida o arranjo mais completo de automação e orquestração no ecossistema AgentOS, baseado nos módulos `promptos`, `sales`, `people`, `delivery`, suas interações reais e infraestrutura de produção.

---

## 1. PromptOS — Núcleo Orquestrador Inteligente

- Rota: `POST /promptos/exec`
- Executor com permissão baseada em JWT e Role
- Mapeamento dinâmico de prompts para agentes internos (via AgentRegistry)
- Observabilidade:
  - Loguru + Trace ID
  - Sentry para exceções
  - `/metrics` + `/status` com uptime e análise
- Segurança:
  - Chave API com Header `X-API-KEY`
  - Sanitização de logs e PII
- Infraestrutura:
  - Deploy real com Railway
  - Celery + Celery Beat para tarefas agendadas
  - Docker + `.env` + Docker Compose
  - CI/CD com preview de branch e pipelines GitHub Actions

---

## 2. Sales — Microsserviço de Vendas

- Produtos:
  - Cadastro, estoque, preço, custo, lucro
  - Rota `/products/stock-status`
- Vendas:
  - `POST /sales` com múltiplos produtos
  - Geração automática de entrega
  - Comissão por revendedor
  - PDF do recibo
  - Status: pending, confirmed, failed
- Integrações:
  - People (score)
  - Delivery (envio)
  - PromptOS (explicação de falhas)
- Painel de insights:
  - Lucro, ranking, cancelamentos, retries

---

## 3. People — Gestão de Pessoas

- Criação de perfis com role
- Campos: nome, email, telefone, metadata
- Score de confiança com base em histórico
- Busca e update com filtros
- Detecção de duplicatas
- Tipos: client, reseller, courier, operator

---

## 4. Delivery — Entregas e Logística

- Tipos: physical | digital
- Rastreamento por etapas (`picked_up`, `in_transit`, `delivered`)
- Estafeta designado por `onDuty`
- Chat anônimo via Redis com TTL
- Feedback do cliente
- Cancelamento com reversão

---

## 5. Identidade Ativa e Privacidade

- Agentes com `x-agentos-signature`
- Consentimento obrigatório para dados sensíveis
- Logs auditáveis
- Protocolo Z (contenção) e X (camuflagem)
- Modo DIA OFF para sessões privadas

---

## 6. Deploy e Observabilidade

- Railway com domínio próprio
- Preview por Pull Request
- Monitoramento em tempo real
- `.env`, `Dockerfile`, `Makefile`, `requirements.txt`
- Pipelines com validação de segredo e cobertura de testes

---

## 7. Visão Técnica

- Arquitetura monolítica modular
- Multiplexação via MCP (`/promptos/exec`)
- Redis + MongoDB como núcleo de estado
- Celery como executor assíncrono
- Logging distribuído e auditado
- Base extensível para agents futuros

---

## 8. Status

- Pronto para produção
- Comprovado em ambiente Railway
- Compatível com agentes locais, externos e scripts
