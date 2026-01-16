
---
title: "Respostas Estratégicas e Técnicas – LLM Gateway / AgentOS"
author: "Daniel Amarilho"
date: "2025-04-24"
status: "Alinhado"
project: "VoulezVous / AgentOS Core"
---

# Respostas Estratégicas e Técnicas – LLM Gateway / AgentOS

## 1. Contexto do Negócio

**Domínio do negócio:**  
A VoulezVous atua nos segmentos de **vendas diretas**, **hotelaria alternativa** e **conteúdo adulto premium**, com foco em **experiências sofisticadas**, **interatividade assistida por IA** e **privacidade refinada**.

**Fluxo principal para o LLM Gateway:**  
O sistema atenderá tanto a:
- **Clientes finais**, via chat ou interface no Fusion App, emitindo comandos como “Quero ver meus pedidos” ou “Marcar uma sessão com a Maya”.
- **Colaboradores e parceiros**, via formulários ou linguagem natural para gestão de operações, relatórios e conteúdo.

**Regras específicas relevantes:**
- Controle de idade e consentimento são obrigatórios.
- Compras podem ser **digitais, físicas ou agendadas**.
- Comissões variam por categoria (ex: performers, afiliados).
- Dados sensíveis exigem **rastreabilidade (audit logs)** e **proteção de identidade ativa**.

---

## 2. Detalhes Técnicos e Arquiteturais

**LLM preferido:**  
OpenAI GPT-4 Turbo (Function Calling robusto e custo controlado). Alternativas futuras: Claude 3 ou Gemini 1.5.

**Autenticação / Autorização:**  
- JWT com refresh token.  
- Suporte a login via email/senha ou OAuth (ex: Google).  
- Autorização via `roles` (ex: `admin`, `client`, `performer`, `courier`).  
- Verificações por decorators ou middleware com `@require_permission`.

**Geração de IDs amigáveis:**  
- Formato: `PREFIX-YYYY-XXXXX` (ex: `ORD-2025-00023`)  
- Implementado via coleção `counters` em MongoDB.

**Latência esperada:**  
- Structured: até **300ms**  
- Natural language com LLM: **1–2s aceitáveis**  
- Cache leve com Redis para otimizar dados estáticos e requisições recorrentes.

**Tratamento de erros LLM:**  
- Em caso de dúvida: `follow_up_action` com perguntas de esclarecimento.  
- Em caso de ambiguidade: múltiplas intenções (`top_n_intents`).  
- Em erro direto: resposta do tipo `error_message` clara e interpretável.

---

## 3. Especificações por Módulo

### Sales
- Produtos com variações (ex: cor, performer, duração).  
- Estoque: decremento simples, alerta com `settings.low_stock_threshold`.  
- Suporte a promoções, cupons e afiliados.  
- Sem imposto complexo na fase inicial.

### Delivery
- Entregas geradas automaticamente após pedidos pagos.  
- Frete fixo ou gratuito, conforme zona e `settings`.  
- Inicialmente atribuição manual de entregadores.  
- Suporte a tracking simples e histórico.

### Banking / Finance
- Relatórios principais:
  - Vendas por período
  - Comissões por performer
  - Receita por categoria  
- Comissão: percentual fixo por regra em `settings.commission_rules`.  
- Custos rastreados como `transaction.type = "expense"`.

### Office
- `settings`: moeda padrão, limiar de estoque, tempo de sessão.  
- Painel: vendas do dia, entregas pendentes, usuários ativos.  
- Audit Logs: ação, autor, entidade afetada, IP, timestamp — com granularidade ajustável.

---

## 4. Interação com o Frontend (Fusion App)

- Interações:
  - Chat: `request_type = natural_language`  
  - Formulários: `request_type = structured`
- Respostas:
  - Se origem for chat, preferir `natural_language_text`.  
  - Se dashboard ou dados estruturados, preferir `structured_data`.

---

## 5. Operação e Escalabilidade

**Infra inicial:** Railway ou Render para prototipagem rápida.  
**Futuro:** AWS (Fargate + MongoDB Atlas + CloudWatch).  
**Volume previsto:**
- 100–500 usuários ativos/mês
- Pico de até 50 requisições por minuto

**Escalabilidade:**  
- FastAPI + Gunicorn  
- MongoDB + Redis  
- Deployment com CI/CD via GitHub Actions

---

## Resumo de Ações com Base nas Respostas

- [x] Escolha de LLM (GPT-4 Turbo via OpenAI)  
- [x] Autenticação com JWT e OAuth  
- [x] Padrão de ID amigável via `counters`  
- [x] Definição clara dos fluxos principais (cliente e operacional)  
- [x] Modelagem dos módulos principais com regras de negócio alinhadas  
- [x] Expectativas de performance e fallback de erro definidos  
- [x] Alinhamento com o Fusion App quanto ao tipo de request/response  
- [x] Infraestrutura e escala inicial previstas

---

Este documento consolida as principais decisões técnicas e estratégicas para o desenvolvimento do LLM Gateway do AgentOS. Ele pode ser usado como referência de arquitetura, base de implementação ou documentação institucional.
