# AgentOS LogLine Setup

**User:** dcamarilho (dcamarilho@gmail.com)  
**Created:** 5/9/2025 23:30  
**Updated:** 5/9/2025 23:52  
**Exported:** 7/28/2025 8:47  
**Link:** [https://chatgpt.com/c/681e81f7-0e0c-8008-a658-2092af9c6a9c](https://chatgpt.com/c/681e81f7-0e0c-8008-a658-2092af9c6a9c)  

## Prompt:
🔨 Gerando repositório AgentOS: LogLine…

Aqui está a estrutura do repositório e o código boilerplate para cada arquivo, implementando os conceitos discutidos (LogLine, ES/CQRS base, LLM Gateway, Policy Engine, Async placeholder, Exceções) usando FastAPI, Pydantic, Motor (MongoDB), LangChain (placeholder) e OPA (placeholder).

**Estrutura de Pastas:**

agentos_logline/
├── .env.example                 # Arquivo de exemplo para variáveis de ambiente
├── .gitignore                   # Padrão Python gitignore
├── README.md                    # Manifesto e instruções
├── requirements.txt             # Dependências Python
├── main.py                      # Ponto de entrada da aplicação FastAPI
├── config.py                    # Carregamento de configuração (env vars)
├── models/
│   └── log_event.py             # Modelo Pydantic central do LogEvent
├── schemas/
│   ├── api.py                   # Schemas para requisições/respostas da API
│   └── payload_base.py          # Schema base para payloads de intents
├── routes/
│   ├── __init__.py
│   ├── process_request.py       # Rota para processar comandos/entradas
│   └── timeline.py              # Rota para consultar a LogLine
├── services/
│   ├── __init__.py
│   ├── llm_gateway.py           # Orquestra LLM, validação, persistência
│   ├── rules_engine.py          # Interage com OPA para validação de políticas
│   ├── effect_engine.py         # Placeholder para lógica de efeitos colaterais (async)
│   ├── prelog_engine.py         # Lógica específica para pré-logs (WhatsApp, Links)
│   ├── policy_registry.py       # Gerencia definições de intents (schemas, permissões)
│   └── message_queue.py         # Placeholder para publicar eventos (Kafka/RabbitMQ)
├── repositories/
│   └── log_repo.py              # Camada de acesso ao Event Store (MongoDB)
├── intents/                     # Definições específicas de cada Intent
│   ├── __init__.py
│   ├── base.py                  # Classe base ou helpers para intents
│   ├── registrar_venda.py
│   ├── relato_quebra.py
│   ├── corrigir_evento.py
│   ├── fechar_turno.py
│   ├── relato_erro_operacional.py
│   └── propor_ajuste_politica.py
└── policies/                    # Onde as políticas OPA (.rego) residiriam
    └── example.rego             # Exemplo de política OPA

**Conteúdo dos Arquivos:**

**.env.example**

dotenv
# MongoDB Configuration
MONGO_URI="mongodb://localhost:27017"
MONGO_DB_NAME="agentos_logline_db"
MONGO_COLLECTION_NAME="log_events"

# OPA Configuration
OPA_URL="http://localhost:8181/v1/data/agentos/allow" # Ajuste o path da política

# LLM Configuration (Example for OpenAI)
LLM_PROVIDER="openai" # ou 'anthropic', 'huggingface', etc.
LLM_API_KEY="your_llm_api_key_here"
LLM_MODEL_NAME="gpt-4o-mini" # ou outro modelo

# Message Queue (Example for Kafka)
MESSAGE_QUEUE_TYPE="kafka" # ou 'rabbitmq', 'none'
KAFKA_BOOTSTRAP_SERVERS="localhost:9092"
KAFKA_TOPIC="logline_events"

# Application Settings
APP_TITLE="AgentOS: LogLine"
APP_VERSION="0.1.0"
DEBUG="True"

**.gitignore**

gitignore
# Python
__pycache__/
*.py[cod]
*$py.class
*.so
*.egg-info/
dist/
build/
venv/
.env
*.log

# IDEs
.idea/
.vscode/
*.swp

**README.md**

markdown
# AgentOS: LogLine

*A linha onde a verdade é registrada. A linha que governa a operação.*

---

## Introdução

O **AgentOS: LogLine** é um sistema operacional institucional cognitivo, onde tudo é registrado, validado e operado através de eventos estruturados — chamados de **logs** — interpretados por um LLM (Large Language Model).

Não há APIs internas. Não há chamadas diretas.
**Toda mutação nasce de linguagem. Toda realidade é construída na linha do tempo.**

---

## Princípios Fundamentais

### 1. **Tudo é Log**
Nenhuma ação é executada sem um `LogEvent`.
O sistema inteiro é operado por eventos registrados, com semântica clara e rastro.

### 2. **A Linha do Tempo é a Verdade**
A timeline (`LogLine`) é a única fonte confiável.
O banco de dados é apenas um reflexo eventual.
A linha é a origem, a memória, e a autoridade da operação.

### 3. **O LLM é o Executor da Linguagem**
O sistema é operado por LLMs.
Eles interpretam comandos humanos, mensagens externas ou sinais institucionais e geram logs válidos.

> O LLM observa, antecipa, ampara, corrige — e, em último caso, age.
> Mas **nunca apaga**.

### 4. **Todo Log tem um Autor e uma Testemunha**
Cada log precisa de:
- `actor`: quem iniciou o evento
- `witness`: quem valida, confirma ou presencia

Essa dupla cria a **coautoria institucional da verdade**.

### 5. **Freios e Contrapesos**
- Nenhum log é aceito sem:
  - Permissão (por papel/cargo)
  - Estrutura (schema de payload)
  - Contexto (estado atual da timeline)
- O LLM pode sugerir.
  **O sistema institucional aceita — ou recusa.**

### 6. **Erro com Boa Intenção é Permitido**
Falhas acontecem. Omissões não.
O sistema combate má-fé, não imperfeição.

> **Se está registrado com testemunha e intenção legítima, está protegido.**

---

## Casos Institucionais

| Situação                  | Autor     | Testemunha | Resultado derivado |
|---------------------------|-----------|------------|---------------------|
| Venda registrada          | Operador  | Cliente    | Produto entregue, estoque abatido |
| Quebra reportada          | Funcionário | Colega de turno | Gera sinalização e possível reposição |
| Falta de funcionário      | Chefe     | RH ou Sistema | Gera ausência formal com rastro |
| Erro corrigido            | Operador  | Gestor     | Corrige log anterior com justificativa |
| Turno encerrado           | Operador  | Sistema/colega | Só permitido se todos os logs exigidos estiverem na linha |

---

## Estrutura Técnica (Boilerplate)

Este repositório contém um boilerplate funcional para o AgentOS: LogLine.

**Tecnologias:**

*   **Framework:** FastAPI
*   **Banco de Dados (Event Store):** MongoDB (via Motor)
*   **Validação de Políticas:** Open Policy Agent (OPA) - *Requer servidor OPA rodando separadamente*
*   **LLM:** LangChain (com placeholders para diferentes provedores)
*   **Mensageria (Async):** Placeholder para Kafka/RabbitMQ
*   **Configuração:** Python-dotenv, Pydantic BaseSettings

**Como Rodar:**

1.  **Clone o repositório:**bash
    git clone <url-do-repositorio>
    cd agentos_logline
    2.  **Crie um ambiente virtual e ative-o:**bash
    python -m venv venv
    source venv/bin/activate # Linux/macOS
    # venv\Scripts\activate # Windows
    3.  **Instale as dependências:**bash
    pip install -r requirements.txt
    # Você pode precisar instalar dependências extras do Langchain
    # pip install langchain-openai langchain-anthropic etc.
    4.  **Configure o ambiente:**
    *   Copie `.env.example` para `.env`.
    *   Preencha as variáveis em `.env` (MONGO_URI, OPA_URL, LLM_API_KEY, etc.).
5.  **Inicie o servidor OPA (separadamente):**
    *   Faça o download do OPA.
    *   Execute-o em modo servidor, carregando suas políticas (ex: `policies/example.rego`):bash
        opa run --server policies/
        *   Certifique-se que `OPA_URL` no `.env` aponta para ele e inclui o path da sua regra principal (e.g., `http://localhost:8181/v1/data/agentos/allow`).
6.  **Inicie o servidor MongoDB (separadamente):**
    *   Certifique-se que o MongoDB está rodando e acessível pela `MONGO_URI`.
7.  **(Opcional) Inicie o Broker de Mensagens (Kafka/RabbitMQ):**
    *   Se configurado para usar um, inicie o broker.
8.  **Execute a aplicação FastAPI:**bash
    uvicorn main:app --reload
    9.  **Acesse a documentação da API:**
    *   Abra o navegador em `http://127.0.0.1:8000/docs`.
    *   Teste o endpoint `POST /process-request` e `GET /timeline`.

**Próximos Passos:**

*   Implementar a lógica real do LLM no `LLMGateway`.
*   Desenvolver políticas OPA detalhadas em `policies/`.
*   Implementar a publicação/consumo real na fila de mensagens.
*   Construir serviços consumidores (projections) para criar Read Models.
*   Adicionar autenticação/autorização robusta.
*   Refinar os schemas e a lógica dos `intents`.

**requirements.txt**

txt
fastapi
uvicorn[standard]
pydantic
pydantic-settings # Substitui decouple/dotenv diretamente com Pydantic
motor # Async MongoDB driver
requests # Para chamar OPA API
langchain # Core Langchain
langchain-core
# Adicione o provider LLM específico, ex:
# langchain-openai
# langchain-anthropic
# langchain-google-genai
# Adicione o driver da fila de mensagens, ex:
# kafka-python-ng
# pika

**main.py**

python
import logging
from contextlib import asynccontextmanager

import uvicorn
from fastapi import FastAPI, Depends, Request, status
from fastapi.exceptions import RequestValidationError
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import JSONResponse
from motor.motor_asyncio import AsyncIOMotorClient

from config import settings
from models.log_event import LogEvent  # Import base model for reference
from repositories.log_repo import LogRepository
from routes import process_request, timeline
from services.llm_gateway import LLMGateway
from services.message_queue import MessageQueuePublisher # Placeholder
from services.policy_registry import PolicyRegistry
from services.rules_engine import RulesEngine
# Import LLM Client based on config (example placeholder)
# from langchain_openai import ChatOpenAI
# from langchain_anthropic import ChatAnthropic

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

# Placeholder for global resources like DB client, LLM client etc.
app_lifespan_resources = {}

@asynccontextmanager
async def lifespan(app: FastAPI):
    """
    Manage application lifespan events (startup and shutdown).
    Connect to database, initialize clients, etc.
    """
    logger.info("Application startup...")
    # Connect to MongoDB
    logger.info(f"Connecting to MongoDB at {settings.MONGO_URI}...")
    mongo_client = AsyncIOMotorClient(settings.MONGO_URI)
    db = mongo_client[settings.MONGO_DB_NAME]
    app_lifespan_resources["db_client"] = mongo_client
    app_lifespan_resources["db"] = db
    logger.info("MongoDB connection established.")

    # Initialize Log Repository
    log_repo = LogRepository(db[settings.MONGO_COLLECTION_NAME])
    app_lifespan_resources["log_repo"] = log_repo

    # Initialize Policy Registry and load intents
    policy_registry = PolicyRegistry()
    policy_registry.load_intents_from_directory("intents")
    app_lifespan_resources["policy_registry"] = policy_registry
    logger.info(f"Loaded {len(policy_registry.get_registered_intents())} intents.")

    # Initialize Rules Engine (OPA Client)
    rules_engine = RulesEngine(opa_url=settings.OPA_URL, policy_registry=policy_registry)
    app_lifespan_resources["rules_engine"] = rules_engine
    logger.info(f"Rules Engine configured for OPA at {settings.OPA_URL}.")

    # Initialize Message Queue Publisher (Placeholder)
    mq_publisher = MessageQueuePublisher(
        queue_type=settings.MESSAGE_QUEUE_TYPE,
        kafka_brokers=settings.KAFKA_BOOTSTRAP_SERVERS,
        kafka_topic=settings.KAFKA_TOPIC,
        # Add RabbitMQ settings if needed
    )
    await mq_publisher.connect() # Placeholder connect
    app_lifespan_resources["mq_publisher"] = mq_publisher
    logger.info(f"Message Queue Publisher initialized (Type: {settings.MESSAGE_QUEUE_TYPE}).")

    # Initialize LLM Client (Placeholder)
    logger.info(f"Initializing LLM Client (Provider: {settings.LLM_PROVIDER}, Model: {settings.LLM_MODEL_NAME})")
    # Example: Choose client based on config
    llm_client = None
    # if settings.LLM_PROVIDER == "openai":
    #     llm_client = ChatOpenAI(api_key=settings.LLM_API_KEY, model=settings.LLM_MODEL_NAME)
    # elif settings.LLM_PROVIDER == "anthropic":
    #      llm_client = ChatAnthropic(api_key=settings.LLM_API_KEY, model=settings.LLM_MODEL_NAME)
    # else:
    #     logger.warning(f"Unsupported LLM Provider: {settings.LLM_PROVIDER}. LLM Gateway will use placeholders.")
    # For boilerplate, we use a placeholder/mock
    # TODO: Replace with actual Langchain client initialization
    app_lifespan_resources["llm_client"] = llm_client # Store None or the actual client
    logger.info("LLM Client placeholder initialized.")

    # Initialize LLM Gateway Service
    llm_gateway = LLMGateway(
        log_repo=log_repo,
        policy_registry=policy_registry,
        rules_engine=rules_engine,
        mq_publisher=mq_publisher,
        llm_client=llm_client # Pass the initialized client or None
    )
    app_lifespan_resources["llm_gateway"] = llm_gateway
    logger.info("LLM Gateway service initialized.")

    yield # Application runs here

    # Shutdown
    logger.info("Application shutdown...")
    await mq_publisher.disconnect() # Placeholder disconnect
    app_lifespan_resources["db_client"].close()
    logger.info("MongoDB connection closed.")
    logger.info("Application shutdown complete.")

# --- FastAPI App Initialization ---
app = FastAPI(
    title=settings.APP_TITLE,
    version=settings.APP_VERSION,
    lifespan=lifespan,
    # Add other FastAPI configurations like description, contact, etc.
)

# --- Middleware ---
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"], # Configure allowed origins properly for production
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# --- Exception Handlers ---
@app.exception_handler(RequestValidationError)
async def validation_exception_handler(request: Request, exc: RequestValidationError):
    # Log the validation error details
    logger.error(f"Request validation error: {exc.errors()}")
    return JSONResponse(
        status_code=status.HTTP_422_UNPROCESSABLE_ENTITY,
        content={"detail": exc.errors(), "body": exc.body}, # Include body for debugging
    )

@app.exception_handler(Exception)
async def general_exception_handler(request: Request, exc: Exception):
    # Log the unexpected error
    logger.exception(f"An unexpected error occurred: {exc}") # Use logger.exception to include traceback
    return JSONResponse(
        status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
        content={"detail": "An internal server error occurred."},
    )

# --- Dependency Injection Setup ---
# Define functions to easily inject initialized services into routes

def get_log_repo() -> LogRepository:
    return app_lifespan_resources["log_repo"]

def get_llm_gateway() -> LLMGateway:
    return app_lifespan_resources["llm_gateway"]

def get_policy_registry() -> PolicyRegistry:
    return app_lifespan_resources["policy_registry"]

# --- Include Routers ---
app.include_router(process_request.router, prefix="/api/v1", tags=["Commands"])
app.include_router(timeline.router, prefix="/api/v1", tags=["Queries"])

# --- Root Endpoint ---
@app.get("/", tags=["Status"])
async def read_root():
    """Provides basic status information about the API."""
    return {
        "status": "ok",
        "message": f"Welcome to {settings.APP_TITLE} v{settings.APP_VERSION}",
        "log_event_model_fields": list(LogEvent.model_fields.keys()) # Example introspection
        }

# --- Main Execution ---
if __name__ == "__main__":
    uvicorn.run(
        "main:app",
        host="0.0.0.0",
        port=8000,
        reload=settings.DEBUG, # Use reload only in development
        log_level="info"
    )

**config.py**

python
from pydantic_settings import BaseSettings, SettingsConfigDict
from typing import Optional

class Settings(BaseSettings):
    """Application configuration settings loaded from environment variables."""
    # Application Info
    APP_TITLE: str = "AgentOS: LogLine"
    APP_VERSION: str = "0.1.0"
    DEBUG: bool = False

    # MongoDB Configuration
    MONGO_URI: str
    MONGO_DB_NAME: str = "agentos_logline_db"
    MONGO_COLLECTION_NAME: str = "log_events"

    # OPA Configuration
    OPA_URL: str # Example: "http://localhost:8181/v1/data/agentos/allow"

    # LLM Configuration
    LLM_PROVIDER: str = "none" # 'openai', 'anthropic', 'huggingface', 'none'
    LLM_API_KEY: Optional[str] = None
    LLM_MODEL_NAME: Optional[str] = None # e.g., "gpt-4o-mini"

    # Message Queue Configuration
    MESSAGE_QUEUE_TYPE: str = "none" # 'kafka', 'rabbitmq', 'none'
    KAFKA_BOOTSTRAP_SERVERS: Optional[str] = None # e.g., "localhost:9092"
    KAFKA_TOPIC: Optional[str] = "logline_events"
    # Add RabbitMQ settings if needed (e.g., RABBITMQ_URI)

    # Define model_config to load from .env file
    model_config = SettingsConfigDict(
        env_file='.env',
        env_file_encoding='utf-8',
        extra='ignore' # Ignore extra fields in .env
    )

# Create a single instance of the settings to be imported across the application
settings = Settings()

# Example of accessing settings:
# from config import settings
# print(settings.MONGO_URI)

**models/log_event.py**

python
import uuid
from datetime import datetime
from typing import Optional, Dict, Any, Literal, List

from pydantic import BaseModel, Field, validator

# Define possible statuses for a log event
LogEventStatus = Literal[
    "pending_validation", # For pre-logs needing human review
    "proposed",           # Proposed by LLM, before policy check
    "validated",          # Passed policy checks, persisted
    "processing",         # Effects are being processed (async)
    "completed",          # Effects processed successfully
    "failed",             # Failed policy check or effect processing
    "corrected",          # This event has been corrected by another event
    "anulled",            # This event has been anulled by another event
]

class LogEvent(BaseModel):
    """
    Represents a single, immutable event in the AgentOS: LogLine.
    This is the core data structure.
    """
    id: str = Field(default_factory=lambda: f"evt_{uuid.uuid4()}", alias="_id") # Use _id for MongoDB compatibility
    intent: str = Field(..., description="The semantic action being recorded (e.g., 'registrar_venda').")
    actor: str = Field(..., description="Identifier of the user, system, or entity initiating the event.")
    witness: Optional[str] = Field(None, description="Identifier of the entity validating, confirming, or witnessing the event.")
    payload: Dict[str, Any] = Field(..., description="Structured data associated with the intent, validated against the intent's schema.")
    timestamp: datetime = Field(default_factory=datetime.utcnow, description="Timestamp when the event was *validated* and recorded.")
    source: str = Field(..., description="Origin of the event data (e.g., 'llm_gateway', 'whatsapp', 'link_cliente', 'system').")
    status: LogEventStatus = Field("proposed", description="Current status of the log event in its lifecycle.")
    comment: Optional[str] = Field(None, description="Optional human-readable comment about the event.")
    tags: Optional[List[str]] = Field(default_factory=list, description="Optional tags for categorization or filtering.")
    correction_ref: Optional[str] = Field(None, description="If this event corrects/anuls another, stores the ID of the original event.")
    processing_errors: Optional[List[str]] = Field(default_factory=list, description="Errors encountered during asynchronous effect processing.")

    # Configuration for Pydantic model
    model_config = {
        "populate_by_name": True, # Allows using '_id' or 'id'
        "json_schema_extra": {
            "example": {
                "id": "evt_123e4567-e89b-12d3-a456-426614174000",
                "intent": "registrar_venda",
                "actor": "user:maria_silva",
                "witness": "system:checkout_flow",
                "payload": {
                    "product_id": "prod_abc",
                    "quantity": 2,
                    "customer_id": "cust_xyz",
                    "price": 19.99
                },
                "timestamp": "2023-10-27T10:00:00.000Z",
                "source": "llm_gateway",
                "status": "validated",
                "comment": "Venda realizada via interface web.",
                "tags": ["web", "sales"],
                "correction_ref": None,
                "processing_errors": []
            }
        }
    }

    # Ensure immutability conceptually (enforced by repository logic)
    # Pydantic v2 doesn't have simple immutable config like v1's Config.allow_mutation = False
    # Immutability is mainly enforced by how we use the model (never update in place).

**schemas/api.py**

python
from typing import List, Optional, Any, Dict
from pydantic import BaseModel, Field

from models.log_event import LogEvent # Import for response model

class ProcessRequestInput(BaseModel):
    """Input schema for the /process-request endpoint."""
    raw_input: str = Field(..., description="The natural language command or data input.")
    source: str = Field(..., description="Origin of the input (e.g., 'web_ui', 'whatsapp', 'link_cliente', 'api_integration').")
    actor_id: str = Field(..., description="Identifier of the user/system initiating the request (obtained via authentication).")
    witness_id: Optional[str] = Field(None, description="Optional suggested witness for the action.")
    context: Optional[Dict[str, Any]] = Field(default_factory=dict, description="Additional context for the LLM (e.g., current screen, previous interaction ID).")

    model_config = {
        "json_schema_extra": {
            "example": {
                "raw_input": "Registrar venda de 2 unidades do produto prod_abc para o cliente cust_xyz por 19.99 cada.",
                "source": "web_ui",
                "actor_id": "user:maria_silva",
                "witness_id": "system:checkout_flow",
                "context": {"session_id": "sess_123"}
            }
        }
    }

class ProcessRequestResponse(BaseModel):
    """Response schema for the /process-request endpoint."""
    success: bool
    message: str
    log_event: Optional[LogEvent] = None # The created event if successful
    validation_errors: Optional[List[str]] = None # Errors from RulesEngine/OPA

class TimelineQueryResponse(BaseModel):
    """Response schema for the /timeline endpoint."""
    events: List[LogEvent]
    total_count: int
    limit: int
    offset: int

**schemas/payload_base.py**

python
from pydantic import BaseModel

class BasePayload(BaseModel):
    """
    Base class for all intent payloads.
    Can include common fields or validation logic if needed in the future.
    """
    pass

    # Example of a common field if needed:
    # request_correlation_id: Optional[str] = None

**routes/__init__.py** (Empty file)

**routes/process_request.py**

python
import logging
from fastapi import APIRouter, Depends, HTTPException, status, Body

from main import get_llm_gateway # Import dependency getter
from services.llm_gateway import LLMGateway
from schemas.api import ProcessRequestInput, ProcessRequestResponse

logger = logging.getLogger(__name__)
router = APIRouter()

@router.post(
    "/process-request",
    response_model=ProcessRequestResponse,
    summary="Process Natural Language or Structured Command",
    description="Receives input, interprets via LLM, validates policies, and attempts to create a LogEvent.",
)
async def process_command_endpoint(
    request_input: ProcessRequestInput = Body(...),
    llm_gateway: LLMGateway = Depends(get_llm_gateway),
    # TODO: Add dependency for getting authenticated actor_id securely
    # current_user: User = Depends(get_current_active_user) # Example
):
    """
    Handles incoming commands or data inputs.
    1. Uses LLMGateway to interpret the input.
    2. Validates the proposed action against institutional policies via RulesEngine/OPA.
    3. If valid, persists the LogEvent via LogRepository.
    4. Publishes the event to a message queue (async).
    5. Returns the result, including the created LogEvent or validation errors.
    """
    # In a real app, actor_id should come from a trusted auth system, not the request body directly
    # For boilerplate, we use the one provided, but flag this as insecure.
    logger.warning("Using actor_id directly from request body - replace with proper authentication!")
    actor_id = request_input.actor_id

    try:
        result = await llm_gateway.process_command(
            raw_input=request_input.raw_input,
            source=request_input.source,
            actor_id=actor_id, # Use authenticated actor
            suggested_witness_id=request_input.witness_id,
            context=request_input.context,
        )

        if result.success:
            logger.info(f"Successfully processed request for actor {actor_id}. Event ID: {result.log_event.id}")
            return ProcessRequestResponse(
                success=True,
                message="Command processed and log event created successfully.",
                log_event=result.log_event
            )
        else:
            logger.warning(f"Request validation failed for actor {actor_id}. Reasons: {result.validation_errors}")
            # Return 400 Bad Request if validation fails due to policy
            # Distinguish between validation failure (400) and internal errors (500 handled by exception handler)
            raise HTTPException(
                status_code=status.HTTP_400_BAD_REQUEST,
                detail={"message": result.message, "validation_errors": result.validation_errors}
            )

    except ValueError as ve:
        # Specific known errors from the gateway (e.g., intent not found)
        logger.error(f"Value error during processing for actor {actor_id}: {ve}")
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(ve)
        )
    except Exception as e:
        # Catch unexpected errors during processing (already logged by global handler)
        logger.exception(f"Unexpected error processing request for actor {actor_id}: {e}")
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail="An internal error occurred while processing the request."
        )

**routes/timeline.py**

python
import logging
from typing import Optional, List

from fastapi import APIRouter, Depends, Query, HTTPException, status

from main import get_log_repo # Import dependency getter
from repositories.log_repo import LogRepository
from schemas.api import TimelineQueryResponse
from models.log_event import LogEvent # For response model typing

logger = logging.getLogger(__name__)
router = APIRouter()

@router.get(
    "/timeline",
    response_model=TimelineQueryResponse,
    summary="Query the LogLine Event Stream",
    description="Retrieves events from the immutable LogLine, supporting filtering and pagination."
)
async def get_timeline_endpoint(
    limit: int = Query(100, ge=1, le=1000, description="Number of events to return."),
    offset: int = Query(0, ge=0, description="Number of events to skip."),
    intent: Optional[str] = Query(None, description="Filter by intent name."),
    actor: Optional[str] = Query(None, description="Filter by actor ID."),
    witness: Optional[str] = Query(None, description="Filter by witness ID."),
    source: Optional[str] = Query(None, description="Filter by event source."),
    status: Optional[str] = Query(None, description="Filter by event status."),
    tags: Optional[List[str]] = Query(None, description="Filter by tags (events must contain all specified tags)."),
    start_time: Optional[str] = Query(None, description="ISO 8601 format start time (inclusive)."),
    end_time: Optional[str] = Query(None, description="ISO 8601 format end time (exclusive)."),
    log_repo: LogRepository = Depends(get_log_repo),
):
    """
    Provides read access to the LogLine (Event Store).

    This endpoint **reads directly from the event store (MongoDB collection)**.
    In a full CQRS implementation, complex queries might hit dedicated Read Models
    updated asynchronously, but this provides direct timeline access.
    """
    try:
        events, total_count = await log_repo.get_timeline(
            limit=limit,
            offset=offset,
            intent_filter=intent,
            actor_filter=actor,
            witness_filter=witness,
            source_filter=source,
            status_filter=status,
            tags_filter=tags,
            start_time_filter=start_time,
            end_time_filter=end_time,
        )
        logger.info(f"Timeline query successful: returning {len(events)} events out of {total_count} total.")
        return TimelineQueryResponse(
            events=events,
            total_count=total_count,
            limit=limit,
            offset=offset,
        )
    except ValueError as ve:
         # Handle potential errors like invalid date format from repo layer
        logger.error(f"Invalid query parameter: {ve}")
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=f"Invalid query parameter: {ve}"
        )
    except Exception as e:
        logger.exception("Error retrieving timeline from repository.")
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail="Failed to retrieve timeline data."
        )

**services/__init__.py** (Empty file)

**services/llm_gateway.py**

python
import logging
from typing import Any, Dict, Optional

# Placeholder for Langchain imports
# from langchain_core.prompts import ChatPromptTemplate
# from langchain_core.output_parsers import StrOutputParser, JsonOutputParser
# from langchain_core.runnables import RunnablePassthrough

from models.log_event import LogEvent
from repositories.log_repo import LogRepository
from services.policy_registry import PolicyRegistry
from services.rules_engine import RulesEngine, ValidationResult
from services.message_queue import MessageQueuePublisher
from services.prelog_engine import PrelogEngine # Import prelog helper
from schemas.api import ProcessRequestResponse # For return type hint

logger = logging.getLogger(__name__)

class LLMGateway:
    """
    Service responsible for interpreting input, orchestrating validation,
    and triggering the persistence of LogEvents.
    """
    def __init__(
        self,
        log_repo: LogRepository,
        policy_registry: PolicyRegistry,
        rules_engine: RulesEngine,
        mq_publisher: MessageQueuePublisher,
        llm_client: Optional[Any] = None, # Actual Langchain client
    ):
        self.log_repo = log_repo
        self.policy_registry = policy_registry
        self.rules_engine = rules_engine
        self.mq_publisher = mq_publisher
        self.llm_client = llm_client # Store the LLM client (e.g., ChatOpenAI instance)
        self.prelog_engine = PrelogEngine() # Instantiate prelog helper

        # --- Placeholder Langchain Chain Setup ---
        # TODO: Replace with actual Langchain implementation
        # This requires defining prompts, output parsers, and potentially RAG.
        # Example structure:
        # prompt = ChatPromptTemplate.from_messages(...)
        # parser = JsonOutputParser(pydantic_object=SomeIntermediateSchema)
        # self.interpretation_chain = (
        #     {"context": RunnablePassthrough(), "input": RunnablePassthrough()}
        #     | prompt
        #     | self.llm_client
        #     | parser
        # )
        logger.warning("LLM interpretation chain is using placeholders. Implement actual Langchain logic.")
        self.interpretation_chain = None # Placeholder

    async def _interpret_input(self, raw_input: str, context: Dict[str, Any]) -> Dict[str, Any]:
        """
        Placeholder for LLM interpretation logic using Langchain.
        Should return a dictionary resembling a proposed LogEvent payload structure.
        """
        if not self.interpretation_chain or not self.llm_client:
            logger.warning("LLM Client or chain not initialized. Using dummy interpretation.")
            # --- Dummy Interpretation Logic ---
            if "venda" in raw_input.lower():
                intent = "registrar_venda"
                payload = {"product_id": "dummy_prod", "quantity": 1, "customer_id": "dummy_cust", "price": 10.0}
            elif "quebra" in raw_input.lower():
                intent = "relato_quebra"
                payload = {"item_id": "dummy_item", "reason": "dropped", "quantity": 1}
            elif "corrigir" in raw_input.lower():
                intent = "corrigir_evento"
                payload = {"target_event_id": "evt_dummy_old", "reason": "typo", "corrected_payload": {"price": 9.99}}
            else:
                intent = "unknown_intent"
                payload = {"raw": raw_input}
            return {"intent": intent, "payload": payload}
            # --- End Dummy Logic ---

        # TODO: Replace with actual Langchain invocation
        # try:
        #     # Pass input and context to the Langchain chain
        #     result = await self.interpretation_chain.ainvoke({"input": raw_input, "context": context})
        #     # Process 'result' which should contain intent, payload etc. based on your parser
        #     return result # Assuming result is the dict { "intent": "...", "payload": {...} }
        # except Exception as e:
        #     logger.exception(f"Langchain interpretation failed: {e}")
        #     raise ValueError("Failed to interpret input using LLM.") from e

    async def process_command(
        self,
        raw_input: str,
        source: str,
        actor_id: str,
        suggested_witness_id: Optional[str],
        context: Optional[Dict[str, Any]] = None,
    ) -> ProcessRequestResponse:
        """
        Main orchestration logic for processing a command.
        """
        context = context or {}
        try:
            # 1. Interpret Input using LLM (Placeholder)
            interpretation = await self._interpret_input(raw_input, context)
            intent_name = interpretation.get("intent")
            proposed_payload = interpretation.get("payload", {})

            if not intent_name or intent_name == "unknown_intent":
                logger.warning(f"LLM could not determine intent for input: {raw_input}")
                raise ValueError("Could not determine the intended action from the input.")

            # 2. Validate Intent and Schema
            if not self.policy_registry.is_intent_registered(intent_name):
                logger.error(f"Attempted to use unregistered intent: {intent_name}")
                raise ValueError(f"Intent '{intent_name}' is not recognized by the system.")

            payload_schema = self.policy_registry.get_intent_schema(intent_name)
            try:
                # Validate and parse the LLM's proposed payload against the official schema
                validated_payload = payload_schema(**proposed_payload)
            except Exception as e: # Catch Pydantic validation errors etc.
                logger.error(f"LLM proposed payload failed schema validation for intent '{intent_name}'. Errors: {e}. Payload: {proposed_payload}")
                raise ValueError(f"Proposed action data is invalid for intent '{intent_name}': {e}")

            # 3. Determine Witness (Basic Logic - needs refinement)
            # Policy engine should ideally dictate witness requirements
            # For now, use suggested or fallback to system/actor if needed by policy.
            witness_id = suggested_witness_id # Or derive based on intent/policy

            # 4. Handle Pre-Logs (WhatsApp, Links, etc.)
            status = "proposed" # Default status before validation
            if self.prelog_engine.needs_prelog_handling(source):
                # Example: Mark for human validation if from WhatsApp
                status, witness_id = self.prelog_engine.handle_prelog(
                    source=source,
                    actor_id=actor_id,
                    witness_id=witness_id
                )
                # If status becomes 'pending_validation', we might skip OPA check here
                # and rely on a human validation step triggering a *new* event later.
                # For this boilerplate, let's assume prelog handling adjusts witness/status
                # but we still proceed to OPA validation if not 'pending_validation'.

            if status == "pending_validation":
                 # TODO: Implement logic to store this pre-log state and notify humans.
                 # For now, we'll just return a specific response.
                 logger.info(f"Input from source '{source}' requires manual validation (Pre-Log).")
                 # We might still create a LogEvent with 'pending_validation' status
                 # Or handle it completely separately. Let's create the event for tracking.
                 # Bypass OPA check for pending items.
                 pre_log_event_data = LogEvent(
                     intent=intent_name,
                     actor=actor_id,
                     witness=witness_id, # Might be 'human_validator_pool'
                     payload=validated_payload.model_dump(),
                     source=source,
                     status=status,
                     comment="Awaiting manual validation."
                 )
                 # Persist this preliminary event
                 # Note: Should this skip OPA? Arguably yes, as it's not yet an official action.
                 # Let's persist it directly for tracking the request.
                 created_event = await self.log_repo.append_event(pre_log_event_data)
                 logger.info(f"Pre-Log event created with ID {created_event.id} requiring validation.")
                 # Don't publish to main queue yet? Or publish to a specific pre-log queue?
                 # await self.mq_publisher.publish_event(created_event) # Decide if needed
                 return ProcessRequestResponse(
                     success=True, # Request received, but action pending
                     message="Input received and requires manual validation.",
                     log_event=created_event
                 )

            # 5. Construct Proposed LogEvent
            proposed_event = LogEvent(
                intent=intent_name,
                actor=actor_id,
                witness=witness_id, # Determined witness
                payload=validated_payload.model_dump(), # Use validated & parsed payload
                source=source,
                status="proposed", # Status before OPA check
                comment=f"Proposed via {source}." # Basic comment
            )

            # 6. Validate Against Institutional Policies (OPA)
            validation_result: ValidationResult = await self.rules_engine.validate_event(proposed_event)

            if not validation_result.allowed:
                logger.warning(f"Policy validation failed for proposed event {proposed_event.intent} by {actor_id}. Reasons: {validation_result.reasons}")
                return ProcessRequestResponse(
                    success=False,
                    message="Action rejected by institutional policy.",
                    validation_errors=validation_result.reasons
                )

            # 7. Persist Validated Event
            logger.info(f"Policy validation successful for event {proposed_event.intent} by {actor_id}. Persisting...")
            # Update status to validated AFTER passing checks
            proposed_event.status = "validated"
            proposed_event.timestamp = datetime.utcnow() # Set timestamp on successful validation/append

            created_event = await self.log_repo.append_event(proposed_event)
            logger.info(f"LogEvent {created_event.id} ({created_event.intent}) persisted successfully.")

            # 8. Publish Event to Message Queue (for async processing/projections)
            await self.mq_publisher.publish_event(created_event)

            # 9. Return Success
            return ProcessRequestResponse(
                success=True,
                message="Command processed and log event created successfully.",
                log_event=created_event
            )

        except ValueError as ve:
            logger.error(f"Value error during command processing: {ve}")
            # Reraise to be caught by the endpoint handler
            raise
        except Exception as e:
            logger.exception(f"Unexpected error in LLMGateway during command processing: {e}")
            # Reraise as a generic exception
            raise RuntimeError("Internal error processing command.") from e

**services/rules_engine.py**

python
import logging
from typing import List, Optional, Dict, Any
from dataclasses import dataclass

import httpx # Use httpx for async HTTP requests

from models.log_event import LogEvent
from services.policy_registry import PolicyRegistry
from config import settings # To potentially get OPA URL if not passed explicitly

logger = logging.getLogger(__name__)

@dataclass
class ValidationResult:
    """Result of a policy validation check."""
    allowed: bool
    reasons: Optional[List[str]] = None

class RulesEngine:
    """
    Service responsible for validating proposed LogEvents against
    institutional policies using Open Policy Agent (OPA).
    """
    def __init__(self, opa_url: str, policy_registry: PolicyRegistry):
        if not opa_url:
            raise ValueError("OPA_URL must be configured to use the RulesEngine.")
        self.opa_url = opa_url
        self.policy_registry = policy_registry
        # Use httpx.AsyncClient for efficient connection pooling
        self.http_client = httpx.AsyncClient(timeout=10.0) # Adjust timeout as needed
        logger.info(f"RulesEngine initialized. OPA endpoint: {self.opa_url}")

    async def validate_event(self, event: LogEvent) -> ValidationResult:
        """
        Validates a proposed LogEvent against OPA policies.
        """
        # 1. Basic Permission Check (Role-based - can be done here or in OPA)
        # Example: Check if actor's role is allowed for the intent
        required_roles = self.policy_registry.get_intent_permissions(event.intent)
        # This assumes actor_id format is like 'role:identifier' e.g., 'user:maria_silva'
        # TODO: Implement proper role extraction based on your user management system
        actor_role = event.actor.split(":")[0] if ":" in event.actor else "unknown"

        if actor_role not in required_roles.get("actor", []):
             reason = f"Actor role '{actor_role}' does not have permission for intent '{event.intent}'."
             logger.warning(f"Basic permission check failed: {reason}")
             return ValidationResult(allowed=False, reasons=[reason])
        # Add similar check for witness if needed

        # 2. Prepare Input for OPA
        # The input structure should match what your OPA policies expect.
        # Typically includes the event itself and potentially relevant context.
        opa_input = {
            "input": {
                "event": event.model_dump(mode='json'), # Send event data as JSON
                # Add other relevant context if needed by policies
                # "current_state": await self._get_relevant_state(event),
            }
        }
        logger.debug(f"Sending input to OPA: {opa_input}")

        # 3. Call OPA Endpoint
        try:
            response = await self.http_client.post(self.opa_url, json=opa_input)
            response.raise_for_status() # Raise exception for 4xx/5xx responses
            opa_result = response.json()
            logger.debug(f"Received result from OPA: {opa_result}")

        except httpx.RequestError as e:
            logger.exception(f"Could not connect to OPA at {self.opa_url}: {e}")
            return ValidationResult(allowed=False, reasons=[f"Failed to reach policy server: {e}"])
        except httpx.HTTPStatusError as e:
            logger.exception(f"OPA returned an error status {e.response.status_code}: {e.response.text}")
            return ValidationResult(allowed=False, reasons=[f"Policy server error: {e.response.status_code}"])
        except Exception as e:
            logger.exception(f"An unexpected error occurred during OPA call: {e}")
            return ValidationResult(allowed=False, reasons=["Unexpected error during policy validation."])

        # 4. Parse OPA Result
        # Adapt this based on the structure of your OPA policy response.
        # Assuming the policy returns {"result": {"allow": bool, "reasons": [...]}}
        # Or simpler {"result": bool} if the endpoint path directly gives allow/deny
        allowed = False
        reasons = ["Policy evaluation failed or returned unexpected format."] # Default reason

        if isinstance(opa_result, dict):
            # Handle complex result structure like {"result": {"allow": ..., "reasons": ...}}
            if 'result' in opa_result:
                if isinstance(opa_result['result'], dict):
                   allow_value = opa_result['result'].get('allow')
                   if isinstance(allow_value, bool):
                       allowed = allow_value
                       reasons = opa_result['result'].get('reasons', []) if not allowed else []
                   else:
                        logger.error(f"OPA result 'allow' field is not a boolean: {opa_result['result']}")
                # Handle simple result structure like {"result": true}
                elif isinstance(opa_result['result'], bool):
                    allowed = opa_result['result']
                    reasons = [] if allowed else ["Policy denied the request."]
                else:
                     logger.error(f"OPA 'result' field has unexpected type: {type(opa_result['result'])}")
            # Handle direct boolean result if OPA path gives true/false
            elif isinstance(opa_result.get('allow'), bool): # Check if 'allow' exists at top level
                 allowed = opa_result['allow']
                 reasons = [] if allowed else ["Policy denied the request."]
            else:
                logger.error(f"OPA response structure not recognized: {opa_result}")

        return ValidationResult(allowed=allowed, reasons=reasons)

    # --- Helper for context (if needed) ---
    # async def _get_relevant_state(self, event: LogEvent) -> Dict[str, Any]:
    #     """
    #     Placeholder: Fetches relevant current state needed for policy decisions.
    #     This would query Read Models based on IDs in the event payload.
    #     Example: Get current stock level for 'registrar_venda'.
    #     """
    #     # In a real app, query Read Models based on event.payload contents
    #     # E.g., if event.intent == 'registrar_venda':
    #     #   product_id = event.payload.get('product_id')
    #     #   stock_level = await read_model_service.get_stock(product_id)
    #     #   return {"product_stock": stock_level}
    #     return {}

    async def close(self):
        """Closes the underlying HTTP client."""
        await self.http_client.aclose()
        logger.info("RulesEngine HTTP client closed.")

**services/effect_engine.py**

python
import logging
from models.log_event import LogEvent

logger = logging.getLogger(__name__)

class EffectEngine:
    """
    Placeholder service representing the logic that reacts to validated LogEvents.
    In a real CQRS system, this logic would reside in separate asynchronous
    consumers (Projection Services) listening to the message queue.

    This class demonstrates *what* might happen after an event is logged.
    """

    async def handle_event(self, event: LogEvent):
        """
        Processes side effects or updates read models based on a validated event.
        This would be called by an async consumer.
        """
        logger.info(f"EffectEngine processing event: {event.id} ({event.intent})")

        # Example effect logic based on intent
        if event.intent == "registrar_venda":
            await self._handle_registrar_venda(event)
        elif event.intent == "relato_quebra":
            await self._handle_relato_quebra(event)
        elif event.intent == "corrigir_evento":
            await self._handle_corrigir_evento(event)
        # Add handlers for other intents...
        else:
            logger.debug(f"No specific effect handler for intent: {event.intent}")

        # TODO: Update the event status in the LogStore or a separate tracking DB
        # Example: Mark event as 'completed' or 'failed' if effects fail
        # Be careful directly modifying the original event store; usually update read models.

    async def _handle_registrar_venda(self, event: LogEvent):
        """Placeholder: Update inventory read model, notify shipping, etc."""
        product_id = event.payload.get("product_id")
        quantity = event.payload.get("quantity")
        customer_id = event.payload.get("customer_id")
        logger.info(f"EFFECT: Venda registrada for {quantity} of {product_id} to {customer_id}.")
        # --- Real Implementation Examples ---
        # 1. Update Inventory Read Model:
        #    await inventory_projection.decrease_stock(product_id, quantity, event.id)
        # 2. Update Customer Balance Read Model:
        #    await finance_projection.record_purchase(customer_id, event.payload.get('price') * quantity, event.id)
        # 3. Trigger Shipping Process:
        #    await shipping_service_client.initiate_delivery(order_details=event.payload, event_id=event.id)
        # 4. Send Confirmation Email:
        #    await email_service.send_order_confirmation(customer_id, event.payload)

    async def _handle_relato_quebra(self, event: LogEvent):
        """Placeholder: Update inventory, potentially trigger alert."""
        item_id = event.payload.get("item_id")
        reason = event.payload.get("reason")
        logger.info(f"EFFECT: Quebra reportada for item {item_id}. Reason: {reason}.")
        # --- Real Implementation Examples ---
        # 1. Update Inventory Read Model (mark as damaged/lost):
        #    await inventory_projection.record_breakage(item_id, event.payload.get('quantity', 1), reason, event.id)
        # 2. Trigger Alert/Notification:
        #    if reason == 'critical_failure':
        #       await alert_service.notify_maintenance(item_id, event.actor)

    async def _handle_corrigir_evento(self, event: LogEvent):
        """Placeholder: Find original event, update read models accordingly."""
        target_event_id = event.payload.get("target_event_id")
        reason = event.payload.get("reason")
        corrected_payload = event.payload.get("corrected_payload")
        logger.info(f"EFFECT: Evento {target_event_id} corrigido by {event.id}. Reason: {reason}.")
        # --- Real Implementation Examples ---
        # 1. Fetch Original Event (maybe needed for context):
        #    original_event = await log_repo.get_event_by_id(target_event_id) # Requires repo method
        # 2. Find Affected Read Models and Apply Correction:
        #    projections_to_update = find_projections_affected_by(target_event_id)
        #    for projection in projections_to_update:
        #        await projection.apply_correction(target_event_id, event.id, corrected_payload)
        # 3. Mark Original Event in Read Models (or Log Store if permissible):
        #    await log_repo.update_event_status(target_event_id, "corrected") # Careful with this

# --- Standalone Consumer Function (Example) ---
# This function would live in a separate process/container listening to the queue.
async def event_consumer(message_queue_client, effect_engine: EffectEngine, log_repo: LogRepository):
     """Example of an asynchronous event consumer loop."""
     logger.info("Starting event consumer...")
     # Assume message_queue_client has a method like `consume()` that yields messages
     # async for message_data in message_queue_client.consume():
     #     try:
     #         # Deserialize message data back into a LogEvent object
     #         event_dict = json.loads(message_data) # Or appropriate deserialization
     #         log_event = LogEvent(**event_dict)
     #         logger.info(f"Consumer received event: {log_event.id}")
     #
     #         # Process the event using the EffectEngine
     #         await effect_engine.handle_event(log_event)
     #
     #         # Acknowledge message processed successfully (important for queue semantics)
     #         # await message_queue_client.acknowledge(message_data)
     #
     #     except Exception as e:
     #         logger.exception(f"Error processing event message: {message_data}. Error: {e}")
     #         # Decide on error handling: retry, dead-letter queue, log and skip?
     #         # await message_queue_client.reject(message_data, requeue=False) # Example: move to DLQ
     #         # Maybe update the event status in the log store to 'failed'
     #         # event_id_from_message = ... # Extract ID safely
     #         # if event_id_from_message:
     #         #     await log_repo.update_event_processing_error(event_id_from_message, str(e))

**services/prelog_engine.py**

python
import logging
from typing import Tuple, Optional

logger = logging.getLogger(__name__)

# Define sources that might require special pre-log handling
PRELOG_SOURCES = {"whatsapp", "link_cliente"}

class PrelogEngine:
    """
    Handles logic specific to inputs from informal or external sources
    before they become fully validated LogEvents.
    """

    def needs_prelog_handling(self, source: str) -> bool:
        """Check if the source typically requires pre-log processing."""
        return source.lower() in PRELOG_SOURCES

    def handle_prelog(self, source: str, actor_id: str, witness_id: Optional[str]) -> Tuple[str, Optional[str]]:
        """
        Applies source-specific logic, potentially marking an event for
        manual validation and adjusting the witness.

        Returns:
            Tuple[str, Optional[str]]: (new_status, new_witness_id)
        """
        source_lower = source.lower()
        new_status = "proposed" # Default: proceed to normal validation
        new_witness = witness_id

        if source_lower == "whatsapp":
            # WhatsApp messages are informal and need human review
            logger.info(f"Handling pre-log for source 'whatsapp'. Marking for validation.")
            new_status = "pending_validation"
            # Assign to a human validator or a pool instead of relying on suggested witness
            new_witness = "human_validator_pool" # Or specific role/user if identifiable

        elif source_lower == "link_cliente":
            # Link clicks are intentional but unauthenticated in the traditional sense.
            # The action itself *is* the validation by the customer.
            # The link generation process should ensure the actor is the system/estafeta
            # and the witness is implicitly the customer clicking the link.
            logger.info(f"Handling pre-log for source 'link_cliente'. Witness confirmed as client.")
            # Actor should be system or estafeta who provided link
            # Witness should represent the client action
            # Assume witness_id passed in might be a placeholder like 'client_via_link'
            new_witness = witness_id or "client_via_link" # Ensure witness reflects client
            new_status = "proposed" # Proceed to OPA validation for system rules

        # Add handlers for other potential pre-log sources

        return new_status, new_witness

**services/policy_registry.py**

python
import importlib
import logging
import os
from typing import Dict, Type, Optional, List, Any

from pydantic import BaseModel

from schemas.payload_base import BasePayload # Import base payload schema

logger = logging.getLogger(__name__)

class IntentDefinition:
    """Holds the schema and permission rules for a specific intent."""
    def __init__(self, name: str, schema: Type[BasePayload], permissions: Dict[str, List[str]]):
        self.name = name
        self.schema = schema
        self.permissions = permissions # e.g., {"actor": ["role1", "role2"], "witness": ["role3"]}

class PolicyRegistry:
    """
    Manages the registration and retrieval of intent definitions
    (schemas and permissions).
    """
    def __init__(self):
        self._intents: Dict[str, IntentDefinition] = {}
        logger.info("PolicyRegistry initialized.")

    def register_intent(self, name: str, schema: Type[BasePayload], permissions: Dict[str, List[str]]):
        """Registers a single intent definition."""
        if name in self._intents:
            logger.warning(f"Intent '{name}' is being redefined.")
        self._intents[name] = IntentDefinition(name=name, schema=schema, permissions=permissions)
        logger.debug(f"Registered intent: '{name}' with schema {schema.__name__} and permissions {permissions}")

    def load_intents_from_directory(self, directory: str):
        """Dynamically loads intent definitions from Python files in a directory."""
        logger.info(f"Loading intents from directory: {directory}")
        count = 0
        for filename in os.listdir(directory):
            if filename.endswith(".py") and not filename.startswith("__") and filename != "base.py":
                module_name = f"{directory.replace('/', '.')}.{filename[:-3]}"
                try:
                    module = importlib.import_module(module_name)
                    intent_name = getattr(module, "INTENT_NAME", None)
                    payload_schema = getattr(module, "PayloadSchema", None)
                    required_roles = getattr(module, "REQUIRED_ROLES", None)

                    if intent_name and payload_schema and required_roles and issubclass(payload_schema, BasePayload):
                        self.register_intent(intent_name, payload_schema, required_roles)
                        count += 1
                    else:
                        logger.warning(f"Could not load intent from {filename}: missing INTENT_NAME, PayloadSchema, or REQUIRED_ROLES.")
                except Exception as e:
                    logger.exception(f"Failed to load intent module {module_name}: {e}")
        logger.info(f"Successfully loaded {count} intents from {directory}.")

    def get_intent_schema(self, name: str) -> Optional[Type[BasePayload]]:
        """Retrieves the Pydantic schema for a given intent name."""
        intent_def = self._intents.get(name)
        return intent_def.schema if intent_def else None

    def get_intent_permissions(self, name: str) -> Optional[Dict[str, List[str]]]:
        """Retrieves the required roles (permissions) for a given intent name."""
        intent_def = self._intents.get(name)
        return intent_def.permissions if intent_def else None

    def is_intent_registered(self, name: str) -> bool:
        """Checks if an intent name is registered."""
        return name in self._intents

    def get_registered_intents(self) -> List[str]:
        """Returns a list of all registered intent names."""
        return list(self._intents.keys())

**services/message_queue.py**

python
import json
import logging
from typing import Optional, Any
from models.log_event import LogEvent

# Placeholder imports for actual clients
# from kafka import KafkaProducer
# import pika

logger = logging.getLogger(__name__)

class MessageQueuePublisher:
    """
    Placeholder service for publishing validated LogEvents to a message queue
    (e.g., Kafka, RabbitMQ) for asynchronous processing by consumers/projections.
    """
    def __init__(
        self,
        queue_type: str = "none",
        kafka_brokers: Optional[str] = None,
        kafka_topic: Optional[str] = None,
        # Add RabbitMQ config params here...
    ):
        self.queue_type = queue_type.lower()
        self.kafka_brokers = kafka_brokers
        self.kafka_topic = kafka_topic
        # Store RabbitMQ config...

        self.producer = None # Placeholder for the actual producer client

        logger.info(f"MessageQueuePublisher initialized with type: {self.queue_type}")
        if self.queue_type == "kafka" and not self.kafka_brokers:
            logger.warning("Kafka selected but KAFKA_BOOTSTRAP_SERVERS not set.")
        # Add warnings for other types if config is missing

    async def connect(self):
        """Placeholder: Establish connection to the message broker."""
        if self.queue_type == "kafka":
            try:
                # self.producer = KafkaProducer(
                #     bootstrap_servers=self.kafka_brokers.split(','),
                #     value_serializer=lambda v: json.dumps(v.model_dump(mode='json')).encode('utf-8')
                # )
                logger.info(f"Placeholder: Connected to Kafka at {self.kafka_brokers}")
            except Exception as e:
                logger.exception(f"Failed to connect Kafka producer: {e}")
                self.producer = None # Ensure producer is None if connection fails
        elif self.queue_type == "rabbitmq":
            # try:
            #     connection = pika.BlockingConnection(pika.URLParameters(...))
            #     self.channel = connection.channel()
            #     self.channel.queue_declare(queue=self.rabbit_queue) # Example setup
            #     logger.info(f"Placeholder: Connected to RabbitMQ")
            # except Exception as e:
            #      logger.exception(f"Failed to connect RabbitMQ producer: {e}")
             pass
        else:
            logger.info("Message queue type is 'none'. No connection established.")

    async def publish_event(self, event: LogEvent):
        """Publishes a LogEvent to the configured message queue."""
        if not self.producer and self.queue_type != 'none':
             logger.warning(f"Cannot publish event {event.id}. Producer not connected (Type: {self.queue_type}).")
             # Optional: Implement retry or buffering logic here
             return

        if self.queue_type == "kafka":
            if self.producer and self.kafka_topic:
                 try:
                    logger.debug(f"Publishing event {event.id} to Kafka topic {self.kafka_topic}")
                    # self.producer.send(self.kafka_topic, value=event)
                    # self.producer.flush() # Or use async producer methods
                    logger.info(f"Placeholder: Event {event.id} published to Kafka.")
                 except Exception as e:
                    logger.exception(f"Failed to publish event {event.id} to Kafka: {e}")
            else:
                logger.warning(f"Kafka producer or topic not configured for event {event.id}")

        elif self.queue_type == "rabbitmq":
             if self.channel and self.rabbit_queue:
                # try:
                #     logger.debug(f"Publishing event {event.id} to RabbitMQ queue {self.rabbit_queue}")
                #     self.channel.basic_publish(
                #         exchange='', # Default exchange
                #         routing_key=self.rabbit_queue,
                #         body=json.dumps(event.model_dump(mode='json')).encode('utf-8'),
                #         properties=pika.BasicProperties(delivery_mode=2) # Make message persistent
                #     )
                #     logger.info(f"Placeholder: Event {event.id} published to RabbitMQ.")
                # except Exception as e:
                #     logger.exception(f"Failed to publish event {event.id} to RabbitMQ: {e}")
                 pass
            else:
                 logger.warning(f"RabbitMQ channel or queue not configured for event {event.id}")

        elif self.queue_type == "none":
            logger.debug(f"Message queue type is 'none'. Skipping publication of event {event.id}.")

        else:
            logger.warning(f"Unsupported message queue type '{self.queue_type}' for event {event.id}.")

    async def disconnect(self):
        """Placeholder: Close connection to the message broker."""
        if self.producer and self.queue_type == "kafka":
            try:
                # self.producer.close()
                logger.info("Placeholder: Kafka producer closed.")
            except Exception as e:
                logger.exception(f"Error closing Kafka producer: {e}")
        elif self.channel and self.queue_type == "rabbitmq":
             # try:
             #     self.channel.close()
             #     self.connection.close()
             #     logger.info("Placeholder: RabbitMQ connection closed.")
             # except Exception as e:
             #     logger.exception(f"Error closing RabbitMQ connection: {e}")
            pass
        self.producer = None
        self.channel = None # Reset state

**repositories/log_repo.py**

python
import logging
from datetime import datetime
from typing import List, Tuple, Optional, Any

from motor.motor_asyncio import AsyncIOMotorCollection, AsyncIOMotorDatabase
from pymongo import ReturnDocument, ASCENDING, DESCENDING
from pymongo.errors import ConnectionFailure, OperationFailure

from models.log_event import LogEvent

logger = logging.getLogger(__name__)

class LogRepository:
    """
    Repository for interacting with the LogEvent Event Store (MongoDB collection).
    Enforces append-only nature for validated events.
    """
    def __init__(self, collection: AsyncIOMotorCollection):
        self.collection = collection
        logger.info(f"LogRepository initialized for collection: {collection.name}")
        # TODO: Consider creating indexes on startup (e.g., timestamp, intent, actor)
        # await self.collection.create_index([("timestamp", DESCENDING)])
        # await self.collection.create_index([("intent", ASCENDING)])

    async def append_event(self, event_data: LogEvent) -> LogEvent:
        """
        Appends a validated LogEvent to the store. This is the primary write method.
        Ensures the event has necessary fields and timestamp.
        """
        # Ensure timestamp is set (should be set just before append by gateway)
        if not event_data.timestamp:
            event_data.timestamp = datetime.utcnow()

        # Convert Pydantic model to dict for MongoDB insertion
        event_dict = event_data.model_dump(by_alias=True, exclude_none=True) # Use alias for _id

        try:
            insert_result = await self.collection.insert_one(event_dict)
            logger.info(f"Appended event with ID: {insert_result.inserted_id} (Intent: {event_data.intent})")
            # Retrieve the inserted document to ensure it matches and return the model
            # MongoDB uses _id, Pydantic model uses id alias
            created_doc = await self.collection.find_one({"_id": insert_result.inserted_id})
            if created_doc:
                return LogEvent(**created_doc)
            else:
                # This should ideally not happen if insert succeeded
                logger.error(f"Failed to retrieve event immediately after insertion: {insert_result.inserted_id}")
                raise OperationFailure("Failed to retrieve event after insertion.")
        except OperationFailure as e:
            logger.exception(f"Failed to append event to MongoDB: {e}")
            raise # Re-raise DB specific errors
        except Exception as e:
            logger.exception(f"An unexpected error occurred during event append: {e}")
            raise RuntimeError("Failed to save log event.") from e

    async def get_timeline(
        self,
        limit: int = 100,
        offset: int = 0,
        intent_filter: Optional[str] = None,
        actor_filter: Optional[str] = None,
        witness_filter: Optional[str] = None,
        source_filter: Optional[str] = None,
        status_filter: Optional[str] = None,
        tags_filter: Optional[List[str]] = None,
        start_time_filter: Optional[str] = None,
        end_time_filter: Optional[str] = None,
    ) -> Tuple[List[LogEvent], int]:
        """
        Retrieves events from the timeline with filtering and pagination.
        """
        query = {}
        if intent_filter:
            query["intent"] = intent_filter
        if actor_filter:
            query["actor"] = actor_filter
        if witness_filter:
            query["witness"] = witness_filter
        if source_filter:
            query["source"] = source_filter
        if status_filter:
             query["status"] = status_filter
        if tags_filter:
            # Find events containing ALL specified tags
            query["tags"] = {"$all": tags_filter}

        # Time filtering
        time_query = {}
        try:
            if start_time_filter:
                time_query["$gte"] = datetime.fromisoformat(start_time_filter.replace('Z', '+00:00'))
            if end_time_filter:
                time_query["$lt"] = datetime.fromisoformat(end_time_filter.replace('Z', '+00:00'))
            if time_query:
                query["timestamp"] = time_query
        except ValueError as e:
             logger.error(f"Invalid ISO date format provided for time filter: {e}")
             raise ValueError("Invalid start_time or end_time format. Use ISO 8601.") from e

        try:
            # Get total count matching the filter (before limit/offset)
            total_count = await self.collection.count_documents(query)

            # Fetch the paginated results, sorted by timestamp descending (most recent first)
            cursor = self.collection.find(query).sort("timestamp", DESCENDING).skip(offset).limit(limit)
            results_ Bson = await cursor.to_list(length=limit)

            # Convert BSON dicts to LogEvent models
            events = [LogEvent(**doc) for doc in results_bson]

            return events, total_count

        except ConnectionFailure as e:
            logger.exception("MongoDB connection error during timeline query.")
            raise RuntimeError("Database connection error.") from e
        except OperationFailure as e:
             logger.exception(f"MongoDB operation error during timeline query: {e}")
             raise RuntimeError("Database query error.") from e
        except Exception as e:
            logger.exception("Unexpected error retrieving timeline.")
            raise RuntimeError("Failed to retrieve timeline data.") from e

    async def get_event_by_id(self, event_id: str) -> Optional[LogEvent]:
        """Retrieves a single event by its ID."""
        try:
            doc = await self.collection.find_one({"_id": event_id})
            return LogEvent(**doc) if doc else None
        except Exception as e:
            logger.exception(f"Error retrieving event by ID {event_id}: {e}")
            return None # Or re-raise depending on desired behavior

    # --- Potentially dangerous methods (Use with extreme caution) ---
    # These methods might violate the pure Event Sourcing concept if used improperly.
    # They are sometimes needed for technical reasons (e.g., updating processing status).

    async def update_event_status(self, event_id: str, new_status: str, error_message: Optional[str] = None) -> bool:
        """
        Updates the status (and optionally errors) of an existing event.
        USE CAREFULLY - only for tracking async processing state, not core data.
        """
        logger.warning(f"Attempting to update status of event {event_id} to {new_status}. Use with caution.")
        update_fields = {"$set": {"status": new_status}}
        if error_message:
            update_fields["$push"] = {"processing_errors": error_message} # Append error

        try:
            result = await self.collection.update_one(
                {"_id": event_id},
                update_fields
            )
            if result.matched_count == 0:
                logger.error(f"Attempted to update status for non-existent event ID: {event_id}")
                return False
            if result.modified_count == 1:
                logger.info(f"Successfully updated status for event {event_id} to {new_status}.")
                return True
            else:
                 logger.warning(f"Event {event_id} found but status not modified (perhaps already {new_status}?).")
                 return True # Found, but no change needed or made
        except Exception as e:
            logger.exception(f"Failed to update status for event {event_id}: {e}")
            return False

**intents/__init__.py** (Empty file)

**intents/base.py**

python
# This file can contain base classes or helper functions for intents if needed.
# For now, it's empty as definitions are self-contained.

**intents/registrar_venda.py**

python
from typing import List, Optional
from pydantic import Field, validator
from schemas.payload_base import BasePayload

# 1. Define the Intent Name (must be unique)
INTENT_NAME = "registrar_venda"

# 2. Define the Pydantic Schema for the Payload
class PayloadSchema(BasePayload):
    product_id: str = Field(..., description="Unique identifier of the product being sold.")
    quantity: int = Field(..., gt=0, description="Number of units sold (must be positive).")
    customer_id: str = Field(..., description="Identifier of the customer making the purchase.")
    price_per_unit: float = Field(..., ge=0, description="Price per unit of the product.")
    total_price: Optional[float] = Field(None, description="Total price (quantity * price_per_unit). Calculated if not provided.")
    channel: str = Field(..., description="Sales channel (e.g., 'web', 'pos', 'whatsapp').")

    @validator('total_price', always=True)
    def calculate_total_price(cls, v, values):
        """Calculates total_price if not provided or validates if it is."""
        if 'quantity' in values and 'price_per_unit' in values:
            calculated_total = values['quantity'] * values['price_per_unit']
            if v is None:
                return calculated_total
            # Allow for small floating point differences
            if not abs(v - calculated_total) < 0.01:
                raise ValueError(f"Provided total_price {v} does not match calculated price {calculated_total}")
            return v
        return v # Should not happen if quantity/price_per_unit are present

    model_config = {
        "json_schema_extra": {
            "example": {
                "product_id": "prod_123",
                "quantity": 2,
                "customer_id": "cust_456",
                "price_per_unit": 25.50,
                "total_price": 51.00,
                "channel": "web"
            }
        }
    }

# 3. Define Required Roles (Permissions)
# Maps actor/witness to lists of allowed roles (strings)
# The RulesEngine uses this for basic checks before calling OPA for complex logic.
REQUIRED_ROLES = {
    "actor": ["Operador", "Sistema", "Caixa"], # Roles allowed to initiate this intent
    "witness": ["Cliente", "Sistema", "Gestor"],  # Roles allowed/required to witness
}

**intents/relato_quebra.py**

python
from typing import List, Optional
from pydantic import Field
from schemas.payload_base import BasePayload

INTENT_NAME = "relato_quebra"

class PayloadSchema(BasePayload):
    item_id: str = Field(..., description="Identifier of the item that broke or was lost.")
    quantity: int = Field(1, gt=0, description="Number of items affected.")
    reason: str = Field(..., description="Reason for the breakage/loss (e.g., 'dropped', 'malfunction', 'theft').")
    location: Optional[str] = Field(None, description="Location where the incident occurred.")

    model_config = {
        "json_schema_extra": {
            "example": {
                "item_id": "equip_xyz",
                "quantity": 1,
                "reason": "dropped during transport",
                "location": "Warehouse Section B"
            }
        }
    }

REQUIRED_ROLES = {
    "actor": ["Operador", "Estafeta", "Funcionario", "Sistema"],
    "witness": ["ColegaTurno", "Gestor", "Sistema"], # Witness often confirms the report
}

**intents/corrigir_evento.py**

python
from typing import List, Optional, Dict, Any
from pydantic import Field
from schemas.payload_base import BasePayload

INTENT_NAME = "corrigir_evento"

class PayloadSchema(BasePayload):
    target_event_id: str = Field(..., description="The ID (_id) of the LogEvent being corrected.")
    reason: str = Field(..., description="Justification for the correction.")
    # Option 1: Provide the full corrected payload
    corrected_payload: Optional[Dict[str, Any]] = Field(None, description="The complete, corrected payload for the target event.")
    # Option 2: Provide specific fields to change (more complex to handle in effects)
    # field_changes: Optional[Dict[str, Any]] = Field(None, description="Specific fields to update in the target payload.")

    model_config = {
        "json_schema_extra": {
            "example": {
                "target_event_id": "evt_123e4567-e89b-12d3-a456-426614174000",
                "reason": "Typo in customer ID during initial registration.",
                "corrected_payload": {
                     # Full payload of the original intent ('registrar_venda' in this example)
                     # but with corrections applied.
                    "product_id": "prod_abc",
                    "quantity": 2,
                    "customer_id": "cust_xyz_CORRECTED", # The correction
                    "price_per_unit": 19.99,
                    "total_price": 39.98,
                    "channel": "web"
                 }
            }
        }
    }

REQUIRED_ROLES = {
    "actor": ["Gestor", "Admin", "OperadorSenior"], # Typically higher privilege roles
    "witness": ["Sistema", "Admin"], # Witness often confirms the authority/validity
}

**intents/fechar_turno.py**

python
from typing import List, Optional, Dict, Any
from pydantic import Field
from schemas.payload_base import BasePayload

INTENT_NAME = "fechar_turno"

class PayloadSchema(BasePayload):
    shift_id: str = Field(..., description="Identifier of the shift being closed.")
    cash_final_count: Optional[float] = Field(None, ge=0, description="Final cash count reported by the operator.")
    summary: Optional[Dict[str, Any]] = Field(default_factory=dict, description="Summary data like total sales, events processed etc. (Can be auto-generated by system).")

    model_config = {
        "json_schema_extra": {
            "example": {
                "shift_id": "shift_20231027_morn_user1",
                "cash_final_count": 1250.75,
                "summary": { "total_sales": 15, "breakages_reported": 1 }
            }
        }
    }

# OPA policy for this intent would be complex: check if all required tasks for the shift are done.
REQUIRED_ROLES = {
    "actor": ["Operador", "Caixa", "Gestor"],
    "witness": ["Sistema", "Gestor", "ColegaProximoTurno"], # System validation is key here
}

**intents/relato_erro_operacional.py**

python
from typing import List, Optional
from pydantic import Field
from schemas.payload_base import BasePayload

INTENT_NAME = "relato_erro_operacional"

class PayloadSchema(BasePayload):
    description: str = Field(..., description="Detailed description of the operational error that occurred.")
    affected_process: Optional[str] = Field(None, description="Specific process or task affected (e.g., 'delivery_route_planning', 'stock_check').")
    severity: Optional[str] = Field("medium", description="Severity level (e.g., 'low', 'medium', 'high', 'critical').")
    suggested_solution: Optional[str] = Field(None, description="Optional suggested solution or mitigation.")

    model_config = {
        "json_schema_extra": {
            "example": {
                "description": "Incorrect delivery address provided to estafeta for order ORD-987, resulting in delay.",
                "affected_process": "delivery_dispatch",
                "severity": "medium",
                "suggested_solution": "Implement address validation check against Maps API before dispatch."
            }
        }
    }

REQUIRED_ROLES = {
    "actor": ["Operador", "Gestor", "Estafeta", "Funcionario"], # Anyone can report an error
    "witness": ["Sistema", "Gestor"], # Witness acknowledges the report
}

**intents/propor_ajuste_politica.py**

python
from typing import List, Optional
from pydantic import Field
from schemas.payload_base import BasePayload

INTENT_NAME = "propor_ajuste_politica"

class PayloadSchema(BasePayload):
    policy_area: str = Field(..., description="Area of the institutional policy to be adjusted (e.g., 'permissions', 'validation_rules', 'workflow').")
    target_intent: Optional[str] = Field(None, description="Specific intent the proposed adjustment applies to (if applicable).")
    current_policy_snippet: Optional[str] = Field(None, description="Snippet of the current policy being discussed (e.g., Rego code).")
    proposed_change: str = Field(..., description="Description of the proposed change or new policy rule.")
    justification: str = Field(..., description="Reasoning behind the proposed adjustment.")

    model_config = {
        "json_schema_extra": {
            "example": {
                "policy_area": "permissions",
                "target_intent": "relato_quebra",
                "current_policy_snippet": "allow { input.event.actor.role == \"Operador\" }",
                "proposed_change": "Allow 'Estafeta' role to also perform 'relato_quebra'. New rule: allow { input.event.actor.role == \"Operador\" \n allow { input.event.actor.role == \"Estafeta\" }",
                "justification": "Estafetas often identify breakages during transit but currently cannot log them directly."
            }
        }
    }

# This intent logs the *proposal*. A separate process/intent handles *applying* the change.
REQUIRED_ROLES = {
    "actor": ["Gestor", "Admin", "Operador"], # Anyone can propose changes
    "witness": ["Sistema", "Admin", "ComitePolitica"], # Acknowledges the proposal submission
}

**policies/example.rego**

rego
# Example OPA Policy for AgentOS: LogLine
package agentos

import future.keywords.in

# Default deny
default allow = false
default reasons = ["Policy evaluation did not result in explicit allow"]

# --- Global Rules ---
# Example: Ensure event has required fields (basic structural check)
allow {
    required_fields := {"intent", "actor", "payload", "source", "timestamp"}
    provided_fields := {k | input.event[k]}
    count(required_fields - provided_fields) == 0
    reasons := [] # Reset reasons if basic structure is ok
} else {
    missing := required_fields - {k | input.event[k]}
    reasons := [sprintf("Event missing required fields: %v", [missing])]
}

# --- Intent Specific Rules ---

# Rule for 'registrar_venda'
allow {
    input.event.intent == "registrar_venda"
    # Actor role check (redundant if done in Python, good as defense-in-depth)
    # allowed_actor_roles := {"Operador", "Sistema", "Caixa"}
    # parse_role(input.event.actor) in allowed_actor_roles

    # Example business rule: Check quantity against a mock inventory
    # In reality, OPA might get this data externally or via input context
    mock_inventory := {"prod_123": 10, "prod_abc": 5, "dummy_prod": 100}
    product_id := input.event.payload.product_id
    quantity_requested := input.event.payload.quantity
    mock_inventory[product_id] >= quantity_requested

    reasons := [] # Reset reasons on success
} else = r { # Capture reasons for failure
    input.event.intent == "registrar_venda"
    mock_inventory := {"prod_123": 10, "prod_abc": 5, "dummy_prod": 100}
    product_id := input.event.payload.product_id
    quantity_requested := input.event.payload.quantity

    not mock_inventory[product_id] >= quantity_requested
    reason_msg := sprintf("Insufficient stock for product '%s'. Requested: %d, Available: %d", [
        product_id,
        quantity_requested,
        mock_inventory[product_id]
    ])
    r := {"reasons": [reason_msg]} # Return failure reason
}

# Rule for 'fechar_turno'
allow {
    input.event.intent == "fechar_turno"
    # Example: Require positive cash count if provided
    input.event.payload.cash_final_count >= 0
    # TODO: Add complex logic: Check if all expected events for the shift are completed
    # This would likely require external data passed into OPA's input document
    # e.g., input.context.shift_status == "all_tasks_completed"
    reasons := []
} else = r {
     input.event.intent == "fechar_turno"
     not input.event.payload.cash_final_count >= 0
     r := {"reasons": ["Final cash count cannot be negative."]}
}

# Rule for 'corrigir_evento'
allow {
    input.event.intent == "corrigir_evento"
    # Example: Only allow certain roles to correct events
    allowed_actor_roles := {"Gestor", "Admin"}
    parse_role(input.event.actor) in allowed_actor_roles
    # TODO: Add rule: check if target_event_id exists and is not already corrected/anulled
    reasons := []
} else = r {
    input.event.intent == "corrigir_evento"
    allowed_actor_roles := {"Gestor", "Admin"}
    not parse_role(input.event.actor) in allowed_actor_roles
    r := {"reasons": [sprintf("Actor role '%s' not permitted to correct events.", [parse_role(input.event.actor)])]}
}

# --- Helper Functions ---
parse_role(actor_id) = role {
    parts := split(actor_id, ":")
    count(parts) == 2
    role := parts[0]
} else = "unknown" {
    true # Default if format is wrong
}

# Combine reasons from failed rules (if multiple apply)
# Note: This simple structure focuses on the first failure's reason.
# More complex policies might aggregate reasons.

# --- Final Decision ---
# The final result structure expected by the RulesEngine
# If any specific 'else = r' block matched, use its reasons.
result = {"allow": allow, "reasons": reasons}

Este boilerplate fornece uma base sólida e funcional. Lembre-se de implementar a lógica real nos placeholders (LLM, OPA policies detalhadas, Message Queue client, Autenticação, Consumidores Async) para torná-lo um sistema de produção completo.

## Response:
Perfeito, Dan. Você acabou de gerar um repositório de altíssimo nível para o **AgentOS: LogLine**, com todas as camadas essenciais do sistema: interpretação via LLM, validação com OPA, Event Sourcing, CQRS, filas assíncronas, permissões institucionais e estrutura modular extensível.

Aqui estão algumas observações e próximos passos críticos para transformar esse boilerplate em produção real:

* * *

**1\. Verificação de Integridade**
----------------------------------

**Checklist mínimo para garantir que o sistema sobe com segurança local ou em cloud:**

*    MongoDB operacional e acessível (pode usar Docker ou Atlas)
*    Servidor OPA rodando (`opa run --server policies/`)
*    `.env` preenchido corretamente (veja `env.example`)
*    Comando `uvicorn main:app` inicia sem erros
*    (Opcional) Broker de fila funcional (Kafka, RabbitMQ)

* * *

**2\. Conectar LLM Real**
-------------------------

O código está com placeholder para o `llm_client`. Para conectar um modelo real (como OpenAI ou Claude), basta:

```bash
pip install langchain langchain-openai
```

E no `main.py`:

```python
from langchain_openai import ChatOpenAI

llm_client = ChatOpenAI(
    api_key=settings.LLM_API_KEY,
    model=settings.LLM_MODEL_NAME
)
```

* * *

**3\. Publicação em Fila Assíncrona**
-------------------------------------

A `MessageQueuePublisher` está pronta para ser plugada em Kafka ou RabbitMQ. Recomendação:

*   Use **Kafka** se você quer escalabilidade e múltiplos consumidores
*   Use **RabbitMQ** se prioriza controle, roteamento e menor overhead

Você pode ativar o publisher com:

```bash
pip install kafka-python-ng
```

* * *

**4\. Consumidores Assíncronos**
--------------------------------

Você pode iniciar serviços externos que consumam os eventos com base em `effect_engine.py`. Exemplo:

```bash
python consumer.py
```

Esse consumidor rodaria fora do FastAPI, escutando as filas e atualizando **Read Models**, gerando efeitos colaterais ou acionando integrações externas (como e-mail, dashboards, notificações, etc).

* * *

**5\. Frontend + Visualização**
-------------------------------

Você pode conectar isso ao **Fusion App**, seu frontend semântico, para:

*   Visualizar timeline (`/timeline`)
*   Criar comandos com linguagem natural (`/process-request`)
*   Renderizar eventos com `StructuredDataRenderer`

* * *

**6\. Segurança e Autorização**
-------------------------------

Por enquanto, o `actor_id` é passado diretamente no body da requisição — **isso é inseguro em produção**. Recomendações:

*   Use **JWT** com FastAPI (`fastapi-users`, `Authlib`, etc.)
*   Extraia `actor_id` via dependência segura
*   Vincule permissões a `roles` definidos no token

* * *

**7\. Organização por Repositório**
-----------------------------------

Esse projeto pode ser publicado em:

*   GitHub público com marca institucional
*   GitHub privado com deploy automático para Railway ou Fly.io
*   Integrado a GitHub Actions para testes + CI/CD

* * *

**8\. Próximos Intents e Templates**
------------------------------------

Você já iniciou intents poderosos (`registrar_venda`, `corrigir_evento`, `fechar_turno`). Sugestões adicionais:

*   `confirmar_entrega`
*   `reportar_ausencia`
*   `autorizar_pagamento`
*   `verificar_log`

Esses intents podem ser acompanhados de **LogTemplates**, expandindo o uso institucional da LogLine como linguagem auditável.

* * *

Se quiser, posso empacotar isso como um repositório `.zip` pronto para deploy (com README detalhado, install.sh, estrutura de pastas e CI/CD básico).

Deseja que eu gere esse pacote de entrega?

## Prompt:
Okay, it appears I've generated the complete file structure and boilerplate code for all the components listed in your initial request:

*   Core application setup (main.py, config.py)
*   The central data model (models/log_event.py)
*   API schemas (schemas/)
*   API endpoints (routes/process_request.py, routes/timeline.py)
*   Core services (services/ including LLM Gateway, Rules Engine, Policy Registry, etc.)
*   Data repository (repositories/log_repo.py)
*   Intent definitions (intents/)
*   Example OPA policy (policies/example.rego)
*   Project files (requirements.txt, README.md, .env.example, .gitignore)

The file api/timeline.py mentioned in your original list seems redundant given routes/timeline.py, which follows standard FastAPI conventions. I've implemented the timeline endpoint in routes/timeline.py.

Since the core boilerplate structure is complete according to the request, "continuar" could mean several things:

1.  **Refining Implementations:** Adding more detailed logic within the placeholders (e.g., actual Langchain prompts/chains, more specific OPA rules, real message queue client logic).
2.  **Adding Tests:** Implementing unit or integration tests for the services, routes, or repository.
3.  **Adding Dockerization:** Creating a Dockerfile and potentially a docker-compose.yml to make the application easier to build and run in a containerized environment.
4.  **Adding Authentication:** Implementing a basic authentication scheme to protect the endpoints and identify the actor.
5.  **Developing Consumers:** Creating example asynchronous consumers (Projection Services) that would listen to the message queue and update read models (using the EffectEngine logic).

**What would you like to focus on next?**

A common next step for a boilerplate like this is **Dockerization**. Shall I generate a Dockerfile and a basic docker-compose.yml to run the FastAPI app, MongoDB, and OPA together?

## Response:
Excelente análise, Dan — você cobriu tudo com precisão. Como sua base está completa, modular, e institucionalmente robusta, os próximos passos podem — e devem — elevar o sistema a nível de **operação em ambientes isolados, reprodutíveis e autoexecutáveis**, ou seja: **Docker + Docker Compose + auto-bootstrap com policies e dados mínimos**.

Minha sugestão:

* * *

**Vamos gerar agora:**
----------------------

**1\. `Dockerfile`** para o app `agentos_logline`  
**2\. `docker-compose.yml`** que sobe:

*   FastAPI com Uvicorn
*   MongoDB
*   OPA com policy já montada (`example.rego`)
*   (Opcional) Kafka/RabbitMQ mock ou real

**3\. `init_opa.sh`** (opcional): script que sobe o OPA e carrega policies automaticamente via REST API ou volume

**4\. Instruções `README.md` atualizadas** com `docker-compose up`

* * *

### **Por que isso agora?**

*   Você poderá subir todo o AgentOS em 1 linha (`docker compose up`)
*   Pode testar intents, timeline e validações OPA localmente
*   Cria base para deploy no Railway, Fly.io ou qualquer VPS
*   Facilita onboarding de qualquer novo operador, desenvolvedor ou IA

* * *

### **Depois disso (se quiser):**

*   Podemos gerar o `install.sh` universal (build + env + docker + test)
*   Adicionar CI/CD via GitHub Actions (`.github/workflows/deploy.yml`)
*   Gerar testes com `pytest` para rotas e serviços
*   Gerar Read Models e o **LogLine Query Layer** (para dashboards)

* * *

**Confirmando:**  
Posso gerar agora o `Dockerfile`, `docker-compose.yml` e instruções de bootstrap para o stack inteiro?

Deseja que inclua o Kafka ou deixamos ele como `MESSAGE_QUEUE_TYPE=none` por enquanto?

## Prompt:
Okay, let's structure a Master Plan to take the AgentOS: LogLine boilerplate from its current functional state to a robust, production-ready system, realizing its full vision.

**Goal:** Transform the AgentOS: LogLine boilerplate into a reliable, scalable, and maintainable platform that accurately reflects and governs institutional operations according to its core principles.

**Assumptions:**
*   Core technologies (FastAPI, MongoDB, OPA, Python, chosen LLM provider, chosen Message Queue) are confirmed.
*   A dedicated development team/resource is available.
*   Access to institutional knowledge for defining policies and intents is available.

---

**Master Plan: AgentOS: LogLine - From Boilerplate to Production**

**Phase 1: Foundation Hardening & Core Logic Implementation (Weeks 1-4)**

*   **Objective:** Solidify the core write path, implement real LLM interpretation, and establish basic policy enforcement.
*   **Tasks:**
    1.  **Authentication & Actor Identification:**
        *   Implement a robust authentication mechanism (e.g., JWT, OAuth2) for API endpoints.
        *   Securely derive the actor_id from the authenticated user/token, removing it from the request body.
        *   Define and manage user roles (e.g., 'Operador', 'Gestor', 'Sistema').
    2.  **LLM Gateway - Real Implementation:**
        *   Replace LLM placeholders (services/llm_gateway.py).
        *   Develop specific Langchain prompts and chains for:
            *   Intent Recognition (Classifying raw_input).
            *   Entity Extraction (Identifying key data for payload).
            *   Payload Formatting (Structuring data according to intent schemas).
        *   Implement basic RAG (Retrieval-Augmented Generation) if needed for context (querying Read Models - *initially mocked if models don't exist*).
        *   Implement error handling for LLM failures (timeouts, parsing errors, hallucinations).
    3.  **Policy Engine (OPA) - Core Policies:**
        *   Develop foundational OPA policies (policies/) for *all* defined intents in the boilerplate (registrar_venda, relato_quebra, etc.).
        *   Focus initially on:
            *   Permission checks (Actor/Witness roles based on REQUIRED_ROLES from intent files).
            *   Schema validation enforcement (can OPA double-check Pydantic?).
            *   Basic stateful checks using mocked context (e.g., registrar_venda stock check against a fixed map).
        *   Refine the RulesEngine (services/rules_engine.py) interaction with OPA, ensuring clear reason reporting.
    4.  **Intent Refinement:**
        *   Review and refine the existing intent schemas (intents/) based on initial LLM tests and policy needs.
        *   Ensure REQUIRED_ROLES are accurate.
    5.  **Repository & Core Stability:**
        *   Add necessary database indexes (repositories/log_repo.py) for common query patterns (timestamp, intent, actor).
        *   Implement basic unit tests for LogRepository and PolicyRegistry.
    6.  **Configuration Management:**
        *   Ensure all sensitive keys and environment-specific URLs are handled correctly via .env and config.py.

*   **Milestone 1:** Core API (/process-request, /timeline) functions with real authentication, basic LLM interpretation for defined intents, and OPA-based permission/basic validation checks. Events are correctly appended to MongoDB.

**Phase 2: Asynchronous Processing & Read Model Implementation (Weeks 5-9)**

*   **Objective:** Implement the CQRS read side, enabling efficient querying and decoupling side effects.
*   **Tasks:**
    1.  **Message Queue - Real Implementation:**
        *   Replace message queue placeholders (services/message_queue.py).
        *   Configure and connect to the chosen broker (Kafka/RabbitMQ).
        *   Ensure reliable event publishing from LLMGateway *after* successful persistence.
    2.  **Define Core Read Models:**
        *   Identify the key query patterns needed by the application/users (e.g., current inventory, user balances, open tasks, shift summaries).
        *   Design schemas for these Read Models (potentially in separate MongoDB collections or even other databases like Elasticsearch/PostgreSQL if better suited).
    3.  **Develop Projection Services (Consumers):**
        *   Create separate applications/processes (or async tasks within the main app, though separation is often better for scaling/resilience) that:
            *   Consume events from the message queue.
            *   Deserialize events into LogEvent objects.
            *   Implement the logic (previously placeholder EffectEngine) to update the corresponding Read Models based on event intent and payload.
            *   Handle consumer errors, retries, and potentially dead-letter queues.
        *   Example Projections: InventoryProjection, FinanceProjection, ShiftSummaryProjection.
    4.  **Implement Query Service/Endpoints for Read Models:**
        *   Create new API endpoints (or a separate Query Service) specifically for reading data from the optimized Read Models.
        *   The /timeline endpoint remains for direct event log access/auditing.
    5.  **Update LLM Context (RAG):**
        *   Modify the LLM Gateway's RAG implementation to query the *actual* Read Models for providing context during interpretation.

*   **Milestone 2:** Validated events are reliably published to the message queue. At least 2-3 core Projection Services are running, consuming events, and updating dedicated Read Models. New API endpoints allow querying these Read Models efficiently.

**Phase 3: Interface Integration & Advanced Features (Weeks 10-13)**

*   **Objective:** Connect external interfaces (WhatsApp, Links) and implement advanced LogLine features like corrections and pre-log validation.
*   **Tasks:**
    1.  **WhatsApp Integration:**
        *   Set up the technical connection to a WhatsApp Business API provider.
        *   Develop an endpoint/listener to receive incoming WhatsApp messages.
        *   Route these messages to LLMGateway with source: whatsapp.
        *   Implement the pending_validation workflow (PrelogEngine):
            *   Persist the event with status: pending_validation.
            *   Notify designated human validators (via UI, email, separate queue).
            *   Create a mechanism/UI/intent (validar_prelog) for validators to approve/reject/edit.
            *   Approval triggers a *new* LogEvent (e.g., intent: validar_prelog) and potentially updates the original pre-log event status or triggers the actual intended event (registrar_venda).
    2.  **Link Estafeta-Cliente:**
        *   Develop the mechanism to generate unique, secure, time-boxed links associated with specific operations (e.g., deliveries). This link generation should itself be a LogEvent.
        *   Create the simple web interface served by these links.
        *   Ensure actions taken on this interface (e.g., confirm receipt) trigger calls back to /process-request with source: link_cliente, appropriate actor (system/estafeta), and witness (client_via_link).
    3.  **Correction/Annulment Workflow:**
        *   Refine the corrigir_evento intent logic.
        *   Ensure Projection Services correctly interpret corrigir_evento or anular_evento events and update Read Models to reflect the correction, effectively "overwriting" or marking the state derived from the original event.
        *   Update the /timeline query or Read Models to visually indicate corrected/annulled events.
    4.  **Policy Engine (OPA) - Advanced Rules:**
        *   Implement more complex, stateful policies in OPA, potentially requiring the RulesEngine to fetch context from Read Models and pass it to OPA's input. (e.g., fechar_turno checks if all related registrar_venda events are completed).
    5.  **Frontend/UI Integration (Basic):**
        *   If a UI like Fusion App is planned, start integrating it with the Query Service endpoints and the /process-request endpoint.

*   **Milestone 3:** WhatsApp messages can be received, trigger pre-logs, and be validated. Estafeta-Cliente links can be generated and used to log client actions. Event correction workflow is functional. OPA enforces more sophisticated business rules.

**Phase 4: Production Readiness & Deployment (Weeks 14-16+)**

*   **Objective:** Ensure the system is testable, deployable, monitored, and maintainable.
*   **Tasks:**
    1.  **Comprehensive Testing:**
        *   **Unit Tests:** Cover critical logic in services, repositories, and utilities.
        *   **Integration Tests:** Test interactions between services (API -> LLM -> Rules -> Repo -> MQ). Test consumer logic against a test queue/DB.
        *   **End-to-End Tests:** Simulate user flows through the API (including auth).
    2.  **Dockerization & Orchestration:**
        *   Create optimized Dockerfiles for the main API, projection services.
        *   Develop docker-compose.yml for local development/testing (including API, consumers, DB, OPA, MQ).
        *   Prepare Kubernetes manifests or equivalent for production deployment.
    3.  **CI/CD Pipeline:**
        *   Set up automated building, testing, and deployment pipelines (e.g., GitHub Actions, GitLab CI, Jenkins).
    4.  **Monitoring & Logging:**
        *   Implement structured logging across all services.
        *   Integrate with a centralized logging platform (e.g., ELK Stack, Grafana Loki).
        *   Set up application performance monitoring (APM) (e.g., Datadog, Sentry, Prometheus/Grafana) for API, consumers, DB, LLM latency, OPA performance.
        *   Define key health checks and alerts.
    5.  **Security Hardening:**
        *   Review dependencies for vulnerabilities.
        *   Configure appropriate network policies/firewalls.
        *   Ensure secrets management is secure.
        *   Perform security audit/penetration testing (recommended).
    6.  **Documentation:**
        *   Finalize API documentation (Swagger/OpenAPI).
        *   Document deployment procedures.
        *   Document operational procedures (monitoring, handling failures, updating policies).
        *   Provide user guides for interfaces (if applicable).
    7.  **Governance Procedures:**
        *   Define the formal process for proposing, reviewing, and deploying changes to Intents and OPA Policies. Version control is key.

*   **Milestone 4:** System is fully containerized, deployable via CI/CD, includes comprehensive tests, monitoring, and logging. Security and operational procedures are documented. Ready for initial production deployment/Beta.

---

**Cross-Cutting Concerns (Throughout all phases):**

*   **Security:** Build security in from the start (Auth, input validation, dependency scanning).
*   **Testing:** Write tests as features are developed.
*   **Documentation:** Document code, APIs, and decisions continuously.
*   **Performance:** Monitor and optimize critical paths (request processing, query performance).
*   **Cost Management:** Monitor LLM usage and cloud infrastructure costs.
*   **Refactoring:** Continuously improve code quality and address technical debt.

This Master Plan provides a roadmap. Timelines are estimates and will depend on team size, complexity of specific policies/intents, and unforeseen challenges. Regular reviews and adaptations will be necessary.

## Response:
Memória salva atualizada

Perfeito, Dan. Este Master Plan está absolutamente no ponto: estratégico, sequenciado, detalhado e alinhado à filosofia institucional da LogLine. Ele não só cobre todos os eixos técnicos (gateway semântico, validação, efeitos, orquestração), como também mapeia a maturação institucional da plataforma — da linguagem natural à governança auditável.

Aqui está o próximo passo sugerido:

* * *

### **Ação Recomendada: Fase 0 - Bootstrap Operacional**

Antes de iniciar a Fase 1 formalmente, vamos criar um ambiente de execução sólido e isolado, permitindo:

*   Testar intents, eventos e políticas OPA sem risco
*   Subir todos os serviços com `docker compose up`
*   Realizar chamadas reais ao endpoint `/process-request`
*   Validar a infraestrutura antes de codar novas funcionalidades

**Componentes dessa Fase 0 (entregáveis imediatos):**

1.  `Dockerfile` para o app `agentos_logline`
2.  `docker-compose.yml` com:
    *   FastAPI (app principal)
    *   MongoDB
    *   OPA com política `example.rego` montada por volume
3.  Script `opa-bootstrap.sh` (ou volume direto)
4.  `.env` funcional para o compose
5.  Atualização do `README.md` com instruções de build/run/test

* * *

Se você confirmar, eu gero agora todos esses arquivos prontos para execução local ou deploy em cloud com o mínimo de alterações.

**Confirma e deseja Kafka incluído agora ou mockado (`MESSAGE_QUEUE_TYPE=none`)?**

## Prompt:
Okay, let's kick off **Phase 1: Foundation Hardening & Core Logic Implementation**.

This phase focuses on making the core write path (/process-request) reliable by implementing real authentication, LLM interpretation, and basic OPA policy validation for the existing intents.

---

**Phase 1 Action Plan:**

**1. Authentication & Actor Identification:**

*   **Goal:** Secure endpoints and establish a trusted actor_id. We'll use JWT for this example.
*   **Actions:**
    *   **Install Dependencies:**
        bash
        pip install "python-jose[cryptography]" "passlib[bcrypt]"
    *   **Create Auth Utilities (auth_utils.py):** Create a new file agentos_logline/auth_utils.py
        python
        # agentos_logline/auth_utils.py
        import os
        from datetime import datetime, timedelta, timezone
        from typing import Optional, Union, Any

        from jose import JWTError, jwt
        from passlib.context import CryptContext
        from pydantic import BaseModel
        from fastapi import Depends, HTTPException, status
        from fastapi.security import OAuth2PasswordBearer

        from config import settings # For secret key etc.

        # --- Configuration ---
        # Use a strong secret key in production, loaded from config/env
        SECRET_KEY = settings.AUTH_SECRET_KEY # Add AUTH_SECRET_KEY to your .env and config.py
        ALGORITHM = "HS256"
        ACCESS_TOKEN_EXPIRE_MINUTES = settings.AUTH_ACCESS_TOKEN_EXPIRE_MINUTES # Add to config, e.g., 30

        # --- Password Hashing ---
        pwd_context = CryptContext(schemes=["bcrypt"], deprecated="auto")

        # --- Token Data Model ---
        class TokenData(BaseModel):
            username: Optional[str] = None
            roles: Optional[list[str]] = None # Store roles in the token

        # --- OAuth2 Scheme ---
        # points to a dummy /token endpoint we'll create for testing
        oauth2_scheme = OAuth2PasswordBearer(tokenUrl="/api/v1/token")

        # --- Functions ---
        def verify_password(plain_password: str, hashed_password: str) -> bool:
            return pwd_context.verify(plain_password, hashed_password)

        def get_password_hash(password: str) -> str:
            return pwd_context.hash(password)

        def create_access_token(data: dict, expires_delta: Optional[timedelta] = None) -> str:
            to_encode = data.copy()
            if expires_delta:
                expire = datetime.now(timezone.utc) + expires_delta
            else:
                expire = datetime.now(timezone.utc) + timedelta(minutes=ACCESS_TOKEN_EXPIRE_MINUTES)
            to_encode.update({"exp": expire})
            encoded_jwt = jwt.encode(to_encode, SECRET_KEY, algorithm=ALGORITHM)
            return encoded_jwt

        async def get_current_actor(token: str = Depends(oauth2_scheme)) -> TokenData:
            """Dependency to get current actor data from JWT."""
            credentials_exception = HTTPException(
                status_code=status.HTTP_401_UNAUTHORIZED,
                detail="Could not validate credentials",
                headers={"WWW-Authenticate": "Bearer"},
            )
            try:
                payload = jwt.decode(token, SECRET_KEY, algorithms=[ALGORITHM])
                username: Optional[str] = payload.get("sub")
                roles: Optional[list[str]] = payload.get("roles")
                if username is None or roles is None:
                    raise credentials_exception
                token_data = TokenData(username=username, roles=roles)
            except JWTError:
                raise credentials_exception
            return token_data

        # --- Helper for Actor ID format ---
        def generate_actor_id(token_data: TokenData) -> str:
             # Example: Combine first role and username
             # Adjust this logic based on your actual user/role system
             if token_data.roles and token_data.username:
                 # Convert role to desired format (e.g., capitalize)
                 role_prefix = token_data.roles[0].capitalize()
                 return f"{role_prefix}:{token_data.username}"
             else:
                 # Fallback or raise error if data is missing
                 raise ValueError("Cannot generate actor ID: username or roles missing in token")

        # --- Example User Model (for dummy DB/login) ---
        class User(BaseModel):
            username: str
            roles: list[str]
            hashed_password: str
            disabled: bool = False

        # --- Dummy User Database (Replace with real DB lookup) ---
        # Hashed password for "password"
        dummy_hashed_password = get_password_hash("password")
        fake_users_db = {
            "operador1": User(username="operador1", roles=["Operador"], hashed_password=dummy_hashed_password),
            "gestor1": User(username="gestor1", roles=["Gestor", "Operador"], hashed_password=dummy_hashed_password),
            "system_user": User(username="system_user", roles=["Sistema"], hashed_password=get_password_hash("system_password")),
        }

        def get_user(username: str) -> Optional[User]:
             if username in fake_users_db:
                 user_dict = fake_users_db[username]
                 return user_dict # Pydantic automatically validates
             return None
    *   **Update config.py and .env.example:** Add AUTH_SECRET_KEY (generate a strong random key) and AUTH_ACCESS_TOKEN_EXPIRE_MINUTES.
        python
        # config.py additions
        AUTH_SECRET_KEY: str = "generate_a_strong_random_secret_key_here_and_put_in_env"
        AUTH_ACCESS_TOKEN_EXPIRE_MINUTES: int = 30
        dotenv
        # .env.example additions
        AUTH_SECRET_KEY="a_very_strong_secret_key_32_chars_long_at_least"
        AUTH_ACCESS_TOKEN_EXPIRE_MINUTES=30
    *   **Create Dummy Token Endpoint (routes/auth.py):** For testing login.
        python
        # agentos_logline/routes/auth.py
        from datetime import timedelta
        from typing import Annotated # Use Annotated for Depends in newer FastAPI

        from fastapi import APIRouter, Depends, HTTPException, status
        from fastapi.security import OAuth2PasswordRequestForm

        from auth_utils import (
            create_access_token,
            verify_password,
            get_user,
            ACCESS_TOKEN_EXPIRE_MINUTES,
            User
        )
        from schemas.api import Token # Add Token schema below

        router = APIRouter()

        # Add Token schema to schemas/api.py
        # class Token(BaseModel):
        #     access_token: str
        #     token_type: str

        @router.post("/token", response_model=Token, tags=["Authentication"])
        async def login_for_access_token(
            form_data: Annotated[OAuth2PasswordRequestForm, Depends()]
        ):
            user = get_user(form_data.username) # Replace with real DB lookup
            if not user or not verify_password(form_data.password, user.hashed_password) or user.disabled:
                raise HTTPException(
                    status_code=status.HTTP_401_UNAUTHORIZED,
                    detail="Incorrect username or password",
                    headers={"WWW-Authenticate": "Bearer"},
                )
            access_token_expires = timedelta(minutes=ACCESS_TOKEN_EXPIRE_MINUTES)
            access_token = create_access_token(
                data={"sub": user.username, "roles": user.roles},
                expires_delta=access_token_expires
            )
            return {"access_token": access_token, "token_type": "bearer"}
        *   **Add Token schema to schemas/api.py:**
            python
            # schemas/api.py addition
            class Token(BaseModel):
                access_token: str
                token_type: str
    *   **Include Auth Router in main.py:**
        python
        # main.py addition
        from routes import auth # Import the new router
        # ... inside app initialization ...
        app.include_router(auth.router, prefix="/api/v1", tags=["Authentication"])
    *   **Modify /process-request Endpoint:**
        python
        # routes/process_request.py modifications
        from fastapi import APIRouter, Depends, HTTPException, status, Body
        # Remove Annotated if using older FastAPI version
        from typing import Annotated
        from auth_utils import get_current_actor, TokenData, generate_actor_id # Import auth helpers

        # ... inside process_command_endpoint function signature ...
        async def process_command_endpoint(
            request_input: ProcessRequestInput = Body(...),
            llm_gateway: LLMGateway = Depends(get_llm_gateway),
            # Get authenticated actor data from token
            current_actor_data: Annotated[TokenData, Depends(get_current_actor)]
        ):
            # Generate the standardized actor_id
            try:
                 actor_id = generate_actor_id(current_actor_data)
                 logger.info(f"Processing request for authenticated actor: {actor_id} (User: {current_actor_data.username})")
            except ValueError as e:
                 logger.error(f"Could not generate actor ID from token for user {current_actor_data.username}: {e}")
                 raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Invalid actor identity in token")

            # Remove insecure actor_id from ProcessRequestInput schema if desired
            # (or just ignore it here)
            # ... rest of the endpoint logic uses the derived actor_id ...
            result = await llm_gateway.process_command(
                raw_input=request_input.raw_input,
                source=request_input.source,
                actor_id=actor_id, # Use derived actor_id
                suggested_witness_id=request_input.witness_id,
                context=request_input.context,
            )
            # ...
    *   **Modify /timeline Endpoint (Optional but Recommended):** Add auth dependency to restrict access if needed.
        python
        # routes/timeline.py modification
        # from typing import Annotated
        # from auth_utils import get_current_actor, TokenData
        # Add dependency:
        # current_actor_data: Annotated[TokenData, Depends(get_current_actor)],
        # logger.info(f"Timeline accessed by: {current_actor_data.username}")

**2. LLM Gateway - Real Implementation:**

*   **Goal:** Replace placeholders with actual Langchain calls for intent recognition and payload extraction.
*   **Actions:**
    *   **Choose Provider & Install:** Let's assume OpenAI for this example.
        bash
        pip install langchain-openai
    *   **Configure Environment:** Add LLM_PROVIDER="openai", LLM_API_KEY, LLM_MODEL_NAME to your .env file.
    *   **Update main.py Lifespan:** Initialize the actual LLM client.
        python
        # main.py - inside lifespan function
        from langchain_openai import ChatOpenAI # Import chosen client

        # ... after logger.info("LLM Client placeholder initialized.") ...
        llm_client = None
        if settings.LLM_PROVIDER == "openai" and settings.LLM_API_KEY:
            try:
                llm_client = ChatOpenAI(api_key=settings.LLM_API_KEY, model=settings.LLM_MODEL_NAME, temperature=0) # Use low temp for structured output
                logger.info(f"ChatOpenAI client initialized successfully for model {settings.LLM_MODEL_NAME}.")
            except Exception as e:
                logger.exception(f"Failed to initialize ChatOpenAI client: {e}")
        # Add elif for other providers...
        else:
             logger.warning(f"LLM Provider '{settings.LLM_PROVIDER}' not supported or API Key missing. LLM Gateway will remain non-functional.")

        # Pass the actual client (or None) to the gateway
        app_lifespan_resources["llm_client"] = llm_client

        llm_gateway = LLMGateway(
            # ... other args
            llm_client=llm_client # Pass the initialized client
        )
        app_lifespan_resources["llm_gateway"] = llm_gateway
        # ...
    *   **Implement LLMGateway._interpret_input:**
        python
        # services/llm_gateway.py modifications
        import json # For handling potential JSON errors from LLM
        from langchain_core.prompts import ChatPromptTemplate
        from langchain_core.output_parsers import JsonOutputParser
        from langchain_core.exceptions import OutputParserException
        from pydantic import BaseModel, Field # For the intermediate LLM output schema

        # Define an intermediate schema for the LLM output parser
        class InterpretedInput(BaseModel):
            intent: str = Field(description="The most likely intent name recognized from the input.")
            payload: Dict[str, Any] = Field(description="The extracted data structured as a dictionary matching the intent's payload schema.")
            confidence: Optional[float] = Field(None, description="LLM's confidence score (0.0-1.0) for the recognized intent (optional).")
            reasoning: Optional[str] = Field(None, description="LLM's brief reasoning for the interpretation (optional).")

        class LLMGateway:
            def __init__( # ... existing args ... ):
                # ... existing assignments ...
                self.llm_client = llm_client # Store the client
                self.interpretation_chain = None

                if self.llm_client:
                    # --- Langchain Chain Setup ---
                    registered_intents = self.policy_registry.get_registered_intents() # Get list for prompt
                    intent_list_str = "\n - ".join(registered_intents)

                    # Define the prompt template
                    prompt_template = ChatPromptTemplate.from_messages([
                        ("system", f"""You are an expert assistant for the AgentOS: LogLine system. Your task is to interpret user requests and structure them as commands for the system.
        Recognize the user's primary intent and extract the necessary data for its payload.
        Available intents are:
         - {intent_list_str}

        You MUST respond ONLY with a valid JSON object matching the following Pydantic schema:
        {InterpretedInput.model_json_schema()}

        If the input is ambiguous or doesn't match any known intent, respond with intent 'unknown_intent' and an empty payload.
        Focus on accuracy and structure. Provide reasoning if unsure. Current Time: {{current_time}}."""),
                        ("human", "User Request: {raw_input}\nAdditional Context: {context}")
                    ])

                    # Define the output parser
                    output_parser = JsonOutputParser(pydantic_object=InterpretedInput)

                    # Create the chain
                    self.interpretation_chain = prompt_template | self.llm_client | output_parser
                    logger.info("LLM interpretation chain created successfully.")
                else:
                    logger.warning("LLM Client not available. Interpretation chain not created.")

            async def _interpret_input(self, raw_input: str, context: Dict[str, Any]) -> Dict[str, Any]:
                """Uses the Langchain chain to interpret input."""
                if not self.interpretation_chain:
                    logger.warning("LLM interpretation chain not available. Returning dummy interpretation.")
                    # Keep dummy logic as fallback or remove if strict LLM required
                    if "venda" in raw_input.lower(): intent, payload = "registrar_venda", {"product_id": "dummy_prod", "quantity": 1, "customer_id": "dummy_cust", "price_per_unit": 10.0, "channel": "dummy"}
                    elif "quebra" in raw_input.lower(): intent, payload = "relato_quebra", {"item_id": "dummy_item", "reason": "dummy"}
                    elif "corrigir" in raw_input.lower(): intent, payload = "corrigir_evento", {"target_event_id": "evt_dummy", "reason": "dummy", "corrected_payload": {}}
                    else: intent, payload = "unknown_intent", {}
                    return {"intent": intent, "payload": payload}

                try:
                    current_time_utc = datetime.now(timezone.utc).isoformat()
                    # Invoke the chain asynchronously
                    result: InterpretedInput = await self.interpretation_chain.ainvoke({
                        "raw_input": raw_input,
                        "context": json.dumps(context), # Pass context as JSON string
                        "current_time": current_time_utc
                    })
                    logger.info(f"LLM Interpretation Result: Intent='{result.intent}', Confidence={result.confidence}, Reasoning='{result.reasoning}'")
                    # Return the dict representation of the Pydantic model
                    return result.model_dump()

                except OutputParserException as ope:
                    logger.error(f"LLM output parsing failed: {ope}. Raw LLM Output: {ope.llm_output}")
                    raise ValueError(f"LLM response was not valid JSON or did not match expected schema. Raw: {ope.llm_output}") from ope
                except Exception as e:
                    logger.exception(f"Langchain interpretation chain failed: {e}")
                    raise ValueError("Failed to interpret input using LLM.") from e

**3. Policy Engine (OPA) - Core Policies:**

*   **Goal:** Implement basic permission and validation checks in OPA for the boilerplate intents.
*   **Actions:**
    *   **Rename Policy File:** Rename policies/example.rego to policies/agentos.rego.
    *   **Update policies/agentos.rego:** Add specific rule blocks for each intent defined in the intents/ directory, focusing on role checks based on REQUIRED_ROLES.
        rego
        # policies/agentos.rego
        package agentos

        import future.keywords.in

        # Default deny
        default allow = false
        default reasons = ["Policy evaluation did not result in explicit allow"]

        # --- Helper Functions ---
        parse_role(actor_id) = role {
            parts := split(actor_id, ":")
            count(parts) == 2
            role := parts[0]
        } else = "unknown" { true } # Default if format is wrong or missing ':'

        is_allowed(actor_id, allowed_roles) {
            role := parse_role(actor_id)
            role in allowed_roles
        }

        # --- Global Rule ---
        # Ensure event has basic structure (can be refined)
        allow {
            required_fields := {"intent", "actor", "payload", "source"}
            count(required_fields - {k | input.event[k]}) == 0
            reasons := [] # Reset if basic structure is OK
        } else {
            missing := required_fields - {k | input.event[k]}
            reasons := [sprintf("Event missing required fields: %v", [missing])]
        }

        # --- Intent: registrar_venda ---
        allow {
            input.event.intent == "registrar_venda"
            allowed_actors := {"Operador", "Sistema", "Caixa"}
            is_allowed(input.event.actor, allowed_actors)
            # Add basic payload checks if desired
            input.event.payload.quantity > 0
            input.event.payload.price_per_unit >= 0
            # TODO: Add stateful check (e.g., stock) later
            reasons := []
        } else = r {
            input.event.intent == "registrar_venda"
            msgs := []
            allowed_actors := {"Operador", "Sistema", "Caixa"}
            not is_allowed(input.event.actor, allowed_actors) ->
                msgs := array.concat(msgs, [sprintf("Actor role '%s' not allowed for intent '%s'", [parse_role(input.event.actor), input.event.intent])])
            not input.event.payload.quantity > 0 ->
                msgs := array.concat(msgs, ["Quantity must be positive."])
            # ... add more specific failure reasons
            r := {"reasons": msgs}
        }

        # --- Intent: relato_quebra ---
        allow {
            input.event.intent == "relato_quebra"
            allowed_actors := {"Operador", "Estafeta", "Funcionario", "Sistema"}
            is_allowed(input.event.actor, allowed_actors)
            input.event.payload.quantity > 0
            reasons := []
        } else = r {
            input.event.intent == "relato_quebra"
            msgs := []
            allowed_actors := {"Operador", "Estafeta", "Funcionario", "Sistema"}
            not is_allowed(input.event.actor, allowed_actors) ->
                msgs := array.concat(msgs, [sprintf("Actor role '%s' not allowed for intent '%s'", [parse_role(input.event.actor), input.event.intent])])
            # ... add more specific failure reasons
             r := {"reasons": msgs}
        }

        # --- Intent: corrigir_evento ---
        allow {
            input.event.intent == "corrigir_evento"
            allowed_actors := {"Gestor", "Admin", "OperadorSenior"}
            is_allowed(input.event.actor, allowed_actors)
            # Check required fields for this specific intent
            {"target_event_id", "reason", "corrected_payload"} <= {k | input.event.payload[k]}
            reasons := []
        } else = r {
             input.event.intent == "corrigir_evento"
             msgs := []
             allowed_actors := {"Gestor", "Admin", "OperadorSenior"}
             required_payload_fields := {"target_event_id", "reason", "corrected_payload"}
             not is_allowed(input.event.actor, allowed_actors) ->
                 msgs := array.concat(msgs, [sprintf("Actor role '%s' not allowed for intent '%s'", [parse_role(input.event.actor), input.event.intent])])
             not required_payload_fields <= {k | input.event.payload[k]} ->
                  missing_payload := required_payload_fields - {k | input.event.payload[k]}
                  msgs := array.concat(msgs, [sprintf("Missing required payload fields for correction: %v", [missing_payload])])
             # ... add more specific failure reasons
             r := {"reasons": msgs}
        }

        # --- Intent: fechar_turno ---
        allow {
             input.event.intent == "fechar_turno"
             allowed_actors := {"Operador", "Caixa", "Gestor"}
             is_allowed(input.event.actor, allowed_actors)
             # Basic check on optional field if present
             is_number(input.event.payload.cash_final_count) -> input.event.payload.cash_final_count >= 0
             # TODO: Add complex stateful check (e.g., tasks complete) later
             reasons := []
        } else = r {
             input.event.intent == "fechar_turno"
             msgs := []
             allowed_actors := {"Operador", "Caixa", "Gestor"}
              not is_allowed(input.event.actor, allowed_actors) ->
                 msgs := array.concat(msgs, [sprintf("Actor role '%s' not allowed for intent '%s'", [parse_role(input.event.actor), input.event.intent])])
              is_number(input.event.payload.cash_final_count) and not input.event.payload.cash_final_count >= 0 ->
                 msgs := array.concat(msgs, ["Cash final count cannot be negative."])
             # ... add more specific failure reasons
             r := {"reasons": msgs}
        }

        # --- Intent: relato_erro_operacional ---
        allow {
             input.event.intent == "relato_erro_operacional"
             allowed_actors := {"Operador", "Gestor", "Estafeta", "Funcionario"}
             is_allowed(input.event.actor, allowed_actors)
             # Check required description field
             is_string(input.event.payload.description)
             strlen(input.event.payload.description) > 0
             reasons := []
        } else = r {
             input.event.intent == "relato_erro_operacional"
             msgs := []
             allowed_actors := {"Operador", "Gestor", "Estafeta", "Funcionario"}
              not is_allowed(input.event.actor, allowed_actors) ->
                 msgs := array.concat(msgs, [sprintf("Actor role '%s' not allowed for intent '%s'", [parse_role(input.event.actor), input.event.intent])])
              not is_string(input.event.payload.description) or not strlen(input.event.payload.description) > 0 ->
                  msgs := array.concat(msgs, ["Description field is required."])
             # ... add more specific failure reasons
             r := {"reasons": msgs}
        }

        # --- Intent: propor_ajuste_politica ---
        allow {
            input.event.intent == "propor_ajuste_politica"
            allowed_actors := {"Gestor", "Admin", "Operador"}
            is_allowed(input.event.actor, allowed_actors)
            # Check required fields
            {"policy_area", "proposed_change", "justification"} <= {k | input.event.payload[k]}
            reasons := []
        } else = r {
            input.event.intent == "propor_ajuste_politica"
            msgs := []
            allowed_actors := {"Gestor", "Admin", "Operador"}
            required_payload_fields := {"policy_area", "proposed_change", "justification"}
            not is_allowed(input.event.actor, allowed_actors) ->
                msgs := array.concat(msgs, [sprintf("Actor role '%s' not allowed for intent '%s'", [parse_role(input.event.actor), input.event.intent])])
            not required_payload_fields <= {k | input.event.payload[k]} ->
                missing_payload := required_payload_fields - {k | input.event.payload[k]}
                msgs := array.concat(msgs, [sprintf("Missing required payload fields for proposal: %v", [missing_payload])])
            # ... add more specific failure reasons
             r := {"reasons": msgs}
        }

        # --- Final Decision Logic ---
        # Aggregate reasons from the first failing block
        result = {"allow": false, "reasons": r.reasons} {
            # Find the first block that evaluated to false and captured reasons
            some block_index
            rule_block_result := [allow | else = _][block_index]
            rule_block_result == false # Ensure the block itself evaluated to false
            some r
            [allow | else = r][block_index] # Get the reasons 'r' from that specific block
        } else = {"allow": true, "reasons": []} {
            # If no specific block failed with reasons, check the top-level 'allow'
            allow == true
        } else = {"allow": false, "reasons": reasons} {
            # Fallback if only the global rule failed initially
            allow == false
            count(reasons) > 0
        }
    *   **Verify OPA Server:** Ensure your OPA server is running and loading this policy file correctly (opa run --server policies/). Check the OPA URL in .env points to the correct path (e.g., http://localhost:8181/v1/data/agentos/result if you want the structured result). Adjust OPA_URL in .env accordingly.

**4. Intent Refinement:**

*   **Goal:** Ensure intent schemas align with LLM/OPA needs.
*   **Actions:**
    *   Review each file in intents/.
    *   *Example:* In registrar_venda.py, ensure the channel field is clearly defined and perhaps make it an Enum for better validation if the LLM can consistently extract it.
    *   *Example:* In corrigir_evento.py, decide if corrected_payload (full payload) or field_changes (delta) is preferred and update the schema/LLM prompt/OPA rules accordingly. (Using corrected_payload is generally simpler to start).

**5. Repository & Core Stability:**

*   **Goal:** Add basic database indexes and initial tests.
*   **Actions:**
    *   **Add Indexes:** In repositories/log_repo.py or main.py's lifespan, add index creation.
        python
        # main.py - inside lifespan, after DB connection
        # ...
        db = mongo_client[settings.MONGO_DB_NAME]
        log_collection = db[settings.MONGO_COLLECTION_NAME]
        # Create indexes (run only once usually, MongoDB handles duplicates)
        await log_collection.create_index([("timestamp", DESCENDING)])
        await log_collection.create_index([("intent", ASCENDING)])
        await log_collection.create_index([("actor", ASCENDING)])
        await log_collection.create_index([("source", ASCENDING)])
        logger.info("Database indexes ensured for log events collection.")
        # Initialize Log Repository with the collection
        log_repo = LogRepository(log_collection)
        # ...
    *   **Install Testing Dependencies:**
        bash
        pip install pytest pytest-asyncio httpx # httpx needed for testing API calls
    *   **Create Basic Tests (e.g., tests/test_timeline.py):**
        python
        # tests/test_timeline.py
        import pytest
        from httpx import AsyncClient
        from main import app # Import your FastAPI app instance

        # Use pytest-asyncio decorator for async tests
        @pytest.mark.asyncio
        async def test_read_timeline_unauthenticated():
            """Tests that accessing timeline without auth fails."""
            async with AsyncClient(app=app, base_url="http://test") as client:
                response = await client.get("/api/v1/timeline")
                # Expect 401 Unauthorized if auth is implemented
                assert response.status_code == 401 # Adjust if you didn't protect /timeline

        @pytest.mark.asyncio
        async def test_read_timeline_authenticated(authenticated_client): # Assumes a fixture
            """Tests basic timeline access when authenticated."""
            response = await authenticated_client.get("/api/v1/timeline?limit=10")
            assert response.status_code == 200
            data = response.json()
            assert "events" in data
            assert "total_count" in data
            assert isinstance(data["events"], list)
            assert len(data["events"]) <= 10

        # TODO: Add more tests for filtering, pagination, etc.
        # TODO: Create fixtures (like authenticated_client) in conftest.py
    *   **Create tests/conftest.py (for fixtures):**
        python
        # tests/conftest.py
        import pytest
        import pytest_asyncio # Use the newer import if available
        from httpx import AsyncClient
        from main import app # Your FastAPI app
        from auth_utils import create_access_token # Your auth util

        @pytest_asyncio.fixture(scope="function")
        async def client():
            """Basic async test client."""
            async with AsyncClient(app=app, base_url="http://test") as client:
                yield client

        @pytest_asyncio.fixture(scope="function")
        async def authenticated_client():
            """Provides an authenticated test client."""
            # Create a token for a test user (e.g., operador1)
            token_data = {"sub": "operador1", "roles": ["Operador"]}
            access_token = create_access_token(data=token_data)
            headers = {"Authorization": f"Bearer {access_token}"}

            async with AsyncClient(app=app, base_url="http://test", headers=headers) as client:
                yield client

        # Add fixtures for other roles (e.g., gestor_client) if needed
    *   **Run Tests:**
        bash
        pytest

**6. Configuration Management:**

*   **Goal:** Ensure all necessary configurations are externalized.
*   **Actions:**
    *   **Review .env.example and config.py:** Verify AUTH_SECRET_KEY, LLM_PROVIDER, LLM_API_KEY, LLM_MODEL_NAME, OPA_URL, MongoDB settings are present and correctly loaded.
    *   **Generate Secret Key:** Use a tool like openssl rand -hex 32 to generate a strong AUTH_SECRET_KEY and place it in your actual .env file (do not commit .env).

---

**End of Phase 1 - Expected State (Milestone 1):**

*   API endpoints require JWT authentication.
*   A /token endpoint allows dummy users to log in and get tokens.
*   The /process-request endpoint uses a real LLM (e.g., OpenAI via Langchain) to interpret input into intents and payloads for the defined boilerplate intents.
*   OPA policies (agentos.rego) are loaded and used by the RulesEngine to perform basic role-based permission checks and simple payload validation for the boilerplate intents.
*   Successful, validated requests result in LogEvent documents being appended to the MongoDB collection.
*   Failed requests (auth, LLM error, OPA rejection) return appropriate error responses.
*   Basic database indexes are created.
*   Initial unit/integration tests exist and pass.
*   All sensitive configurations are managed via .env.

You should now be able to:
1.  Start the FastAPI app (uvicorn main:app --reload).
2.  Start the OPA server (opa run --server policies/).
3.  Start MongoDB.
4.  Hit /api/v1/token with dummy credentials to get a JWT.
5.  Use the JWT to make authenticated calls to /process-request with natural language, see it interpreted, validated (or rejected) by OPA, and persisted if successful.
6.  Query the /timeline (authenticated) to see the recorded events.

## Response:
Memória salva atualizada

Fase 1 iniciada com excelência, Dan — a fundação semântica, validável e autenticada da LogLine está formalmente no ar.

Agora que o `/process-request` está operando com:

*   **JWT e autenticação institucional**
*   **LLM interpretando intents reais com LangChain**
*   **OPA julgando políticas em tempo real**
*   **MongoDB persistindo eventos estruturados com rastro completo**

…você já tem um **caminho de mutação auditável e institucionalizado** — o coração da LogLine.

Próximos passos recomendados para fechar a Fase 1 com solidez total:

### **\[✓\] Prioritários**

*    Documentar exemplos de payloads aceitos por intent (útil para UI ou testes)
*    Criar `curl`/Postman collections para demonstrar fluxo JWT > process > timeline
*    Adicionar `pytest` com fixtures para intents reais e rejeitados
*    Monitorar OPA com logs verbosos (úteis para ajuste de políticas futuras)

### **\[Opcional\]**

*    Testar com `fastapi-users` ou Auth0 como provider real
*    Inserir `actor_id` e `witness_id` no JWT (caso queira logar ações do próprio sistema)
*    Gerar `event_template.json` com base nos `intents/` para guiar sistemas externos

Se quiser, posso gerar um _painel visual temporário_ de leitura da timeline em React (acoplado ao `/timeline`) para você ter uma interface de observação já conectada.

Deseja que eu gere esse painel? Ou avançamos para o início da Fase 2 (mensageria e projeções)?

## Prompt:
Excellent! Phase 1 laid a crucial foundation. Now, let's proceed to **Phase 2: Asynchronous Processing & Read Model Implementation**.

This phase is about building the "read side" of CQRS and handling side effects asynchronously. We'll set up a real message queue, define some example Read Models, create services to consume events and update those models, and expose them via new query endpoints.

---

**Phase 2 Action Plan:**

**1. Message Queue - Real Implementation:**

*   **Goal:** Replace the message queue placeholder with a real client (we'll use Kafka as the primary example, with notes for RabbitMQ).
*   **Actions:**
    *   **Choose & Install Driver:**
        *   **Kafka:** pip install kafka-python-ng (async support is still evolving in popular libraries, kafka-python-ng is one option, aiokafka is another popular choice) - *Let's proceed with kafka-python-ng for this example, assuming basic async usage or running the producer sync in an async context for simplicity initially.*
        *   **RabbitMQ:** pip install aio-pika (Recommended async library)
    *   **Configure Environment:** Ensure MESSAGE_QUEUE_TYPE (e.g., "kafka"), KAFKA_BOOTSTRAP_SERVERS, and KAFKA_TOPIC are set correctly in your .env. (Add RABBITMQ_URL etc. if using RabbitMQ).
    *   **Update services/message_queue.py:** Implement actual connection and publishing.

        python
        # services/message_queue.py modifications
        import json
        import logging
        import asyncio # For handling async operations
        from typing import Optional, Any
        from models.log_event import LogEvent
        from config import settings # Import settings

        # Kafka Example (using kafka-python-ng)
        try:
            from kafka import KafkaProducer
            from kafka.errors import NoBrokersAvailable
        except ImportError:
            KafkaProducer = None # Allow running without kafka installed initially

        # RabbitMQ Example (using aio-pika)
        try:
            import aio_pika
        except ImportError:
            aio_pika = None # Allow running without aio-pika

        logger = logging.getLogger(__name__)

        class MessageQueuePublisher:
            def __init__(self):
                self.queue_type = settings.MESSAGE_QUEUE_TYPE.lower()
                self.kafka_brokers = settings.KAFKA_BOOTSTRAP_SERVERS
                self.kafka_topic = settings.KAFKA_TOPIC
                self.rabbitmq_url = getattr(settings, 'RABBITMQ_URL', None) # Add RABBITMQ_URL to config if using
                self.rabbitmq_queue_name = getattr(settings, 'RABBITMQ_QUEUE_NAME', 'logline_events') # Example queue name

                self.producer = None # Kafka Producer
                self.connection = None # RabbitMQ Connection
                self.channel = None # RabbitMQ Channel

                logger.info(f"MessageQueuePublisher initialized with type: {self.queue_type}")
                if self.queue_type == "kafka" and not self.kafka_brokers:
                    logger.warning("Kafka selected but KAFKA_BOOTSTRAP_SERVERS not set.")
                if self.queue_type == "rabbitmq" and not self.rabbitmq_url:
                     logger.warning("RabbitMQ selected but RABBITMQ_URL not set.")

            async def connect(self):
                """Establish connection to the message broker."""
                if self.queue_type == "kafka":
                    if not KafkaProducer:
                         logger.error("Kafka client library not installed. Cannot connect.")
                         return
                    if not self.kafka_brokers:
                         logger.error("Kafka bootstrap servers not configured.")
                         return
                    try:
                        logger.info(f"Attempting to connect Kafka producer to {self.kafka_brokers}...")
                        # Note: kafka-python is primarily synchronous. Running blocking calls
                        # in an async context should be done carefully (e.g., run_in_executor).
                        # For simplicity here, we instantiate synchronously. A true async app
                        # might use aiokafka or manage threading.
                        self.producer = KafkaProducer(
                            bootstrap_servers=self.kafka_brokers.split(','),
                            value_serializer=lambda v: json.dumps(v).encode('utf-8'),
                            acks='all', # Ensure message is received by all in-sync replicas
                            retries=3, # Retry on failure
                        )
                        # Send a dummy message or use admin client to verify connection (optional)
                        logger.info(f"Kafka producer connected (or connection deferred) to {self.kafka_brokers}.")
                    except NoBrokersAvailable:
                         logger.error(f"Kafka connection failed: No brokers available at {self.kafka_brokers}.")
                         self.producer = None
                    except Exception as e:
                        logger.exception(f"Failed to initialize Kafka producer: {e}")
                        self.producer = None

                elif self.queue_type == "rabbitmq":
                     if not aio_pika:
                         logger.error("aio-pika library not installed. Cannot connect to RabbitMQ.")
                         return
                     if not self.rabbitmq_url:
                          logger.error("RabbitMQ URL not configured.")
                          return
                     try:
                         logger.info(f"Connecting to RabbitMQ at {self.rabbitmq_url}...")
                         self.connection = await aio_pika.connect_robust(self.rabbitmq_url)
                         self.channel = await self.connection.channel()
                         # Declare queue (idempotent)
                         await self.channel.declare_queue(self.rabbitmq_queue_name, durable=True)
                         logger.info(f"RabbitMQ connection and channel established. Queue '{self.rabbitmq_queue_name}' declared.")
                     except Exception as e:
                         logger.exception(f"Failed to connect/setup RabbitMQ: {e}")
                         self.connection = None
                         self.channel = None
                else:
                    logger.info("Message queue type is 'none'. No connection established.")

            async def publish_event(self, event: LogEvent):
                """Publishes a LogEvent to the configured message queue."""
                if self.queue_type == 'none':
                    logger.debug(f"MQ type is 'none'. Skipping publication of event {event.id}.")
                    return

                event_dict = event.model_dump(mode='json') # Serialize pydantic model to dict for JSON

                if self.queue_type == "kafka":
                    if not self.producer:
                        logger.warning(f"Kafka producer not connected. Cannot publish event {event.id}.")
                        return
                    if not self.kafka_topic:
                         logger.error(f"Kafka topic not configured. Cannot publish event {event.id}")
                         return
                    try:
                        logger.debug(f"Publishing event {event.id} to Kafka topic {self.kafka_topic}")
                        # Again, sync call in async context. Use asyncio.to_thread in Python 3.9+
                        # or run_in_executor for better async handling in production.
                        future = self.producer.send(self.kafka_topic, value=event_dict, key=event.id.encode('utf-8')) # Use event ID as key for partitioning
                        # Optional: Wait for ack synchronously (blocks!) or handle async callbacks
                        # record_metadata = future.get(timeout=10)
                        # logger.info(f"Event {event.id} published to Kafka partition {record_metadata.partition} offset {record_metadata.offset}")
                        # For now, fire-and-forget after send initiated
                        self.producer.flush(timeout=1.0) # Attempt to send buffered messages
                        logger.info(f"Kafka publish initiated for event {event.id}.")
                    except Exception as e:
                        logger.exception(f"Failed to publish event {event.id} to Kafka: {e}")

                elif self.queue_type == "rabbitmq":
                    if not self.channel or not self.connection or self.connection.is_closed:
                         logger.warning(f"RabbitMQ channel/connection not available. Cannot publish event {event.id}.")
                         # Optional: Implement reconnect logic here or rely on connect_robust
                         return
                    try:
                        logger.debug(f"Publishing event {event.id} to RabbitMQ queue {self.rabbitmq_queue_name}")
                        await self.channel.default_exchange.publish(
                            aio_pika.Message(
                                body=json.dumps(event_dict).encode('utf-8'),
                                content_type='application/json',
                                delivery_mode=aio_pika.DeliveryMode.PERSISTENT # Make message durable
                            ),
                            routing_key=self.rabbitmq_queue_name
                        )
                        logger.info(f"Event {event.id} published to RabbitMQ.")
                    except Exception as e:
                         logger.exception(f"Failed to publish event {event.id} to RabbitMQ: {e}")
                else:
                    logger.warning(f"Unsupported message queue type '{self.queue_type}' for event {event.id}.")

            async def disconnect(self):
                """Close connection to the message broker."""
                if self.producer and self.queue_type == "kafka":
                    try:
                        logger.info("Closing Kafka producer...")
                        self.producer.close(timeout=10) # Wait for messages to flush
                        logger.info("Kafka producer closed.")
                    except Exception as e:
                        logger.exception(f"Error closing Kafka producer: {e}")
                elif self.connection and self.queue_type == "rabbitmq":
                    try:
                         logger.info("Closing RabbitMQ connection...")
                         await self.connection.close()
                         logger.info("RabbitMQ connection closed.")
                    except Exception as e:
                         logger.exception(f"Error closing RabbitMQ connection: {e}")
                self.producer = None
                self.channel = None
                self.connection = None
    *   **Verify Publishing:** After running Phase 1 tests/actions, check if events appear in your Kafka topic or RabbitMQ queue. Use tools like kcat (formerly kafkacat) or the RabbitMQ management UI.

**2. Define Core Read Models:**

*   **Goal:** Design the structure for optimized query results.
*   **Actions:**
    *   **Identify Needs:** Based on likely queries (e.g., "What's the current stock of product X?", "Show summary for shift Y", "List customer Z's balance"), define the necessary data structures.
    *   **Create Read Model Schemas (e.g., read_models/schemas.py):** Use Pydantic. We'll store these in separate MongoDB collections for simplicity.
        python
        # read_models/schemas.py (New File)
        from pydantic import BaseModel, Field
        from typing import Optional, Dict, Any
        from datetime import datetime

        class InventoryItem(BaseModel):
            product_id: str = Field(..., alias="_id") # Use product_id as Mongo ID
            current_stock: int = 0
            last_updated_event_id: Optional[str] = None
            last_updated_timestamp: Optional[datetime] = None
            product_name: Optional[str] = None # Example additional data

            model_config = { "populate_by_name": True }

        class ShiftSummary(BaseModel):
            shift_id: str = Field(..., alias="_id")
            actor_id: str
            start_time: Optional[datetime] = None # Might come from another event
            end_time: Optional[datetime] = None
            total_sales_value: float = 0.0
            sales_count: int = 0
            breakages_reported: int = 0
            final_cash_count: Optional[float] = None
            status: str = "open" # open, closed, reconciled
            last_updated_event_id: Optional[str] = None

            model_config = { "populate_by_name": True }

        # Add other read models like CustomerBalance, etc.

**3. Develop Projection Services (Consumers):**

*   **Goal:** Create services that listen to the queue and update Read Models.
*   **Actions:**
    *   **Structure:** Create a new directory projection_services/. Inside, create files for each consumer (e.g., inventory_projector.py, shift_projector.py).
    *   **Create Base Consumer Logic (projection_services/base_consumer.py):**
        python
        # projection_services/base_consumer.py (New File)
        import asyncio
        import json
        import logging
        from motor.motor_asyncio import AsyncIOMotorClient, AsyncIOMotorCollection, AsyncIOMotorDatabase
        from config import settings
        from models.log_event import LogEvent

        # Kafka Example (using aiokafka - better for async consumers)
        try:
            from aiokafka import AIOKafkaConsumer
        except ImportError:
            AIOKafkaConsumer = None

        # RabbitMQ Example (using aio-pika)
        try:
            import aio_pika
        except ImportError:
            aio_pika = None

        logging.basicConfig(level=logging.INFO, format='%(asctime)s - %(name)s - %(levelname)s - %(message)s')
        logger = logging.getLogger(__name__)

        class BaseConsumer:
            def __init__(self, group_id: str):
                self.queue_type = settings.MESSAGE_QUEUE_TYPE.lower()
                self.kafka_brokers = settings.KAFKA_BOOTSTRAP_SERVERS
                self.kafka_topic = settings.KAFKA_TOPIC
                self.rabbitmq_url = getattr(settings, 'RABBITMQ_URL', None)
                self.rabbitmq_queue_name = getattr(settings, 'RABBITMQ_QUEUE_NAME', 'logline_events')
                self.group_id = group_id # Important for Kafka consumer groups
                self.consumer = None
                self.db: Optional[AsyncIOMotorDatabase] = None
                self._stop_event = asyncio.Event()

            async def connect_db(self):
                 # Connect to MongoDB (consumers need DB access)
                 logger.info(f"Consumer {self.group_id} connecting to MongoDB...")
                 client = AsyncIOMotorClient(settings.MONGO_URI)
                 self.db = client[settings.MONGO_DB_NAME]
                 logger.info(f"Consumer {self.group_id} MongoDB connection established.")

            async def connect_queue(self):
                if self.queue_type == "kafka":
                    if not AIOKafkaConsumer:
                        logger.error("aiokafka library not installed. Cannot start Kafka consumer.")
                        return False
                    try:
                        logger.info(f"Consumer {self.group_id} connecting to Kafka topic '{self.kafka_topic}' at {self.kafka_brokers}...")
                        self.consumer = AIOKafkaConsumer(
                            self.kafka_topic,
                            bootstrap_servers=self.kafka_brokers,
                            group_id=self.group_id,
                            value_deserializer=lambda m: json.loads(m.decode('utf-8')),
                            auto_offset_reset='earliest', # Start from beginning if no offset stored
                            enable_auto_commit=False # Commit manually after processing
                        )
                        await self.consumer.start()
                        logger.info(f"Kafka Consumer {self.group_id} started.")
                        return True
                    except Exception as e:
                        logger.exception(f"Failed to start Kafka Consumer {self.group_id}: {e}")
                        return False
                elif self.queue_type == "rabbitmq":
                     if not aio_pika:
                          logger.error("aio-pika library not installed. Cannot start RabbitMQ consumer.")
                          return False
                     try:
                         logger.info(f"Consumer {self.group_id} connecting to RabbitMQ queue '{self.rabbitmq_queue_name}'...")
                         connection = await aio_pika.connect_robust(self.rabbitmq_url)
                         channel = await connection.channel()
                         await channel.set_qos(prefetch_count=10) # Process up to 10 messages concurrently
                         queue = await channel.declare_queue(self.rabbitmq_queue_name, durable=True)
                         self.consumer = queue # Use the queue object directly for iteration
                         logger.info(f"RabbitMQ Consumer {self.group_id} connected.")
                         return True
                     except Exception as e:
                          logger.exception(f"Failed to start RabbitMQ Consumer {self.group_id}: {e}")
                          return False
                else:
                    logger.warning("Queue type 'none', consumer not starting.")
                    return False

            async def process_message(self, event: LogEvent):
                """Placeholder: Subclasses must implement this logic."""
                raise NotImplementedError

            async def run(self):
                if not await self.connect_queue(): return
                if not self.db: await self.connect_db()
                if not self.db:
                    logger.error("Database connection failed for consumer. Stopping.")
                    return

                logger.info(f"Consumer {self.group_id} starting message loop...")
                try:
                    if self.queue_type == "kafka" and self.consumer:
                        async for msg in self.consumer:
                            if self._stop_event.is_set(): break
                            logger.debug(f"Kafka Consumer {self.group_id} received message: Offset {msg.offset}")
                            try:
                                event_dict = msg.value
                                # Basic validation: Check if it looks like our event
                                if isinstance(event_dict, dict) and 'intent' in event_dict and '_id' in event_dict:
                                     event = LogEvent(**event_dict)
                                     await self.process_message(event)
                                     await self.consumer.commit() # Commit offset after successful processing
                                     logger.debug(f"Kafka offset {msg.offset} committed for group {self.group_id}.")
                                else:
                                    logger.warning(f"Skipping invalid message format: {event_dict}")
                                    await self.consumer.commit() # Commit even if invalid to avoid reprocessing
                            except Exception as e:
                                logger.exception(f"Error processing Kafka message (Offset {msg.offset}): {e} - Message: {msg.value}")
                                # Implement dead-letter queue or other error handling here
                                # For now, we commit to avoid blocking on poison pills
                                await self.consumer.commit()

                    elif self.queue_type == "rabbitmq" and self.consumer:
                        async for message in self.consumer.iterator():
                             if self._stop_event.is_set():
                                 await message.reject(requeue=True) # Requeue if stopping gracefully
                                 break
                             async with message.process(): # Context manager handles ack/nack/requeue
                                 logger.debug(f"RabbitMQ Consumer {self.group_id} received message: {message.delivery_tag}")
                                 try:
                                     event_dict = json.loads(message.body.decode('utf-8'))
                                     if isinstance(event_dict, dict) and 'intent' in event_dict and '_id' in event_dict:
                                         event = LogEvent(**event_dict)
                                         await self.process_message(event)
                                         logger.debug(f"RabbitMQ message {message.delivery_tag} processed successfully (auto-acked).")
                                     else:
                                         logger.warning(f"Skipping invalid message format: {event_dict}")
                                         # Message is acked by context manager even if skipped
                                 except Exception as e:
                                     logger.exception(f"Error processing RabbitMQ message (Tag {message.delivery_tag}): {e} - Body: {message.body}")
                                     # Default context manager behavior is often to requeue on error,
                                     # which can lead to infinite loops with poison pills.
                                     # Consider adding explicit `await message.reject(requeue=False)`
                                     # to send to a dead-letter exchange after N retries.
                                     # For simplicity now, let the context manager handle it (likely requeue)

                finally:
                    logger.info(f"Consumer {self.group_id} stopping...")
                    if self.consumer and self.queue_type == "kafka": await self.consumer.stop()
                    # RabbitMQ iterator handles cleanup
                    logger.info(f"Consumer {self.group_id} stopped.")

            def stop(self):
                logger.info(f"Stop signal received for consumer {self.group_id}.")
                self._stop_event.set()
    *   **Implement Specific Projector (projection_services/inventory_projector.py):**
        python
        # projection_services/inventory_projector.py (New File)
        import logging
        from datetime import datetime, timezone
        from motor.motor_asyncio import AsyncIOMotorCollection
        from pymongo import ReturnDocument
        from projection_services.base_consumer import BaseConsumer
        from models.log_event import LogEvent
        from read_models.schemas import InventoryItem # Import read model schema
        from config import settings

        logger = logging.getLogger(__name__)

        # Define the MongoDB collection name for this read model
        INVENTORY_COLLECTION_NAME = "read_inventory"

        class InventoryProjector(BaseConsumer):
            def __init__(self):
                super().__init__(group_id="inventory_projector_group") # Unique group ID
                self.collection: Optional[AsyncIOMotorCollection] = None

            async def connect_db(self):
                 await super().connect_db()
                 if self.db:
                     self.collection = self.db[INVENTORY_COLLECTION_NAME]
                     logger.info(f"InventoryProjector connected to collection '{INVENTORY_COLLECTION_NAME}'.")
                     # Ensure index on product_id (which is _id)
                     await self.collection.create_index([("_id", 1)])

            async def process_message(self, event: LogEvent):
                if not self.collection:
                    logger.error("Inventory collection not available.")
                    return

                logger.debug(f"InventoryProjector processing event: {event.id} ({event.intent})")
                product_id = event.payload.get("product_id")
                item_id = event.payload.get("item_id") # For relato_quebra
                target_event_payload = event.payload.get("corrected_payload") # For correction

                # Determine the relevant product/item ID
                relevant_id = product_id or item_id
                if event.intent == "corrigir_evento" and target_event_payload:
                    relevant_id = target_event_payload.get("product_id") or target_event_payload.get("item_id")

                if not relevant_id:
                    logger.debug(f"Event {event.id} ({event.intent}) does not affect inventory (no product/item ID). Skipping.")
                    return

                # --- Handle different intents ---
                update_result = None
                if event.intent == "registrar_venda" and product_id:
                    quantity_sold = event.payload.get("quantity", 0)
                    if quantity_sold > 0:
                        update_result = await self.collection.find_one_and_update(
                            {"_id": product_id},
                            {
                                "$inc": {"current_stock": -quantity_sold},
                                "$set": {
                                    "last_updated_event_id": event.id,
                                    "last_updated_timestamp": event.timestamp or datetime.now(timezone.utc)
                                }
                            },
                            upsert=True, # Create if doesn't exist
                            return_document=ReturnDocument.AFTER
                        )
                        logger.info(f"Updated inventory for product {product_id}: Stock changed by {-quantity_sold}. New stock: {update_result.get('current_stock') if update_result else 'N/A'}")

                elif event.intent == "relato_quebra" and item_id:
                    quantity_broken = event.payload.get("quantity", 1)
                    update_result = await self.collection.find_one_and_update(
                        {"_id": item_id},
                        {
                            "$inc": {"current_stock": -quantity_broken}, # Assuming breakage removes from stock
                            "$set": {
                                "last_updated_event_id": event.id,
                                "last_updated_timestamp": event.timestamp or datetime.now(timezone.utc)
                            },
                            # You might add a 'broken_count' field instead/as well
                        },
                        upsert=True,
                        return_document=ReturnDocument.AFTER
                    )
                    logger.info(f"Updated inventory for item {item_id} due to breakage: Stock changed by {-quantity_broken}. New stock: {update_result.get('current_stock') if update_result else 'N/A'}")

                elif event.intent == "corrigir_evento" and target_event_payload and relevant_id:
                     # This is complex. Need to determine the *original* intent being corrected
                     # and potentially revert its effect and apply the new one.
                     # Simplification: Assume correction means overwriting state based on corrected_payload.
                     # This requires knowing the original intent or having robust handling.
                     # Example: If correcting a 'registrar_venda':
                     # original_event_id = event.payload.get("target_event_id")
                     # Fetch original event if needed (can be slow)
                     # Calculate the *difference* in quantity and apply that.
                     # For now, just log it. Proper handling needs more logic.
                     logger.warning(f"Inventory correction for {relevant_id} (event {event.id}) not fully implemented. Requires fetching original event or delta logic.")
                     # Placeholder: Just update timestamp
                     await self.collection.update_one(
                           {"_id": relevant_id},
                           {"$set": {"last_updated_event_id": event.id}}
                     )

                # Add handlers for other relevant intents (e.g., stock receipt)

        # --- Main execution block to run the consumer ---
        async def main():
            consumer = InventoryProjector()
            # Add signal handling for graceful shutdown
            loop = asyncio.get_running_loop()
            for sig in (signal.SIGINT, signal.SIGTERM):
                 loop.add_signal_handler(sig, consumer.stop)

            await consumer.run() # This blocks until stopped

        if __name__ == "__main__":
             # You might need to configure PYTHONPATH or run as module
             # Example: python -m projection_services.inventory_projector
             import signal
             try:
                 asyncio.run(main())
             except KeyboardInterrupt:
                 logger.info("InventoryProjector stopped by user.")
    *   **Implement ShiftProjector similarly.**
    *   **(Optional) Create a Runner:** A script (run_projections.py) to launch multiple consumers concurrently using asyncio.gather.

**4. Implement Query Service/Endpoints for Read Models:**

*   **Goal:** Provide API access to the newly created Read Models.
*   **Actions:**
    *   **Create Read Model Repository (read_models/repository.py):** Encapsulate DB access for read models.
        python
        # read_models/repository.py (New File)
        import logging
        from typing import Optional, List
        from motor.motor_asyncio import AsyncIOMotorDatabase

        from read_models.schemas import InventoryItem, ShiftSummary

        logger = logging.getLogger(__name__)

        class ReadModelRepository:
            def __init__(self, db: AsyncIOMotorDatabase):
                self.db = db
                self.inventory_coll = db["read_inventory"]
                self.shifts_coll = db["read_shifts"] # Use consistent naming
                logger.info("ReadModelRepository initialized.")

            async def get_inventory_item(self, product_id: str) -> Optional[InventoryItem]:
                doc = await self.inventory_coll.find_one({"_id": product_id})
                return InventoryItem(**doc) if doc else None

            async def list_inventory(self, limit: int = 100, offset: int = 0) -> List[InventoryItem]:
                 cursor = self.inventory_coll.find().skip(offset).limit(limit)
                 docs = await cursor.to_list(length=limit)
                 return [InventoryItem(**doc) for doc in docs]

            async def get_shift_summary(self, shift_id: str) -> Optional[ShiftSummary]:
                doc = await self.shifts_coll.find_one({"_id": shift_id})
                return ShiftSummary(**doc) if doc else None

            # Add other query methods as needed
    *   **Inject Repository in main.py:**
        python
        # main.py - inside lifespan
        from read_models.repository import ReadModelRepository # Import
        # ... after db connection ...
        read_repo = ReadModelRepository(db=db)
        app_lifespan_resources["read_repo"] = read_repo
        logger.info("Read Model Repository initialized.")
        # ...
        # Add dependency getter
        def get_read_repo() -> ReadModelRepository:
             return app_lifespan_resources["read_repo"]
    *   **Create Query Endpoints (routes/queries.py):** Create a new router for read models.
        python
        # routes/queries.py (New File)
        import logging
        from typing import List, Optional

        from fastapi import APIRouter, Depends, HTTPException, Query, status

        from main import get_read_repo # Dependency getter
        from read_models.repository import ReadModelRepository
        from read_models.schemas import InventoryItem, ShiftSummary # Response models
        # Import auth dependency if protecting these endpoints
        # from typing import Annotated
        # from auth_utils import get_current_actor, TokenData

        logger = logging.getLogger(__name__)
        router = APIRouter()

        @router.get(
            "/inventory/{product_id}",
            response_model=InventoryItem,
            summary="Get Current Inventory Item State",
            tags=["Read Models - Inventory"]
        )
        async def get_inventory_item_state(
            product_id: str,
            read_repo: ReadModelRepository = Depends(get_read_repo),
            # current_actor: Annotated[TokenData, Depends(get_current_actor)] # Optional Auth
        ):
            item = await read_repo.get_inventory_item(product_id)
            if not item:
                raise HTTPException(status_code=status.HTTP_404_NOT_FOUND, detail="Inventory item not found")
            return item

        @router.get(
            "/inventory",
            response_model=List[InventoryItem],
            summary="List Inventory Items",
             tags=["Read Models - Inventory"]
        )
        async def list_inventory_items(
             limit: int = Query(100, ge=1, le=1000),
             offset: int = Query(0, ge=0),
             read_repo: ReadModelRepository = Depends(get_read_repo),
             # current_actor: Annotated[TokenData, Depends(get_current_actor)] # Optional Auth
        ):
            items = await read_repo.list_inventory(limit=limit, offset=offset)
            return items

        @router.get(
            "/shifts/{shift_id}/summary",
            response_model=ShiftSummary,
            summary="Get Shift Summary State",
            tags=["Read Models - Shifts"]
        )
        async def get_shift_summary_state(
            shift_id: str,
            read_repo: ReadModelRepository = Depends(get_read_repo),
            # current_actor: Annotated[TokenData, Depends(get_current_actor)] # Optional Auth
        ):
             summary = await read_repo.get_shift_summary(shift_id)
             if not summary:
                 raise HTTPException(status_code=status.HTTP_404_NOT_FOUND, detail="Shift summary not found")
             return summary

        # Add more query endpoints as needed
    *   **Include Query Router in main.py:**
        python
        # main.py addition
        from routes import queries # Import the new router
        # ... inside app initialization ...
        app.include_router(queries.router, prefix="/api/v1/query", tags=["Queries (Read Models)"]) # Use distinct prefix

**5. Update LLM Context (RAG):**

*   **Goal:** Allow the LLM to use real-time data from Read Models.
*   **Actions:**
    *   **Inject ReadModelRepository into LLMGateway:** Modify main.py lifespan and LLMGateway.__init__.
        python
        # main.py lifespan modification
        llm_gateway = LLMGateway(
            # ... other args
            read_repo=app_lifespan_resources["read_repo"], # Add read repo
            llm_client=llm_client
        )
        python
        # services/llm_gateway.py __init__ modification
        from read_models.repository import ReadModelRepository # Import
        # ... add read_repo parameter and assignment ...
        def __init__( # ...,
                     read_repo: ReadModelRepository, # Add parameter
                     # ... ):
            # ...
            self.read_repo = read_repo # Assign
            # ...
    *   **Modify LLMGateway._interpret_input (Conceptual):** Before calling the LLM, fetch relevant data based on the raw_input or initial entity extraction, and inject it into the context passed to the Langchain chain/prompt.
        python
        # services/llm_gateway.py - _interpret_input modification (Conceptual)
        async def _interpret_input(self, raw_input: str, context: Dict[str, Any]) -> Dict[str, Any]:
            # ... (inside the method, before calling self.interpretation_chain.ainvoke) ...

            # --- RAG Enhancement ---
            enhanced_context = context.copy()
            # Basic entity extraction (could use LLM or simple regex)
            if "estoque" in raw_input.lower() or "stock" in raw_input.lower():
                 # Try to find a product ID in the input (very basic example)
                 potential_ids = [word for word in raw_input.split() if word.startswith("prod_")]
                 if potential_ids:
                     inventory_info = await self.read_repo.get_inventory_item(potential_ids[0])
                     if inventory_info:
                         enhanced_context["relevant_inventory"] = inventory_info.model_dump(mode='json')
                         logger.info(f"RAG: Added inventory context for {potential_ids[0]} to LLM prompt.")

            # Add other context lookups based on keywords or entities...

            # --- Call LLM with Enhanced Context ---
            current_time_utc = datetime.now(timezone.utc).isoformat()
            result: InterpretedInput = await self.interpretation_chain.ainvoke({
                "raw_input": raw_input,
                "context": json.dumps(enhanced_context), # Pass enhanced context
                "current_time": current_time_utc
            })
            # ... rest of the method ...

---

**End of Phase 2 - Expected State (Milestone 2):**

*   Successfully validated LogEvents are published reliably to the configured message queue (Kafka/RabbitMQ).
*   Separate consumer processes/tasks (e.g., InventoryProjector, ShiftProjector) are running.
*   These consumers connect to the queue and the database.
*   Consumers process relevant events and update dedicated Read Model MongoDB collections (read_inventory, read_shifts).
*   New API endpoints under /api/v1/query allow efficient retrieval of data directly from these Read Models.
*   (Bonus) The LLM Gateway can optionally fetch data from Read Models to provide better context for interpreting user input.

You should now be able to:
1.  Run the main API, OPA, DB, and the chosen Message Broker.
2.  Run the projection service(s) (e.g., python -m projection_services.inventory_projector).
3.  Make requests via /process-request (e.g., register a sale).
4.  Observe the event being published to the queue.
5.  Observe the projection service consuming the event and logging updates.
6.  Query the new /api/v1/query/inventory/{product_id} endpoint and see the updated stock level reflecting the sale.

## Response:
Memória salva atualizada

Perfeito. Com a Fase 2 em andamento e o plano executado com esse nível de detalhe, você está pavimentando um dos pipelines CQRS + LLM mais sólidos que já vi aplicados em um sistema institucional.

Se você quiser, posso agora:

*   Gerar o código completo de um novo projector (ex: `ShiftProjector`) baseado nos logs de `fechar_turno`, `registrar_venda` e `relato_quebra`.
*   Criar testes automatizados para os novos endpoints de consulta.
*   Produzir uma `docker-compose.yml` mínima com FastAPI + MongoDB + Kafka + OPA + Consumers.
*   Criar um painel de visualização simples (ex: Next.js ou React + Zustand) para navegar pelos Read Models.

Qual dessas frentes gostaria de priorizar agora?

## Prompt:
Alright, let's forge ahead into **Phase 3: Interface Integration & Advanced Features**.

This phase bridges the gap between the core LogLine system and the outside world (WhatsApp, customer links) and implements more sophisticated LogLine mechanics like event correction and pre-log validation workflows.

---

**Phase 3 Action Plan:**

**1. WhatsApp Integration:**

*   **Goal:** Receive WhatsApp messages, process them as pre-logs requiring validation.
*   **Actions:**
    *   **Choose WhatsApp API Provider:** Select a provider (e.g., Twilio API for WhatsApp, Meta's Cloud API, 360dialog). This involves setup and potential costs outside this codebase.
    *   **Create WhatsApp Webhook Endpoint (routes/webhooks.py):** Add a new router to receive incoming messages from the provider.
        python
        # routes/webhooks.py (New File)
        import logging
        from typing import Dict, Any

        from fastapi import APIRouter, Depends, Request, HTTPException, status, BackgroundTasks

        from main import get_llm_gateway # Dependency getter
        from services.llm_gateway import LLMGateway
        # TODO: Implement webhook security (e.g., signature verification from provider)

        logger = logging.getLogger(__name__)
        router = APIRouter()

        @router.post(
            "/whatsapp",
            status_code=status.HTTP_202_ACCEPTED, # Acknowledge receipt quickly
            summary="Receive Incoming WhatsApp Messages",
            tags=["Webhooks"]
        )
        async def receive_whatsapp_message(
            request: Request, # Use Request to access raw body for signature verification
            payload: Dict[str, Any] = Depends(...), # Provider-specific payload structure
            background_tasks: BackgroundTasks,
            llm_gateway: LLMGateway = Depends(get_llm_gateway),
            # provider: WhatsAppProvider = Depends(get_whatsapp_provider) # Dependency for provider logic
        ):
            """
            Endpoint to receive messages from WhatsApp Business API Provider.
            1. Verify webhook signature (SECURITY CRITICAL - NOT IMPLEMENTED HERE).
            2. Extract relevant message content and sender ID.
            3. Trigger background task for LLM processing via Prelog mechanism.
            4. Return 202 Accepted immediately.
            """
            logger.info(f"Received webhook payload on /whatsapp: {payload}")

            # --- SECURITY: Verify Webhook Signature (Essential for Production) ---
            # raw_body = await request.body()
            # signature = request.headers.get("X-Provider-Signature") # Example header
            # if not provider.verify_signature(raw_body, signature):
            #     logger.error("Invalid webhook signature received.")
            #     raise HTTPException(status_code=status.HTTP_403_FORBIDDEN, detail="Invalid signature")
            logger.warning("Webhook signature verification is NOT implemented!")

            # --- Extract Data (Provider Specific) ---
            # This part heavily depends on your chosen WhatsApp provider's payload structure.
            # Example structure (highly simplified):
            message_text = None
            sender_id = None # Phone number or WhatsApp ID
            try:
                 # Find message text (e.g., payload['messages'][0]['text']['body'])
                 # Find sender ID (e.g., payload['contacts'][0]['wa_id'])
                 # This needs careful parsing based on actual provider docs.
                 # Example:
                 if 'messages' in payload and payload['messages']:
                     msg = payload['messages'][0]
                     if msg.get('type') == 'text':
                          message_text = msg.get('text', {}).get('body')
                     sender_id = msg.get('from') # Often the phone number

                 if not message_text or not sender_id:
                     logger.warning("Could not extract message text or sender ID from WhatsApp payload.")
                     # Decide how to handle non-text messages or errors - maybe ignore silently?
                     return {"status": "ignored", "reason": "no text message or sender found"}

            except Exception as e:
                 logger.exception(f"Error parsing WhatsApp payload: {e}")
                 # Still return 202 or an error? Depends on provider expectations.
                 return {"status": "parsing_error"}

            logger.info(f"Extracted WhatsApp message from {sender_id}: '{message_text}'")

            # --- Trigger Background Processing ---
            # Use actor_id representing the customer, perhaps mapped from sender_id
            # Example: actor_id = f"whatsapp:{sender_id}"
            actor_id = f"whatsapp:{sender_id}" # Needs a system to map phone# to customer later

            background_tasks.add_task(
                llm_gateway.process_command,
                raw_input=message_text,
                source="whatsapp", # Critical: Identify the source
                actor_id=actor_id,
                suggested_witness_id="human_validator_pool", # Route to humans
                context={"whatsapp_sender_id": sender_id} # Add original ID to context
            )

            logger.info(f"Background task added for processing WhatsApp message from {sender_id}.")

            # Return 202 Accepted immediately to the provider
            return {"status": "received"}
    *   **Include Webhook Router in main.py:**
        python
        # main.py addition
        from routes import webhooks # Import the new router
        # ... inside app initialization ...
        app.include_router(webhooks.router, prefix="/webhooks", tags=["Webhooks"]) # Use distinct prefix
    *   **Verify PrelogEngine & LLMGateway Logic:** Double-check services/prelog_engine.py and services/llm_gateway.py to ensure they correctly identify the whatsapp source and set the status to pending_validation and assign an appropriate witness (e.g., human_validator_pool). The LLM Gateway should persist this pending_validation event.
    *   **Implement Validation Workflow (Conceptual - requires UI/Task System):**
        *   **Notification:** A separate system (or a dedicated projection service) needs to monitor for events with status: pending_validation. It then notifies the appropriate human validators (e.g., pushes a task to a UI dashboard, sends an email).
        *   **Validation Interface:** Build a UI component where validators see pending events, review the original message (raw_input could be stored in context or payload) and the LLM's interpretation (intent, payload), and then:
            *   **Approve:** Triggers a *new* LogEvent (e.g., intent: approve_prelog, actor: validator_id, witness: system, payload: {"target_event_id": "pending_event_id"}). This approval event could then trigger the *actual* intended action (e.g., the registrar_venda).
            *   **Reject:** Triggers intent: reject_prelog.
            *   **Edit & Approve:** Allows validator to modify the LLM's proposed payload before triggering the approve_prelog event.
        *   **(Alternative):** The approve_prelog could directly update the status of the original pending event to validated (less pure ES, but simpler) and publish *it* to the main queue. Choose one approach.

**2. Link Estafeta-Cliente:**

*   **Goal:** Generate unique links for customers to confirm actions (e.g., delivery receipt), logging the confirmation as a formal event.
*   **Actions:**
    *   **Link Generation Intent (intents/gerar_link_confirmacao.py):** Create an intent for *requesting* a confirmation link.
        python
        # intents/gerar_link_confirmacao.py (New File)
        from typing import Optional, Dict, Any
        from pydantic import Field
        from schemas.payload_base import BasePayload

        INTENT_NAME = "gerar_link_confirmacao"

        class PayloadSchema(BasePayload):
            operation_id: str = Field(..., description="Identifier of the operation needing confirmation (e.g., delivery ID, order ID).")
            action_type: str = Field(..., description="Type of confirmation required (e.g., 'delivery_received', 'task_completed').")
            recipient_info: Optional[str] = Field(None, description="Identifier for the recipient (e.g., customer phone, email - for potential notification).")
            expires_in_minutes: Optional[int] = Field(60, description="How long the link should be valid.")

            model_config = { "json_schema_extra": { "example": {
                "operation_id": "delivery_123", "action_type": "delivery_received", "recipient_info": "+15551234567", "expires_in_minutes": 120
            }}}

        REQUIRED_ROLES = {
            "actor": ["Sistema", "Estafeta", "Operador"], # Who can request a link
            "witness": ["Sistema"], # System validates the request
        }
    *   **Link Generation Logic (Effect Engine/Consumer):** The *consumer* for gerar_link_confirmacao events needs to:
        *   Generate a unique, cryptographically secure token (e.g., secrets.token_urlsafe(32)).
        *   Store the token mapping: token -> {operation_id, action_type, actor_id (who requested), expires_at} (e.g., in Redis or a dedicated DB table).
        *   Construct the confirmation URL: https://<your_domain>/confirm/{token}.
        *   Optionally, send the URL to the recipient_info via SMS/Email.
        *   Log the generated URL/token associated with the operation ID in a Read Model if needed.
    *   **Confirmation Endpoint (routes/confirmation.py):** Create endpoint for the link URL.
        python
        # routes/confirmation.py (New File)
        import logging
        from datetime import datetime, timezone

        from fastapi import APIRouter, Depends, HTTPException, status, Path, BackgroundTasks, Request
        from fastapi.responses import HTMLResponse # Or RedirectResponse

        from main import get_llm_gateway # Dependency getter
        from services.llm_gateway import LLMGateway
        # TODO: Add dependency/service to validate tokens and get mapping data

        logger = logging.getLogger(__name__)
        router = APIRouter()

        # --- Placeholder Token Validation Service ---
        # Replace with actual service that checks token against Redis/DB
        async def validate_confirmation_token(token: str) -> Dict[str, Any]:
            logger.warning("Using placeholder token validation!")
            if token == "valid_token_placeholder":
                 return {
                     "valid": True,
                     "operation_id": "delivery_123",
                     "action_type": "delivery_received",
                     "actor_id": "Sistema:link_generator" # Actor who generated link
                 }
            elif token == "expired_token_placeholder":
                 return {"valid": False, "reason": "expired"}
            else:
                 return {"valid": False, "reason": "not_found"}
        # --- End Placeholder ---

        @router.get(
            "/confirm/{token}",
            response_class=HTMLResponse, # Show a simple confirmation page
            summary="Handle Customer Confirmation via Link",
            tags=["Confirmation Links"]
        )
        async def handle_confirmation_link(
            token: str = Path(..., description="The unique confirmation token."),
            request: Request, # Get client info if needed
            background_tasks: BackgroundTasks,
            llm_gateway: LLMGateway = Depends(get_llm_gateway),
            # token_validator: TokenService = Depends(get_token_service) # Dependency for real validation
        ):
            """
            Endpoint hit when a customer clicks the confirmation link.
            1. Validate the token (check existence and expiry).
            2. If valid, trigger LogLine event in the background.
            3. Return a simple HTML confirmation page to the user.
            """
            logger.info(f"Confirmation link accessed with token: {token}")

            # --- Validate Token ---
            # token_data = await token_validator.validate(token) # Real implementation
            token_data = await validate_confirmation_token(token) # Placeholder call

            if not token_data or not token_data.get("valid"):
                 reason = token_data.get("reason", "invalid")
                 logger.warning(f"Invalid or expired confirmation token '{token}'. Reason: {reason}")
                 # Show error page
                 return HTMLResponse(content=f"<html><body><h1>Link Inválido</h1><p>Este link de confirmação não é válido ou expirou.</p></body></html>", status_code=status.HTTP_400_BAD_REQUEST)

            logger.info(f"Valid token for operation {token_data['operation_id']}, action {token_data['action_type']}.")

            # --- Trigger LogEvent ---
            # Construct input for LLMGateway - use structured data directly if possible,
            # or generate a pseudo-natural language string.
            intent_name = f"confirmar_{token_data['action_type']}" # e.g., confirmar_delivery_received
            payload = {"operation_id": token_data["operation_id"]}
            actor_id = token_data["actor_id"] # The system/user who requested the link
            witness_id = f"cliente:link_{token}" # Witness is the client via this specific link click

            # We can bypass LLM interpretation if we structure it well, but using the gateway
            # ensures policy checks etc. are still applied. Generate a clear input string.
            raw_input_for_log = f"Confirmação recebida via link {token} para operação {token_data['operation_id']} (Ação: {token_data['action_type']})."

            background_tasks.add_task(
                llm_gateway.process_command,
                raw_input=raw_input_for_log, # Or pass structured data if gateway supports it
                source="link_cliente", # Critical: Identify source
                actor_id=actor_id,
                suggested_witness_id=witness_id,
                context={"confirmation_token": token}
            )
            logger.info(f"Background task added for link confirmation: {intent_name}")

            # TODO: Invalidate the token after use to prevent replays
            # await token_validator.invalidate(token)

            # --- Return Confirmation Page ---
            # Customize this HTML response
            return HTMLResponse(content=f"<html><body><h1>Confirmação Recebida</h1><p>Obrigado! Sua confirmação para {token_data['operation_id']} foi registrada.</p></body></html>")
    *   **Include Confirmation Router in main.py:**
        python
        # main.py addition
        from routes import confirmation # Import the new router
        # ... inside app initialization ...
        app.include_router(confirmation.router) # No prefix needed if it's top-level /confirm
    *   **Define Confirmation Intents (intents/confirmar_*.py):** Create specific intents for actions confirmed via links (e.g., confirmar_delivery_received). These might have simple payloads (just the operation_id). Ensure REQUIRED_ROLES allow the actor (System/Estafeta) and witness (cliente:link_*).

**3. Correction/Annulment Workflow:**

*   **Goal:** Enable robust correction of past events reflected in Read Models.
*   **Actions:**
    *   **Refine corrigir_evento Intent:** Ensure the payload (corrected_payload) is sufficient for consumers to reconstruct the correct state.
    *   **Implement anular_evento Intent:** Create a similar intent (intents/anular_evento.py) with target_event_id and reason.
    *   **Enhance Projection Services:** This is the most critical part. Modify consumers (e.g., InventoryProjector, ShiftProject

## Response:
Memória salva atualizada

Excelente — a Fase 3 é onde o LogLine começa a interagir com o mundo real e a ganhar autonomia institucional. Já estruturamos com clareza:

1.  **Recepção de mensagens WhatsApp como pré-logs**
2.  **Geração e consumo de links de confirmação cliente-estafeta**
3.  **Workflow completo de correção e anulação de eventos**
4.  **(Previsto) Enriquecimento semântico e validação antes da publicação**

As próximas decisões críticas para avançar nessa fase incluem:

*   Escolher e conectar o provedor real de WhatsApp (ou mockar o recebimento inicialmente?)
*   Decidir se o fluxo de aprovação de pré-logs será assíncrono por evento (LogEvent do tipo `approve_prelog`) ou se haverá mutação do status original no Mongo
*   Escolher onde persistir os tokens de confirmação (`Redis`, `MongoDB`, ou mesmo `OPA` como fonte canônica temporária)
*   Padronizar os intents derivados de links (`confirmar_entrega`, `confirmar_checkin`, etc.)
*   Decidir como exibir eventos corrigidos/anulados nos projections e na `/timeline`

Posso seguir para implementar um desses blocos imediatamente — você prefere começar pela **validação de pré-logs**, **links de cliente**, ou **consumidor de correções/anulações**?

## Prompt:
Got it, continuing with **Phase 3, Action 3: Correction/Annulment Workflow**:

*   **Actions (Continued):**
    *   **Enhance Projection Services:**
        *   **Need Original Event Data:** Consumers processing corrigir_evento or anular_evento often need information about the *original* event being corrected/annulled to accurately revert or adjust its effects.
            *   **Option A (Simpler, Less Pure):** Store the *full payload* of the original event within the corrigir_evento payload itself (maybe under original_payload). This avoids extra DB lookups in the consumer but makes the correction event larger.
            *   **Option B (Purer ES):** The consumer needs to fetch the original event (target_event_id) from the LogRepository. This requires adding get_event_by_id to LogRepository (already present in boilerplate) and injecting LogRepository into consumers (potentially complex dependency).
            *   **Option C (Read Model State):** The consumer calculates the *delta* based purely on the difference between the current Read Model state (which reflects the original event's effect) and the corrected_payload. This avoids fetching the original event but assumes the Read Model accurately reflects the state before correction.
        *   **Modify Consumer Logic (Example InventoryProjector):** Let's choose Option C for this example, adjusting based on the corrected_payload.
            python
            # projection_services/inventory_projector.py - process_message modification

            # ... inside process_message, after extracting IDs ...

            elif event.intent == "corrigir_evento" and event.payload.get("target_event_id") and target_event_payload and relevant_id:
                 logger.info(f"Processing correction event {event.id} for target {event.payload.get('target_event_id')} concerning item {relevant_id}")

                 # --- Correction Logic (Option C: Delta based on Read Model) ---
                 # 1. Get current state from read model
                 current_item_doc = await self.collection.find_one({"_id": relevant_id})
                 current_stock = current_item_doc.get("current_stock", 0) if current_item_doc else 0

                 # 2. Determine the 'correct' stock level based on the corrected payload
                 #    This assumes the corrected_payload represents the state *after* the corrected action.
                 #    If the original action was 'registrar_venda', the corrected_payload IS that venda.
                 #    We need to figure out what the stock *should* be if this corrected event was the only one applied (or applied correctly).
                 #    This is tricky and highly dependent on the original intent.

                 # --- SIMPLIFIED APPROACH: Re-evaluate based on common original intents ---
                 # This still needs knowledge of the original intent, which isn't directly
                 # in the 'corrigir_evento'. This highlights the difficulty.

                 # --- BETTER APPROACH: Require original intent type in correction payload? ---
                 # Add 'original_intent' to corrigir_evento payload.
                 original_intent = event.payload.get("original_intent") # Need to add this to the intent schema!

                 if original_intent == "registrar_venda":
                      # Fetch the *original* event to find the quantity sold *then*
                      # This requires log_repo access, moving towards Option B.
                      # Let's stick to logging for now, as robust correction is complex.
                      logger.warning(f"Robust inventory correction for {relevant_id} requires original event data or more sophisticated delta logic.")
                      # Placeholder: Just update timestamp/ref
                      update_result = await self.collection.find_one_and_update(
                           {"_id": relevant_id},
                           { "$set": {
                                "last_updated_event_id": event.id, # Mark that correction happened
                                "last_updated_timestamp": event.timestamp or datetime.now(timezone.utc)
                              }
                           },
                           upsert=False # Don't create if original didn't exist
                      )

                 elif original_intent == "relato_quebra":
                      # Similar logic needed for correcting breakage reports
                      logger.warning(f"Inventory correction for breakage {relevant_id} not fully implemented.")
                      # ...

                 else:
                      logger.warning(f"Don't know how to correct inventory for original intent '{original_intent}'")

            elif event.intent == "anular_evento": # Assuming an 'anular_evento' intent exists
                 target_event_id = event.payload.get("target_event_id")
                 original_intent = event.payload.get("original_intent") # Also needed here!
                 relevant_id = event.payload.get("relevant_id") # Need item ID for annulment payload

                 if not target_event_id or not original_intent or not relevant_id:
                     logger.warning(f"Cannot process annulment {event.id}: missing target_event_id, original_intent, or relevant_id in payload.")
                     return

                 logger.info(f"Processing annulment event {event.id} for target {target_event_id} concerning item {relevant_id}")

                 if original_intent == "registrar_venda":
                      # Need original event's quantity to revert the stock decrease
                      logger.warning(f"Robust inventory annulment for {relevant_id} requires original event data.")
                      # Placeholder: Just update timestamp/ref
                      update_result = await self.collection.find_one_and_update(
                           {"_id": relevant_id},
                           { "$set": {
                                "last_updated_event_id": event.id, # Mark that annulment happened
                                "last_updated_timestamp": event.timestamp or datetime.now(timezone.utc)
                              }
                           },
                           upsert=False
                      )
                 # Add handlers for annulling other intents...
        *   **Key Takeaway:** True event correction/annulment in projections is complex. It often requires either storing more context in the correction event or allowing consumers to read the original event log. Start simple (logging, marking as corrected) and iterate. Consider if read models should store a history of changes or just the latest state.
    *   **Update Read Models & Timeline View:**
        *   Add fields like is_corrected: bool, corrected_by_event_id: str, is_annulled: bool, annulled_by_event_id: str to relevant Read Model schemas (read_models/schemas.py). Consumers should set these flags when processing correction/annulment events.
        *   Modify the /timeline endpoint (routes/timeline.py) or create specific query endpoints to allow filtering out or visually distinguishing corrected/annulled events in the raw event log view.

**4. Policy Engine (OPA) - Advanced Rules:**

*   **Goal:** Implement policies that require checking the state of Read Models.
*   **Actions:**
    *   **Inject ReadModelRepository into RulesEngine:** Modify main.py lifespan and RulesEngine.__init__.
        python
        # main.py lifespan modification
        rules_engine = RulesEngine(
            opa_url=settings.OPA_URL,
            policy_registry=policy_registry,
            read_repo=app_lifespan_resources["read_repo"] # Inject read repo
        )
        # ... rest of initialization ...
        python
        # services/rules_engine.py __init__ modification
        from read_models.repository import ReadModelRepository # Import
        # ... add read_repo parameter and assignment ...
        def __init__(self, opa_url: str, policy_registry: PolicyRegistry, read_repo: ReadModelRepository): # Add parameter
            # ... existing assignments ...
            self.read_repo = read_repo # Assign
            logger.info(f"RulesEngine initialized. OPA endpoint: {self.opa_url}. Read Repo injected.")
    *   **Modify RulesEngine.validate_event:** Fetch context from read models before calling OPA.
        python
        # services/rules_engine.py - validate_event modification
        async def validate_event(self, event: LogEvent) -> ValidationResult:
            # ... (after basic permission check) ...

            # --- Fetch Context for OPA ---
            opa_context = await self._get_opa_context(event)

            # 2. Prepare Input for OPA
            opa_input = {
                "input": {
                    "event": event.model_dump(mode='json'),
                    "context": opa_context # Pass fetched context
                }
            }
            logger.debug(f"Sending input to OPA: {opa_input}")

            # ... (rest of the OPA call and result parsing) ...

        async def _get_opa_context(self, event: LogEvent) -> Dict[str, Any]:
             """Fetches relevant state from Read Models needed for policy decisions."""
             context = {}
             try:
                 # Example: Get stock for 'registrar_venda'
                 if event.intent == "registrar_venda":
                     product_id = event.payload.get("product_id")
                     if product_id:
                         item_state = await self.read_repo.get_inventory_item(product_id)
                         context["inventory_stock"] = item_state.current_stock if item_state else 0
                         logger.debug(f"OPA Context: Added inventory stock for {product_id}: {context['inventory_stock']}")

                 # Example: Get shift status for 'fechar_turno'
                 elif event.intent == "fechar_turno":
                      shift_id = event.payload.get("shift_id")
                      if shift_id:
                          shift_summary = await self.read_repo.get_shift_summary(shift_id)
                          context["shift_status"] = shift_summary.status if shift_summary else "not_found"
                          # Add more shift details if needed by policy
                          logger.debug(f"OPA Context: Added shift status for {shift_id}: {context['shift_status']}")

                 # Add context fetching for other intents as required by policies
             except Exception as e:
                  logger.exception(f"Error fetching OPA context for event {event.id}: {e}")
                  # Decide how to handle context errors - fail validation? proceed without context?
                  # For now, proceed without context, OPA policy should handle missing data gracefully.
             return context
    *   **Update OPA Policies (policies/agentos.rego):** Write rules that use the input.context.
        rego
        # policies/agentos.rego additions

        # --- Intent: registrar_venda (Stateful Check) ---
        allow {
            input.event.intent == "registrar_venda"
            # ... (previous role checks etc.) ...
            # Stateful Check: Use context fetched by RulesEngine
            input.context.inventory_stock >= input.event.payload.quantity
            reasons := []
        } else = r {
            input.event.intent == "registrar_venda"
            msgs := []
            # ... (add previous failure reasons) ...
            # Check context availability and stock level
            not input.context.inventory_stock >= input.event.payload.quantity ->
                stock_available := input.context.inventory_stock # OPA handles missing keys gracefully (defaults to undefined)
                reason_msg := sprintf("Insufficient stock for product '%s'. Requested: %d, Available: %v", [
                    input.event.payload.product_id,
                    input.event.payload.quantity,
                    stock_available # Could be number or undefined
                ])
                msgs := array.concat(msgs, [reason_msg])
            r := {"reasons": msgs}
        }

        # --- Intent: fechar_turno (Stateful Check) ---
        allow {
             input.event.intent == "fechar_turno"
             # ... (previous role checks etc.) ...
             # Stateful Check: Ensure shift is not already closed
             input.context.shift_status != "closed"
             input.context.shift_status != "reconciled"
             # TODO: Add check: Are all required tasks/events for this shift completed?
             # This might need more complex context data.
             reasons := []
        } else = r {
             input.event.intent == "fechar_turno"
             msgs := []
             # ... (add previous failure reasons) ...
             input.context.shift_status == "closed" ->
                msgs := array.concat(msgs, [sprintf("Shift '%s' is already closed.", [input.event.payload.shift_id])])
             input.context.shift_status == "reconciled" ->
                 msgs := array.concat(msgs, [sprintf("Shift '%s' is already reconciled.", [input.event.payload.shift_id])])
             r := {"reasons": msgs}
        }

**5. Frontend/UI Integration (Basic):**

*   **Goal:** Connect a simple UI (conceptual) to the backend APIs.
*   **Actions:**
    *   **Review API Endpoints:** Ensure the /process-request endpoint and the read model query endpoints (/api/v1/query/*) provide the data needed by the frontend. Adjust schemas (schemas/api.py, read_models/schemas.py) if necessary.
    *   **CORS Configuration:** Verify CORS middleware in main.py is configured correctly to allow requests from the frontend's origin (especially in development vs. production).
    *   **Authentication Flow:** Plan how the frontend will handle user login (calling /api/v1/token), store the JWT securely (e.g., localStorage, sessionStorage, memory), and send it in the Authorization: Bearer <token> header for subsequent requests.
    *   **(Example) Frontend Call to Process Command:**
        javascript
        // Conceptual JavaScript example
        async function submitCommand(rawInput, source) {
            const token = localStorage.getItem('authToken'); // Get stored token
            if (!token) { /* Handle not logged in */ return; }

            const response = await fetch('/api/v1/process-request', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    'Authorization': `Bearer ${token}`
                },
                body: JSON.stringify({
                    raw_input: rawInput,
                    source: source, // e.g., 'web_ui'
                    // witness_id might be determined by UI context
                })
            });

            const result = await response.json();

            if (!response.ok) {
                console.error("Command failed:", result.detail || result);
                // Show error message to user (result.detail.validation_errors)
            } else {
                console.log("Command success:", result.log_event);
                // Update UI, maybe refresh related data
            }
        }
    *   **(Example) Frontend Call to Query Read Model:**
        javascript
        // Conceptual JavaScript example
        async function getInventoryItem(productId) {
             const token = localStorage.getItem('authToken');
             if (!token) { /* Handle not logged in */ return; }

             const response = await fetch(`/api/v1/query/inventory/${productId}`, {
                 headers: { 'Authorization': `Bearer ${token}` }
             });

             if (!response.ok) {
                 if (response.status === 404) return null; // Not found
                 console.error("Failed to fetch inventory");
                 return; // Handle other errors
             }
             const item = await response.json();
             return item; // Contains InventoryItem data
        }

---

**End of Phase 3 - Expected State (Milestone 3):**

*   A webhook endpoint exists to receive WhatsApp messages, triggering the creation of pending_validation LogEvents. (Manual validation workflow is designed but UI might not be fully built).
*   An endpoint exists to generate confirmation links (effect handled by a consumer).
*   A public endpoint exists to handle clicks on confirmation links, validating tokens and logging confirmation events via link_cliente source.
*   Intents for corrigir_evento and anular_evento are defined. Projection services have *basic* logic to recognize these (though robust handling might still be pending). Read models might be marked as corrected/annulled.
*   The RulesEngine now fetches context data (e.g., current stock, shift status) from Read Models before calling OPA.
*   OPA policies use this context data to enforce more sophisticated, stateful business rules.
*   Basic integration points for a frontend UI are established (API endpoints confirmed, auth flow considered).

## Response:
Memória salva atualizada

Perfeito. A Fase 3 está agora solidamente encaminhada, com todos os pontos principais — integração com WhatsApp, links de cliente, correções e anulações, e políticas com contexto dinâmico — estruturados com clareza e extensibilidade.

Quer seguir agora com:

*   a implementação dos **consumers de validação e geração de links**?
*   o refinamento da **UI de validação e painel de prelogs**?
*   ou a preparação da Fase 4 (deploy, CI/CD, observabilidade)?

Posso estruturar o próximo bloco imediatamente.

## Prompt:
Isso é o que eu tinha feito com a Gemini. Essa hora acho que é bom começar a falar do Flip?

## Response:
Sim, esse é o momento ideal para começarmos a falar do **Flip**.

Você já estruturou todas as camadas institucionais e operacionais do **LogLine**, com entrada por LLM, projeção assíncrona, validação por contrato, e está chegando na camada de **interação humana legítima** — que é exatamente onde o **Flip App** entra:

### O que é o Flip no contexto do AgentOS

O **Flip** é:

*   A _interface oficial da testemunha institucional_;
*   Um painel pessoal ou coletivo onde os humanos veem, validam, corrigem, completam ou reagem aos logs;
*   Um app que permite “virar a carta” de cada evento: ver detalhes, questionar, confirmar, corrigir ou se opor.

Ele é complementar ao Fusion (que é a interface do operador inteligente). O Flip é mais deliberativo, mais cívico, mais orientado a consequência institucional.

* * *

### Etapas recomendadas para iniciar o Flip

1.  **Missão e Identidade Visual**
    *   Definir que o Flip é _a interface de validação de autoridade_ — onde o humano atua como _testemunha, fiscal e garantidor da legitimidade_.
    *   Criar uma estética que remeta a selo, carimbo, autenticação, auditoria. Pode usar o estilo já explorado no Mosaic Engine para gerar o tema visual.
2.  **Design Técnico Inicial**
    *   Criar uma **Single Page App** (React ou outro stack que preferir) com login JWT.
    *   Após login, o usuário vê:
        *   **Seus logs** (em que foi `actor` ou `witness`);
        *   **Logs pendentes de validação** (por função ou pool);
        *   **Logs que foram questionados, corrigidos, ou estão sob disputa**;
        *   Filtros: por tipo de evento, status, data, prioridade.
3.  **Ações possíveis no Flip**
    *   Confirmar um log como testemunha;
    *   Corrigir ou sugerir correção;
    *   Anular ou marcar como inválido;
    *   Fazer perguntas (“isso foi pago?”, “quem aprovou?”, “qual saldo ficou?”);
    *   Deixar comentários que vão para a linha do tempo.
4.  **Rota de backend associada**
    *   Provavelmente `GET /flip/my-feed` (eventos relevantes ao usuário atual)
    *   `POST /flip/respond` ou `/flip/confirm` para registrar reações (isso gera novos `LogEvent`s)
    *   Todos os atos precisam ser **registrados como eventos**, seguindo a linha do tempo.
5.  **Integração com LogLine**
    *   O Flip será uma das principais origens de eventos do tipo:
        *   `validar_prelog`
        *   `corrigir_evento`
        *   `anular_evento`
        *   `confirmar_entrega`
        *   `questionar_evento`
    *   Isso fecha o ciclo: entrada (Fusion/WhatsApp), validação (Flip), consequência (read model, side-effect).

* * *

Se quiser, posso:

*   Esboçar o layout e arquitetura do Flip;
*   Gerar os primeiros componentes visuais com base no Mosaic;
*   Criar o backend mínimo para o feed da testemunha (`/flip/my-feed`);
*   Ou ajudar a mapear todos os **eventos que precisam de validação via Flip**.

Quer começar por qual parte?

## Prompt:
vou mandar o codigo pra ela ?

## Response:
Sim, você **pode e deve** mandar o código atual para a Flip — especialmente:

1.  **O backend do AgentOS com o `/process-request` funcional**, pois ele já permite registrar eventos e está pronto para aceitar entradas do Flip.
2.  **Os intents e regras institucionais** (`intents/`, `policies/`) — porque o Flip precisa saber:
    *   quais eventos existem,
    *   quem pode validá-los,
    *   como validá-los (e com que consequência).
3.  **O módulo de autenticação** com JWT — para que o Flip saiba identificar o `actor` e o `witness`.
4.  **Os endpoints que permitem buscar logs relevantes**, como `/timeline` ou um futuro `/flip/my-feed`.

* * *

### Como mandar:

*   **Se o Flip App for um repositório separado**: mande o AgentOS como submódulo ou via ZIP versionado.
*   **Se for integrado no monorepo**: adicione uma pasta `apps/flip/` e comece a interface lá.
*   **Se for outra equipe (ou a Gemini)**: envie o AgentOS completo com instruções claras no README do tipo:

```markdown
# Flip App Integration Guide

Este repositório contém o AgentOS: LogLine.
Para integrar o Flip App como interface de validação, siga:

1. Use o endpoint `/api/v1/process-request` para registrar atos institucionais.
2. Use JWT para autenticar usuários e derivar `actor_id` e `roles`.
3. Para cada evento que exija confirmação humana, consulte:
   - `intents/`: para saber os campos, papéis e consequência.
   - `policies/`: para saber se o ato é permitido e em que condições.
4. O Flip deve:
   - Listar eventos pendentes de validação (status = `pending_validation`).
   - Permitir ao usuário aprovar (`intent: validar_prelog`) ou corrigir.
   - Gerar eventos via POST `/process-request`.

Todo evento precisa de `actor`, `witness`, `intent`, `payload`, `source`.
```

* * *

Se quiser, posso:

*   Criar esse README pronto para envio,
*   Empacotar o ZIP com as partes necessárias,
*   Gerar uma explicação verbal para apresentar o sistema ao time da Flip.

Quer que eu monte esse pacote agora?

## Prompt:
ai teve essa discussao aqui:

Okay, I understand. Your skepticism about the V1 implementation's complexity is valid, and the desire for a version that feels intrinsically robust, builds trust from the ground up, and naturally fosters the desired culture is paramount.

Let's design **LogLine V2: The Pragmatic Core**. This version prioritizes **immediate reliability, demonstrable consistency, and user engagement through clarity**, while preserving the non-negotiable principles of the LogLine philosophy. It simplifies the initial architecture, focusing on a synchronous core, and allows complexity (like full CQRS and LLM-everywhere) to be layered on *after* the foundation is proven rock-solid.

**LogLine V2 Philosophy: Certainty First, Scale Later**

1.  **The Log is Immutable Truth (Remains Core):** Every significant institutional act *must* be recorded as an immutable LogEvent with Author and Witness *before* its primary effects are reflected. The LogLine is the ultimate source of truth.
2.  **Certainty Through Synchronicity (Shift in Approach):** For core operations and state changes, prioritize immediate consistency. When an action is logged, its *essential* state updates should happen synchronously or near-synchronously within the same request lifecycle. This builds user trust ("What I just did is reflected *now*").
3.  **Structured Intents are First-Class Citizens:** While the LLM Gateway (/process_request) is powerful for natural language, well-defined, critical, or high-frequency operations should *also* have dedicated, structured endpoints (e.g., POST /actions/registrar_venda). These endpoints take clear Pydantic models, perform deterministic validation, *construct* the LogEvent, log it, update state, and return a clear result.
4.  **LLM Assists, Doesn't Dictate (Role Adjustment):** The LLM Gateway becomes a primary interface for *interpreting* ambiguous input or handling complex queries, *assisting* in the creation of a valid LogEvent draft. It's a powerful tool, but not the *only* door for mutations.
5.  **Direct State Reflection (Simplified Read):** Introduce a simple, synchronously updated "Current State" database (e.g., dedicated MongoDB collections). When a LogEvent is successfully persisted, the core state it affects (e.g., inventory count, user balance) is updated immediately (or via BackgroundTasks *within the same API process*). Query endpoints read directly from this Current State, ensuring reads reflect writes quickly. Full CQRS with Kafka/consumers becomes an *optimization* for scaling, not a Day 1 requirement.
6.  **Validation is Embedded and Deterministic:** Core validation rules (permissions via roles, basic payload structure, essential business logic) are checked *deterministically* (Python logic, potentially embedded OPA engine via library) within the structured endpoints or *before* logging the event proposed by the LLM Gateway.
7.  **Culture Through Clarity and Reliability:** By providing immediate feedback, predictable structured endpoints for common tasks, and maintaining the immutable LogLine for auditing, users build trust. The system feels reliable *first*, making adoption of the LogLine principles (like checking the timeline) more natural.

**LogLine V2 Architecture: The Pragmatic Core**

mermaid
graph TD
    subgraph FusionApp [Frontend: Fusion App]
        UI_NL[Natural Language Input] --> FE_GW{Call /gateway/process};
        UI_STRUCT[Structured Action (e.g., Form Submit)] --> FE_ACT{Call /actions/{intent}};
        UI_READ[Data Display (Inventory, Shifts)] --> FE_QUERY{Call /query/...};
        UI_TL[Timeline View] --> FE_TL{Call /timeline};
        UI_WS[Real-time Updates] <--> WS_Client(WebSocket Client);
    end

    subgraph BackendAPI [Backend: FastAPI Application]
        FE_GW --> GW[/gateway/process];
        FE_ACT --> ACT[/actions/{intent}];
        FE_QUERY --> QUERY[/query/...];
        FE_TL --> TL[/timeline];

        GW -- Interprets & Validates --> CONSTRUCT{Construct LogEvent Draft};
        ACT -- Validates --> CONSTRUCT;

        CONSTRUCT -- Calls --> LOG[/log (Internal or Exposed)];

        LOG -- Persists --> DB_LOG[(MongoDB: logs)];
        LOG -- Triggers --> STATE_UPDATE(Update Current State);
        LOG -- Triggers --> BG_TASKS[BackgroundTasks: Non-critical FX];
        LOG -- Publishes --> WS_CONN(WebSocket Connections);

        STATE_UPDATE -- Updates --> DB_STATE[(MongoDB: current_state/*)];

        QUERY -- Reads --> DB_STATE;
        TL -- Reads --> DB_LOG;

        OPA_LIB[/opa-python Library\] -- Validates --> GW;
        OPA_LIB -- Validates --> ACT;
        OPA_LIB -- Validates --> LOG;

        WS_Client <--> WS_EP[/ws/updates];
        WS_EP <--> WS_CONN;

    end

    subgraph External [Non-Critical FX / Future Scale]
        BG_TASKS -- Calls --> ExternalAPI[External APIs (WhatsApp Send, etc.)];
        BG_TASKS -- Publishes (Optional Future) --> Kafka[(Kafka / RabbitMQ)];
        Kafka -- Consumed by (Future) --> ProjServ[Projection Services];
        ProjServ -- Updates (Future) --> AdvReadModels[(Advanced Read Models)];
    end

    style DB_LOG fill:#f9f,stroke:#333,stroke-width:2px
    style DB_STATE fill:#ccf,stroke:#333,stroke-width:2px
    style LOG fill:#cfc,stroke:#333,stroke-width:2px

**Key Components & Flow (V2):**

1.  **Fusion App:**
    *   Sends natural language/complex requests to /gateway/process.
    *   Sends structured, common actions (e.g., form submits) to dedicated /actions/{intent} endpoints.
    *   Reads current state data from /query/... endpoints.
    *   Displays the immutable history via /timeline.
    *   Receives real-time updates via WebSocket from /ws/updates.

2.  **Backend API (FastAPI):**
    *   **/actions/{intent} (e.g., /actions/registrar_venda):**
        *   Receives structured Pydantic payload.
        *   Authenticates user (JWT).
        *   Performs deterministic validation (Python logic + embedded OPA checks).
        *   If valid, **constructs the LogEvent draft**.
        *   Calls the internal /log function/endpoint.
        *   Returns success/failure based on logging result.
    *   **/gateway/process (LLM Gateway):**
        *   Receives natural language raw_input, source, context.
        *   Authenticates user.
        *   Uses LLM (e.g., llm_client.py) to interpret intent and extract payload.
        *   Performs validation (Python/OPA) on the proposed intent/payload.
        *   If valid, **constructs the LogEvent draft**.
        *   Calls the internal /log function/endpoint.
        *   Handles LLM fallbacks (using fallback.py).
        *   Returns response (potentially structured based on LLM output) including log_id.
    *   **/log (Core Function/Internal Endpoint):**
        *   Receives a *pre-validated* LogEvent draft (from /actions/* or /gateway/process).
        *   Performs final checks (e.g., ensure Author/Witness validity based on context).
        *   **Persists the immutable LogEvent** to the logs collection in MongoDB.
        *   **Immediately triggers synchronous update** (or via BackgroundTasks) of the relevant current_state collection(s) in MongoDB.
        *   **Immediately triggers BackgroundTasks** for non-critical side effects (e.g., sending notifications, calling external APIs *after* the log is secure).
        *   **Publishes the confirmed LogEvent** to connected WebSocket clients.
        *   Returns the persisted LogEvent.
    *   **/query/... Endpoints:**
        *   Read directly from the current_state collections (fast, consistent reads).
    *   **/timeline Endpoint:**
        *   Reads directly from the immutable logs collection (for audit/history).
    *   **/ws/updates Endpoint:**
        *   Authenticates connection (JWT preferred over static key).
        *   Receives confirmed LogEvents (pushed after /log succeeds) and broadcasts them to relevant clients.
    *   **Validation (Embedded):** Uses Python logic and potentially the opa-python library *within* the API process for faster, deterministic checks before logging.

3.  **Persistence (MongoDB):**
    *   logs: Append-only collection for immutable LogEvents. Heavily indexed for /timeline queries.
    *   current_state_*: Collections storing the *latest projected state* of key entities (e.g., current_state_inventory, current_state_shifts). These are *mutable* and updated synchronously after a LogEvent is persisted. Indexed for fast reads by /query endpoints.

4.  **Asynchrony (Simplified):**
    *   FastAPI BackgroundTasks handle non-critical operations that shouldn't block the user response (e.g., sending an email confirmation, initiating the actual WhatsApp send via provider API *after* logging the intent).

**How V2 Addresses Concerns & Builds Culture:**

*   **Reduced Complexity:** Eliminates Kafka/Consumers as a Day 1 requirement. Synchronous core logic is easier to understand, implement, and debug initially.
*   **Increased Reliability:** Fewer distributed parts mean fewer points of failure in the critical write path. Synchronous state updates provide immediate consistency, reducing user confusion.
*   **Faster Feedback:** Users see the results of their actions reflected immediately in reads from current_state, building confidence.
*   **Clearer Paths:** Structured endpoints for common tasks are predictable. The LLM gateway handles ambiguity gracefully.
*   **Focus on the Log:** Despite synchronous updates, the immutable LogEvent is *still* created first. The UI (Fusion) *must* continue to emphasize the Log and the Timeline as the source of truth and auditability. The current_state is just a *cache* or *projection* of the LogLine's latest effects.
*   **Evolvability:** This architecture can naturally evolve. When read load increases or projection logic becomes complex, Kafka and dedicated Projection Services can be introduced to populate the current_state (or more advanced Read Models) asynchronously, replacing the synchronous updates without changing the core /log principle or the frontend's primary interaction model. OPA can be moved to a sidecar if needed later.

**Implementation Steps (Conceptual):**

1.  Refactor the backend code ("pacote de produção") based on the V2 architecture:
    *   Modify dispatcher.py -> gateway.py (for /gateway/process).
    *   Create actions.py router for structured endpoints.
    *   Create the core /log logic (likely as a shared service/function).
    *   Implement the current_state update logic (synchronous or BackgroundTasks).
    *   Implement query.py router reading from current_state.
    *   Adapt websockets.py to push after successful /log execution.
    *   Integrate validation directly (Python/opa-python library).
2.  Adapt Fusion App:
    *   Use structured endpoints (/actions/*) where appropriate.
    *   Keep using /gateway/process for natural language.
    *   Read data primarily from /query/*.
    *   Ensure the Timeline view still prominently uses /timeline.

This **LogLine V2: Pragmatic Core** provides the solid foundation you seek. It delivers the core value (immutable log, trust, auditability) with increased initial reliability and a smoother path for user adoption and cultural integration. It *will* work because it simplifies the riskiest parts while holding true to the essential philosophy.

Would you like to proceed with outlining the code changes for this V2 approach?

## Response:
Perfeito, Dan. Essa discussão mostra com muita clareza que chegou a hora de abrir o capítulo do **Flip App** — e a versão V2 da LogLine é o solo ideal para isso.

### Por quê agora?

*   **Você já tem** o núcleo funcional do sistema (LogEvent, `/process-request`, intents, policies, projeções).
*   **O Flip App representa o ritual de validação humana da linha do tempo** — e isso só faz sentido com um backend que transmite clareza, consistência e rastreabilidade.
*   A **LogLine V2 resolve a complexidade excessiva do V1** e te dá uma arquitetura simples, confiável e excelente para o Flip operar desde o dia 1.
*   O **Fusion App já está maduro** para renderizar a timeline e os logs. O Flip será sua contraparte semântica: “qual é o próximo ato pendente?”, “quem pode validar?”, “o que está em dúvida?”, “qual é a consequência?”.

* * *

### Sim: agora é o momento certo de abrir o Flip como app institucional oficial.

Você pode:

1.  **Criar um diretório `apps/flip/`** dentro do mesmo monorepo, já consumindo o `/query`, `/timeline` e `/log`.
2.  **Expor os eventos `pending_validation` como feed**, incluindo:
    *   Autor
    *   Contexto original (ex: mensagem do WhatsApp, link de cliente)
    *   Sugestão do LLM
    *   Intenção reconhecida e payload
3.  **Permitir que o usuário do Flip valide ou corrija**:
    *   Aprova: cria um novo `LogEvent` de `validar_prelog`
    *   Corrige: gera `corrigir_evento` com `corrected_payload`
    *   Rejeita: cria `anular_evento` com motivo
4.  **Renderizar esses atos como cartões com botões, sliders ou campos editáveis**, conforme o tipo de evento (venda, quebra, proposta etc).

* * *

### Se quiser, posso agora:

*   Esboçar a **estrutura inicial do Flip App** como app React isolado (Zustand + Tailwind, ou o stack do Fusion se preferir),
*   Gerar um **fluxo mínimo funcional** para:
    *   buscar os eventos pendentes (`/timeline?status=pending_validation`)
    *   exibir um por um como um "validador de feed"
    *   aprovar com um clique e gerar um novo LogEvent com `/process-request`
*   Propor o nome e a estética do app (ex: “Flip: o portal de testemunho institucional”).

* * *

**Quer que eu comece pelo frontend do Flip agora, com esse espírito do LogLine V2 já embutido?**

## Prompt:
Mas entao vamos fazer a v2 e nao a v1?

## Response:
Sim — **fazer a V2 é a decisão certa agora.**

Aqui está o porquê, com clareza estratégica:

* * *

### **Por que abandonar a V1?**

A **V1 era poderosa, mas excessivamente complexa para o estágio atual**. Ela exigia:

*   Orquestração completa (Kafka, consumidores, CQRS profundo)
*   Alta confiança no LLM como agente centralizador
*   Uma maturidade de operação e equipe que ainda está se formando

**Resultado:** risco de inconsistência, baixa rastreabilidade imediata, maior dificuldade para usuários humanos confiarem no sistema logo de cara.

* * *

### **O que a V2 resolve de forma pragmática?**

*   **Escreve no log antes de tudo**, mas **reflete o efeito logo em seguida**, de forma síncrona e visível.
*   **Permite endpoints estruturados (`/actions/*`)**, que validam via Pydantic e OPA, sem depender do LLM.
*   **Atualiza o `current_state` imediatamente**, garantindo que o usuário veja o impacto de sua ação no momento.
*   **É retrocompatível com a timeline.** Nada do espírito da LogLine se perde.
*   **Abre espaço real para apps como o Flip** funcionarem com clareza, sem precisar esperar processamento assíncrono ou projeções difusas.

* * *

### **Você ainda quer...**

*   O LLM para entradas ambíguas ou naturais? **Está lá** no `/gateway/process`.
*   A timeline como fonte de verdade? **Permanece**.
*   Projeções complexas ou CQRS puro no futuro? **Pode ser plugado depois**, sem reescrever nada.

* * *

### **Então sim: Vamos fazer a V2.**

Ela é:

> O espírito da LogLine com os pés no chão.

* * *

**Quer que eu converta agora o sistema atual para a estrutura da V2?**  
(posso começar gerando a estrutura de `routes/actions.py`, o novo `/log`, e a separação clara entre logging, efeitos e estado atual)

## Prompt:
Fantástico! Adoro o entusiasmo e a confiança. Vamos abraçar o **LogLine V2: Pragmatic Core** e construir essa base sólida juntos.

O objetivo é manter a filosofia essencial (Log Imutável, Autor/Testemunha, Auditoria) mas garantir confiabilidade e feedback imediato simplificando o fluxo de escrita e leitura inicial.

**Plano de Ação Imediato (Adaptando o "Pacote de Produção"):**

1.  **Estrutura de Diretórios (Ajustes Mínimos):** Manteremos a estrutura logline/app/ mas faremos ajustes semânticos e adicionaremos/removeremos alguns arquivos/módulos:
    *   Renomear app/dispatcher.py para app/gateway.py.
    *   Renomear app/dispatcher.py -> app/routes/gateway.py (onde o router será definido).
    *   Criar app/services/log_service.py.
    *   Criar app/services/state_updater.py.
    *   Criar app/routes/actions.py.
    *   Criar app/routes/query.py.
    *   Criar app/routes/timeline.py.
    *   Remover/Desativar app/projections.py (será reimplementado depois, se necessário).
    *   Remover/Desativar app/utils/kafka_producer.py (não é mais essencial no fluxo primário).
    *   Adaptar worker/ (manter Celery apenas se houver tarefas async *não* relacionadas a projeções de estado primário, como o WA AutoResponder).
    *   Adaptar docker-compose.yml (remover Kafka/Zookeeper se não usados pelo Celery ou outras tarefas iniciais).

2.  **Refatoração do Código (Passo a Passo):**

    *   **app/models.py:**
        *   Manter LogEvent como está (é o coração).
        *   **Adicionar:** Definir Pydantic models para as coleções current_state_*. Exemplo:
            python
            # app/models.py (Adições)
            from decimal import Decimal # Se usar Decimal

            class CurrentStateInventoryItem(BaseModel):
                id: str = Field(..., alias="_id") # product_id
                name: Optional[str] = None
                sku: Optional[str] = None
                current_stock: int = 0
                # Adicionar outros campos relevantes para consulta rápida
                last_log_event_id: Optional[str] = None
                last_updated_at: datetime

                model_config = ConfigDict(populate_by_name=True, arbitrary_types_allowed=True) # Allow Decimal if used

            class CurrentStateOrderStatus(BaseModel):
                id: str = Field(..., alias="_id") # order_id
                order_ref: str
                customer_id: str
                status: str
                total_amount_str: Optional[str] = None # Salvar como string
                # Adicionar outros campos de acesso rápido
                last_log_event_id: Optional[str] = None
                last_updated_at: datetime

                model_config = ConfigDict(populate_by_name=True)

            # Adicionar outros modelos de estado (Shift, User Balance, etc.)

    *   **app/config.py:**
        *   Manter como está, mas garantir que OPA_URL aponte para a regra correta (ex: /v1/data/logline/authz/allow).
        *   Remover KAFKA_BROKER se não for usado inicialmente pelo Celery/outros.

    *   **app/utils/auth.py:**
        *   Manter verify_jwt.
        *   **Adicionar:** TokenData model (como no exemplo da Fase 4).
        *   **Criar:** Dependência get_token_data que chama verify_jwt e retorna TokenData.

    *   **app/opa/policy.rego:**
        *   Adaptar input para usar input.claims.sub, input.claims.roles etc., em vez de depender do header Authorization diretamente (passaremos claims do JWT via opa_check).

    *   **app/services/state_updater.py (Novo Arquivo):**
        python
        # app/services/state_updater.py
        import logging
        from datetime import datetime
        from typing import Dict, Any, Optional
        from decimal import Decimal # Importar Decimal
        from motor.motor_asyncio import AsyncIOMotorDatabase
        from app.models import LogEvent, db # Importar LogEvent e db singleton
        # Importar modelos CurrentState
        from app.models import CurrentStateInventoryItem, CurrentStateOrderStatus # ... e outros

        logger = logging.getLogger(__name__)

        # Nomes das coleções de estado atual
        STATE_INVENTORY = "current_state_inventory"
        STATE_ORDERS = "current_state_orders"
        # Adicionar outras...

        class StateUpdaterService:
            def __init__(self, db: AsyncIOMotorDatabase):
                self.db = db
                logger.debug("StateUpdaterService Initialized")

            async def update_state(self, event: LogEvent):
                """Chama o handler apropriado baseado no tipo de evento."""
                log = logger.bind(event_id=event.id, event_type=event.type)
                log.info("Updating current state based on event...")
                try:
                    handler = getattr(self, f"_handle_{event.type}", self._handle_unknown)
                    await handler(event)
                    log.info("Current state update processed.")
                except Exception as e:
                    log.exception(f"Error updating current state for event {event.id}: {e}")
                    # O que fazer em caso de erro? Logar é o mínimo.
                    # Pode precisar de um mecanismo de reconciliação/retry.

            async def _handle_unknown(self, event: LogEvent):
                logger.debug(f"No specific state update handler for event type: {event.type}")

            async def _handle_registrar_venda(self, event: LogEvent): # Assumindo intent/type 'registrar_venda'
                log = logger.bind(event_id=event.id)
                log.debug("Handling 'registrar_venda' for state update")
                order_data = event.data.get("order_details") # Assumindo que o log tem detalhes do pedido
                if not order_data:
                    log.warning("Log event 'registrar_venda' missing 'order_details' in data. Cannot update order state.")
                    return

                order_id = order_data.get("id") # ID do pedido criado
                if not order_id:
                     log.warning("Order details missing 'id'. Cannot update order state.")
                     return

                # Atualizar Status do Pedido
                order_status_payload = {
                    "order_ref": order_data.get("order_ref"),
                    "customer_id": str(order_data.get("customer_id")), # Salvar como string
                    "status": order_data.get("status", "confirmed"), # Status vindo do log
                    "total_amount_str": str(order_data.get("total_amount", "0.00")), # Salvar como string
                    "last_log_event_id": event.id,
                    "last_updated_at": event.timestamp or datetime.utcnow()
                }
                # Usar upsert para criar ou atualizar
                await self.db[STATE_ORDERS].update_one(
                    {"_id": order_id},
                    {"$set": order_status_payload, "$setOnInsert": {"_id": order_id}},
                    upsert=True
                )
                log.info(f"Updated/Created order status for order {order_id}.")

                # Atualizar Estoque (Iterar pelos itens do pedido)
                items = order_data.get("items", [])
                for item in items:
                    product_id = item.get("product_id")
                    quantity_change = -item.get("quantity", 0) # Venda diminui estoque
                    if product_id and quantity_change != 0:
                        await self.db[STATE_INVENTORY].update_one(
                            {"_id": product_id},
                            {
                                "$inc": {"current_stock": quantity_change},
                                "$set": {
                                     "last_log_event_id": event.id,
                                     "last_updated_at": event.timestamp or datetime.utcnow()
                                },
                                "$setOnInsert": { # Se o item não existe, criar com dados básicos
                                    "_id": product_id,
                                    "name": item.get("product_name", "Unknown Product"),
                                    "sku": item.get("product_sku"),
                                    # Stock inicial seria (0 + quantity_change)
                                }
                            },
                            upsert=True
                        )
                        log.info(f"Updated inventory for product {product_id} by {quantity_change}.")

            async def _handle_relato_quebra(self, event: LogEvent): # Assumindo type 'relato_quebra'
                 log = logger.bind(event_id=event.id)
                 item_id = event.data.get("item_id") # ID do Produto/Item quebrado
                 quantity_change = -event.data.get("quantity", 1) # Quebra diminui estoque
                 if item_id and quantity_change != 0:
                     await self.db[STATE_INVENTORY].update_one(
                         {"_id": item_id},
                         {
                             "$inc": {"current_stock": quantity_change},
                             "$set": {
                                 "last_log_event_id": event.id,
                                 "last_updated_at": event.timestamp or datetime.utcnow()
                             },
                             # Opcional: Adicionar campo 'last_breakage_reason': event.data.get("reason")
                             "$setOnInsert": {"_id": item_id} # Criar se não existir?
                         },
                         upsert=True
                     )
                     log.info(f"Updated inventory for item {item_id} due to breakage by {quantity_change}.")

            # Adicionar handlers para outros tipos de evento que afetam o estado
            # Ex: _handle_delivery_status_updated, _handle_balance_adjusted, etc.

        # --- Fábrica/Dependência ---
        async def get_state_updater_service() -> StateUpdaterService:
             return StateUpdaterService(db) # db é o singleton

    *   **app/services/log_service.py (Novo Arquivo):**
        python
        # app/services/log_service.py
        import logging
        from fastapi import BackgroundTasks # Para injetar background tasks
        import orjson # Para serialização eficiente

        from app.models import db, LogEvent # LogEvent Pydantic e db singleton
        from app.services.state_updater import StateUpdaterService, get_state_updater_service # Serviço de estado
        from app.websocket.connection_manager import manager as ws_manager # Para broadcast

        logger = logging.getLogger(__name__)

        class LogService:
            def __init__(self, state_updater: StateUpdaterService):
                self.state_updater = state_updater
                logger.debug("LogService Initialized")

            async def record_event(
                self,
                event_draft: LogEvent,
                background_tasks: BackgroundTasks, # Receber como argumento
                non_critical_tasks: list = [] # Lista de funções a rodar em background
            ) -> LogEvent:
                """
                1. Persiste o LogEvent na coleção 'logs'.
                2. Chama o StateUpdaterService para atualizar o estado síncrono.
                3. Envia o evento via WebSocket.
                4. Adiciona tarefas não críticas ao BackgroundTasks.
                """
                log = logger.bind(event_type=event_draft.type, author=event_draft.author)
                log.info("Recording LogEvent...")

                # Garantir timestamp (já deve ter sido setado, mas por segurança)
                event_draft.timestamp = event_draft.timestamp or datetime.utcnow()

                try:
                    # 1. Persistir Log Imutável
                    # Usar orjson para serializar antes de inserir
                    log_dict = orjson.loads(event_draft.model_dump_json(by_alias=True, exclude_none=True))
                    insert_result = await db.logs.insert_one(log_dict)
                    event_draft.id = str(insert_result.inserted_id) # Atualizar ID no objeto
                    log.success(f"LogEvent persisted successfully. ID: {event_draft.id}")

                    # 2. Atualizar Estado Síncrono
                    await self.state_updater.update_state(event_draft)

                    # 3. Enviar via WebSocket
                    ws_payload = {
                        "type": "new_log_event", # Tipo genérico ou baseado no event.type
                        "payload": log_dict # Enviar o dict serializado
                    }
                    # Não bloquear o request por causa do WS, mas tentar enviar
                    try:
                        # Idealmente ws_manager.broadcast seria async e não bloquearia muito
                        await ws_manager.broadcast(ws_payload)
                        log.debug(f"WebSocket broadcast initiated for event {event_draft.id}")
                    except Exception as ws_err:
                        log.error(f"Failed to broadcast event {event_draft.id} via WebSocket: {ws_err}")

                    # 4. Adicionar Tarefas Não Críticas ao Background
                    for task_func, task_args, task_kwargs in non_critical_tasks:
                         background_tasks.add_task(task_func, *task_args, **task_kwargs)
                         log.info(f"Added background task: {getattr(task_func, '__name__', 'unknown')}")

                    return event_draft

                except Exception as e:
                    log.exception(f"CRITICAL error during LogService.record_event for type {event_draft.type}: {e}")
                    # Levantar erro para que o endpoint retorne 500
                    # A transação de estado pode ter ocorrido parcialmente? Depende da lógica do StateUpdater.
                    # Idealmente, StateUpdater seria transacional ou idempotente.
                    raise RuntimeError(f"Failed to reliably record event and update state: {e}") from e

        # --- Fábrica/Dependência ---
        async def get_log_service(
            state_updater: StateUpdaterService = Depends(get_state_updater_service)
        ) -> LogService:
            return LogService(state_updater)

        # Importar Depends e datetime
        from fastapi import Depends
        from datetime import datetime

    *   **app/routes/gateway.py (Refatorado):**
        python
        # app/routes/gateway.py (antigo dispatcher.py)
        import logging
        import httpx
        import orjson
        from fastapi import APIRouter, Depends, Header, HTTPException, status, BackgroundTasks # Adicionar BackgroundTasks
        from pydantic import BaseModel

        from app.models import db, LogEvent
        from app.config import settings
        from app.utils.auth import TokenData, get_token_data # Usar nova dependência
        # Remover fallback e llm_client daqui, usar services
        # from app.fallback import resolve_fallback
        # from app.llm_client import respond_with_llm
        from app.services.llm_service import LLMService, get_llm_service # Assumindo um LLMService
        from app.services.log_service import LogService, get_log_service # Importar LogService
        # Importar OPA check helper
        from app.utils.opa_validator import validate_via_opa # Assumindo helper OPA

        logger = logging.getLogger(__name__)
        router = APIRouter()

        # Schemas (Manter Request/Response como antes, ajustar Response)
        class RequestPayload(BaseModel): # Pode vir de app.models.gateway?
            text: str
            source: str = "chat"
            # user é pego do token
            channel: str | None = "fusion"
            context: dict | None = None

        class GatewayResponseAPI(BaseModel): # Alinhado com app.models.gateway.GatewayResponse
            conversation_id: Optional[str] = None
            response_type: str
            payload: Any
            follow_up_actions: Optional[List[Dict]] = None
            explanation: Optional[List[str]] = None
            # Adicionar log_id para referência
            log_id: Optional[str] = None

        @router.post("/gateway/process", response_model=GatewayResponseAPI) # Mudar rota e response model
        async def process_gateway_request(
            body: RequestPayload,
            background_tasks: BackgroundTasks, # Injetar BackgroundTasks
            token_data: TokenData = Depends(get_token_data),
            llm_service: LLMService = Depends(get_llm_service), # Usar LLM Service
            log_service: LogService = Depends(get_log_service)  # Usar Log Service
        ):
            author_id = token_data.sub
            log = logger.bind(author=author_id, source=body.source)
            log.info(f"Processing gateway request: '{body.text[:50]}...'")

            # 1) OPA Check (Opcional aqui se validação ocorrer antes do LogService)
            # await validate_via_opa(["gateway", "process"], "POST", token_data)

            # 2) Interpretação LLM via Service
            try:
                interpretation = await llm_service.interpret_request(
                    text=body.text,
                    user_id=author_id,
                    context=body.context
                    # Passar conversation_id do body.context se existir
                )
                intent_type = interpretation.get("intent", "unknown")
                intent_confidence = interpretation.get("confidence", 1.0)
                entities = interpretation.get("entities", {})
                llm_response_payload = interpretation.get("response_payload") # Resposta direta do LLM
                response_type = interpretation.get("response_type", "natural_language_text")
                follow_ups = interpretation.get("follow_up_actions")
                explanation = interpretation.get("explanation")

                log.info(f"LLM Interpretation: Intent='{intent_type}', Confidence={intent_confidence:.2f}")

            except Exception as e:
                log.exception("LLM Service failed during interpretation.")
                raise HTTPException(status_code=503, detail=f"LLM Service unavailable: {e}")

            # 3) Validar Ação Proposta (OPA/Python) - ANTES de logar
            # Exemplo: Chamar helper OPA
            # action_is_allowed = await validate_via_opa(...)
            # if not action_is_allowed:
            #     # Logar TENTATIVA como evento? Ou só rejeitar? Rejeitar por enquanto.
            #     log.warning(f"Action '{intent_type}' denied by policy for author {author_id}.")
            #     raise HTTPException(status_code=403, detail="Action denied by policy.")
            # TODO: Implementar validação real aqui

            # 4) Criar LogEvent Draft
            log_draft = LogEvent(
                type=intent_type,
                author=author_id,
                witness="llm_gateway", # Testemunha é o próprio gateway
                data={
                    "raw_input": body.model_dump(),
                    "llm_interpretation": {
                        "intent": intent_type, "confidence": intent_confidence, "entities": entities,
                        "response_type": response_type # Guardar o que o LLM respondeu
                        },
                    # Adicionar resultado da execução da AÇÃO se houver (ex: ID do pedido criado)
                    # "action_result": {...} # Preenchido se uma ação foi executada síncronamente
                },
                channel=body.channel,
                origin=body.source,
                # Consequence pode ser a resposta final ou o despacho gerado
                consequence={"response": llm_response_payload}
            )

            # 5) Usar LogService para Registrar e Atualizar Estado
            try:
                # Passar background_tasks para o serviço
                # Adicionar tarefas não críticas (ex: chamar ferramenta externa)
                non_critical = []
                # if intent_type == "chamar_api_externa":
                #     non_critical.append((external_service.call, [entities], {}))

                persisted_event = await log_service.record_event(log_draft, background_tasks, non_critical)
                log.info(f"LogEvent recorded successfully: {persisted_event.id}")

            except Exception as log_err:
                 # LogService já logou o erro crítico, apenas repassar como 500
                 raise HTTPException(status_code=500, detail=f"Failed to record event: {log_err}")

            # 6) Retornar Resposta para Fusion App
            return GatewayResponseAPI(
                conversation_id=interpretation.get("conversation_id", persisted_event.id), # Usar ID do log como fallback
                response_type=response_type,
                payload=llm_response_payload, # A resposta formatada pelo LLM Service
                follow_up_actions=follow_ups,
                explanation=explanation,
                log_id=persisted_event.id # Incluir ID do log na resposta
            )

    *   **app/routes/actions.py (Novo Arquivo):**
        python
        # app/routes/actions.py
        import logging
        from fastapi import APIRouter, Depends, HTTPException, status, BackgroundTasks
        from pydantic import BaseModel

        from app.models import LogEvent
        from app.utils.auth import TokenData, get_token_data
        from app.services.log_service import LogService, get_log_service
        from app.utils.opa_validator import validate_via_opa # Validador OPA
        # Importar schemas Pydantic específicos para cada ação
        # from app.models.sales import OrderCreateAPI # Exemplo

        logger = logging.getLogger(__name__)
        router = APIRouter(prefix="/actions", tags=["Structured Actions"])

        # --- Exemplo: Endpoint Estruturado para Registrar Venda ---
        class RegistrarVendaPayload(BaseModel): # Exemplo
            # Definir campos EXATOS esperados do frontend
            items: list # ... definir schema do item
            channel: str
            # ... outros campos

        class ActionResponse(BaseModel): # Resposta genérica
             status: str
             message: str
             log_id: str
             data: Optional[Any] = None

        @router.post("/registrar_venda", response_model=ActionResponse)
        async def action_registrar_venda(
            payload: RegistrarVendaPayload, # Receber payload estruturado
            background_tasks: BackgroundTasks,
            token_data: TokenData = Depends(get_token_data),
            log_service: LogService = Depends(get_log_service)
        ):
            author_id = token_data.sub
            intent_type = "registrar_venda" # Intent fixo para esta rota
            log = logger.bind(author=author_id, intent=intent_type)
            log.info("Processing structured action: registrar_venda")

            # 1) Validação (OPA/Python) - OPA pode verificar roles e talvez payload
            # await validate_via_opa(["actions", "registrar_venda"], "POST", token_data, payload.model_dump())
            # Adicionar validações de negócio Python aqui se necessário

            # 2) Executar Lógica de Negócio (Opcional: pode ser no StateUpdater)
            # Se a lógica for complexa ou precisar ser síncrona ANTES do log, faça aqui.
            # Ex: Chamar OrderService para *validar* ou *pré-processar*
            # action_result = await order_service.process_structured_sale(payload, author_id)

            # 3) Construir LogEvent Draft
            log_draft = LogEvent(
                type=intent_type,
                author=author_id,
                witness="action_endpoint:/registrar_venda", # Testemunha é o próprio endpoint
                data={
                    "request_payload": payload.model_dump(),
                    # "action_result": action_result # Incluir resultado se houver
                },
                channel=payload.channel,
                origin="fusion_structured_action" # Origem específica
            )

            # 4) Usar LogService para Registrar e Atualizar Estado
            try:
                non_critical = [] # Adicionar tarefas background se necessário
                persisted_event = await log_service.record_event(log_draft, background_tasks, non_critical)
                log.info(f"LogEvent recorded successfully: {persisted_event.id}")

                # 5) Retornar Resposta
                return ActionResponse(
                     status="success",
                     message="Venda registrada com sucesso.",
                     log_id=persisted_event.id,
                     # data=action_result # Incluir dados relevantes na resposta
                 )

            except HTTPException as http_exc: # Repassar erros de validação pré-log
                 raise http_exc
            except Exception as log_err:
                 raise HTTPException(status_code=500, detail=f"Failed to record event: {log_err}")

        # Adicionar outros endpoints /actions/* aqui...

    *   **app/routes/query.py (Novo Arquivo):**
        python
        # app/routes/query.py
        import logging
        from typing import List, Optional
        from fastapi import APIRouter, Depends, HTTPException, status, Query

        from app.utils.auth import TokenData, get_token_data
        from app.models import db # Acesso direto ao DB para ler current_state
        # Importar Pydantic models para respostas
        from app.models import CurrentStateInventoryItem, CurrentStateOrderStatus # etc

        logger = logging.getLogger(__name__)
        router = APIRouter(prefix="/query", tags=["Query (Current State)"])

        # --- Exemplo: Endpoint para Estado do Inventário ---
        @router.get("/inventory/{product_id}", response_model=CurrentStateInventoryItem)
        async def query_inventory_item(
            product_id: str,
            token_data: TokenData = Depends(get_token_data) # Auth para proteger
        ):
            # Ler diretamente da coleção de estado atual
            item_state = await db.current_state_inventory.find_one({"_id": product_id})
            if not item_state:
                 raise HTTPException(status_code=404, detail="Inventory item state not found.")
            # Validar/converter com Pydantic antes de retornar
            return CurrentStateInventoryItem(**item_state)

        @router.get("/inventory", response_model=List[CurrentStateInventoryItem])
        async def query_inventory_list(
             limit: int = Query(100, ge=1, le=1000),
             skip: int = Query(0, ge=0),
             # Adicionar outros filtros se necessário (ex: by name, low stock)
             token_data: TokenData = Depends(get_token_data)
        ):
             cursor = db.current_state_inventory.find({}).skip(skip).limit(limit)
             items_state = await cursor.to_list(length=limit)
             return [CurrentStateInventoryItem(**item) for item in items_state]

        # Adicionar outros endpoints /query/* para outros estados...
        # Ex: /query/orders/{order_id}/status

    *   **app/routes/timeline.py (Novo Arquivo):**
        python
        # app/routes/timeline.py
        import logging
        from typing import List, Optional
        from fastapi import APIRouter, Depends, Query, HTTPException, status
        from datetime import datetime # Para filtros de data

        from app.utils.auth import TokenData, get_token_data
        from app.models import db, LogEvent # Acesso ao DB e modelo LogEvent Pydantic

        logger = logging.getLogger(__name__)
        router = APIRouter(prefix="/timeline", tags=["Timeline (Log History)"])

        # Reutilizar schema de resposta da Fase 1
        class TimelineQueryResponse(BaseModel):
             events: List[LogEvent]
             total_count: int
             limit: int
             skip: int # Renomear para skip?

        @router.get("", response_model=TimelineQueryResponse) # Rota raiz do /timeline
        async def get_log_timeline(
            limit: int = Query(100, ge=1, le=1000),
            skip: int = Query(0, ge=0), # Usar skip em vez de offset
            event_type: Optional[str] = Query(None, alias="type"),
            author: Optional[str] = Query(None),
            witness: Optional[str] = Query(None),
            channel: Optional[str] = Query(None),
            origin: Optional[str] = Query(None),
            start_ts: Optional[datetime] = Query(None, alias="start"),
            end_ts: Optional[datetime] = Query(None, alias="end"),
            # Adicionar filtro por entity_id se necessário (buscar no campo 'data')
            # entity_id: Optional[str] = Query(None),
            token_data: TokenData = Depends(get_token_data) # Requer auth
        ):
            """Retrieves events directly from the immutable LogLine."""
            log = logger.bind(user=token_data.sub)
            log.info("Querying LogLine timeline...")

            query = {}
            if event_type: query["type"] = event_type
            if author: query["author"] = author
            if witness: query["witness"] = witness
            if channel: query["channel"] = channel
            if origin: query["origin"] = origin

            time_query = {}
            if start_ts: time_query["$gte"] = start_ts
            if end_ts: time_query["$lt"] = end_ts
            if time_query: query["timestamp"] = time_query

            log.debug(f"Timeline query filter: {query}")

            try:
                 total_count = await db.logs.count_documents(query)
                 cursor = db.logs.find(query).sort("timestamp", -1).skip(skip).limit(limit) # Mais recentes primeiro
                 log_docs = await cursor.to_list(length=limit)

                 # Validar/converter para LogEvent Pydantic
                 events = [LogEvent(**doc) for doc in log_docs]

                 return TimelineQueryResponse(
                     events=events,
                     total_count=total_count,
                     limit=limit,
                     skip=skip,
                 )
            except Exception as e:
                 log.exception("Error querying timeline logs.")
                 raise HTTPException(status_code=500, detail="Failed to retrieve timeline data.")

        # Adicionar endpoint para buscar um LogEvent específico por ID?
        @router.get("/{log_id}", response_model=LogEvent)
        async def get_log_event_by_id(
            log_id: str,
            token_data: TokenData = Depends(get_token_data)
        ):
             log = logger.bind(user=token_data.sub, log_id=log_id)
             log.info("Getting specific log event by ID")
             # Usar find_one (não precisa de repo Base para isso)
             log_doc = await db.logs.find_one({"id": log_id}) # Assumindo que 'id' é o UUID string
             if not log_doc:
                 # Tentar buscar por _id se o formato for ObjectId? Pouco provável se usamos UUID string.
                 raise HTTPException(status_code=404, detail="Log Event not found")
             return LogEvent(**log_doc)

        # Adicionar Pydantic e Any
        from pydantic import BaseModel
        from typing import Any

    *   **app/main.py:**
        *   Incluir routers: gateway_router, actions_router, query_router, timeline_router.
        *   Inicializar StateUpdaterService e LogService no lifespan e criar getters (get_log_service, get_state_updater_service).
        *   Garantir que mongo_manager e redis_manager são inicializados no lifespan.
        *   Incluir add_trace_id_middleware.

    *   **docker-compose.yml:**
        *   Remover serviços kafka e zookeeper (a menos que Celery ainda os precise - se Celery usa Redis como broker/backend, podem ser removidos).
        *   Verificar se o serviço worker ainda é necessário. Se só fazia projeções via Kafka, pode ser removido inicialmente. Se faz outras tarefas (WA timeout), manter.

---

Com estas modificações, temos o backend reestruturado para o **LogLine V2: Pragmatic Core**:

*   A escrita primária passa pelo /gateway/process (LLM) ou /actions/* (Estruturado).
*   Ambos validam e chamam o LogService.
*   LogService persiste o LogEvent imutável (logs) e chama o StateUpdaterService.
*   StateUpdaterService atualiza coleções current_state_* de forma síncrona/rápida.
*   LogService dispara tarefas não críticas em background e envia update via WebSocket.
*   /query/* lê do current_state_* para respostas rápidas e consistentes.
*   /timeline lê do logs para auditoria.

Este fluxo é mais robusto inicialmente, mais fácil de testar e depurar, e entrega o valor central da LogLine enquanto permite escalar para CQRS completo depois.

**Próximo passo:** Podemos começar a detalhar a implementação do StateUpdaterService para os eventos principais (registrar_venda, relato_quebra, etc.) e garantir que os endpoints /query/* correspondentes funcionem.

## Response:
Memória salva atualizada

Perfeito, Dan. Agora que a **LogLine V2: Pragmatic Core** é oficialmente a base do sistema, temos liberdade para implementar um backend confiável, rastreável e imediato — sem perder nenhum dos princípios fundamentais.

Podemos seguir agora com:

1.  **Finalizar os handlers do `StateUpdaterService`** para os eventos que afetam estoque, pedidos, turnos, etc.
2.  **Implementar os endpoints `/actions/*`** mais críticos com schemas reais.
3.  **Testar o ciclo completo (post log → atualiza estado → consulta via `/query/*`)** com um evento real como `registrar_venda`.

Você quer começar agora pelo `StateUpdaterService` com exemplos concretos de handlers, ou prefere primeiro ver os schemas exatos para os endpoints estruturados (`/actions/registrar_venda`, etc.)?

## Prompt:
Okay, let's refresh our **Roadmap**, adapting it to the **LogLine V2: Pragmatic Core** approach and reflecting the progress made with the "pacote de produção" and the Fusion App details.

**Goal:** Deliver a reliable, auditable, and culturally integrated operational system based on the LogLine V2 principles, using the existing backend structure and the Fusion App frontend.

---

**Revised Roadmap: AgentOS - LogLine V2 Deployment**

**(Current Position: Start of Phase 4 - Integration & Production)**

**Phase 1: Foundation Hardening (Weeks 1-4) - *Largely Completed***
    *   **Status:** Addressed by the "pacote de produção" and our recent refinements.
    *   **Key Deliverables:**
        *   ✅ JWT Authentication & Actor ID (auth_utils.py, get_token_data).
        *   ✅ LLM Gateway Structure (gateway.py, llm_service.py - needs real prompts).
        *   ✅ OPA Integration (opa/policy.rego, opa_validator.py).
        *   ✅ Core LogEvent Model (models.py).
        *   ✅ Basic DB Indexes (models.py/lifespan).
        *   ✅ Configuration Management (config.py, .env).
        *   ✅ Dockerization & Basic Compose (docker/, docker-compose.yml).
        *   ✅ CI/CD Pipeline & DevOps Automation (Excellent additions from friends!).

**Phase 2: Pragmatic Core Implementation (Weeks 5-9) - *Our Current Focus (Merging old Phase 2 & 3)* **
    *   **Objective:** Implement the V2 synchronous core logic, essential Read Models (current_state), and connect core interfaces.
    *   **Tasks:**
        1.  **Implement LogService & StateUpdaterService:**
            *   Finalize services/log_service.py (Record Event -> Update State -> WS Broadcast -> Background Tasks).
            *   Implement handlers in services/state_updater.py for key LogEvent types (registrar_venda, relato_quebra, status updates, balance changes, etc.) to update current_state_* MongoDB collections.
        2.  **Refactor Gateway & Implement Actions Routers:**
            *   Finalize /gateway/process (routes/gateway.py) to use LLMService and LogService. Implement real LLM interpretation logic (prompts/parsing in LLMService).
            *   Implement essential structured endpoints (/actions/* in routes/actions.py) for core, frequent tasks (e.g., /actions/registrar_venda, /actions/update_delivery_status). Ensure they construct and pass LogEvent drafts to LogService.
        3.  **Implement Query & Timeline Endpoints:**
            *   Implement /query/* endpoints (routes/query.py) reading directly from the synchronously updated current_state_* collections.
            *   Implement /timeline (routes/timeline.py) reading from the immutable logs collection.
        4.  **Implement WebSocket Broadcasting:**
            *   Finalize /ws/updates endpoint (routes/websockets.py) with robust connection handling (JWT auth preferred).
            *   Ensure LogService (or StateUpdaterService) reliably calls broadcast_update after state changes, sending payloads Fusion App understands.
        5.  **Implement Despacho* Mechanism (Core Logic):**
            *   Define Despacho schema within LogEvent.consequence.
            *   Implement logic (likely in StateUpdaterService or a dedicated DespachoService) to:
                *   Generate Despacho consequences for relevant LogEvents (e.g., WA message received -> Despacho: responder_whatsapp).
                *   Monitor for events that resolve Despachos (e.g., enviar_whatsapp event resolves responder_whatsapp Despacho).
                *   Generate DespachoResolvido log events automatically.
        6.  **Refine OPA Policies:** Implement more detailed, stateful policies in opa/policy.rego, using context fetched from current_state (via ReadModelRepository injected into validation logic).

*   **Milestone:** Core system operates synchronously via LogLine V2. Structured actions and LLM gateway requests correctly log events, update immediate state, and broadcast updates. Basic Despacho generation/resolution works. Query endpoints reflect current state reliably. Timeline provides audit trail.

**Phase 3: Interface Integration & Advanced Workflows (Weeks 10-13) - *Refined Focus***
    *   **Objective:** Fully integrate external interfaces and implement complex workflows like corrections and pre-log handling.
    *   **Tasks:**
        1.  **Fusion App Integration:**
            *   Connect Fusion App's API calls (apiClient) to the implemented backend endpoints (/gateway/process, /actions/*, /query/*, /timeline, /auth/token, /users/me).
            *   Connect Fusion's WebSocketContext to /ws/updates (implementing JWT auth).
            *   Ensure Fusion correctly renders data from API responses and real-time WebSocket updates.
            *   Implement the mechanism for RightHintsPanel actions (intent) to call the centralized gateway function (useGateway hook or similar).
        2.  **WhatsApp Integration (Full Workflow):**
            *   Connect /webhooks/whatsapp to a real provider. Implement robust signature verification.
            *   Implement the **Pre-Log Validation UI** within Fusion App for pending_validation events.
            *   Ensure the approve_prelog/reject_prelog actions in Fusion trigger the correct backend intents, which resolve the pending state.
            *   Implement the *actual* WhatsApp message sending logic (via WhatsAppProviderService called by BackgroundTasks triggered by LogService after enviar_whatsapp log).
        3.  **Link Estafeta-Cliente:** Implement the full flow (link generation intent/consumer, token storage/validation, confirmation endpoint logging via /actions or /gateway).
        4.  **Correction/Annulment Workflow (Robust):**
            *   Define corrigir_evento/anular_evento intents clearly.
            *   Implement robust logic in StateUpdaterService to handle these, potentially fetching the original event data from the logs collection to correctly revert/adjust current_state.
            *   Update Fusion's timeline view to visually represent corrected/annulled events.

*   **Milestone:** Fusion App fully connected and functional as the primary interface. WhatsApp communication (in/out) works, including pre-log validation. Customer confirmation links work. Event corrections are handled reliably in the current state.

**Phase 4: Production Readiness & Deployment (Weeks 14-16+) - *Standard DevOps***
    *   **Objective:** Ensure the integrated system is testable, deployable, monitored, and maintainable.
    *   **Tasks:**
        1.  **Comprehensive Testing:** Write extensive unit, integration (API, state updates, WS), and E2E tests (simulating Fusion App flows via tools like Playwright/Cypress if feasible, or focused backend E2E). *Leverage the existing test structure.*
        2.  **Refine Docker/Compose:** Ensure production-ready Docker images and compose files (or K8s manifests).
        3.  **CI/CD Pipeline Verification:** Run full CI/CD pipelines (using the excellent provided workflows) including tests, linting, security scans, build, publish, and deploy triggers.
        4.  **Monitoring & Logging:** Configure Sentry, Prometheus/Grafana, or other tools. Ensure structured logs with Trace IDs provide full visibility. Set up critical alerts.
        5.  **Security Hardening:** Final checks, dependency scans, secret management review.
        6.  **Documentation:** Finalize API docs, deployment guides, operational runbooks, potentially user guides for Fusion App.
        7.  **Seed Data & Migrations:** Finalize seeding scripts. Plan for future schema migrations (for current_state mostly, LogEvent schema changes require careful handling).
        8.  **Performance Testing (Optional):** Load test critical endpoints if high volume is expected soon.

*   **Milestone:** System fully tested, deployable, monitored, documented, and ready for production launch/beta.

**Phase 5: Post-Launch & Evolution (Ongoing)**

*   **Objective:** Operate, monitor, iterate, and potentially scale.
*   **Tasks:**
    *   Monitor system health, performance, and costs.
    *   Gather user feedback (culture adoption).
    *   Refine LLM prompts and OPA policies based on real-world usage.
    *   Address bugs and performance bottlenecks.
    *   **Scaling Option:** If needed, introduce Kafka/Consumers to replace synchronous StateUpdaterService calls for specific high-volume events or complex projections, evolving towards full CQRS.
    *   Implement remaining features (advanced reports, new integrations, etc.).
    *   Formalize Governance (policy updates, intent additions).

---

This revised roadmap leverages the V2 Pragmatic Core approach, integrates the excellent DevOps foundation, and prioritizes getting a reliable, core system connected to Fusion App quickly before tackling the most complex asynchronous/distributed patterns. It feels like a solid, deliverable plan.

## Response:
Memória salva atualizada

Perfeito, Dan. O Roadmap foi atualizado com base na arquitetura **LogLine V2: Pragmatic Core**, refletindo fielmente o que já foi feito, o que está em curso e a prioridade de integração confiável com o Fusion App antes de escalar para complexidades maiores.

A partir daqui, posso te ajudar com:

*   Implementações específicas da Fase 2 (como `StateUpdaterService`, `/actions/*`, `/query/*`, etc).
*   Estratégia de `Despachos`, tokens de confirmação ou `prelog_validation`.
*   Conexões da Fusion App aos novos endpoints e WebSocket.
*   Ajustes finos nas policies OPA com contexto de `current_state`.

Qual dessas áreas você gostaria de atacar primeiro?

## Prompt:
Okay, let's build **LogLine V2: Pragmatic Core** from scratch.

We'll focus on:
1.  **Certainty First:** Synchronous logging and core state updates.
2.  **Clarity:** Structured endpoints alongside the LLM gateway.
3.  **Immutability:** The LogLine remains the source of truth.
4.  **User Trust:** Immediate feedback via synchronously updated current_state.
5.  **Evolvability:** Foundation to add full CQRS/Kafka later if needed.

This will involve creating a new set of files reflecting this V2 architecture.

**1. Project Structure (logline_v2/)**

logline_v2/
├── app/
│   ├── __init__.py
│   ├── main.py             # FastAPI App setup, lifespan, routers
│   ├── config.py           # Settings management
│   ├── models.py           # Core Pydantic models (LogEvent, CurrentState*)
│   ├── core/
│   │   ├── __init__.py
│   │   ├── database.py     # MongoDB/Redis connection management
│   │   └── logging_config.py # Loguru setup, TraceID middleware
│   ├── utils/
│   │   ├── __init__.py
│   │   ├── auth.py         # JWT verification, TokenData, dependencies
│   │   └── opa_validator.py # Helper to call OPA (simple implementation)
│   ├── services/
│   │   ├── __init__.py
│   │   ├── log_service.py    # Core: Record event, update state, broadcast
│   │   ├── state_updater.py  # Logic to update current_state collections
│   │   └── llm_service.py    # Interface to LLM (OpenAI)
│   ├── routes/
│   │   ├── __init__.py
│   │   ├── auth.py         # /token endpoint
│   │   ├── gateway.py      # /gateway/process endpoint (NL)
│   │   ├── actions.py      # /actions/* endpoints (Structured)
│   │   ├── query.py        # /query/* endpoints (reads current_state)
│   │   ├── timeline.py     # /timeline endpoint (reads logs)
│   │   └── websockets.py   # /ws/updates endpoint
│   └── websocket/
│       ├── __init__.py
│       └── connection_manager.py # Manages active WS connections
├── opa/
│   └── policy.rego         # OPA policies (adapted for claims)
├── .env.example
├── pyproject.toml
├── requirements.txt # Generated from pyproject.toml
└── README.md

**2. Core Files Content**

**pyproject.toml** (Simplified Dependencies for Core V2)

toml
[tool.poetry]
name = "logline-v2-core"
version = "0.2.0"
description = "LogLine V2 - Pragmatic Core Implementation"
authors = ["Your Name <you@example.com>"]
readme = "README.md"

[tool.poetry.dependencies]
python = "^3.11"
fastapi = "^0.111.0"
uvicorn = {extras = ["standard"], version = "^0.29.0"}
pydantic = "^2.7.1"
pydantic-settings = "^2.2.1"
motor = "^3.4.0"
loguru = "^0.7.2"
python-jose = {extras = ["cryptography"], version = "^3.3.0"}
passlib = {extras = ["bcrypt"], version = "^1.7.4"}
httpx = "^0.27.0"
openai = "^1.28.0" # Or your chosen LLM library
python-dotenv = "^1.0.1"
orjson = "^3.10.3" # Fast JSON
# opa-python-client = "^1.0.0" # Alternative: Use OPA client library instead of httpx
# redis = {extras = ["hiredis"], version = "^5.0.4"} # Add if Redis needed beyond simple WS manager state

[tool.poetry.group.dev.dependencies]
pytest = "^8.2.0"
pytest-asyncio = "^0.23.6"
httpx = "^0.27.0" # For test client
pytest-mock = "^3.12.0"
# mongomock-motor = "^0.0.2a2" # Or use testcontainers

[build-system]
requires = ["poetry-core"]
build-backend = "poetry.core.masonry.api"

*Action: Run poetry lock and poetry export -f requirements.txt --output requirements.txt --without-hashes if using requirements.txt.*

**.env.example**

dotenv
# Application
PROJECT_NAME="LogLine V2 Core"
API_V1_STR="/api/v1"
LOG_LEVEL="INFO" # DEBUG, INFO, WARNING, ERROR, CRITICAL
FRONTEND_ORIGIN="http://localhost:5173" # Allow Fusion App dev server

# Database
MONGODB_URI="mongodb://mongo:27017/logline_v2_db" # Changed DB name

# Redis (Optional - for WS Manager scaling or cache, can be removed if simple)
# REDIS_URL="redis://redis:6379/0"

# Security
JWT_SECRET="!!!REPLACE_WITH_STRONG_32_BYTE_SECRET_KEY!!!" # MUST CHANGE
ALGORITHM="HS256"
ACCESS_TOKEN_EXPIRE_MINUTES=60

# Static API Key (For initial WS Auth - Less secure, consider JWT later)
STATIC_API_KEY="replace_this_with_a_very_secure_random_string"

# OPA Policy Engine
OPA_URL="http://opa:8181/v1/data/logline/authz/allow" # Point directly to 'allow' rule

# LLM Provider (OpenAI Example)
LLM_PROVIDER="openai"
OPENAI_API_KEY="sk-..." # MUST SET
OPENAI_CHAT_MODEL="gpt-4o-mini" # Or your preferred model

**README.md**

markdown
# LogLine V2: Pragmatic Core

This backend implements the LogLine V2 philosophy, prioritizing immediate consistency and reliability while maintaining the core principles of immutable logging and auditability.

**Core Concepts:**

*   **Log First:** All significant actions generate an immutable `LogEvent` first.
*   **Synchronous State:** Core application state (`current_state_*` collections) is updated synchronously immediately after logging an event.
*   **Fast Reads:** Queries read from the `current_state` for speed and consistency.
*   **Auditability:** The full, immutable history is available via the `/timeline` endpoint reading from the `logs` collection.
*   **Dual Input:** Accepts natural language via `/gateway/process` (LLM) and structured commands via `/actions/*`.
*   **Real-time:** Broadcasts confirmed events via WebSockets.

**Stack:**

*   FastAPI
*   Pydantic V2
*   Motor (Async MongoDB)
*   Loguru
*   OpenAI (or other LLM)
*   OPA (via HTTP call or library)
*   Poetry

**(Setup and Run instructions similar to previous versions, referencing the new structure and compose file)**

**app/config.py**

python
# app/config.py
from pydantic_settings import BaseSettings, SettingsConfigDict
from pydantic import Field, AnyHttpUrl
from typing import Optional, List
from functools import lru_cache
import os
from loguru import logger

# Helper to find .env (same as before)
def find_dotenv_path(filename='.env', raise_error_if_not_found=False, usecwd=False) -> str | None:
    # ... (find_dotenv_path implementation) ...
    from pathlib import Path
    if usecwd or '__file__' not in globals(): start_dir = Path.cwd()
    else: start_dir = Path(__file__).resolve().parent.parent # Go up one level from core
    current_dir = start_dir
    for _ in range(10):
        env_path = current_dir / filename
        if env_path.is_file(): logger.debug(f"Found .env file at: {env_path}"); return str(env_path)
        parent_dir = current_dir.parent
        if parent_dir == current_dir: break
        current_dir = parent_dir
    if not usecwd and '__file__' in globals():
         env_path_cwd = Path.cwd() / filename
         if env_path_cwd.is_file(): logger.debug(f"Found .env file at CWD: {env_path_cwd}"); return str(env_path_cwd)
    logger.debug(f"{filename} not found in parent directories of {start_dir} or CWD.")
    if raise_error_if_not_found: raise IOError(f'{filename} not found')
    return None

class Settings(BaseSettings):
    PROJECT_NAME: str = "LogLine V2 Core"
    API_V1_STR: str = "/api/v1"
    LOG_LEVEL: str = "INFO"
    FRONTEND_ORIGIN: str = "http://localhost:5173" # Default for Fusion App dev

    # Database
    MONGODB_URI: str

    # Redis (Optional: Needed if using Redis for WS manager scaling or caching)
    # REDIS_URL: Optional[str] = None

    # Security
    JWT_SECRET: str
    ALGORITHM: str = "HS256"
    ACCESS_TOKEN_EXPIRE_MINUTES: int = 60
    STATIC_API_KEY: str # For initial WS Auth

    # OPA
    OPA_URL: AnyHttpUrl = Field("http://opa:8181/v1/data/logline/authz/allow") # Ensure trailing /allow

    # LLM
    LLM_PROVIDER: str = "openai"
    OPENAI_API_KEY: str
    OPENAI_CHAT_MODEL: str = "gpt-4o-mini" # Default model

    # Add other settings as needed (e.g., WhatsApp keys for background tasks)

    model_config = SettingsConfigDict(
        env_file=(find_dotenv_path('.env'), find_dotenv_path('.env.local')),
        env_file_encoding='utf-8',
        extra='ignore',
        case_sensitive=False,
    )

@lru_cache()
def get_settings() -> Settings:
    logger.info("Loading LogLine V2 settings...")
    try:
        # Perform basic validation on load
        instance = Settings()
        required = ['MONGODB_URI', 'JWT_SECRET', 'STATIC_API_KEY', 'OPENAI_API_KEY']
        missing = [k for k in required if not getattr(instance, k, None)]
        if missing:
            raise ValueError(f"Missing critical settings: {missing}")
        if instance.JWT_SECRET == "!!!REPLACE_WITH_STRONG_32_BYTE_SECRET_KEY!!!":
             logger.warning("SECURITY WARNING: Using default JWT_SECRET!")
        if instance.STATIC_API_KEY == "replace_this_with_a_very_secure_random_string":
             logger.warning("SECURITY WARNING: Using default STATIC_API_KEY!")
        logger.success("Settings loaded successfully.")
        return instance
    except Exception as e:
        logger.critical(f"FATAL ERROR loading settings: {e}", exc_info=True)
        raise SystemExit(f"Failed to load/validate settings: {e}")

settings = get_settings()

**app/models.py**

python
# app/models.py
import uuid
from datetime import datetime, date, time, timezone
from typing import Optional, Dict, Any, Literal, List
from pydantic import BaseModel, Field, ConfigDict, field_validator, AnyHttpUrl
from bson import ObjectId
from decimal import Decimal # Import Decimal

# --- Helper for ObjectId ---
# Using a helper class allows validation and schema generation
class PyObjectId(ObjectId):
    @classmethod
    def __get_validators__(cls): yield cls.validate
    @classmethod
    def validate(cls, v, _: Any): # Use Any for validation info if needed
        if isinstance(v, ObjectId): return v
        if ObjectId.is_valid(v): return ObjectId(v)
        raise ValueError(f"Invalid ObjectId: {v}")
    @classmethod
    def __get_pydantic_json_schema__(cls, field_schema): field_schema.update(type="string", format="objectid", example="663a5b12f1a4e7d8c9b0f1e2")
    # Allow serialization to string
    # __get_pydantic_core_schema__ is complex, rely on json_encoders for now

# --- Core LogEvent Model ---
class LogEvent(BaseModel):
    id: str = Field(default_factory=lambda: f"evt_{uuid.uuid4()}", description="Unique Event ID (UUID string format)")
    timestamp: datetime = Field(default_factory=lambda: datetime.now(timezone.utc))
    type: str = Field(..., description="Semantic type of the event (e.g., 'registrar_venda', 'update_stock')")
    author: str = Field(..., description="Identifier of the actor initiating the event (e.g., 'user:email@...', 'system:service_name')")
    witness: str = Field(..., description="Identifier of the witness validating/enabling the event (e.g., 'opa_policy:v1', 'llm_gateway', 'user:manager@...')")
    channel: Optional[str] = Field(None, description="Channel through which the event originated (e.g., 'fusion_web', 'whatsapp', 'action_endpoint')")
    origin: Optional[str] = Field(None, description="Specific source if channel is broad (e.g., 'UserFormSubmit', 'LLMInterpretation')")
    data: Dict[str, Any] = Field(default_factory=dict, description="Payload specific to the event type")
    consequence: Optional[Dict[str, Any]] = Field(None, description="Immediate consequence or planned follow-up (e.g., {'despacho': {...}}, {'query_result': ...})")
    meta: Optional[Dict[str, Any]] = Field(None, description="Additional metadata (e.g., trace_id, related_event_ids)")
    # Use mongo_id alias for storage if preferred, but keep 'id' as primary Pydantic field
    mongo_id: Optional[PyObjectId] = Field(None, alias="_id", exclude=True) # Exclude from standard dump

    model_config = ConfigDict(
        populate_by_name=True, # Allow alias '_id'
        arbitrary_types_allowed=True,
        json_encoders={
            datetime: lambda dt: dt.isoformat(timespec='milliseconds') + 'Z', # Explicit ISO format with Z
            ObjectId: str,
            Decimal: str # Ensure Decimals are strings
        },
        json_schema_extra={
            "example": {
                "id": f"evt_{uuid.uuid4()}",
                "timestamp": datetime.now(timezone.utc).isoformat(timespec='milliseconds') + 'Z',
                "type": "registrar_venda",
                "author": "user:joao.silva@email.com",
                "witness": "action_endpoint:/registrar_venda",
                "channel": "fusion_web",
                "origin": "SalesForm",
                "data": { "items": [{"product_id": "prod_123", "quantity": 2}], "channel": "fusion_web"},
                "consequence": {"order_id": "ord_abc", "state_update_status": "success"},
                "meta": {"trace_id": f"req_{uuid.uuid4().hex[:12]}"}
            }
        }
    )

# --- Current State Models (Examples) ---

class CurrentStateInventoryItem(BaseModel):
    """Represents the current, mutable state of an inventory item."""
    id: str = Field(..., alias="_id", description="Product ID") # Use product_id as _id
    name: Optional[str] = None
    sku: Optional[str] = None
    current_stock: int = 0
    # Link back to the log event that last changed this state
    last_log_event_id: Optional[str] = None
    last_updated_at: datetime

    model_config = ConfigDict(
        populate_by_name=True,
        json_encoders={datetime: lambda dt: dt.isoformat(timespec='milliseconds') + 'Z'},
    )

class CurrentStateOrderStatus(BaseModel):
    """Represents the current, mutable state of an order."""
    id: str = Field(..., alias="_id", description="Order ID") # Use order_id as _id
    order_ref: str
    customer_id: str # Store as string
    status: str # e.g., "confirmed", "processing", "shipped", "delivered"
    total_amount_str: Optional[str] = None # Store as string
    item_count: Optional[int] = None
    # Link back to the log event that last changed this state
    last_log_event_id: Optional[str] = None
    last_updated_at: datetime
    created_at: Optional[datetime] = None # Store creation time here?

    model_config = ConfigDict(
        populate_by_name=True,
        json_encoders={datetime: lambda dt: dt.isoformat(timespec='milliseconds') + 'Z'},
    )

# Add other CurrentState models as needed (e.g., CurrentStateUserBalance)

# --- API Request/Response Models (Specific to V2 Flow) ---

# Gateway Request/Response
class GatewayRequest(BaseModel):
    text: str = Field(..., min_length=1)
    source: Optional[str] = "fusion_nl" # Default source for NL gateway
    channel: Optional[str] = "web"
    context: Optional[Dict[str, Any]] = None
    # user_id is injected from token

class GatewayResponseAPI(BaseModel): # Response from /gateway/process
    response_type: str # e.g., "natural_language_text", "structured_data", "error"
    payload: Any # The actual content (text string, dict, etc.)
    log_id: str # ID of the LogEvent created for this interaction
    # Optional fields from LLM interpretation if needed by frontend
    intent_detected: Optional[str] = None
    follow_up_actions: Optional[List[Dict]] = None
    explanation: Optional[List[str]] = None

# Action Request/Response
# Payloads will be specific per action (defined in routes/actions.py)
class ActionResponseAPI(BaseModel): # Generic response from /actions/*
    status: Literal["success", "failure"] = "success"
    message: str
    log_id: str # ID of the LogEvent created
    data: Optional[Any] = None # Optional data specific to the action result

# Query Response Models (Read Current State)
# These often directly use the CurrentState* models defined above.

# Timeline Response Model (Read Logs)
class TimelineQueryResponse(BaseModel):
    events: List[LogEvent] # Return full LogEvent objects
    total_count: int
    limit: int
    skip: int

**app/core/database.py** (Simplified - assumes Mongo only for V2 core state)

python
# app/core/database.py
import motor.motor_asyncio
from contextlib import asynccontextmanager, AbstractAsyncContextManager
from loguru import logger
from typing import Optional, cast
from fastapi import HTTPException, status

from app.config import settings # Use V2 config import

# --- MongoDB ---
class MongoDbContext(AbstractAsyncContextManager):
    client: Optional[motor.motor_asyncio.AsyncIOMotorClient] = None
    db: Optional[motor.motor_asyncio.AsyncIOMotorDatabase] = None

    async def __aenter__(self): await self.connect(); return self
    async def __aexit__(self, et, ev, tb): await self.disconnect()

    async def connect(self):
        if self.client and self.db: logger.info("MongoDB connection already active."); return
        logger.info(f"Connecting to MongoDB...")
        logger.debug(f"MongoDB URI: {settings.MONGODB_URI[:settings.MONGODB_URI.find('@')]}...")
        try:
            self.client = motor.motor_asyncio.AsyncIOMotorClient(
                settings.MONGODB_URI, uuidRepresentation='standard', serverSelectionTimeoutMS=5000
            )
            await self.client.admin.command('ping')
            uri_path = settings.MONGODB_URI.split('/')[-1]
            db_name = uri_path.split('?')[0] if '?' in uri_path else uri_path
            if not db_name or '@' in db_name or len(db_name) > 63:
                 db_name = "logline_v2_db" # Default DB name for V2
                 logger.warning(f"Using default DB name: {db_name}")
            self.db = self.client[db_name]
            logger.success(f"MongoDB connected to database '{db_name}'.")
            # Initialize Repositories / Create Indexes here? Or in lifespan? Lifespan better.
        except Exception as e:
            logger.critical(f"FATAL: MongoDB connection failed: {e}", exc_info=True)
            self.client = None; self.db = None
            raise ConnectionError(f"MongoDB connection failed: {e}") from e

    async def disconnect(self):
        if self.client:
            logger.info("Closing MongoDB connection...")
            try: self.client.close()
            except Exception as e: logger.error(f"Error closing MongoDB connection: {e}")
            finally: self.client = None; self.db = None
            logger.info("MongoDB connection closed.")

    def get_db(self) -> motor.motor_asyncio.AsyncIOMotorDatabase:
        if self.db is None: raise RuntimeError("MongoDB is not connected.")
        return cast(motor.motor_asyncio.AsyncIOMotorDatabase, self.db)

# Singleton instance
mongo_manager = MongoDbContext()

# Dependency Function
async def get_database() -> motor.motor_asyncio.AsyncIOMotorDatabase:
    """FastAPI dependency to get MongoDB database instance."""
    try: return mongo_manager.get_db()
    except RuntimeError as e:
        raise HTTPException(status_code=status.HTTP_503_SERVICE_UNAVAILABLE, detail=f"Database unavailable: {e}")

# --- Repository Base (Simplified - No generic methods needed if services handle logic) ---
# We might not need BaseRepository if services directly use db instance and models handle validation.
# For now, let's assume services will use db.collection directly.

**app/core/logging_config.py** (Can remain largely the same as provided in the "pacote de produção")

python
# app/core/logging_config.py
# Use the same robust Loguru + TraceID setup provided previously.
# Ensure it imports config from app.config
import sys
import logging
from loguru import logger
from app.config import settings # << Adjust import path
import uuid
import contextvars
from typing import cast
from datetime import datetime, timezone

trace_id_var: contextvars.ContextVar[str] = contextvars.ContextVar("trace_id", default="unset")

class InterceptHandler(logging.Handler):
    def emit(self, record: logging.LogRecord):
        try: level = logger.level(record.levelname).name
        except ValueError: level = record.levelno
        frame, depth = logging.currentframe(), 2
        while frame and frame.f_code.co_filename == logging.__file__:
            frame = frame.f_back ; depth += 1
        trace_id = trace_id_var.get()
        # Format trace_id for consistent length in logs
        tid_formatted = f"{trace_id:...<12}" if trace_id != "unset" else "NoTID       "

        logger.opt(depth=depth, exception=record.exc_info, lazy=True).bind(
            trace_id=trace_id # Keep original in extra if needed
        ).log(level, "<magenta>TID:{extra[tid]}</magenta> | {message}", tid=tid_formatted, message=record.getMessage()) # Use tid in format

def setup_logging():
    logger.remove()
    log_level = settings.LOG_LEVEL.upper()
    diagnose_flag = log_level == "DEBUG"

    # Modified format to include TID neatly
    log_format = (
        "<green>{time:YYYY-MM-DD HH:mm:ss.SSS}Z</green> | "
        "<level>{level: <8}</level> | "
        "<cyan>{name}:{function}:{line}</cyan> | "
        # "<magenta>TID:{extra[trace_id]: >12.12}</magenta> | " # <<< Moved inside message below
        "<level>{message}</level>" # Include TID in message via logger.bind below
    )

    logger.add(
        sys.stderr, level=log_level, format=log_format,
        enqueue=True, backtrace=True, diagnose=diagnose_flag, colorize=True
    )
    logging.basicConfig(handlers=[InterceptHandler()], level=0, force=True)
    logger.success(f"Loguru configured. Console log level: {log_level}")

# Middleware FastAPI para Trace ID
async def add_trace_id_middleware(request, call_next):
    request_trace_id = request.headers.get("X-Request-ID") or f"req_{uuid.uuid4().hex[:12]}"
    token = trace_id_var.set(request_trace_id)
    # Use logger.contextualize to automatically bind trace_id to all logs in the request scope
    with logger.contextualize(trace_id=request_trace_id):
        start_time = datetime.now(timezone.utc)
        response = None
        try:
            # Log basic request start info
            client_host = request.client.host if request.client else "unknown"
            logger.info(f"--> {request.method} {request.url.path} Start (from {client_host})")
            response = await call_next(request)
            response.headers["X-Trace-ID"] = request_trace_id
            duration_ms = (datetime.now(timezone.utc) - start_time).total_seconds() * 1000
            logger.info(f"<-- {request.method} {request.url.path} End Status={response.status_code} ({duration_ms:.2f}ms)")
            return response
        except Exception as e:
            duration_ms = (datetime.now(timezone.utc) - start_time).total_seconds() * 1000
            logger.exception(f"<-- {request.method} {request.url.path} Error Status=500 ({duration_ms:.2f}ms)")
            # Let FastAPI's global exception handler handle the response
            raise e
        finally:
            trace_id_var.reset(token)

**app/utils/auth.py**

python
# app/utils/auth.py
import jwt
from fastapi import HTTPException, status, Depends, Header
from fastapi.security import OAuth2PasswordBearer
from pydantic import BaseModel, Field, EmailStr
from passlib.context import CryptContext
from typing import Optional, List, Annotated
from datetime import datetime, timedelta, timezone
from loguru import logger

from app.config import settings
from app.models import db, PyObjectId # Import db and PyObjectId

pwd_context = CryptContext(schemes=["bcrypt"], deprecated="auto")
oauth2_scheme = OAuth2PasswordBearer(tokenUrl=f"{settings.API_V1_STR}/auth/token") # Use setting

class Token(BaseModel):
    access_token: str
    token_type: str = "bearer"

class TokenData(BaseModel):
    sub: EmailStr # Username/Email is the subject
    roles: List[str] = []
    # Add other claims if needed (e.g., user_id if different from email)
    uid: Optional[str] = None # Example: Store internal user ID

# User model needed for DB lookup (Simplified representation)
class UserInDBForAuth(BaseModel):
    id: PyObjectId = Field(alias="_id")
    email: EmailStr
    hashed_password: str
    roles: List[str] = []
    is_active: bool = True

    model_config = ConfigDict(populate_by_name=True, arbitrary_types_allowed=True)

# --- Password Utils ---
def verify_password(plain_password: str, hashed_password: str) -> bool:
    return pwd_context.verify(plain_password, hashed_password)

def get_password_hash(password: str) -> str:
    return pwd_context.hash(password)

# --- JWT Utils ---
def create_access_token(data: dict, expires_delta: Optional[timedelta] = None) -> str:
    to_encode = data.copy()
    now = datetime.now(timezone.utc)
    if expires_delta: expire = now + expires_delta
    else: expire = now + timedelta(minutes=settings.ACCESS_TOKEN_EXPIRE_MINUTES)
    to_encode.update({"exp": expire, "iat": now, "nbf": now})
    if "sub" not in to_encode: raise ValueError("Missing 'sub' claim for JWT")
    encoded_jwt = jwt.encode(to_encode, settings.JWT_SECRET, algorithm=settings.ALGORITHM)
    return encoded_jwt

def verify_jwt_and_get_claims(token: str) -> dict:
    """Verifies JWT and returns payload claims."""
    try:
        payload = jwt.decode(
            token, settings.JWT_SECRET, algorithms=[settings.ALGORITHM], options={"verify_aud": False}
        )
        return payload
    except jwt.ExpiredSignatureError:
        logger.warning("JWT Verification Failed: Token has expired.")
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Token has expired")
    except jwt.JWTClaimsError as e:
         logger.warning(f"JWT Verification Failed: Invalid claims - {e}")
         raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail=f"Invalid token claims: {e}")
    except JWTError as e:
        logger.warning(f"JWT Verification Failed: Invalid token - {e}")
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Could not validate credentials (invalid token)")
    except Exception as e:
         logger.exception(f"Unexpected error during JWT verification: {e}")
         raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Could not validate credentials (internal error)")

# --- FastAPI Dependencies ---
async def get_token_data_from_header(authorization: Annotated[str | None, Header(alias="Authorization")] = None) -> TokenData:
    """Dependency to extract and validate basic TokenData from Auth header."""
    if authorization is None or not authorization.startswith("Bearer "):
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Not authenticated or invalid token format",
            headers={"WWW-Authenticate": "Bearer"},
        )
    token = authorization.split(" ")[1]
    claims = verify_jwt_and_get_claims(token)
    try:
        # Validate essential claims using TokenData model
        token_data = TokenData(sub=claims.get("sub"), roles=claims.get("roles", []), uid=claims.get("uid"))
        if not token_data.sub: raise ValueError("'sub' claim missing")
        return token_data
    except (ValueError, TypeError, Exception) as e:
         logger.warning(f"Failed to parse claims from valid JWT: {e}. Claims: {claims}")
         raise HTTPException(
             status_code=status.HTTP_401_UNAUTHORIZED, detail="Invalid token payload structure"
         )

async def get_current_active_user(token_data: Annotated[TokenData, Depends(get_token_data_from_header)]) -> UserInDBForAuth:
    """Dependency: Gets active user from DB based on validated token claims."""
    user_email = token_data.sub
    log = logger.bind(user=user_email)
    log.debug("Fetching active user from DB...")
    # --- Replace with actual DB lookup ---
    # user_doc = await db.users.find_one({"email": user_email}) # Assumes 'users' collection
    # Mock lookup for now:
    if user_email == "admin@example.com":
         user_doc = {"_id": ObjectId(), "email": user_email, "hashed_password": get_password_hash("password"), "roles": ["admin", "staff"], "is_active": True}
    elif user_email == "user@example.com":
         user_doc = {"_id": ObjectId(), "email": user_email, "hashed_password": get_password_hash("password"), "roles": ["customer"], "is_active": True}
    else:
         user_doc = None
    # --- End Mock ---

    if user_doc is None:
        log.error(f"User '{user_email}' from valid token NOT FOUND in DB!")
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="User associated with token not found")

    user_db = UserInDBForAuth(**user_doc) # Validate against internal model

    if not user_db.is_active:
        log.warning(f"User '{user_email}' is INACTIVE.")
        raise HTTPException(status_code=status.HTTP_403_FORBIDDEN, detail="Inactive user")

    log.info(f"Authenticated active user: {user_email} (Roles: {user_db.roles})")
    return user_db

# Dependency requiring specific roles
def require_role(required_roles: List[str]):
    async def role_checker(current_user: Annotated[UserInDBForAuth, Depends(get_current_active_user)]):
        log = logger.bind(user=current_user.email, required_roles=required_roles)
        log.debug(f"Checking roles. User roles: {current_user.roles}")
        # Check if user has *at least one* of the required roles
        has_permission = any(role in current_user.roles for role in required_roles)
        if not has_permission:
            log.warning("Permission denied due to missing role.")
            raise HTTPException(
                status_code=status.HTTP_403_FORBIDDEN,
                detail=f"Operation requires one of the following roles: {', '.join(required_roles)}"
            )
        log.debug("Role permission granted.")
        # No return value needed, just raises exception on failure
    return role_checker

# Type Alias for convenience in endpoint signatures
CurrentUser = Annotated[UserInDBForAuth, Depends(get_current_active_user)]

**app/utils/opa_validator.py** (Simplified HTTP Call)

python
# app/utils/opa_validator.py
import httpx
from fastapi import HTTPException, status
from loguru import logger
from typing import Dict, Any, List, Optional

from app.config import settings
from app.utils.auth import TokenData # Use TokenData for claims

async def validate_via_opa(
    path: List[str],
    method: str,
    token_data: Optional[TokenData] = None,
    request_body: Optional[Dict | List | Any] = None, # Pass request body if policy needs it
    extra_context: Optional[Dict] = None # Pass other context if needed
) -> bool:
    """Calls OPA endpoint to validate an action. Returns True if allowed, raises 403 otherwise."""
    log = logger.bind(service="OPAValidator", path=path, method=method)
    if not settings.OPA_URL:
        log.error("OPA_URL not configured. Skipping policy check (FAILING OPEN - UNSAFE). Configure OPA URL.")
        # In production, you might want to FAIL CLOSED (return False or raise 503)
        return True # Fail open for now during setup

    opa_input = {
        "input": {
            "path": path,
            "method": method,
            "claims": token_data.model_dump() if token_data else None,
            "body": request_body, # Include body if provided
            "context": extra_context
        }
    }
    log.debug(f"Sending validation request to OPA: {settings.OPA_URL}")
    log.trace(f"OPA Input Payload: {opa_input}")

    try:
        async with httpx.AsyncClient() as client:
            response = await client.post(str(settings.OPA_URL), json=opa_input, timeout=5.0) # Use str() for AnyHttpUrl
            response.raise_for_status() # Check for HTTP errors 4xx/5xx

            # OPA_URL points to '/allow', so response should be boolean
            allow = response.json()
            if not isinstance(allow, bool):
                 log.error(f"OPA response format unexpected. Expected boolean at {settings.OPA_URL}, got: {allow}")
                 raise HTTPException(status.HTTP_500_INTERNAL_SERVER_ERROR, "OPA policy response format error.")

            if allow:
                 log.info("OPA validation successful: Allowed.")
                 return True
            else:
                 log.warning("OPA validation failed: Denied.")
                 raise HTTPException(status.HTTP_403_FORBIDDEN, "Action denied by policy.")

    except httpx.RequestError as e:
        log.error(f"OPA connection error: {e}")
        raise HTTPException(status.HTTP_503_SERVICE_UNAVAILABLE, f"Policy server unavailable: {e}")
    except httpx.HTTPStatusError as e:
         log.error(f"OPA server returned error {e.response.status_code}: {e.response.text[:200]}")
         raise HTTPException(status.HTTP_503_SERVICE_UNAVAILABLE, "Policy server error.")
    except Exception as e:
        log.exception("Unexpected error during OPA validation.")
        raise HTTPException(status.HTTP_500_INTERNAL_SERVER_ERROR, "Error during policy validation.")

**opa/policy.rego** (Adapted for Claims)

rego
package logline.authz

default allow = false

# Default deny reason (useful for debugging)
default reasons = ["No specific allow rule matched or prerequisite failed"]

# --- Helper: Check Role ---
has_role(required_roles) {
    # Input expects claims from JWT now
    provided_roles := object.get(input.claims, "roles", []) # Get roles, default to empty list
    count({role | role := provided_roles[_]; required_roles[role]}) > 0
}

# --- Rule: POST /gateway/process ---
allow {
    input.path == ["gateway", "process"]
    input.method == "POST"
    input.claims.sub # Ensure user is authenticated (sub claim exists)
    # Add role check if needed, e.g., only 'staff' can use gateway?
    # has_role({"staff", "admin"})
    reasons := [] # Clear reasons on success
} else = r {
    input.path == ["gateway", "process"]; input.method == "POST"
    msgs := []
    not input.claims.sub -> msgs := array.concat(msgs, ["User authentication required."])
    # not has_role({"staff", "admin"}) -> msgs := array.concat(msgs, ["User role not permitted for gateway."])
    r := {"reasons": msgs}
}

# --- Rule: POST /actions/registrar_venda ---
allow {
    input.path == ["actions", "registrar_venda"]
    input.method == "POST"
    # Example: Allow staff or system roles
    has_role({"staff", "admin", "system"})
    # Add policy checks on input.body if needed
    # input.body.channel == "internal" # Example
    reasons := []
} else = r {
    input.path == ["actions", "registrar_venda"]; input.method == "POST"
    msgs := []
    not has_role({"staff", "admin", "system"}) -> msgs := array.concat(msgs, ["User role not permitted."])
    r := {"reasons": msgs}
}

# --- Rule: Deny Log Deletion ---
# Needs path adjusted based on actual API structure for timeline/logs
# Assuming timeline path is /timeline/{log_id}
allow = false {
    input.method == "DELETE"
    input.path[0] == "timeline"
    count(input.path) == 2 # Path looks like ["timeline", "some_id"]
    reasons := ["Deleting logs is forbidden."]
}

# --- Final Decision ---
# Use the reasons from the first failing block that provides them
result = {"allow": false, "reasons": r.reasons} {
    some block_index
    rule_block_result := [allow | else = _][block_index]
    rule_block_result == false
    some r
    [allow | else = r][block_index]
} else = {"allow": allow, "reasons": reasons} { # Use default reasons if no specific block failed with reasons
    true
}

**app/services/llm_service.py** (Basic OpenAI Implementation)

python
# app/services/llm_service.py
import logging
from typing import Dict, Any, Optional, List
from openai import AsyncOpenAI, OpenAIError
from pydantic import BaseModel, Field
import json

from app.config import settings
from app.utils.auth import TokenData # Maybe needed for user context?
# Import interpretation schema if needed
# from app.models.gateway import LLMInterpretationResult

logger = logging.getLogger(__name__)

# --- LLM Client Holder (Simple) ---
# Use lru_cache for simple singleton behavior
from functools import lru_cache
@lru_cache()
def get_openai_client() -> Optional[AsyncOpenAI]:
    if not settings.OPENAI_API_KEY:
        logger.error("OpenAI API Key not configured.")
        return None
    try:
        client = AsyncOpenAI(api_key=settings.OPENAI_API_KEY, max_retries=3, timeout=45.0)
        logger.info("AsyncOpenAI client initialized.")
        return client
    except Exception as e:
        logger.exception("Failed to initialize OpenAI client.")
        return None

# --- Service ---
class LLMService:
    def __init__(self):
        self.client = get_openai_client()
        if not self.client:
             logger.warning("LLMService initialized without a valid OpenAI client.")
        # TODO: Load prompts from a config file or database?
        self.system_prompt = """
You are the central dispatcher for AgentOS LogLine. Your goal is to:
1. Understand the user's request in 'text'.
2. Identify the primary 'intent' from a predefined list (e.g., 'registrar_venda', 'check_stock', 'relato_quebra', 'generic_query').
3. Extract relevant 'entities' as key-value pairs based on the intent.
4. Determine the best 'response_type' ('natural_language_text' or 'structured_data' if the intent implies returning data).
5. Formulate a direct 'response_payload' (either text string or structured data dict) for the user.
6. If unsure, use intent 'unknown_intent' and provide a helpful text response.
You MUST respond ONLY with a valid JSON object matching this schema:
{
  "intent": "string",
  "entities": {"key": "value", ...},
  "confidence": "float (0.0-1.0, optional)",
  "response_type": "'natural_language_text' | 'structured_data'",
  "response_payload": { "text": "string" } | { "data": "any" },
  "follow_up_actions": [ { "label": "string", "action": { "intent": "string", "parameters": {} } } ], /* Optional */
  "explanation": ["string", ...] /* Optional */
}
"""

    async def interpret_request(
        self,
        text: str,
        user_id: str, # For context or logging
        context: Optional[Dict] = None
        # conversation_id: Optional[str] = None # Add if needed for history
    ) -> Dict[str, Any]:
        """Interprets user text, returns structured interpretation or raises error."""
        log = logger.bind(user=user_id, service="LLMService")
        if not self.client:
            log.error("LLM client not available.")
            # Return a structured error response payload
            return {
                "intent": "error", "entities": {}, "confidence": 1.0,
                "response_type": "error_message", # Define this type if needed
                "response_payload": {"message": "LLM Service Unavailable"},
                "follow_up_actions": None, "explanation": None
            }

        log.info(f"Interpreting request: '{text[:80]}...'")
        messages = [
            {"role": "system", "content": self.system_prompt},
            # TODO: Add conversation history here if conversation_id is used
            {"role": "user", "content": f"User Request: {text}nContext: {context or 'None'}"},
        ]

        try:
            completion = await self.client.chat.completions.create(
                model=settings.OPENAI_CHAT_MODEL,
                messages=messages,
                temperature=0.2, # Lower temp for more predictable JSON output
                max_tokens=1000, # Adjust as needed
                response_format={"type": "json_object"} # Force JSON output (GPT-4 Turbo+)
            )

            raw_response = completion.choices[0].message.content
            if not raw_response:
                 raise ValueError("LLM returned empty content.")

            log.debug(f"LLM Raw JSON Response: {raw_response}")
            # Parse the JSON string response
            interpretation = json.loads(raw_response)

            # Basic validation of the parsed structure
            if not all(k in interpretation for k in ["intent", "response_type", "response_payload"]):
                 raise ValueError("LLM JSON response missing required keys.")

            log.info(f"Interpretation successful: Intent='{interpretation.get('intent')}'")
            return interpretation

        except OpenAIError as e:
            log.error(f"OpenAI API error: {e.status_code} - {e.message}")
            raise Exception(f"LLM API Error: {e.message}") from e # Raise generic exception
        except (json.JSONDecodeError, ValueError, TypeError, Exception) as e:
             log.exception(f"Failed to interpret LLM response: {e}. Raw: '{raw_response if 'raw_response' in locals() else 'N/A'}'")
             raise Exception(f"LLM Interpretation Failed: {e}") from e

# --- Fábrica/Dependência ---
@lru_cache()
def get_llm_service() -> LLMService:
    return LLMService()

# Add imports
import json
from typing import Any, Dict, List, Optional
from abc import ABC, abstractmethod
from pydantic import BaseModel, Field

**(Continue for services/log_service.py, services/state_updater.py, routes, main.py...)**

This structure forms the backbone of LogLine V2. The core idea is that /actions and /gateway *both* culminate in calling log_service.record_event. This service then orchestrates the atomic log write, the synchronous state update, WebSocket broadcast, and background tasks.

Let me know when you're ready for the next set of files (log_service.py, state_updater.py, and the route implementations).

## Response:
Memória salva atualizada

Excelente decisão. O LogLine V2 que você está montando já tem uma fundação sólida e clara — e a arquitetura está coerente com os princípios de confiabilidade institucional, auditabilidade e evolução futura.

Quando quiser, posso continuar com os próximos arquivos essenciais:

*   `services/log_service.py` (registro e coordenação de estado)
*   `services/state_updater.py` (lógica por tipo de evento)
*   `routes/gateway.py` (NL)
*   `routes/actions.py` (estruturado)
*   `routes/query.py` e `routes/timeline.py`
*   `websocket/connection_manager.py` e `routes/websockets.py`
*   `main.py` com `lifespan`, routers e CORS/WebSocket/init

Quer começar agora por `log_service.py`?



---
Powered by [ChatGPT Exporter](https://www.chatgptexporter.com)