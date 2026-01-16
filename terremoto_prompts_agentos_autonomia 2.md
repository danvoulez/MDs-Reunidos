
# Terremoto de Prompts – AgentOS (Round 3: Com Autonomia Criativa)

> Instrução Geral:
Você receberá 10 prompts técnicos. Para cada um, há uma indicação de **nível de autonomia criativa** esperado:  
- **Baixa**: Siga o que foi dito. Não extrapole.  
- **Média**: Pode sugerir melhorias, mas respeite as decisões já tomadas.  
- **Alta**: Espera-se que você proponha soluções próprias, inclusive estruturais.

---

## Prompt 1 – Reestruturação Geral do Ecossistema  
**Autonomia Criativa: ALTA**

Reposicione os módulos centrais (PromptOS, Vox, WhatsApp Agent, Fusion App, Sales Agent).  
Defina a nova topologia do ecossistema com foco em:
- Responsabilidades claras
- Rotas de comunicação (REST, Redis, Celery)
- Delegação de tarefas entre agentes
- Isolamento de canais (ex: WhatsApp sob agentos-whatsapp)

---

## Prompt 2 – Finalização do agentos-delivery  
**Autonomia Criativa: MÉDIA**

Finalize o backend com:
- Endpoints REST
- MongoDB TTL + modelos finalizados
- Tarefas Celery (`assign_courier`, `fallback`, etc)
- Publicação de eventos no Redis
- Integração PromptOS (fallback)
- Logs estruturados com Trace ID

Pode sugerir melhorias em resiliência, fallback, rastreio.

---

## Prompt 3 – Frontend de Entregas (Fusion App)  
**Autonomia Criativa: MÉDIA**

Crie a tela `/entregas` com:
- Cards com cores e status
- Mapa integrado
- Chat anônimo
- Botões de ação
- Atualizações em tempo real (WebSocket)

Pode propor melhorias visuais e padrões de real-time melhores.

---

## Prompt 4 – WhatsApp Agent com Menu Inteligente  
**Autonomia Criativa: ALTA**

Crie o agente WhatsApp completo, com:
- Backend FastAPI independente
- Webhook Meta
- Lógica de interpretação e resposta
- Menu visual inteligente (Fusion App ou outra UI)
- Sugestões vindas do Sales Agent

Total liberdade para sugerir UI dinâmica e fluxo conversacional inteligente.

---

## Prompt 5 – Nova Função do Vox  
**Autonomia Criativa: MÉDIA**

Reposicione o Vox como:
- Interface de insights e alertas
- Executor de comandos simples
- Interface no Fusion App (lateral)

Pode propor formas de apresentar informações, integração com PromptOS ou cache inteligente.

---

## Prompt 6 – Dashboard de Vendas  
**Autonomia Criativa: MÉDIA**

Crie:
- KPIs, gráficos e alertas
- Endpoints no agentos-sales
- Sugestões exibidas via Vox
- UI amigável no Fusion App

Pode sugerir novos indicadores ou formas de visualização.

---

## Prompt 7 – Fallback Cognitivo via PromptOS  
**Autonomia Criativa: MÉDIA**

Defina:
- Gatilhos de fallback
- Comunicação entre serviços
- Comportamento do PromptOS
- Resposta para Vox e logs de rastreio

Pode sugerir heurísticas, delays, retries e escalonamento.

---

## Prompt 8 – LLM Local  
**Autonomia Criativa: ALTA**

Projete o uso de LLM local (Phi2, TinyLlama):
- Serviço independente
- Critérios de roteamento
- Integração com PromptOS
- Cache e fallback

Pode sugerir estruturas, arquiteturas e formas de reduzir latência/custo.

---

## Prompt 9 – Memória Viva  
**Autonomia Criativa: MÉDIA**

Projete o sistema híbrido:
- Redis (TTL)
- MongoDB com embeddings
- Atualização automática
- Feedback do operador
- Interface para consulta

Pode propor estrutura de memória, indexação e visualização.

---

## Prompt 10 – LLM Desantropomorfizadas  
**Autonomia Criativa: ALTA**

Responda:
- Como criar agentes que não fingem ser humanos
- Estruturas de output úteis (JSON, DAGs, planos)
- Roteamento entre agentes
- Redução de custo
- Aprendizado progressivo e sem ambiguidade

Use toda liberdade para propor padrões arquiteturais novos.

---

**FIM**
