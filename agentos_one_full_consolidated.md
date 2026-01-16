
# AgentOS One
## Núcleo Inteligente Multicanal — Roadmap e Especificação Técnica Consolidada

---

## 1 · Visão Geral

O AgentOS One é a unificação evolutiva do AgentOS 20 com o Gateway Semântico de Integração LLM.
É um sistema modular de backend construído para interpretar comandos de linguagem natural recebidos via múltiplos canais (iniciando pelo WhatsApp), processá-los via LLM, e executar ações inteligentes nos módulos internos da empresa.

Fluxo geral de funcionamento:

```
[Usuário via WhatsApp]
      ↓
[Agente WhatsApp] → [API /semantic]
      ↓
[Agente Central] → [Processamento via LLM] → [Dispatcher]
      ↓                        ↓
[Resposta para o Usuário]    [Módulos: Sales, People, Tasks, etc.]
```

---

## 2 · Arquitetura Backend Consolidada

- API FastAPI modularizada.
- MongoDB (Motor async) como banco de dados.
- Redis para caching semântico e rate-limiting.
- Celery para workers assíncronos (WhatsApp e outros agentes).
- WebSocket Manager para comunicação em tempo real.
- Observabilidade prevista (Prometheus + Grafana).
- Estrutura Modular: API → Modules → Services → Core → Workers → WebSocket.

---

## 3 · Gateway Semântico: Endpoint `/semantic`

### 3.1 Objetivo

- Receber requisições em linguagem natural.
- Interpretar via LLM.
- Acionar o dispatcher para executar ações nos módulos internos.

### 3.2 Estrutura de Requisição

```json
{
  "text": "Texto natural enviado pelo usuário.",
  "session_id": "ID opcional para contexto de sessão",
  "user_id": "ID opcional para rastreamento e personalização"
}
```

### 3.3 Estrutura de Resposta

```json
{
  "status": "success",
  "message": "Mensagem de sucesso ou erro.",
  "intent": "Intent reconhecida",
  "data": "Resultado do módulo acionado",
  "request_id": "ID único para rastreamento da requisição"
}
```

---

## 4 · LLM Client (Integração com Modelos de Linguagem)

- Abstração do cliente LLM.
- Suporte inicial para Mock, OpenAI, Gemini, Ollama.
- Interface comum: `get_intent_and_entities(text: str) -> dict`.

**Exemplo de assinatura**:

```python
class LLMClient:
    async def get_intent_and_entities(self, text: str) -> dict:
        ...
```

---

## 5 · Dispatcher de Intents

- Recebe o intent e as entidades extraídas.
- Direciona para o serviço correspondente.
- Tolerante a intents desconhecidas.

**Exemplo de mapeamento**:

```python
INTENT_MAP = {
    "create_sale": sales_service.create_sale,
    "check_balance": banking_service.check_balance,
    "create_contact": people_service.create_contact,
}

async def dispatch_intent(intent: str, entities: dict):
    target_function = INTENT_MAP.get(intent)
    if not target_function:
        raise ValueError(f"Intent '{intent}' não reconhecida.")
    return await target_function(entities)
```

---

## 6 · Módulos de Domínio

Cada módulo (ex: sales, people, tasks) implementa:
- Models (Pydantic + MongoDB).
- Services (lógica de negócio).
- Repository (persistência).

Exemplo básico (`people_service.py`):

```python
async def create_contact(entities: dict) -> dict:
    name = entities.get("name")
    email = entities.get("email")
    return {"status": "success", "message": f"Contato {name} criado com sucesso."}
```

---

## 7 · Agente WhatsApp

### 7.1 Comunicação via API

- Integração inicial com Webhook do WhatsApp Business API ou Twilio.
- Workers Celery para envio e recebimento de mensagens.

### 7.2 Fluxo Completo

1. Receber mensagem no Webhook.
2. Encaminhar a mensagem ao `/semantic`.
3. Processar, interpretar e responder de volta via WhatsApp.

---

## 8 · Segurança e Validação

- Autenticação por API Key ou JWT em todos os endpoints sensíveis.

Exemplo:

```python
async def authenticate(token: str = Header(...)):
    if token != settings.API_AUTH_TOKEN:
        raise HTTPException(status_code=401, detail="Unauthorized")
```

- Proteção adicional prevista: rate-limiting usando Redis.

---

## 9 · Monitoramento e Observabilidade

- Integração planejada com Prometheus + Grafana.
- Monitorar:
  - Latência do `/semantic`.
  - Sucesso/falha das intents.
  - Erros nos módulos.

Exemplo:

```python
from prometheus_client import Summary

REQUEST_TIME = Summary('agentos_one_request_time_seconds', 'Time spent processing request')

@REQUEST_TIME.time()
async def process_request():
    ...
```

---

## 10 · Recursos Avançados e Refinamentos

- Correção ortográfica de entrada.
- Normalização de texto e comandos.
- Memória de sessão por usuário (MongoDB).
- Cache semântico (Redis).
- Fallbacks inteligentes para intents não reconhecidas.

---

## 11 · Plano de Testes

| Tipo de Teste | Objetivo |
|:---|:---|
| Unitário | Testar dispatcher, LLM client, rotas |
| Integração | Testar fluxo WhatsApp → Semantic → Dispatcher |
| Estresse | Bombardear a API com 1000+ requisições simultâneas |
| Latência | Medir round-trip WhatsApp → AgentOS One → WhatsApp |

---

## 12 · Deploy e Operação

- Docker Compose com:
  - API (FastAPI)
  - Worker (Celery)
  - Redis
  - MongoDB
  - Prometheus + Grafana

- Variáveis principais:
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

# Extensão Estratégica

---

## 13 · Plano de Evolução Modular

| Ação | Descrição | Prioridade |
|:---|:---|:---|
| Novo módulo | Nova pasta `modules/<nome>` seguindo padrão atual. | Alta |
| Nova intent | Atualizar dispatcher. | Alta |
| Novos schemas | Em `schemas/`. | Média |
| Atualizar README | Documentar novas funções. | Média |

---

## 14 · Estratégia de Correção Inteligente

| Etapa | Técnica | Ferramenta |
|:---|:---|:---|
| Limpeza | Regex simples. | Manual |
| Correção ortográfica | Spellcheck. | pyspellchecker |
| Normalização | Dicionário interno de termos. | Mapping |

---

## 15 · Expansão Multicanal

| Canal | Estratégia | Observação |
|:---|:---|:---|
| WebChat | WebSocket + frontend simples. | Alta |
| Telegram | Bot com Webhook. | Média |
| Slack | Slash commands + Webhook. | Média |
| Mobile | PWA ou App nativo. | Baixa |

---

## 16 · Fases de Crescimento

| Fase | Objetivo | Tecnologias |
|:---|:---|:---|
| Multi-Agente | WhatsApp + WebChat + Telegram. | FastAPI Routers |
| Inteligência | Correção + Fallbacks inteligentes. | NLP Toolkits |
| Memória | Sessão longa em MongoDB. | ContextDB |
| Aprendizado | Feedback loops para re-treino. | Fine-tuning |
| Agentes Autônomos | Ações disparadas automaticamente. | Event-driven microservices |

---

# ✅ Conclusão

O AgentOS One está estruturado para:
- Suportar múltiplos canais.
- Processar linguagem natural de forma inteligente.
- Aprender e se adaptar ao comportamento dos usuários.
- Escalar de forma modular e resiliente.

**É um sistema semântico operacional para empresas modernas.**

---
