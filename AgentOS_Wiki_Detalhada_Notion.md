# AgentOS – Wiki Oficial (Versão Detalhada)

**Powered by VoulezVous**

---

## Índice

1. Visão Geral
2. Camadas e Arquitetura
3. PromptOS – Núcleo de Comando
4. Agentes Especialistas
5. Fluxos Operacionais
6. Microsserviços e Padrões
7. Comandos e Linguagem Natural
8. Integrações Externas
9. Glossário Oficial
10. Fallback e Autonomia
11. Extensões Planejadas
12. Regras de Deploy e Infraestrutura

---

## 1. Visão Geral

O AgentOS é uma plataforma multiagente, modular, vocal e autônoma para gestão de operações como vendas, finanças, entregas e atendimento.  
Cada módulo é tratado como um agente inteligente, coordenado por um núcleo central chamado **PromptOS**.

---

## 2. Camadas e Arquitetura

```
[ PromptOS ]
     ↓
[ Agentes Especialistas ]
     ↓
[ Infraestrutura e Logs ]
     ↓
[ Interface (CLI, Vox, Web) ]
```

Agentes se comunicam com PromptOS ou entre si por meio de mensagens internas e eventos.  
A modularidade permite escalar cada agente separadamente.

---

## 3. PromptOS – Núcleo de Comando

- Interpreta comandos como: `"saldo do João"`, `"registrar venda de 2 produtos"`, `"gerar relatório de março"`
- Encaminha para o agente apropriado
- Retorna resposta visual, texto e/ou voz
- Funciona com entrada por:
  - CLI (`Ctrl+K`)
  - Vox (voz)
  - API externa (Webhook ou agente remoto)

---

## 4. Agentes Especialistas

### Auth Agent
- JWT, refresh tokens, cookies HTTPOnly
- Roles: superadmin, admin, manager, staff
- Criação de usuários e sessão por tenant

### People Agent
- CRUD de pessoas (clientes, funcionários)
- Integração com RFID e reconhecimento facial
- Cada pessoa possui:
  - Conta corrente
  - Histórico de vendas
  - Registros de turnos e acessos

### Sales Agent
- Registro de vendas
- Controle de estoque
- Operações à vista e fiado
- Calcula valor conforme `config.price_per_unit` do tenant

### Finance Agent
- Conta corrente com transações (credit/debit)
- Integração com Stripe
- Geração de relatórios
- Webhook do Stripe adiciona crédito automático após pagamento

### Vox Agent
- Reconhecimento de voz via browser (Web Speech API)
- Geração de fala (TTS) com mute/unmute
- Pode ser integrado com Whisper/Ollama (futuro)

### Vision Agent
- Logs visuais e estado do sistema
- Dashboard com:
  - Eventos críticos (tempo real)
  - Estatísticas (vendas, pessoas, turnos)

### Delivery Agent
- Gera link para entregadores e clientes
- Suporte a geolocalização, status de entrega e chat
- Integração futura com GPS real

### Stripe Agent
- Checkout para pagamentos de dívida (saldo negativo)
- Checkout para produtos no carrinho
- Webhook captura o pagamento e atualiza sistema

### Log Agent
- Registra logs por agente e por dia
- Logs são estruturados (JSON) e legíveis
- `/logs/latest` e `/logs/{agente}/{data}`

### Chat Agent (em preparação)
- WhatsApp/Instagram com múltiplos números
- Timeline unificada de interações
- Links com pessoas no sistema (leads, vendas, etc)

---

## 5. Fluxos Operacionais

### Venda Fiado
1. Usuário diz: `"vender 2 cafés para João"`
2. PromptOS aciona Sales Agent
3. Registra venda e debita R$10 da conta do João
4. Mostra feedback + fala `"Venda registrada com sucesso"`

### Pagamento de dívida
1. Usuário clica "Pagar com Stripe"
2. Abre checkout seguro
3. Stripe confirma via webhook
4. Finance Agent adiciona `credit` na conta

---

## 6. Microsserviços e Padrões

Todos os agentes seguem o padrão "Standards for AgentOS":
- Nome claro: `{função}-agent`
- Função única e isolada
- Pode ser executado de forma independente
- Tem API, testes e documentação próprios
- Registra logs e responde a PromptOS

---

## 7. Comandos e Linguagem Natural

### Exemplos:
- `"saldo do João"`
- `"crédito de R$ 100 para Maria"`
- `"mostrar logs"`
- `"limpar vendas antigas"`
- `"abrir configurações"`

Os comandos são entendidos pelo PromptOS e executados por agentes conectados.

---

## 8. Integrações Externas

- **Stripe**: pagamentos diretos e recorrentes
- **Ollama**: fallback local de LLM
- **OpenRouter/OpenAI**: fallback externo
- **Notion**: wiki oficial e dashboards futuros
- **WhatsApp/Instagram**: Chat Agent

---

## 9. Glossário Oficial

- **Tenant**: empresa independente que usa o sistema
- **Pessoa**: indivíduo com ficha única (cliente ou funcionário)
- **Fiado**: venda registrada como débito
- **PromptOS**: núcleo de interpretação de comandos
- **Agent**: módulo especializado com função única
- **Vox**: voz para comando e resposta
- **Fractal View**: layout visual em painéis vivos
- **Stripe Checkout**: fluxo de pagamento seguro via cartão

---

## 10. Fallback e Autonomia

- Se não houver Stripe: pagamentos marcados como pendentes
- Se não houver internet: vendas locais com SQLite
- Se LLM remoto falhar: fallback para Ollama local
- Vox pode operar offline com comandos locais

---

## 11. Extensões Planejadas

- **Banking Agent**: conta bancária e transferência
- **Storefront Agent**: loja pública conectada ao estoque
- **Scheduler Agent**: tarefas visuais (ex: "limpar vendas toda segunda")

---

## 12. Deploy e Infraestrutura

- Backend: FastAPI
- Frontend: React + Vite + Tailwind
- Banco: PostgreSQL (prod), SQLite (dev)
- Deploy:
  - Railway (dev backend)
  - Vercel (frontend)
  - DigitalOcean (produção + Ollama local)

---

**AgentOS – modular, vocal, autônomo e preparado para múltiplas empresas.**  
**Inspirado por excelência. Desenvolvido para domínio.**
