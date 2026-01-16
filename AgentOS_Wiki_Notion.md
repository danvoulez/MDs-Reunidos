# AgentOS – Wiki Oficial

Sistema modular, inteligente e vocal.

---

## Visão Geral

AgentOS é uma plataforma multi-tenant inteligente, capaz de operar vendas, logística, finanças, autenticação e voz com agentes coordenados por um núcleo central chamado PromptOS.

---

## Hierarquia de Agentes

### Núcleo Central
**PromptOS**  
Responsável por interpretar linguagem natural e direcionar ações para os agentes especializados.  
- Entrada: texto, voz, CLI  
- Saída: ação, resposta visual, voz

---

### Agentes Especialistas

#### Auth Agent
- JWT, cookies seguros, sessões
- Permissões por papel (superadmin, admin, staff)

#### People Agent
- Gestão de pessoas, cargos, tipos (cliente, funcionário)
- Integração com RFID e reconhecimento facial

#### Sales Agent
- Registro de vendas por tenant
- Controle de estoque
- Vendas fiado integradas à conta corrente

#### Finance Agent
- Conta corrente por pessoa
- Créditos e débitos
- Integração com Stripe
- Relatórios e extratos

#### Vox Agent
- Comando por voz
- TTS (fala a resposta)
- Integração com PromptOS e frontend

#### Vision Agent
- UI inteligente (logs visuais, feedbacks, estados)
- Painel dividido (eventos críticos e estatísticas)

#### Delivery Agent
- Geração de links de entrega
- Estafetas com geolocalização e chat com o cliente

#### Stripe Agent
- Checkout para vendas e dívidas
- Webhook para confirmar pagamentos
- Integração automática com conta corrente

#### Log Agent
- Logs por agente e por dia
- Consulta por API ou interface
- Suporte a Vector + Loki (futuro)

#### Chat Agent (em setup)
- WhatsApp e Instagram integrados
- Timeline unificada de interações

---

## Agentes Planejados

- **Banking Agent**: conta bancária real, transferências
- **Storefront Agent**: loja pública, catálogo, Stripe
- **Scheduler Agent**: tarefas visuais, agendamento avançado

---

## Estrutura Técnica

**Frontend**: React + Vite + Tailwind  
**Backend**: FastAPI, PostgreSQL, SQLite  
**Deploy**: Docker, DigitalOcean, Railway, Vercel  
**Infra**: Stripe, Ollama, OpenAI/OpenRouter, WebSocket

---

## Navegação por Comando

PromptOS permite comandos naturais como:
- `"crédito de 50 para João"`
- `"mostrar logs"`
- `"saldo da Maria"`
- `"pagar dívida"`
- `"relatório de vendas"`

Esses comandos funcionam por:
- CLI (`Ctrl+K`)
- Prompt visual
- Voz (Vox Agent)

---

## Observações

- Sistema modular e expansível
- Projetado para operar com ou sem conexão à internet
- Agentes podem ser escalados individualmente
- Foco em automação, eficiência e autonomia

---

Powered by **VoulezVous**  
Designed for impact. Built for control.
