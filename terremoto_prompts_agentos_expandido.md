
# Terremoto de Prompts – Arquitetura Cognitiva AgentOS (Versão Expandida)

> Instrução Geral:
Você receberá 10 prompts técnicos, cada um representando uma área estratégica do ecossistema AgentOS. Responda cada um com profundidade, visão arquitetural e soluções executáveis. Trate cada prompt como um manifesto de engenharia. Quando ler "FIM", pare.

---

## Prompt 1 – Reestruturação Geral do Ecossistema

Sua tarefa é reorganizar o ecossistema AgentOS, separando responsabilidades entre:

- **PromptOS**: executor cognitivo profundo, focado em fallback, planejamento, uso de ferramentas e ações com side-effects críticos.
- **Vox**: interface operacional, responsável por exibir insights, aceitar comandos simples e agir como painel de interação humano-sistema.
- **agentos-whatsapp**: agente exclusivo do canal WhatsApp, com backend isolado, controle total da conversa, ativação de ferramentas e resposta inteligente.
- **Fusion App**: frontend puro, desacoplado de lógica de negócios, com foco em UI refinada, responsiva e real-time.
- **agentos-sales**: núcleo de inteligência de vendas, responsável por fornecer sugestões proativas ao Vox, análises e insights via eventos e APIs.

Defina:
- Arquitetura de microsserviços (REST/Celery/Redis PubSub)
- Comunicação entre agentes (eventos, APIs, tarefas)
- Como Vox consulta PromptOS
- Como PromptOS decide quando delegar a um agente
- Qual agente escuta cada canal (ex: WhatsApp, Web, Interno)

---

## Prompt 2 – Finalização do agentos-delivery

Complete o backend do `agentos-delivery` com:

- Endpoints REST:
  - `POST /deliveries/` (criar entrega via Sales)
  - `POST /deliveries/{id}/update_location`
  - `POST /deliveries/{id}/chat/message`
  - `GET /deliveries/{id}/status`
  - `GET /deliveries/{id}/chat`
  - `POST /deliveries/{id}/fail`

- MongoDB com TTL em:
  - `DeliverySession`
  - `DeliveryChatMessage`

- Redis:
  - Publicação de eventos: `delivery.status.changed`, `delivery.chat.new`, `delivery.fallback.triggered`

- Tarefas Celery:
  - `assign_courier`
  - `monitor_delivery`
  - `trigger_fallback`

- Integração com PromptOS para decisões em caso de falha (via tarefa Celery)

- Logs estruturados com TraceID

---

## Prompt 3 – Frontend de Entregas no Fusion App

Implemente `/entregas` no Fusion App (Next.js + Tailwind):

- Cards com status visual: cor e ícone
- Ações rápidas: ver rota, finalizar entrega, acionar fallback
- Componente de mapa integrado (React Leaflet ou Google Maps)
- Chat anônimo embutido (WebSocket ou polling)
- Integração com eventos Redis publicados pelo `agentos-delivery` (via promptos_backend)

---

## Prompt 4 – WhatsApp Agent com Menu Inteligente

Implemente o `agentos-whatsapp` como um microsserviço isolado:

- Backend FastAPI com:
  - Webhook receptor da Meta
  - Interpretação de mensagens
  - Ativação de ferramentas
  - Resposta personalizada com NLP
  - Publicação de eventos `whatsapp.command.triggered`

- Frontend (Fusion): menu visual inteligente com:
  - Botões com lógica condicional (ex: “Reenviar link” se pedido estiver pendente)
  - Renderização mobile-first
  - Ações ligadas a sugestões do Sales Agent

- Regras:
  - Vox não atua mais no WhatsApp
  - WhatsApp Agent assume lógica completa
  - Autenticação baseada em número e assinatura de sessão

---

## Prompt 5 – Nova Função do Vox

Reposicione o Vox como um "agente de operação visual":

- Exibe:
  - Alertas
  - Sugestões do `agentos-sales`
  - KPIs simplificados
  - Logs recentes
- Permite:
  - Comandos rápidos por voz ou botão
  - Confirmação de fallback
  - Ações de emergência (ex: "forçar nova tentativa")
- Não atua em canais como WhatsApp
- Interface: painel lateral direito fixo, com transições framer-motion
- Integração: consome Redis Pub/Sub, APIs REST e cache local

---

## Prompt 6 – Dashboard de Vendas no Fusion App

Crie a tela `/vendas` com:

- Cards:
  - Produtos mais vendidos
  - Carrinhos abandonados
  - Conversões semanais
- Gráficos com Nivo/Chart.js
- Dados vindos do `agentos-sales` via:
  - `GET /insight/top-products`
  - `GET /insight/abandoned`
  - `GET /insight/conversions`

- Sugestões acionáveis para operadores via Vox:
  - “Oferecer desconto X ao cliente Y”
  - “Tendência de abandono em produto Z”

---

## Prompt 7 – Fallback Cognitivo via PromptOS

Fluxo completo:

1. Serviço (ex: Delivery) detecta falha e publica evento `fallback.triggered`
2. PromptOS escuta via Redis ou Celery e inicia análise
3. Usa histórico, status atual e heurísticas para:
   - Notificar humano
   - Tentar reatribuição
   - Delegar a outro agente
4. Publica evento `fallback.resolved` com log da decisão
5. Vox exibe o resultado com botão "Ver Detalhes"

---

## Prompt 8 – LLM Local no AgentOS

Crie microserviço `agentos-llm-local` com:

- Modelos suportados: Phi2, TinyLlama (via Ollama ou vLLM)
- FastAPI com `/infer` e `/health`
- PromptOS usa:
  - LLM local para tarefas curtas: `paraphrase`, `summarize`, `intent`
  - LLM externa para `planning`, `fallbacks`, `multi-agent routing`

- Roteamento baseado em `task_type`, `tokens`, `context length`

---

## Prompt 9 – Sistema de Memória Viva

Arquitetura:

- **Redis**: memória temporária com TTL por chat_id
- **MongoDB**:
  - `memories_short_term` com expireAt
  - `memories_long_term` com embedding + contexto

- Indexação vetorial para buscas por similaridade
- Salvamento automático após cada execução
- Feedback positivo/negativo armazena tags
- Estrutura de memória é por agente
- Exemplo: `promptos_memory.find_similar("perguntou sobre produto")`

---

## Prompt 10 – LLM Desantropomorfizadas e Iterações Técnicas

Analise e proponha arquitetura para:

- LLMs que **não imitam humanos**, mas operam como máquinas cognitivas
- Output em **JSON, estruturas declarativas**, planos de ação
- Agentes que:
  - Não têm persona
  - Não iniciam conversa
  - Operam sob gatilhos e objetivos
- Gerenciamento de múltiplos agentes sem conflito
- Reuso de embeddings, compressão de histórico
- Uso de cost tracker + roteador de modelo
- Logs e rastreabilidade total (quem gerou, quando, com que dado)

---

**FIM**
