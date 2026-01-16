
# Especificação Técnica - AgentOS One: Agente WhatsApp + Gateway Semântico + LLM

---

## 1 · Arquitetura Geral

### 1.1 Estrutura do Sistema

O **AgentOS One** é um sistema modular de backend construído para interpretar comandos de linguagem natural recebidos via múltiplos canais (principalmente WhatsApp) e processá-los via LLM, roteando as ações para módulos internos.

Fluxo geral:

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

## 2 · Endpoint `/semantic`

### 2.1 Objetivo

O endpoint `/semantic` recebe entradas de linguagem natural, interpreta usando um LLM, e direciona o comando para o módulo correspondente.

### 2.2 Estrutura da Requisição

```json
{
  "text": "Texto natural enviado pelo usuário.",
  "session_id": "ID opcional para contexto de sessão",
  "user_id": "ID opcional para rastreamento e personalização"
}
```

### 2.3 Estrutura da Resposta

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

## 3 · Agente WhatsApp

### 3.1 Objetivo

Capturar as mensagens recebidas dos usuários via WhatsApp, enviar ao endpoint `/semantic`, receber a resposta e retornar ao usuário.

### 3.2 Fluxo de Comunicação

1. Mensagem do cliente recebida via Webhook (Twilio, Zenvia ou API direta WhatsApp Business).
2. Mensagem enviada ao endpoint `/semantic`.
3. LLM interpreta, dispatcher roteia.
4. Resposta formatada e enviada de volta via WhatsApp.

### 3.3 Tecnologias

- **WhatsApp Business API** ou **Twilio API**.
- **Webhook HTTPS**.
- **Celery Worker** para envio assíncrono de respostas.

---

## 4 · LLM Client (Integração com Modelos de Linguagem)

### 4.1 Objetivo

Enviar o texto natural para o LLM (OpenAI, Gemini, etc.), extrair o intent e as entidades, e padronizar a resposta para o Dispatcher.

### 4.2 Funcionalidade

- Enviar texto ao modelo LLM.
- Receber JSON padronizado `{intent, entities, confidence}`.
- Implementar Mock LLM para desenvolvimento local.

### 4.3 Estrutura

```python
class LLMClient:
    async def get_intent_and_entities(self, text: str) -> dict:
        # Enviar texto ao provedor e interpretar a resposta
        ...
```

---

## 5 · Dispatcher de Intents

### 5.1 Objetivo

Mapear o intent reconhecido para o módulo/função correta e executar a ação.

### 5.2 Estrutura do Dispatcher

```python
INTENT_MAP = {
    "create_sale": sales_service.create_sale,
    "check_balance": banking_service.check_balance,
    "create_contact": people_service.create_contact,
    # Expandir conforme novos módulos
}

async def dispatch_intent(intent: str, entities: dict):
    target_function = INTENT_MAP.get(intent)
    if not target_function:
        raise ValueError(f"Intent '{intent}' não reconhecida.")
    return await target_function(entities)
```

---

## 6 · Módulos do AgentOS One

### 6.1 Objetivo

Cada módulo gerencia uma área de domínio específica (vendas, pessoas, tarefas, etc.).

### 6.2 Exemplo: Módulo `people_service.py`

```python
async def create_contact(entities: dict) -> dict:
    name = entities.get("name")
    email = entities.get("email")
    return {"status": "success", "message": f"Contato {name} criado com sucesso."}
```

---

## 7 · Segurança e Validação

### 7.1 Autenticação

- Endpoints protegidos por API Key ou JWT (via cabeçalho HTTP `Authorization`).

```python
async def authenticate(token: str = Header(...)):
    if token != settings.API_AUTH_TOKEN:
        raise HTTPException(status_code=401, detail="Unauthorized")
```

---

## 8 · Monitoramento e Performance

### 8.1 Objetivo

Garantir estabilidade e performance em ambiente produtivo.

### 8.2 Implementação

- Integrar **Prometheus** para monitoramento de:
  - Tempo de resposta do `/semantic`.
  - Taxa de erro do LLM.
  - Sucesso/falha dos dispatches.

```python
from prometheus_client import Summary

REQUEST_TIME = Summary('agentos_one_request_time_seconds', 'Time spent processing request')

@REQUEST_TIME.time()
async def process_request():
    ...
```

---

## 9 · Recursos Avançados Planejados

- Correção ortográfica leve antes do envio ao LLM.
- Memória de contexto por usuário/session_id.
- Cache semântico de intents/entidades frequentes (Redis).
- Rate-limiting por IP ou usuário.
- Websocket events para respostas em tempo real (opcional para interface web).

---

# 📌 Próximos Passos Técnicos

| Prioridade | Ação |
|:---|:---|
| Alta | Ativar Redis para cache e rate-limiting |
| Alta | Plugar cliente real OpenAI/Gemini no LLM Client |
| Média | Implementar fallback de intents e correção automática básica |
| Média | Criar testes unitários para dispatcher, llm_client e endpoint `/semantic` |
| Baixa | Integrar Prometheus + Grafana para métricas de produção |

---

# ✅ Resultado Esperado

Completando esta especificação, o AgentOS One estará:
- Pronto para produção real,
- Capaz de lidar com usuários exigentes via WhatsApp,
- Preparado para expansão multicanal e automações internas.

