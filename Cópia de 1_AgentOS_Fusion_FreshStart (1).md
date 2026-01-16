Excelente\! Plano A confirmado, e abordagem de "Bulk Coding" por planos/etapas. Vamos gerar a estrutura inicial completa, porém limpa e focada, para o Backend e Frontend.

\*\*Plano 1: Estrutura Base e Conexões (Stubs)\*\*

\*\*Objetivo:\*\* Criar todos os arquivos necessários para o backend (\`promptos\_backend\`) e frontend (\`fusion\_app\`), com as configurações básicas, estruturas de API/WebSocket, e placeholders de lógica.

\---  
\*\*PARTE 1: Backend (\`promptos\_backend\`)\*\*  
\---

\*\*Estrutura de Pastas (Final \- Plano A):\*\*

\`\`\`  
promptos\_backend/  
├── app/  
│   ├── api/  
│   │   ├── endpoints/  
│   │   │   ├── \_\_init\_\_.py  
│   │   │   ├── auth.py         \# JWT Login  
│   │   │   ├── command.py      \# Endpoint principal do agente PromptOS  
│   │   │   ├── status.py       \# Endpoint de status  
│   │   │   ├── whatsapp.py     \# Endpoints para gateway WA (webhook, send, etc.)  
│   │   │   └── websocket.py    \# Endpoint WebSocket para FusionApp  
│   │   ├── \_\_init\_\_.py  
│   │   └── v1.py             \# Agregador de rotas v1  
│   ├── core/  
│   │   ├── \_\_init\_\_.py  
│   │   ├── config.py  
│   │   ├── logging\_config.py  
│   │   └── security.py  
│   ├── db/  
│   │   ├── \_\_init\_\_.py  
│   │   └── mongo\_client.py   \# Conexão e cliente MongoDB (Motor)  
│   │   └── schemas.py        \# (Opcional) Pydantic para validação de dados do Mongo  
│   ├── models/                 \# Pydantic para API Request/Response  
│   │   ├── \_\_init\_\_.py  
│   │   ├── api\_common.py     \# Modelos comuns (ex: StatusResponse)  
│   │   ├── auth.py           \# Modelos Token, TokenData  
│   │   ├── command.py        \# Modelos CommandRequest, CommandResponse  
│   │   └── whatsapp.py       \# Modelos WebhookPayload, SendMessage, Chat, Message etc.  
│   ├── services/  
│   │   ├── \_\_init\_\_.py  
│   │   ├── ai\_service.py     \# Interação com LLMs (OpenAI, Gemini) \-\> Será o AI SDK  
│   │   ├── whatsapp\_service.py \# Lógica para interagir com API Meta e DB WA  
│   │   └── mcp\_service.py      \# (Placeholder) Lógica para Model Context Protocol  
│   ├── tools/                  \# Ferramentas/Ações do Agente PromptOS  
│   │   ├── \_\_init\_\_.py  
│   │   └── basic\_actions.py  \# Stubs para sync\_env, push\_zip, etc.  
│   ├── worker/                 \# Tarefas assíncronas Celery  
│   │   ├── \_\_init\_\_.py  
│   │   ├── celery\_app.py     \# Configuração do Celery  
│   │   ├── tasks\_agent.py    \# Tarefas relacionadas ao processamento de comandos  
│   │   └── tasks\_whatsapp.py \# Tarefas relacionadas ao processamento/envio WA  
│   ├── websocket/              \# Lógica WebSocket  
│   │   ├── \_\_init\_\_.py  
│   │   └── connection\_manager.py  
│   ├── \_\_init\_\_.py  
│   └── main.py               \# Ponto de entrada FastAPI  
├── .env  
├── .env.example  
├── .gitignore  
├── Dockerfile  
├── docker-compose.yml  
├── requirements.txt  
└── README.md  
\`\`\`  
\*Self-Correction:\* Estrutura ajustada para clareza, separando tarefas Celery e adicionando schemas MongoDB/modelos API específicos. Renomeado \`tasks.py\` para \`tasks\_agent.py\` e adicionado \`tasks\_whatsapp.py\`. Adicionado \`websocket\` dir.

\---  
\*\*Código Backend \- Arquivos Principais (Plano 1: Stubs e Estrutura)\*\*  
\---

\*\*\`promptos\_backend/.env.example\`\*\*

\`\`\`dotenv  
\# Backend Configuration  
MONGODB\_URI="mongodb://localhost:27017/promptos\_db" \# URI de conexão MongoDB  
CELERY\_BROKER\_URL="redis://localhost:6379/0"       \# URL do Broker Redis para Celery  
CELERY\_RESULT\_BACKEND="redis://localhost:6379/1"    \# URL do Backend de Resultados Redis para Celery (DB diferente recomendado)

\# AI Services API Keys  
OPENAI\_API\_KEY="sk-..."  
GEMINI\_API\_KEY="AIza..." \# Optional

\# Security  
SECRET\_KEY="replace\_with\_a\_strong\_random\_32\_byte\_hex\_key" \# Para JWT  
ALGORITHM="HS256"  
ACCESS\_TOKEN\_EXPIRE\_MINUTES=60  
API\_KEY="your\_static\_api\_key\_for\_promptos" \# Chave para autenticação de API simples (usada no main.py exemplo)

\# Logging  
LOG\_LEVEL="INFO" \# DEBUG, INFO, WARNING, ERROR, CRITICAL

\# WhatsApp / Meta API (NECESSÁRIO PARA FUNCIONALIDADE WA)  
META\_APP\_SECRET="your\_meta\_app\_secret\_for\_webhook\_validation"  
META\_ACCESS\_TOKEN="your\_whatsapp\_business\_api\_access\_token"  
META\_PHONE\_NUMBER\_ID="your\_whatsapp\_phone\_number\_id"  
META\_VERIFY\_TOKEN="your\_custom\_verify\_token\_for\_webhook\_setup" \# Token que você define na Meta

\# Sentry (Opcional)  
SENTRY\_DSN="" \# Ex: "https://your\_key@your\_host/your\_project\_id"  
\`\`\`

\*\*\`promptos\_backend/.gitignore\`\*\* (Similar ao anterior, incluir \`.env\`, \`\_\_pycache\_\_\`, \`\*.pyc\`, \`.venv\`, etc.)

\`\`\`gitignore  
\# Environments  
.env  
.env.\*  
\!.env.example  
.venv  
env/  
venv/  
ENV/  
env.bak/  
venv.bak/

\# Python cache  
\_\_pycache\_\_/  
\*.py\[cod\]  
\*$py.class

\# Distribution / packaging  
build/  
dist/  
\*.egg-info/  
\*.egg

\# Logs  
\*.log  
logs/

\# OS generated files  
.DS\_Store  
Thumbs.db

\# IDEs / Editors  
.vscode/  
.idea/  
\*.swp  
\*\~

\# Runtime files  
celerybeat-schedule  
celerybeat.pid

\# Test outputs  
htmlcov/  
.pytest\_cache/  
.coverage  
\`\`\`

\*\*\`promptos\_backend/requirements.txt\`\*\*

\`\`\`txt  
fastapi\[all\]\>=0.110.0  
uvicorn\[standard\]\>=0.27.0  
motor\>=3.3.2 \# Async MongoDB driver  
celery\>=5.3.6  
redis\>=5.0.1 \# Broker/Backend for Celery  
flower\>=2.0.1 \# Optional: Celery monitoring UI  
python-dotenv\>=1.0.0  
pydantic-settings\>=2.1.0  
loguru\>=0.7.2  
openai\>=1.14.0  
google-generativeai\>=0.4.0 \# Optional  
python-jose\[cryptography\]\>=3.3.0 \# JWT  
passlib\[bcrypt\]\>=1.7.4 \# Password hashing  
httpx\>=0.26.0 \# Async HTTP requests (for Meta API, MCP)  
\# facebook-business \# Optional: SDK Oficial da Meta (pode ser complexo)  
\# requests \# If synchronous HTTP needed anywhere  
sentry-sdk\[fastapi\]\>=1.40.0 \# Optional: Error tracking  
\`\`\`

\*\*\`promptos\_backend/app/core/config.py\`\*\*

\`\`\`python  
from pydantic\_settings import BaseSettings, SettingsConfigDict  
from functools import lru\_cache  
import os  
from loguru import logger  
from pathlib import Path

def find\_dotenv\_path(filename='.env', raise\_error\_if\_not\_found=False, usecwd=False) \-\> str | None:  
    \# (Helper function find\_dotenv\_path from previous response remains the same)  
    if usecwd or '\_\_file\_\_' not in globals(): start\_dir \= Path.cwd()  
    else: start\_dir \= Path(\_\_file\_\_).resolve().parent  
    current\_dir \= start\_dir  
    for \_ in range(10):  
        env\_path \= current\_dir / filename  
        if env\_path.is\_file(): logger.debug(f"Found .env file at: {env\_path}"); return str(env\_path)  
        parent\_dir \= current\_dir.parent  
        if parent\_dir \== current\_dir: break  
        current\_dir \= parent\_dir  
    logger.warning(f"{filename} not found in parent directories of {start\_dir}.")  
    if raise\_error\_if\_not\_found: raise IOError(f'{filename} not found')  
    return None

class Settings(BaseSettings):  
    \# Core  
    PROJECT\_NAME: str \= "PromptOS Backend"  
    API\_V1\_STR: str \= "/api/v1"  
    LOG\_LEVEL: str \= "INFO"

    \# Database & Cache  
    MONGODB\_URI: str  
    CELERY\_BROKER\_URL: str  
    CELERY\_RESULT\_BACKEND: str

    \# AI Services  
    OPENAI\_API\_KEY: str  
    GEMINI\_API\_KEY: str | None \= None

    \# Security  
    SECRET\_KEY: str \# For JWT  
    ALGORITHM: str \= "HS256"  
    ACCESS\_TOKEN\_EXPIRE\_MINUTES: int \= 60  
    API\_KEY: str \# Static API Key for simple auth (used in main.py example)

    \# Meta / WhatsApp API Credentials  
    META\_APP\_SECRET: str | None \= None  
    META\_ACCESS\_TOKEN: str | None \= None  
    META\_PHONE\_NUMBER\_ID: str | None \= None  
    META\_VERIFY\_TOKEN: str | None \= None

    \# Sentry (Optional)  
    SENTRY\_DSN: str | None \= None

    \# Default Test User  
    DEFAULT\_TEST\_USERNAME: str \= "testuser"  
    DEFAULT\_TEST\_PASSWORD: str \= "testpassword"

    model\_config \= SettingsConfigDict(  
        env\_file=(find\_dotenv\_path('.env'), find\_dotenv\_path('.env.local')),  
        env\_file\_encoding='utf-8',  
        extra='ignore',  
        case\_sensitive=False, \# Env vars often uppercase  
    )

@lru\_cache()  
def get\_settings() \-\> Settings:  
    logger.info("Loading application settings...")  
    try:  
        settings\_instance \= Settings()  
        \# Basic validation  
        required\_vars \= \['MONGODB\_URI', 'CELERY\_BROKER\_URL', 'CELERY\_RESULT\_BACKEND', 'OPENAI\_API\_KEY', 'SECRET\_KEY', 'API\_KEY'\]  
        missing \= \[k for k in required\_vars if not getattr(settings\_instance, k)\]  
        if missing:  
            raise ValueError(f"Missing critical environment variables: {', '.join(missing)}")

        \# WhatsApp validation (log warning if sending/receiving WA is intended but keys missing)  
        wa\_keys \= \['META\_APP\_SECRET', 'META\_ACCESS\_TOKEN', 'META\_PHONE\_NUMBER\_ID', 'META\_VERIFY\_TOKEN'\]  
        missing\_wa \= \[k for k in wa\_keys if not getattr(settings\_instance, k)\]  
        if missing\_wa:  
            logger.warning(f"WhatsApp API keys missing ({', '.join(missing\_wa)}). WhatsApp functionality will be limited/disabled.")

        logger.info("Settings loaded successfully (sensitive values masked in detailed log).")  
        \# Avoid logging sensitive details here, do it in config loading if needed with masking  
        return settings\_instance  
    except Exception as e:  
        logger.critical(f"CRITICAL ERROR loading settings: {e}", exc\_info=True)  
        raise SystemExit(f"Failed to load critical settings: {e}")

settings \= get\_settings()  
\`\`\`

\*\*\`promptos\_backend/app/core/logging\_config.py\`\*\*

\`\`\`python  
import sys  
import logging  
from loguru import logger  
from app.core.config import settings \# Import the initialized settings instance  
import uuid  
import contextvars  
from typing import cast

\# Context variable for trace ID, initialized properly  
trace\_id\_var: contextvars.ContextVar\[str | None\] \= contextvars.ContextVar("trace\_id", default=None)

\# \--- Loguru Intercept Handler for Standard Logging \---  
class InterceptHandler(logging.Handler):  
     \# (Code for InterceptHandler remains the same as previous response)  
    def emit(self, record: logging.LogRecord):  
        try: level \= logger.level(record.levelname).name  
        except ValueError: level \= record.levelno  
        frame \= logging.currentframe(); depth \= 0  
        while frame and frame.f\_code.co\_filename \== logging.\_\_file\_\_:  
            frame \= frame.f\_back; depth \+= 1  
        if frame is None: frame \= logging.currentframe(); depth \= 0  
        trace\_id \= trace\_id\_var.get(); log\_context \= {"trace\_id": trace\_id or "NONE"}  
        logger.opt(depth=depth, exception=record.exc\_info, lazy=True).bind(\*\*log\_context).log(level, record.getMessage())

\# \--- Setup Function \---  
def setup\_logging():  
    """Configures Loguru to be the sole logging handler for the application."""  
    logger.info("Configuring Loguru logging...")  
    logging.basicConfig(handlers=\[InterceptHandler()\], level=0, force=True)  
    \# Configure Loguru sinks (remove default first)  
    logger.remove()  
    logger.add(  
        sys.stderr,  
        level=settings.LOG\_LEVEL.upper(),  
        format=(  
            "\<green\>{time:YYYY-MM-DD HH:mm:ss.SSS}\</green\> | "  
            "\<level\>{level: \<8}\</level\> | "  
            "\<cyan\>{name}:{function}:{line}\</cyan\> | "  
            "\<magenta\>TID:{extra\[trace\_id\]:\>12.12}\</magenta\> | " \# Pad/truncate TID  
            "\<level\>{message}\</level\>"  
        ),  
        enqueue=True,  
        backtrace=True,  
        diagnose=(settings.LOG\_LEVEL.upper() \== "DEBUG"),  
    )  
    \# Optional File Sink (Uncomment and configure if needed)  
    \# ... (file sink configuration) ...  
    logger.info(f"Loguru configured. Application log level set to: {settings.LOG\_LEVEL.upper()}")

\# \--- Middleware for FastAPI \---  
async def add\_trace\_id\_middleware(request, call\_next):  
    """Middleware to set and log trace ID for each request using contextvars."""  
    \# (Code for add\_trace\_id\_middleware remains the same as previous response)  
    request\_trace\_id \= request.headers.get("X-Request-ID") or str(uuid.uuid4())  
    token \= trace\_id\_var.set(request\_trace\_id)  
    with logger.contextualize(trace\_id=request\_trace\_id):  
        client\_host \= request.client.host if request.client else "unknown\_client"  
        logger.info(f"Request START: {request.method} {request.url.path} Client: {client\_host}")  
        start\_time \= datetime.now(timezone.utc)  
        try:  
            response \= await call\_next(request)  
            response.headers\["X-Trace-ID"\] \= request\_trace\_id  
            duration\_ms \= (datetime.now(timezone.utc) \- start\_time).total\_seconds() \* 1000  
            logger.info(f"Request END: {request.method} {request.url.path} Status: {response.status\_code} Duration: {duration\_ms:.2f}ms")  
            return response  
        except Exception as e:  
             duration\_ms \= (datetime.now(timezone.utc) \- start\_time).total\_seconds() \* 1000  
             logger.exception(f"Unhandled exception during request processing. Duration: {duration\_ms:.2f}ms")  
             raise e  
        finally:  
            trace\_id\_var.reset(token)  
\`\`\`

\*\*\`promptos\_backend/app/core/security.py\`\*\*

\`\`\`python  
\# (Code for security.py remains the same as previous response)  
\# Includes: TokenData, pwd\_context, oauth2\_scheme, Exceptions,  
\# verify\_password, get\_password\_hash, create\_access\_token,  
\# get\_current\_user\_from\_token, get\_current\_active\_user (placeholder), CurrentUser  
from datetime import datetime, timedelta, timezone  
from fastapi import Depends, HTTPException, status  
from fastapi.security import OAuth2PasswordBearer, OAuth2PasswordRequestForm  
from jose import JWTError, jwt  
from passlib.context import CryptContext  
from pydantic import ValidationError, BaseModel  
from typing import Annotated, Optional  
from loguru import logger  
from app.core.config import settings

class TokenData(BaseModel):  
    username: Optional\[str\] \= None  
pwd\_context \= CryptContext(schemes=\["bcrypt"\], deprecated="auto")  
oauth2\_scheme \= OAuth2PasswordBearer(tokenUrl=f"{settings.API\_V1\_STR}/auth/login")  
CredentialsException \= HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Could not validate credentials", headers={"WWW-Authenticate": "Bearer"})  
InactiveUserException \= HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Inactive user")  
PermissionException \= HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Operation not permitted")

def verify\_password(plain\_password: str, hashed\_password: str) \-\> bool:  
    try: return pwd\_context.verify(plain\_password, hashed\_password)  
    except Exception as e: logger.error(f"Error verifying password: {e}"); return False

def get\_password\_hash(password: str) \-\> str: return pwd\_context.hash(password)

def create\_access\_token(data: dict, expires\_delta: timedelta | None \= None) \-\> str:  
    to\_encode \= data.copy(); now \= datetime.now(timezone.utc)  
    if expires\_delta: expire \= now \+ expires\_delta  
    else: expire \= now \+ timedelta(minutes=settings.ACCESS\_TOKEN\_EXPIRE\_MINUTES)  
    to\_encode.update({"exp": expire, "iat": now, "nbf": now})  
    if "sub" not in to\_encode or not to\_encode\["sub"\]: logger.error("Attempted to create JWT token without 'sub' claim."); raise ValueError("Missing 'sub' claim in token data")  
    try: encoded\_jwt \= jwt.encode(to\_encode, settings.SECRET\_KEY, algorithm=settings.ALGORITHM); logger.debug(f"Created access token expiring at {expire.isoformat()} for subject: {to\_encode\['sub'\]}"); return encoded\_jwt  
    except Exception as e: logger.exception(f"Error encoding JWT token: {e}"); raise

async def get\_current\_user\_from\_token(token: Annotated\[str, Depends(oauth2\_scheme)\]) \-\> TokenData:  
    log \= logger.bind(service="Auth"); try: payload \= jwt.decode(token, settings.SECRET\_KEY, algorithms=\[settings.ALGORITHM\], options={"verify\_aud": False}); username: str | None \= payload.get("sub"); if username is None: log.warning("Token validation failed: missing 'sub' claim."); raise CredentialsException; token\_data \= TokenData(username=username); log.debug(f"Token validated successfully for user: {username}"); return token\_data  
    except jwt.ExpiredSignatureError: log.warning("Token validation failed: Signature has expired."); raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Token has expired", headers={"WWW-Authenticate": "Bearer error=\\"invalid\_token\\", error\_description=\\"The token has expired\\""})  
    except jwt.JWTClaimsError as e: log.warning(f"Token validation failed: Invalid claims \- {e}"); raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail=f"Invalid token claims: {e}", headers={"WWW-Authenticate": "Bearer error=\\"invalid\_token\\", error\_description=\\"Invalid claims\\""})  
    except JWTError as e: log.warning(f"JWT Error during token validation: {e}"); raise CredentialsException from e  
    except ValidationError as e: log.warning(f"Token data model validation error: {e}"); raise CredentialsException from e

async def get\_current\_active\_user(current\_user\_token\_data: Annotated\[TokenData, Depends(get\_current\_user\_from\_token)\]) \-\> TokenData:  
    username \= current\_user\_token\_data.username; log \= logger.bind(service="Auth", username=username); log.debug(f"Checking active status for user: {username}")  
    \# \--- Replace with actual DB User Lookup & Active Check \---  
    if username \== settings.DEFAULT\_TEST\_USERNAME: log.info(f"Authenticated active user (mock verification): {username}"); return current\_user\_token\_data  
    else: log.error(f"User '{username}' not found or inactive (mock verification)."); raise CredentialsException  
    \# \--- End Mock Implementation \---

CurrentUser \= Annotated\[TokenData, Depends(get\_current\_active\_user)\]  
\# Replace TokenData with actual User DB model type when implemented  
\`\`\`

\---  
\*\*\`project-c/app/db/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'db' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/db/mongo\_client.py\`\*\*

\`\`\`python  
from motor.motor\_asyncio import AsyncIOMotorClient, AsyncIOMotorDatabase  
from app.core.config import settings  
from loguru import logger  
from typing import Optional

\_mongo\_client: Optional\[AsyncIOMotorClient\] \= None  
\_mongo\_db: Optional\[AsyncIOMotorDatabase\] \= None

async def connect\_to\_mongo():  
    """Establishes connection to MongoDB."""  
    global \_mongo\_client, \_mongo\_db  
    if \_mongo\_client and \_mongo\_db:  
        logger.debug("MongoDB connection already established.")  
        return

    logger.info(f"Connecting to MongoDB at {settings.MONGODB\_URI}...")  
    try:  
        \_mongo\_client \= motor.motor\_asyncio.AsyncIOMotorClient(  
            settings.MONGODB\_URI,  
            uuidRepresentation='standard' \# Recommended setting  
            \# Add other connection options if needed (e.g., TLS/SSL)  
            \# tls=True,  
            \# tlsCAFile='/path/to/ca.pem',  
        )  
        \# Extract DB name from URI or use a default  
        db\_name \= settings.MONGODB\_URI.split('/')\[-1\].split('?')\[0\] \# Basic parsing  
        if not db\_name:  
            db\_name \= "promptos\_db" \# Fallback DB name  
            logger.warning(f"Could not parse DB name from URI, using default: {db\_name}")

        \_mongo\_db \= \_mongo\_client\[db\_name\]

        \# Verify connection  
        await \_mongo\_client.admin.command('ping')  
        logger.success(f"MongoDB connection successful to database '{db\_name}'.")  
    except Exception as e:  
        logger.critical(f"FATAL: Failed to connect to MongoDB: {e}", exc\_info=True)  
        \_mongo\_client \= None  
        \_mongo\_db \= None  
        raise SystemExit(f"MongoDB connection failed: {e}")

async def close\_mongo\_connection():  
    """Closes the MongoDB connection."""  
    global \_mongo\_client, \_mongo\_db  
    if \_mongo\_client:  
        logger.info("Closing MongoDB connection...")  
        \_mongo\_client.close()  
        \_mongo\_client \= None  
        \_mongo\_db \= None  
        logger.info("MongoDB connection closed.")

def get\_database() \-\> AsyncIOMotorDatabase:  
    """Returns the application's MongoDB database instance."""  
    if \_mongo\_db is None:  
        \# This should ideally not happen if connect\_to\_mongo is called on startup  
        logger.error("MongoDB database instance is not available. Ensure connect\_to\_mongo was called.")  
        raise RuntimeError("Database not connected")  
    return \_mongo\_db

\# Example usage within an endpoint:  
\# from app.db.mongo\_client import get\_database  
\# async def my\_endpoint():  
\#     db \= get\_database()  
\#     result \= await db.my\_collection.find\_one({"\_id": "some\_id"})  
\#     ...  
\`\`\`

\---  
\*\*\`project-c/app/db/schemas.py\`\*\* (Optional \- Example)

\`\`\`python  
from pydantic import BaseModel, Field, validator  
from datetime import datetime  
from typing import List, Dict, Any, Optional

\# Example Pydantic schema for MongoDB documents if complex validation is needed  
\# Often, validation happens at the API layer (app/models) before DB insertion.  
\# These can be useful for structuring data \*retrieved\* from Mongo.

class MongoBase(BaseModel):  
    id: str \= Field(..., alias="\_id") \# Map \_id field

class WhatsAppMessageDoc(MongoBase):  
    chat\_id: str  
    sender\_id: str  
    recipient\_id: str  
    content: str  
    type: str  
    timestamp: datetime  
    status: str  
    metadata: Optional\[Dict\[str, Any\]\] \= None  
    createdAt: datetime \= Field(..., alias="createdAt")

    class Config:  
        populate\_by\_name \= True \# Use alias for populating from DB doc  
        allow\_population\_by\_field\_name \= True \# Allow using alias  
        json\_encoders \= { \# Ensure datetime is serialized correctly if needed  
            datetime: lambda dt: dt.isoformat()  
        }

class WhatsAppChatDoc(MongoBase):  
    contact\_id: str  
    contact\_name: Optional\[str\] \= None  
    status: str \# e.g., open, closed, archived  
    mode: str \# e.g., human, agent  
    last\_message\_ts: Optional\[datetime\] \= None  
    unread\_count: int \= 0  
    created\_at: datetime  
    last\_interaction\_at: Optional\[datetime\] \= None

    class Config:  
         populate\_by\_name \= True  
         allow\_population\_by\_field\_name \= True  
         json\_encoders \= { datetime: lambda dt: dt.isoformat() }

\# Add other schemas as needed  
\`\`\`

\---  
\*\*\`project-c/app/models/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'models' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/models/api\_common.py\`\*\* (New File)

\`\`\`python  
from pydantic import BaseModel

class StatusResponse(BaseModel):  
    """Generic status response model."""  
    status: str  
    message: str | None \= None

class DetailResponse(BaseModel):  
    """Generic detail response for errors."""  
    detail: str  
\`\`\`

\---  
\*\*\`project-c/app/models/auth.py\`\*\*

\`\`\`python  
from pydantic import BaseModel  
from typing import Optional

class Token(BaseModel):  
    """Schema for the JWT access token response."""  
    access\_token: str  
    token\_type: str \= "bearer"

class TokenData(BaseModel):  
    """Schema for data encoded within the JWT token (payload)."""  
    username: Optional\[str\] \= None  
    \# Add other fields like user\_id, scopes if needed  
\`\`\`

\---  
\*\*\`project-c/app/models/command.py\`\*\* (New File)

\`\`\`python  
from pydantic import BaseModel, Field, ConfigDict  
from typing import Optional, Dict, Any

class CommandRequest(BaseModel):  
    """Schema for sending a command to the PromptOS agent."""  
    prompt: str \= Field(..., min\_length=1, description="The natural language command for the agent")  
    \# Optional context or parameters for the command  
    context: Optional\[Dict\[str, Any\]\] \= Field(None, description="Additional context for the command execution")  
    \# Optional: specify user initiating command if different from auth token  
    user\_id: Optional\[str\] \= None

    model\_config \= ConfigDict(  
        extra='forbid',  
        json\_schema\_extra={  
            "example": {  
                "prompt": "Generate a monthly sales report for tenant 'abc-corp'.",  
                "context": {"month": "2024-03", "format": "pdf"},  
                "user\_id": "user\_requesting\_report"  
            }  
        }  
    )

class CommandResponse(BaseModel):  
    """Schema for the response after executing a command."""  
    status: str \= Field(..., description="Status of the command execution (e.g., 'completed', 'failed', 'executing')")  
    message: str \= Field(..., description="A summary message or result of the command")  
    details: Optional\[Dict\[str, Any\]\] \= Field(None, description="Optional dictionary with detailed results or logs")  
    job\_id: Optional\[str\] \= Field(None, description="Celery Job ID if the task is running asynchronously")

    model\_config \= ConfigDict(  
         json\_schema\_extra={  
            "example": {  
                "status": "completed",  
                "message": "Monthly sales report generated successfully.",  
                "details": {"report\_url": "/path/to/report.pdf", "records\_processed": 150},  
                "job\_id": None  
            }  
        }  
    )  
\`\`\`

\---  
\*\*\`project-c/app/models/whatsapp.py\`\*\* (New File)

\`\`\`python  
from pydantic import BaseModel, Field, field\_validator, ConfigDict  
from typing import List, Optional, Dict, Any, Union  
from datetime import datetime

\# \--- Models for Meta Webhook Payload \---  
\# These models help validate the complex structure received from Meta

class WhatsAppWebhookText(BaseModel):  
    body: str

class WhatsAppWebhookMedia(BaseModel):  
    id: str \# Media ID  
    mime\_type: str  
    sha256: Optional\[str\] \= None  
    caption: Optional\[str\] \= None  
    filename: Optional\[str\] \= None

class WhatsAppWebhookLocation(BaseModel):  
    latitude: float  
    longitude: float  
    name: Optional\[str\] \= None  
    address: Optional\[str\] \= None

class WhatsAppWebhookContactProfile(BaseModel):  
    name: str

class WhatsAppWebhookContact(BaseModel):  
    profile: WhatsAppWebhookContactProfile  
    wa\_id: str \# User's WhatsApp ID (phone number)

class WhatsAppWebhookMessageContext(BaseModel):  
    from\_number: Optional\[str\] \= Field(None, alias="from")  
    id: Optional\[str\] \= None \# ID of the message being replied to

class WhatsAppWebhookMessage(BaseModel):  
    id: str \# WAMI (WhatsApp Message ID)  
    from\_number: str \= Field(..., alias="from") \# Sender's WA ID  
    timestamp: str \# Unix timestamp as string  
    type: str \# e.g., text, image, audio, document, location, contacts, sticker, reaction, unsupported  
    text: Optional\[WhatsAppWebhookText\] \= None  
    image: Optional\[WhatsAppWebhookMedia\] \= None  
    audio: Optional\[WhatsAppWebhookMedia\] \= None  
    document: Optional\[WhatsAppWebhookMedia\] \= None  
    location: Optional\[WhatsAppWebhookLocation\] \= None  
    \# Add other types as needed (contacts, sticker, reaction, etc.)  
    context: Optional\[WhatsAppWebhookMessageContext\] \= None \# Info if it's a reply

class WhatsAppWebhookStatus(BaseModel):  
    id: str \# WAMI of the message whose status updated  
    recipient\_id: str \# User who received the message  
    status: str \# e.g., sent, delivered, read, failed  
    timestamp: str \# Unix timestamp as string  
    \# Optional: conversation, pricing, errors

class WhatsAppWebhookValue(BaseModel):  
    messaging\_product: str  
    metadata: Dict\[str, Any\] \# Includes display\_phone\_number, phone\_number\_id  
    contacts: Optional\[List\[WhatsAppWebhookContact\]\] \= None \# Included with messages  
    messages: Optional\[List\[WhatsAppWebhookMessage\]\] \= None  
    statuses: Optional\[List\[WhatsAppWebhookStatus\]\] \= None \# For status updates

class WhatsAppWebhookChange(BaseModel):  
    value: WhatsAppWebhookValue  
    field: str \# Should be 'messages'

class WhatsAppWebhookEntry(BaseModel):  
    id: str \# WhatsApp Business Account ID  
    changes: List\[WhatsAppWebhookChange\]

class WhatsAppWebhookPayload(BaseModel):  
    object: str \# Should be 'whatsapp\_business\_account'  
    entry: List\[WhatsAppWebhookEntry\]

\# \--- Models for API Endpoints \---

class SendMessagePayload(BaseModel):  
    """Schema for sending a message via the /whatsapp/send endpoint."""  
    recipient\_wa\_id: str \= Field(..., description="Recipient's WhatsApp ID (phone number without '+')")  
    content: str \= Field(..., min\_length=1, description="Text content of the message")  
    type: str \= Field(default="text", description="Currently only 'text' is supported via this simple payload")  
    \# Add fields for media if needed: media\_id: str | None \= None

    model\_config \= ConfigDict(json\_schema\_extra={"example": {"recipient\_wa\_id": "15551234567", "content": "Your order has shipped\!"}})

class SendMessageResponse(BaseModel):  
    """Schema for the response after attempting to send a message."""  
    status: str \# e.g., "queued", "failed"  
    message\_id: Optional\[str\] \= None \# WAMI if sent/queued successfully by Meta API (might not be available immediately)  
    details: Optional\[str\] \= None

class ChatModePayload(BaseModel):  
    """Schema for updating the agent/human mode of a chat."""  
    mode: str \= Field(..., description="Set mode to 'human' or 'agent'")

    @field\_validator('mode')  
    @classmethod  
    def mode\_must\_be\_valid(cls, v: str):  
        if v not in \['human', 'agent'\]:  
            raise ValueError("Mode must be either 'human' or 'agent'")  
        return v

class ChatModeResponse(BaseModel):  
    """Schema for response after updating chat mode."""  
    chat\_id: str  
    new\_mode: str  
    status: str

\# \--- Models for Retrieving Data \---  
\# Reusing models from app.models.message might be complex due to different sources/fields  
\# Defining specific ones for WA might be clearer

class WhatsAppMessageAPI(BaseModel):  
    """Schema for representing a WA message in API responses."""  
    id: str \= Field(..., alias="\_id") \# Map from MongoDB \_id (which is WAMI)  
    chat\_id: str  
    sender\_id: str  
    recipient\_id: str  
    content: str  
    type: str  
    timestamp: datetime  
    status: Optional\[str\] \= None \# sent, delivered, read, failed, received  
    \# Include relevant parts of metadata or processing\_metadata if needed  
    contact\_name: Optional\[str\] \= Field(None, validation\_alias="metadata.contact\_name") \# Example accessing nested field

    model\_config \= ConfigDict(  
        from\_attributes=True,  
        populate\_by\_name=True,  
        json\_encoders={ datetime: lambda dt: dt.isoformat() } \# Ensure ISO format  
    )

class WhatsAppChatAPI(BaseModel):  
    """Schema for representing a WA chat list item in API responses."""  
    id: str \= Field(..., alias="\_id") \# Map from MongoDB \_id (which is chat\_id/sender\_id)  
    contact\_id: str  
    contact\_name: Optional\[str\] \= None  
    mode: str  
    status: str \# open, closed  
    last\_message\_ts: Optional\[datetime\] \= None  
    unread\_count: int \= 0

    model\_config \= ConfigDict(  
        from\_attributes=True,  
        populate\_by\_name=True,  
        json\_encoders={ datetime: lambda dt: dt.isoformat() }  
    )  
\`\`\`

\---  
\*\*\`project-c/app/schemas/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# This file makes the 'schemas' directory a Python package.  
\# It can be empty or import specific schemas for easier access.

\# from .message import MessageProcessingResult \# Example import  
\# from .whatsapp import ... \# Example import  
\`\`\`

\---  
\*\*\`project-c/app/schemas/message.py\`\*\*

\`\`\`python  
from pydantic import BaseModel  
from typing import Optional, List

class MessageProcessingResult(BaseModel):  
    """  
    Schema representing the outcome of the asynchronous message processing task  
    (potentially used internally or returned by status endpoints).  
    """  
    status: str \# e.g., "success", "error", "in\_progress"  
    message\_id: str  
    intent: Optional\[str\] \= None  
    flags: List\[str\] \= \[\]  
    response\_message\_id: Optional\[str\] \= None  
    error\_reason: Optional\[str\] \= None \# Include if status is "error"  
\`\`\`

\---  
\*\*\`project-c/app/services/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'services' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/services/ai\_service.py\`\*\*

\`\`\`python  
import asyncio \# Added for sleep placeholder  
from openai import AsyncOpenAI, OpenAIError  
from google.generativeai import GenerativeModel, configure as configure\_google\_ai \# Renamed to avoid conflict  
from google.generativeai.types import GenerationConfig, HarmCategory, HarmBlockThreshold, GenerateContentResponse, Content, Part  
from app.core.config import settings  
from loguru import logger  
from typing import List, Dict, Union, AsyncGenerator, cast  
from app.core.logging\_config import trace\_id\_var \# Import trace ID

\# \--- Initialize Clients \---  
aclient\_openai: AsyncOpenAI | None \= None  
if settings.OPENAI\_API\_KEY:  
    try:  
        aclient\_openai \= AsyncOpenAI(api\_key=settings.OPENAI\_API\_KEY, max\_retries=2, timeout=45.0) \# Increased timeout  
        logger.info('\[AI Service\] Async OpenAI client initialized.')  
    except Exception as e:  
        logger.error(f'\[AI Service\] Failed to initialize OpenAI client: {e}')  
else:  
    logger.warning('\[AI Service\] OPENAI\_API\_KEY not found. OpenAI features disabled.')

gemini\_model: GenerativeModel | None \= None  
if settings.GEMINI\_API\_KEY:  
    try:  
        configure\_google\_ai(api\_key=settings.GEMINI\_API\_KEY)  
        gemini\_model\_name \= getattr(settings, 'GEMINI\_MODEL', "gemini-1.5-flash-latest")  
        gemini\_model \= GenerativeModel(gemini\_model\_name)  
        logger.info(f'\[AI Service\] Google Gemini client initialized with model {gemini\_model\_name}.')  
    except Exception as e:  
        logger.error(f'\[AI Service\] Failed to initialize Google Gemini client: {e}')  
else:  
    logger.warning('\[AI Service\] GEMINI\_API\_KEY not found. Gemini features disabled.')

\# Default Safety Settings for Gemini  
gemini\_safety\_settings\_default \= \[  
    { "category": HarmCategory.HARM\_CATEGORY\_HARASSMENT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE },  
    { "category": HarmCategory.HARM\_CATEGORY\_HATE\_SPEECH, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE },  
    { "category": HarmCategory.HARM\_CATEGORY\_SEXUALLY\_EXPLICIT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE },  
    { "category": HarmCategory.HARM\_CATEGORY\_DANGEROUS\_CONTENT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE },  
\]  
\# Default Generation Config for Gemini  
gemini\_generation\_config\_default \= GenerationConfig(temperature=0.7)

\# \--- Types \---  
OpenAIMessage \= Dict\[str, str\] \# {"role": "user" | "assistant" | "system", "content": "..."}

\# \--- Conversion Helper \---  
def convert\_openai\_to\_gemini(messages: List\[OpenAIMessage\]) \-\> List\[Content\]:  
    \# (Conversion logic remains the same as previous response)  
    \# Handles merging consecutive roles and basic system prompt conversion  
    gemini\_messages: List\[Content\] \= \[\]  
    if not messages: return gemini\_messages  
    current\_role \= None; current\_parts: List\[Part\] \= \[\]  
    for msg in messages:  
        role \= msg.get("role"); content \= msg.get("content", ""); gemini\_role \= "model" if role \== "assistant" else "user"  
        if role \== "system":  
            if gemini\_messages and gemini\_messages\[0\].get("role") \== "user": gemini\_messages\[0\]\['parts'\]\[0\]\['text'\] \= f"System Instructions: {content}\\n\\nUser Message: {gemini\_messages\[0\]\['parts'\]\[0\]\['text'\]}"  
            elif len(messages) \> 1 and messages\[1\].get("role") \== "user":  
                if current\_role \== "user": current\_parts.append(Part(text=f"\\n\[System Note: {content}\]"))  
                else:  
                    if current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
                    current\_role \= "user"; current\_parts \= \[Part(text=f"\[System Note: {content}\]")\]  
            else:  
                if current\_role \== "user": current\_parts.append(Part(text=f"\\n\[System Note: {content}\]"))  
                else:  
                    if current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
                    current\_role \= "user"; current\_parts \= \[Part(text=f"\[System Note: {content}\]")\]  
            continue  
        if current\_role \== gemini\_role: current\_parts.append(Part(text=content))  
        else:  
            if current\_role and current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
            current\_role \= gemini\_role; current\_parts \= \[Part(text=content)\]  
    if current\_role and current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
    return gemini\_messages

\# \--- Main AI Service Functions \---  
async def generate\_chat\_response(  
    messages: List\[OpenAIMessage\],  
    use\_gemini\_fallback: bool \= True,  
    stream: bool \= False,  
    model\_override: Optional\[str\] \= None \# Allow specifying model per call  
) \-\> Union\[str, AsyncGenerator\[str, None\]\]:  
    """Generates chat response using OpenAI or Gemini, with fallback and streaming."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="AI\_Service")

    if not messages:  
        log.warning("generate\_chat\_response called with empty messages.")  
        async def empty\_gen(): yield "" \# Return empty async generator if streaming  
        return empty\_gen() if stream else ""

    \# Determine models to use  
    openai\_model\_to\_use \= model\_override if model\_override and provider\_can\_use(aclient\_openai) else settings.EMBEDDING\_MODEL \# Use default chat model  
    gemini\_model\_instance \= gemini\_model \# Use configured instance

    primary\_provider \= 'openai' if aclient\_openai else 'gemini'  
    secondary\_provider \= 'gemini' if primary\_provider \== 'openai' else 'openai'  
    provider\_used \= primary\_provider

    log.info(f"Attempting chat completion. Primary: {primary\_provider}, Fallback: {use\_gemini\_fallback}, Stream: {stream}, Model: {openai\_model\_to\_use if primary\_provider=='openai' else 'Gemini'}")

    try:  
        \# \--- Attempt Primary Provider \---  
        if provider\_used \== 'openai' and aclient\_openai:  
            log.debug(f"Using OpenAI model: {openai\_model\_to\_use}")  
            if stream:  
                \# (OpenAI Streaming Logic \- same as previous response)  
                response\_stream \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7, stream=True)  
                log.info("OpenAI stream initiated."); return \_openai\_stream\_processor(response\_stream, log)  
            else:  
                completion \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7)  
                result \= completion.choices\[0\].message.content  
                if result: log.info("OpenAI chat completion successful."); return result  
                else: log.warning("OpenAI returned empty content."); raise ValueError("OpenAI empty content")

        elif provider\_used \== 'gemini' and gemini\_model\_instance:  
            log.debug(f"Using Gemini model: {gemini\_model\_instance.model\_name}")  
            gemini\_messages \= convert\_openai\_to\_gemini(messages)  
            if not gemini\_messages: raise ValueError("Failed to convert messages to Gemini format.")  
            if stream:  
                \# (Gemini Streaming Logic \- same as previous response)  
                response\_stream \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, stream=True, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default)  
                log.info("Gemini stream initiated."); return \_gemini\_stream\_processor(response\_stream, log, provider\_used)  
            else:  
                \# (Gemini Non-Streaming Logic \- same as previous response)  
                response \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default)  
                if not response.candidates or not response.candidates\[0\].content.parts: block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty'); log.error(f"Gemini response blocked/empty. Reason: {block\_reason}"); raise ValueError(f"Gemini response blocked/empty. Reason: {block\_reason}")  
                result \= "".join(part.text for part in response.candidates\[0\].content.parts if hasattr(part, 'text') and part.text)  
                if result: log.info("Gemini chat completion successful."); return result  
                else: log.warning("Gemini returned empty text content."); raise ValueError("Gemini empty text")  
        else:  
             raise RuntimeError(f"Primary AI provider '{provider\_used}' is not configured or available.")

    except Exception as e\_primary:  
        log.error(f"Primary provider ({provider\_used}) failed: {e\_primary}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG") \# More detail on DEBUG  
        if not use\_gemini\_fallback or secondary\_provider \== primary\_provider:  
            \# No fallback configured or possible  
            error\_msg \= f"Primary provider failed: {e\_primary}"  
            if stream: async def err\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_msg}\]"; return err\_gen()  
            else: raise e\_primary \# Reraise original

        \# \--- Attempt Fallback Provider \---  
        provider\_used \= secondary\_provider  
        log.warning(f"Falling back to {provider\_used}...")  
        try:  
            if provider\_used \== 'openai' and aclient\_openai:  
                log.debug(f"Fallback: Using OpenAI model: {openai\_model\_to\_use}")  
                if stream:  
                    \# (OpenAI Fallback Streaming Logic \- same as primary)  
                    response\_stream \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7, stream=True)  
                    log.info("Fallback OpenAI stream initiated."); return \_openai\_stream\_processor(response\_stream, log, is\_fallback=True)  
                else:  
                    \# (OpenAI Fallback Non-Streaming Logic \- same as primary)  
                    completion \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7)  
                    result \= completion.choices\[0\].message.content  
                    if result: log.info("Fallback OpenAI successful."); return result  
                    else: raise ValueError("Fallback OpenAI returned empty content.")

            elif provider\_used \== 'gemini' and gemini\_model\_instance:  
                log.debug(f"Fallback: Using Gemini model: {gemini\_model\_instance.model\_name}")  
                gemini\_messages \= convert\_openai\_to\_gemini(messages)  
                if not gemini\_messages: raise ValueError("Failed to convert messages for Gemini fallback.")  
                if stream:  
                    \# (Gemini Fallback Streaming Logic \- same as primary)  
                    response\_stream \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, stream=True, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default)  
                    log.info("Fallback Gemini stream initiated."); return \_gemini\_stream\_processor(response\_stream, log, provider\_used, is\_fallback=True)  
                else:  
                    \# (Gemini Fallback Non-Streaming Logic \- same as primary)  
                    response \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default)  
                    if not response.candidates or not response.candidates\[0\].content.parts: block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty'); log.error(f"Fallback Gemini response blocked/empty. Reason: {block\_reason}"); raise ValueError(f"Fallback Gemini blocked/empty. Reason: {block\_reason}")  
                    result \= "".join(part.text for part in response.candidates\[0\].content.parts if hasattr(part, 'text') and part.text)  
                    if result: log.info("Fallback Gemini successful."); return result  
                    else: raise ValueError("Fallback Gemini returned empty content.")  
            else:  
                raise RuntimeError(f"Fallback AI provider '{provider\_used}' is not configured or available.")

        except Exception as e\_fallback:  
            log.error(f"Fallback provider ({provider\_used}) also failed: {e\_fallback}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")  
            error\_message \= f"All AI providers failed. Primary ({primary\_provider}): {e\_primary}. Fallback ({provider\_used}): {e\_fallback}"  
            if stream:  
                 async def both\_fail\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_message}\]"  
                 return both\_fail\_gen()  
            else:  
                raise RuntimeError(error\_message) from e\_fallback \# Raise combined or fallback error

\# \--- Helper: Check provider availability \---  
def provider\_can\_use(client\_instance) \-\> bool:  
    return client\_instance is not None

\# \--- Helper: Stream Processors \---  
async def \_openai\_stream\_processor(stream: AsyncGenerator, log: logger, is\_fallback: bool \= False) \-\> AsyncGenerator\[str, None\]:  
    """Processes OpenAI stream chunks."""  
    fb\_prefix \= "(FB) " if is\_fallback else ""  
    chunk\_count \= 0  
    try:  
        async for chunk in stream:  
            content \= chunk.choices\[0\].delta.content  
            if content:  
                chunk\_count \+= 1  
                yield content  
        log.info(f"{fb\_prefix}OpenAI stream finished successfully ({chunk\_count} chunks).")  
    except Exception as e\_stream:  
         log.error(f"Error during {fb\_prefix}OpenAI stream processing: {e\_stream}", exc\_info=True)  
         yield f"\\n\[STREAM\_ERROR{'(FB)' if is\_fallback else ''}: OpenAI failed: {e\_stream}\]"

async def \_gemini\_stream\_processor(stream: AsyncGenerator, log: logger, provider\_name: str, is\_fallback: bool \= False) \-\> AsyncGenerator\[str, None\]:  
    """Processes Gemini stream chunks."""  
    fb\_prefix \= "(FB) " if is\_fallback else ""  
    chunk\_count \= 0  
    try:  
         async for chunk in stream:  
            if not hasattr(chunk, 'text') or chunk.text is None:  
                 block\_reason \= getattr(getattr(chunk, 'prompt\_feedback', None), 'block\_reason', 'Unknown')  
                 log.warning(f"Gemini {fb\_prefix}stream chunk blocked/empty. Reason: {block\_reason}")  
                 continue  
            chunk\_count \+= 1  
            yield chunk.text  
    except Exception as e\_stream\_gm:  
        log.error(f"Error during Gemini {fb\_prefix}stream processing: {e\_stream\_gm}", exc\_info=True)  
        yield f"\\n\[STREAM\_ERROR{'(FB)' if is\_fallback else ''}: Gemini failed: {e\_stream\_gm}\]"  
    finally:  
        log.info(f"Gemini {fb\_prefix}stream finished ({chunk\_count} chunks).")

\`\`\`

\---  
\*\*\`project-c/app/services/embedding\_service.py\`\*\*

\`\`\`python  
from openai import AsyncOpenAI, OpenAIError  
from app.core.config import settings  
from loguru import logger  
from typing import List, Optional  
from app.core.logging\_config import trace\_id\_var \# Import trace ID

\# Initialize OpenAI client specifically for embeddings  
aclient\_embedding: AsyncOpenAI | None \= None  
if settings.OPENAI\_API\_KEY:  
    try:  
        aclient\_embedding \= AsyncOpenAI(api\_key=settings.OPENAI\_API\_KEY, max\_retries=3, timeout=20.0) \# Adjusted retries/timeout  
        logger.info(f'\[Embedding Service\] Async OpenAI client initialized for model {settings.EMBEDDING\_MODEL}.')  
    except Exception as e:  
        logger.error(f'\[Embedding Service\] Failed to initialize OpenAI client: {e}')  
else:  
    logger.warning('\[Embedding Service\] OPENAI\_API\_KEY not found. Embedding generation disabled.')

async def generate\_embedding(text: str) \-\> Optional\[List\[float\]\]:  
    """  
    Generates a vector embedding for the given text using the configured OpenAI model.

    Args:  
        text: The input text string.

    Returns:  
        A list of floats representing the embedding, or None if generation fails.  
    """  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="Embedding\_Service") \# Bind trace ID

    if not aclient\_embedding:  
        log.error("OpenAI client not available for embedding generation.")  
        return None

    if not text or not isinstance(text, str):  
        log.warning("generate\_embedding called with invalid or empty input.")  
        return None

    \# Clean and potentially truncate text  
    text\_to\_embed \= text.strip().replace("\\n", " ") \# API recommendation  
    if not text\_to\_embed:  
        log.warning("Text became empty after stripping/cleaning, cannot generate embedding.")  
        return None

    \# TODO: Implement robust truncation based on token limits if necessary  
    \# max\_tokens \= 8191 \# e.g., for text-embedding-ada-002  
    \# if len(text\_to\_embed) \> max\_tokens \* 4: \# Rough estimate  
    \#     text\_to\_embed \= text\_to\_embed\[:max\_tokens\*4\] \# Crude truncation  
    \#     log.warning("Input text crudely truncated for embedding model limit.")

    log.info(f"Generating embedding for text (len: {len(text\_to\_embed)}, start: '{text\_to\_embed\[:50\]}...') using model {settings.EMBEDDING\_MODEL}")

    try:  
        response \= await aclient\_embedding.embeddings.create(  
            input=\[text\_to\_embed\], \# API requires a list  
            model=settings.EMBEDDING\_MODEL,  
            \# Specify dimensions ONLY if using a model that supports it (like text-embedding-3-small/large)  
            \# and you want FEWER dimensions than the default for that model.  
            \# dimensions=settings.EMBEDDING\_DIMENSIONS \# Uncomment ONLY if reducing dimensions  
        )

        if not response.data or not response.data\[0\].embedding:  
            log.error("OpenAI embedding response missing data or embedding vector.")  
            return None

        embedding \= response.data\[0\].embedding  
        actual\_dimensions \= len(embedding)

        \# Validate dimensions ONLY if you DID NOT specify dimensions in the request  
        \# If you requested specific dimensions, trust the API or handle its error  
        if not hasattr(settings, 'REQUESTED\_EMBEDDING\_DIMENSIONS'): \# Example check  
             if actual\_dimensions \!= settings.EMBEDDING\_DIMENSIONS:  
                 log.error(f"CRITICAL: Generated embedding dimension ({actual\_dimensions}) MUST match configured dimension ({settings.EMBEDDING\_DIMENSIONS}) for pgvector index. Aborting.")  
                 \# This is critical for pgvector indexes that require fixed dimensions.  
                 \# If the model \*always\* returns a fixed size (like 1536 for ada-002), this check might be less vital  
                 \# but good for catching config errors.  
                 return None \# Or raise an exception

        log.success(f"Embedding generated successfully. Dimension: {actual\_dimensions}")  
        return embedding

    except OpenAIError as e:  
        log.error(f"OpenAI API error during embedding generation: Status={e.status\_code} Message={e.message} Type={e.type}", exc\_info=True)  
        return None  
    except Exception as e:  
        log.exception(f"Unexpected error generating embedding: {e}")  
        return None

\`\`\`

\---  
\*\*\`project-c/app/services/transcription\_service.py\`\*\*

\`\`\`python  
from app.core.config import settings  
from loguru import logger  
import asyncio  
from typing import Optional  
from openai import AsyncOpenAI, OpenAIError \# Import OpenAI classes  
\# Import client from ai\_service to reuse connection  
from app.services.ai\_service import aclient\_openai  
from app.core.logging\_config import trace\_id\_var \# Import trace ID context var

async def transcribe\_audio(audio\_data: bytes, filename: str \= "audio.opus") \-\> Optional\[str\]:  
     """  
     Transcribes audio data using OpenAI Whisper API.

     Args:  
         audio\_data: The raw audio data in bytes (e.g., MP3, MP4, MPEG, MPGA, M4A, WAV, WEBM, OGG).  
         filename: A filename including the correct extension (e.g., audio.mp3, recording.wav).  
                   The extension is crucial for Whisper to identify the format.

     Returns:  
         The transcribed text as a string, or None if transcription fails.  
     """  
     log \= logger.bind(trace\_id=trace\_id\_var.get(), service="Transcription\_Service") \# Bind trace ID

     if not aclient\_openai:  
         log.error("OpenAI client not available for transcription.")  
         return None

     if not audio\_data or not isinstance(audio\_data, bytes) or len(audio\_data) \< 100: \# Basic size check  
         log.warning(f"transcribe\_audio called with invalid or empty audio data (size: {len(audio\_data)} bytes).")  
         return None

     log.info(f"Attempting transcription for audio file hint '{filename}' (size: {len(audio\_data)} bytes)...")

     try:  
         \# Pass audio data as a file-like object tuple: (filename, file\_bytes)  
         \# Whisper determines format from extension or content.  
         response \= await aclient\_openai.audio.transcriptions.create(  
             model="whisper-1", \# Use the desired Whisper model  
             file=(filename, audio\_data), \# Pass as tuple  
             \# language="pt", \# Optional: Specify language ISO-639-1 code if known  
             \# response\_format="text", \# Get plain text directly (less info than json)  
             \# prompt="Hints about expected content or names", \# Optional prompt  
             \# temperature=0, \# Optional: Lower temp for less hallucination  
         )

         \# If response\_format is default 'json', access text via response.text  
         \# If response\_format is 'text', the response \*is\* the text string.  
         \# Assuming default JSON response format here for robustness:  
         transcription \= getattr(response, 'text', None)

         if transcription:  
             log.success(f"Transcription successful: '{transcription\[:100\]}...'")  
             return transcription.strip()  
         else:  
             log.warning("Transcription returned empty text or failed structure.")  
             \# Log the raw response if debugging is needed  
             \# log.debug(f"Full transcription response: {response}")  
             return None

     except OpenAIError as e:  
          log.error(f"OpenAI API error during transcription: Status={e.status\_code} Message={e.message} Type={e.type}", exc\_info=True)  
          return None  
     except Exception as e:  
         \# Catch potential timeouts, network errors, etc.  
         log.exception(f"Unexpected error during transcription: {e}")  
         return None

\# Example placeholder for fetching audio if content is a URL  
\# async def fetch\_audio\_data(url: str) \-\> Optional\[bytes\]:  
\#     import httpx  
\#     log \= logger.bind(trace\_id=trace\_id\_var.get(), service="Transcription\_Service")  
\#     try:  
\#         \# Use timeout and follow redirects  
\#         async with httpx.AsyncClient(follow\_redirects=True, timeout=30.0) as client:  
\#             log.info(f"Fetching audio from URL: {url}")  
\#             response \= await client.get(url)  
\#             response.raise\_for\_status() \# Raise exception for bad status codes (4xx, 5xx)  
\#             \# Check content type if possible  
\#             content\_type \= response.headers.get('content-type', '').lower()  
\#             log.debug(f"Fetched audio. Status: {response.status\_code}, Content-Type: {content\_type}, Size: {len(response.content)} bytes")  
\#             \# Add basic validation if needed (e.g., content length, content type starts with 'audio/')  
\#             if not response.content:  
\#                  log.warning(f"Fetched audio from {url} but content is empty.")  
\#                  return None  
\#             return response.content  
\#     except httpx.RequestError as exc:  
\#         log.error(f"HTTP request error fetching audio from {url}: {exc}")  
\#         return None  
\#     except httpx.HTTPStatusError as exc:  
\#          log.error(f"HTTP status error fetching audio from {url}: Status {exc.response.status\_code}")  
\#          return None  
\#     except Exception as e:  
\#         log.exception(f"Unexpected error fetching audio from {url}: {e}")  
\#         return None

\`\`\`

\---  
\*\*\`project-c/app/services/whatsapp\_service.py\`\*\* (New File \- Stubs)

\`\`\`python  
from app.core.config import settings  
from loguru import logger  
import httpx \# For making calls to Meta API  
from typing import Optional, Dict, Any, Tuple  
from app.core.logging\_config import trace\_id\_var \# Import trace ID

\# \--- Constants \---  
META\_GRAPH\_API\_VERSION \= "v19.0" \# Use a specific, recent version  
META\_GRAPH\_API\_URL \= f"https://graph.facebook.com/{META\_GRAPH\_API\_VERSION}"

async def send\_whatsapp\_text\_message(recipient\_wa\_id: str, message\_text: str) \-\> Tuple\[bool, Optional\[str\]\]:  
    """  
    Sends a text message using the WhatsApp Business API (Meta Graph API).

    Args:  
        recipient\_wa\_id: The recipient's WhatsApp ID (phone number without '+').  
        message\_text: The text content of the message.

    Returns:  
        A tuple: (success: bool, wami: Optional\[str\]) WAMI is the WhatsApp Message ID if successful.  
    """  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="WhatsAppService")

    if not all(\[settings.META\_ACCESS\_TOKEN, settings.META\_PHONE\_NUMBER\_ID\]):  
        log.error("WhatsApp API credentials (Token, Phone Number ID) not configured. Cannot send message.")  
        return False, None

    api\_url \= f"{META\_GRAPH\_API\_URL}/{settings.META\_PHONE\_NUMBER\_ID}/messages"  
    headers \= {  
        "Authorization": f"Bearer {settings.META\_ACCESS\_TOKEN}",  
        "Content-Type": "application/json",  
    }  
    payload \= {  
        "messaging\_product": "whatsapp",  
        "to": recipient\_wa\_id,  
        "type": "text",  
        "text": {"preview\_url": False, "body": message\_text}, \# preview\_url=False recommended  
    }

    log.info(f"Sending WhatsApp message to {recipient\_wa\_id}...")  
    log.debug(f"Payload: {payload}") \# Be careful logging message content

    try:  
        async with httpx.AsyncClient(timeout=15.0) as client:  
            response \= await client.post(api\_url, headers=headers, json=payload)

        response\_data \= response.json()  
        log.debug(f"Meta API Response Status: {response.status\_code}")  
        log.debug(f"Meta API Response Body: {response\_data}")

        if response.status\_code \>= 200 and response.status\_code \< 300:  
            \# Success usually returns message ID(s)  
            wami \= response\_data.get("messages", \[{}\])\[0\].get("id")  
            if wami:  
                log.success(f"WhatsApp message sent successfully to {recipient\_wa\_id}. WAMI: {wami}")  
                return True, wami  
            else:  
                log.warning(f"WhatsApp message potentially sent to {recipient\_wa\_id}, but WAMI not found in response.")  
                return True, None \# Treat as success but without ID  
        else:  
            \# Handle API errors from Meta  
            error\_info \= response\_data.get("error", {})  
            error\_message \= error\_info.get("message", "Unknown error")  
            error\_type \= error\_info.get("type", "API Error")  
            error\_code \= error\_info.get("code", response.status\_code)  
            log.error(f"Failed to send WhatsApp message to {recipient\_wa\_id}. Code: {error\_code}, Type: {error\_type}, Message: {error\_message}")  
            return False, None

    except httpx.RequestError as e:  
        log.error(f"HTTP request error sending WhatsApp message to {recipient\_wa\_id}: {e}", exc\_info=True)  
        return False, None  
    except Exception as e:  
        log.exception(f"Unexpected error sending WhatsApp message to {recipient\_wa\_id}: {e}")  
        return False, None

\# \--- TODO: Add other functions \---  
\# async def download\_whatsapp\_media(media\_id: str) \-\> Optional\[bytes\]: ...  
\# async def mark\_message\_as\_read(wami: str): ...

\`\`\`

\---  
\*\*\`project-c/app/services/mcp\_service.py\`\*\* (New File \- Placeholder)

\`\`\`python  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var \# Import trace ID

\# \--- Placeholder for Model Context Protocol (MCP) \---  
\# This service would contain the MCP Client and Tool Registry logic  
\# as discussed previously, allowing the agent to call external tools/APIs  
\# in a standardized way.

class MCPRegistry:  
    """Holds definitions of available tools."""  
    \_tools \= {  
        "get\_weather": {  
            "description": "Get the current weather for a location.",  
            "endpoint": "/api/external/weather", \# Example internal proxy or direct URL  
            "method": "GET",  
            "query\_params": \["location"\], \# Example parameter definition  
            "response\_schema": {"temperature": 0.0, "condition": ""} \# Example Pydantic/JSON schema  
        },  
        "process\_payment": {  
            "description": "Process a payment using the payment gateway.",  
            "endpoint": "/api/external/payment",  
            "method": "POST",  
            "body\_schema": {"amount": 0.0, "currency": "USD", "userId": ""},  
            "response\_schema": {"transactionId": "", "status": ""}  
        }  
        \# Add more tools (STT, TTS, DB Query, custom actions...)  
    }

    @classmethod  
    def get\_tool\_definition(cls, tool\_name: str):  
        return cls.\_tools.get(tool\_name)

    @classmethod  
    def get\_all\_tool\_descriptions(cls):  
        \# Format for potentially passing to an LLM for tool selection  
        return \[{"name": name, "description": definition\["description"\]} for name, definition in cls.\_tools.items()\]

class MCPClient:  
    """Client for executing tools defined in the MCP Registry."""

    async def execute\_tool(self, tool\_name: str, parameters: dict) \-\> dict:  
        """  
        Executes a tool defined in the registry.  
        (Placeholder \- requires implementation of validation, HTTP calls, error handling, circuit breaker)  
        """  
        log \= logger.bind(trace\_id=trace\_id\_var.get(), service="MCPClient")  
        log.info(f"Executing MCP tool: {tool\_name} with params: {parameters}")

        tool\_def \= MCPRegistry.get\_tool\_definition(tool\_name)  
        if not tool\_def:  
            log.error(f"Tool '{tool\_name}' not found in MCP Registry.")  
            return {"success": False, "error": f"Tool '{tool\_name}' not found."}

        \# \--- TODO: Implement full MCP Client Logic \---  
        \# 1\. Validate parameters against tool\_def schema (using Pydantic?)  
        \# 2\. Construct HTTP request (method, url, headers, body/params)  
        \# 3\. Implement Circuit Breaker / Retries using httpx or a library  
        \# 4\. Make the actual HTTP call using httpx.AsyncClient  
        \# 5\. Handle response (check status code, parse JSON)  
        \# 6\. Validate response against schema (optional)  
        \# 7\. Return standardized success/error dictionary  
        \# \---

        log.warning(f"MCP tool execution for '{tool\_name}' is a MOCK.")  
        \# Mock response  
        await asyncio.sleep(0.2) \# Simulate call  
        if tool\_name \== "get\_weather":  
             return {"success": True, "data": {"temperature": 25.0, "condition": "Sunny"}}  
        elif tool\_name \== "process\_payment":  
            if parameters.get("amount", 0\) \> 100:  
                 return {"success": False, "error": "Mock payment declined (amount too high)"}  
            else:  
                 return {"success": True, "data": {"transactionId": f"mock\_txn\_{uuid.uuid4().hex\[:8\]}", "status": "approved"}}  
        else:  
             return {"success": False, "error": f"Mock not implemented for tool '{tool\_name}'"}

\# Singleton instance (optional)  
mcp\_client \= MCPClient()

\# \--- Need asyncio for sleep in mock \---  
import asyncio  
\`\`\`

\---  
\*\*\`project-c/app/tools/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'tools' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/tools/basic\_actions.py\`\*\* (New File \- Stubs)

\`\`\`python  
from loguru import logger  
import asyncio  
from app.core.logging\_config import trace\_id\_var \# Import trace ID

\# These are the actions the agent's engine can trigger based on intent.  
\# They should contain the actual logic to perform system tasks.

async def sync\_env(context: dict | None \= None):  
    """Placeholder action for synchronizing environment."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="sync\_env")  
    log.info("Executing sync\_env action (MOCK)...")  
    \# TODO: Implement actual logic (e.g., git pull, update dependencies)  
    await asyncio.sleep(1) \# Simulate work  
    log.info("sync\_env action completed (MOCK).")  
    return {"success": True, "message": "Environment synchronized successfully (Mock)."}

async def push\_zip(context: dict | None \= None):  
    """Placeholder action for pushing a ZIP file."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="push\_zip")  
    log.info("Executing push\_zip action (MOCK)...")  
    file\_path \= context.get("file\_path", "default.zip") if context else "default.zip"  
    destination \= context.get("destination", "default\_destination") if context else "default\_destination"  
    log.info(f"Simulating push of {file\_path} to {destination}")  
    \# TODO: Implement actual logic (e.g., upload to S3, FTP)  
    await asyncio.sleep(0.5)  
    log.info("push\_zip action completed (MOCK).")  
    return {"success": True, "message": f"File {file\_path} pushed successfully to {destination} (Mock)."}

async def generate\_architecture(context: dict | None \= None):  
    """Placeholder action for generating architecture/microsservice."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="generate\_architecture")  
    log.info("Executing generate\_architecture action (MOCK)...")  
    service\_type \= context.get("service\_type", "default\_service") if context else "default\_service"  
    log.info(f"Simulating generation of architecture for {service\_type}")  
    \# \--- THIS IS WHERE THE COMPLEX LOGIC WOULD GO \---  
    \# 1\. Call LLM to generate code/config based on service\_type/specs  
    \# 2\. Save generated files  
    \# 3\. Run linters/tests on generated code  
    \# 4\. Build Docker image  
    \# 5\. Push image to registry  
    \# 6\. Deploy using K8s/Docker Compose/Cloud API  
    \# \---  
    await asyncio.sleep(2) \# Simulate significant work  
    log.info("generate\_architecture action completed (MOCK).")  
    return {"success": True, "message": f"Architecture/Service '{service\_type}' generated and deployed (Mock).", "details": {"service\_url": f"http://mock-{service\_type}.example.com"}}

\# \--- Map action names (used in engine) to functions \---  
ACTION\_MAP \= {  
    "sync\_env": sync\_env,  
    "push\_zip": push\_zip,  
    "generate\_architecture": generate\_architecture,  
    \# Add other actions here  
}  
\`\`\`

\---  
\*\*\`project-c/app/worker/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'worker' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/worker/celery\_app.py\`\*\* (Using Celery as per \`promptos\_final\_complete\`)

\`\`\`python  
import os  
from celery import Celery  
from kombu import Queue \# For defining queues  
from app.core.config import settings \# Use centralized settings  
from loguru import logger

\# Initialize Celery  
\# Use a consistent name for the app, e.g., 'promptos\_worker'  
celery\_app \= Celery(  
    "promptos\_worker",  
    broker=settings.CELERY\_BROKER\_URL,  
    backend=settings.CELERY\_RESULT\_BACKEND,  
    include=\[ \# List of modules where tasks are defined  
        "app.worker.tasks\_agent",  
        "app.worker.tasks\_whatsapp",  
        \# Add other task modules here if created  
        \]  
)

\# \--- Celery Configuration \---  
\# Using a dictionary for configuration settings  
celery\_app.conf.update(  
    task\_serializer='json', \# Use json for task serialization  
    accept\_content=\['json'\],  \# Accept json content  
    result\_serializer='json', \# Use json for result serialization  
    timezone='UTC', \# Use UTC timezone  
    enable\_utc=True,  
    worker\_prefetch\_multiplier=1, \# Process one message at a time per worker process (good for long tasks)  
    task\_acks\_late=True, \# Acknowledge task only after it completes (or fails permanently)  
    worker\_concurrency=4, \# Example concurrency level (adjust based on resources)  
    \# task\_default\_queue='default', \# Define default queue  
    \# Define specific queues (optional)  
    \# task\_queues=(  
    \#     Queue('default'),  
    \#     Queue('whatsapp\_processing'),  
    \#     Queue('agent\_commands'),  
    \# ),  
    \# Define task routes (optional)  
    \# task\_routes={  
    \#     'app.worker.tasks\_whatsapp.\*': {'queue': 'whatsapp\_processing'},  
    \#     'app.worker.tasks\_agent.\*': {'queue': 'agent\_commands'},  
    \# },  
    \# Beat schedule (for periodic tasks)  
    \# beat\_schedule={  
    \#     'cleanup-old-logs-every-day': {  
    \#         'task': 'app.worker.tasks\_agent.cleanup\_logs\_task', \# Example task name  
    \#         'schedule': crontab(hour=3, minute=0), \# Example: Run daily at 3 AM UTC  
    \#     },  
    \# }  
)

\# Optional: Setup logging integration if needed (Loguru already intercepts standard logging)  
\# from celery.signals import setup\_logging  
\# @setup\_logging.connect  
\# def config\_loggers(\*args, \*\*kwargs):  
\#     from logging.config import dictConfig  
\#     from app.core.logging\_config import LOGGING\_CONFIG \# Assuming you define a dict config  
\#     dictConfig(LOGGING\_CONFIG)  
\#     logger.info("Celery worker logging configured.")

if \_\_name\_\_ \== "\_\_main\_\_":  
    \# This allows running the worker directly using: python \-m app.worker.celery\_app worker \-l info  
    \# It's usually preferred to run using the \`celery\` command-line tool.  
    logger.warning("Running Celery worker directly from script. Use 'celery \-A app.worker.celery\_app worker \-l info' instead.")  
    celery\_app.start()

\# Example command to run worker:  
\# celery \-A app.worker.celery\_app worker \--loglevel=INFO \-P gevent \-c 4 \# Example with gevent pool

\# Example command to run beat (scheduler):  
\# celery \-A app.worker.celery\_app beat \--loglevel=INFO \--scheduler=django\_celery\_beat.schedulers:DatabaseScheduler \# If using DB scheduler  
\# celery \-A app.worker.celery\_app beat \--loglevel=INFO \# If using default file scheduler  
\`\`\`  
\*Self-Correction:\* Switched from Arq back to Celery to match the \`promptos\_final\_complete\` structure provided earlier. Added basic Celery configuration.

\---  
\*\*\`project-c/app/worker/tasks\_agent.py\`\*\* (New File \- Tasks for PromptOS Commands)

\`\`\`python  
from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var \# Import trace ID  
import uuid  
import asyncio

\# Import agent engine and tools/actions  
from app.agent.engine import process\_prompt as agent\_process\_prompt \# Rename for clarity  
from app.tools import basic\_actions \# To access ACTION\_MAP or specific functions

@celery\_app.task(bind=True, max\_retries=3, default\_retry\_delay=60) \# bind=True gives access to self (task instance)  
def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):  
    """  
    Celery task to handle processing a command intended for the main PromptOS agent.  
    This might involve calling the agent engine directly or specific actions based on routing.  
    """  
    \# Set trace ID for logging within the task  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task="process\_agent\_command", job\_id=self.request.id, prompt=prompt\[:50\]+"...")

    log.info(f"Received agent command task. User: {user\_id or 'N/A'}")  
    log.debug(f"Context received: {context}")

    try:  
        \# Option 1: Call the main engine (like the CLI does)  
        \# This assumes process\_prompt handles intent and calls actions  
        \# We need to run the async function within Celery (sync context)  
        \# result \= asyncio.run(agent\_process\_prompt(prompt))

        \# Option 2: More direct execution (if intent is already known or simple)  
        \# This might be better if the API endpoint already did intent classification  
        \# action\_name \= context.get("action\_name") if context else None  
        \# action\_params \= context.get("action\_params", {}) if context else {}  
        \# if action\_name and action\_name in basic\_actions.ACTION\_MAP:  
        \#     log.info(f"Executing known action: {action\_name}")  
        \#     action\_func \= basic\_actions.ACTION\_MAP\[action\_name\]  
        \#     result \= asyncio.run(action\_func(action\_params)) \# Run async action  
        \# else:  
        \#      log.warning(f"No specific action provided or found for '{action\_name}', running full prompt process.")  
        result \= asyncio.run(agent\_process\_prompt(prompt)) \# Fallback to full process

        log.info(f"Agent command processing completed. Result Status: {result.get('status', 'N/A')}")  
        log.debug(f"Full Result: {result}")  
        \# TODO: Potentially notify user via WebSocket upon completion (requires WS setup)  
        \# ws\_manager.broadcast({"type": "command\_result", "job\_id": self.request.id, "result": result})

        return result \# Return result to be stored by Celery backend

    except Exception as e:  
        log.exception("Error processing agent command.")  
        \# Retry logic (Celery handles retries based on max\_retries)  
        \# self.retry(exc=e, countdown=int(default\_retry\_delay \* (self.request.retries \+ 1)))  
        \# For now, just let Celery handle default retry based on max\_retries  
        \# After max\_retries, task will be marked as failed.  
        \# Consider adding specific error handling or dead-letter queue logic.  
        raise e \# Re-raise exception for Celery to handle retry/failure  
    finally:  
        trace\_id\_var.reset(token) \# Reset context var

\# Example periodic task (add to celery\_app.conf.beat\_schedule if needed)  
@celery\_app.task  
def cleanup\_logs\_task():  
    """Example periodic task"""  
    trace\_id \= str(uuid.uuid4())  
    token \= trace\_id\_var.set(trace\_id)  
    log \= logger.bind(trace\_id=trace\_id, task="cleanup\_logs")  
    try:  
        log.info("Running periodic log cleanup task...")  
        \# TODO: Implement actual log cleanup logic (e.g., delete old logs from DB/files)  
        log.info("Log cleanup task finished.")  
        return {"status": "success"}  
    except Exception as e:  
         log.exception("Error during log cleanup task.")  
         return {"status": "error", "detail": str(e)}  
    finally:  
         trace\_id\_var.reset(token)  
\`\`\`

\---  
\*\*\`project-c/app/worker/tasks\_whatsapp.py\`\*\* (New File \- Tasks for WA Gateway)

\`\`\`python  
from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var \# Import trace ID  
import uuid  
import asyncio  
from datetime import datetime, timezone

\# Import necessary services and DB client  
from app.services import ai\_service, whatsapp\_service  
from app.db.mongo\_client import get\_database  
from app.websocket.connection\_manager import manager as ws\_manager \# Import WS manager  
from bson import ObjectId \# For converting string IDs if needed, though WAMI is string

\# Define collection names consistently  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

@celery\_app.task(bind=True, max\_retries=3, default\_retry\_delay=60)  
def process\_agent\_whatsapp\_message(self, chat\_id: str, message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task to process an incoming WhatsApp message when the chat is in 'agent' mode.  
    Fetches history, calls AI, saves response, triggers sending, updates WS.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task="process\_agent\_whatsapp", job\_id=self.request.id, chat\_id=chat\_id, incoming\_msg\_id=message\_id)

    log.info("Starting agent processing for WhatsApp message.")  
    db \= get\_database() \# Get MongoDB instance

    try:  
        \# 1\. Fetch the incoming message and chat context/history  
        log.debug("Fetching message and chat history from MongoDB...")  
        incoming\_message\_doc \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})  
        \# Fetch recent history (e.g., last 10 messages, excluding current one)  
        \# Sort by timestamp descending, limit, then reverse for correct order  
        history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
            {"chat\_id": chat\_id, "\_id": {"$ne": message\_id}},  
            {"\_id": 0, "sender\_id": 1, "content": 1, "type": 1} \# Project only needed fields  
        ).sort("timestamp", \-1).limit(10)  
        history\_docs\_reversed \= await history\_cursor.to\_list(length=10)  
        history\_docs \= list(reversed(history\_docs\_reversed)) \# Oldest first

        if not incoming\_message\_doc:  
            log.error("Incoming message document not found in DB. Cannot process.")  
            \# This shouldn't normally happen if enqueued correctly  
            return {"status": "error", "reason": "incoming\_message\_not\_found"}

        if incoming\_message\_doc.get("type") \!= "text":  
             log.warning(f"Agent processing skipped: Incoming message type is '{incoming\_message\_doc.get('type')}', only 'text' supported for now.")  
             \# Optionally send a canned response via WA?  
             \# celery\_app.send\_task("app.worker.tasks\_whatsapp.send\_whatsapp\_message", args=\[chat\_id, "Sorry, I can only process text messages right now."\])  
             return {"status": "skipped", "reason": "unsupported\_message\_type"}

        incoming\_content \= incoming\_message\_doc.get("content")  
        if not incoming\_content:  
             log.error("Incoming message has no content. Cannot process.")  
             return {"status": "error", "reason": "message\_content\_empty"}

        \# 2\. Format messages for AI Service (OpenAI format)  
        log.debug("Formatting messages for AI...")  
        ai\_messages \= \[{"role": "system", "content": "You are a helpful assistant responding to customer queries via WhatsApp. Be concise and friendly."}\]  
        for msg in history\_docs:  
            role \= "assistant" if msg.get("sender\_id") \== "agent" else "user" \# Map sender to role  
            content \= msg.get("content", "")  
            if content: \# Add only if content exists  
                 ai\_messages.append({"role": role, "content": content})  
        \# Add the current user message  
        ai\_messages.append({"role": "user", "content": incoming\_content})  
        log.debug(f"Formatted AI messages (count: {len(ai\_messages)}): {ai\_messages}") \# Careful logging PII

        \# 3\. Call AI Service to generate response  
        log.info("Calling AI service to generate response...")  
        ai\_response\_text \= await ai\_service.generate\_chat\_response(ai\_messages, stream=False)

        if not isinstance(ai\_response\_text, str) or not ai\_response\_text.strip():  
            log.error("AI service failed to generate a valid text response.")  
            \# Trigger fallback? Retry?  
            await trigger\_vox\_fallback(chat\_id, reason="agent\_llm\_failed", message\_id=message\_id)  
            raise RuntimeError("AI response generation failed")

        ai\_response\_text \= ai\_response\_text.strip()  
        log.success(f"AI response generated: '{ai\_response\_text\[:100\]}...'")

        \# 4\. Save AI response to MongoDB  
        response\_wamid \= f"agent\_resp\_{message\_id}" \# Generate an ID for the agent response  
        agent\_message\_doc \= {  
            "\_id": response\_wamid,  
            "chat\_id": chat\_id,  
            "sender\_id": "agent", \# Mark sender as agent  
            "recipient\_id": chat\_id, \# Sending back to the user  
            "content": ai\_response\_text,  
            "type": "text\_agent\_response",  
            "timestamp": datetime.now(timezone.utc),  
            "status": "pending\_send", \# Mark as pending send  
            "responseToId": message\_id, \# Link to the message it's responding to  
            "createdAt": datetime.now(timezone.utc)  
        }  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)  
        log.info(f"Agent response saved to MongoDB with ID: {response\_wamid}")

        \# 5\. Enqueue task to send the message via Meta API  
        log.info("Enqueueing task to send agent response via WhatsApp API...")  
        \# Extract recipient WA ID correctly (it's the chat\_id in this context)  
        recipient\_wa\_id\_numeric \= chat\_id.replace("whatsapp:+", "") \# Assuming chat\_id includes prefix  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
            args=\[recipient\_wa\_id\_numeric, ai\_response\_text, response\_wamid\], \# Pass WAMI to update status later  
            \# queue='whatsapp\_sending' \# Optional: separate queue  
        )

        \# 6\. Broadcast agent response via WebSocket to FusionApp  
        \# Use the saved doc for consistency  
        await ws\_manager.broadcast({  
            "type": "new\_whatsapp\_message",  
            "payload": agent\_message\_doc \# Send the agent's message doc  
        })  
        log.info("Agent response broadcasted via WebSocket.")

        return {"status": "success", "response\_message\_id": response\_wamid}

    except Exception as e:  
        log.exception("Error processing agent WhatsApp message task.")  
        \# Update incoming message with error flag?  
        try:  
            await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                {"\_id": message\_id},  
                {"$set": {"processing\_status": "agent\_error"}, "$addToSet": {"internal\_flags": "agent\_processing\_failed"}}  
            )  
        except Exception as db\_update\_err:  
             log.error(f"Failed to update incoming message {message\_id} with agent error status: {db\_update\_err}")  
        \# Trigger fallback  
        if message: \# Ensure message was fetched  
            await trigger\_vox\_fallback(message.userId, reason="agent\_processing\_error", message\_id=message\_id)  
        \# Let Celery handle retries based on task decorator settings  
        raise e  
    finally:  
        trace\_id\_var.reset(token) \# Reset context var

@celery\_app.task(bind=True, max\_retries=5, default\_retry\_delay=30)  
def send\_whatsapp\_message(self, recipient\_wa\_id: str, message\_text: str, internal\_message\_id: str | None \= None, trace\_id: str | None \= None):  
    """  
    Celery task to actually send a WhatsApp message via the Meta API.  
    Updates the message status in MongoDB based on the API result.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task="send\_whatsapp\_message", job\_id=self.request.id, recipient=recipient\_wa\_id, internal\_msg\_id=internal\_message\_id)

    log.info(f"Executing task to send WhatsApp message...")  
    db \= get\_database()

    try:  
        success, wami \= asyncio.run(  
            whatsapp\_service.send\_whatsapp\_text\_message(recipient\_wa\_id, message\_text)  
        )

        \# Update status in MongoDB if internal\_message\_id was provided  
        if internal\_message\_id:  
            new\_status \= "sent" if success else "failed\_send"  
            update\_data \= {"status": new\_status}  
            if success and wami and internal\_message\_id \!= wami:  
                 \# If Meta returned a WAMI and it's different from our generated \_id,  
                 \# store the official WAMI. This requires careful handling if \_id \*must\* be WAMI.  
                 \# Option: Add a separate 'official\_wami' field.  
                 \# update\_data\["official\_wami"\] \= wami  
                 log.warning(f"Sent message WAMI '{wami}' differs from internal ID '{internal\_message\_id}'. Consider updating schema.")  
                 \# If we used the \*intended\* WAMI as \_id, we just update status.  
            elif success and wami and internal\_message\_id \== wami:  
                 log.info(f"Confirmed WAMI {wami} matches internal ID.")

            await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                {"\_id": internal\_message\_id},  
                {"$set": update\_data}  
            )  
            log.info(f"Updated message {internal\_message\_id} status to '{new\_status}' in DB.")  
            \# Optionally broadcast status update via WebSocket?  
            \# await ws\_manager.broadcast({"type": "whatsapp\_message\_status", "payload": {"id": internal\_message\_id, "status": new\_status, "wami": wami}})

        if not success:  
             \# Raise an exception to potentially trigger Celery retry  
             raise RuntimeError(f"Failed to send WhatsApp message via API for internal ID {internal\_message\_id}")

        return {"status": "success" if success else "failed", "wami": wami}

    except Exception as e:  
        log.exception("Error sending WhatsApp message task.")  
        \# Update status to failed if possible  
        if internal\_message\_id:  
             try:  
                 await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                    {"\_id": internal\_message\_id},  
                    {"$set": {"status": "failed\_send"}}  
                 )  
             except Exception as db\_upd\_err:  
                  log.error(f"Failed to update message {internal\_message\_id} status to 'failed\_send' after task error: {db\_upd\_err}")  
        \# Let Celery handle retries  
        raise e  
    finally:  
         trace\_id\_var.reset(token)

\`\`\`

\---  
\*\*\`project-c/app/websocket/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'websocket' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/websocket/connection\_manager.py\`\*\*

\`\`\`python  
from fastapi import WebSocket, WebSocketDisconnect  
from typing import List, Dict, Set, Optional  
from loguru import logger  
import json  
import asyncio

\# \--- Connection Manager Class \---  
class ConnectionManager:  
    """Manages active WebSocket connections."""  
    def \_\_init\_\_(self):  
        \# Store connections globally for this instance  
        self.active\_connections: Set\[WebSocket\] \= set()  
        \# Optional: Map user ID to their active WebSocket connection(s)  
        \# Assumes one connection per user for simplicity here  
        self.user\_connections: Dict\[str, WebSocket\] \= {}  
        self.connection\_count \= 0 \# Simple counter

    async def connect(self, websocket: WebSocket, user\_id: str):  
        """Accepts and stores a new WebSocket connection, mapping it to a user ID."""  
        await websocket.accept()  
        self.active\_connections.add(websocket)  
        \# Remove any existing connection for this user ID to enforce one connection  
        if user\_id in self.user\_connections:  
            old\_ws \= self.user\_connections\[user\_id\]  
            logger.warning(f"User '{user\_id}' already connected. Closing previous WebSocket {old\_ws.client}.")  
            \# Need to gracefully close the old one  
            try:  
                 \# Inform the old client they are being replaced  
                 await old\_ws.send\_json({"type":"error", "code": 4001, "message": "New connection established, closing this one."})  
                 await old\_ws.close(code=1000) \# Normal closure  
            except Exception:  
                 logger.warning(f"Could not gracefully close old WebSocket for user '{user\_id}'.")  
            \# Remove from active set if it's still there somehow  
            if old\_ws in self.active\_connections:  
                 self.active\_connections.remove(old\_ws)

        self.user\_connections\[user\_id\] \= websocket  
        self.connection\_count \= len(self.active\_connections)  
        logger.info(f"WebSocket connected: {websocket.client} | User: '{user\_id}' | Total: {self.connection\_count}")

    def disconnect(self, websocket: WebSocket, user\_id: Optional\[str\] \= None):  
        """Removes a WebSocket connection."""  
        removed \= False  
        if websocket in self.active\_connections:  
            self.active\_connections.remove(websocket)  
            removed \= True

        \# Find user ID if not provided (e.g., on unexpected disconnect)  
        if user\_id is None:  
            for uid, ws in self.user\_connections.items():  
                if ws \== websocket:  
                    user\_id \= uid  
                    break

        if user\_id and user\_id in self.user\_connections and self.user\_connections\[user\_id\] \== websocket:  
            del self.user\_connections\[user\_id\]  
            client\_info \= f"(User: '{user\_id}')"  
        elif user\_id:  
             client\_info \= f"(User: '{user\_id}' \- Mismatch?)" \# User provided but WS didn't match mapping  
        else:  
             client\_info \= ""

        if removed:  
            self.connection\_count \= len(self.active\_connections)  
            logger.info(f"WebSocket disconnected: {websocket.client} {client\_info} | Total: {self.connection\_count}")  
        else:  
            logger.warning(f"Attempted to disconnect WebSocket not in active set: {websocket.client} {client\_info}")

    async def send\_personal\_message(self, message: dict, user\_id: str):  
        """Sends a JSON message to a specific user's WebSocket."""  
        websocket \= self.user\_connections.get(user\_id)  
        if websocket:  
            log \= logger.bind(websocket\_target=user\_id)  
            log.debug(f"Sending personal message: {message}")  
            try:  
                await websocket.send\_json(message) \# send\_json handles serialization  
            except Exception as e:  
                log.warning(f"Failed to send message to user '{user\_id}': {e}. Disconnecting.")  
                \# Assume connection is broken, disconnect  
                self.disconnect(websocket, user\_id)  
        else:  
            logger.warning(f"No active WebSocket connection found for user\_id: '{user\_id}'. Message not sent.")

    async def broadcast(self, message: dict):  
        """Sends a JSON message to ALL active connections."""  
        log \= logger.bind(websocket\_target="broadcast")  
        if not self.active\_connections:  
            log.debug("Broadcast skipped: No active connections.")  
            return

        log.debug(f"Broadcasting message to {self.connection\_count} connections: {message}")

        \# Create tasks for sending concurrently  
        send\_tasks \= \[connection.send\_json(message) for connection in list(self.active\_connections)\] \# List to avoid modifying set during iteration  
        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        \# Handle disconnections based on errors  
        disconnected\_clients: List\[Tuple\[WebSocket, Optional\[str\]\]\] \= \[\]  
        connections\_list \= list(self.active\_connections) \# Get a stable list for indexing  
        for i, result in enumerate(results):  
            if isinstance(result, Exception):  
                connection \= connections\_list\[i\]  
                user\_id \= None  
                for uid, ws in self.user\_connections.items():  
                    if ws \== connection:  
                        user\_id \= uid  
                        break  
                log.warning(f"Broadcast failed for {connection.client} (User: {user\_id or 'Unknown'}): {result}. Disconnecting.")  
                disconnected\_clients.append((connection, user\_id))

        \# Clean up disconnected clients  
        for ws, uid in disconnected\_clients:  
             if ws in self.active\_connections: \# Check again as disconnect might happen concurrently  
                 self.disconnect(ws, uid)

\# Create a singleton instance for the application  
manager \= ConnectionManager()

\`\`\`

\---  
\*\*\`project-c/app/api/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'api' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'endpoints' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/auth.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, Request  
from fastapi.security import OAuth2PasswordRequestForm  
from typing import Annotated  
from datetime import timedelta  
from loguru import logger  
import uuid

from app.core import security \# Access security functions  
from app.core.config import settings \# Access settings  
from app.models.auth import Token \# API response model (assuming models renamed)  
from app.core.logging\_config import trace\_id\_var \# Import trace ID context var

router \= APIRouter()

@router.post("/login", response\_model=Token, tags=\["Authentication"\])  
async def login\_for\_access\_token(  
    form\_data: Annotated\[OAuth2PasswordRequestForm, Depends()\]  
):  
    """  
    Authenticates using username/password form data and returns a JWT access token.  
    Uses the hardcoded test user from \`.env\` for demonstration.  
    Replace mock check with actual database user verification.  
    """  
    log \= logger.bind(trace\_id=trace\_id\_var.get() or str(uuid.uuid4()), api\_endpoint="/auth/login")  
    log.info(f"Login attempt received for user: {form\_data.username}")

    \# \--- Replace with actual user lookup and password verification \---  
    is\_valid\_user \= False  
    try:  
        \# Fetch user from DB (replace with actual call)  
        \# async with db\_connection() as db: user \= await db.user.find\_unique(where={"username": form\_data.username})  
        \# Mock check:  
        user\_exists \= form\_data.username \== settings.DEFAULT\_TEST\_USERNAME  
        if user\_exists:  
            \# Hash the default password from settings for comparison  
            hashed\_default\_password \= security.get\_password\_hash(settings.DEFAULT\_TEST\_PASSWORD)  
            is\_valid\_user \= security.verify\_password(form\_data.password, hashed\_default\_password)  
        \# else: user not found  
    except Exception as auth\_err:  
         log.error(f"Error during authentication process setup: {auth\_err}")  
         raise HTTPException(status\_code=500, detail="Internal server error during authentication")

    if not is\_valid\_user:  
        log.warning(f"Authentication failed for user: {form\_data.username}")  
        raise security.CredentialsException \# Use predefined exception

    \# Check if user is active (replace with actual DB check)  
    \# if not user.isActive:  
    \#     log.warning(f"Inactive user login attempt: {form\_data.username}")  
    \#     raise security.InactiveUserException

    \# \--- End User Check \---

    \# Create JWT Token  
    access\_token\_expires \= timedelta(minutes=settings.ACCESS\_TOKEN\_EXPIRE\_MINUTES)  
    access\_token \= security.create\_access\_token(  
        data={"sub": form\_data.username}, \# 'sub' claim is the username  
        expires\_delta=access\_token\_expires  
    )  
    log.success(f"Login successful, token generated for user: {form\_data.username}")

    return Token(access\_token=access\_token, token\_type="bearer")

\# Example endpoint requiring authentication  
@router.get("/users/me", tags=\["Authentication"\])  
\# async def read\_users\_me(current\_user: security.CurrentUser): \# Use the dependency  
async def read\_users\_me(current\_user: Annotated\[security.TokenData, Depends(security.get\_current\_active\_user)\]): \# Use the dependency type hint directly  
    """Retrieves information about the currently authenticated user."""  
    \# current\_user now holds the validated TokenData (or your User model if adapted)  
    log \= logger.bind(trace\_id=trace\_id\_var.get() or str(uuid.uuid4()), api\_endpoint="/users/me", user=current\_user.username)  
    log.info("Accessing authenticated user endpoint.")  
    \# In a real app, you'd return user details from the DB based on current\_user.username or id  
    return {"username": current\_user.username, "message": "Authenticated user details (mock)."}

\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/command.py\`\*\* (New File)

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, BackgroundTasks  
from typing import Annotated  
from loguru import logger  
import uuid

from app.core.security import CurrentUser \# JWT Dependency  
from app.models.command import CommandRequest, CommandResponse \# API Models  
from app.worker.celery\_app import celery\_app \# Celery app instance  
from app.core.logging\_config import trace\_id\_var \# Import trace ID context var

router \= APIRouter()

@router.post("", response\_model=CommandResponse, status\_code=status.HTTP\_202\_ACCEPTED, tags=\["Agent Commands"\])  
async def execute\_command(  
    command\_in: CommandRequest,  
    current\_user: CurrentUser \# Apply JWT authentication  
    \# background\_tasks: BackgroundTasks \# Alternative for \*very\* short tasks  
):  
    """  
    Accepts a natural language command, enqueues it for asynchronous processing  
    by the PromptOS agent worker.  
    """  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4()) \# Get or generate trace ID  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/command POST")  
    log.info(f"Received agent command request: '{command\_in.prompt\[:100\]}...'")  
    log.debug(f"Command payload: {command\_in.model\_dump()}")

    \# \--- Optional: Basic validation or pre-processing \---  
    if len(command\_in.prompt) \> 5000: \# Example length limit  
        log.warning("Command prompt exceeds length limit.")  
        raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail="Command prompt too long.")

    \# \--- Enqueue the command processing task using Celery \---  
    try:  
        \# Send task to Celery worker  
        \# Pass necessary data to the task  
        task\_result \= celery\_app.send\_task(  
            "app.worker.tasks\_agent.process\_agent\_command\_task", \# Name of the task function  
            args=\[command\_in.prompt\], \# Arguments for the task  
            kwargs={ \# Keyword arguments for the task  
                "user\_id": current\_user.username, \# Pass authenticated user  
                "context": command\_in.context,  
                "trace\_id": trace\_id \# Pass trace ID to worker task  
            },  
            \# task\_id=f"cmd\_{uuid.uuid4().hex}", \# Optional: Set a custom task ID  
            \# queue='agent\_commands' \# Optional: route to specific queue  
        )  
        log.success(f"Command enqueued successfully. Celery Task ID: {task\_result.id}")

        \# Return an immediate response indicating the command was accepted  
        return CommandResponse(  
            status="executing", \# Indicate async execution  
            message="Command received and queued for processing.",  
            job\_id=task\_result.id \# Return Celery job ID for potential status checks  
        )

    except Exception as e:  
        log.exception(f"Failed to enqueue agent command task: {e}")  
        raise HTTPException(  
            status\_code=status.HTTP\_503\_SERVICE\_UNAVAILABLE,  
            detail="Failed to queue command for processing. Queue service may be unavailable."  
        )

\# \--- Optional: Endpoint to check command status \---  
\# @router.get("/{job\_id}/status", response\_model=CommandResponse, tags=\["Agent Commands"\])  
\# async def get\_command\_status(job\_id: str, current\_user: CurrentUser):  
\#     """Checks the status of a previously submitted command."""  
\#     log \= logger.bind(trace\_id=trace\_id\_var.get() or str(uuid.uuid4()), user=current\_user.username, job\_id=job\_id, api\_endpoint="/command/{id}/status")  
\#     log.info("Checking command status.")  
\#     try:  
\#         task\_result \= celery\_app.AsyncResult(job\_id)  
\#         status\_info \= task\_result.status  
\#         result\_data \= task\_result.result if task\_result.ready() else None

\#         log.debug(f"Celery task status: {status\_info}, Result available: {task\_result.ready()}")

\#         if status\_info \== 'PENDING':  
\#             return CommandResponse(status="queued", message="Command is waiting in the queue.", job\_id=job\_id)  
\#         elif status\_info \== 'STARTED':  
\#             return CommandResponse(status="executing", message="Command is currently being processed.", job\_id=job\_id)  
\#         elif status\_info \== 'SUCCESS':  
\#             \# Assuming the task returns a dict compatible with CommandResponse  
\#             response\_data \= result\_data if isinstance(result\_data, dict) else {"message": str(result\_data)}  
\#             return CommandResponse(status="completed", job\_id=job\_id, \*\*response\_data)  
\#         elif status\_info \== 'FAILURE':  
\#             log.warning(f"Command task failed. Result: {result\_data}")  
\#             \# Extract error message if possible  
\#             error\_detail \= str(result\_data) if result\_data else "Worker task failed."  
\#             return CommandResponse(status="failed", message=error\_detail, job\_id=job\_id)  
\#         elif status\_info \== 'RETRY':  
\#             return CommandResponse(status="retrying", message="Command failed, will retry.", job\_id=job\_id)  
\#         else: \# REVOKED, etc.  
\#             return CommandResponse(status=status\_info.lower(), message=f"Command status: {status\_info}", job\_id=job\_id)

\#     except Exception as e:  
\#         log.exception(f"Error checking command status for job\_id {job\_id}: {e}")  
\#         raise HTTPException(status\_code=500, detail="Failed to retrieve command status.")  
\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/status.py\`\*\* (New File)

\`\`\`python  
from fastapi import APIRouter, Depends  
from loguru import logger  
import uuid

from app.core.security import CurrentUser \# JWT Dependency (Optional \- maybe status is public?)  
from app.models.api\_common import StatusResponse \# Use common response model  
from app.core.logging\_config import trace\_id\_var \# Import trace ID context var  
\# Import DB and Redis clients/pools if needed for more detailed checks  
\# from app.db.mongo\_client import get\_database  
\# from app.worker.celery\_app import celery\_app \# Access Celery internals (carefully)

router \= APIRouter()

@router.get("", response\_model=StatusResponse, tags=\["Status"\])  
async def get\_application\_status(  
    \# Optional: Require authentication to see status  
    \# current\_user: CurrentUser  
):  
    """Provides a basic health/status check of the application."""  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, api\_endpoint="/status GET")  
    log.info("Status endpoint called.")

    \# \--- Add more detailed checks here if needed \---  
    \# 1\. Check DB Connection (Example \- uses configured client)  
    db\_status \= "unknown"  
    try:  
        \# Replace with actual ping or simple query for your DB (Mongo example)  
        from app.db.mongo\_client import get\_database  
        db \= get\_database()  
        await db.command('ping') \# Ping MongoDB  
        db\_status \= "ok"  
        log.debug("Database ping successful.")  
    except Exception as e:  
        log.error(f"Database connection check failed: {e}", exc\_info=False) \# Avoid logging full trace for simple ping fail  
        db\_status \= "error"

    \# 2\. Check Redis/Broker Connection (Example \- basic check on Celery broker)  
    broker\_status \= "unknown"  
    try:  
        \# Celery connection check (can be complex, use inspect or simple ping if possible)  
        \# Simple check assumes Celery app instance is available  
        from app.worker.celery\_app import celery\_app  
        connection \= celery\_app.connection\_for\_read()  
        connection.ensure\_connection(max\_retries=1, interval\_start=0) \# Try connecting briefly  
        connection.close()  
        broker\_status \= "ok"  
        log.debug("Celery broker connection check successful.")  
    except Exception as e:  
        log.error(f"Celery broker connection check failed: {e}", exc\_info=False)  
        broker\_status \= "error"

    \# \--- End Checks \---

    status\_message \= f"PromptOS Backend is running. DB: {db\_status}, Broker: {broker\_status}"  
    log.info(f"Status check result: {status\_message}")

    \# Return overall status \- consider returning 503 if critical components fail  
    if db\_status \== "error" or broker\_status \== "error":  
         overall\_status \= "partially\_degraded"  
         \# raise HTTPException(status\_code=503, detail=...) \# Option: Fail health check  
    else:  
         overall\_status \= "ok"

    return StatusResponse(status=overall\_status, message=status\_message)

\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/whatsapp.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, Request, Body, Query, Path  
from pydantic import BaseModel, Field  
from typing import List, Optional, Dict, Any, Annotated \# Import Annotated  
from loguru import logger  
import hmac  
import hashlib  
import os  
import json  
from datetime import datetime, timezone

\# Import manager for broadcasting updates  
from app.websocket.connection\_manager import manager as ws\_manager  
\# Import Celery app for enqueueing tasks  
from app.worker.celery\_app import celery\_app  
\# Import MongoDB client/db  
from app.db.mongo\_client import get\_database \# Function to get DB instance  
\# Import authentication  
from app.core.security import CurrentUser, oauth2\_scheme \# Use JWT bearer token auth  
\# Import models  
from app.models.whatsapp import (  
    WhatsAppWebhookPayload,  
    SendMessagePayload,  
    SendMessageResponse,  
    ChatModePayload,  
    ChatModeResponse,  
    WhatsAppChatAPI,  
    WhatsAppMessageAPI  
)  
from app.core.config import settings \# Import settings  
from app.core.logging\_config import trace\_id\_var \# Import trace ID  
import uuid

router \= APIRouter()

\# \--- Constants \---  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Webhook Verification Helper (Crucial for Meta API) \---  
async def verify\_meta\_signature(request: Request):  
    """Verifies the X-Hub-Signature-256 header from Meta."""  
    signature \= request.headers.get("X-Hub-Signature-256")  
    if not settings.META\_APP\_SECRET:  
        logger.error("META\_APP\_SECRET not configured. Cannot verify webhook signature.")  
        \# Return 500 because the server is misconfigured  
        raise HTTPException(status\_code=500, detail="Webhook validation not configured")  
    if not signature:  
        logger.warning("Webhook received without X-Hub-Signature-256 header.")  
        \# Return 400 Bad Request as the client (Meta) didn't send required header  
        raise HTTPException(status\_code=400, detail="Missing signature header")

    \# Meta sends signature like 'sha256=...'  
    if not signature.startswith("sha256="):  
         logger.warning(f"Invalid signature format received: {signature}")  
         raise HTTPException(status\_code=400, detail="Invalid signature format")  
    expected\_hash \= signature.split("=")\[1\]

    \# Calculate hash of the raw request body  
    body \= await request.body()  
    hashed \= hmac.new(settings.META\_APP\_SECRET.encode('utf-8'), body, hashlib.sha256).hexdigest()

    if not hmac.compare\_digest(hashed, expected\_hash):  
        logger.error("Webhook signature verification failed\! Calculated vs Expected mismatch.")  
        \# Return 403 Forbidden as the signature doesn't match  
        raise HTTPException(status\_code=403, detail="Invalid signature")

    logger.debug("Webhook signature verified successfully.")  
    \# Return the raw body bytes for potential use in the endpoint  
    return body

\# \--- API Endpoints \---

\# 1\. Webhook Verification (GET request from Meta during setup)  
@router.get("/webhook", summary="Verify Meta webhook subscription")  
async def verify\_webhook(  
    request: Request,  
    hub\_mode: str \= Query(..., alias="hub.mode"),  
    hub\_challenge: str \= Query(..., alias="hub.challenge"),  
    hub\_verify\_token: str \= Query(..., alias="hub.verify\_token"),  
):  
    """Handles Meta's webhook verification request."""  
    log \= logger.bind(webhook="whatsapp\_verify")  
    log.info(f"Received webhook verification request. Mode: {hub\_mode}, Token: {hub\_verify\_token}")  
    if hub\_mode \== "subscribe" and hub\_verify\_token \== settings.META\_VERIFY\_TOKEN:  
        log.success("Webhook verification successful.")  
        return int(hub\_challenge) \# Return challenge as integer plain text  
    else:  
        log.error("Webhook verification failed. Mode or Verify Token mismatch.")  
        raise HTTPException(status\_code=403, detail="Webhook verification failed")

\# 2\. Webhook Event Handler (POST request from Meta with messages/statuses)  
@router.post("/webhook", status\_code=status.HTTP\_200\_OK, summary="Receive WhatsApp messages/updates from Meta")  
async def handle\_whatsapp\_webhook(  
    payload: WhatsAppWebhookPayload, \# Pydantic model validation  
    raw\_body: bytes \= Depends(verify\_meta\_signature) \# Verify signature first  
):  
    """  
    Handles incoming webhooks from Meta Business API (WhatsApp).  
    Processes messages and status updates, stores them, and notifies clients.  
    """  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, webhook="whatsapp\_event")  
    log.info(f"Received WhatsApp webhook: Object='{payload.object}' Entries: {len(payload.entry)}")  
    \# log.debug(f"Webhook Payload: {payload.model\_dump\_json(indent=2)}") \# Careful with PII

    db \= get\_database() \# Get MongoDB instance

    if payload.object \== "whatsapp\_business\_account":  
        for entry in payload.entry:  
            for change in entry.changes:  
                if change.field \== "messages":  
                    value \= change.value  
                    if value.messages: \# Process incoming messages  
                        for message\_data in value.messages:  
                            await process\_incoming\_message(message\_data, value, entry.id, db, log) \# Pass relevant data  
                    elif value.statuses: \# Process status updates  
                         for status\_update in value.statuses:  
                              await process\_status\_update(status\_update, db, log)  
                    else:  
                         log.warning(f"Webhook change field 'messages' received but contains neither messages nor statuses. Value: {value.model\_dump()}")  
                else:  
                    log.info(f"Ignoring webhook change field: {change.field}")  
    else:  
        log.warning(f"Received webhook for unexpected object type: {payload.object}")

    return {"status": "received"} \# Acknowledge receipt to Meta

\# \--- Helper functions for webhook processing \---  
async def process\_incoming\_message(message\_data, value\_data, business\_account\_id, db, log):  
    """Processes a single incoming message from the webhook."""  
    message\_type \= message\_data.get('type')  
    sender\_id\_wa \= message\_data.get('from') \# User's WA ID (number)  
    message\_id\_wami \= message\_data.get('id') \# WAMI  
    timestamp\_unix \= int(message\_data.get('timestamp', 0))  
    timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)

    \# Extract content based on type  
    content \= None  
    media\_url \= None \# Placeholder for media handling  
    if message\_type \== 'text':  
        content \= message\_data.get('text', {}).get('body')  
    elif message\_type in \['image', 'audio', 'video', 'document', 'sticker'\]:  
        media\_info \= message\_data.get(message\_type, {})  
        media\_id \= media\_info.get('id')  
        content \= media\_info.get('caption', f"\[{message\_type.upper()}\]") \# Use caption or placeholder  
        \# TODO: Implement logic to fetch media URL using media\_id via Meta API  
        \# media\_url \= await get\_media\_url(media\_id) \# Requires another service call  
        log.warning(f"Received media message type '{message\_type}' (ID: {media\_id}). URL fetching not implemented.")  
    elif message\_type \== 'location':  
         loc \= message\_data.get('location', {})  
         content \= f"Location: {loc.get('latitude')}, {loc.get('longitude')} ({loc.get('name', 'No name')})"  
         \# Optionally store lat/lon separately  
    else:  
         log.warning(f"Received unhandled message type: {message\_type}")  
         content \= f"\[{message\_type.upper()} Received\]" \# Generic placeholder

    \# Extract contact name  
    contact\_name \= 'Unknown'  
    if value\_data.contacts:  
        contact\_name \= value\_data.contacts\[0\].get('profile', {}).get('name', 'Unknown')

    if sender\_id\_wa and message\_id\_wami and content:  
        log.info(f"Processing incoming {message\_type} message {message\_id\_wami} from {sender\_id\_wa} ({contact\_name})")  
        chat\_id \= sender\_id\_wa \# Use sender ID as chat ID

        \# Prepare document for MongoDB  
        message\_doc \= {  
            "\_id": message\_id\_wami, \# Use WAMI as unique ID  
            "chat\_id": chat\_id,  
            "sender\_id": sender\_id\_wa, \# User sent this message  
            "recipient\_id": value\_data.metadata.get('phone\_number\_id'), \# Your business phone ID  
            "content": content,  
            "type": message\_type,  
            "timestamp": timestamp\_dt,  
            "status": "received", \# Status from your perspective  
            "metadata": {  
                "contact\_name": contact\_name,  
                \# Store other relevant raw data if needed  
                \# "raw\_payload": message\_data  
            },  
            "createdAt": datetime.now(timezone.utc) \# Your DB insertion time  
        }

        try:  
            \# \--- Store Message \---  
            await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(message\_doc)  
            log.debug(f"Message {message\_id\_wami} stored in MongoDB.")

            \# \--- Update Chat \---  
            await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
                {"\_id": chat\_id},  
                {  
                    "$set": {  
                        "contact\_id": sender\_id\_wa,  
                        "last\_message\_ts": timestamp\_dt,  
                        "contact\_name": contact\_name,  
                        "last\_interaction\_at": datetime.now(timezone.utc)  
                    },  
                    "$inc": {"unread\_count": 1}, \# Increment unread for incoming  
                    "$setOnInsert": {  
                         "\_id": chat\_id, "status": "open", "mode": "human", \# Default mode  
                         "created\_at": datetime.now(timezone.utc)  
                    }  
                },  
                upsert=True  
            )  
            log.debug(f"Chat {chat\_id} upserted in MongoDB.")

            \# \--- Broadcast via WebSocket \---  
            await ws\_manager.broadcast({  
                "type": "new\_whatsapp\_message",  
                "payload": message\_doc \# Send the stored doc (or a formatted version)  
            })

            \# \--- Check Mode and Enqueue Agent Task \---  
            chat\_doc \= await db\[WHATSAPP\_CHATS\_COLLECTION\].find\_one({"\_id": chat\_id})  
            if chat\_doc and chat\_doc.get("mode") \== "agent":  
                if message\_type \== 'text': \# Only process text for agent currently  
                    log.info(f"Chat {chat\_id} is in 'agent' mode. Enqueuing agent processing task for message {message\_id\_wami}.")  
                    celery\_app.send\_task(  
                        "app.worker.tasks\_whatsapp.process\_agent\_whatsapp\_message",  
                        args=\[chat\_id, message\_id\_wami\],  
                        kwargs={"trace\_id": log.debug("Getting trace\_id...") or str(uuid.uuid4())} \# Pass trace ID  
                    )  
                else:  
                    log.info(f"Chat {chat\_id} is 'agent' mode, but message type '{message\_type}' is not text. Skipping agent processing.")  
            else:  
                 log.info(f"Chat {chat\_id} is in 'human' mode or mode not found. No agent task enqueued.")

        except Exception as e:  
            log.exception(f"Error storing/processing incoming message {message\_id\_

\*\*\`project-c/app/api/endpoints/whatsapp.py\` (Continued)\*\*

\`\`\`python  
\# ... (previous code for imports, models, verify\_meta\_signature, whatsapp\_webhook) ...

\# \--- Helper functions for webhook processing (Continued) \---  
async def process\_incoming\_message(message\_data, value\_data, business\_account\_id, db, log):  
    """Processes a single incoming message from the webhook."""  
    message\_type \= message\_data.get('type')  
    sender\_id\_wa \= message\_data.get('from') \# User's WA ID (number)  
    message\_id\_wami \= message\_data.get('id') \# WAMI  
    timestamp\_unix \= int(message\_data.get('timestamp', 0))  
    timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)

    \# Extract content based on type  
    content \= None  
    media\_info \= None \# Store media details if applicable  
    if message\_type \== 'text':  
        content \= message\_data.get('text', {}).get('body')  
    elif message\_type in \['image', 'audio', 'video', 'document', 'sticker'\]:  
        media\_info \= message\_data.get(message\_type, {})  
        media\_id \= media\_info.get('id')  
        content \= media\_info.get('caption', f"\[{message\_type.upper()}\]") \# Use caption or placeholder  
        \# TODO: Implement logic to fetch media URL using media\_id via Meta API later  
        log.warning(f"Received media message type '{message\_type}' (Media ID: {media\_id}). URL fetching/handling not implemented.")  
    elif message\_type \== 'location':  
         loc \= message\_data.get('location', {})  
         content \= f"Location: {loc.get('latitude')}, {loc.get('longitude')} ({loc.get('name', 'No name')})"  
         \# Optionally store lat/lon separately in metadata  
         media\_info \= loc \# Store location details here  
    elif message\_type \== 'contacts':  
        contacts \= message\_data.get('contacts', \[\])  
        content \= f"\[Contact(s) Received: {len(contacts)}\]"  
        media\_info \= contacts \# Store contact details  
        log.info(f"Received contacts message: {contacts}")  
    elif message\_type \== 'reaction':  
         reaction \= message\_data.get('reaction', {})  
         content \= f"\[Reaction: {reaction.get('emoji', '?')} to msg {reaction.get('message\_id')}\]"  
         media\_info \= reaction  
         log.info(f"Received reaction message.")  
    else: \# unsupported, template, etc.  
         log.warning(f"Received unhandled or unsupported message type: {message\_type}. Raw: {message\_data}")  
         content \= f"\[{message\_type.upper()} Received \- Unsupported\]"

    \# Extract contact name  
    contact\_name \= 'Unknown'  
    if value\_data.contacts:  
        contact\_name \= value\_data.contacts\[0\].get('profile', {}).get('name', 'Unknown')

    if not sender\_id\_wa or not message\_id\_wami:  
        log.error(f"Webhook message missing sender ID or message ID. Skipping. Data: {message\_data}")  
        return

    \# Use sender ID as chat ID for 1-on-1 chats  
    chat\_id \= sender\_id\_wa  
    your\_phone\_id \= value\_data.metadata.get('phone\_number\_id')

    log.info(f"Processing incoming {message\_type} message {message\_id\_wami} from {sender\_id\_wa} ({contact\_name}) for chat {chat\_id}")

    \# Prepare document for MongoDB  
    message\_doc \= {  
        "\_id": message\_id\_wami, \# Use WAMI as unique ID  
        "chat\_id": chat\_id,  
        "sender\_id": sender\_id\_wa, \# User sent this message  
        "recipient\_id": your\_phone\_id, \# Your business phone ID  
        "content": content or "", \# Ensure content is not None  
        "type": message\_type,  
        "timestamp": timestamp\_dt,  
        "status": "received", \# Status from your perspective  
        "metadata": { \# Store potentially useful metadata  
            "contact\_name": contact\_name,  
            "media\_info": media\_info \# Store media details (ID, mime\_type, location, contacts, reaction)  
            \# Add other fields if needed e.g., context for replies: message\_data.get('context')  
        },  
        "createdAt": datetime.now(timezone.utc) \# Your DB insertion time  
    }

    try:  
        \# \--- Store Message \---  
        \# Use update\_one with upsert to handle potential duplicate webhooks from Meta  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id\_wami},  
            {"$set": message\_doc},  
            upsert=True  
        )  
        log.debug(f"Message {message\_id\_wami} upserted in MongoDB.")

        \# \--- Update Chat \---  
        \# Set last message time, interaction time, contact name, increment unread count  
        \# Only increment unread if it's a message type that warrants attention (e.g., not a reaction?)  
        increment\_unread \= 1 if message\_type not in \['reaction', 'status'\] else 0  
        chat\_update\_result \= await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
            {"\_id": chat\_id},  
            {  
                "$set": {  
                    "contact\_id": sender\_id\_wa,  
                    "last\_message\_ts": timestamp\_dt,  
                    "contact\_name": contact\_name,  
                    "last\_interaction\_at": datetime.now(timezone.utc)  
                },  
                "$inc": {"unread\_count": increment\_unread},  
                "$setOnInsert": {  
                     "\_id": chat\_id, "status": "open", "mode": "human", \# Default mode  
                     "created\_at": datetime.now(timezone.utc)  
                }  
            },  
            upsert=True  
        )  
        log.debug(f"Chat {chat\_id} upserted in MongoDB. Matched: {chat\_update\_result.matched\_count}, Modified: {chat\_update\_result.modified\_count}, UpsertedId: {chat\_update\_result.upserted\_id}")

        \# \--- Broadcast via WebSocket \---  
        \# Send the \*stored\* doc (or a formatted version like WhatsAppMessageAPI)  
        try:  
             api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc) \# Validate/format for API  
             await ws\_manager.broadcast({  
                 "type": "new\_whatsapp\_message",  
                 "payload": api\_message.model\_dump() \# Send validated/formatted data  
             })  
        except Exception as ws\_err:  
             log.error(f"Failed to format or broadcast message {message\_id\_wami} via WebSocket: {ws\_err}")

        \# \--- Check Mode and Enqueue Agent Task \---  
        \# Check mode AFTER updating the chat document  
        chat\_doc \= await db\[WHATSAPP\_CHATS\_COLLECTION\].find\_one({"\_id": chat\_id})  
        if chat\_doc and chat\_doc.get("mode") \== "agent":  
            \# Only process text messages for the agent currently  
            if message\_type \== 'text':  
                log.info(f"Chat {chat\_id} is in 'agent' mode. Enqueuing agent processing task for message {message\_id\_wami}.")  
                celery\_app.send\_task(  
                    "app.worker.tasks\_whatsapp.process\_agent\_whatsapp\_message",  
                    args=\[chat\_id, message\_id\_wami\],  
                    kwargs={"trace\_id": trace\_id\_var.get()} \# Pass trace ID  
                    \# queue='whatsapp\_agent' \# Optional: route to specific queue  
                )  
            else:  
                log.info(f"Chat {chat\_id} is in 'agent' mode, but message type '{message\_type}' not processed by agent. Skipping task.")  
        else:  
             log.info(f"Chat {chat\_id} is in 'human' mode (or mode not found). No agent task enqueued.")

    except Exception as e:  
        log.exception(f"Error storing/processing incoming message {message\_id\_wami}: {e}")  
        \# Don't crash the webhook processor, Meta expects a 200 OK quickly.  
        \# Errors here should be monitored.

async def process\_status\_update(status\_update, db, log):  
    """Processes a message status update from the webhook."""  
    message\_id\_wami \= status\_update.get('id')  
    status\_val \= status\_update.get('status') \# sent, delivered, read, failed  
    timestamp\_unix \= int(status\_update.get('timestamp', 0))  
    timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)  
    chat\_id \= status\_update.get('recipient\_id') \# User who received the update

    if not message\_id\_wami or not status\_val or not chat\_id:  
        log.warning(f"Incomplete status update received: {status\_update}")  
        return

    log.info(f"Processing status update for message {message\_id\_wami}: '{status\_val}'")

    try:  
        \# Update the corresponding message in MongoDB  
        update\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id\_wami},  
            {"$set": {"status": status\_val, "status\_timestamp": timestamp\_dt}}  
        )  
        if update\_result.matched\_count \> 0:  
            log.debug(f"Message {message\_id\_wami} status updated to '{status\_val}' in MongoDB.")  
            \# Broadcast status update via WebSocket  
            await ws\_manager.broadcast({  
                "type": "whatsapp\_message\_status",  
                "payload": {  
                    "id": message\_id\_wami,  
                    "chat\_id": chat\_id,  
                    "status": status\_val,  
                    "timestamp": timestamp\_dt.isoformat()  
                }  
            })  
        else:  
            log.warning(f"Received status update for unknown message ID: {message\_id\_wami}")

        \# Handle failed status specifically if needed  
        if status\_val \== 'failed':  
            error\_info \= status\_update.get('errors', \[{}\])\[0\]  
            error\_code \= error\_info.get('code')  
            error\_title \= error\_info.get('title')  
            log.error(f"Message {message\_id\_wami} failed to send. Code: {error\_code}, Title: {error\_title}")  
            \# TODO: Implement retry logic or admin notification for failed messages

    except Exception as e:  
        log.exception(f"Error processing status update for message {message\_id\_wami}: {e}")

\# 3\. Send Message Endpoint (Called by FusionApp Human User)  
@router.post(  
    "/send",  
    response\_model=SendMessageResponse,  
    status\_code=status.HTTP\_202\_ACCEPTED, \# Accepted for async processing  
    tags=\["WhatsApp"\],  
    summary="Send a WhatsApp message via backend"  
)  
async def send\_whatsapp\_message\_api(  
    payload: SendMessagePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    """  
    Receives a message from the FusionApp frontend (human user)  
    and enqueues it to be sent via the Meta API.  
    """  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/send", recipient=payload.recipient\_wa\_id)  
    log.info(f"Received request to send {payload.type} message.")  
    log.debug(f"Send payload: {payload.model\_dump()}")

    if payload.type \!= "text":  
         log.error("Currently only sending 'text' messages is supported via this endpoint.")  
         raise HTTPException(status\_code=400, detail="Only text messages can be sent currently.")

    if not settings.META\_ACCESS\_TOKEN or not settings.META\_PHONE\_NUMBER\_ID:  
        log.error("WhatsApp API credentials not configured. Cannot send message.")  
        raise HTTPException(status\_code=503, detail="WhatsApp sending service not configured.")

    \# Generate an internal ID for tracking before WAMI is available  
    internal\_message\_id \= f"out\_{uuid.uuid4().hex}"  
    chat\_id \= f"whatsapp:+{payload.recipient\_wa\_id}" \# Reconstruct chat ID assuming it's the WA ID

    try:  
        db \= get\_database()  
        \# Save the outgoing message initiated by human user  
        message\_doc \= {  
            "\_id": internal\_message\_id, \# Use internal ID for now  
            "chat\_id": chat\_id,  
            "sender\_id": f"employee:{current\_user.username}", \# Mark sender as employee/human user  
            "recipient\_id": payload.recipient\_wa\_id, \# The user's WA ID number  
            "content": payload.content,  
            "type": payload.type,  
            "timestamp": datetime.now(timezone.utc), \# Time sent \*from\* FusionApp  
            "status": "pending\_queue", \# Mark as pending queue  
            "createdAt": datetime.now(timezone.utc)  
        }  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(message\_doc)  
        log.debug(f"Outgoing message {internal\_message\_id} stored in DB.")

        \# Enqueue Celery task to actually send the message via Meta API  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
            args=\[payload.recipient\_wa\_id, payload.content, internal\_message\_id\], \# Pass internal ID for status update  
            kwargs={"trace\_id": trace\_id} \# Pass trace ID  
            \# queue='whatsapp\_sending' \# Optional  
        )  
        log.info(f"Task enqueued to send message {internal\_message\_id}.")

        \# Also broadcast this message to \*other\* connected FusionApp instances immediately  
        try:  
             api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc)  
             await ws\_manager.broadcast({  
                 "type": "new\_whatsapp\_message",  
                 "payload": api\_message.model\_dump()  
             })  
        except Exception as ws\_err:  
             log.error(f"Failed to format/broadcast outgoing message {internal\_message\_id} via WS: {ws\_err}")

        return SendMessageResponse(status="queued", message\_id=internal\_message\_id, details="Message queued for sending.")

    except Exception as e:  
        log.exception("Error processing send message request.")  
        raise HTTPException(status\_code=500, detail="Failed to queue message for sending.")

\# 4\. Get Chat List Endpoint  
@router.get("/chats", response\_model=List\[WhatsAppChatAPI\], tags=\["WhatsApp"\], summary="Get recent WhatsApp chats")  
async def list\_whatsapp\_chats(  
    current\_user: CurrentUser, \# Requires JWT Auth  
    limit: int \= Query(default=50, gt=0, le=200),  
    skip: int \= Query(default=0, ge=0)  
):  
    """Retrieves a list of recent WhatsApp chats, ordered by last interaction."""  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/chats GET")  
    log.info(f"Fetching WhatsApp chat list (limit={limit}, skip={skip}).")

    try:  
        db \= get\_database()  
        chats\_cursor \= db\[WHATSAPP\_CHATS\_COLLECTION\].find(  
            {}, \# Add filters if needed (e.g., assigned\_to=current\_user.id)  
            {"\_id": 1, "contact\_id": 1, "contact\_name": 1, "mode": 1, "status": 1, "last\_message\_ts": 1, "unread\_count": 1} \# Projection  
        ).sort("last\_interaction\_at", \-1).skip(skip).limit(limit) \# Order by most recent interaction

        chats \= await chats\_cursor.to\_list(length=limit)  
        log.success(f"Retrieved {len(chats)} chats.")  
        \# Validate using Pydantic model list comprehension  
        return \[WhatsAppChatAPI.model\_validate(chat) for chat in chats\]

    except Exception as e:  
        log.exception("Error fetching WhatsApp chats.")  
        raise HTTPException(status\_code=500, detail="Failed to retrieve chat list.")

\# 5\. Get Messages for a Chat Endpoint  
@router.get("/chats/{chat\_id}/messages", response\_model=List\[WhatsAppMessageAPI\], tags=\["WhatsApp"\], summary="Get message history for a chat")  
async def get\_whatsapp\_chat\_messages(  
    chat\_id: str \= Path(..., description="The chat ID (usually the user's WA ID: whatsapp:+...)"),  
    current\_user: CurrentUser, \# Requires JWT Auth  
    limit: int \= Query(default=50, gt=0, le=200),  
    before\_ts: Optional\[datetime\] \= Query(None, description="Fetch messages before this timestamp (ISO format)") \# For pagination  
):  
    """Retrieves message history for a specific WhatsApp chat, ordered newest first."""  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/messages GET", chat\_id=chat\_id)  
    log.info(f"Fetching messages for chat (limit={limit}, before\_ts={before\_ts}).")

    \# TODO: Add authorization check \- can current\_user view messages for chat\_id?

    try:  
        db \= get\_database()  
        query\_filter \= {"chat\_id": chat\_id}  
        if before\_ts:  
             query\_filter\["timestamp"\] \= {"$lt": before\_ts}

        messages\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
            query\_filter  
        ).sort("timestamp", \-1).limit(limit) \# Newest first

        messages \= await messages\_cursor.to\_list(length=limit)  
        log.success(f"Retrieved {len(messages)} messages for chat.")  
        \# Validate using Pydantic model list comprehension  
        return \[WhatsAppMessageAPI.model\_validate(msg) for msg in messages\]

    except Exception as e:  
        log.exception(f"Error fetching messages for chat {chat\_id}.")  
        raise HTTPException(status\_code=500, detail="Failed to retrieve messages.")

\# 6\. Set Chat Mode Endpoint  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, tags=\["WhatsApp"\], summary="Set human/agent mode for a chat")  
async def set\_chat\_mode(  
    chat\_id: str \= Path(..., description="The chat ID to modify"),  
    payload: ChatModePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    """Sets the processing mode (human or agent) for a specific WhatsApp chat."""  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/mode POST", chat\_id=chat\_id)  
    log.info(f"Request received to set chat mode to '{payload.mode}'.")

    \# TODO: Add authorization check \- can current\_user modify this chat's mode?

    try:  
        db \= get\_database()  
        update\_result \= await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
            {"\_id": chat\_id},  
            {"$set": {"mode": payload.mode, "last\_mode\_change\_by": current\_user.username, "last\_mode\_change\_at": datetime.now(timezone.utc)}}  
        )

        if update\_result.matched\_count \== 0:  
            log.warning("Chat not found for mode update.")  
            raise HTTPException(status\_code=404, detail="Chat not found")

        if update\_result.modified\_count \== 0:  
             \# This might happen if the mode was already set to the requested value  
             log.info(f"Chat mode was already '{payload.mode}'. No change made.")  
             \# Return success anyway, or a specific status code like 304 Not Modified? Return success for simplicity.  
        else:  
             log.success(f"Chat mode successfully updated to '{payload.mode}'.")

        \# Optional: Broadcast mode change via WebSocket  
        await ws\_manager.broadcast({  
            "type": "whatsapp\_chat\_mode\_update",  
            "payload": {"chat\_id": chat\_id, "mode": payload.mode}  
        })

        return ChatModeResponse(chat\_id=chat\_id, new\_mode=payload.mode, status="updated")

    except Exception as e:  
        log.exception(f"Error updating mode for chat {chat\_id}.")  
        raise HTTPException(status\_code=500, detail="Failed to update chat mode.")  
\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/websocket.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, WebSocket, WebSocketDisconnect, Depends, Query \# Import Query  
from agent.websocket.connection\_manager import manager \# Import the manager instance  
\# Import authentication dependency  
from app.core.security import get\_current\_user\_from\_token, TokenData, CredentialsException  
from loguru import logger  
import os \# For API Key fallback  
import uuid

router \= APIRouter()

\# \--- Dependency for WebSocket Authentication \---  
\# Option 1: Use JWT Token passed as query parameter (less secure but common for WS)  
async def get\_user\_ws\_from\_query(  
    websocket: WebSocket,  
    token: str | None \= Query(None) \# Token passed as ?token=...  
) \-\> str: \# Return username or user ID  
    if token is None:  
        logger.warning(f"WS connection attempt from {websocket.client} without token.")  
        raise WebSocketDisconnect(code=1008, reason="Missing authentication token") \# Use WebSocketDisconnect exception

    try:  
        \# Reuse JWT decoding logic (adapt if needed for WS context)  
        token\_data \= await get\_current\_user\_from\_token(token) \# This expects header format, needs adjustment  
        \# Simplified validation for query token:  
        \# payload \= jwt.decode(token, settings.SECRET\_KEY, algorithms=\[settings.ALGORITHM\])  
        \# username \= payload.get("sub")  
        \# if not username: raise CredentialsException("Invalid token sub")  
        \# TODO: Implement proper decoding/validation for query param token  
        \# For now, just assume token is username if it matches test user for demo  
        if token \== "testuser\_token\_placeholder": \# Replace with real validation  
             logger.info(f"WS authenticated user (query token mock): testuser")  
             return "testuser" \# Placeholder  
        else:  
             raise CredentialsException("Invalid query token")

    except CredentialsException as e:  
         logger.warning(f"WS connection failed for {websocket.client}: {e.detail}")  
         raise WebSocketDisconnect(code=1008, reason=f"Authentication failed: {e.detail}") from e  
    except Exception as e:  
         logger.error(f"Unexpected error during WS authentication for {websocket.client}: {e}")  
         raise WebSocketDisconnect(code=1011, reason="Authentication error") from e

\# Option 2: Use Static API Key passed as query parameter  
async def verify\_ws\_api\_key(  
    websocket: WebSocket,  
    api\_key: str | None \= Query(None, alias="apiKey") \# ?apiKey=...  
) \-\> str: \# Return a generic identifier or user associated with key  
     expected\_api\_key \= settings.API\_KEY \# Use key from settings  
     if not expected\_api\_key or api\_key \!= expected\_api\_key:  
         logger.warning(f"WS connection rejected for {websocket.client}: Invalid API Key.")  
         raise WebSocketDisconnect(code=1008, reason="Invalid API Key")  
     user\_id \= f"api\_key\_user\_{expected\_api\_key\[:4\]}" \# Create generic ID based on key  
     logger.info(f"WS authenticated via API Key: {user\_id}")  
     return user\_id

\# \--- WebSocket Endpoint \---  
\# Choose ONE authentication method dependency (e.g., Depends(verify\_ws\_api\_key))  
@router.websocket("/updates", name="websocket\_updates")  
async def websocket\_endpoint(  
    websocket: WebSocket,  
    \# Choose authentication dependency:  
    user\_identifier: str \= Depends(verify\_ws\_api\_key) \# Using API Key via query param  
    \# user\_identifier: str \= Depends(get\_user\_ws\_from\_query) \# Alternative: using JWT via query param  
):  
    """  
    Handles WebSocket connections for real-time updates (e.g., WhatsApp messages)  
    to the FusionApp frontend. Requires authentication via query parameter  
    (apiKey or token \- choose one dependency).  
    """  
    log \= logger.bind(websocket\_client=f"{websocket.client.host}:{websocket.client.port}", user=user\_identifier)  
    await manager.connect(websocket, user\_id=user\_identifier)  
    try:  
        \# Send initial confirmation message  
        await manager.send\_personal\_message(  
            {"type": "status", "message": f"WebSocket connection successful for user {user\_identifier}."},  
            user\_identifier  
        )

        \# Keep connection alive and listen for optional messages from client  
        while True:  
            \# Typically, this WS might be primarily for server-\>client push,  
            \# but you can handle client-\>server messages if needed.  
            try:  
                data \= await websocket.receive\_text()  
                log.debug(f"Received WS message: {data}")  
                \# Example: Process keep-alive pings or specific client commands  
                if data.lower() \== 'ping':  
                    await websocket.send\_text('pong')  
                else:  
                    \# Handle other client messages if necessary  
                    await manager.send\_personal\_message({"type": "echo", "received": data}, user\_identifier)  
            except WebSocketDisconnect as e:  
                 \# Log clean disconnects  
                 log.info(f"WebSocket disconnected cleanly (code: {e.code}, reason: {e.reason})")  
                 break \# Exit loop on disconnect  
            except Exception as e:  
                 \# Log unexpected errors during receive/send  
                 log.exception(f"Error during WebSocket communication loop: {e}")  
                 \# Attempt to close gracefully before breaking  
                 await websocket.close(code=1011) \# Internal error  
                 break \# Exit loop on error

    except Exception as e:  
        \# Catch errors during the initial connect or handshake phase  
        log.exception(f"Unhandled WebSocket error: {e}")  
    finally:  
        \# Ensure disconnection in all cases (clean exit, errors)  
        if websocket in manager.active\_connections:  
            manager.disconnect(websocket, user\_id=user\_identifier)

\`\`\`

\---  
\*\*\`project-c/app/api/v1.py\`\*\*

\`\`\`python  
from fastapi import APIRouter

\# Import endpoint routers  
from app.api.endpoints import auth, command, status, whatsapp, websocket

router \= APIRouter()

\# Include endpoint routers with prefixes  
router.include\_router(auth.router, prefix="/auth", tags=\["Authentication"\])  
router.include\_router(command.router, prefix="/command", tags=\["Agent Commands"\])  
router.include\_router(status.router, prefix="/status", tags=\["Status"\])  
router.include\_router(whatsapp.router, prefix="/whatsapp", tags=\["WhatsApp Gateway"\])  
\# WebSocket router \- Note: prefix usually not needed for ws:// or wss:// endpoint itself  
\# Include it here for organization if desired, but client connects to the path directly.  
\# The path defined in websocket.py (@router.websocket("/updates")) is the key one.  
\# It will be accessible relative to the main app mount point.  
\# Including it here doesn't change the WS path, but keeps API v1 consistent.  
\# Clients will connect to ws://localhost:8000/ws/updates (assuming no app prefix)  
router.include\_router(websocket.router, prefix="/ws", tags=\["WebSocket"\])

\# Add more V1 routers as the application grows  
\# Example: router.include\_router(rules.router, prefix="/rules", tags=\["Rules Engine"\])

\`\`\`

\---  
\*\*\`project-c/app/main.py\`\*\*

\`\`\`python  
from fastapi import FastAPI, Request  
from contextlib import asynccontextmanager  
from loguru import logger  
from fastapi.middleware.cors import CORSMiddleware  
import sentry\_sdk  
from sentry\_sdk.integrations.fastapi import FastApiIntegration  
from sentry\_sdk.integrations.celery import CeleryIntegration  
from sentry\_sdk.integrations.redis import RedisIntegration  
from sentry\_sdk.integrations.logging import LoggingIntegration

from app.core.config import settings  
from app.core.logging\_config import setup\_logging, add\_trace\_id\_middleware  
from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection \# Import mongo funcs  
from app.api.v1 import router as api\_v1\_router  
\# Import function to initialize Arq Redis pool used by API endpoints  
from app.api.endpoints.message import initialize\_arq\_pool \# Corrected import path  
\# Or directly from whatsapp endpoint if it moves there:  
\# from app.api.endpoints.whatsapp import initialize\_arq\_pool

\# \--- Initialize Logging \---  
\# Call setup ASAP, before creating FastAPI app instance if possible  
setup\_logging()

\# \--- Initialize Sentry (Optional) \---  
if settings.SENTRY\_DSN:  
    try:  
        sentry\_logging \= LoggingIntegration(  
            level=logging.INFO,        \# Capture info and above as breadcrumbs  
            event\_level=logging.ERROR  \# Send errors as events  
        )  
        sentry\_sdk.init(  
            dsn=settings.SENTRY\_DSN,  
            integrations=\[  
                FastApiIntegration(),  
                CeleryIntegration(),  
                RedisIntegration(),  
                sentry\_logging,  
            \],  
            \# Set traces\_sample\_rate to 1.0 to capture 100%  
            \# of transactions for performance monitoring.  
            \# Adjust in production.  
            traces\_sample\_rate=1.0,  
            \# Set profiles\_sample\_rate to 1.0 to profile 100%  
            \# of sampled transactions. Adjust in production.  
            profiles\_sample\_rate=1.0,  
            \# Send PII data? Be careful in production.  
            send\_default\_pii=False,  
            \# Attach stacklocals? Useful for debugging, potential performance impact.  
            attach\_stacktrace=True,  
            \# Set environment based on your deployment context  
            \# environment="production" | "development"  
        )  
        logger.info("Sentry SDK initialized successfully.")  
    except Exception as e:  
        logger.error(f"Failed to initialize Sentry SDK: {e}", exc\_info=True)

\# \--- Lifespan Context Manager \---  
\# Handles startup and shutdown events like DB connections  
@asynccontextmanager  
async def lifespan(app: FastAPI):  
    logger.info("Application startup sequence initiated...")  
    \# Connect to MongoDB  
    await connect\_to\_mongo()  
    \# Initialize Arq Redis pool for API endpoints to use  
    await initialize\_arq\_pool() \# Initialize pool for enqueuing  
    yield \# Application runs here  
    logger.info("Application shutdown sequence initiated...")  
    \# Close Arq pool if initialized  
    \# (Arq library might handle this internally, check its docs)  
    \# global arq\_redis\_pool \# Access global pool defined in message endpoint  
    \# if arq\_redis\_pool:  
    \#     await arq\_redis\_pool.close()  
    \#     logger.info("Arq Redis pool closed.")  
    \# Close MongoDB connection  
    await close\_mongo\_connection()  
    logger.info("Application shutdown sequence finished.")

\# \--- Create FastAPI App Instance \---  
app \= FastAPI(  
    title=settings.PROJECT\_NAME,  
    description="Backend for PromptOS agent and WhatsApp communication.",  
    version="1.0.0",  
    lifespan=lifespan, \# Use lifespan manager  
    docs\_url=f"{settings.API\_V1\_STR}/docs", \# Place docs under v1 prefix  
    redoc\_url=f"{settings.API\_V1\_STR}/redoc",  
    openapi\_url=f"{settings.API\_V1\_STR}/openapi.json"  
)

\# \--- Add Middlewares \---  
\# IMPORTANT: Order matters. Middlewares execute top-down for requests, bottom-up for responses.

\# 1\. Trace ID Middleware (should be early to capture trace ID)  
app.middleware("http")(add\_trace\_id\_middleware)

\# 2\. Sentry Middleware (if enabled) \- Capture errors and performance  
if settings.SENTRY\_DSN:  
    \# SentryAsgiMiddleware is usually added automatically by the integration  
    \# app.add\_middleware(SentryAsgiMiddleware) \# Check if needed with FastAPI integration  
    pass \# Integration handles it

\# 3\. CORS Middleware (allow requests from frontend)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# CHANGE IN PRODUCTION to specific frontend origins  
    allow\_credentials=True,  
    allow\_methods=\["\*"\], \# Allow all standard methods  
    allow\_headers=\["\*"\], \# Allow all standard headers \+ custom ones like X-API-Key, Authorization  
)

\# 4\. Global Exception Handler (Optional \- FastAPI has default handling)  
\# from app.reasoning.error\_handler import GlobalExceptionMiddleware  
\# app.add\_middleware(GlobalExceptionMiddleware)

\# \--- Include API Routers \---  
app.include\_router(api\_v1\_router, prefix=settings.API\_V1\_STR)

\# \--- Root Endpoint \---  
@app.get("/", tags=\["Root"\], summary="Root health check")  
async def read\_root(request: Request):  
    """Basic endpoint to check if the API is running."""  
    logger.info("Root endpoint '/' accessed.")  
    \# Example accessing trace ID from request state (if middleware adds it)  
    \# trace\_id \= request.state.trace\_id if hasattr(request.state, 'trace\_id') else 'N/A'  
    return {"message": f"Welcome to {settings.PROJECT\_NAME}"}

\# \--- Optional: Add custom exception handlers here \---  
\# @app.exception\_handler(SomeCustomException)  
\# async def custom\_exception\_handler(request: Request, exc: SomeCustomException): ...

\# \--- Allow running with \`python app/main.py\` for simple debugging \---  
\# Note: Uvicorn CLI is the preferred way to run in most cases.  
if \_\_name\_\_ \== "\_\_main\_\_":  
    import uvicorn  
    logger.warning("Running application directly using 'python app/main.py'. Use 'uvicorn app.main:app \--reload' for development.")  
    uvicorn.run(  
        "app.main:app",  
        host="0.0.0.0",  
        port=8000,  
        log\_level=settings.LOG\_LEVEL.lower(), \# Match uvicorn log level  
        reload=False \# No reload when run this way  
    )

\`\`\`

\---  
\*\*\`project-c/run\_worker.sh\`\*\*

\`\`\`bash  
\#\!/bin/bash

\# This script starts the Celery worker.  
\# Ensure it's executable: chmod \+x run\_worker.sh

\# Activate virtual environment if running locally and venv exists  
\# VENV\_PATH="./venv" \# Adjust path if needed  
\# if \[ \-d "$VENV\_PATH" \]; then  
\#   echo "Activating virtual environment..."  
\#   source "$VENV\_PATH/bin/activate"  
\# else  
\#   echo "Virtual environment not found at $VENV\_PATH, assuming dependencies are installed globally..."  
\# fi

\# Set PYTHONPATH if necessary (often needed if run outside Docker whereWORKDIR is set)  
export PYTHONPATH=$(pwd):$PYTHONPATH

echo "Starting Celery worker..."  
echo "Broker URL: $CELERY\_BROKER\_URL" \# Log URLs from environment  
echo "Result Backend: $CELERY\_RESULT\_BACKEND"  
echo "Log Level: ${LOG\_LEVEL:-INFO}" \# Use default INFO if not set

\# Run the Celery worker  
\# \-A points to the Celery application instance  
\# \-l sets the log level  
\# \-P specifies the execution pool (prefork is default, gevent/eventlet are options for high I/O)  
\# \-c sets the concurrency level (number of worker processes/threads)

celery \-A app.worker.celery\_app worker \--loglevel=${LOG\_LEVEL:-INFO} \-P prefork \-c ${CELERY\_WORKER\_CONCURRENCY:-4}  
\# Use gevent for high I/O tasks (pip install celery\[gevent\]):  
\# celery \-A app.worker.celery\_app worker \--loglevel=${LOG\_LEVEL:-INFO} \-P gevent \-c ${CELERY\_WORKER\_CONCURRENCY:-50}

\# Optional: Run Celery Beat for scheduled tasks (if beat\_schedule is defined)  
\# Ensure only ONE beat instance runs for your deployment.  
\# echo "Starting Celery Beat scheduler..."  
\# celery \-A app.worker.celery\_app beat \--loglevel=${LOG\_LEVEL:-INFO} \--scheduler=django\_celery\_beat.schedulers:DatabaseScheduler \# Example with DB scheduler  
\# celery \-A app.worker.celery\_app beat \--loglevel=${LOG\_LEVEL:-INFO} \# Default scheduler

echo "Celery worker process finished."  
\`\`\`

\---

This concludes the full code listing for the \*\*Project C Backend\*\*. Please ensure you follow the setup instructions in the \`README.md\`, especially creating the \`.env\` file, enabling \`pgvector\`, running Prisma migrations, and creating the vector index in PostgreSQL.

No, that's the \*\*complete set of backend code files\*\* for \*\*Project C\*\* as we generated and refined it in our conversation.

Let's recap what's included in the response above:

1\.  \*\*Configuration Files:\*\*  
    \*   \`.env.example\`: Template for environment variables.  
    \*   \`.gitignore\`: Specifies files/folders to ignore in Git.  
    \*   \`requirements.txt\`: Lists all Python dependencies.  
    \*   \`README.md\`: Comprehensive documentation, setup, and usage guide.  
    \*   \`Dockerfile\`: Instructions to build the Docker image for the application.  
    \*   \`docker-compose.yml\`: Orchestrates the backend app, worker, database (PostgreSQL+pgvector), and cache (Redis) using Docker.  
    \*   \`run\_worker.sh\`: Script to start the Celery worker process.

2\.  \*\*Application Core (\`app/core/\`):\*\*  
    \*   \`config.py\`: Loads and validates settings from \`.env\`.  
    \*   \`logging\_config.py\`: Configures Loguru for structured logging and sets up trace ID handling.  
    \*   \`security.py\`: Handles password hashing, JWT creation/verification, and user authentication dependencies.

3\.  \*\*Database (\`app/db/\`):\*\*  
    \*   \`client.py\`: Manages the Prisma client connection lifecycle.  
    \*   \`schema.prisma\`: Defines the database schema (Messages, Embeddings, Rules) for PostgreSQL, including the \`Unsupported("vector")\` type.

4\.  \*\*API Models (\`app/models/\`):\*\*  
    \*   Pydantic models defining the structure of data for API requests and responses (\`auth.py\`, \`command.py\`, \`message.py\`, \`memory.py\`, \`user.py\`, \`api\_common.py\`, \`whatsapp.py\`).

5\.  \*\*Validation Schemas (\`app/schemas/\`):\*\*  
    \*   Additional Pydantic models if more complex validation or internal data structures are needed (\`message.py\`).

6\.  \*\*Services (\`app/services/\`):\*\*  
    \*   \`ai\_service.py\`: Handles interactions with OpenAI and Gemini APIs for chat completion, including fallback logic.  
    \*   \`embedding\_service.py\`: Handles generating text embeddings using OpenAI.  
    \*   \`transcription\_service.py\`: Handles audio transcription using OpenAI Whisper (includes placeholder for fetching audio from URL).  
    \*   \`whatsapp\_service.py\`: (Stub/Basic Implementation) Contains function to \*send\* messages via Meta API.  
    \*   \`mcp\_service.py\`: (Placeholder) Structure for the Model Context Protocol client and registry.

7\.  \*\*Agent Tools (\`app/tools/\`):\*\*  
    \*   \`basic\_actions.py\`: Placeholders for the agent's core actions (\`sync\_env\`, \`push\_zip\`, \`generate\_architecture\`).

8\.  \*\*Worker (\`app/worker/\`):\*\*  
    \*   \`celery\_app.py\`: Configures the Celery application instance, broker, and result backend.  
    \*   \`tasks\_agent.py\`: Defines Celery tasks related to processing agent commands.  
    \*   \`tasks\_whatsapp.py\`: Defines Celery tasks related to processing incoming WhatsApp messages in agent mode and sending outgoing messages.

9\.  \*\*WebSocket (\`app/websocket/\`):\*\*  
    \*   \`connection\_manager.py\`: Class to manage active WebSocket connections.

10\. \*\*API Endpoints (\`app/api/\`):\*\*  
    \*   \`endpoints/auth.py\`: Handles user login and token generation.  
    \*   \`endpoints/command.py\`: Handles receiving commands for the PromptOS agent.  
    \*   \`endpoints/status.py\`: Provides a basic health check endpoint.  
    \*   \`endpoints/whatsapp.py\`: Handles Meta webhook verification and event processing, sending messages, managing chats/messages, and setting chat modes.  
    \*   \`endpoints/websocket.py\`: Handles WebSocket connections for real-time updates.  
    \*   \`v1.py\`: Aggregates all v1 endpoint routers.

11\. \*\*Application Entry Point (\`app/main.py\`):\*\*  
    \*   Creates the FastAPI application instance.  
    \*   Configures lifespan events (DB connect/disconnect).  
    \*   Adds middlewares (CORS, Trace ID, Sentry).  
    \*   Includes the v1 API router.  
    \*   Defines the root endpoint.

12\. \*\*Initialization Files (\`\_\_init\_\_.py\`):\*\*  
    \*   Included in all necessary directories to make them Python packages.

This constitutes the \*\*entire backend codebase\*\* for Project C as generated. The next steps involve setting up the environment, running migrations, creating the vector index, starting the services (app and worker), and then developing the \`fusion-app\` frontend to interact with this backend.

—-

Okay, let's proceed with generating the \*\*initial, clean structure and code\*\* for \*\*Plan 1\*\*, which involves:

\*   \*\*Backend (\`promptos\_backend\`):\*\* FastAPI, MongoDB, Celery, basic stubs for WhatsApp Gateway, WebSockets, AI Service, and Agent command processing.  
\*   \*\*Frontend (\`fusion\_app\`):\*\* React, Vite, Zustand, Tailwind, with \`FusionShell\` and placeholders for \`WhatsAppView\` and \`ChatGPTView\`, including placeholders for API calls and WebSocket connections.

This provides the complete starting point we agreed upon.

\---  
\*\*PART 1: Backend (\`promptos\_backend\`) Setup\*\*  
\---

\*\*1. Create Project Directory:\*\*

\`\`\`bash  
mkdir promptos\_backend  
cd promptos\_backend  
\# Optional: Create a Python virtual environment  
\# python \-m venv venv  
\# source venv/bin/activate \# or .\\venv\\Scripts\\activate on Windows  
\`\`\`

\*\*2. Create Files and Folders:\*\*

\`\`\`bash  
\# Create main app structure  
mkdir \-p app/api/endpoints app/core app/db app/models app/schemas app/services app/tools app/worker app/websocket

\# Create \_\_init\_\_.py files  
touch app/\_\_init\_\_.py  
touch app/api/\_\_init\_\_.py  
touch app/api/endpoints/\_\_init\_\_.py  
touch app/core/\_\_init\_\_.py  
touch app/db/\_\_init\_\_.py  
touch app/models/\_\_init\_\_.py  
touch app/schemas/\_\_init\_\_.py  
touch app/services/\_\_init\_\_.py  
touch app/tools/\_\_init\_\_.py  
touch app/worker/\_\_init\_\_.py  
touch app/websocket/\_\_init\_\_.py

\# Create main Python files (will add content next)  
touch app/main.py  
touch app/api/v1.py  
touch app/api/endpoints/auth.py  
touch app/api/endpoints/command.py  
touch app/api/endpoints/status.py  
touch app/api/endpoints/whatsapp.py  
touch app/api/endpoints/websocket.py  
touch app/core/config.py  
touch app/core/logging\_config.py  
touch app/core/security.py  
touch app/db/mongo\_client.py  
touch app/db/schemas.py  
touch app/models/api\_common.py  
touch app/models/auth.py  
touch app/models/command.py  
touch app/models/whatsapp.py  
touch app/services/ai\_service.py  
touch app/services/whatsapp\_service.py  
touch app/services/mcp\_service.py  
touch app/tools/basic\_actions.py  
touch app/worker/celery\_app.py  
touch app/worker/tasks\_agent.py  
touch app/worker/tasks\_whatsapp.py  
touch app/websocket/connection\_manager.py

\# Create other project files  
touch .env.example  
touch .gitignore  
touch requirements.txt  
touch Dockerfile  
touch docker-compose.yml  
touch README.md  
\`\`\`

\---  
\*\*3. Populate Files (Backend Code)\*\*  
\---

\*\*\`promptos\_backend/.env.example\`\*\*

\`\`\`dotenv  
\# Backend Configuration  
PROJECT\_NAME="PromptOS Backend"  
MONGODB\_URI="mongodb://mongo:27017/promptos\_db" \# Default for docker-compose  
\# MONGODB\_URI="mongodb://localhost:27017/promptos\_db" \# For local run without docker  
CELERY\_BROKER\_URL="redis://redis:6379/0" \# Default for docker-compose  
\# CELERY\_BROKER\_URL="redis://localhost:6379/0" \# For local run without docker  
CELERY\_RESULT\_BACKEND="redis://redis:6379/1" \# Default for docker-compose  
\# CELERY\_RESULT\_BACKEND="redis://localhost:6379/1" \# For local run without docker

\# AI Services API Keys  
OPENAI\_API\_KEY="sk-..." \# REQUIRED  
GEMINI\_API\_KEY="" \# Optional

\# Security  
SECRET\_KEY="\!\!\!GENERATE\_A\_STRONG\_SECRET\_KEY\!\!\!" \# REQUIRED \- Use: openssl rand \-hex 32  
ALGORITHM="HS256"  
ACCESS\_TOKEN\_EXPIRE\_MINUTES=60  
API\_KEY="promptos\_secret\_key\_123" \# REQUIRED \- Static API Key for simple auth/WS connection

\# Logging  
LOG\_LEVEL="INFO" \# DEBUG, INFO, WARNING, ERROR, CRITICAL

\# WhatsApp / Meta API (REQUIRED FOR WHATSAPP FUNCTIONALITY)  
META\_APP\_SECRET="" \# Your Meta App Secret  
META\_ACCESS\_TOKEN="" \# Your WhatsApp Business API Access Token (Permanent or System User)  
META\_PHONE\_NUMBER\_ID="" \# The Phone Number ID from your Meta App  
META\_VERIFY\_TOKEN="your\_strong\_verify\_token" \# Define a custom string for webhook setup

\# Sentry (Optional)  
SENTRY\_DSN="" \# Ex: "https://your\_key@your\_host/your\_project\_id"  
\`\`\`

\*\*\`promptos\_backend/.gitignore\`\*\*

\`\`\`gitignore  
\# Environments  
.env  
.env.\*  
\!.env.example  
.venv  
env/  
venv/  
ENV/  
env.bak/  
venv.bak/

\# Python cache  
\_\_pycache\_\_/  
\*.py\[cod\]  
\*$py.class

\# Distribution / packaging  
build/  
dist/  
\*.egg-info/  
\*.egg

\# Logs  
\*.log  
logs/  
\*.log.\*

\# OS generated files  
.DS\_Store  
Thumbs.db

\# IDEs / Editors  
.vscode/  
.idea/  
\*.swp  
\*\~

\# Runtime files  
celerybeat-schedule  
celerybeat.pid  
\*.pid

\# Test outputs  
htmlcov/  
.pytest\_cache/  
.coverage\*  
nosetests.xml  
coverage.xml

\# Docker  
docker-compose.override.yml  
\`\`\`

\*\*\`promptos\_backend/requirements.txt\`\*\*

\`\`\`txt  
fastapi\[all\]\>=0.110.0  
uvicorn\[standard\]\>=0.27.0  
motor\>=3.3.2  
celery\>=5.3.6  
redis\>=5.0.1  
\# flower\>=2.0.1 \# Optional: Celery monitoring UI  
python-dotenv\>=1.0.0  
pydantic-settings\>=2.1.0  
loguru\>=0.7.2  
openai\>=1.14.0  
\# google-generativeai\>=0.4.0 \# Uncomment if using Gemini  
python-jose\[cryptography\]\>=3.3.0  
passlib\[bcrypt\]\>=1.7.4  
httpx\>=0.26.0  
\# sentry-sdk\[fastapi,celery,redis\]\>=1.40.0 \# Uncomment if using Sentry  
\`\`\`

\*\*\`promptos\_backend/app/core/config.py\`\*\*

\`\`\`python  
from pydantic\_settings import BaseSettings, SettingsConfigDict  
from functools import lru\_cache  
from loguru import logger  
from pathlib import Path  
import warnings

\# Helper function find\_dotenv\_path (same as before)  
def find\_dotenv\_path(filename='.env', raise\_error\_if\_not\_found=False, usecwd=False) \-\> str | None:  
    if usecwd or '\_\_file\_\_' not in globals(): start\_dir \= Path.cwd()  
    else: start\_dir \= Path(\_\_file\_\_).resolve().parent  
    current\_dir \= start\_dir  
    for \_ in range(10):  
        env\_path \= current\_dir / filename  
        if env\_path.is\_file(): logger.debug(f"Found .env file at: {env\_path}"); return str(env\_path)  
        parent\_dir \= current\_dir.parent  
        if parent\_dir \== current\_dir: break  
        current\_dir \= parent\_dir  
    if not usecwd and '\_\_file\_\_' in globals(): \# Try CWD as fallback if not found upwards from file path  
         env\_path\_cwd \= Path.cwd() / filename  
         if env\_path\_cwd.is\_file(): logger.debug(f"Found .env file at CWD: {env\_path\_cwd}"); return str(env\_path\_cwd)  
    logger.debug(f"{filename} not found in parent directories of {start\_dir} or CWD.")  
    if raise\_error\_if\_not\_found: raise IOError(f'{filename} not found')  
    return None

class Settings(BaseSettings):  
    PROJECT\_NAME: str \= "PromptOS Backend"  
    API\_V1\_STR: str \= "/api/v1"  
    LOG\_LEVEL: str \= "INFO"

    MONGODB\_URI: str  
    CELERY\_BROKER\_URL: str  
    CELERY\_RESULT\_BACKEND: str

    OPENAI\_API\_KEY: str  
    GEMINI\_API\_KEY: str | None \= None

    SECRET\_KEY: str \# For JWT  
    ALGORITHM: str \= "HS256"  
    ACCESS\_TOKEN\_EXPIRE\_MINUTES: int \= 60  
    API\_KEY: str \# Static API Key

    META\_APP\_SECRET: str | None \= None  
    META\_ACCESS\_TOKEN: str | None \= None  
    META\_PHONE\_NUMBER\_ID: str | None \= None  
    META\_VERIFY\_TOKEN: str | None \= None

    SENTRY\_DSN: str | None \= None

    DEFAULT\_TEST\_USERNAME: str \= "testuser"  
    DEFAULT\_TEST\_PASSWORD: str \= "testpassword"

    model\_config \= SettingsConfigDict(  
        env\_file=(find\_dotenv\_path('.env'), find\_dotenv\_path('.env.local')), \# Load .env first, then .local potentially overrides  
        env\_file\_encoding='utf-8',  
        extra='ignore',  
        case\_sensitive=False,  
    )

@lru\_cache()  
def get\_settings() \-\> Settings:  
    logger.info("Loading application settings...")  
    env\_file\_path \= find\_dotenv\_path('.env') or find\_dotenv\_path('.env.local')  
    if env\_file\_path:  
        logger.info(f"Loading environment variables from: {env\_file\_path}")  
    else:  
        logger.warning("No .env file found. Loading settings from environment variables only.")

    try:  
        settings\_instance \= Settings()  
        \# Basic validation  
        required\_vars \= \['MONGODB\_URI', 'CELERY\_BROKER\_URL', 'CELERY\_RESULT\_BACKEND', 'OPENAI\_API\_KEY', 'SECRET\_KEY', 'API\_KEY'\]  
        missing \= \[k for k in required\_vars if not getattr(settings\_instance, k)\]  
        if missing:  
            raise ValueError(f"Missing critical environment variables: {', '.join(missing)}")

        if settings\_instance.SECRET\_KEY \== "\!\!\!GENERATE\_A\_STRONG\_SECRET\_KEY\!\!\!":  
            warnings.warn("SECURITY WARNING: Using default SECRET\_KEY. Please generate and set a strong secret key\!")

        logger.info("Settings loaded successfully.")  
        \# Log loaded settings masked in config loading if needed (see previous examples)  
        return settings\_instance  
    except Exception as e:  
        logger.critical(f"CRITICAL ERROR loading settings: {e}", exc\_info=True)  
        raise SystemExit(f"Failed to load critical settings: {e}")

settings \= get\_settings()  
\`\`\`

\*\*\`promptos\_backend/app/core/logging\_config.py\`\*\*

\`\`\`python  
import sys  
import logging  
from loguru import logger  
from app.core.config import settings  
import uuid  
import contextvars  
from typing import cast

trace\_id\_var: contextvars.ContextVar\[str | None\] \= contextvars.ContextVar("trace\_id", default=None)

class InterceptHandler(logging.Handler):  
    \# (InterceptHandler Code \- same as previous response)  
    def emit(self, record: logging.LogRecord):  
        try: level \= logger.level(record.levelname).name  
        except ValueError: level \= record.levelno  
        frame \= logging.currentframe(); depth \= 0  
        while frame and frame.f\_code.co\_filename \== logging.\_\_file\_\_: frame \= frame.f\_back; depth \+= 1  
        if frame is None: frame \= logging.currentframe(); depth \= 0  
        trace\_id \= trace\_id\_var.get(); log\_context \= {"trace\_id": trace\_id or "NONE"}  
        logger.opt(depth=depth, exception=record.exc\_info, lazy=True).bind(\*\*log\_context).log(level, record.getMessage())

def setup\_logging():  
    \# (setup\_logging Code \- same as previous response)  
    logger.info("Configuring Loguru logging...")  
    logging.basicConfig(handlers=\[InterceptHandler()\], level=0, force=True)  
    logger.remove()  
    logger.add(  
        sys.stderr, level=settings.LOG\_LEVEL.upper(),  
        format=( "\<green\>{time:YYYY-MM-DD HH:mm:ss.SSS}\</green\> | \<level\>{level: \<8}\</level\> | "  
                 "\<cyan\>{name}:{function}:{line}\</cyan\> | \<magenta\>TID:{extra\[trace\_id\]:\>12.12}\</magenta\> | \<level\>{message}\</level\>" ),  
        enqueue=True, backtrace=True, diagnose=(settings.LOG\_LEVEL.upper() \== "DEBUG"),  
    )  
    logger.info(f"Loguru configured. Log level set to: {settings.LOG\_LEVEL.upper()}")

async def add\_trace\_id\_middleware(request, call\_next):  
    \# (add\_trace\_id\_middleware Code \- same as previous response)  
    request\_trace\_id \= request.headers.get("X-Request-ID") or str(uuid.uuid4())  
    token \= trace\_id\_var.set(request\_trace\_id)  
    with logger.contextualize(trace\_id=request\_trace\_id):  
        client\_host \= request.client.host if request.client else "unknown\_client"  
        logger.info(f"Request START: {request.method} {request.url.path} Client: {client\_host}")  
        start\_time \= datetime.now(timezone.utc); response \= None \# Define response here  
        try:  
            response \= await call\_next(request)  
            response.headers\["X-Trace-ID"\] \= request\_trace\_id  
            duration\_ms \= (datetime.now(timezone.utc) \- start\_time).total\_seconds() \* 1000  
            logger.info(f"Request END: {request.method} {request.url.path} Status: {response.status\_code} Duration: {duration\_ms:.2f}ms")  
            return response  
        except Exception as e:  
             duration\_ms \= (datetime.now(timezone.utc) \- start\_time).total\_seconds() \* 1000  
             logger.exception(f"Unhandled exception during request processing. Duration: {duration\_ms:.2f}ms")  
             \# Ensure trace ID is added even on error responses if not handled by FastAPI's default handler  
             if response: response.headers\["X-Trace-ID"\] \= request\_trace\_id  
             raise e  
        finally:  
            trace\_id\_var.reset(token)

\# Need datetime and timezone for middleware  
from datetime import datetime, timezone  
\`\`\`

\*\*\`promptos\_backend/app/core/security.py\`\*\*

\`\`\`python  
\# (Code for security.py remains the same as previous response)  
\# Includes: TokenData, pwd\_context, oauth2\_scheme, Exceptions,  
\# verify\_password, get\_password\_hash, create\_access\_token,  
\# get\_current\_user\_from\_token, get\_current\_active\_user (mock), CurrentUser  
from datetime import datetime, timedelta, timezone  
from fastapi import Depends, HTTPException, status  
from fastapi.security import OAuth2PasswordBearer, OAuth2PasswordRequestForm  
from jose import JWTError, jwt  
from passlib.context import CryptContext  
from pydantic import ValidationError, BaseModel  
from typing import Annotated, Optional  
from loguru import logger  
from app.core.config import settings

class TokenData(BaseModel):  
    username: Optional\[str\] \= None  
pwd\_context \= CryptContext(schemes=\["bcrypt"\], deprecated="auto")  
oauth2\_scheme \= OAuth2PasswordBearer(tokenUrl=f"{settings.API\_V1\_STR}/auth/login")  
CredentialsException \= HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Could not validate credentials", headers={"WWW-Authenticate": "Bearer"})  
InactiveUserException \= HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Inactive user")  
PermissionException \= HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Operation not permitted")

def verify\_password(plain\_password: str, hashed\_password: str) \-\> bool:  
    try: return pwd\_context.verify(plain\_password, hashed\_password)  
    except Exception as e: logger.error(f"Error verifying password: {e}"); return False

def get\_password\_hash(password: str) \-\> str: return pwd\_context.hash(password)

def create\_access\_token(data: dict, expires\_delta: timedelta | None \= None) \-\> str:  
    to\_encode \= data.copy(); now \= datetime.now(timezone.utc)  
    if expires\_delta: expire \= now \+ expires\_delta  
    else: expire \= now \+ timedelta(minutes=settings.ACCESS\_TOKEN\_EXPIRE\_MINUTES)  
    to\_encode.update({"exp": expire, "iat": now, "nbf": now})  
    if "sub" not in to\_encode or not to\_encode\["sub"\]: logger.error("Attempted to create JWT token without 'sub' claim."); raise ValueError("Missing 'sub' claim in token data")  
    try: encoded\_jwt \= jwt.encode(to\_encode, settings.SECRET\_KEY, algorithm=settings.ALGORITHM); logger.debug(f"Created access token expiring at {expire.isoformat()} for subject: {to\_encode\['sub'\]}"); return encoded\_jwt  
    except Exception as e: logger.exception(f"Error encoding JWT token: {e}"); raise

async def get\_current\_user\_from\_token(token: Annotated\[str, Depends(oauth2\_scheme)\]) \-\> TokenData:  
    log \= logger.bind(service="Auth"); try: payload \= jwt.decode(token, settings.SECRET\_KEY, algorithms=\[settings.ALGORITHM\], options={"verify\_aud": False}); username: str | None \= payload.get("sub"); if username is None: log.warning("Token validation failed: missing 'sub' (username) claim."); raise CredentialsException; token\_data \= TokenData(username=username); log.debug(f"Token validated successfully for user: {username}"); return token\_data  
    except jwt.ExpiredSignatureError: log.warning("Token validation failed: Signature has expired."); raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Token has expired", headers={"WWW-Authenticate": "Bearer error=\\"invalid\_token\\", error\_description=\\"The token has expired\\""})  
    except jwt.JWTClaimsError as e: log.warning(f"Token validation failed: Invalid claims \- {e}"); raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail=f"Invalid token claims: {e}", headers={"WWW-Authenticate": "Bearer error=\\"invalid\_token\\", error\_description=\\"Invalid claims\\""})  
    except JWTError as e: log.warning(f"JWT Error during token validation: {e}"); raise CredentialsException from e  
    except ValidationError as e: log.warning(f"Token data model validation error: {e}"); raise CredentialsException from e

async def get\_current\_active\_user(current\_user\_token\_data: Annotated\[TokenData, Depends(get\_current\_user\_from\_token)\]) \-\> TokenData:  
    username \= current\_user\_token\_data.username; log \= logger.bind(service="Auth", username=username); log.debug(f"Checking active status for user: {username}")  
    \# \--- Replace with actual DB User Lookup & Active Check \---  
    if username \== settings.DEFAULT\_TEST\_USERNAME: log.info(f"Authenticated active user (mock verification): {username}"); return current\_user\_token\_data  
    else: log.error(f"User '{username}' not found or inactive (mock verification)."); raise CredentialsException  
    \# \--- End Mock Implementation \---

CurrentUser \= Annotated\[TokenData, Depends(get\_current\_active\_user)\]  
\# Replace TokenData with actual User DB model type when implemented  
\`\`\`

\*\*\`promptos\_backend/app/db/mongo\_client.py\`\*\*

\`\`\`python  
from motor.motor\_asyncio import AsyncIOMotorClient, AsyncIOMotorDatabase  
from app.core.config import settings  
from loguru import logger  
from typing import Optional

\_mongo\_client: Optional\[AsyncIOMotorClient\] \= None  
\_mongo\_db: Optional\[AsyncIOMotorDatabase\] \= None

async def connect\_to\_mongo():  
    """Establishes and verifies connection to MongoDB on application startup."""  
    global \_mongo\_client, \_mongo\_db  
    if \_mongo\_client and \_mongo\_db:  
        logger.info("MongoDB connection already established.")  
        return

    logger.info(f"Connecting to MongoDB at {settings.MONGODB\_URI}...")  
    try:  
        \# Set serverSelectionTimeoutMS to handle connection errors faster  
        \_mongo\_client \= motor.motor\_asyncio.AsyncIOMotorClient(  
            settings.MONGODB\_URI,  
            uuidRepresentation='standard', \# Recommended setting  
            serverSelectionTimeoutMS=5000 \# Timeout after 5 seconds if server not found  
        )  
        \# Extract DB name from URI or use a default  
        \# This parsing is basic, might need adjustment for complex URIs  
        db\_name \= settings.MONGODB\_URI.split('/')\[-1\].split('?')\[0\]  
        if not db\_name or '@' in db\_name: \# Handle case where db name might be missing or after @  
            db\_name \= "promptos\_db" \# Fallback DB name  
            logger.warning(f"Could not parse DB name from URI, using default: {db\_name}")

        \_mongo\_db \= \_mongo\_client\[db\_name\]

        \# Verify connection by pinging the admin database  
        await \_mongo\_client.admin.command('ping')  
        logger.success(f"MongoDB connection successful to database '{db\_name}'.")  
    except Exception as e:  
        logger.critical(f"FATAL: Failed to connect to MongoDB: {e}", exc\_info=True)  
        \_mongo\_client \= None  
        \_mongo\_db \= None  
        \# Allow the application to potentially start but log critical error,  
        \# or raise SystemExit to force shutdown. Depending on desired behavior.  
        \# raise SystemExit(f"MongoDB connection failed: {e}")  
        logger.error("Proceeding without MongoDB connection. DB operations will fail.")

async def close\_mongo\_connection():  
    """Closes the MongoDB connection on application shutdown."""  
    global \_mongo\_client, \_mongo\_db  
    if \_mongo\_client:  
        logger.info("Closing MongoDB connection...")  
        try:  
            \_mongo\_client.close() \# Close the client  
            \_mongo\_client \= None  
            \_mongo\_db \= None  
            logger.info("MongoDB connection closed.")  
        except Exception as e:  
            logger.error(f"Error closing MongoDB connection: {e}")

def get\_database() \-\> AsyncIOMotorDatabase:  
    """  
    Returns the application's connected MongoDB database instance.  
    Raises RuntimeError if the database is not connected/initialized.  
    """  
    if \_mongo\_db is None:  
        \# This indicates a problem during startup connection  
        logger.critical("Attempted to get database instance, but it's not available.")  
        raise RuntimeError("MongoDB database is not connected or initialized.")  
    return \_mongo\_db

\# Example usage within an endpoint or service:  
\# from app.db.mongo\_client import get\_database  
\# async def some\_function():  
\#     try:  
\#         db \= get\_database()  
\#         result \= await db.my\_collection.find\_one({"\_id": "some\_id"})  
\#         ...  
\#     except RuntimeError as e:  
\#         logger.error(f"Database access error: {e}")  
\#         \# Handle DB unavailability  
\`\`\`

\*\*\`promptos\_backend/app/db/schemas.py\`\*\*

\`\`\`python  
from pydantic import BaseModel, Field  
from datetime import datetime  
from typing import List, Dict, Any, Optional

\# Pydantic schemas corresponding to MongoDB document structures.  
\# Useful for validating data retrieved from Mongo or structuring complex queries.

class TimestampGroup(BaseModel):  
    original: Optional\[datetime\] \= None  
    created\_at\_pg: Optional\[datetime\] \= None \# If migrated  
    processed\_at: Optional\[datetime\] \= None  
    migration: Optional\[datetime\] \= None

class ProcessingMetadata(BaseModel):  
    watcher\_flags: List\[str\] \= \[\]  
    \# Add other processing fields, e.g., agent\_model\_used, confidence\_score

class RelationshipData(BaseModel):  
    response\_to\_id: Optional\[str\] \= None  
    \# Add other relations, e.g., thread\_id, related\_docs

class MigrationContext(BaseModel):  
    agent\_id: str  
    context\_id: str  
    tool\_used: str  
    tags: List\[str\] \= \[\]  
    trace\_id: str  
    migration\_timestamp: datetime

class WhatsAppMessageDoc(BaseModel):  
    id: str \= Field(..., alias="\_id") \# Map \_id  
    external\_id: Optional\[str\] \= None  
    chat\_id: str  
    user\_id: Optional\[str\] \= None \# Can be same as chat\_id for user messages  
    sender\_id: str \# Who sent it (user wa\_id, agent, system, employee:id)  
    recipient\_id: Optional\[str\] \= None \# Who received it (your number\_id, user wa\_id)  
    content: str  
    type: str  
    intent: Optional\[str\] \= None  
    status: Optional\[str\] \= None \# received, pending\_send, sent, delivered, read, failed\_send, agent\_error  
    status\_timestamp: Optional\[datetime\] \= None  
    timestamps: TimestampGroup  
    processing\_metadata: ProcessingMetadata  
    relationships: RelationshipData  
    migration\_context: Optional\[MigrationContext\] \= None \# Present if migrated  
    metadata: Optional\[Dict\[str, Any\]\] \= None \# Original webhook metadata etc.

    class Config:  
        populate\_by\_name \= True  
        json\_encoders \= { datetime: lambda dt: dt.isoformat() }

class WhatsAppChatDoc(BaseModel):  
    id: str \= Field(..., alias="\_id") \# Chat ID (e.g., user's wa\_id)  
    contact\_id: str  
    contact\_name: Optional\[str\] \= None  
    status: str \= Field(default="open") \# open, closed, archived  
    mode: str \= Field(default="human") \# human, agent  
    last\_message\_ts: Optional\[datetime\] \= None  
    unread\_count: int \= 0  
    created\_at: datetime  
    last\_interaction\_at: Optional\[datetime\] \= None  
    last\_mode\_change\_by: Optional\[str\] \= None  
    last\_mode\_change\_at: Optional\[datetime\] \= None  
    \# assigned\_employee\_id: Optional\[str\] \= None \# Example: if chats can be assigned

    class Config:  
         populate\_by\_name \= True  
         json\_encoders \= { datetime: lambda dt: dt.isoformat() }  
\`\`\`

\*\*\`promptos\_backend/app/models/api\_common.py\`\*\*

\`\`\`python  
from pydantic import BaseModel, Field  
from typing import Optional

class StatusResponse(BaseModel):  
    """Generic status response model."""  
    status: str \= Field(..., description="Overall status (e.g., 'ok', 'error', 'partially\_degraded')")  
    message: Optional\[str\] \= Field(None, description="Optional descriptive message")

class DetailResponse(BaseModel):  
    """Generic detail response, often used for errors."""  
    detail: str \= Field(..., description="Detailed message, typically describing an error")

class AcceptedResponse(BaseModel):  
    """Response for successful asynchronous task queuing."""  
    status: str \= "accepted"  
    messageId: Optional\[str\] \= Field(None, description="The ID of the message accepted/created")  
    job\_id: Optional\[str\] \= Field(None, description="The ID of the background job enqueued (e.g., Celery task ID)")  
\`\`\`

\*\*\`promptos\_backend/app/models/auth.py\`\*\*

\`\`\`python  
from pydantic import BaseModel  
from typing import Optional

class Token(BaseModel):  
    """Schema for the JWT access token response."""  
    access\_token: str  
    token\_type: str \= "bearer"

class TokenData(BaseModel):  
    """Schema for data encoded within the JWT token (payload)."""  
    username: Optional\[str\] \= None  
    \# Add other fields like user\_id, scopes if needed  
    \# user\_id: Optional\[str\] \= None  
    \# scopes: list\[str\] \= \[\]  
\`\`\`

\*\*\`promptos\_backend/app/models/command.py\`\*\*

\`\`\`python  
from pydantic import BaseModel, Field, ConfigDict  
from typing import Optional, Dict, Any

class CommandRequest(BaseModel):  
    """Schema for sending a command to the PromptOS agent."""  
    prompt: str \= Field(..., min\_length=1, description="The natural language command for the agent")  
    context: Optional\[Dict\[str, Any\]\] \= Field(None, description="Additional context or parameters for the command execution")  
    user\_id: Optional\[str\] \= Field(None, description="Identifier of the user initiating the command (if different from authenticated user)")

    model\_config \= ConfigDict(  
        extra='forbid', \# Prevent unexpected fields  
        json\_schema\_extra={  
            "example": {  
                "prompt": "Deploy the staging branch of the 'reporting-service' to production.",  
                "context": {"target\_env": "production", "confirm": True},  
                "user\_id": "devops\_user\_1"  
            }  
        }  
    )

class CommandResponse(BaseModel):  
    """Schema for the response after submitting/executing a command."""  
    status: str \= Field(..., description="Status of the command (e.g., 'accepted', 'completed', 'failed', 'executing')")  
    message: str \= Field(..., description="A summary message about the command status or result")  
    details: Optional\[Dict\[str, Any\]\] \= Field(None, description="Optional dictionary with detailed results, logs, or links")  
    job\_id: Optional\[str\] \= Field(None, description="Background Job ID (e.g., Celery task ID) if execution is asynchronous")

    model\_config \= ConfigDict(  
         json\_schema\_extra={  
            "example\_accepted": {  
                "status": "accepted",  
                "message": "Command received and queued for execution.",  
                "details": None,  
                "job\_id": "f8a5b9c2-..."  
            },  
             "example\_completed": {  
                "status": "completed",  
                "message": "Service 'reporting-service' deployed successfully to production.",  
                "details": {"deployment\_url": "https://reporting.example.com", "version": "v1.2.3"},  
                "job\_id": "f8a5b9c2-..."  
            }  
        }  
    )  
\`\`\`

\*\*\`promptos\_backend/app/models/whatsapp.py\`\*\*

\`\`\`python  
from pydantic import BaseModel, Field, field\_validator, ConfigDict  
from typing import List, Optional, Dict, Any, Union  
from datetime import datetime

\# \--- Models for Meta Webhook Payload \---  
\# (Webhook models \- same as previous response)  
class WhatsAppWebhookText(BaseModel): body: str  
class WhatsAppWebhookMedia(BaseModel): id: str; mime\_type: Optional\[str\] \= None; sha256: Optional\[str\] \= None; caption: Optional\[str\] \= None; filename: Optional\[str\] \= None  
class WhatsAppWebhookLocation(BaseModel): latitude: float; longitude: float; name: Optional\[str\] \= None; address: Optional\[str\] \= None  
class WhatsAppWebhookContactProfile(BaseModel): name: str  
class WhatsAppWebhookContact(BaseModel): profile: WhatsAppWebhookContactProfile; wa\_id: str  
class WhatsAppWebhookMessageContext(BaseModel): from\_number: Optional\[str\] \= Field(None, alias="from"); id: Optional\[str\] \= None  
class WhatsAppWebhookMessage(BaseModel): id: str; from\_number: str \= Field(..., alias="from"); timestamp: str; type: str; text: Optional\[WhatsAppWebhookText\] \= None; image: Optional\[WhatsAppWebhookMedia\] \= None; audio: Optional\[WhatsAppWebhookMedia\] \= None; document: Optional\[WhatsAppWebhookMedia\] \= None; location: Optional\[WhatsAppWebhookLocation\] \= None; contacts: Optional\[List\[Dict\]\] \= None; sticker: Optional\[WhatsAppWebhookMedia\] \= None; reaction: Optional\[Dict\] \= None; context: Optional\[WhatsAppWebhookMessageContext\] \= None; model\_config \= ConfigDict(populate\_by\_name=True)  
class WhatsAppWebhookStatus(BaseModel): id: str; recipient\_id: str; status: str; timestamp: str; conversation: Optional\[Dict\] \= None; pricing: Optional\[Dict\] \= None; errors: Optional\[List\[Dict\]\] \= None  
class WhatsAppWebhookValue(BaseModel): messaging\_product: str; metadata: Dict\[str, Any\]; contacts: Optional\[List\[WhatsAppWebhookContact\]\] \= None; messages: Optional\[List\[WhatsAppWebhookMessage\]\] \= None; statuses: Optional\[List\[WhatsAppWebhookStatus\]\] \= None  
class WhatsAppWebhookChange(BaseModel): value: WhatsAppWebhookValue; field: str  
class WhatsAppWebhookEntry(BaseModel): id: str; changes: List\[WhatsAppWebhookChange\]  
class WhatsAppWebhookPayload(BaseModel): object: str; entry: List\[WhatsAppWebhookEntry\]

\# \--- Models for API Endpoints \---  
class SendMessagePayload(BaseModel):  
    recipient\_wa\_id: str \= Field(..., description="Recipient's WhatsApp ID (phone number only, e.g., 15551234567)", pattern=r"^\\d+$")  
    content: str \= Field(..., min\_length=1, description="Text content of the message")  
    type: str \= Field(default="text", description="Currently only 'text' is supported via this simple payload")  
    model\_config \= ConfigDict(json\_schema\_extra={"example": {"recipient\_wa\_id": "15551234567", "content": "Your order has shipped\!"}})

class SendMessageResponse(BaseModel):  
    status: str \# e.g., "queued", "failed"  
    internal\_message\_id: Optional\[str\] \= None \# The ID used internally before sending  
    meta\_message\_id: Optional\[str\] \= None \# WAMI if returned immediately by Meta (less common)  
    details: Optional\[str\] \= None

class ChatModePayload(BaseModel):  
    mode: str \= Field(..., description="Set mode to 'human' or 'agent'")  
    @field\_validator('mode')  
    @classmethod  
    def mode\_must\_be\_valid(cls, v: str):  
        if v not in \['human', 'agent'\]: raise ValueError("Mode must be either 'human' or 'agent'"); return v

class ChatModeResponse(BaseModel):  
    chat\_id: str  
    new\_mode: str  
    status: str \# e.g., "updated", "no\_change"

\# \--- Models for Retrieving Data \---  
class WhatsAppMessageAPI(BaseModel):  
    id: str \= Field(..., alias="\_id") \# WAMI  
    chat\_id: str  
    sender\_id: str \# user wa\_id, agent, system, employee:id  
    recipient\_id: str | None \= None \# your number\_id or user wa\_id  
    content: str  
    type: str  
    timestamp: datetime \# Original WA timestamp  
    status: Optional\[str\] \= None \# sent, delivered, read, failed, received, pending\_send, pending\_queue...  
    status\_timestamp: Optional\[datetime\] \= None  
    metadata: Optional\[Dict\[str, Any\]\] \= None \# Include things like contact\_name, media\_info if needed  
    createdAt: datetime \# When stored in \*your\* DB

    model\_config \= ConfigDict(from\_attributes=True, populate\_by\_name=True, json\_encoders={datetime: lambda dt: dt.isoformat()})

class WhatsAppChatAPI(BaseModel):  
    id: str \= Field(..., alias="\_id") \# Chat ID (user wa\_id)  
    \# contact\_id: str \# Often same as id for 1-on-1  
    contact\_name: Optional\[str\] \= None  
    mode: str \# human, agent  
    status: str \# open, closed  
    last\_message\_ts: Optional\[datetime\] \= None \# Timestamp of last message in chat  
    unread\_count: int \= 0  
    last\_interaction\_at: Optional\[datetime\] \= None \# When your system last interacted

    model\_config \= ConfigDict(from\_attributes=True, populate\_by\_name=True, json\_encoders={datetime: lambda dt: dt.isoformat()})

\`\`\`

\*\*\`project-c/app/models/user.py\`\*\*

\`\`\`python  
from pydantic import BaseModel, Field, EmailStr, ConfigDict  
from typing import Optional

\# Define base schema for common user fields (used for responses)  
class UserBase(BaseModel):  
    username: str \= Field(..., description="Unique username for login")  
    name: Optional\[str\] \= Field(None, description="User's display name")  
    isActive: bool \= Field(..., alias="isActive", description="Whether the user account is active")

\# Schema for reading user data from DB including hashed password (internal use)  
class UserInDB(UserBase):  
    id: str \# Assuming UUID string from DB (adjust if different)  
    hashedPassword: str \= Field(..., alias="hashedPassword")

    model\_config \= ConfigDict(  
        from\_attributes=True, \# Read from ORM/DB object  
        populate\_by\_name=True, \# Allow using aliases  
    )

\# Schema for API response (public user data, excludes password)  
class UserPublic(UserBase):  
    id: str \# Assuming UUID string

    model\_config \= ConfigDict(  
        from\_attributes=True,  
        populate\_by\_name=True,  
         json\_schema\_extra={  
            "example": {  
                "id": "a1b2c3d4-e5f6-7890-1234-567890abcdef",  
                "username": "testuser",  
                "name": "Test User",  
                "isActive": True,  
            }  
        }  
    )

\# Schema for creating a new user (API input)  
\# This might not be needed if users aren't created via API, but good practice  
class UserCreate(BaseModel):  
    username: str \= Field(..., min\_length=3)  
    password: str \= Field(..., min\_length=8)  
    name: Optional\[str\] \= None  
    \# email: Optional\[EmailStr\] \= None

    model\_config \= ConfigDict(extra='forbid')  
\`\`\`

\*\*\`project-c/app/schemas/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'schemas' directory a package  
\# Imports can be added here for convenience if desired  
\# from .message import MessageProcessingResult  
\`\`\`

\*\*\`project-c/app/schemas/message.py\`\*\*

\`\`\`python  
from pydantic import BaseModel  
from typing import Optional, List

class MessageProcessingResult(BaseModel):  
    """  
    Schema representing the outcome of the asynchronous message processing task  
    (potentially used internally or returned by status endpoints).  
    """  
    status: str \# e.g., "success", "error", "in\_progress"  
    message\_id: str  
    intent: Optional\[str\] \= None  
    flags: List\[str\] \= \[\]  
    response\_message\_id: Optional\[str\] \= None  
    error\_reason: Optional\[str\] \= None \# Include if status is "error"  
\`\`\`

\*\*\`project-c/app/services/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'services' directory a package  
\`\`\`

\*\*\`project-c/app/services/ai\_service.py\`\*\*

\`\`\`python  
import asyncio  
from openai import AsyncOpenAI, OpenAIError  
from google.generativeai import GenerativeModel, configure as configure\_google\_ai  
from google.generativeai.types import GenerationConfig, HarmCategory, HarmBlockThreshold, GenerateContentResponse, Content, Part  
from app.core.config import settings  
from loguru import logger  
from typing import List, Dict, Union, AsyncGenerator, cast, Optional \# Added Optional  
from app.core.logging\_config import trace\_id\_var

\# (Initialize Clients \- aclient\_openai, gemini\_model \- same as before)  
aclient\_openai: AsyncOpenAI | None \= None; gemini\_model: GenerativeModel | None \= None  
if settings.OPENAI\_API\_KEY:  
    try: aclient\_openai \= AsyncOpenAI(api\_key=settings.OPENAI\_API\_KEY, max\_retries=2, timeout=45.0); logger.info('\[AI Service\] OpenAI client initialized.')  
    except Exception as e: logger.error(f'\[AI Service\] Failed to initialize OpenAI client: {e}')  
else: logger.warning('\[AI Service\] OPENAI\_API\_KEY not found. OpenAI features disabled.')  
if settings.GEMINI\_API\_KEY:  
    try:  
        configure\_google\_ai(api\_key=settings.GEMINI\_API\_KEY); gemini\_model\_name \= getattr(settings, 'GEMINI\_MODEL', "gemini-1.5-flash-latest"); gemini\_model \= GenerativeModel(gemini\_model\_name); logger.info(f'\[AI Service\] Gemini client initialized: {gemini\_model\_name}.')  
    except Exception as e: logger.error(f'\[AI Service\] Failed to initialize Gemini client: {e}')  
else: logger.warning('\[AI Service\] GEMINI\_API\_KEY not found. Gemini features disabled.')

\# (Safety/Gen Configs and Types \- gemini\_safety\_settings\_default, gemini\_generation\_config\_default, OpenAIMessage \- same as before)  
gemini\_safety\_settings\_default \= \[ { "category": HarmCategory.HARM\_CATEGORY\_HARASSMENT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, { "category": HarmCategory.HARM\_CATEGORY\_HATE\_SPEECH, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, { "category": HarmCategory.HARM\_CATEGORY\_SEXUALLY\_EXPLICIT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, { "category": HarmCategory.HARM\_CATEGORY\_DANGEROUS\_CONTENT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, \]  
gemini\_generation\_config\_default \= GenerationConfig(temperature=0.7)  
OpenAIMessage \= Dict\[str, str\]

\# (Helper: convert\_openai\_to\_gemini \- same as before)  
def convert\_openai\_to\_gemini(messages: List\[OpenAIMessage\]) \-\> List\[Content\]:  
    gemini\_messages: List\[Content\] \= \[\]; current\_role \= None; current\_parts: List\[Part\] \= \[\]  
    if not messages: return gemini\_messages  
    for msg in messages:  
        role \= msg.get("role"); content \= msg.get("content", ""); gemini\_role \= "model" if role \== "assistant" else "user"  
        if role \== "system": \# Basic prepend/note handling for system prompt  
            if gemini\_messages and gemini\_messages\[0\].get("role") \== "user": gemini\_messages\[0\]\['parts'\]\[0\]\['text'\] \= f"\[System Prompt: {content}\]\\n\\n{gemini\_messages\[0\]\['parts'\]\[0\]\['text'\]}"  
            elif current\_role \== "user": current\_parts.append(Part(text=f"\\n\[System Note: {content}\]"))  
            else:  
                if current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
                current\_role \= "user"; current\_parts \= \[Part(text=f"\[System Note: {content}\]")\]  
            continue  
        if current\_role \== gemini\_role: current\_parts.append(Part(text=content))  
        else:  
            if current\_role and current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
            current\_role \= gemini\_role; current\_parts \= \[Part(text=content)\]  
    if current\_role and current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))  
    return gemini\_messages

\# (Helper: \_openai\_stream\_processor \- same as before)  
async def \_openai\_stream\_processor(stream: AsyncGenerator, log: logger, is\_fallback: bool \= False) \-\> AsyncGenerator\[str, None\]:  
    fb\_prefix \= "(FB) " if is\_fallback else ""; chunk\_count \= 0  
    try:  
        async for chunk in stream:  
            content \= chunk.choices\[0\].delta.content  
            if content: chunk\_count \+= 1; yield content  
        log.info(f"{fb\_prefix}OpenAI stream finished successfully ({chunk\_count} chunks).")  
    except Exception as e\_stream: log.error(f"Error during {fb\_prefix}OpenAI stream processing: {e\_stream}", exc\_info=True); yield f"\\n\[STREAM\_ERROR{'(FB)' if is\_fallback else ''}: OpenAI failed: {e\_stream}\]"

\# (Helper: \_gemini\_stream\_processor \- same as before)  
async def \_gemini\_stream\_processor(stream: AsyncGenerator, log: logger, provider\_name: str, is\_fallback: bool \= False) \-\> AsyncGenerator\[str, None\]:  
    fb\_prefix \= "(FB) " if is\_fallback else ""; chunk\_count \= 0  
    try:  
         async for chunk in stream:  
            if not hasattr(chunk, 'text') or chunk.text is None: block\_reason \= getattr(getattr(chunk, 'prompt\_feedback', None), 'block\_reason', 'Unknown'); log.warning(f"Gemini {fb\_prefix}stream chunk blocked/empty. Reason: {block\_reason}"); continue  
            chunk\_count \+= 1; yield chunk.text  
    except Exception as e\_stream\_gm: log.error(f"Error during Gemini {fb\_prefix}stream processing: {e\_stream\_gm}", exc\_info=True); yield f"\\n\[STREAM\_ERROR{'(FB)' if is\_fallback else ''}: Gemini failed: {e\_stream\_gm}\]"  
    finally: log.info(f"Gemini {fb\_prefix}stream finished ({chunk\_count} chunks).")

\# \--- Main AI Service Function \---  
async def generate\_chat\_response(  
    messages: List\[OpenAIMessage\],  
    use\_gemini\_fallback: bool \= True,  
    stream: bool \= False,  
    model\_override: Optional\[str\] \= None \# Allow specifying model per call  
) \-\> Union\[str, AsyncGenerator\[str, None\]\]:  
    """Generates chat response using OpenAI or Gemini, with fallback and streaming."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="AI\_Service")  
    \# (Function logic remains the same as previous response \- attempts primary, then fallback, handles stream/non-stream)  
    if not messages: log.warning("generate\_chat\_response called with empty messages."); async def empty\_gen(): yield ""; return empty\_gen() if stream else ""  
    openai\_model\_to\_use \= model\_override or settings.EMBEDDING\_MODEL \# FIX: Use actual chat model name from settings or override  
    gemini\_model\_instance \= gemini\_model  
    primary\_provider \= 'openai' if aclient\_openai else 'gemini'; secondary\_provider \= 'gemini' if primary\_provider \== 'openai' else 'openai'; provider\_used \= primary\_provider  
    log.info(f"Attempting chat completion. Primary: {primary\_provider}, Fallback: {use\_gemini\_fallback}, Stream: {stream}, Model: {openai\_model\_to\_use if primary\_provider=='openai' else 'Gemini'}")  
    try: \# Attempt Primary  
        if provider\_used \== 'openai' and aclient\_openai:  
            if stream: response\_stream \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7, stream=True); log.info("OpenAI stream initiated."); return \_openai\_stream\_processor(response\_stream, log)  
            else: completion \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7); result \= completion.choices\[0\].message.content; if result: log.info("OpenAI chat completion successful."); return result; else: log.warning("OpenAI empty content."); raise ValueError("OpenAI empty content")  
        elif provider\_used \== 'gemini' and gemini\_model\_instance:  
            gemini\_messages \= convert\_openai\_to\_gemini(messages); log.debug(f"Converted to Gemini format: {gemini\_messages}"); if not gemini\_messages: raise ValueError("No messages to send to Gemini after conversion.");  
            if stream: response\_stream \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, stream=True, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default); log.info("Gemini stream initiated."); return \_gemini\_stream\_processor(response\_stream, log, provider\_used)  
            else: response \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default);  
            if not response.candidates or not response.candidates\[0\].content.parts: block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty'); log.error(f"Gemini response blocked/empty. Reason: {block\_reason}"); raise ValueError(f"Gemini response blocked/empty. Reason: {block\_reason}")  
            result \= "".join(part.text for part in response.candidates\[0\].content.parts if hasattr(part, 'text') and part.text);  
            if result: log.info("Gemini chat completion successful."); return result; else: log.warning("Gemini returned empty text content."); raise ValueError("Gemini empty text")  
        else: raise RuntimeError(f"Primary AI provider '{provider\_used}' not available.")  
    except Exception as e\_primary: \# Handle Primary Failure  
        log.error(f"Primary provider ({provider\_used}) failed: {e\_primary}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")  
        if not use\_gemini\_fallback or secondary\_provider \== primary\_provider: error\_msg \= f"Primary provider failed: {e\_primary}"; if stream: async def err\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_msg}\]"; return err\_gen(); else: raise e\_primary  
        \# Attempt Fallback  
        provider\_used \= secondary\_provider; log.warning(f"Falling back to {provider\_used}...")  
        try:  
            if provider\_used \== 'openai' and aclient\_openai:  
                if stream: response\_stream \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7, stream=True); log.info("Fallback OpenAI stream initiated."); return \_openai\_stream\_processor(response\_stream, log, is\_fallback=True)  
                else: completion \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=messages, temperature=0.7); result \= completion.choices\[0\].message.content; if result: log.info("Fallback OpenAI successful."); return result; else: raise ValueError("Fallback OpenAI empty content.")  
            elif provider\_used \== 'gemini' and gemini\_model\_instance:  
                gemini\_messages \= convert\_openai\_to\_gemini(messages); if not gemini\_messages: raise ValueError("Failed to convert messages for Gemini fallback.")  
                if stream: response\_stream \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, stream=True, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default); log.info("Fallback Gemini stream initiated."); return \_gemini\_stream\_processor(response\_stream, log, provider\_used, is\_fallback=True)  
                else: response \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default);  
                if not response.candidates or not response.candidates\[0\].content.parts: block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty'); raise ValueError(f"Fallback Gemini blocked/empty. Reason: {block\_reason}")  
                result \= "".join(part.text for part in response.candidates\[0\].content.parts if hasattr(part, 'text') and part.text);  
                if result: log.info("Fallback Gemini successful."); return result; else: raise ValueError("Fallback Gemini empty content.")  
            else: raise RuntimeError(f"Fallback AI provider '{provider\_used}' not available.")  
        except Exception as e\_fallback: \# Handle Fallback Failure  
            log.error(f"Fallback provider ({provider\_used}) also failed: {e\_fallback}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")  
            error\_message \= f"All AI providers failed. Primary ({primary\_provider}): {e\_primary}. Fallback ({provider\_used}): {e\_fallback}"  
            if stream: async def both\_fail\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_message}\]"; return both\_fail\_gen()  
            else: raise RuntimeError(error\_message) from e\_fallback \# Raise combined error  
\`\`\`

\---  
\*\*\`project-c/app/services/embedding\_service.py\`\*\*

\`\`\`python  
from openai import AsyncOpenAI, OpenAIError  
from app.core.config import settings  
from loguru import logger  
from typing import List, Optional  
from app.core.logging\_config import trace\_id\_var

\# Initialize OpenAI client  
aclient\_embedding: AsyncOpenAI | None \= None  
if settings.OPENAI\_API\_KEY:  
    try:  
        aclient\_embedding \= AsyncOpenAI(api\_key=settings.OPENAI\_API\_KEY, max\_retries=3, timeout=20.0)  
        logger.info(f'\[Embedding Service\] OpenAI client initialized for model {settings.EMBEDDING\_MODEL}.')  
    except Exception as e:  
        logger.error(f'\[Embedding Service\] Failed to initialize OpenAI client: {e}')  
else:  
    logger.warning('\[Embedding Service\] OPENAI\_API\_KEY not found. Embedding generation disabled.')

async def generate\_embedding(text: str) \-\> Optional\[List\[float\]\]:  
    """Generates embedding using configured OpenAI model."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="Embedding\_Service")

    if not aclient\_embedding: log.error("OpenAI client unavailable."); return None  
    if not text or not isinstance(text, str): log.warning("Invalid input."); return None

    text\_to\_embed \= text.strip().replace("\\n", " ")  
    if not text\_to\_embed: log.warning("Empty text after cleaning."); return None

    \# TODO: Add proper truncation based on model's token limit (e.g., 8191 for ada-002)  
    \# text\_to\_embed \= truncate\_text(text\_to\_embed, 8000\)

    log.info(f"Generating embedding (model: {settings.EMBEDDING\_MODEL}, len: {len(text\_to\_embed)}, start: '{text\_to\_embed\[:50\]}...')")

    try:  
        response \= await aclient\_embedding.embeddings.create(  
            input=\[text\_to\_embed\],  
            model=settings.EMBEDDING\_MODEL,  
            \# dimensions=settings.EMBEDDING\_DIMENSIONS \# Uncomment ONLY if reducing dimensions for supported models  
        )

        if not response.data or not response.data\[0\].embedding:  
            log.error("Embedding response missing data."); return None

        embedding \= response.data\[0\].embedding  
        actual\_dimensions \= len(embedding)

        \# Critical check for pgvector fixed-dimension index  
        if actual\_dimensions \!= settings.EMBEDDING\_DIMENSIONS:  
             log.critical(f"Dimension Mismatch\! Model '{settings.EMBEDDING\_MODEL}' returned {actual\_dimensions} dims, but DB configured for {settings.EMBEDDING\_DIMENSIONS}. Cannot save.")  
             \# Do NOT return the wrong dimension embedding if the DB index requires a specific size.  
             return None \# Indicate failure due to mismatch

        log.success(f"Embedding generated successfully. Dimension: {actual\_dimensions}")  
        return embedding

    except OpenAIError as e:  
        log.error(f"OpenAI API error: Status={e.status\_code} Message={e.message}", exc\_info=True); return None  
    except Exception as e:  
        log.exception(f"Unexpected error: {e}"); return None

\`\`\`

\---  
\*\*\`project-c/app/services/transcription\_service.py\`\*\*

\`\`\`python  
from app.core.config import settings  
from loguru import logger  
import asyncio  
from typing import Optional  
from openai import AsyncOpenAI, OpenAIError  
\# Import client from ai\_service to reuse connection  
from app.services.ai\_service import aclient\_openai  
from app.core.logging\_config import trace\_id\_var \# Import trace ID context var

async def transcribe\_audio(audio\_data: bytes, filename: str \= "audio.opus") \-\> Optional\[str\]:  
     """Transcribes audio data using OpenAI Whisper API."""  
     log \= logger.bind(trace\_id=trace\_id\_var.get(), service="Transcription\_Service")

     if not aclient\_openai:  
         log.error("OpenAI client not available for transcription."); return None  
     if not audio\_data or not isinstance(audio\_data, bytes) or len(audio\_data) \< 100:  
         log.warning(f"Invalid/empty audio data (size: {len(audio\_data)} bytes)."); return None

     log.info(f"Attempting transcription for '{filename}' (size: {len(audio\_data)} bytes)...")  
     try:  
         response \= await aclient\_openai.audio.transcriptions.create(  
             model="whisper-1",  
             file=(filename, audio\_data),  
             response\_format="text" \# Request plain text directly  
         )  
         \# When response\_format="text", the response \*is\* the string  
         transcription \= response if isinstance(response, str) else None

         if transcription:  
             log.success(f"Transcription successful: '{transcription\[:100\]}...'"); return transcription.strip()  
         else:  
             log.warning("Transcription returned empty text or unexpected format."); return None  
     except OpenAIError as e:  
          log.error(f"OpenAI API error during transcription: Status={e.status\_code} Message={e.message}", exc\_info=True); return None  
     except Exception as e:  
         log.exception(f"Unexpected error during transcription: {e}"); return None  
\`\`\`

\---  
\*\*\`project-c/app/services/whatsapp\_service.py\`\*\*

\`\`\`python  
from app.core.config import settings  
from loguru import logger  
import httpx \# For making calls to Meta API  
from typing import Optional, Dict, Any, Tuple  
from app.core.logging\_config import trace\_id\_var

\# \--- Constants \---  
META\_GRAPH\_API\_VERSION \= "v19.0" \# Use a specific, recent version  
META\_GRAPH\_API\_URL \= f"https://graph.facebook.com/{META\_GRAPH\_API\_VERSION}"

async def send\_whatsapp\_text\_message(recipient\_wa\_id: str, message\_text: str) \-\> Tuple\[bool, Optional\[str\]\]:  
    """  
    Sends a text message using the WhatsApp Business API (Meta Graph API).

    Args:  
        recipient\_wa\_id: Recipient's WA ID (phone number ONLY, no '+').  
        message\_text: The text content.

    Returns:  
        Tuple: (success: bool, wami: Optional\[str\]) WAMI if send API call succeeds.  
    """  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="WhatsAppService")

    if not all(\[settings.META\_ACCESS\_TOKEN, settings.META\_PHONE\_NUMBER\_ID\]):  
        log.error("WhatsApp API creds missing. Cannot send."); return False, None

    api\_url \= f"{META\_GRAPH\_API\_URL}/{settings.META\_PHONE\_NUMBER\_ID}/messages"  
    headers \= {"Authorization": f"Bearer {settings.META\_ACCESS\_TOKEN}", "Content-Type": "application/json"}  
    payload \= {  
        "messaging\_product": "whatsapp", "to": recipient\_wa\_id, "type": "text",  
        "text": {"preview\_url": False, "body": message\_text}  
    }

    log.info(f"Sending WA message to {recipient\_wa\_id}...")  
    log.debug(f"Payload: {payload}") \# Careful logging message content

    try:  
        async with httpx.AsyncClient(timeout=20.0) as client: \# Increased timeout  
            response \= await client.post(api\_url, headers=headers, json=payload)  
        response\_data \= response.json()  
        log.debug(f"Meta API Response Status: {response.status\_code}, Body: {response\_data}")

        if 200 \<= response.status\_code \< 300:  
            wami \= response\_data.get("messages", \[{}\])\[0\].get("id")  
            if wami: log.success(f"WA message sent to {recipient\_wa\_id}. WAMI: {wami}"); return True, wami  
            else: log.warning(f"WA message sent to {recipient\_wa\_id}, but WAMI missing."); return True, None  
        else:  
            error\_info \= response\_data.get("error", {}); error\_message \= error\_info.get("message", "Unknown API error")  
            log.error(f"Failed send WA to {recipient\_wa\_id}. Code: {response.status\_code}, Message: {error\_message}"); return False, None  
    except httpx.RequestError as e: log.error(f"HTTP request error sending WA: {e}", exc\_info=True); return False, None  
    except Exception as e: log.exception(f"Unexpected error sending WA: {e}"); return False, None

\# \--- TODO: Add other functions (download media, mark read) \---  
\`\`\`

\---  
\*\*\`project-c/app/services/mcp\_service.py\`\*\*

\`\`\`python  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
import httpx \# Added for actual calls  
from pydantic import BaseModel, ValidationError \# For schema validation  
from typing import Dict, Any, Optional

\# \--- MCP Tool Registry \---  
class MCPRegistry:  
    \# Define tools with Pydantic models for schemas  
    \# Example Schemas (Define these properly, perhaps in a separate schemas file)  
    class GetWeatherParams(BaseModel): location: str; unit: str \= "celsius"  
    class GetWeatherResponse(BaseModel): temperature: float; condition: str; unit: str  
    class ProcessPaymentParams(BaseModel): amount: float; currency: str; userId: str  
    class ProcessPaymentResponse(BaseModel): transactionId: str; status: str

    \_tools \= {  
        "get\_weather": {  
            "description": "Get the current weather for a specific location.",  
            "endpoint": "https://api.weatherapi.com/v1/current.json", \# EXAMPLE External URL  
            "method": "GET",  
            "params\_schema": GetWeatherParams, \# Use Pydantic model  
            "response\_schema": GetWeatherResponse, \# Use Pydantic model  
            "auth\_required": "WEATHER\_API\_KEY" \# Example: Indicates env var needed for auth  
        },  
        "process\_payment": {  
            "description": "Process a payment using the payment gateway.",  
            "endpoint": "/api/v1/internal/payment", \# Example internal API route  
            "method": "POST",  
            "body\_schema": ProcessPaymentParams, \# Use Pydantic model  
            "response\_schema": ProcessPaymentResponse,  
            "auth\_required": None \# Example: No specific external key needed  
        }  
        \# Add more tools...  
    }

    @classmethod  
    def get\_tool\_definition(cls, tool\_name: str) \-\> Optional\[Dict\[str, Any\]\]:  
        return cls.\_tools.get(tool\_name)

    @classmethod  
    def get\_all\_tool\_info\_for\_llm(cls) \-\> List\[Dict\[str, Any\]\]:  
        \# Format for LLM function/tool calling  
        tool\_info \= \[\]  
        for name, definition in cls.\_tools.items():  
             schema\_model \= definition.get("body\_schema") or definition.get("params\_schema")  
             if schema\_model:  
                  \# Generate JSON schema from Pydantic model for the LLM  
                  schema \= schema\_model.model\_json\_schema()  
                  \# Extract properties required by the LLM  
                  parameters \= {"type": "object", "properties": schema.get("properties", {}), "required": schema.get("required", \[\])}  
                  tool\_info.append({  
                      "type": "function",  
                      "function": {  
                          "name": name,  
                          "description": definition\["description"\],  
                          "parameters": parameters,  
                      }  
                  })  
             else:  
                  logger.warning(f"MCP Tool '{name}' has no input schema defined for LLM.")  
        return tool\_info

\# \--- MCP Client \---  
class MCPClient:  
    """Client for executing tools defined in the MCP Registry via HTTP."""  
    \# TODO: Implement Circuit Breaker and Retries

    async def execute\_tool(self, tool\_name: str, parameters: dict) \-\> Dict\[str, Any\]:  
        """Executes an MCP tool with validation and HTTP call."""  
        log \= logger.bind(trace\_id=trace\_id\_var.get(), service="MCPClient", tool=tool\_name)  
        log.info(f"Executing MCP tool request...")  
        log.debug(f"Parameters received: {parameters}")

        tool\_def \= MCPRegistry.get\_tool\_definition(tool\_name)  
        if not tool\_def:  
            log.error(f"Tool not found in MCP Registry.")  
            return {"success": False, "error": f"Tool '{tool\_name}' not found."}

        \# 1\. Validate Input Parameters  
        input\_schema \= tool\_def.get("body\_schema") or tool\_def.get("params\_schema")  
        validated\_params \= None  
        if input\_schema:  
            try:  
                validated\_params \= input\_schema.model\_validate(parameters)  
                log.debug("Input parameters validated successfully.")  
            except ValidationError as e:  
                log.warning(f"Input validation failed: {e}")  
                return {"success": False, "error": f"Invalid parameters for tool '{tool\_name}'.", "details": e.errors()}  
        else:  
             validated\_params \= parameters \# No schema to validate against

        \# 2\. Prepare HTTP Request  
        method \= tool\_def.get("method", "GET").upper()  
        endpoint \= tool\_def.get("endpoint")  
        if not endpoint: return {"success": False, "error": f"Endpoint not defined for tool '{tool\_name}'."}

        headers \= {"Content-Type": "application/json", "Accept": "application/json"}  
        \# TODO: Handle Authentication ('auth\_required' key in tool\_def)  
        \# Example: if tool\_def.get('auth\_required'): headers\['Authorization'\] \= f"Bearer {os.getenv(tool\_def\['auth\_required'\])}"

        \# Determine if data goes in body (POST/PUT) or params (GET)  
        json\_payload \= None  
        query\_params \= None  
        if method in \["POST", "PUT", "PATCH"\] and validated\_params:  
            json\_payload \= validated\_params.model\_dump() if isinstance(validated\_params, BaseModel) else validated\_params  
        elif method \== "GET" and validated\_params:  
            query\_params \= validated\_params.model\_dump() if isinstance(validated\_params, BaseModel) else validated\_params

        \# 3\. Execute HTTP Request using httpx  
        log.info(f"Making {method} request to endpoint: {endpoint}")  
        try:  
            async with httpx.AsyncClient(timeout=30.0, follow\_redirects=True) as client:  
                response \= await client.request(  
                    method=method,  
                    url=endpoint, \# Assuming absolute URL or internal route handled by base\_url  
                    headers=headers,  
                    json=json\_payload,  
                    params=query\_params  
                )  
                response.raise\_for\_status() \# Raise exception for 4xx/5xx errors  
                response\_data \= response.json()  
                log.success(f"Tool '{tool\_name}' executed successfully (Status: {response.status\_code}).")

                \# 4\. Validate Response (Optional)  
                output\_schema \= tool\_def.get("response\_schema")  
                if output\_schema:  
                    try:  
                        validated\_response \= output\_schema.model\_validate(response\_data)  
                        log.debug("Response validated successfully.")  
                        return {"success": True, "data": validated\_response.model\_dump()}  
                    except ValidationError as e:  
                        log.warning(f"Response validation failed for tool '{tool\_name}': {e}")  
                        \# Return raw data anyway, but flag validation failure?  
                        return {"success": True, "data": response\_data, "validation\_error": "Response schema mismatch"}  
                else:  
                    \# No output schema defined, return raw data  
                    return {"success": True, "data": response\_data}

        except httpx.HTTPStatusError as e:  
            log.error(f"HTTP error executing tool '{tool\_name}': Status {e.response.status\_code}, Response: {e.response.text\[:200\]}")  
            return {"success": False, "error": f"Tool execution failed with status {e.response.status\_code}", "details": e.response.text\[:200\]}  
        except httpx.RequestError as e:  
            log.error(f"Request error executing tool '{tool\_name}': {e}")  
            return {"success": False, "error": f"Network or request error: {e}"}  
        except Exception as e:  
            log.exception(f"Unexpected error executing tool '{tool\_name}': {e}")  
            return {"success": False, "error": f"Unexpected error: {e}"}

\# Singleton instance  
mcp\_client \= MCPClient()  
\`\`\`

\---  
\*\*\`project-c/app/tools/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'tools' directory a package  
\# Optionally import actions for easier access  
\# from .basic\_actions import sync\_env, push\_zip, generate\_architecture, ACTION\_MAP  
\`\`\`

\---  
\*\*\`project-c/app/tools/basic\_actions.py\`\*\*

\`\`\`python  
from loguru import logger  
import asyncio  
from app.core.logging\_config import trace\_id\_var

\# \--- Placeholder Actions \---  
\# These functions simulate the agent's capabilities.  
\# Replace mocks with real implementation logic (calling shell commands, APIs, etc.)

async def sync\_env(context: dict | None \= None) \-\> dict:  
    """Placeholder: Simulates syncing environment configuration."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="sync\_env")  
    target \= context.get("target", "default") if context else "default"  
    log.info(f"Executing sync\_env action for target '{target}' (MOCK)...")  
    await asyncio.sleep(0.8) \# Simulate I/O  
    log.info("sync\_env action completed (MOCK).")  
    return {"success": True, "message": f"Environment '{target}' synchronized (Mock)."}

async def push\_zip(context: dict | None \= None) \-\> dict:  
    """Placeholder: Simulates pushing a ZIP file."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="push\_zip")  
    file\_path \= context.get("file\_path", "N/A") if context else "N/A"  
    destination \= context.get("destination", "N/A") if context else "N/A"  
    log.info(f"Executing push\_zip action: File '{file\_path}' to '{destination}' (MOCK)...")  
    if file\_path \== "N/A" or destination \== "N/A":  
         log.warning("Missing file\_path or destination context.")  
         return {"success": False, "message": "Missing file\_path or destination."}  
    await asyncio.sleep(0.4)  
    log.info("push\_zip action completed (MOCK).")  
    return {"success": True, "message": f"File '{file\_path}' pushed to '{destination}' (Mock)."}

async def generate\_architecture(context: dict | None \= None) \-\> dict:  
    """Placeholder: Simulates generating and deploying a service."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="generate\_architecture")  
    service\_type \= context.get("service\_type", "unknown") if context else "unknown"  
    specs \= context.get("specs", {}) if context else {}  
    log.info(f"Executing generate\_architecture: Type '{service\_type}', Specs: {specs} (MOCK)...")

    \# \--- TODO: Implement Real Logic \---  
    \# 1\. Validate specs  
    \# 2\. Call LLM or use templates to generate Dockerfile, code, k8s manifests etc.  
    \# 3\. Run \`docker build\`, \`docker push\` (using Docker SDK or shell commands)  
    \# 4\. Apply manifests (\`kubectl apply\` or Cloud API calls)  
    \# \---

    await asyncio.sleep(2.5) \# Simulate complex work  
    mock\_url \= f"http://mock-service-{service\_type}-{uuid.uuid4().hex\[:6\]}.example.com"  
    log.success("generate\_architecture action completed (MOCK).")  
    return {  
        "success": True,  
        "message": f"Service '{service\_type}' generated and deployed (Mock).",  
        "details": {"service\_url": mock\_url}  
    }

\# \--- Map action names to functions for the engine \---  
ACTION\_MAP \= {  
    "sync\_env": sync\_env,  
    "push\_zip": push\_zip,  
    "generate\_architecture": generate\_architecture,  
    \# Add other action functions here as they are implemented  
    \# "get\_weather": call\_mcp\_get\_weather\_tool, \# Example calling MCP  
}

\# Example of an action that uses the MCP Client (if needed)  
\# from app.services.mcp\_service import mcp\_client  
\# async def call\_mcp\_get\_weather\_tool(context: dict | None \= None) \-\> dict:  
\#     log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="get\_weather")  
\#     location \= context.get("location") if context else None  
\#     if not location: return {"success": False, "message": "Missing location for get\_weather"}  
\#     log.info(f"Calling MCP get\_weather tool for location: {location}")  
\#     result \= await mcp\_client.execute\_tool("get\_weather", {"location": location})  
\#     log.info(f"MCP get\_weather result: {result}")  
\#     \# Return result in the standard action format  
\#     return {  
\#         "success": result.get("success", False),  
\#         "message": f"Weather result: {result.get('data') or result.get('error', 'Unknown')}",  
\#         "details": result  
\#     }  
\# ACTION\_MAP\["get\_weather"\] \= call\_mcp\_get\_weather\_tool  
\`\`\`

\---  
\*\*\`project-c/app/worker/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'worker' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/worker/celery\_app.py\`\*\*

\`\`\`python  
import os  
from celery import Celery  
from kombu import Queue \# Optional: For defining specific queues  
from app.core.config import settings \# Use centralized settings  
from loguru import logger

\# Initialize Celery App  
\# The first argument is the traditional main module name, but can be arbitrary.  
\# It's important that the worker can find this app instance (e.g., via \-A flag).  
celery\_app \= Celery(  
    "promptos\_tasks", \# A name for your Celery app  
    broker=settings.CELERY\_BROKER\_URL,  
    backend=settings.CELERY\_RESULT\_BACKEND,  
    include=\[ \# List modules containing task definitions  
        "app.worker.tasks\_agent",  
        "app.worker.tasks\_whatsapp",  
    \]  
)

\# \--- Celery Configuration \---  
\# Load configuration from settings object or directly  
celery\_app.conf.update(  
    \# Basic settings  
    task\_serializer='json',  
    accept\_content=\['json'\],  
    result\_serializer='json',  
    timezone='UTC',  
    enable\_utc=True,  
    broker\_connection\_retry\_on\_startup=True, \# Retry connection on worker start

    \# Reliability settings  
    worker\_prefetch\_multiplier=1, \# Process one task at a time per worker process (safer for long/resource-intensive tasks)  
    task\_acks\_late=True, \# Acknowledge task \*after\* execution (prevents task loss if worker crashes mid-task)  
    task\_reject\_on\_worker\_lost=True, \# Requeue task if worker process dies unexpectedly

    \# Concurrency (adjust based on worker resources and task type)  
    worker\_concurrency=int(os.getenv('CELERY\_CONCURRENCY', '4')), \# Example: Default 4, configurable via env var

    \# Optional: Define specific queues and routing  
    \# task\_default\_queue='default',  
    \# task\_queues=(  
    \#     Queue('default', routing\_key='task.\#'),  
    \#     Queue('whatsapp', routing\_key='whatsapp.\#'),  
    \#     Queue('agent', routing\_key='agent.\#'),  
    \# ),  
    \# task\_default\_exchange='tasks',  
    \# task\_default\_exchange\_type='topic',  
    \# task\_default\_routing\_key='task.default',  
    \# task\_routes={ \# Route specific tasks to queues  
    \#     'app.worker.tasks\_whatsapp.\*': {'queue': 'whatsapp', 'routing\_key': 'whatsapp.task'},  
    \#     'app.worker.tasks\_agent.\*':    {'queue': 'agent', 'routing\_key': 'agent.task'},  
    \# },

    \# Optional: Result backend settings  
    result\_expires=3600, \# Keep task results for 1 hour

    \# Optional: Beat schedule for periodic tasks  
    \# beat\_schedule={  
    \#     'cleanup-daily': {  
    \#         'task': 'app.worker.tasks\_agent.cleanup\_logs\_task', \# Make sure task name matches  
    \#         'schedule': crontab(hour=3, minute=30), \# Using crontab import from celery.schedules  
    \#         \# 'args': (arg1, arg2), \# Optional args for the task  
    \#     },  
    \# }  
)

\# Optional: Celery Logging Integration (if Loguru setup needs bridging)  
\# Loguru's InterceptHandler usually works well without explicit Celery setup needed here.  
\# from celery.signals import setup\_logging  
\# @setup\_logging.connect  
\# def config\_loggers(\*args, \*\*kwargs):  
\#     \# Configure logging here if needed, but setup\_logging in main should cover it  
\#     logger.info("Configuring Celery worker logging via signal...")  
\#     pass

\# Example of importing crontab if using beat\_schedule  
\# from celery.schedules import crontab

if \_\_name\_\_ \== "\_\_main\_\_":  
    \# This allows running celery commands using \`python \-m app.worker.celery\_app ...\`  
    \# e.g., python \-m app.worker.celery\_app worker \-l INFO  
    \# However, the standard \`celery \-A app.worker.celery\_app ...\` command is preferred.  
    logger.error("This script should not be run directly. Use the 'celery' command.")  
    logger.info("Example usage:")  
    logger.info("  celery \-A app.worker.celery\_app worker \--loglevel=INFO")  
    logger.info("  celery \-A app.worker.celery\_app flower \--port=5555") \# If flower installed  
    logger.info("  celery \-A app.worker.celery\_app beat \--loglevel=INFO") \# If using beat

\`\`\`

\*\*\`project-c/app/worker/tasks\_agent.py\`\*\*

\`\`\`python  
from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from typing import Dict, Any, Optional

\# Import agent engine (which uses tools/actions)  
\# We need to be careful about circular imports if engine imports worker tasks  
\# Assuming engine logic is self-contained enough or imports are structured carefully.  
\# For simplicity here, let's assume we can import it.  
\# If circular dependencies arise, refactor logic (e.g., move execution triggering).  
try:  
    \# This might fail if engine.py itself tries to import something from worker.\*  
    \# which then imports this file again.  
    from app.agent.engine import process\_prompt as agent\_process\_prompt  
    from app.tools import basic\_actions \# Import the map or specific functions if needed  
    ENGINE\_AVAILABLE \= True  
except ImportError as e:  
     logger.error(f"Could not import agent engine or tools, agent tasks may fail: {e}")  
     ENGINE\_AVAILABLE \= False  
     \# Define dummy functions if import fails to avoid crashes, but log errors  
     async def agent\_process\_prompt(prompt: str) \-\> Dict\[str, Any\]: return {"success": False, "message": "Agent engine unavailable"}  
     basic\_actions \= type('obj', (object,), {'ACTION\_MAP': {}})() \# Dummy object with empty map

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=2, default\_retry\_delay=30)  
def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):  
    """  
    Celery task to handle processing a command intended for the main PromptOS agent.  
    Calls the agent engine to interpret and execute the command.  
    """  
    \# Set up logging context for the task execution  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    \# Add relevant context to log messages for this task  
    log \= logger.bind(  
        trace\_id=current\_trace\_id,  
        task\_name=self.name, \# Use self.name for the registered task name  
        job\_id=self.request.id,  
        user\_id=user\_id or "N/A",  
        prompt\_preview=prompt\[:80\]+"..."  
    )

    log.info("Received agent command task for processing.")  
    log.debug(f"Context received: {context}")

    if not ENGINE\_AVAILABLE:  
         log.error("Agent engine is not available due to import errors. Task cannot proceed.")  
         \# No retry needed if engine fundamentally missing  
         return {"status": "error", "message": "Agent engine unavailable"}

    try:  
        \# Run the async agent processing function within the synchronous Celery task  
        \# asyncio.run() creates a new event loop for each task execution.  
        \# For highly concurrent async tasks within Celery, consider using async frameworks  
        \# like \`celery-pool-asyncio\` or carefully managing event loops.  
        result \= asyncio.run(agent\_process\_prompt(prompt))

        log.info(f"Agent command processing completed. Result Success: {result.get('success', False)}")  
        log.debug(f"Full Result: {result}")

        \# TODO: Notify user via WebSocket upon completion (requires access to WS manager/broadcast function)  
        \# This is tricky from a Celery task. Options:  
        \# 1\. Another task: Enqueue a 'notify\_user\_ws' task.  
        \# 2\. Direct Redis Pub/Sub: Publish result to Redis, WS server subscribes. (Recommended)  
        \# 3\. Call API endpoint: Worker makes HTTP call back to FastAPI app's notification endpoint. (Less ideal)  
        \# Example using Pub/Sub (conceptual):  
        \# redis\_client.publish("command\_results", json.dumps({"job\_id": self.request.id, "result": result}))

        return result \# Return result to be stored by Celery backend

    except Exception as e:  
        log.exception("Error encountered while processing agent command.")  
        try:  
            \# Retry the task with exponential backoff  
            \# The countdown is calculated based on the number of retries  
            retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries))  
            log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")  
            self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError:  
            log.error("Max retries exceeded for agent command task.")  
            \# Task failed permanently after retries  
            \# TODO: Implement dead-letter queue logic or permanent failure notification  
            return {"status": "failed", "message": "Task failed after max retries.", "error": str(e)}  
        except Exception as retry\_err:  
            \# Catch errors during the retry call itself  
             log.exception(f"Failed to initiate retry: {retry\_err}")  
             \# Reraise the original exception if retry mechanism fails  
             raise e  
    finally:  
        trace\_id\_var.reset(token) \# Clean up context var

\# \--- Example Periodic Task \---  
@celery\_app.task(name="agent.cleanup\_logs")  
def cleanup\_logs\_task():  
    """Example periodic task for cleaning up old logs or data."""  
    trace\_id \= str(uuid.uuid4())  
    token \= trace\_id\_var.set(trace\_id)  
    log \= logger.bind(trace\_id=trace\_id, task\_name="agent.cleanup\_logs")  
    try:  
        log.info("Running periodic cleanup task...")  
        \# \--- TODO: Implement actual cleanup logic \---  
        \# Example: Delete logs older than 30 days from MongoDB  
        \# cutoff\_date \= datetime.now(timezone.utc) \- timedelta(days=30)  
        \# delete\_result \= asyncio.run(get\_database().prompt\_logs.delete\_many({"timestamp": {"$lt": cutoff\_date}}))  
        \# log.info(f"Cleanup task finished. Deleted {delete\_result.deleted\_count} old logs.")  
        \# \---  
        log.info("Cleanup task finished (MOCK).")  
        return {"status": "success"}  
    except Exception as e:  
         log.exception("Error during periodic cleanup task.")  
         \# Don't typically retry cleanup tasks aggressively unless critical  
         return {"status": "error", "detail": str(e)}  
    finally:  
         trace\_id\_var.reset(token)

\`\`\`

\---  
\*\*\`project-c/app/worker/tasks\_whatsapp.py\`\*\*

\`\`\`python  
from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
from typing import List, Optional, Dict, Any \# Import Dict, Any

\# Import necessary services and DB client/models  
from app.services import ai\_service, whatsapp\_service  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase \# Import type hint  
from app.websocket.connection\_manager import manager as ws\_manager  
\# Import Pydantic models for type validation if needed when processing DB docs  
\# from app.db.schemas import WhatsAppMessageDoc

\# Define collection names consistently  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Placeholder for Vox Fallback \---  
async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):  
     log \= logger.bind(trace\_id=trace\_id, service="VoxFallback")  
     log.warning(f"\[FALLBACK TRIGGERED\] Reason: '{reason}' for User: '{user\_id}', MsgID: {message\_id}. (MOCK \- Implement actual call)")  
     await asyncio.sleep(0.1)  
\# \--- End Placeholder \---

@celery\_app.task(bind=True, name="whatsapp.process\_agent\_message", max\_retries=2, default\_retry\_delay=45)  
def process\_agent\_whatsapp\_message(self, chat\_id: str, message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task to process an incoming WhatsApp message using the AI agent  
    when the chat is in 'agent' mode.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, chat\_id=chat\_id, incoming\_msg\_id=message\_id)

    log.info("Starting agent processing for WhatsApp message.")  
    db: AsyncIOMotorDatabase \= get\_database() \# Get MongoDB instance  
    message\_doc: Optional\[Dict\[str, Any\]\] \= None \# Define here for finally block

    try:  
        \# 1\. Fetch the incoming message and chat history  
        log.debug("Fetching message and chat history from MongoDB...")  
        \# Run DB operations concurrently  
        incoming\_message\_doc\_task \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})  
        history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
            {"chat\_id": chat\_id, "\_id": {"$ne": message\_id}, "type": {"$in": \["text", "text\_agent\_response"\]}}, \# Fetch text-based history  
            {"\_id": 0, "sender\_id": 1, "content": 1, "type": 1}  
        ).sort("timestamp", \-1).limit(10) \# Fetch recent history  
        history\_docs\_reversed\_task \= history\_cursor.to\_list(length=10)

        \# Await results  
        message\_doc, history\_docs\_reversed \= await asyncio.gather(  
            incoming\_message\_doc\_task,  
            history\_docs\_reversed\_task  
        )  
        history\_docs \= list(reversed(history\_docs\_reversed)) \# Oldest first

        if not message\_doc:  
            log.error("Incoming message document not found in DB. Aborting task.")  
            return {"status": "error", "reason": "incoming\_message\_not\_found"}

        \# Basic validation on retrieved message  
        if message\_doc.get("type") \!= "text":  
             log.warning(f"Agent processing skipped: Incoming message type is '{message\_doc.get('type')}', only 'text' supported.")  
             return {"status": "skipped", "reason": "unsupported\_message\_type"}  
        incoming\_content \= message\_doc.get("content")  
        if not incoming\_content:  
             log.error("Incoming message has no content. Aborting processing.")  
             return {"status": "error", "reason": "message\_content\_empty"}

        \# 2\. Format messages for AI Service (OpenAI format)  
        log.debug("Formatting messages for AI...")  
        ai\_messages: List\[ai\_service.OpenAIMessage\] \= \[  
            {"role": "system", "content": "You are a helpful assistant responding via WhatsApp. Keep responses concise."}  
            \# TODO: Add more sophisticated system prompt, potentially loaded from chat settings/DB  
        \]  
        for msg in history\_docs:  
            \# Map sender ID to role (user or assistant/model)  
            role \= "assistant" if msg.get("sender\_id") \== "agent" else "user"  
            content \= msg.get("content", "")  
            if content: ai\_messages.append({"role": role, "content": content})  
        \# Add the current incoming user message  
        ai\_messages.append({"role": "user", "content": incoming\_content})  
        log.debug(f"Formatted AI messages (count: {len(ai\_messages)})")

        \# 3\. Call AI Service to generate response  
        log.info("Calling AI service to generate response...")  
        \# Run AI generation (potentially long running)  
        ai\_response\_text \= await ai\_service.generate\_chat\_response(ai\_messages, stream=False) \# Non-streaming for now

        if not isinstance(ai\_response\_text, str) or not ai\_response\_text.strip():  
            log.error("AI service failed to generate a valid text response.")  
            await trigger\_vox\_fallback(chat\_id, reason="agent\_llm\_failed", message\_id=message\_id, trace\_id=current\_trace\_id)  
            raise RuntimeError("AI response generation failed") \# Trigger retry/failure

        ai\_response\_text \= ai\_response\_text.strip()  
        log.success(f"AI response generated: '{ai\_response\_text\[:100\]}...'")

        \# 4\. Save AI response to MongoDB  
        response\_id \= f"agent\_resp\_{message\_id}\_{uuid.uuid4().hex\[:6\]}" \# Unique ID for agent response  
        agent\_message\_doc \= {  
            "\_id": response\_id, \# Use generated ID  
            "chat\_id": chat\_id,  
            "sender\_id": "agent", \# Mark sender as agent  
            "recipient\_id": chat\_id, \# Sending back to the user associated with chat\_id  
            "content": ai\_response\_text,  
            "type": "text\_agent\_response", \# Distinct type  
            "timestamp": datetime.now(timezone.utc), \# Generation time  
            "status": "pending\_send", \# Mark as pending send  
            "responseToId": message\_id, \# Link to the incoming message  
            "createdAt": datetime.now(timezone.utc)  
        }  
        insert\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)  
        log.info(f"Agent response saved to MongoDB with ID: {insert\_result.inserted\_id}")

        \# 5\. Enqueue task to send the message via Meta API  
        log.info("Enqueueing task to send agent response via WhatsApp API...")  
        \# Extract recipient WA ID (number only) from chat\_id  
        recipient\_wa\_id\_match \= chat\_id.split(':') \# Basic split for "whatsapp:+1..."  
        if len(recipient\_wa\_id\_match) \> 1:  
             recipient\_wa\_id\_numeric \= recipient\_wa\_id\_match\[1\]  
             celery\_app.send\_task(  
                "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
                args=\[recipient\_wa\_id\_numeric, ai\_response\_text, response\_id\], \# Pass agent response ID  
                kwargs={"trace\_id": current\_trace\_id}  
             )  
        else:  
             log.error(f"Could not extract numeric WA ID from chat\_id '{chat\_id}'. Cannot enqueue send task.")  
             \# Update agent message status to failed?  
             await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": response\_id}, {"$set": {"status": "failed\_system"}})  
             \# Should this trigger fallback? Maybe.  
             await trigger\_vox\_fallback(chat\_id, reason="agent\_send\_enqueue\_failed", message\_id=message\_id, trace\_id=current\_trace\_id)

        \# 6\. Broadcast agent response via WebSocket to FusionApp UI  
        \# (Optional: wait slightly for send task enqueue confirmation?)  
        try:  
            \# Validate/format data before sending via WebSocket  
            from app.models.whatsapp import WhatsAppMessageAPI \# Import here or globally if preferred  
            api\_message \= WhatsAppMessageAPI.model\_validate(agent\_message\_doc)  
            await ws\_manager.broadcast({  
                "type": "new\_whatsapp\_message",  
                "payload": api\_message.model\_dump(by\_alias=True) \# Use alias for \_id \-\> id  
            })  
            log.info("Agent response broadcasted via WebSocket.")  
        except Exception as ws\_broadcast\_err:  
            log.error(f"Failed to broadcast agent response via WebSocket: {ws\_broadcast\_err}")

        \# 7\. Update incoming message status (optional)  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
             {"\_id": message\_id},  
             {"$set": {"processing\_status": "agent\_responded"}}  
        )

        return {"status": "success", "response\_message\_id": response\_id}

    except Exception as e:  
        log.exception("Error processing agent WhatsApp message task.")  
        \# Update incoming message with error flag  
        if message\_doc: \# Check if message was fetched before error  
            try:  
                await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                    {"\_id": message\_id},  
                    {"$set": {"processing\_status": "agent\_error"}, "$addToSet": {"internal\_flags": "agent\_processing\_failed"}}  
                )  
            except Exception as db\_update\_err:  
                 log.error(f"Failed to update incoming message {message\_id} with agent error status: {db\_update\_err}")  
        \# Trigger fallback  
        await trigger\_vox\_fallback(chat\_id, reason="agent\_processing\_error", message\_id=message\_id, trace\_id=current\_trace\_id)  
        \# Let Celery handle retries  
        try:  
             retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries))  
             log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")  
             self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError:  
            log.error("Max retries exceeded for agent WhatsApp processing task.")  
            return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry: {retry\_err}")  
             raise e \# Reraise original exception if retry fails  
    finally:  
        trace\_id\_var.reset(token)

@celery\_app.task(bind=True, name="whatsapp.send\_message", max\_retries=4, default\_retry\_delay=45)  
def send\_whatsapp\_message(self, recipient\_wa\_id: str, message\_text: str, internal\_message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task to send a WhatsApp message via the Meta API using the whatsapp\_service.  
    Updates the message status in MongoDB.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, recipient=recipient\_wa\_id, internal\_msg\_id=internal\_message\_id)

    log.info(f"Executing task to send WhatsApp message...")  
    db \= get\_database()  
    new\_status \= "failed\_send" \# Default status in case of error before API call returns  
    wami: Optional\[str\] \= None \# WhatsApp Message ID from Meta

    try:  
        \# Run the async send function  
        success, wami \= asyncio.run(  
            whatsapp\_service.send\_whatsapp\_text\_message(recipient\_wa\_id, message\_text)  
        )

        new\_status \= "sent" if success else "failed\_send"  
        log.info(f"WhatsApp API send result: Success={success}, WAMI={wami}")

        \# Update status in MongoDB using the internal message ID  
        update\_data \= {"status": new\_status, "status\_timestamp": datetime.now(timezone.utc)}  
        if success and wami and internal\_message\_id \!= wami:  
            \# If Meta returns a WAMI different from our internal ID (\_id),  
            \# store the official WAMI. This is crucial if \_id MUST be WAMI.  
            \# Current logic assumes \_id is generated OR is the WAMI passed from webhook.  
            \# If sending agent/human messages, \_id is generated, so store official WAMI.  
            update\_data\["official\_wami"\] \= wami \# Add a field for the official ID  
            log.warning(f"Sent message WAMI '{wami}' differs from internal ID '{internal\_message\_id}'. Storing official WAMI.")  
        elif success and wami:  
             log.info(f"Confirmed WAMI {wami} (might match internal ID {internal\_message\_id}).")

        update\_result \= asyncio.run(  
             db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                 {"\_id": internal\_message\_id},  
                 {"$set": update\_data}  
             )  
        )  
        if update\_result.matched\_count \> 0:  
             log.info(f"Updated message {internal\_message\_id} status to '{new\_status}' in DB.")  
             \# Optionally broadcast status update via WebSocket?  
             \# Needs careful implementation to avoid loops/excessive messages  
             \# asyncio.run(ws\_manager.broadcast({...}))  
        else:  
             log.warning(f"Could not find message {internal\_message\_id} in DB to update status after sending.")

        if not success:  
             \# Raise an exception to trigger Celery retry  
             raise RuntimeError(f"Failed to send WhatsApp message via API (internal ID: {internal\_message\_id})")

        return {"status": "success" if success else "failed", "wami": wami}

    except Exception as e:  
        log.exception("Error executing send WhatsApp message task.")  
        \# Update status to failed if possible and not already done  
        try:  
            asyncio.run(  
                db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                    {"\_id": internal\_message\_id, "status": {"$ne": "failed\_send"}}, \# Avoid redundant updates  
                    {"$set": {"status": "failed\_send", "status\_timestamp": datetime.now(timezone.utc)}}  
                )  
            )  
        except Exception as db\_upd\_err:  
            log.error(f"Failed to update message {internal\_message\_id} status to 'failed\_send' after task error: {db\_upd\_err}")  
        \# Let Celery handle retries based on task decorator  
        try:  
            retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries))  
            log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")  
            self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError:  
             log.error("Max retries exceeded for send WhatsApp message task.")  
             return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry: {retry\_err}")  
             raise e \# Reraise original exception if retry fails  
    finally:  
         trace\_id\_var.reset(token)

\`\`\`

\---  
\*\*\`project-c/app/websocket/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'websocket' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/websocket/connection\_manager.py\`\*\*

\`\`\`python  
from fastapi import WebSocket, WebSocketDisconnect  
from typing import List, Dict, Set, Optional, Tuple \# Import Tuple  
from loguru import logger  
import json  
import asyncio

\# \--- Connection Manager Class \---  
class ConnectionManager:  
    """Manages active WebSocket connections mapped to user identifiers."""  
    def \_\_init\_\_(self):  
        self.active\_connections: Dict\[str, Set\[WebSocket\]\] \= {} \# user\_id \-\> {ws1, ws2, ...}  
        self.connection\_count \= 0  
        self.\_lock \= asyncio.Lock() \# Lock for modifying shared connection dicts

    async def connect(self, websocket: WebSocket, user\_id: str):  
        """Accepts and stores a new WebSocket connection for a user."""  
        await websocket.accept()  
        async with self.\_lock:  
            if user\_id not in self.active\_connections:  
                self.active\_connections\[user\_id\] \= set()  
            self.active\_connections\[user\_id\].add(websocket)  
            self.connection\_count \+= 1  
        logger.info(f"WebSocket connected: {websocket.client} | User: '{user\_id}' | User Cons: {len(self.active\_connections\[user\_id\])} | Total Cons: {self.connection\_count}")

    async def disconnect(self, websocket: WebSocket, user\_id: str):  
        """Removes a WebSocket connection for a user."""  
        removed \= False  
        async with self.\_lock:  
            if user\_id in self.active\_connections:  
                if websocket in self.active\_connections\[user\_id\]:  
                    self.active\_connections\[user\_id\].remove(websocket)  
                    removed \= True  
                    if not self.active\_connections\[user\_id\]: \# Remove user entry if no connections left  
                        del self.active\_connections\[user\_id\]  
                    self.connection\_count \-= 1  
            else:  
                \# Fallback: check all connections if user\_id mapping somehow failed  
                 if websocket in {ws for conns in self.active\_connections.values() for ws in conns}:  
                     logger.warning(f"Disconnecting WS {websocket.client} found globally but not under user '{user\_id}'.")  
                     \# Find the actual user ID it might belong to and remove  
                     actual\_user \= None  
                     for uid, ws\_set in self.active\_connections.items():  
                          if websocket in ws\_set:  
                              ws\_set.remove(websocket)  
                              removed \= True  
                              if not ws\_set: del self.active\_connections\[uid\]  
                              self.connection\_count \-= 1  
                              actual\_user \= uid  
                              break  
                     user\_id \= actual\_user or "Unknown (Removed Globally)"

        if removed:  
            logger.info(f"WebSocket disconnected: {websocket.client} | User: '{user\_id}' | Total Cons: {self.connection\_count}")  
        else:  
            \# This can happen if disconnect is called twice or connection was never fully added  
            logger.debug(f"Attempted to disconnect WebSocket not found or already removed: {websocket.client} | User: '{user\_id}'")

    async def send\_personal\_message(self, message: dict, user\_id: str):  
        """Sends a JSON message to all active WebSocket connections for a specific user."""  
        async with self.\_lock:  
            connections \= list(self.active\_connections.get(user\_id, set())) \# Get connections for user

        if not connections:  
             logger.debug(f"No active WebSocket connection found for user\_id: '{user\_id}'. Personal message not sent.")  
             return

        log \= logger.bind(websocket\_target=user\_id, message\_type=message.get("type", "unknown"))  
        log.debug(f"Sending personal message to {len(connections)} connection(s).")  
        message\_json \= json.dumps(message) \# Serialize once

        send\_tasks \= \[ws.send\_text(message\_json) for ws in connections\]  
        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        \# Handle disconnections based on errors during send  
        disconnected\_clients: List\[WebSocket\] \= \[\]  
        for i, result in enumerate(results):  
            if isinstance(result, Exception):  
                websocket \= connections\[i\]  
                log.warning(f"Send failed for {websocket.client}: {result}. Disconnecting.")  
                disconnected\_clients.append(websocket)

        \# Clean up disconnected clients for this user  
        if disconnected\_clients:  
            for ws in disconnected\_clients:  
                 \# disconnect might be called concurrently, checks are needed  
                 await self.disconnect(ws, user\_id)

    async def broadcast(self, message: dict):  
        """Sends a JSON message to ALL active connections across ALL users."""  
        log \= logger.bind(websocket\_target="broadcast", message\_type=message.get("type", "unknown"))

        async with self.\_lock:  
            all\_connections \= \[ws for ws\_set in self.active\_connections.values() for ws in ws\_set\]  
            count \= len(all\_connections)

        if count \== 0:  
            log.debug("Broadcast skipped: No active connections.")  
            return

        log.debug(f"Broadcasting message to {count} total connections.")  
        message\_json \= json.dumps(message)

        send\_tasks \= \[ws.send\_text(message\_json) for ws in all\_connections\]  
        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        \# Handle disconnections based on errors  
        disconnected\_clients: List\[Tuple\[WebSocket, Optional\[str\]\]\] \= \[\]  
        for i, result in enumerate(results):  
            if isinstance(result, Exception):  
                websocket \= all\_connections\[i\]  
                \# Find the user associated with this websocket  
                user\_id \= None  
                async with self.\_lock: \# Lock needed when iterating/modifying shared dict  
                    for uid, ws\_set in self.active\_connections.items():  
                        if websocket in ws\_set:  
                            user\_id \= uid  
                            break  
                log.warning(f"Broadcast send failed for {websocket.client} (User: {user\_id or 'Unknown'}): {result}. Disconnecting.")  
                disconnected\_clients.append((websocket, user\_id))

        \# Clean up disconnected clients (needs user\_id found above)  
        if disconnected\_clients:  
             for ws, uid in disconnected\_clients:  
                 if uid: \# Only disconnect if we found the user mapping  
                     await self.disconnect(ws, uid)  
                 else: \# If user mapping failed, just try removing globally (less ideal)  
                      async with self.\_lock:  
                           if ws in {w for conns in self.active\_connections.values() for w in conns}:  
                                logger.warning(f"Force removing WS {ws.client} globally as user mapping failed.")  
                                \# This part is tricky, ideally disconnect always has user\_id  
                                \# For now, log and potentially leak connection map entry  
                                pass \# Avoid modifying while iterating issues indirectly

\# Create a singleton instance for the application  
manager \= ConnectionManager()  
\`\`\`

\---  
\*\*\`project-c/app/api/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'api' directory a package  
\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/\_\_init\_\_.py\`\*\*

\`\`\`python  
\# Make 'endpoints' directory a package  
\# Optionally import routers for easier access in v1.py  
\# from . import auth, command, status, whatsapp, websocket  
\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/auth.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, Request  
from fastapi.security import OAuth2PasswordRequestForm  
from typing import Annotated  
from datetime import timedelta  
from loguru import logger  
import uuid

from app.core import security  
from app.core.config import settings  
from app.models.auth import Token \# Use specific auth models  
from app.core.logging\_config import trace\_id\_var

router \= APIRouter()

@router.post("/login", response\_model=Token, tags=\["Authentication"\])  
async def login\_for\_access\_token(  
    form\_data: Annotated\[OAuth2PasswordRequestForm, Depends()\]  
):  
    """Authenticates using username/password, returns JWT."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get() or str(uuid.uuid4()), api\_endpoint="/auth/login")  
    log.info(f"Login attempt: user='{form\_data.username}'")

    \# \--- Replace with actual DB User Lookup & Verification \---  
    is\_valid\_user \= False  
    try:  
        \# user \= await get\_user\_from\_db(form\_data.username) \# Replace with real lookup  
        \# if user and security.verify\_password(form\_data.password, user.hashedPassword) and user.isActive:  
        \#    is\_valid\_user \= True  
        \# Mock Check:  
        if form\_data.username \== settings.DEFAULT\_TEST\_USERNAME:  
             hashed\_pw \= security.get\_password\_hash(settings.DEFAULT\_TEST\_PASSWORD)  
             if security.verify\_password(form\_data.password, hashed\_pw):  
                 is\_valid\_user \= True  
    except Exception as auth\_err:  
         log.error(f"Auth process error: {auth\_err}"); raise HTTPException(status\_code=500, detail="Auth error")

    if not is\_valid\_user:  
        log.warning(f"Auth failed: user='{form\_data.username}'")  
        raise security.CredentialsException \# Use predefined exception

    \# \--- End User Check \---

    access\_token\_expires \= timedelta(minutes=settings.ACCESS\_TOKEN\_EXPIRE\_MINUTES)  
    access\_token \= security.create\_access\_token(  
        data={"sub": form\_data.username}, expires\_delta=access\_token\_expires  
    )  
    log.success(f"Login successful: user='{form\_data.username}'")  
    return Token(access\_token=access\_token, token\_type="bearer")

\# Example protected endpoint using the dependency  
@router.get("/users/me",  
    \# response\_model=UserPublic, \# Use appropriate response model when User model is defined  
    tags=\["Authentication"\],  
    summary="Get current authenticated user info"  
)  
async def read\_users\_me(current\_user: security.CurrentUser): \# Dependency injects authenticated user data  
    """Retrieves information about the currently authenticated user (mocked)."""  
    \# current\_user is TokenData in the mock, replace with your User model  
    log \= logger.bind(trace\_id=trace\_id\_var.get() or str(uuid.uuid4()), user=current\_user.username)  
    log.info("Accessing protected /users/me endpoint.")  
    \# Return data based on the authenticated user  
    return {"username": current\_user.username, "message": "Authenticated user data."}

\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/command.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, BackgroundTasks  
from typing import Annotated  
from loguru import logger  
import uuid

from app.core.security import CurrentUser \# JWT Dependency  
from app.models.command import CommandRequest, CommandResponse \# API Models  
from app.worker.celery\_app import celery\_app \# Celery app instance  
from app.core.logging\_config import trace\_id\_var \# Import trace ID context var  
from celery.result import AsyncResult \# To check task status (optional endpoint)

router \= APIRouter()

@router.post("", response\_model=CommandResponse, status\_code=status.HTTP\_202\_ACCEPTED, tags=\["Agent Commands"\])  
async def execute\_command(  
    command\_in: CommandRequest,  
    current\_user: CurrentUser \# Apply JWT authentication  
):  
    """  
    Accepts a natural language command, enqueues it for asynchronous processing  
    by the PromptOS agent worker using Celery.  
    """  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4()) \# Get or generate trace ID  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/command POST")  
    log.info(f"Received agent command request: '{command\_in.prompt\[:100\]}...'")  
    log.debug(f"Command payload: {command\_in.model\_dump()}")

    \# \--- Optional: Basic validation \---  
    if len(command\_in.prompt) \> 5000: \# Example limit  
        log.warning("Command prompt exceeds length limit.")  
        raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail="Command prompt too long.")

    \# \--- Enqueue the command processing task using Celery \---  
    try:  
        \# Send task to Celery worker  
        task \= celery\_app.send\_task(  
            "app.worker.tasks\_agent.process\_agent\_command\_task", \# Name registered in Celery app includes module path  
            args=\[command\_in.prompt\],  
            kwargs={  
                "user\_id": current\_user.username,  
                "context": command\_in.context,  
                "trace\_id": trace\_id \# Pass trace ID  
            },  
            \# task\_id=f"cmd\_{uuid.uuid4().hex\[:12\]}", \# Optional: Custom task ID  
            \# queue='agent\_commands' \# Optional: route to specific queue if defined in celery\_app.conf  
        )  
        log.success(f"Command enqueued successfully. Celery Task ID: {task.id}")

        \# Return immediate response indicating acceptance  
        return CommandResponse(  
            status="accepted", \# Indicate async processing started  
            message="Command received and queued for processing.",  
            job\_id=task.id \# Return Celery job ID  
        )

    except Exception as e:  
        log.exception(f"Failed to enqueue agent command task: {e}")  
        \# Catch specific Celery connection errors if needed  
        \# from celery.exceptions import OperationalError  
        \# if isinstance(e, OperationalError): ...  
        raise HTTPException(  
            status\_code=status.HTTP\_503\_SERVICE\_UNAVAILABLE,  
            detail="Failed to queue command. Check queue service (Redis/Celery)."  
        )

\# \--- Optional: Endpoint to check command status \---  
@router.get("/{job\_id}/status", response\_model=CommandResponse, tags=\["Agent Commands"\])  
async def get\_command\_status(job\_id: str, current\_user: CurrentUser):  
    """Checks the status and result (if ready) of a previously submitted command task."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get() or str(uuid.uuid4()), user=current\_user.username, job\_id=job\_id)  
    log.info("Checking command status.")  
    try:  
        task\_result \= AsyncResult(job\_id, app=celery\_app) \# Get result using job ID  
        status\_info \= task\_result.status  
        result\_data \= task\_result.result if task\_result.ready() else None \# Get result only if task finished

        log.debug(f"Celery task status: {status\_info}, Result available: {task\_result.ready()}")

        response\_message \= f"Command status: {status\_info}"  
        response\_details \= None  
        final\_status \= status\_info.lower() \# PENDING, STARTED, SUCCESS, FAILURE, RETRY, REVOKED

        if task\_result.successful():  
            final\_status \= "completed"  
            response\_message \= "Command completed successfully."  
            \# Assuming the task returns a dict compatible with CommandResponse details/message  
            if isinstance(result\_data, dict):  
                 response\_message \= result\_data.get("message", response\_message)  
                 response\_details \= result\_data.get("details")  
            elif result\_data: \# If result is not dict, use its string representation  
                 response\_message \= str(result\_data)

        elif task\_result.failed():  
            final\_status \= "failed"  
            log.warning(f"Command task failed. Result/Traceback: {result\_data}")  
            \# Try to extract a meaningful error message  
            error\_detail \= str(result\_data) if result\_data else "Worker task failed execution."  
            response\_message \= f"Command execution failed: {error\_detail}"

        elif status\_info \== 'STARTED':  
             final\_status \= "executing"  
             response\_message \= "Command is currently being processed."  
        elif status\_info \== 'PENDING':  
             final\_status \= "queued"  
             response\_message \= "Command is waiting in the queue."  
        elif status\_info \== 'RETRY':  
             final\_status \= "retrying"  
             response\_message \= "Command failed and is scheduled for retry."

        return CommandResponse(  
            status=final\_status,  
            message=response\_message,  
            details=response\_details,  
            job\_id=job\_id  
        )

    except Exception as e:  
        log.exception(f"Error checking command status for job\_id {job\_id}: {e}")  
        raise HTTPException(status\_code=500, detail="Failed to retrieve command status.")  
\`\`\`

\*\*\`project-c/app/api/endpoints/status.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException  
from loguru import logger  
import uuid  
from redis.asyncio import Redis \# Import async Redis client

from app.core.security import CurrentUser \# Optional: Secure status endpoint  
from app.models.api\_common import StatusResponse  
from app.core.logging\_config import trace\_id\_var  
from app.db.mongo\_client import get\_database \# For DB check  
from app.worker.celery\_app import celery\_app \# For broker check

router \= APIRouter()

@router.get("", response\_model=StatusResponse, tags=\["Status"\], summary="Application Health Check")  
async def get\_application\_status(  
    \# Optional: Require authentication to view status  
    \# current\_user: CurrentUser  
):  
    """  
    Performs health checks on critical components (Database, Message Broker)  
    and returns the overall application status.  
    """  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, api\_endpoint="/status GET")  
    log.info("Performing application status check...")

    db\_status \= "unknown"  
    broker\_status \= "unknown"  
    overall\_status \= "ok" \# Assume OK initially

    \# 1\. Check DB Connection (MongoDB Ping)  
    try:  
        db \= get\_database()  
        await db.command('ping')  
        db\_status \= "ok"  
        log.debug("Database ping successful.")  
    except Exception as e:  
        log.error(f"Database connection check failed: {e}", exc\_info=False)  
        db\_status \= "error"  
        overall\_status \= "error" \# Mark overall as error if DB fails

    \# 2\. Check Celery Broker (Redis Ping via Celery connection)  
    try:  
        \# Get connection from pool used by Celery  
        \# Using inspect() is safer but potentially slower  
        \# Alternatively, ping Redis directly using config  
        \# conn\_info \= celery\_app.connection\_for\_read().info() \# This might raise if disconnected  
        \# Trying direct ping to Redis using config  
        redis\_url \= celery\_app.conf.broker\_url or "redis://localhost:6379/0" \# Fallback just in case  
        try:  
             redis\_conn \= Redis.from\_url(redis\_url, decode\_responses=True, socket\_timeout=2, socket\_connect\_timeout=2)  
             await redis\_conn.ping()  
             await redis\_conn.close()  
             broker\_status \= "ok"  
             log.debug("Celery broker (Redis) ping successful.")  
        except Exception as redis\_e:  
            log.error(f"Celery broker (Redis) connection check failed: {redis\_e}", exc\_info=False)  
            broker\_status \= "error"  
            overall\_status \= "error" \# Mark overall as error if broker fails

    except Exception as e:  
        log.error(f"Could not check Celery broker status: {e}", exc\_info=False)  
        broker\_status \= "error"  
        overall\_status \= "error"

    status\_message \= f"Status: {overall\_status.upper()} | Database: {db\_status} | Broker: {broker\_status}"  
    log.info(f"Status check completed: {status\_message}")

    if overall\_status \== "error":  
        \# Return 503 Service Unavailable if critical components are down  
        raise HTTPException(status\_code=503, detail=status\_message)

    return StatusResponse(status=overall\_status, message=status\_message)  
\`\`\`

\*\*\`project-c/app/api/endpoints/whatsapp.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, Request, Body, Query, Path, Header  
from pydantic import BaseModel, Field  
from typing import List, Optional, Dict, Any, Annotated  
from loguru import logger  
import hmac  
import hashlib  
import os  
import json  
from datetime import datetime, timezone  
import uuid

\# Core & Utils  
from app.core.config import settings  
from app.core.logging\_config import trace\_id\_var  
from app.core.security import CurrentUser, oauth2\_scheme \# Using JWT for human actions

\# Services & DB  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.worker.celery\_app import celery\_app  
from app.db.mongo\_client import get\_database  
\# from app.services import whatsapp\_service \# Import if using Meta API calls directly here

\# Models  
from app.models.whatsapp import (  
    WhatsAppWebhookPayload,  
    SendMessagePayload, SendMessageResponse,  
    ChatModePayload, ChatModeResponse,  
    WhatsAppChatAPI, WhatsAppMessageAPI  
)

router \= APIRouter()

\# \--- Constants \---  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Webhook Signature Verification Dependency \---  
async def verify\_meta\_signature(request: Request, x\_hub\_signature\_256: Annotated\[str | None, Header(alias="X-Hub-Signature-256")\] \= None):  
    """Dependency to verify the X-Hub-Signature-256 header from Meta webhooks."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="WebhookAuth")  
    if not settings.META\_APP\_SECRET:  
        log.error("FATAL: META\_APP\_SECRET not configured. Cannot verify webhook signature.")  
        raise HTTPException(status\_code=500, detail="Webhook validation misconfigured")  
    if not x\_hub\_signature\_256:  
        log.warning("Webhook received without X-Hub-Signature-256 header.")  
        raise HTTPException(status\_code=400, detail="Missing signature header")

    if not x\_hub\_signature\_256.startswith("sha256="):  
         log.warning(f"Invalid signature format received: {x\_hub\_signature\_256}")  
         raise HTTPException(status\_code=400, detail="Invalid signature format")  
    expected\_hash \= x\_hub\_signature\_256.split("=")\[1\]

    body \= await request.body() \# Read raw body once  
    hashed \= hmac.new(settings.META\_APP\_SECRET.encode('utf-8'), body, hashlib.sha256).hexdigest()

    if not hmac.compare\_digest(hashed, expected\_hash):  
        log.error("Webhook signature verification failed\!")  
        raise HTTPException(status\_code=403, detail="Invalid signature")

    log.debug("Webhook signature verified successfully.")  
    \# Store raw body in request state if needed by endpoint (optional)  
    \# request.state.raw\_body \= body  
    return True \# Indicate success

\# \--- Webhook Processing Logic (Moved to Helpers) \---  
async def process\_incoming\_message(message\_data, value\_data, db, log):  
    """Processes a single incoming message from the webhook."""  
    \# (Same logic as before: extract fields, prepare doc, save message, update chat, broadcast, enqueue agent task if mode='agent')  
    message\_type \= message\_data.get('type'); sender\_id\_wa \= message\_data.get('from'); message\_id\_wami \= message\_data.get('id')  
    timestamp\_unix \= int(message\_data.get('timestamp', 0)); timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)  
    content \= None; media\_info \= None  
    if message\_type \== 'text': content \= message\_data.get('text', {}).get('body')  
    elif message\_type in \['image', 'audio', 'video', 'document', 'sticker'\]: media\_info \= message\_data.get(message\_type, {}); media\_id \= media\_info.get('id'); content \= media\_info.get('caption', f"\[{message\_type.upper()}\]"); log.warning(f"Received media type '{message\_type}' (ID: {media\_id}). URL/Handling TBD.")  
    elif message\_type \== 'location': loc \= message\_data.get('location', {}); content \= f"Location: {loc.get('latitude')}, {loc.get('longitude')}"; media\_info \= loc  
    else: content \= f"\[{message\_type.upper()} Received \- Unsupported\]"; log.warning(f"Unhandled message type: {message\_type}")  
    contact\_name \= value\_data.contacts\[0\]\['profile'\]\['name'\] if value\_data.contacts else 'Unknown'  
    if not sender\_id\_wa or not message\_id\_wami: log.error(f"Webhook msg missing ID/Sender. Skipping."); return  
    chat\_id \= sender\_id\_wa; your\_phone\_id \= value\_data.metadata.get('phone\_number\_id')  
    log.info(f"Processing incoming {message\_type} message {message\_id\_wami} from {sender\_id\_wa} ({contact\_name})")  
    message\_doc \= { "\_id": message\_id\_wami, "chat\_id": chat\_id, "sender\_id": sender\_id\_wa, "recipient\_id": your\_phone\_id, "content": content or "", "type": message\_type, "timestamp": timestamp\_dt, "status": "received", "metadata": {"contact\_name": contact\_name, "media\_info": media\_info}, "createdAt": datetime.now(timezone.utc) }  
    try:  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": message\_id\_wami}, {"$set": message\_doc}, upsert=True); log.debug("Msg upserted.")  
        inc\_unread \= 1 if message\_type not in \['reaction', 'status'\] else 0  
        await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one({"\_id": chat\_id}, {"$set": {"contact\_id": sender\_id\_wa, "last\_message\_ts": timestamp\_dt, "contact\_name": contact\_name, "last\_interaction\_at": datetime.now(timezone.utc)}, "$inc": {"unread\_count": inc\_unread}, "$setOnInsert": {"\_id": chat\_id, "status": "open", "mode": "human", "created\_at": datetime.now(timezone.utc)}}, upsert=True); log.debug("Chat upserted.")  
        api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc); await ws\_manager.broadcast({"type": "new\_whatsapp\_message", "payload": api\_message.model\_dump(by\_alias=True)}); log.debug("WS broadcast sent.")  
        chat\_doc \= await db\[WHATSAPP\_CHATS\_COLLECTION\].find\_one({"\_id": chat\_id})  
        if chat\_doc and chat\_doc.get("mode") \== "agent":  
            if message\_type \== 'text': log.info("Chat is 'agent', enqueueing task."); celery\_app.send\_task("app.worker.tasks\_whatsapp.process\_agent\_whatsapp\_message", args=\[chat\_id, message\_id\_wami\], kwargs={"trace\_id": trace\_id\_var.get()})  
            else: log.info(f"Agent mode but type '{message\_type}' not processed.")  
        else: log.info("Chat is 'human' or mode unknown. No agent task.")  
    except Exception as e: log.exception(f"Error storing/processing incoming message {message\_id\_wami}: {e}")

async def process\_status\_update(status\_update, db, log):  
    """Processes a message status update from the webhook."""  
    \# (Same logic as before: update DB, broadcast WS status)  
    message\_id\_wami \= status\_update.get('id'); status\_val \= status\_update.get('status'); timestamp\_unix \= int(status\_update.get('timestamp', 0)); timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc); chat\_id \= status\_update.get('recipient\_id')  
    if not message\_id\_wami or not status\_val or not chat\_id: log.warning(f"Incomplete status update: {status\_update}"); return  
    log.info(f"Processing status update for message {message\_id\_wami}: '{status\_val}'")  
    try:  
        update\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": message\_id\_wami}, {"$set": {"status": status\_val, "status\_timestamp": timestamp\_dt}})  
        if update\_result.matched\_count \> 0:  
            log.debug(f"Msg {message\_id\_wami} status updated to '{status\_val}'."); await ws\_manager.broadcast({"type": "whatsapp\_message\_status", "payload": {"id": message\_id\_wami, "chat\_id": chat\_id, "status": status\_val, "timestamp": timestamp\_dt.isoformat()}})  
        else: log.warning(f"Status update for unknown message ID: {message\_id\_wami}")  
        if status\_val \== 'failed': error\_info \= status\_update.get('errors', \[{}\])\[0\]; log.error(f"Msg {message\_id\_wami} failed. Code: {error\_info.get('code')}, Title: {error\_info.get('title')}")  
    except Exception as e: log.exception(f"Error processing status update for {message\_id\_wami}: {e}")

\# \--- API Endpoints \---

\# 1\. Webhook Verification (GET)  
@router.get("/webhook", summary="Verify Meta webhook subscription", tags=\["WhatsApp Webhook"\])  
async def verify\_whatsapp\_webhook(  
    hub\_mode: str \= Query(..., alias="hub.mode"),  
    hub\_challenge: str \= Query(..., alias="hub.challenge"),  
    hub\_verify\_token: str \= Query(..., alias="hub.verify\_token"),  
):  
    log \= logger.bind(webhook="whatsapp\_verify")  
    log.info(f"Verification request: mode={hub\_mode}, token={hub\_verify\_token}")  
    if hub\_mode \== "subscribe" and hub\_verify\_token \== settings.META\_VERIFY\_TOKEN:  
        log.success("Verification successful.")  
        return int(hub\_challenge)  
    else:  
        log.error("Verification failed.")  
        raise HTTPException(status\_code=403, detail="Webhook verification failed")

\# 2\. Webhook Event Handler (POST)  
@router.post("/webhook", status\_code=status.HTTP\_200\_OK, summary="Receive WhatsApp messages/updates", tags=\["WhatsApp Webhook"\])  
async def handle\_whatsapp\_webhook\_endpoint(  
    payload: WhatsAppWebhookPayload,  
    signature\_verified: Annotated\[bool, Depends(verify\_meta\_signature)\] \# Dependency verifies signature  
):  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, webhook="whatsapp\_event")  
    log.info(f"Webhook received: Object='{payload.object}' Entries: {len(payload.entry)}")

    if not signature\_verified: \# Should not happen if Depends worked, but belt-and-suspenders  
         log.error("Signature verification dependency failed unexpectedly.")  
         raise HTTPException(status\_code=500, detail="Internal error during signature verification")

    db \= get\_database() \# Get MongoDB instance  
    if payload.object \== "whatsapp\_business\_account":  
        for entry in payload.entry:  
            for change in entry.changes:  
                if change.field \== "messages":  
                    value \= change.value  
                    \# Process messages and statuses concurrently within the change  
                    tasks \= \[\]  
                    if value.messages:  
                        for message\_data in value.messages:  
                            tasks.append(process\_incoming\_message(message\_data, value, entry.id, db, log))  
                    if value.statuses:  
                         for status\_update in value.statuses:  
                              tasks.append(process\_status\_update(status\_update, db, log))  
                    if tasks:  
                         await asyncio.gather(\*tasks) \# Process all messages/statuses in this change  
                else:  
                    log.info(f"Ignoring webhook change field: {change.field}")  
    else:  
        log.warning(f"Ignoring webhook for object type: {payload.object}")

    return {"status": "received"} \# Always return 200 OK quickly to Meta

\# 3\. Send Message Endpoint  
@router.post("/send", response\_model=SendMessageResponse, status\_code=status.HTTP\_202\_ACCEPTED, tags=\["WhatsApp"\], summary="Send WA msg (Human/Agent)")  
async def send\_whatsapp\_message\_endpoint(  
    payload: SendMessagePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/send", recipient=payload.recipient\_wa\_id)  
    log.info(f"Request to send {payload.type} message.")

    if payload.type \!= "text": raise HTTPException(status\_code=400, detail="Only text messages supported")  
    if not settings.META\_ACCESS\_TOKEN: raise HTTPException(status\_code=503, detail="WA sending not configured")

    internal\_message\_id \= f"out\_{current\_user.username}\_{uuid.uuid4().hex\[:8\]}"  
    chat\_id \= f"whatsapp:+{payload.recipient\_wa\_id}" \# Derive chat ID

    try:  
        db \= get\_database()  
        message\_doc \= { \# Doc to save in DB  
            "\_id": internal\_message\_id, "chat\_id": chat\_id, "sender\_id": f"employee:{current\_user.username}",  
            "recipient\_id": payload.recipient\_wa\_id, "content": payload.content, "type": payload.type,  
            "timestamp": datetime.now(timezone.utc), "status": "pending\_queue", "createdAt": datetime.now(timezone.utc)  
        }  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(message\_doc)  
        log.debug(f"Outgoing message {internal\_message\_id} stored.")

        \# Enqueue send task  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
            args=\[payload.recipient\_wa\_id, payload.content, internal\_message\_id\],  
            kwargs={"trace\_id": trace\_id}  
        )  
        log.info(f"Task enqueued to send message {internal\_message\_id}.")

        \# Broadcast this \*outgoing\* message via WS so other UIs see it  
        try:  
            api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc)  
            await ws\_manager.broadcast({"type": "new\_whatsapp\_message", "payload": api\_message.model\_dump(by\_alias=True)})  
        except Exception as ws\_err: log.error(f"Failed to broadcast outgoing message {internal\_message\_id} via WS: {ws\_err}")

        return SendMessageResponse(status="queued", internal\_message\_id=internal\_message\_id)  
    except Exception as e:  
        log.exception("Error processing send message request."); raise HTTPException(status\_code=500, detail="Failed to queue message")

\# 4\. Get Chat List Endpoint  
@router.get("/chats", response\_model=List\[WhatsAppChatAPI\], tags=\["WhatsApp"\], summary="Get recent WA chats")  
async def list\_whatsapp\_chats\_endpoint(  
    current\_user: CurrentUser,  
    limit: int \= Query(50, gt=0, le=200), skip: int \= Query(0, ge=0)  
):  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats GET")  
    log.info(f"Fetching WA chat list (limit={limit}, skip={skip}).")  
    try:  
        db \= get\_database()  
        chats\_cursor \= db\[WHATSAPP\_CHATS\_COLLECTION\].find({}).sort("last\_interaction\_at", \-1).skip(skip).limit(limit)  
        chats \= await chats\_cursor.to\_list(length=limit)  
        log.success(f"Retrieved {len(chats)} chats.")  
        return \[WhatsAppChatAPI.model\_validate(chat) for chat in chats\]  
    except Exception as e: log.exception("Error fetching WA chats."); raise HTTPException(status\_code=500, detail="Failed to retrieve chats")

\# 5\. Get Messages for a Chat Endpoint  
@router.get("/chats/{chat\_id}/messages", response\_model=List\[WhatsAppMessageAPI\], tags=\["WhatsApp"\], summary="Get message history")  
async def get\_whatsapp\_chat\_messages\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID (e.g., whatsapp:+1555...)"),  
    current\_user: CurrentUser,  
    limit: int \= Query(50, gt=0, le=200),  
    before\_ts\_iso: Optional\[str\] \= Query(None, description="Fetch messages before this ISO timestamp (optional pagination)")  
):  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/messages GET", chat\_id=chat\_id)  
    log.info(f"Fetching messages (limit={limit}, before={before\_ts\_iso}).")  
    try:  
        db \= get\_database()  
        query\_filter \= {"chat\_id": chat\_id}  
        if before\_ts\_iso:  
             try: query\_filter\["timestamp"\] \= {"$lt": datetime.fromisoformat(before\_ts\_iso.replace('Z', '+00:00'))} \# Parse ISO string  
             except ValueError: raise HTTPException(status\_code=400, detail="Invalid timestamp format. Use ISO 8601.")

        messages\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(query\_filter).sort("timestamp", \-1).limit(limit)  
        messages \= await messages\_cursor.to\_list(length=limit)  
        log.success(f"Retrieved {len(messages)} messages.")  
        \# Return newest first as requested by sort, client can reverse if needed  
        return \[WhatsAppMessageAPI.model\_validate(msg) for msg in messages\]  
    except Exception as e: log.exception(f"Error fetching messages for chat {chat\_id}."); raise HTTPException(status\_code=500, detail="Failed to retrieve messages")

\# 6\. Set Chat Mode Endpoint  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, tags=\["WhatsApp"\], summary="Set human/agent mode")  
async def set\_chat\_mode\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID to modify"),  
    payload: ChatModePayload,  
    current\_user: CurrentUser  
):  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/mode POST", chat\_id=chat\_id)  
    log.info(f"Request to set chat mode to '{payload.mode}'.")  
    try:  
        db \= get\_database()  
        update\_result \= await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
            {"\_id": chat\_id},  
            {"$set": {  
                "mode": payload.mode,  
                "last\_mode\_change\_by": current\_user.username,  
                "last\_mode\_change\_at": datetime.now(timezone.utc)  
            }}  
        )  
        if update\_result.matched\_count \== 0: raise HTTPException(status\_code=404, detail="Chat not found")  
        status\_msg \= "updated"  
        if update\_result.modified\_count \== 0: log.info(f"Mode already set to '{payload.mode}'."); status\_msg \= "no\_change"  
        else: log.success(f"Mode updated to '{payload.mode}'.")  
        \# Broadcast mode change  
        await ws\_manager.broadcast({"type": "whatsapp\_chat\_mode\_update", "payload": {"chat\_id": chat\_id, "mode": payload.mode}})  
        return ChatModeResponse(chat\_id=chat\_id, new\_mode=payload.mode, status=status\_msg)  
    except Exception as e: log.exception(f"Error updating mode for chat {chat\_id}."); raise HTTPException(status\_code=500, detail="Failed to update mode")

\`\`\`

\---  
\*\*\`project-c/app/api/endpoints/websocket.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, WebSocket, WebSocketDisconnect, Depends, Query, HTTPException, status  
from loguru import logger  
import os  
import uuid  
from typing import Annotated \# Use Annotated for Depends clarity

\# Use connection manager singleton  
from app.websocket.connection\_manager import manager as ws\_manager  
\# Import security dependencies for authentication  
from app.core.security import (  
    oauth2\_scheme, \# Can potentially be adapted for WS auth token  
    get\_current\_user\_from\_token,  
    TokenData, \# Use the defined TokenData model  
    CredentialsException,  
    settings \# Import settings for API Key check  
)

router \= APIRouter()

\# \--- Dependency for WebSocket Authentication \---  
async def get\_current\_user\_ws(  
    websocket: WebSocket,  
    token: str | None \= Query(None, description="JWT token for WebSocket authentication"),  
    apiKey: str | None \= Query(None, alias="apiKey", description="Static API key for WebSocket authentication") \# Allow either token or apiKey  
) \-\> str: \# Returns a user identifier string (e.g., username or api\_key\_user)  
    """  
    Authenticates WebSocket connection using either JWT token or static API key  
    passed as query parameters. Returns a user identifier on success.  
    Raises WebSocketDisconnect on failure.  
    """  
    log \= logger.bind(websocket\_client=f"{websocket.client.host}:{websocket.client.port}", service="WSAuth")  
    user\_identifier: str | None \= None

    \# Priority 1: JWT Token  
    if token:  
        log.debug("Attempting WebSocket authentication via JWT token.")  
        try:  
            \# We need to adapt token validation for query param context  
            \# Reusing get\_current\_user\_from\_token directly might be tricky as it expects header  
            \# Simple Decode Example (replace with robust validation if needed):  
            payload \= jwt.decode(token, settings.SECRET\_KEY, algorithms=\[settings.ALGORITHM\])  
            username \= payload.get("sub")  
            if not username: raise CredentialsException("Missing username (sub) in token")  
            \# TODO: Add active user check here if necessary by fetching user from DB  
            user\_identifier \= username \# Use username as identifier  
            log.info(f"WebSocket authenticated via JWT for user: {user\_identifier}")  
        except Exception as e: \# Catch JWTError, CredentialsException etc.  
             log.warning(f"JWT validation failed for WebSocket: {e}")  
             raise WebSocketDisconnect(code=status.WS\_1008\_POLICY\_VIOLATION, reason=f"Invalid or expired token: {e}") from e

    \# Priority 2: Static API Key  
    elif apiKey:  
        log.debug("Attempting WebSocket authentication via API Key.")  
        if settings.API\_KEY and hmac.compare\_digest(apiKey, settings.API\_KEY):  
            user\_identifier \= f"api\_key\_user\_{apiKey\[:5\]}" \# Generic ID for API key users  
            log.info(f"WebSocket authenticated via API Key: {user\_identifier}")  
        else:  
             log.warning("Invalid API Key provided for WebSocket.")  
             raise WebSocketDisconnect(code=status.WS\_1008\_POLICY\_VIOLATION, reason="Invalid API Key")

    \# No authentication method provided  
    else:  
        log.warning("No authentication credentials (token or apiKey) provided for WebSocket.")  
        raise WebSocketDisconnect(code=status.WS\_1008\_POLICY\_VIOLATION, reason="Authentication required")

    if not user\_identifier: \# Should not happen if logic above is correct  
        log.error("Authentication logic failed to produce a user identifier.")  
        raise WebSocketDisconnect(code=status.WS\_1011\_INTERNAL\_ERROR, reason="Internal authentication error")

    return user\_identifier

\# \--- WebSocket Endpoint \---  
@router.websocket("/updates", name="websocket\_updates")  
async def websocket\_endpoint(  
    websocket: WebSocket,  
    \# Use the authentication dependency \- it raises WebSocketDisconnect on failure  
    user\_id: str \= Depends(get\_current\_user\_ws)  
):  
    """  
    Handles authenticated WebSocket connections for real-time updates.  
    Authentication via ?token=\<JWT\> or ?apiKey=\<STATIC\_KEY\> query parameter.  
    """  
    log \= logger.bind(websocket\_client=f"{websocket.client.host}:{websocket.client.port}", user=user\_id)  
    await ws\_manager.connect(websocket, user\_id=user\_id)  
    try:  
        \# Send initial confirmation  
        await ws\_manager.send\_personal\_message(  
            {"type": "status", "detail": f"Connected as {user\_id}. Listening for updates..."},  
            user\_id  
        )

        \# Keep connection alive and listen for optional messages from client  
        while True:  
            try:  
                \# Keep connection open \- adjust timeout if needed via websocket.receive settings  
                \# Or implement explicit ping/pong keep-alive  
                data \= await websocket.receive\_text()  
                log.debug(f"Received WS message: {data}")  
                \# Example: Pong back for client-side ping or process other client commands  
                if data.lower() \== 'ping':  
                    await websocket.send\_text('pong')  
                else:  
                    await ws\_manager.send\_personal\_message({"type": "echo", "received": data}, user\_id)  
            except WebSocketDisconnect as e:  
                 log.info(f"WebSocket disconnected cleanly (code: {e.code}, reason: {e.reason})")  
                 break \# Exit loop on expected disconnect  
            except Exception as loop\_err:  
                 log.exception(f"Error during WebSocket receive/process loop: {loop\_err}")  
                 \# Attempt to close gracefully before breaking  
                 await websocket.close(code=status.WS\_1011\_INTERNAL\_ERROR)  
                 break \# Exit loop on error

    except Exception as e:  
        log.exception(f"Unhandled WebSocket error during connection/handshake phase: {e}")  
    finally:  
        \# Ensure disconnection in all cases (clean exit, errors)  
        \# Disconnect takes user\_id for proper map cleanup  
        await ws\_manager.disconnect(websocket, user\_id=user\_id)

\# \--- Need JWT and HMAC for WebSocket Auth \---  
from jose import jwt  
import hmac  
\`\`\`

\---  
\*\*\`project-c/app/api/v1.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends  
from app.core.security import oauth2\_scheme \# For securing the whole v1 router if needed

\# Import endpoint routers  
from app.api.endpoints import auth, command, status, whatsapp, websocket

\# Optional dependency to secure all v1 routes (remove if endpoints handle auth individually)  
\# async def verify\_v1\_access(token: str \= Depends(oauth2\_scheme)):  
\#     \# Perform basic token check or more complex permission check for v1 access  
\#     if not token: \# This check is usually handled by Depends(oauth2\_scheme) itself  
\#          raise HTTPException(status\_code=401, detail="Not authenticated for API v1")  
\#     return token

router \= APIRouter(  
    \# dependencies=\[Depends(verify\_v1\_access)\] \# Uncomment to secure all routes below  
)

\# Include endpoint routers with prefixes  
router.include\_router(auth.router, prefix="/auth", tags=\["Authentication"\])  
router.include\_router(command.router, prefix="/command", tags=\["Agent Commands"\])  
router.include\_router(status.router, prefix="/status", tags=\["Status"\])  
router.include\_router(whatsapp.router, prefix="/whatsapp", tags=\["WhatsApp Gateway"\])

\# Include WebSocket router \- The path defined in its decorator is the effective one  
\# Clients connect to ws://.../ws/updates (relative to FastAPI root)  
\# Including it here helps organization and Swagger UI potentially listing it (though WS isn't fully supported in Swagger UI)  
router.include\_router(websocket.router, prefix="/ws", tags=\["WebSocket"\])

\# Root of v1 (Optional)  
@router.get("/", tags=\["API Root"\])  
async def read\_api\_root():  
    return {"message": "Welcome to the PromptOS API v1"}

\`\`\`

\---  
\*\*\`project-c/app/main.py\`\*\*

\`\`\`python  
from fastapi import FastAPI, Request, Depends  
from contextlib import asynccontextmanager  
from loguru import logger  
from fastapi.middleware.cors import CORSMiddleware  
import sentry\_sdk  
from sentry\_sdk.integrations.fastapi import FastApiIntegration  
from sentry\_sdk.integrations.celery import CeleryIntegration  
from sentry\_sdk.integrations.redis import RedisIntegration  
from sentry\_sdk.integrations.logging import LoggingIntegration, ignore\_logger  
import logging \# For Sentry ignore\_logger

from app.core.config import settings  
from app.core.logging\_config import setup\_logging, add\_trace\_id\_middleware  
from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection  
from app.api.v1 import router as api\_v1\_router  
\# Import function to initialize Arq Redis pool used by API endpoints  
\# Corrected: Arq Pool init is now inside the message endpoint dependency  
\# from app.api.endpoints.message import initialize\_arq\_pool \# No longer needed here for Arq  
\# Celery doesn't need explicit pool init here, worker connects independently

\# \--- Initialize Logging \---  
setup\_logging()

\# \--- Initialize Sentry (Optional) \---  
if settings.SENTRY\_DSN:  
    try:  
        \# Ignore specific loggers if they are too noisy for Sentry  
        ignore\_logger("uvicorn.access")  
        ignore\_logger("arq.worker") \# Example: Ignore default arq worker logs if needed

        sentry\_logging \= LoggingIntegration(  
            level=logging.INFO,        \# Capture info and above as breadcrumbs  
            event\_level=logging.ERROR  \# Send errors and critical as Sentry events  
        )  
        sentry\_sdk.init(  
            dsn=settings.SENTRY\_DSN,  
            integrations=\[  
                FastApiIntegration(transaction\_style="url"), \# Use URL path as transaction name  
                CeleryIntegration(monitor\_beat\_tasks=True), \# Monitor Celery Beat tasks  
                RedisIntegration(),  
                sentry\_logging,  
            \],  
            traces\_sample\_rate=1.0, \# Sample 100% of transactions (adjust for production)  
            profiles\_sample\_rate=1.0, \# Sample 100% of profiles (adjust for production)  
            send\_default\_pii=False, \# Do not send potentially PII data  
            attach\_stacktrace=True,  
            \# environment="production" \# Set based on deployment environment  
        )  
        logger.info("Sentry SDK initialized successfully.")  
    except Exception as e:  
        logger.error(f"Failed to initialize Sentry SDK: {e}", exc\_info=True)

\# \--- Lifespan Context Manager \---  
@asynccontextmanager  
async def lifespan(app: FastAPI):  
    """Handles application startup and shutdown events."""  
    logger.info(f"Starting up {settings.PROJECT\_NAME}...")  
    \# Connect to MongoDB on startup  
    await connect\_to\_mongo()  
    \# Arq pool for API endpoints is initialized via Depends now, no need here.  
    \# Celery worker connects independently.  
    yield \# Application runs here  
    logger.info(f"Shutting down {settings.PROJECT\_NAME}...")  
    \# Close MongoDB connection on shutdown  
    await close\_mongo\_connection()  
    logger.info("Shutdown sequence finished.")

\# \--- Create FastAPI App Instance \---  
app \= FastAPI(  
    title=settings.PROJECT\_NAME,  
    description="Backend for PromptOS agent and WhatsApp communication gateway.",  
    version="1.1.0", \# Updated version example  
    lifespan=lifespan,  
    \# Place docs under API V1 prefix for consistency  
    docs\_url=f"{settings.API\_V1\_STR}/docs",  
    redoc\_url=f"{settings.API\_V1\_STR}/redoc",  
    openapi\_url=f"{settings.API\_V1\_STR}/openapi.json"  
)

\# \--- Add Middlewares \---  
\# Order is important\!

\# 1\. Trace ID Middleware (Adds trace ID early)  
app.middleware("http")(add\_trace\_id\_middleware)

\# 2\. Sentry Middleware (Handled by FastApiIntegration)

\# 3\. CORS Middleware (Allow frontend origins)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# CHANGE IN PRODUCTION (e.g., \["http://localhost:5173", "https://your-frontend-domain.com"\])  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\], \# Include "Authorization", "X-API-Key", "X-Trace-ID" etc.  
)

\# 4\. Optional: Global Exception Middleware (If needed beyond FastAPI defaults)  
\# from app.reasoning.error\_handler import GlobalExceptionMiddleware \# Assuming this exists  
\# app.add\_middleware(GlobalExceptionMiddleware)

\# \--- Include API Routers \---  
\# Mount the V1 API router under its prefix  
app.include\_router(api\_v1\_router, prefix=settings.API\_V1\_STR)

\# \--- Root Endpoint \---  
@app.get("/", tags=\["Root"\], summary="Root health check")  
async def read\_root():  
    """Basic root endpoint indicating the API is running."""  
    logger.info("Root endpoint '/' accessed.")  
    return {"message": f"Welcome to {settings.PROJECT\_NAME} API"}

\# \--- Run with Uvicorn (for local debugging) \---  
if \_\_name\_\_ \== "\_\_main\_\_":  
    import uvicorn  
    logger.warning("Running application directly using 'python app/main.py'. Use 'uvicorn app.main:app \--reload' for development.")  
    uvicorn.run(  
        "app.main:app", \# Point to the app instance  
        host="0.0.0.0",  
        port=8000,  
        log\_level=settings.LOG\_LEVEL.lower(),  
        reload=False \# Typically no reload when run directly  
    )  
\`\`\`

\---  
\*\*\`project-c/run\_worker.sh\`\*\*

\`\`\`bash  
\#\!/bin/bash

\# This script starts the Celery worker.  
\# Ensure it's executable: chmod \+x run\_worker.sh

\# Optional: Activate virtual environment if running locally and venv exists  
VENV\_PATH="./venv" \# Adjust path if needed  
if \[ \-d "$VENV\_PATH" \] && \[ \-f "$VENV\_PATH/bin/activate" \]; then  
  echo "Activating virtual environment from $VENV\_PATH..."  
  source "$VENV\_PATH/bin/activate"  
else  
  echo "Virtual environment not found at $VENV\_PATH or not activated, assuming dependencies are available..."  
fi

\# Set PYTHONPATH if running outside Docker context where it might not be set  
export PYTHONPATH=$(pwd):$PYTHONPATH  
echo "PYTHONPATH set to: $PYTHONPATH"

echo "Starting Celery worker for PromptOS..."  
\# Read config from environment variables sourced from .env by docker-compose or local export  
echo "Broker URL: ${CELERY\_BROKER\_URL:-Not Set (Will use default)}"  
echo "Result Backend: ${CELERY\_RESULT\_BACKEND:-Not Set (Will use default)}"  
echo "Log Level: ${LOG\_LEVEL:-INFO}"  
CONCURRENCY=${CELERY\_WORKER\_CONCURRENCY:-4} \# Default concurrency if not set  
POOL\_TYPE=${CELERY\_POOL\_TYPE:-prefork} \# Default pool type (prefork, gevent, eventlet)

echo "Concurrency: $CONCURRENCY, Pool Type: $POOL\_TYPE"

\# Run the Celery worker  
\# \-A points to the Celery application instance within your project structure  
\# \-l sets the log level  
\# \-P specifies the execution pool  
\# \-c sets the concurrency level

celery \-A app.worker.celery\_app worker \--loglevel=${LOG\_LEVEL:-INFO} \-P ${POOL\_TYPE} \-c ${CONCURRENCY} \--without-gossip \--without-mingle \--without-heartbeat

\# Use \--without options if running a single worker node without needing cluster features, can reduce noise/overhead.  
\# Remove them if you plan to scale workers or use advanced features.

\# Optional: Start Celery Beat in a separate process/container if you have scheduled tasks  
\# echo "Starting Celery Beat scheduler..."  
\# celery \-A app.worker.celery\_app beat \--loglevel=${LOG\_LEVEL:-INFO} \--scheduler django\_celery\_beat.schedulers:DatabaseScheduler \# Example

echo "Celery worker process finished."

\`\`\`

\---

This provides the \*\*complete backend code for Project C\*\*, ready for you to set up and run following the \`README.md\` instructions. Remember to create the \`.env\` file with your actual secrets\!

\*\*\*UPDATES\!\!\!\*\*\*

Okay, let's generate the code for \*\*Phase 1: Core Communication & WhatsApp Gateway (Human Mode)\*\* for the \*\*Backend (\`promptos\_backend\`)\*\*.

This will involve:

1\.  Creating the new files for WhatsApp and WebSocket endpoints.  
2\.  Updating existing files (\`main.py\`, \`v1.py\`, Celery app) to integrate them.  
3\.  Implementing the stub logic for storing/retrieving from MongoDB (using Motor).  
4\.  Implementing the basic WebSocket connection management and broadcast.  
5\.  Implementing the Celery task stub for sending messages.  
6\.  Ensuring JWT authentication is applied to relevant new routes.

\*\*Note:\*\* This assumes you have the MongoDB and Redis services running (e.g., via the \`docker-compose.yml\` provided earlier or separate instances) and the necessary environment variables (especially Meta API ones) are set in \`.env\`, although the Meta \*calls\* themselves won't be fully implemented in this phase.

\---  
\*\*1. New Files\*\*  
\---

\*\*\`promptos\_backend/app/api/endpoints/websocket.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, WebSocket, WebSocketDisconnect, Depends, Query, HTTPException, status  
from loguru import logger  
import uuid  
from typing import Annotated

\# Use connection manager singleton  
from app.websocket.connection\_manager import manager as ws\_manager  
\# Import security dependencies for authentication  
from app.core.security import (  
    TokenData, \# Use the defined TokenData model  
    CredentialsException,  
    settings, \# Import settings for API Key check  
    \# Assume a function to verify token passed via query (needs implementation/adaptation)  
    \# verify\_jwt\_in\_query \# Placeholder name  
)  
from jose import jwt, JWTError \# For simplified JWT check in query param example

router \= APIRouter()

\# \--- Dependency for WebSocket Authentication \---  
\# Using Static API Key via Query Parameter (Simpler for initial setup)  
async def verify\_ws\_api\_key(  
    websocket: WebSocket,  
    apiKey: str | None \= Query(None, alias="apiKey", description="Static API key")  
) \-\> str: \# Returns a user identifier string  
     log \= logger.bind(websocket\_client=f"{websocket.client.host}:{websocket.client.port}", service="WSAuth")  
     expected\_api\_key \= settings.API\_KEY  
     \# Check if API key is configured and matches  
     if not expected\_api\_key or not apiKey or not hmac.compare\_digest(apiKey, expected\_api\_key):  
         log.warning(f"WS connection rejected: Invalid or missing API Key.")  
         \# Use WebSocketDisconnect exception to close the connection cleanly before full manager connect  
         raise WebSocketDisconnect(code=status.WS\_1008\_POLICY\_VIOLATION, reason="Invalid API Key")

     \# Use a generic identifier for API key users or derive from key if needed  
     user\_id \= f"api\_key\_user\_{expected\_api\_key\[:4\]}"  
     log.info(f"WS authenticated via API Key: {user\_id}")  
     return user\_id

\# \--- WebSocket Endpoint \---  
@router.websocket("/updates", name="websocket\_updates")  
async def websocket\_endpoint(  
    websocket: WebSocket,  
    \# Use the authentication dependency  
    user\_identifier: str \= Depends(verify\_ws\_api\_key)  
):  
    """  
    Handles authenticated WebSocket connections using API Key query param.  
    Listens for client messages (e.g., ping) and allows server broadcasts.  
    """  
    log \= logger.bind(websocket\_client=f"{websocket.client.host}:{websocket.client.port}", user=user\_identifier)

    \# Connect the authenticated user  
    await ws\_manager.connect(websocket, user\_id=user\_identifier)  
    connection\_active \= True

    try:  
        \# Send welcome message  
        await ws\_manager.send\_personal\_message(  
            {"type": "status", "detail": f"Connected as {user\_identifier}"},  
            user\_identifier  
        )

        \# Main loop to keep connection alive and handle client messages  
        while connection\_active:  
            try:  
                \# Wait for a message from the client  
                data \= await websocket.receive\_text()  
                log.debug(f"Received WS message: {data}")

                \# Handle specific client messages  
                if data.lower() \== 'ping':  
                    await websocket.send\_text('pong')  
                    log.debug("Sent pong response.")  
                else:  
                    \# Echo back or handle other client commands if needed  
                    await ws\_manager.send\_personal\_message({"type": "echo", "received": data}, user\_identifier)

            except WebSocketDisconnect as e:  
                 \# Handle expected client disconnects  
                 log.info(f"WebSocket disconnected cleanly (code: {e.code}, reason: {e.reason})")  
                 connection\_active \= False \# Exit loop  
                 \# disconnect call is handled in finally block

            except Exception as loop\_err:  
                 \# Handle unexpected errors during the loop  
                 log.exception(f"Error during WebSocket communication loop: {loop\_err}")  
                 \# Attempt to close gracefully before exiting loop  
                 await websocket.close(code=status.WS\_1011\_INTERNAL\_ERROR)  
                 connection\_active \= False \# Exit loop

    except Exception as conn\_err:  
        \# Catch errors during the initial connect/handshake phase (less common)  
        log.exception(f"Unhandled WebSocket error during initial connection: {conn\_err}")  
    finally:  
        \# Ensure disconnection is always called when loop exits or error occurs  
        await ws\_manager.disconnect(websocket, user\_id=user\_identifier)

\# \--- Need hmac for API Key comparison \---  
import hmac  
\`\`\`

\*\*\`promptos\_backend/app/api/endpoints/whatsapp.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, Request, Body, Query, Path  
from pydantic import BaseModel, Field  
from typing import List, Optional, Dict, Any, Annotated  
from loguru import logger  
import hmac  
import hashlib  
import os  
import json  
from datetime import datetime, timezone  
import uuid

\# Core & Utils  
from app.core.config import settings  
from app.core.logging\_config import trace\_id\_var  
from app.core.security import CurrentUser \# JWT for human actions  
from app.websocket.connection\_manager import manager as ws\_manager \# WS manager  
from app.worker.celery\_app import celery\_app \# Celery for async tasks  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase \# Mongo client

\# Models  
from app.models.whatsapp import (  
    WhatsAppWebhookPayload, SendMessagePayload, SendMessageResponse,  
    ChatModePayload, ChatModeResponse, WhatsAppChatAPI, WhatsAppMessageAPI  
)

router \= APIRouter()

\# \--- Constants \---  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Webhook Signature Verification Dependency \---  
async def verify\_meta\_signature(request: Request, x\_hub\_signature\_256: Annotated\[str | None, Header(alias="X-Hub-Signature-256")\] \= None):  
    """Dependency to verify the X-Hub-Signature-256 header from Meta webhooks."""  
    \# (Same verify\_meta\_signature logic as previous response)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="WebhookAuth")  
    if not settings.META\_APP\_SECRET: log.error("FATAL: META\_APP\_SECRET not configured."); raise HTTPException(status\_code=500, detail="Webhook validation misconfigured")  
    if not x\_hub\_signature\_256: log.warning("Webhook missing signature header."); raise HTTPException(status\_code=400, detail="Missing signature header")  
    if not x\_hub\_signature\_256.startswith("sha256="): log.warning(f"Invalid signature format: {x\_hub\_signature\_256}"); raise HTTPException(status\_code=400, detail="Invalid signature format")  
    expected\_hash \= x\_hub\_signature\_256.split("=")\[1\]  
    body \= await request.body()  
    hashed \= hmac.new(settings.META\_APP\_SECRET.encode('utf-8'), body, hashlib.sha256).hexdigest()  
    if not hmac.compare\_digest(hashed, expected\_hash): log.error("Webhook signature verification failed\!"); raise HTTPException(status\_code=403, detail="Invalid signature")  
    log.debug("Webhook signature verified successfully.")  
    request.state.raw\_body \= body \# Store body in state for potential reuse  
    return True

\# \--- Webhook Processing Logic Helpers \---  
async def process\_incoming\_message(message\_data, value\_data, db, log):  
    """Processes a single incoming message from the webhook."""  
    \# (Same logic as before: extract fields, prepare doc, save message, update chat, broadcast WS, NO agent check yet)  
    message\_type \= message\_data.get('type'); sender\_id\_wa \= message\_data.get('from'); message\_id\_wami \= message\_data.get('id')  
    timestamp\_unix \= int(message\_data.get('timestamp', 0)); timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)  
    content \= None; media\_info \= None  
    if message\_type \== 'text': content \= message\_data.get('text', {}).get('body')  
    elif message\_type in \['image', 'audio', 'video', 'document', 'sticker'\]: media\_info \= message\_data.get(message\_type, {}); media\_id \= media\_info.get('id'); content \= media\_info.get('caption', f"\[{message\_type.upper()}\]"); log.warning(f"Received media type '{message\_type}' (ID: {media\_id}). URL/Handling TBD.")  
    elif message\_type \== 'location': loc \= message\_data.get('location', {}); content \= f"Location: {loc.get('latitude')}, {loc.get('longitude')}"; media\_info \= loc  
    else: content \= f"\[{message\_type.upper()} Received \- Unsupported\]"; log.warning(f"Unhandled message type: {message\_type}. Raw: {message\_data}")  
    contact\_name \= value\_data.contacts\[0\]\['profile'\]\['name'\] if value\_data.contacts else 'Unknown'  
    if not sender\_id\_wa or not message\_id\_wami: log.error(f"Webhook msg missing ID/Sender. Skipping."); return  
    chat\_id \= sender\_id\_wa; your\_phone\_id \= value\_data.metadata.get('phone\_number\_id')  
    log.info(f"Processing incoming {message\_type} message {message\_id\_wami} from {sender\_id\_wa} ({contact\_name})")  
    message\_doc \= { "\_id": message\_id\_wami, "chat\_id": chat\_id, "sender\_id": sender\_id\_wa, "recipient\_id": your\_phone\_id, "content": content or "", "type": message\_type, "timestamp": timestamp\_dt, "status": "received", "metadata": {"contact\_name": contact\_name, "media\_info": media\_info}, "createdAt": datetime.now(timezone.utc) }  
    try:  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": message\_id\_wami}, {"$set": message\_doc}, upsert=True); log.debug("Msg upserted.")  
        inc\_unread \= 1 if message\_type not in \['reaction', 'status'\] else 0  
        await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one({"\_id": chat\_id}, {"$set": {"contact\_id": sender\_id\_wa, "last\_message\_ts": timestamp\_dt, "contact\_name": contact\_name, "last\_interaction\_at": datetime.now(timezone.utc)}, "$inc": {"unread\_count": inc\_unread}, "$setOnInsert": {"\_id": chat\_id, "status": "open", "mode": "human", "created\_at": datetime.now(timezone.utc)}}, upsert=True); log.debug("Chat upserted.")  
        api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc); await ws\_manager.broadcast({"type": "new\_whatsapp\_message", "payload": api\_message.model\_dump(by\_alias=True)}); log.debug("WS broadcast sent.")  
        \# \--- Agent Check REMOVED for Phase 1 \---  
        \# chat\_doc \= await db\[WHATSAPP\_CHATS\_COLLECTION\].find\_one({"\_id": chat\_id})  
        \# if chat\_doc and chat\_doc.get("mode") \== "agent": ... enqueue task ...  
        log.info("Agent check skipped in Phase 1.")  
    except Exception as e: log.exception(f"Error storing/processing incoming message {message\_id\_wami}: {e}")

async def process\_status\_update(status\_update, db, log):  
    """Processes a message status update from the webhook."""  
    \# (Same logic as before: update DB, broadcast WS status)  
    message\_id\_wami \= status\_update.get('id'); status\_val \= status\_update.get('status'); timestamp\_unix \= int(status\_update.get('timestamp', 0)); timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc); chat\_id \= status\_update.get('recipient\_id')  
    if not message\_id\_wami or not status\_val or not chat\_id: log.warning(f"Incomplete status update: {status\_update}"); return  
    log.info(f"Processing status update for message {message\_id\_wami}: '{status\_val}'")  
    try:  
        update\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": message\_id\_wami}, {"$set": {"status": status\_val, "status\_timestamp": timestamp\_dt}})  
        if update\_result.matched\_count \> 0:  
            log.debug(f"Msg {message\_id\_wami} status updated to '{status\_val}'."); await ws\_manager.broadcast({"type": "whatsapp\_message\_status", "payload": {"id": message\_id\_wami, "chat\_id": chat\_id, "status": status\_val, "timestamp": timestamp\_dt.isoformat()}})  
        else: log.warning(f"Status update for unknown message ID: {message\_id\_wami}")  
        if status\_val \== 'failed': error\_info \= status\_update.get('errors', \[{}\])\[0\]; log.error(f"Msg {message\_id\_wami} failed. Code: {error\_info.get('code')}, Title: {error\_info.get('title')}")  
    except Exception as e: log.exception(f"Error processing status update for {message\_id\_wami}: {e}")

\# \--- API Endpoints \---

@router.get("/webhook", summary="Verify Meta webhook subscription", tags=\["WhatsApp Webhook"\])  
async def verify\_whatsapp\_webhook(  
    hub\_mode: str \= Query(..., alias="hub.mode"),  
    hub\_challenge: str \= Query(..., alias="hub.challenge"),  
    hub\_verify\_token: str \= Query(..., alias="hub.verify\_token"),  
):  
    \# (Same logic as before)  
    log \= logger.bind(webhook="whatsapp\_verify"); log.info(f"Verification request: mode={hub\_mode}, token={hub\_verify\_token}")  
    if hub\_mode \== "subscribe" and hub\_verify\_token \== settings.META\_VERIFY\_TOKEN: log.success("Verification successful."); return int(hub\_challenge)  
    else: log.error("Verification failed."); raise HTTPException(status\_code=403, detail="Webhook verification failed")

@router.post("/webhook", status\_code=status.HTTP\_200\_OK, summary="Receive WhatsApp messages/updates", tags=\["WhatsApp Webhook"\])  
async def handle\_whatsapp\_webhook\_endpoint(  
    payload: WhatsAppWebhookPayload,  
    signature\_verified: Annotated\[bool, Depends(verify\_meta\_signature)\]  
):  
    \# (Same logic as before, calling helpers)  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4()); log \= logger.bind(trace\_id=trace\_id, webhook="whatsapp\_event"); log.info(f"Webhook received: Object='{payload.object}' Entries: {len(payload.entry)}")  
    if not signature\_verified: raise HTTPException(status\_code=500, detail="Internal error during signature verification")  
    db \= get\_database()  
    if payload.object \== "whatsapp\_business\_account":  
        tasks\_to\_run \= \[\]  
        for entry in payload.entry:  
            for change in entry.changes:  
                if change.field \== "messages":  
                    value \= change.value  
                    if value.messages:  
                        for message\_data in value.messages: tasks\_to\_run.append(process\_incoming\_message(message\_data, value, entry.id, db, log))  
                    if value.statuses:  
                         for status\_update in value.statuses: tasks\_to\_run.append(process\_status\_update(status\_update, db, log))  
                else: log.info(f"Ignoring change field: {change.field}")  
        if tasks\_to\_run: await asyncio.gather(\*tasks\_to\_run) \# Process concurrently  
    else: log.warning(f"Ignoring webhook for object type: {payload.object}")  
    return {"status": "received"}

@router.post("/send", response\_model=SendMessageResponse, status\_code=status.HTTP\_202\_ACCEPTED, tags=\["WhatsApp"\], summary="Send WA msg (Human)")  
async def send\_whatsapp\_message\_endpoint(  
    payload: SendMessagePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    """(Endpoint logic \- same as before: validate, store outgoing msg, enqueue send task, broadcast WS)"""  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4()); log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/send", recipient=payload.recipient\_wa\_id)  
    log.info(f"Request to send {payload.type} message."); log.debug(f"Send payload: {payload.model\_dump()}")  
    if payload.type \!= "text": raise HTTPException(status\_code=400, detail="Only text messages supported")  
    if not settings.META\_ACCESS\_TOKEN: raise HTTPException(status\_code=503, detail="WA sending not configured")  
    internal\_message\_id \= f"out\_{current\_user.username}\_{uuid.uuid4().hex\[:8\]}"; chat\_id \= f"whatsapp:+{payload.recipient\_wa\_id}" \# Assuming WA ID format  
    try:  
        db \= get\_database()  
        message\_doc \= { "\_id": internal\_message\_id, "chat\_id": chat\_id, "sender\_id": f"employee:{current\_user.username}", "recipient\_id": payload.recipient\_wa\_id, "content": payload.content, "type": payload.type, "timestamp": datetime.now(timezone.utc), "status": "pending\_queue", "createdAt": datetime.now(timezone.utc) }  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(message\_doc); log.debug(f"Outgoing message {internal\_message\_id} stored.")  
        celery\_app.send\_task("app.worker.tasks\_whatsapp.send\_whatsapp\_message", args=\[payload.recipient\_wa\_id, payload.content, internal\_message\_id\], kwargs={"trace\_id": trace\_id}); log.info(f"Task enqueued to send message {internal\_message\_id}.")  
        try: \# Broadcast outgoing message to potentially other connected employees  
            api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc); await ws\_manager.broadcast({"type": "new\_whatsapp\_message", "payload": api\_message.model\_dump(by\_alias=True)})  
        except Exception as ws\_err: log.error(f"Failed to broadcast outgoing message {internal\_message\_id} via WS: {ws\_err}")  
        return SendMessageResponse(status="queued", internal\_message\_id=internal\_message\_id)  
    except Exception as e: log.exception("Error processing send message request."); raise HTTPException(status\_code=500, detail="Failed to queue message")

@router.get("/chats", response\_model=List\[WhatsAppChatAPI\], tags=\["WhatsApp"\], summary="Get recent WA chats")  
async def list\_whatsapp\_chats\_endpoint(  
    current\_user: CurrentUser,  
    limit: int \= Query(50, gt=0, le=200), skip: int \= Query(0, ge=0)  
):  
    """(Endpoint logic \- same as before: fetch chats from Mongo, sort, limit, skip)"""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats GET"); log.info(f"Fetching WA chat list (limit={limit}, skip={skip}).")  
    try:  
        db \= get\_database(); chats\_cursor \= db\[WHATSAPP\_CHATS\_COLLECTION\].find({}).sort("last\_interaction\_at", \-1).skip(skip).limit(limit)  
        chats \= await chats\_cursor.to\_list(length=limit); log.success(f"Retrieved {len(chats)} chats.")  
        return \[WhatsAppChatAPI.model\_validate(chat) for chat in chats\]  
    except Exception as e: log.exception("Error fetching WA chats."); raise HTTPException(status\_code=500, detail="Failed to retrieve chats")

@router.get("/chats/{chat\_id}/messages", response\_model=List\[WhatsAppMessageAPI\], tags=\["WhatsApp"\], summary="Get message history")  
async def get\_whatsapp\_chat\_messages\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID (user WA ID, no prefix needed internally)", pattern=r"^\\d+$"), \# Expect number only from path  
    current\_user: CurrentUser,  
    limit: int \= Query(50, gt=0, le=200),  
    before\_ts\_iso: Optional\[str\] \= Query(None, description="Fetch messages before this ISO timestamp (optional pagination)")  
):  
    """(Endpoint logic \- same as before: fetch messages from Mongo, sort, limit, paginate)"""  
    \# Use the chat\_id directly as it should be the identifier in MongoDB now  
    mongo\_chat\_id \= chat\_id  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/messages GET", chat\_id=mongo\_chat\_id)  
    log.info(f"Fetching messages (limit={limit}, before={before\_ts\_iso}).")  
    try:  
        db \= get\_database(); query\_filter \= {"chat\_id": mongo\_chat\_id}  
        if before\_ts\_iso:  
             try: query\_filter\["timestamp"\] \= {"$lt": datetime.fromisoformat(before\_ts\_iso.replace('Z', '+00:00'))}  
             except ValueError: raise HTTPException(status\_code=400, detail="Invalid timestamp format.")  
        messages\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(query\_filter).sort("timestamp", \-1).limit(limit)  
        messages \= await messages\_cursor.to\_list(length=limit); log.success(f"Retrieved {len(messages)} messages.")  
        return \[WhatsAppMessageAPI.model\_validate(msg) for msg in messages\]  
    except Exception as e: log.exception(f"Error fetching messages for chat {mongo\_chat\_id}."); raise HTTPException(status\_code=500, detail="Failed to retrieve messages")

\# \--- Phase 2 Endpoint Stubs \---  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, tags=\["WhatsApp"\], summary="Set human/agent mode (Phase 2)")  
async def set\_chat\_mode\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID to modify", pattern=r"^\\d+$"),  
    payload: ChatModePayload,  
    current\_user: CurrentUser  
):  
    """Sets the processing mode (human or agent) for a specific WhatsApp chat."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/mode POST", chat\_id=chat\_id)  
    log.info(f"Request received to set chat mode to '{payload.mode}'. IMPLEMENTATION PENDING PHASE 2.")  
    \# \--- TODO: Phase 2 Implementation \---  
    \# 1\. Connect to DB  
    \# 2\. Update chat document \`mode\` field  
    \# 3\. Check update result  
    \# 4\. Broadcast change via WebSocket  
    \# \---  
    await asyncio.sleep(0.1) \# Simulate DB call  
    mock\_status \= "update\_requested"  
    return ChatModeResponse(chat\_id=chat\_id, new\_mode=payload.mode, status=mock\_status)

\# \--- Need asyncio for helpers \---  
import asyncio  
\`\`\`

\---  
\*\*\`promptos\_backend/app/worker/tasks\_whatsapp.py\`\*\*

\`\`\`python  
from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
from typing import List, Optional, Dict, Any

\# Import necessary services and DB client/models  
from app.services import ai\_service, whatsapp\_service  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.models.whatsapp import WhatsAppMessageAPI \# For broadcasting formatted msg

\# Define collection names consistently  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Placeholder for Vox Fallback \---  
async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):  
     log \= logger.bind(trace\_id=trace\_id, service="VoxFallback")  
     log.warning(f"\[FALLBACK TRIGGERED\] Reason: '{reason}' for User: '{user\_id}', MsgID: {message\_id}. (MOCK)")  
     await asyncio.sleep(0.1)

\# \--- Task for Agent Processing (Phase 2 \- Stubbed Logic) \---  
@celery\_app.task(bind=True, name="whatsapp.process\_agent\_message", max\_retries=2, default\_retry\_delay=45)  
def process\_agent\_whatsapp\_message(self, chat\_id: str, message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task placeholder for processing an incoming WhatsApp message using the AI agent.  
    Actual logic (fetching history, calling AI, saving response, enqueuing send)  
    will be implemented in Phase 2\.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, chat\_id=chat\_id, incoming\_msg\_id=message\_id)

    log.info("Received agent processing task for WhatsApp message (LOGIC PENDING PHASE 2).")  
    db: AsyncIOMotorDatabase \= get\_database()

    try:  
        \# \--- TODO: Implement Phase 2 Logic \---  
        \# 1\. Fetch incoming message & history from MongoDB  
        log.debug("Fetching message & history (Phase 2)...")  
        \# incoming\_message\_doc \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})  
        \# history\_docs \= await fetch\_history(...)

        \# 2\. Format messages for AI  
        log.debug("Formatting for AI (Phase 2)...")  
        \# ai\_messages \= format\_messages(...)

        \# 3\. Call AI Service  
        log.info("Calling AI service (Phase 2)...")  
        await asyncio.sleep(1.5) \# Simulate AI call  
        \# ai\_response\_text \= await ai\_service.generate\_chat\_response(ai\_messages, stream=False)  
        ai\_response\_text \= f"Mock AI response to message {message\_id} in chat {chat\_id}."  
        log.success(f"Mock AI response generated: '{ai\_response\_text\[:50\]}...'")

        \# 4\. Save AI response to MongoDB  
        log.debug("Saving agent response to DB (Phase 2)...")  
        \# response\_id \= f"agent\_resp\_{message\_id}\_{uuid.uuid4().hex\[:6\]}"  
        \# agent\_message\_doc \= { "\_id": response\_id, ... "sender\_id": "agent", ... }  
        \# await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)  
        response\_id \= f"mock\_agent\_resp\_{uuid.uuid4().hex\[:6\]}" \# Mock ID

        \# 5\. Enqueue task to send the message via Meta API  
        log.info("Enqueueing task to send agent response (Phase 2)...")  
        \# recipient\_wa\_id\_numeric \= chat\_id.split(':')\[-1\] \# Assuming chat\_id prefix  
        \# celery\_app.send\_task("app.worker.tasks\_whatsapp.send\_whatsapp\_message", ...)

        \# 6\. Broadcast agent response via WebSocket  
        log.debug("Broadcasting agent response via WS (Phase 2)...")  
        \# await ws\_manager.broadcast(...)

        \# 7\. Update incoming message status (optional)  
        \# await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(...)  
        \# \--- End Phase 2 Logic Placeholder \---

        log.info("Agent processing task completed (MOCK).")  
        return {"status": "success\_mock", "response\_message\_id": response\_id}

    except Exception as e:  
        log.exception("Error processing agent WhatsApp message task (MOCK).")  
        \# Update incoming message with error flag? (As in previous version)  
        \# Trigger fallback? (As in previous version)  
        raise e \# Let Celery handle retries  
    finally:  
        trace\_id\_var.reset(token)

\# \--- Task for Sending Message via Meta API \---  
@celery\_app.task(bind=True, name="whatsapp.send\_message", max\_retries=4, default\_retry\_delay=45)  
def send\_whatsapp\_message(self, recipient\_wa\_id: str, message\_text: str, internal\_message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task to send a WhatsApp message via the Meta API using whatsapp\_service.  
    Updates the message status in MongoDB based on the API result.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, recipient=recipient\_wa\_id, internal\_msg\_id=internal\_message\_id)

    log.info(f"Executing task to send WhatsApp message...")  
    db \= get\_database()  
    new\_status \= "failed\_send" \# Default status  
    wami: Optional\[str\] \= None

    try:  
        \# Run the async send function from whatsapp\_service  
        \# Need to run async code within sync Celery task  
        success, wami \= asyncio.run(  
            whatsapp\_service.send\_whatsapp\_text\_message(recipient\_wa\_id, message\_text)  
        )

        new\_status \= "sent" if success else "failed\_send"  
        log.info(f"WhatsApp API send result: Success={success}, WAMI={wami}")

        \# \--- Update status in MongoDB \---  
        update\_data \= {"status": new\_status, "status\_timestamp": datetime.now(timezone.utc)}  
        if success and wami:  
            update\_data\["official\_wami"\] \= wami \# Store official WAMI if available  
            log.info(f"Storing official WAMI {wami} for internal message {internal\_message\_id}")

        update\_result \= asyncio.run(  
             db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                 {"\_id": internal\_message\_id},  
                 {"$set": update\_data}  
             )  
        )  
        if update\_result.matched\_count \> 0:  
             log.info(f"Updated message {internal\_message\_id} status to '{new\_status}' in DB.")  
             \# \--- Broadcast status update via WebSocket \---  
             \# Run async broadcast within sync task  
             async def broadcast\_status():  
                  await ws\_manager.broadcast({  
                      "type": "whatsapp\_message\_status",  
                      "payload": {  
                          "id": internal\_message\_id, \# Use internal ID for FE mapping? Or WAMI?  
                          "status": new\_status,  
                          "wami": wami, \# Include official WAMI  
                          "timestamp": datetime.now(timezone.utc).isoformat()  
                      }  
                  })  
             asyncio.run(broadcast\_status())  
             log.debug("Status update broadcasted via WebSocket.")  
             \# \--- End Broadcast \---  
        else:  
             log.warning(f"Could not find message {internal\_message\_id} in DB to update status after sending.")  
        \# \--- End DB Update \---

        if not success:  
             \# Raise exception to trigger Celery retry only if the API call failed  
             raise RuntimeError(f"Failed to send WhatsApp message via Meta API (internal ID: {internal\_message\_id})")

        return {"status": "success" if success else "failed", "wami": wami}

    except Exception as e:  
        log.exception("Error executing send WhatsApp message task.")  
        \# Update status to failed if possible  
        try:  
            asyncio.run(  
                db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                    {"\_id": internal\_message\_id, "status": {"$nin": \["failed\_send", "failed\_system"\]}}, \# Avoid overwrite  
                    {"$set": {"status": "failed\_send", "status\_timestamp": datetime.now(timezone.utc)}}  
                )  
            )  
        except Exception as db\_upd\_err:  
            log.error(f"Failed to update message {internal\_message\_id} status to 'failed\_send' after task error: {db\_upd\_err}")  
        \# Let Celery handle retries  
        try:  
            retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries))  
            log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")  
            \# Include original exception in retry for better debugging in Flower/logs  
            self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError:  
            log.error("Max retries exceeded for send WhatsApp message task.")  
            \# Optionally trigger fallback/notification on permanent failure  
            \# asyncio.run(trigger\_vox\_fallback(recipient\_wa\_id, "send\_message\_failed\_max\_retries", internal\_message\_id, current\_trace\_id))  
            return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry: {retry\_err}")  
             raise e \# Reraise original exception if retry mechanism fails  
    finally:  
         trace\_id\_var.reset(token)

\`\`\`

\---  
\*\*\`promptos\_backend/app/websocket/connection\_manager.py\`\*\*

\`\`\`python  
from fastapi import WebSocket, WebSocketDisconnect  
from typing import List, Dict, Set, Optional, Tuple  
from loguru import logger  
import json  
import asyncio

\# \--- Connection Manager Class \---  
class ConnectionManager:  
    """Manages active WebSocket connections mapped to user identifiers."""  
    def \_\_init\_\_(self):  
        \# user\_id \-\> {ws1, ws2, ...} (Allow multiple connections per user)  
        self.active\_connections: Dict\[str, Set\[WebSocket\]\] \= {}  
        self.\_lock \= asyncio.Lock() \# Lock for thread-safe modifications

    async def connect(self, websocket: WebSocket, user\_id: str):  
        """Accepts and stores a new WebSocket connection for a user."""  
        await websocket.accept()  
        async with self.\_lock:  
            if user\_id not in self.active\_connections:  
                self.active\_connections\[user\_id\] \= set()  
            self.active\_connections\[user\_id\].add(websocket)  
            count \= sum(len(s) for s in self.active\_connections.values())  
        logger.info(f"WebSocket connected: {websocket.client} | User: '{user\_id}' | User Cons: {len(self.active\_connections.get(user\_id, set()))} | Total Cons: {count}")

    async def disconnect(self, websocket: WebSocket, user\_id: Optional\[str\] \= None):  
        """Removes a WebSocket connection. Finds user ID if not provided."""  
        removed \= False  
        disconnected\_user \= user\_id  
        async with self.\_lock:  
            if user\_id and user\_id in self.active\_connections:  
                if websocket in self.active\_connections\[user\_id\]:  
                    self.active\_connections\[user\_id\].remove(websocket)  
                    removed \= True  
                    if not self.active\_connections\[user\_id\]: \# Remove user entry if set empty  
                        del self.active\_connections\[user\_id\]  
            elif user\_id is None: \# Need to find which user it belongs to  
                for uid, ws\_set in list(self.active\_connections.items()): \# Iterate over copy of items  
                    if websocket in ws\_set:  
                        disconnected\_user \= uid \# Found the user  
                        ws\_set.remove(websocket)  
                        removed \= True  
                        if not ws\_set:  
                            del self.active\_connections\[disconnected\_user\]  
                        break \# Assume only one user per websocket

            count \= sum(len(s) for s in self.active\_connections.values())

        client\_info \= f"{websocket.client.host}:{websocket.client.port}" if websocket.client else "Unknown Client"  
        if removed:  
            logger.info(f"WebSocket disconnected: {client\_info} | User: '{disconnected\_user or 'Unknown'}' | Total Cons: {count}")  
        else:  
            logger.debug(f"Attempted to disconnect WebSocket not found or already removed: {client\_info} | User: '{disconnected\_user or 'Unknown'}'")

    async def send\_personal\_message(self, message: dict, user\_id: str):  
        """Sends a JSON message to all active WebSocket connections for a specific user."""  
        async with self.\_lock:  
            \# Get a stable list of connections for this user  
            connections \= list(self.active\_connections.get(user\_id, set()))

        if not connections:  
             logger.debug(f"No active WebSocket connection for user '{user\_id}'. Personal message skipped.")  
             return

        log \= logger.bind(websocket\_target=user\_id, message\_type=message.get("type", "unknown"))  
        log.debug(f"Sending personal message to {len(connections)} connection(s).")  
        message\_json \= json.dumps(message) \# Serialize once

        send\_tasks \= \[ws.send\_text(message\_json) for ws in connections\]  
        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        \# Handle disconnections during send (needs to be done carefully async)  
        for i, result in enumerate(results):  
            if isinstance(result, Exception):  
                websocket \= connections\[i\]  
                log.warning(f"Send failed for {websocket.client}: {result}. Disconnecting.")  
                \# Call disconnect outside the lock iteration if possible, or schedule it  
                \# Disconnecting immediately while holding lock can be complex  
                await self.disconnect(websocket, user\_id) \# Disconnect the failed one

    async def broadcast(self, message: dict):  
        """Sends a JSON message to ALL active connections across ALL users."""  
        log \= logger.bind(websocket\_target="broadcast", message\_type=message.get("type", "unknown"))

        async with self.\_lock:  
            \# Get a flat list of all active websockets  
            all\_connections \= \[ws for ws\_set in self.active\_connections.values() for ws in ws\_set\]  
            count \= len(all\_connections)

        if count \== 0:  
            log.debug("Broadcast skipped: No active connections.")  
            return

        log.debug(f"Broadcasting message to {count} total connections.")  
        message\_json \= json.dumps(message)

        send\_tasks \= \[ws.send\_text(message\_json) for ws in all\_connections\]  
        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        \# Handle disconnections (find user ID for logging/cleanup)  
        if any(isinstance(r, Exception) for r in results):  
             log.warning("Errors occurred during broadcast send. Cleaning up disconnected sockets.")  
             \# Create list of sockets that failed  
             failed\_sockets \= \[all\_connections\[i\] for i, r in enumerate(results) if isinstance(r, Exception)\]  
             \# Disconnect them (disconnect method handles finding user ID)  
             for ws in failed\_sockets:  
                  await self.disconnect(ws) \# Let disconnect find the user

\# Singleton instance for the application  
manager \= ConnectionManager()  
\`\`\`

\---  
\*\*\`promptos\_backend/app/api/v1.py\`\*\*

\`\`\`python  
from fastapi import APIRouter, Depends  
\# from app.core.security import CurrentUser \# Example if securing all v1

\# Import endpoint routers  
from app.api.endpoints import auth, command, status, whatsapp, websocket

\# Optional dependency to secure all v1 routes  
\# async def verify\_v1\_access(user: CurrentUser): \# Use the dependency  
\#     \# Add more granular checks if needed (e.g., user roles/scopes)  
\#     return user

router \= APIRouter(  
    \# dependencies=\[Depends(verify\_v1\_access)\] \# Uncomment to secure all V1 routes  
)

\# Include endpoint routers with prefixes  
router.include\_router(auth.router, prefix="/auth", tags=\["Authentication"\])  
router.include\_router(command.router, prefix="/command", tags=\["Agent Commands"\])  
router.include\_router(status.router, prefix="/status", tags=\["Status"\])  
router.include\_router(whatsapp.router, prefix="/whatsapp", tags=\["WhatsApp Gateway"\])

\# Include WebSocket router  
\# The path is defined within websocket.py (@router.websocket("/updates"))  
\# It will be accessible relative to the FastAPI root (e.g., /ws/updates)  
\# Including it here helps organize the API structure conceptually.  
router.include\_router(websocket.router, prefix="/ws", tags=\["WebSocket"\])

\# Root of v1 API  
@router.get("/", tags=\["API Root"\], summary="Get V1 API Root")  
async def read\_api\_root():  
    """Provides a simple welcome message for the V1 API."""  
    return {"message": "Welcome to the PromptOS API v1"}  
\`\`\`

\---  
\*\*\`promptos\_backend/app/main.py\`\*\*

\`\`\`python  
from fastapi import FastAPI, Request  
from contextlib import asynccontextmanager  
from loguru import logger  
from fastapi.middleware.cors import CORSMiddleware  
import sentry\_sdk  
from sentry\_sdk.integrations.fastapi import FastApiIntegration  
from sentry\_sdk.integrations.celery import CeleryIntegration  
from sentry\_sdk.integrations.redis import RedisIntegration  
from sentry\_sdk.integrations.logging import LoggingIntegration, ignore\_logger  
import logging \# For Sentry ignore\_logger

\# Core imports  
from app.core.config import settings  
from app.core.logging\_config import setup\_logging, add\_trace\_id\_middleware  
from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection  
from app.api.v1 import router as api\_v1\_router  
\# Arq pool init is now handled via dependency injection in endpoints needing it

\# \--- Initialize Logging \---  
setup\_logging()

\# \--- Initialize Sentry (Optional) \---  
if settings.SENTRY\_DSN:  
    try:  
        ignore\_logger("uvicorn.access") \# Example: Ignore noisy logger  
        sentry\_logging \= LoggingIntegration(level=logging.INFO, event\_level=logging.ERROR)  
        sentry\_sdk.init(  
            dsn=settings.SENTRY\_DSN,  
            integrations=\[ FastApiIntegration(transaction\_style="url"), CeleryIntegration(monitor\_beat\_tasks=True), RedisIntegration(), sentry\_logging, \],  
            traces\_sample\_rate=1.0, profiles\_sample\_rate=1.0, send\_default\_pii=False, attach\_stacktrace=True,  
            \# environment="production" \# Set based on deployment  
        )  
        logger.info("Sentry SDK initialized successfully.")  
    except Exception as e: logger.error(f"Failed to initialize Sentry SDK: {e}", exc\_info=True)

\# \--- Lifespan Context Manager \---  
@asynccontextmanager  
async def lifespan(app: FastAPI):  
    """Handles application startup (DB connection) and shutdown."""  
    logger.info(f"Starting up {settings.PROJECT\_NAME}...")  
    await connect\_to\_mongo() \# Connect DB on startup  
    \# Arq pool for API is initialized via Depends on first request if needed  
    yield \# Application runs  
    logger.info(f"Shutting down {settings.PROJECT\_NAME}...")  
    await close\_mongo\_connection() \# Disconnect DB on shutdown  
    logger.info("Shutdown sequence finished.")

\# \--- Create FastAPI App Instance \---  
app \= FastAPI(  
    title=settings.PROJECT\_NAME,  
    description="Backend for PromptOS agent and WhatsApp communication gateway.",  
    version="1.1.0",  
    lifespan=lifespan,  
    docs\_url=f"{settings.API\_V1\_STR}/docs",  
    redoc\_url=f"{settings.API\_V1\_STR}/redoc",  
    openapi\_url=f"{settings.API\_V1\_STR}/openapi.json"  
)

\# \--- Add Middlewares (Order Matters) \---  
\# 1\. Trace ID (early for logging)  
app.middleware("http")(add\_trace\_id\_middleware)  
\# 2\. Sentry (auto-added by integration)  
\# 3\. CORS (allow frontend)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# IMPORTANT: Restrict in production  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)  
\# 4\. Optional Custom Global Error Handler  
\# from app.reasoning.error\_handler import GlobalExceptionMiddleware  
\# app.add\_middleware(GlobalExceptionMiddleware)

\# \--- Include API Routers \---  
app.include\_router(api\_v1\_router, prefix=settings.API\_V1\_STR)

\# \--- Root Endpoint \---  
@app.get("/", tags=\["Root"\], summary="Root health check")  
async def read\_root():  
    logger.info("Root endpoint '/' accessed.")  
    return {"message": f"Welcome to {settings.PROJECT\_NAME} API"}

\# \--- Run with Uvicorn (for local debugging) \---  
if \_\_name\_\_ \== "\_\_main\_\_":  
    import uvicorn  
    logger.warning("Running application directly using 'python app/main.py'. Use 'uvicorn app.main:app \--reload' for development.")  
    uvicorn.run( "app.main:app", host="0.0.0.0", port=8000, log\_level=settings.LOG\_LEVEL.lower(), reload=False )  
\`\`\`

\---  
\*\*\`project-c/run\_worker.sh\`\*\*

\`\`\`bash  
\#\!/bin/bash

\# This script starts the Celery worker.  
\# Ensure it's executable: chmod \+x run\_worker.sh

\# Optional: Activate virtual environment if running locally and venv exists  
VENV\_PATH="./venv" \# Adjust path if needed  
if \[ \-d "$VENV\_PATH" \] && \[ \-f "$VENV\_PATH/bin/activate" \]; then  
  echo "Activating virtual environment from $VENV\_PATH..."  
  source "$VENV\_PATH/bin/activate"  
else  
  echo "Virtual environment not found at $VENV\_PATH or not activated, assuming dependencies are available..."  
fi

\# Set PYTHONPATH if necessary (often needed if run outside Docker where WORKDIR is set)  
export PYTHONPATH=$(pwd):$PYTHONPATH  
echo "PYTHONPATH set to: $PYTHONPATH"

echo "Starting Celery worker for PromptOS..."  
\# Read config from environment variables sourced from .env by docker-compose or local export  
echo "Broker URL: ${CELERY\_BROKER\_URL:-Not Set (Will use default)}"  
echo "Result Backend: ${CELERY\_RESULT\_BACKEND:-Not Set (Will use default)}"  
echo "Log Level: ${LOG\_LEVEL:-INFO}"  
CONCURRENCY=${CELERY\_WORKER\_CONCURRENCY:-4} \# Default concurrency if not set  
POOL\_TYPE=${CELERY\_POOL\_TYPE:-prefork} \# Default pool type (prefork, gevent, eventlet)

echo "Concurrency: $CONCURRENCY, Pool Type: $POOL\_TYPE"

\# Run the Celery worker  
\# \-A points to the Celery application instance within your project structure  
\# \-l sets the log level  
\# \-P specifies the execution pool  
\# \-c sets the concurrency level

\# Recommended command:  
celery \-A app.worker.celery\_app worker \--loglevel=${LOG\_LEVEL:-INFO} \-P ${POOL\_TYPE} \-c ${CONCURRENCY} \--without-gossip \--without-mingle \--without-heartbeat

\# Use \--without options if running a single worker node without needing cluster features, can reduce noise/overhead.  
\# Remove them if you plan to scale workers or use advanced features.

echo "Celery worker process finished."

\# To run Celery Beat (for scheduled tasks) in a separate process/container:  
\# celery \-A app.worker.celery\_app beat \--loglevel=INFO  
\`\`\`

\---

This should be the complete set of backend files for \*\*Project C\*\*, updated and consolidated based on our discussion. Remember to run \`pip install \-r requirements.txt\` and configure your \`.env\` file.

Fantastic\! Glad you're excited.

We now have the \*\*complete backend foundation (\`promptos\_backend\`) for Phase 1\*\* laid out. It includes:

\*   API endpoints stubs for WhatsApp (\`/webhook\`, \`/send\`, \`/chats\`, \`/messages\`).  
\*   A functional WebSocket endpoint (\`/ws/updates\`) with basic API key auth.  
\*   Celery task stubs (\`send\_whatsapp\_message\`, placeholder \`process\_agent\_whatsapp\_message\`).  
\*   Core services (Config, Logging, Security placeholders, DB Client, basic AI/Embedding service).  
\*   Docker setup.

\*\*Next Step: Implementing Phase 1 Logic in the Backend\*\*

Let's flesh out the core logic for the \*\*human-driven WhatsApp flow\*\* within the backend.

\*\*Tasks:\*\*

1\.  \*\*\`app/api/endpoints/whatsapp.py\` \- \`handle\_whatsapp\_webhook\_endpoint\`:\*\*  
    \*   Implement the \`process\_incoming\_message\` helper fully:  
        \*   Correctly parse different message types (text, maybe image/audio placeholders).  
        \*   Save the message document to MongoDB using \`get\_database()\`.  
        \*   Upsert the chat document in MongoDB.  
        \*   Format the message using \`WhatsAppMessageAPI\` Pydantic model.  
        \*   Broadcast the formatted message via \`ws\_manager.broadcast\`.  
        \*   \*\*(Skip agent check for Phase 1)\*\*.  
    \*   Implement \`process\_status\_update\` helper fully:  
        \*   Update the message status in MongoDB.  
        \*   Broadcast the status update via \`ws\_manager.broadcast\`.  
2\.  \*\*\`app/api/endpoints/whatsapp.py\` \- \`send\_whatsapp\_message\_endpoint\`:\*\*  
    \*   Ensure it correctly saves the outgoing message (sender=\`employee:{username}\`) to MongoDB.  
    \*   Ensure it correctly enqueues the \`send\_whatsapp\_message\` Celery task.  
    \*   Ensure it correctly broadcasts the outgoing message via \`ws\_manager\`.  
3\.  \*\*\`app/worker/tasks\_whatsapp.py\` \- \`send\_whatsapp\_message\` task:\*\*  
    \*   Implement the call to \`app.services.whatsapp\_service.send\_whatsapp\_text\_message\`.  
    \*   Implement the logic to update the message status in MongoDB based on the service call result (\`sent\`/\`failed\_send\`).  
    \*   Implement the broadcasting of the final status (\`sent\`/\`failed\_send\`) via \`ws\_manager.broadcast\`.  
4\.  \*\*\`app/api/endpoints/whatsapp.py\` \- Chat/Message Retrieval:\*\*  
    \*   Implement the MongoDB queries in \`list\_whatsapp\_chats\_endpoint\` and \`get\_whatsapp\_chat\_messages\_endpoint\` using \`get\_database()\`. Ensure sorting and pagination work. Use the \`WhatsAppChatAPI\` and \`WhatsAppMessageAPI\` models for response validation.  
5\.  \*\*\`app/services/whatsapp\_service.py\`:\*\*  
    \*   \*\*(Placeholder sufficient for now):\*\* The current stub makes an \`httpx\` call. For Phase 1, we can assume this \*would\* work if credentials were correct. We don't need to fully integrate the Meta SDK yet, just ensure the service function is called correctly by the Celery task.

Let's generate the code for these implementations, focusing on \*\*items 1, 2, 3, and 4\*\*.

\---  
\*\*Code Updates for Backend Phase 1 Logic\*\*  
\---

\*\*\`promptos\_backend/app/api/endpoints/whatsapp.py\` (Updated)\*\*

\`\`\`python  
from fastapi import APIRouter, Depends, HTTPException, status, Request, Body, Query, Path, Header  
from pydantic import BaseModel, Field  
from typing import List, Optional, Dict, Any, Annotated  
from loguru import logger  
import hmac  
import hashlib  
import os  
import json  
from datetime import datetime, timezone  
import uuid  
import asyncio \# Import asyncio for gather

\# Core & Utils  
from app.core.config import settings  
from app.core.logging\_config import trace\_id\_var  
from app.core.security import CurrentUser \# JWT for human actions

\# Services & DB  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.worker.celery\_app import celery\_app  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.services import whatsapp\_service \# To potentially call send directly if not using Celery for all

\# Models  
from app.models.whatsapp import (  
    WhatsAppWebhookPayload, SendMessagePayload, SendMessageResponse,  
    ChatModePayload, ChatModeResponse, WhatsAppChatAPI, WhatsAppMessageAPI  
)  
\# Import DB schema model for validation/formatting before broadcasting  
from app.db.schemas import WhatsAppMessageDoc \# Assuming this exists for validation

router \= APIRouter()

\# \--- Constants \---  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Webhook Signature Verification Dependency \---  
async def verify\_meta\_signature(request: Request, x\_hub\_signature\_256: Annotated\[str | None, Header(alias="X-Hub-Signature-256")\] \= None):  
    """Dependency to verify the X-Hub-Signature-256 header from Meta webhooks."""  
    \# (Logic remains the same \- validates signature)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="WebhookAuth")  
    if not settings.META\_APP\_SECRET: log.error("FATAL: META\_APP\_SECRET not configured."); raise HTTPException(status\_code=500, detail="Webhook validation misconfigured")  
    if not x\_hub\_signature\_256: log.warning("Webhook missing signature header."); raise HTTPException(status\_code=400, detail="Missing signature header")  
    if not x\_hub\_signature\_256.startswith("sha256="): log.warning(f"Invalid signature format: {x\_hub\_signature\_256}"); raise HTTPException(status\_code=400, detail="Invalid signature format")  
    expected\_hash \= x\_hub\_signature\_256.split("=")\[1\]  
    body \= await request.body(); hashed \= hmac.new(settings.META\_APP\_SECRET.encode('utf-8'), body, hashlib.sha256).hexdigest()  
    if not hmac.compare\_digest(hashed, expected\_hash): log.error("Webhook signature verification failed\!"); raise HTTPException(status\_code=403, detail="Invalid signature")  
    log.debug("Webhook signature verified successfully.")  
    request.state.raw\_body \= body \# Store raw body if needed elsewhere  
    return True

\# \--- Webhook Processing Logic Helpers \---  
async def process\_incoming\_message(message\_data, value\_data, db: AsyncIOMotorDatabase, log: logger):  
    """Processes a single incoming message: Store, Update Chat, Broadcast WS."""  
    \# (Updated logic for Phase 1\)  
    message\_type \= message\_data.get('type'); sender\_id\_wa \= message\_data.get('from'); message\_id\_wami \= message\_data.get('id')  
    timestamp\_unix \= int(message\_data.get('timestamp', 0)); timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)  
    content \= None; media\_info \= None; is\_unsupported \= False

    \# Extract content / handle types  
    if message\_type \== 'text': content \= message\_data.get('text', {}).get('body')  
    elif message\_type in \['image', 'audio', 'video', 'document', 'sticker'\]:  
        media\_info \= message\_data.get(message\_type, {}); media\_id \= media\_info.get('id'); content \= media\_info.get('caption', f"\[{message\_type.upper()} Media\]")  
        log.info(f"Received media type '{message\_type}' (ID: {media\_id}). Content/URL handling deferred.") \# Log receipt  
    elif message\_type \== 'location':  
         loc \= message\_data.get('location', {}); content \= f"Location: {loc.get('latitude')}, {loc.get('longitude')} ({loc.get('name', 'N/A')})"; media\_info \= loc  
    else: content \= f"\[{message\_type.upper()} Received\]"; log.warning(f"Received unhandled message type: {message\_type}"); is\_unsupported \= True

    contact\_name \= value\_data.contacts\[0\]\['profile'\]\['name'\] if value\_data.contacts else 'Unknown Contact'

    if not sender\_id\_wa or not message\_id\_wami: log.error(f"Webhook msg missing ID/Sender. Skipping."); return

    chat\_id \= sender\_id\_wa \# Use sender WA ID as chat ID for 1-on-1  
    your\_phone\_id \= value\_data.metadata.get('phone\_number\_id')

    log.info(f"Processing incoming {message\_type} WAMI:{message\_id\_wami} from {sender\_id\_wa} ({contact\_name})")

    \# Prepare document for MongoDB  
    message\_doc \= {  
        "\_id": message\_id\_wami, "chat\_id": chat\_id, "sender\_id": sender\_id\_wa, "recipient\_id": your\_phone\_id,  
        "content": content or "", "type": message\_type, "timestamp": timestamp\_dt, "status": "received",  
        "metadata": {"contact\_name": contact\_name, "media\_info": media\_info},  
        "createdAt": datetime.now(timezone.utc), \# Add internal creation time  
        \# Add fields required by WhatsAppMessageAPI for validation if needed directly  
        "processedAt": None, "watcherFlags": None, "responseToId": None  
    }

    try:  
        \# \--- Store Message (Upsert handles duplicates from Meta) \---  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id\_wami},  
            {"$set": message\_doc},  
            upsert=True  
        )  
        log.debug(f"Message {message\_id\_wami} upserted in MongoDB.")

        \# \--- Update Chat \---  
        \# Only increment unread for actual messages needing attention  
        increment\_unread \= 1 if message\_type not in \['reaction', 'status'\] and not is\_unsupported else 0  
        await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
            {"\_id": chat\_id},  
            {  
                "$set": { "contact\_id": sender\_id\_wa, "last\_message\_ts": timestamp\_dt, "contact\_name": contact\_name, "status": "open", "last\_interaction\_at": datetime.now(timezone.utc)}, \# Re-open chat on new message  
                "$inc": {"unread\_count": increment\_unread},  
                "$setOnInsert": { "\_id": chat\_id, "mode": "human", "created\_at": datetime.now(timezone.utc)} \# Default mode  
            },  
            upsert=True  
        )  
        log.debug(f"Chat {chat\_id} upserted in MongoDB.")

        \# \--- Broadcast via WebSocket \---  
        try:  
             \# Validate/format message before broadcasting  
             api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc)  
             await ws\_manager.broadcast({  
                 "type": "new\_whatsapp\_message",  
                 "payload": api\_message.model\_dump(by\_alias=True, exclude\_none=True) \# Use alias \_id-\>id, exclude nulls  
             })  
             log.debug(f"WS broadcast sent for message {message\_id\_wami}.")  
        except Exception as ws\_err:  
             log.error(f"Failed to validate/broadcast message {message\_id\_wami} via WS: {ws\_err}")

        \# \--- Agent Check REMOVED for Phase 1 \---  
        log.debug("Agent processing skipped in Phase 1.")

    except Exception as e:  
        \# Log errors but don't raise HTTPException here to ensure Meta gets 200 OK  
        log.exception(f"Error storing/processing incoming message {message\_id\_wami}: {e}")

async def process\_status\_update(status\_update, db, log):  
    """Processes a message status update from the webhook."""  
    \# (Updated logic for Phase 1\)  
    message\_id\_wami \= status\_update.get('id'); status\_val \= status\_update.get('status');  
    timestamp\_unix \= int(status\_update.get('timestamp', 0)); timestamp\_dt \= datetime.fromtimestamp(timestamp\_unix, tz=timezone.utc) if timestamp\_unix else datetime.now(timezone.utc)  
    chat\_id \= status\_update.get('recipient\_id') \# User whose message status updated

    if not message\_id\_wami or not status\_val or not chat\_id: log.warning(f"Incomplete status update: {status\_update}"); return

    log.info(f"Processing status update for WAMI:{message\_id\_wami}: '{status\_val}' for Chat:{chat\_id}")  
    try:  
        update\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id\_wami}, \# Match by WAMI  
            {"$set": {"status": status\_val, "status\_timestamp": timestamp\_dt}}  
        )  
        if update\_result.matched\_count \> 0:  
            log.debug(f"Msg {message\_id\_wami} status updated to '{status\_val}'.")  
            \# Broadcast status update via WebSocket  
            await ws\_manager.broadcast({  
                "type": "whatsapp\_message\_status",  
                "payload": {  
                    "id": message\_id\_wami, \# WAMI  
                    "chat\_id": chat\_id,  
                    "status": status\_val,  
                    "timestamp": timestamp\_dt.isoformat() \# Send timestamp of the update  
                }  
            })  
        else:  
            log.warning(f"Status update for unknown message ID: {message\_id\_wami}")

        \# Log failures clearly  
        if status\_val \== 'failed':  
            error\_info \= status\_update.get('errors', \[{}\])\[0\]; code \= error\_info.get('code'); title \= error\_info.get('title')  
            log.error(f"Message {message\_id\_wami} failed to send. Code: {code}, Title: {title}")  
            \# TODO: Implement retry or notification logic for persistent failures

    except Exception as e: log.exception(f"Error processing status update for {message\_id\_wami}: {e}")

\# \--- API Endpoints \---

@router.get("/webhook", summary="Verify Meta webhook subscription", tags=\["WhatsApp Webhook"\])  
async def verify\_whatsapp\_webhook(  
    \# (Same verification logic as before)  
    hub\_mode: str \= Query(..., alias="hub.mode"), hub\_challenge: str \= Query(..., alias="hub.challenge"), hub\_verify\_token: str \= Query(..., alias="hub.verify\_token"),  
):  
    log \= logger.bind(webhook="whatsapp\_verify"); log.info(f"Verification request: mode={hub\_mode}, token={hub\_verify\_token}")  
    if hub\_mode \== "subscribe" and hub\_verify\_token \== settings.META\_VERIFY\_TOKEN: log.success("Verification successful."); return int(hub\_challenge)  
    else: log.error("Verification failed."); raise HTTPException(status\_code=403, detail="Webhook verification failed")

@router.post("/webhook", status\_code=status.HTTP\_200\_OK, summary="Receive WhatsApp messages/updates", tags=\["WhatsApp Webhook"\])  
async def handle\_whatsapp\_webhook\_endpoint(  
    payload: WhatsAppWebhookPayload,  
    signature\_verified: Annotated\[bool, Depends(verify\_meta\_signature)\] \# Dependency verifies signature  
):  
    """Handles incoming webhooks from Meta: Processes messages and status updates."""  
    \# (Same logic as before: iterate entries/changes, call helpers)  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4()); log \= logger.bind(trace\_id=trace\_id, webhook="whatsapp\_event"); log.info(f"Webhook received: Object='{payload.object}' Entries: {len(payload.entry)}")  
    if not signature\_verified: raise HTTPException(status\_code=500, detail="Internal error during signature verification")  
    db \= get\_database()  
    if payload.object \== "whatsapp\_business\_account":  
        tasks\_to\_run \= \[\]  
        for entry in payload.entry:  
            for change in entry.changes:  
                if change.field \== "messages":  
                    value \= change.value  
                    if value.messages:  
                        for message\_data in value.messages: tasks\_to\_run.append(process\_incoming\_message(message\_data, value, db, log)) \# Removed business\_account\_id pass  
                    if value.statuses:  
                         for status\_update in value.statuses: tasks\_to\_run.append(process\_status\_update(status\_update, db, log))  
                else: log.info(f"Ignoring change field: {change.field}")  
        if tasks\_to\_run: await asyncio.gather(\*tasks\_to\_run) \# Process all concurrently  
    else: log.warning(f"Ignoring webhook for object type: {payload.object}")  
    return {"status": "received"} \# MUST return 200 OK quickly

@router.post("/send", response\_model=SendMessageResponse, status\_code=status.HTTP\_202\_ACCEPTED, tags=\["WhatsApp"\], summary="Send WA msg (Human)")  
async def send\_whatsapp\_message\_endpoint(  
    payload: SendMessagePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    """Endpoint for human users (via FusionApp) to send WhatsApp messages."""  
    \# (Updated logic for Phase 1\)  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4()); log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/send", recipient=payload.recipient\_wa\_id)  
    log.info(f"Request to send {payload.type} message.")

    if payload.type \!= "text": raise HTTPException(status\_code=400, detail="Only text messages supported via this endpoint currently.")  
    if not settings.META\_ACCESS\_TOKEN or not settings.META\_PHONE\_NUMBER\_ID: raise HTTPException(status\_code=503, detail="WhatsApp sending service not configured.")

    \# Generate internal ID before WAMI exists  
    internal\_message\_id \= f"out\_{current\_user.username}\_{uuid.uuid4().hex\[:10\]}"  
    \# Construct chat\_id consistently (assuming it's the recipient's WA ID for 1-on-1)  
    chat\_id \= payload.recipient\_wa\_id \# The user we are sending \*to\* defines the chat

    try:  
        db \= get\_database()  
        \# Store the outgoing message initiated by the employee  
        message\_doc \= {  
            "\_id": internal\_message\_id, \# Use internal ID until WAMI potentially updates it (or store WAMI separately)  
            "chat\_id": chat\_id,  
            "sender\_id": f"employee:{current\_user.username}", \# Mark sender  
            "recipient\_id": payload.recipient\_wa\_id,  
            "content": payload.content,  
            "type": payload.type,  
            "timestamp": datetime.now(timezone.utc), \# Time sent \*from\* FusionApp/Backend  
            "status": "pending\_queue", \# Initial status  
            "createdAt": datetime.now(timezone.utc)  
        }  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(message\_doc)  
        log.debug(f"Outgoing message {internal\_message\_id} stored in DB.")

        \# Enqueue Celery task to send the message via Meta API  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message", \# Correct task name  
            args=\[payload.recipient\_wa\_id, payload.content, internal\_message\_id\], \# Pass internal ID  
            kwargs={"trace\_id": trace\_id}  
            \# queue='whatsapp\_sending' \# Optional: route to specific queue  
        )  
        log.info(f"Task enqueued to send message {internal\_message\_id}.")

        \# Broadcast this \*outgoing\* message via WS immediately for UI update  
        try:  
            api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc)  
            await ws\_manager.broadcast({  
                "type": "new\_whatsapp\_message",  
                "payload": api\_message.model\_dump(by\_alias=True, exclude\_none=True)  
            })  
        except Exception as ws\_err: log.error(f"Failed to broadcast outgoing message {internal\_message\_id} via WS: {ws\_err}")

        return SendMessageResponse(status="queued", internal\_message\_id=internal\_message\_id) \# Return internal ID

    except Exception as e:  
        log.exception("Error processing send message request."); raise HTTPException(status\_code=500, detail="Failed to queue message for sending.")

@router.get("/chats", response\_model=List\[WhatsAppChatAPI\], tags=\["WhatsApp"\], summary="Get recent WA chats")  
async def list\_whatsapp\_chats\_endpoint(  
    current\_user: CurrentUser,  
    limit: int \= Query(50, gt=0, le=200), skip: int \= Query(0, ge=0)  
):  
    """Retrieves a list of recent WhatsApp chats, ordered by last interaction."""  
    \# (Implemented logic using MongoDB)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats GET"); log.info(f"Fetching WA chat list (limit={limit}, skip={skip}).")  
    try:  
        db \= get\_database()  
        \# Sort by last\_interaction\_at for most recently active chats  
        chats\_cursor \= db\[WHATSAPP\_CHATS\_COLLECTION\].find(  
            {}, \# Add user/tenant filters here if necessary  
            {"\_id": 1, "contact\_id": 1, "contact\_name": 1, "mode": 1, "status": 1, "last\_message\_ts": 1, "unread\_count": 1, "last\_interaction\_at": 1}  
        ).sort("last\_interaction\_at", \-1).skip(skip).limit(limit)

        chats \= await chats\_cursor.to\_list(length=limit)  
        log.success(f"Retrieved {len(chats)} chats.")  
        \# Validate using Pydantic model list comprehension  
        return \[WhatsAppChatAPI.model\_validate(chat) for chat in chats\]  
    except Exception as e: log.exception("Error fetching WA chats."); raise HTTPException(status\_code=500, detail="Failed to retrieve chat list.")

@router.get("/chats/{chat\_id}/messages", response\_model=List\[WhatsAppMessageAPI\], tags=\["WhatsApp"\], summary="Get message history")  
async def get\_whatsapp\_chat\_messages\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID (User's WA ID, no prefix)"),  
    current\_user: CurrentUser,  
    limit: int \= Query(50, gt=0, le=200),  
    before\_ts\_iso: Optional\[str\] \= Query(None, description="Fetch messages strictly before this ISO timestamp (exclusive)")  
):  
    """Retrieves message history for a specific WhatsApp chat, newest first."""  
    \# (Implemented logic using MongoDB)  
    mongo\_chat\_id \= chat\_id \# Use the path param directly as the chat ID in Mongo  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/messages GET", chat\_id=mongo\_chat\_id)  
    log.info(f"Fetching messages (limit={limit}, before={before\_ts\_iso}).")

    \# TODO: Authorization check: Can current\_user access chat\_id?

    try:  
        db \= get\_database()  
        query\_filter \= {"chat\_id": mongo\_chat\_id}  
        if before\_ts\_iso:  
             try:  
                 \# Parse ISO string and ensure it's timezone-aware (UTC)  
                 before\_ts \= datetime.fromisoformat(before\_ts\_iso.replace('Z', '+00:00'))  
                 if before\_ts.tzinfo is None: before\_ts \= before\_ts.replace(tzinfo=timezone.utc)  
                 query\_filter\["timestamp"\] \= {"$lt": before\_ts}  
                 log.debug(f"Filtering messages before timestamp: {before\_ts.isoformat()}")  
             except ValueError: raise HTTPException(status\_code=400, detail="Invalid timestamp format. Use ISO 8601 (YYYY-MM-DDTHH:MM:SSZ or with offset).")

        \# Fetch messages, sorted by timestamp descending (newest first)  
        messages\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
            query\_filter  
        ).sort("timestamp", \-1).limit(limit)

        messages \= await messages\_cursor.to\_list(length=limit)  
        log.success(f"Retrieved {len(messages)} messages for chat.")  
        \# Validate data before returning  
        return \[WhatsAppMessageAPI.model\_validate(msg) for msg in messages\]  
    except Exception as e: log.exception(f"Error fetching messages for chat {mongo\_chat\_id}."); raise HTTPException(status\_code=500, detail="Failed to retrieve messages")

\# \--- Phase 2 Endpoint Stubs (Mode Change) \---  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, tags=\["WhatsApp"\], summary="Set human/agent mode (Phase 2)")  
async def set\_chat\_mode\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID to modify", pattern=r"^\\d+$"), \# Assuming numeric chat ID for WA user  
    payload: ChatModePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    """Sets the processing mode (human or agent) for a specific WhatsApp chat."""  
    \# (Stubbed logic \- Phase 2 implementation needed)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/mode POST", chat\_id=chat\_id)  
    log.info(f"Request received to set chat mode to '{payload.mode}' (IMPLEMENTATION PENDING PHASE 2).")  
    \# \--- TODO: Phase 2 Implementation \---  
    db \= get\_database()  
    update\_result \= await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
        {"\_id": chat\_id},  
        {"$set": {"mode": payload.mode, "last\_mode\_change\_by": current\_user.username, "last\_mode\_change\_at": datetime.now(timezone.utc)}}  
    )  
    if update\_result.matched\_count \== 0: raise HTTPException(status\_code=404, detail="Chat not found")  
    status\_msg \= "updated" if update\_result.modified\_count \> 0 else "no\_change"  
    log.info(f"Chat mode update status: {status\_msg}")  
    await ws\_manager.broadcast({"type": "whatsapp\_chat\_mode\_update", "payload": {"chat\_id": chat\_id, "mode": payload.mode}})  
    \# \---  
    return ChatModeResponse(chat\_id=chat\_id, new\_mode=payload.mode, status=status\_msg)

\# \--- Need asyncio for gather \---  
import asyncio  
\`\`\`

\---  
\*\*\`promptos\_backend/app/worker/tasks\_whatsapp.py\` (Updated)\*\*

\`\`\`python  
from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
from typing import List, Optional, Dict, Any

\# Import necessary services and DB client/models  
from app.services import ai\_service, whatsapp\_service \# Use the service layer  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.models.whatsapp import WhatsAppMessageAPI \# For broadcasting formatted msg

\# Define collection names consistently  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Placeholder for Vox Fallback \---  
async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):  
     \# (Same stub as before)  
     log \= logger.bind(trace\_id=trace\_id, service="VoxFallback")  
     log.warning(f"\[FALLBACK TRIGGERED\] Reason: '{reason}' for User: '{user\_id}', MsgID: {message\_id}. (MOCK)")  
     await asyncio.sleep(0.1)

\# \--- Task for Agent Processing (Phase 2 \- Stubbed Logic) \---  
@celery\_app.task(bind=True, name="whatsapp.process\_agent\_message", max\_retries=2, default\_retry\_delay=45)  
def process\_agent\_whatsapp\_message(self, chat\_id: str, message\_id: str, trace\_id: str | None \= None):  
    """Celery task placeholder for processing WA message in agent mode."""  
    \# (Same stub logic as before \- will be implemented in Phase 2\)  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, chat\_id=chat\_id, incoming\_msg\_id=message\_id)  
    log.info("Received agent processing task (LOGIC PENDING PHASE 2).")  
    \# \--- TODO: Phase 2 Implementation \---  
    log.warning("Agent processing logic not yet implemented.")  
    \# \---  
    trace\_id\_var.reset(token)  
    return {"status": "skipped\_phase1", "response\_message\_id": None}

\# \--- Task for Sending Message via Meta API \---  
@celery\_app.task(bind=True, name="whatsapp.send\_message", max\_retries=4, default\_retry\_delay=45,  
                 acks\_late=True, reject\_on\_worker\_lost=True) \# Make task reliable  
def send\_whatsapp\_message(self, recipient\_wa\_id: str, message\_text: str, internal\_message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task to send a WhatsApp message via the Meta API using whatsapp\_service.  
    Updates the message status in MongoDB based on the API result.  
    """  
    \# (Updated logic for Phase 1\)  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, recipient=recipient\_wa\_id, internal\_msg\_id=internal\_message\_id)  
    log.info(f"Executing task to send WhatsApp message...")  
    db: AsyncIOMotorDatabase \= get\_database()  
    new\_status \= "failed\_send"; wami: Optional\[str\] \= None

    try:  
        \# Run the async send function from whatsapp\_service within the sync Celery task  
        success, wami \= asyncio.run(  
            whatsapp\_service.send\_whatsapp\_text\_message(recipient\_wa\_id, message\_text)  
        )  
        new\_status \= "sent" if success else "failed\_send"  
        log.info(f"WhatsApp API send result: Success={success}, WAMI={wami}")

        \# \--- Update status in MongoDB \---  
        update\_data \= {"status": new\_status, "status\_timestamp": datetime.now(timezone.utc)}  
        if success and wami: update\_data\["official\_wami"\] \= wami \# Store official WAMI if available

        update\_result \= asyncio.run(  
             db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": internal\_message\_id}, {"$set": update\_data})  
        )  
        if update\_result.matched\_count \> 0:  
             log.info(f"Updated message {internal\_message\_id} status to '{new\_status}' in DB.")  
             \# \--- Broadcast status update via WebSocket \---  
             async def broadcast\_status():  
                  \# Include chat\_id which is the recipient\_wa\_id for outgoing user messages  
                  chat\_id\_for\_ws \= recipient\_wa\_id  
                  await ws\_manager.broadcast({  
                      "type": "whatsapp\_message\_status",  
                      "payload": {  
                          "id": internal\_message\_id, \# UI might track outgoing msgs by internal ID  
                          "chat\_id": chat\_id\_for\_ws,  
                          "status": new\_status,  
                          "wami": wami, \# Include official WAMI  
                          "timestamp": datetime.now(timezone.utc).isoformat()  
                      }  
                  })  
             asyncio.run(broadcast\_status()); log.debug("Status update broadcasted.")  
        else: log.warning(f"Could not find message {internal\_message\_id} in DB to update status.")

        if not success: raise RuntimeError(f"Meta API failed to send message (internal ID: {internal\_message\_id})")  
        return {"status": "success", "wami": wami}

    except Exception as e:  
        log.exception("Error executing send WhatsApp message task.")  
        \# Update status to failed if possible  
        try: asyncio.run(db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": internal\_message\_id, "status": {"$ne": "failed\_send"}}, {"$set": {"status": "failed\_send", "status\_timestamp": datetime.now(timezone.utc)}}))  
        except Exception as db\_upd\_err: log.error(f"Failed to update message {internal\_message\_id} to 'failed\_send': {db\_upd\_err}")  
        \# Let Celery handle retries  
        try: retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries)); log.warning(f"Retrying task in {retry\_countdown}s (Attempt {self.request.retries \+ 1}/{self.max\_retries})."); self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError: log.error("Max retries exceeded for send WA msg."); return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}  
        except Exception as retry\_err: log.exception(f"Failed to initiate retry: {retry\_err}"); raise e  
    finally: trace\_id\_var.reset(token)

\`\`\`

\---  
\*\*\`promptos\_backend/app/services/whatsapp\_service.py\` (Minor Refinement)\*\*

\`\`\`python  
from app.core.config import settings  
from loguru import logger  
import httpx  
from typing import Optional, Tuple  
from app.core.logging\_config import trace\_id\_var  
import json \# For logging potentially non-JSON errors

\# \--- Constants \---  
META\_GRAPH\_API\_VERSION \= "v19.0" \# Keep version explicit  
META\_GRAPH\_API\_URL \= f"https://graph.facebook.com/{META\_GRAPH\_API\_VERSION}"

async def send\_whatsapp\_text\_message(recipient\_wa\_id: str, message\_text: str) \-\> Tuple\[bool, Optional\[str\]\]:  
    """Sends a text message using the Meta Graph API."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="WhatsAppService")

    if not all(\[settings.META\_ACCESS\_TOKEN, settings.META\_PHONE\_NUMBER\_ID\]):  
        log.error("WhatsApp API credentials (Token, Phone Number ID) missing."); return False, None  
    if not recipient\_wa\_id or not message\_text:  
         log.error("Missing recipient WA ID or message text.")  
         return False, None

    \# Construct URL and Headers  
    api\_url \= f"{META\_GRAPH\_API\_URL}/{settings.META\_PHONE\_NUMBER\_ID}/messages"  
    headers \= {"Authorization": f"Bearer {settings.META\_ACCESS\_TOKEN}", "Content-Type": "application/json"}  
    \# Construct Payload  
    payload \= { "messaging\_product": "whatsapp", "to": recipient\_wa\_id, "type": "text", "text": {"preview\_url": False, "body": message\_text} }

    log.info(f"Sending WhatsApp message to {recipient\_wa\_id} via Meta API...")  
    log.debug(f"URL: {api\_url}, Payload: {payload}") \# Be mindful of PII in content

    try:  
        async with httpx.AsyncClient(timeout=20.0) as client: \# Slightly longer timeout  
            response \= await client.post(api\_url, headers=headers, json=payload)

        \# Process Response  
        log.debug(f"Meta API Response Status: {response.status\_code}")  
        try:  
            response\_data \= response.json()  
            log.debug(f"Meta API Response Body: {response\_data}")  
        except json.JSONDecodeError:  
            log.error(f"Meta API returned non-JSON response (Status: {response.status\_code}): {response.text\[:500\]}")  
            response\_data \= {"error": {"message": "Non-JSON response from API"}}

        \# Check for success (2xx status codes)  
        if 200 \<= response.status\_code \< 300:  
            wami \= response\_data.get("messages", \[{}\])\[0\].get("id")  
            if wami: log.success(f"WA message API call successful for {recipient\_wa\_id}. WAMI: {wami}"); return True, wami  
            else: log.warning(f"WA message API call successful for {recipient\_wa\_id}, but WAMI not found in response."); return True, None  
        else:  
            \# Handle API errors reported by Meta  
            error\_info \= response\_data.get("error", {}); error\_message \= error\_info.get("message", f"Unknown API error (Status: {response.status\_code})")  
            error\_type \= error\_info.get("type", "API Error"); error\_code \= error\_info.get("code", response.status\_code)  
            fbtrace\_id \= error\_info.get("fbtrace\_id", "N/A") \# Useful for Meta support  
            log.error(f"Failed send WA to {recipient\_wa\_id}. Code: {error\_code}, Type: {error\_type}, Message: {error\_message}, FBTrace: {fbtrace\_id}")  
            return False, None

    except httpx.TimeoutException:  
        log.error(f"Timeout error sending WhatsApp message to {recipient\_wa\_id}.")  
        return False, None  
    except httpx.RequestError as e:  
        log.error(f"HTTP request error sending WhatsApp message to {recipient\_wa\_id}: {e}", exc\_info=True)  
        return False, None  
    except Exception as e:  
        log.exception(f"Unexpected error sending WhatsApp message to {recipient\_wa\_id}: {e}")  
        return False, None

\# \--- TODO: Add functions for other WA actions (download media, mark read) \---  
\`\`\`

\---  
\*\*\`promptos\_backend/app/api/v1.py\` (Updated)\*\*

\`\`\`python  
from fastapi import APIRouter, Depends  
\# from app.core.security import CurrentUser \# If securing all v1 routes

\# Import endpoint routers  
from app.api.endpoints import auth, command, status, whatsapp, websocket \# Ensure all are imported

\# Optional dependency to secure all v1 routes  
\# async def verify\_v1\_access(user: CurrentUser): return user

router \= APIRouter(  
    \# dependencies=\[Depends(verify\_v1\_access)\] \# Uncomment if needed  
)

\# Include all endpoint routers  
router.include\_router(auth.router, prefix="/auth", tags=\["Authentication"\])  
router.include\_router(command.router, prefix="/command", tags=\["Agent Commands"\])  
router.include\_router(status.router, prefix="/status", tags=\["Status"\])  
router.include\_router(whatsapp.router, prefix="/whatsapp", tags=\["WhatsApp Gateway"\])  
\# Include WebSocket router (path defined within its file)  
router.include\_router(websocket.router, prefix="/ws", tags=\["WebSocket"\])

\# Root of v1 API  
@router.get("/", tags=\["API Root"\], summary="Get V1 API Root")  
async def read\_api\_root():  
    """Provides a simple welcome message for the V1 API."""  
    return {"message": "Welcome to the PromptOS API v1"}

\`\`\`

\---  
\*\*\`promptos\_backend/app/main.py\` (Updated)\*\*

\`\`\`python  
from fastapi import FastAPI, Request  
from contextlib import asynccontextmanager  
from loguru import logger  
from fastapi.middleware.cors import CORSMiddleware  
import sentry\_sdk  
from sentry\_sdk.integrations.fastapi import FastApiIntegration  
from sentry\_sdk.integrations.celery import CeleryIntegration  
from sentry\_sdk.integrations.redis import RedisIntegration  
from sentry\_sdk.integrations.logging import LoggingIntegration, ignore\_logger  
import logging

\# Core imports  
from app.core.config import settings  
from app.core.logging\_config import setup\_logging, add\_trace\_id\_middleware  
from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection  
from app.api.v1 import router as api\_v1\_router  
\# Arq pool is no longer used/needed as we switched back to Celery  
\# from app.api.endpoints.message import initialize\_arq\_pool \# REMOVE

\# \--- Initialize Logging \---  
setup\_logging()

\# \--- Initialize Sentry (Optional) \---  
if settings.SENTRY\_DSN:  
    try:  
        ignore\_logger("uvicorn.access")  
        sentry\_logging \= LoggingIntegration(level=logging.INFO, event\_level=logging.ERROR)  
        sentry\_sdk.init(  
            dsn=settings.SENTRY\_DSN,  
            integrations=\[ FastApiIntegration(transaction\_style="url"), CeleryIntegration(monitor\_beat\_tasks=True), RedisIntegration(), sentry\_logging, \],  
            traces\_sample\_rate=1.0, profiles\_sample\_rate=1.0, send\_default\_pii=False, attach\_stacktrace=True,  
            \# environment="production" \# Set based on deployment  
        )  
        logger.info("Sentry SDK initialized successfully.")  
    except Exception as e: logger.error(f"Failed to initialize Sentry SDK: {e}", exc\_info=True)

\# \--- Lifespan Context Manager \---  
@asynccontextmanager  
async def lifespan(app: FastAPI):  
    """Handles application startup (DB connection) and shutdown."""  
    logger.info(f"Starting up {settings.PROJECT\_NAME}...")  
    await connect\_to\_mongo() \# Connect DB on startup  
    \# No Arq pool init needed here  
    yield \# Application runs  
    logger.info(f"Shutting down {settings.PROJECT\_NAME}...")  
    await close\_mongo\_connection() \# Disconnect DB on shutdown  
    logger.info("Shutdown sequence finished.")

\# \--- Create FastAPI App Instance \---  
app \= FastAPI(  
    title=settings.PROJECT\_NAME,  
    description="Backend for PromptOS agent and WhatsApp communication gateway.",  
    version="1.1.0",  
    lifespan=lifespan,  
    docs\_url=f"{settings.API\_V1\_STR}/docs",  
    redoc\_url=f"{settings.API\_V1\_STR}/redoc",  
    openapi\_url=f"{settings.API\_V1\_STR}/openapi.json"  
)

\# \--- Add Middlewares (Order Matters) \---  
\# 1\. Trace ID Middleware  
app.middleware("http")(add\_trace\_id\_middleware)  
\# 2\. Sentry (auto-added by integration)  
\# 3\. CORS (allow frontend)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# CHANGE IN PRODUCTION  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# \--- Include API Routers \---  
app.include\_router(api\_v1\_router, prefix=settings.API\_V1\_STR)

\# \--- Root Endpoint \---  
@app.get("/", tags=\["Root"\], summary="Root health check")  
async def read\_root():  
    logger.info("Root endpoint '/' accessed.")  
    return {"message": f"Welcome to {settings.PROJECT\_NAME} API"}

\# \--- Run with Uvicorn (for local debugging) \---  
if \_\_name\_\_ \== "\_\_main\_\_":  
    import uvicorn  
    logger.warning("Running application directly using 'python app/main.py'. Use 'uvicorn app.main:app \--reload' for development.")  
    uvicorn.run( "app.main:app", host="0.0.0.0", port=8000, log\_level=settings.LOG\_LEVEL.lower(), reload=False )

\`\`\`

\---

This concludes the backend code updates for Phase 1\. The next logical step would be to implement the corresponding \*\*Phase 1 tasks for the \`fusion-app\` frontend\*\*: setting up authentication, WebSocket connection, API calls to these new endpoints, and updating the \`WhatsAppView\` UI.

