# agentos-sales

**Módulo oficial de Vendas, Estoque e Transações** do ecossistema AgentOS. Este serviço opera como núcleo de inteligência comercial, integrando cadastro de produtos, controle de estoque, criação de vendas, emissão de recibos, insights operacionais, orquestração com outros agentes e inteligência cognitiva via PromptOS.

---

## Índice

- [Funcionalidades](#funcionalidades)
- [Endpoints REST](#endpoints-rest)
- [Entidades MongoDB](#entidades-mongodb)
- [Eventos e Orquestração](#eventos-e-orquestração)
- [Segurança e Observabilidade](#segurança-e-observabilidade)
- [Testes e Infraestrutura](#testes-e-infraestrutura)
- [Integrações](#integrações)
- [Cognição e IA](#cognição-e-ia)
- [Roadmap Planejado](#roadmap-planejado)

---

## Funcionalidades

### Produtos e Estoque

- Cadastro e edição de produtos com `name`, `price`, `cost`, `quantity`, `sku`, `category`, `is_active`
- Controle de estoque atômico:
  - Decremento ao confirmar venda
  - Reversão no cancelamento
  - Lock temporário durante processamento
- Reposição manual e alerta automático para produtos abaixo do nível mínimo
- Consultas por categoria, disponibilidade, nome e variações
- Logs de movimentações de estoque auditáveis
- Planejado: múltiplos depósitos, contagem física (QR/RFID) e suporte a variações (ex: tamanho, cor)

### Vendas

- Criação de vendas com múltiplos produtos, preço negociado, comissão e status controlado
- Status: `draft`, `pending_payment`, `confirmed`, `fulfilled`, `canceled`
- Cálculo automático de margem e emissão de recibo PDF
- Lógica de idempotência com `sale_uid`
- Cancelamento com reversão de efeitos (estoque, comissão, entrega)
- Reprocessamento com `POST /sales/retry`

### Insights e Administração

- Relatórios por produto, categoria, revendedor e período
- Estatísticas agregadas e indicadores de desempenho
- Diagnóstico de falhas e logs de erro
- Log de auditoria por `trace_id`, `created_by`, `status_change_log`

---

## Endpoints REST

### Produtos (`/products`)
- `POST /products`
- `GET /products`
- `PATCH /products/{id}`
- `GET /products/stock-status`
- `POST /products/replenish`
- `GET /products/depleted`

### Vendas (`/sales`)
- `POST /sales`
- `GET /sales`
- `GET /sales/{id}`
- `POST /sales/retry`
- `POST /sales/cancel`

### Insights e Administração
- `GET /sales/insight`
- `GET /sales/stats`
- `GET /sales/errors`

---

## Entidades MongoDB

```json
Product {
  name, price, cost, quantity, category, sku, is_active
}

Sale {
  products[], client_id, reseller_id,
  total_price, commission, status,
  sale_uid, created_by
}

Transaction {
  sale_id, gateway, status, retry_count
}

Receipt {
  sale_id, url_pdf, generated_at
}

AuditLog {
  action, resource_type, agent_id, trace_id, timestamp
}
```

---

## Eventos e Orquestração

- Redis Pub/Sub:
  - `sale.created`
  - `sale.failed`
  - `stock.exhausted`
- Tarefas assíncronas com Celery
- Fallback cognitivo com PromptOS (via Prompt006, Prompt009)
- Orquestração integrada via MCP

---

## Segurança e Observabilidade

- Autenticação via JWT com roles: `admin`, `salesman`, `client`
- Logging estruturado com `trace_id`, `sale_id`
- Métricas expostas via `/metrics` para Prometheus
- Auditoria persistente em MongoDB com TTL

---

## Testes e Infraestrutura

- Testes automatizados com `pytest`, `mongomock`
- Dockerfile multi-stage e `docker-compose.yml`
- Makefile com comandos: `test`, `lint`, `run`, `build`
- Arquivo `.env.example` com variáveis configuráveis

---

## Integrações

- `agentos-people`: trust_score de clientes e revendedores
- `agentos-delivery`: geração de entrega automática
- `agentos-banking` (futuro): split de pagamento, cashback, emissão de boleto
- API REST documentada com suporte a RBAC

---

## Cognição e IA

- Suporte a comandos naturais via PromptOS:
  - "Qual o estoque do produto X?"
  - "Por que essa venda falhou?"
  - "Quero os produtos com margem negativa"
- Narrativas e explicabilidade para operadores
- Fallback de raciocínio via MCP e engine semântica
- Capacidade de revisão automática com diffs explicados

---

## Roadmap Planejado

- Suporte a múltiplos depósitos e variações
- Reposição automatizada com IA
- Contagem física por QR Code ou RFID
- IA preditiva de ruptura e recomendação de produto
- API pública para parceiros com controle por token/CNPJ

---

> Desenvolvido como núcleo transacional do AgentOS, com foco em resiliência, rastreabilidade e integração cognitiva.
