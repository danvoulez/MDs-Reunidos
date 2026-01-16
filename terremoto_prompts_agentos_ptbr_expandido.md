
# Terremoto de Prompts – AgentOS (Rodada 4: Expandido com Autonomia Criativa)

> Instrução Geral:
Você receberá 10 prompts técnicos. Cada um é essencial para a evolução da arquitetura do AgentOS.  
Cada um vem com um nível esperado de **autonomia criativa**:
- **Baixa**: Siga exatamente o que está escrito. Sem extrapolações.
- **Média**: Pode sugerir melhorias, mas respeite as decisões já tomadas.
- **Alta**: Espera-se que você proponha soluções originais, inclusive estruturais.

Cada prompt é detalhado e completo. Trate-o como um plano técnico independente.

---

## Prompt 1 – Reestruturação Geral do Ecossistema  
**Autonomia Criativa: ALTA**

Redesenhe o ecossistema AgentOS com separação agentic clara de funções:

- **PromptOS** deve se concentrar exclusivamente em execução semântica profunda: fallback, planejamento, orquestração de ferramentas e raciocínio multi-etapas. Não deve lidar com alertas, UI ou lógica de canal.
- **Vox** atua como agente de interface operacional. Exibe KPIs, recebe comandos simples, entrega feedbacks e serve como dashboard visual.
- **agentos-whatsapp** deve ser um microsserviço dedicado. Processa webhook da Meta, entende mensagens, roteia ações, sem envolvimento do PromptOS ou Vox.
- **Fusion App** deve ser frontend puro, sem lógica de negócio. Apenas renderiza UI, faz chamadas de API e escuta WebSocket.
- **agentos-sales** é o motor de inteligência comercial, alimentando o Vox com sugestões baseadas em contexto para recuperar vendas, aumentar performance e alertar sobre riscos.

Você deve entregar:
- Diagrama de serviços e responsabilidades
- Padrões de comunicação (REST, PubSub, Celery)
- Disparo e consumo de eventos
- Diretrizes de cache, segurança e observabilidade
- Sugestões de logs e métricas

---

## Prompt 2 – Finalização do Backend do agentos-delivery  
**Autonomia Criativa: MÉDIA**

Finalize o backend do agentos-delivery com:

- Modelos: `DeliverySessionDoc`, `TrackingEventDoc`, `DeliveryChatDoc`, `DeliveryChatMessageDoc`
- MongoDB com TTL em sessões e mensagens
- Redis: canais `delivery.status.changed`, `delivery.chat.new`, `delivery.location.update`
- Tarefas Celery:
  - `assign_courier_task` (pós-venda)
  - `monitor_delivery_task` (check de ETA, fallback)
  - `trigger_fallback_task` (aciona PromptOS)
- Endpoints REST:
  - `POST /deliveries` (criação via sales)
  - `POST /deliveries/{id}/start`, `/complete`, `/fail`
  - `POST /deliveries/{id}/update_location`
  - `POST /deliveries/{id}/chat/message`
  - `GET /deliveries/{id}/chat`, `/status`, `/tracking`
- Logging estruturado com `trace_id`
- JWT com validação de escopo (cliente / estafeta)

Você pode sugerir melhorias em fallback, performance e rastreabilidade.

---

## Prompt 3 – Frontend de Entregas (Fusion App)  
**Autonomia Criativa: MÉDIA**

Implemente a tela `/entregas` com:

- Componentes:
  - Cards com status
  - Mapa com localização
  - Chat anônimo embutido
  - Botões de ação
  - Atualizações em tempo real (WebSocket)
- Estilo:
  - Aesthetic noir
  - Layout responsivo com hierarquia visual
- Funcionalidades:
  - Ver rota, acionar fallback, concluir entrega
  - Linha do tempo da entrega
  - Alertas vindos do backend

Forneça estrutura da UI, uso de API e estratégia de real-time.

---

## Prompt 4 – Agente WhatsApp com Menu Inteligente  
**Autonomia Criativa: ALTA**

Construa o `agentos-whatsapp`:

- Backend FastAPI com:
  - Webhook da Meta
  - Interpretação de mensagem, NLP e ativação de ferramentas
  - Integração com agentos-sales
- Redis para eventos:
  - `whatsapp.command.triggered`
  - `whatsapp.session.updated`
- Frontend (Fusion App):
  - Visualização administrativa do chat
  - Menu inteligente com botões dinâmicos
- Lógica condicional: renderizar opções com base no status do pedido

O Vox não interage com WhatsApp. O agente WhatsApp tem controle completo.

---

## Prompt 5 – Nova Função do Vox  
**Autonomia Criativa: MÉDIA**

Reposicione o Vox como:

- Agente de operação
- Interface visual integrada ao Fusion (painel lateral)
- Consumidor de eventos do Redis
- Executor de comandos simples
- Canal de exibição de alertas, KPIs, falhas, sugestões

Você pode sugerir layout da interface, caching e orquestração com PromptOS.

---

## Prompt 6 – Dashboard de Vendas  
**Autonomia Criativa: MÉDIA**

Implemente a página `/vendas`:

- Métricas:
  - Vendas, abandono, conversão
- Gráficos e insights:
  - Produtos mais vendidos, regiões ativas
  - Sugestões vindas do agentos-sales
- Eventos Redis: `sales.insight.updated`
- Ações via Vox e componentes interativos

Permita drill-down (ex: clicar no produto e ver compras associadas).

---

## Prompt 7 – Fallback Cognitivo no PromptOS  
**Autonomia Criativa: MÉDIA**

Defina o fluxo:

- Trigger de fallback por outro agente
- Tarefa Celery processada no PromptOS
- PromptOS analisa e decide:
  - Reencaminhar
  - Notificar humano
  - Escalonar
- Resultado é publicado: `fallback.resolved`
- Vox e UI mostram o resultado
- Log estruturado do ciclo completo

Você pode propor heurísticas, estratégias e modelos de fallback.

---

## Prompt 8 – Uso de LLM Local  
**Autonomia Criativa: ALTA**

Implemente o `agentos-llm-local`:

- Modelos: Phi2, TinyLlama
- Roteador de tarefas:
  - Local para tarefas simples (resumo, categoria, entidade)
  - Externa para tarefas complexas
- Estratégia:
  - Cache por Redis
  - Contador de custo
  - Roteamento por tipo de tarefa, número de tokens

Forneça plano de deploy e contrato de API.

---

## Prompt 9 – Memória Viva Híbrida  
**Autonomia Criativa: MÉDIA**

Implemente:

- Redis: memória volátil por chat_id com TTL
- MongoDB:
  - Memória de longo prazo com embeddings e tópicos
  - Indexação vetorial
- Armazenamento automático após cada ação
- Busca por similaridade
- Feedback do operador: reforçar / esquecer

Propor estrutura, TTL e privacidade por agente.

---

## Prompt 10 – LLMs Não Antropomorfizadas  
**Autonomia Criativa: ALTA**

Descreva como criar agentes sem simular humanidade:

- Output em JSON, planos, grafos
- Nenhum agente inicia conversa
- Cada agente tem identidade funcional
- PromptOS retorna:
  ```json
  { "action": "retry_delivery", "reason": "timeout" }
  ```
- LLMs são intercambiáveis e treinadas com experiência própria
- Logs rastreáveis e padronizados

Proponha formatos, estrutura e arquitetura semântica.

---

**FIM**
