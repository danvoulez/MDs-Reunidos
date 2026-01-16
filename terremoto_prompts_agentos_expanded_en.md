
# Prompt Earthquake – AgentOS (Round 4: Expanded with Creative Autonomy)

> General Instruction:
You will receive 10 technical prompts. Each one is essential for evolving the AgentOS architecture.  
Each comes with an expected **level of creative autonomy**:
- **Low**: Follow exactly what is written. No extrapolations.
- **Medium**: You may suggest improvements but respect the existing decisions.
- **High**: You are expected to propose original solutions, including structural ones.

Each prompt is detailed and complete. Treat it as a standalone technical blueprint.

---

## Prompt 1 – General Restructuring of the Ecosystem  
**Creative Autonomy: HIGH**

Redesign the AgentOS ecosystem with a clean, agentic separation of roles:

- **PromptOS** must focus exclusively on deep semantic execution: fallback handling, planning, tool orchestration, and managing multi-step reasoning chains. It should not handle alerts, UI state, or channel-specific logic.
- **Vox** should act as the operational interface agent. It displays real-time KPIs, receives simple commands from operators, delivers feedback loops, and serves as a dashboard and “face” of operations.
- **agentos-whatsapp** must be a dedicated microservice. It handles all WhatsApp interactions (webhook parsing, user routing, NLP, inline actions), separate from PromptOS and Vox.
- **Fusion App** should be a pure frontend layer, with no internal state or logic beyond UI rendering, routing, and calling APIs. It receives all data from other services.
- **agentos-sales** acts as the intelligence engine for revenue generation, feeding Vox with contextual suggestions to improve performance, recover abandoned sales, or notify teams of anomalies.

Your deliverable:
- A full diagram of the services and their responsibilities
- Explanation of communication patterns (REST, Redis Pub/Sub, Celery tasks)
- Triggers and event ownership (which agent emits what)
- Guidelines for security, cache, fallback, and load-balancing logic
- Suggestions for logs and observability

---

## Prompt 2 – agentos-delivery Backend Finalization  
**Creative Autonomy: MEDIUM**

Finish the delivery agent backend with all essential functionality for real-time logistics:

- Core entities: `DeliverySessionDoc`, `TrackingEventDoc`, `DeliveryChatDoc`, `DeliveryChatMessageDoc`
- MongoDB with TTL indexes for old sessions and messages
- Redis Pub/Sub channels: `delivery.status.changed`, `delivery.chat.new`, `delivery.location.update`
- Celery tasks:
  - `assign_courier_task` (invoked post-sale)
  - `monitor_delivery_task` (periodic ETA checks, fallback trigger)
  - `trigger_fallback_task` (calls PromptOS)
- REST endpoints:
  - `POST /deliveries` (initiate from sales)
  - `POST /deliveries/{id}/start`, `/complete`, `/fail`
  - `POST /deliveries/{id}/update_location`
  - `POST /deliveries/{id}/chat/message`
  - `GET /deliveries/{id}/chat`, `/status`, `/tracking`
- Traceable logging with `trace_id` context
- JWT-based security with courier/client role validation

Add optional integrations with PromptOS for decision escalation and automatic fallback. You may propose performance or observability optimizations.

---

## Prompt 3 – Deliveries Frontend (Fusion App)  
**Creative Autonomy: MEDIUM**

Design the complete frontend `/deliveries` page within Fusion App:

- Component structure:
  - Real-time status cards per delivery
  - Google Maps / Leaflet location preview
  - Embedded anonymous chat UI
  - Realtime location and status updates via WebSocket
- Design style:
  - Noir aesthetic (dark mode)
  - High-contrast and responsive layout
  - Button hierarchy (primary = full black, secondary = bordered, tertiary = gradient fade)
- Functionalities:
  - Actions: Start, Cancel, Reassign Courier, Trigger Fallback
  - Status timeline or tracker
  - Contextual alerts pushed from backend (via Redis > PromptOS > WebSocket)

Deliver a mock UI structure, API usage plan, and real-time integration strategy.

---

## Prompt 4 – WhatsApp Agent with Smart Menu  
**Creative Autonomy: HIGH**

Build a full microservice for the `agentos-whatsapp`, handling the WhatsApp channel exclusively:

- FastAPI backend with:
  - Meta Webhook receiver
  - Message processing, sanitization, user intent parsing
  - Bot message sender
  - Suggestion ingestion from `agentos-sales`
- Redis publishing for:
  - `whatsapp.command.triggered`
  - `whatsapp.session.updated`
- Admin config for smart menu options:
  - Dynamic buttons (ex: “Resend Link”, “Talk to Human”)
  - Logic based on sales/agentos-delivery state
- Fusion App UI:
  - Menu interface rendered for admin view
  - Message preview and routing analytics

Ensure strict isolation: Vox should not act on WhatsApp. WhatsApp-agent owns full lifecycle of the conversation, from start to fallback delegation.

---

## Prompt 5 – Vox: Operational Agent and Smart Panel  
**Creative Autonomy: MEDIUM**

Design Vox as the internal operations assistant. It should:

- Listen to Redis events from other agents (sales, delivery, whatsapp)
- Display actionable alerts and contextual cards (failed sale, delayed delivery)
- Respond to simple operator voice commands (“retry delivery”, “cancel sale”)
- Include a visual dashboard panel on Fusion App (right sidebar)
- Display summaries, links, and shortcuts to key endpoints
- Trigger Celery tasks (via PromptOS) if action requires deeper logic

Propose a clean UI model, API contracts, and caching strategy.

---

## Prompt 6 – Sales Dashboard & Insight Delivery  
**Creative Autonomy: MEDIUM**

Develop `/vendas` page with:
- Metrics:
  - Total sales, abandoned carts, recovery rate, conversion %
- Charts and cards:
  - Most sold products
  - Client retention scores
  - Top regions
- REST APIs exposed by `agentos-sales`
- Insight events published: `sales.insight.updated`
- Vox shows key alerts and suggestions from Sales Agent
- Frontend receives updates via WebSocket

Allow for drill-down and interactivity: click on a card to view related transactions.

---

## Prompt 7 – PromptOS Fallback Logic & Decision Tree  
**Creative Autonomy: MEDIUM**

Create the fallback resolution system:

- Triggered from another agent (`agentos-delivery`, `sales`, `whatsapp`)
- Celery task queues analysis inside PromptOS
- PromptOS uses internal logic or LLM to determine:
  - Reroute
  - Human notification
  - Retry / escalate
- Result is published back via Redis (`fallback.resolved`)
- Vox and Fusion App show fallback result to operator
- Logs stored with all decisions (who triggered, what decision, duration)

Optional: design a decision graph or config schema for PromptOS fallback reasoning.

---

## Prompt 8 – Local LLM Routing and Execution  
**Creative Autonomy: HIGH**

Build `agentos-llm-local`:

- Hosts TinyLlama or Phi2 models via Ollama or vLLM
- Provides `/infer` API endpoint
- PromptOS uses:
  - Local LLMs for lightweight tasks: summarization, paraphrasing, name classification
  - External APIs for planning, tool orchestration, or when local fails
- Router logic:
  - Based on `tokens`, `context_type`, task priority
  - Redis-based LRU cache for results
  - Cost tracker logs usage and provider

Implement a score system to switch between local and external dynamically.

---

## Prompt 9 – Hybrid Memory System  
**Creative Autonomy: MEDIUM**

Implement agent-specific memory system:

- Redis for short-term memory:
  - Per chat_id
  - TTL-based, auto-evicted
- MongoDB for long-term:
  - Indexed embeddings via Atlas Search
  - Topics: client profiles, historical issues, past prompts
- Save memory automatically after tool execution
- Search via vector similarity
- Interface for operator feedback (reinforce / discard)
- Structure memory by agent: `promptos`, `whatsapp-agent`, `vox`

Deliver schemas, indexes, and query patterns.

---

## Prompt 10 – De-Anthropomorphized LLMs & Semantic Architectures  
**Creative Autonomy: HIGH**

Define a strategy for scalable cognitive agents that **do not mimic humans**:

- Each agent is defined by its semantic function: routing, insight, decision
- Outputs are always structured (JSON, plans, graphs)
- No “chatbot-like” outputs unless explicitly instructed
- Logs are fully machine-readable
- Examples:
  - PromptOS responds with: `{action: retry_delivery, reason: courier_timeout}`
  - LLM outputs are declarative, not narrative
- LLMs can be interchangeable by role and cost
- Agent identity and memory evolve over time, trained only by internal experience

Design data formats, logging, and fallback logic that support this non-anthropomorphic architecture.

---

**END**
