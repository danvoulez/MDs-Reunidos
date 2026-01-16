\*\*ESTRUTURA FINAL E CONTEÚDO DOS ARQUIVOS:\*\*

\`\`\`  
AgentOS\_Fusion/  
├── .github/  
│   └── workflows/  
│       └── ci.yml  
├── agentos-pessoas/  
│   ├── db/  
│   │   └── mongo\_client.py  
│   ├── logs/  
│   │   └── logger.py  
│   ├── routes/  
│   │   ├── \_\_init\_\_.py \# Added  
│   │   ├── integrations.py  
│   │   ├── profiles.py  
│   │   └── roles.py  
│   ├── schemas/  
│   │   ├── \_\_init\_\_.py \# Added  
│   │   ├── base.py  
│   │   ├── profile.py  
│   │   └── role.py  
│   ├── services/  
│   │   ├── \_\_init\_\_.py \# Added  
│   │   ├── profile\_service.py  
│   │   └── role\_service.py  
│   ├── utils/  
│   │   ├── \_\_init\_\_.py \# Added  
│   │   └── auth.py  
│   ├── main.py  
│   └── requirements.txt  
├── fusion\_app/  
│   ├── Dockerfile.frontend  
│   ├── nginx.conf  
│   ├── package.json      \# (Versão Vue.js conforme último envio)  
│   ├── vite.config.ts    \# (Versão Vue.js conforme último envio)  
│   └── .dockerignore  
├── promptos\_backend/  
│   ├── app/  
│   │   ├── api/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── v1/  
│   │   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   │   ├── endpoints/  
│   │   │   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   │   │   ├── auth.py  
│   │   │   │   │   ├── files.py  
│   │   │   │   │   └── websocket\_endpoints.py \# (Placeholder \- add your logic)  
│   │   │   │   └── api.py  
│   │   ├── core/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── config.py  
│   │   │   ├── csrf\_utils.py  
│   │   │   ├── exceptions.py  
│   │   │   ├── logging\_config.py  
│   │   │   ├── redis\_client.py  
│   │   │   └── security.py  
│   │   ├── db/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── mongo\_client.py  
│   │   │   └── schemas.py  
│   │   ├── models/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── api\_common.py  
│   │   │   └── file\_models.py  
│   │   ├── services/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── embedding\_service.py  
│   │   │   ├── file\_service.py  
│   │   │   ├── mcp\_service.py \# (Com refatoração decorator)  
│   │   │   ├── memory\_resolver.py \# (Esboço)  
│   │   │   └── user\_service.py \# (Implementação real)  
│   │   ├── tools/  
│   │   │   └── \_\_init\_\_.py \# Added  
│   │   │   \# Add specific tool implementations here if using decorator pattern  
│   │   ├── websocket/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── connection\_manager.py  
│   │   │   └── listeners.py \# (Placeholder \- add your logic)  
│   │   ├── worker/  
│   │   │   ├── \_\_init\_\_.py \# Added  
│   │   │   ├── celery\_app.py  
│   │   │   └── tasks.py \# (Placeholder \- add your Celery tasks)  
│   │   ├── \_\_init\_\_.py \# Added  
│   │   └── main.py  
│   ├── Dockerfile  
│   ├── gunicorn\_conf.py  
│   ├── pyproject.toml  
│   ├── requirements.txt  
│   └── .env.example  
├── README.md  
├── README\_RAILWAY.md  
└── AgentOS for Dummies (and DevOps).md \# (Manter o seu conteúdo original aqui)  
\`\`\`  
\*(Adicionei arquivos \`\_\_init\_\_.py\` vazios onde necessário para que os diretórios sejam reconhecidos como pacotes Python)\*

\--- START OF FILE AgentOS\_Fusion/.github/workflows/ci.yml \---  
\`\`\`yaml  
\# .github/workflows/ci.yml  
name: AgentOS Backend CI

on:  
  push:  
    branches: \[ main \]  
    paths:  
      \- 'promptos\_backend/\*\*'  
      \- 'agentos-pessoas/\*\*' \# Also trigger if pessoas service changes  
      \- '.github/workflows/ci.yml'  
  pull\_request:  
    branches: \[ main \]  
    paths:  
      \- 'promptos\_backend/\*\*'  
      \- 'agentos-pessoas/\*\*'  
      \- '.github/workflows/ci.yml'

jobs:  
  lint-test-backend:  
    name: Lint & Test Backend  
    runs-on: ubuntu-latest  
    defaults:  
      run:  
        working-directory: ./promptos\_backend

    steps:  
    \- uses: actions/checkout@v4

    \- name: Set up Python 3.11  
      uses: actions/setup-python@v5  
      with:  
        python-version: '3.11'

    \- name: Install Dependencies  
      run: |  
        python \-m pip install \--upgrade pip  
        pip install ruff mypy pytest pytest-cov pytest-asyncio python-multipart  
        pip install \-r requirements.txt

    \- name: Lint with Ruff  
      run: ruff check . \--output-format=github

    \- name: Format Check with Ruff  
      run: ruff format . \--check

    \- name: Type Check with Mypy  
      run: mypy .

    \- name: Run Tests with Pytest and Coverage  
      \# Pass secrets or dummy env vars needed for tests  
      \# env:  
      \#   SECRET\_KEY: dummy-secret-for-ci  
      \#   MONGODB\_URI: mongodb://localhost:27017 \# Example for local test DB  
      \#   REDIS\_URL: redis://localhost:6379  
      \#   OPENAI\_API\_KEY: dummy-key  
      run: pytest

  lint-test-pessoas:  
    name: Lint & Test Pessoas Service  
    runs-on: ubuntu-latest  
    defaults:  
      run:  
        working-directory: ./agentos-pessoas

    steps:  
    \- uses: actions/checkout@v4

    \- name: Set up Python 3.11  
      uses: actions/setup-python@v5  
      with:  
        python-version: '3.11'

    \- name: Install Dependencies  
      run: |  
        python \-m pip install \--upgrade pip  
        pip install ruff mypy pytest pytest-cov pytest-asyncio  
        pip install \-r requirements.txt

    \- name: Lint with Ruff  
      \# Consider adding a pyproject.toml for ruff/mypy/pytest in agentos-pessoas too  
      run: ruff check . \--output-format=github

    \- name: Format Check with Ruff  
      run: ruff format . \--check

    \- name: Type Check with Mypy  
      run: mypy .

    \- name: Run Tests with Pytest and Coverage  
      \# env:  
      \#   JWT\_SECRET: dummy-secret-for-ci  
      \#   MONGODB\_URI: mongodb://localhost:27017  
      run: pytest  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/.github/workflows/ci.yml \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/db/mongo\_client.py \---  
\`\`\`python  
\# agentos-pessoas/db/mongo\_client.py  
from motor.motor\_asyncio import AsyncIOMotorClient, AsyncIOMotorDatabase  
from schemas.base import settings \# Use the corrected settings  
from loguru import logger

\_mongo\_client: AsyncIOMotorClient | None \= None  
\_mongo\_db: AsyncIOMotorDatabase | None \= None

async def connect\_to\_mongo():  
    global \_mongo\_client, \_mongo\_db  
    if \_mongo\_client and \_mongo\_db:  
        logger.debug("MongoDB connection already established.")  
        return  
    try:  
        mongo\_uri \= settings.MONGODB\_URI  
        db\_name \= settings.MONGO\_DB\_NAME \# Now derived in Settings model

        if not db\_name:  
             logger.critical("FATAL: MONGO\_DB\_NAME could not be determined.")  
             raise RuntimeError("MONGO\_DB\_NAME must be set or derivable from MONGODB\_URI.")

        logger.info(f"Connecting to MongoDB: {mongo\_uri.split('@')\[-1\].split('/')\[0\] if '@' in mongo\_uri else mongo\_uri.split('//')\[-1\].split('/')\[0\]} / DB: {db\_name}") \# Hide creds

        \_mongo\_client \= AsyncIOMotorClient(  
            mongo\_uri,  
            \# serverSelectionTimeoutMS=5000 \# Optional timeout  
        )  
        \_mongo\_db \= \_mongo\_client\[db\_name\]  
        \# Validate connection  
        await \_mongo\_client.admin.command('ping')  
        logger.success(f"Connected to MongoDB database '{db\_name}' successfully.")  
    except Exception as e:  
        logger.critical(f"FATAL: Failed to connect to MongoDB: {e}")  
        \_mongo\_client \= None  
        \_mongo\_db \= None  
        raise RuntimeError(f"Failed to connect to MongoDB: {e}") from e

async def close\_mongo\_connection():  
    global \_mongo\_client, \_mongo\_db  
    if \_mongo\_client:  
        logger.info("Closing MongoDB connection...")  
        try:  
            \_mongo\_client.close()  
            logger.info("MongoDB connection closed.")  
        except Exception as e:  
             logger.error(f"Error closing MongoDB connection: {e}")  
        finally:  
            \_mongo\_client \= None  
            \_mongo\_db \= None

def get\_database() \-\> AsyncIOMotorDatabase:  
    if \_mongo\_db is None:  
        logger.error("Database instance is not available. Ensure connect\_to\_mongo() was called.")  
        raise RuntimeError("Database not connected")  
    return \_mongo\_db  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/db/mongo\_client.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/logs/logger.py \---  
\`\`\`python  
\# agentos-pessoas/logs/logger.py  
import sys  
import logging  
from loguru import logger  
import uuid  
import contextvars

\# Import settings to get log level dynamically  
try:  
    from schemas.base import settings  
    LOG\_LEVEL \= settings.LOG\_LEVEL  
except ImportError:  
    LOG\_LEVEL \= "INFO" \# Fallback if settings cannot be imported early

\# Context variable for trace ID  
trace\_id\_var: contextvars.ContextVar\[str | None\] \= contextvars.ContextVar("trace\_id", default=None)

class InterceptHandler(logging.Handler):  
    """Intercept standard logging messages toward Loguru sinks."""  
    def emit(self, record: logging.LogRecord):  
        try:  
            level \= logger.level(record.levelname).name  
        except ValueError:  
            level \= record.levelno

        frame \= logging.currentframe()  
        depth \= 0  
        while frame and frame.f\_code.co\_filename \== logging.\_\_file\_\_:  
            frame \= frame.f\_back  
            depth \+= 1  
        if frame is None:  
            frame \= logging.currentframe()  
            depth \= 0

        trace\_id \= trace\_id\_var.get() or "NO\_TRACE\_ID"

        logger.opt(depth=depth, exception=record.exc\_info).bind(trace\_id=trace\_id).log(  
            level, record.getMessage()  
        )

def setup\_logging(service\_name: str \= "agentos-pessoas"):  
    """Configure Loguru logger."""  
    logger.remove()  
    log\_level \= LOG\_LEVEL.upper() \# Use level from settings/default

    logger.add(  
        sys.stderr,  
        level=log\_level,  
        format=(  
            "\<green\>{time:YYYY-MM-DD HH:mm:ss.SSS}\</green\> | "  
            "\<level\>{level: \<8}\</level\> | "  
            f"\<cyan\>{service\_name}\</cyan\>:\<cyan\>{{name}}:{{function}}:{{line}}\</cyan\> | "  
            "\<yellow\>TraceID={extra\[trace\_id\]}\</yellow\> | "  
            "\<level\>{message}\</level\>"  
        ),  
        enqueue=True,  
        backtrace=True,  
        diagnose=(log\_level \== "DEBUG")  
    )

    logging.basicConfig(handlers=\[InterceptHandler()\], level=0, force=True)  
    logger.info(f"Logging configured for service '{service\_name}' at level {log\_level}")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/logs/logger.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/routes/\_\_init\_\_.py \---  
\`\`\`python  
\# agentos-pessoas/routes/\_\_init\_\_.py  
\# This file makes the directory a Python package  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/routes/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/routes/integrations.py \---  
\`\`\`python  
\# agentos-pessoas/routes/integrations.py  
from fastapi import APIRouter, Depends, HTTPException, status, Request  
from loguru import logger  
from schemas.profile import ProfileRead  
from schemas.base import MsgDetail, settings \# Import settings too  
from services.profile\_service import ProfileService  
\# Import specific dependencies from the updated auth utils  
from utils.auth import require\_role \# Use role check for internal auth for now  
import uuid

router \= APIRouter(tags=\["Internal Integrations"\])

\# Define dependency for checking access (Admin/System JWT Role)  
InternalAccessDependency \= Depends(require\_role(\["system", "admin"\]))

@router.get(  
    "/profile/{profile\_id}",  
    response\_model=ProfileRead,  
    summary="\[Internal\] Get profile data by ID",  
    \# Use require\_role directly as the dependency for checking JWT roles  
    dependencies=\[InternalAccessDependency\],  
    responses={  
        401: {"description": "Authentication required"},  
        403: {"description": "Authorization required (system or admin role)"},  
        404: {"model": MsgDetail, "description": "Profile not found"}  
    }  
)  
async def get\_profile\_for\_internal\_use(  
    profile\_id: str,  
    request: Request,  
    \# Inject service using Depends  
    service: ProfileService \= Depends(ProfileService)  
):  
    \# Auth check is handled by the dependency above  
    trace\_id \= request.state.trace\_id if hasattr(request.state, 'trace\_id') else str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id)  
    log.info(f"Internal request to fetch profile {profile\_id}")

    try:  
        pessoa \= await service.get\_profile\_by\_id(profile\_id, internal\_call=True)  
        if not pessoa:  
            log.warning(f"Internal profile request: Profile {profile\_id} not found.")  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Profile not found")

        log.info(f"Internal profile request successful for {profile\_id}")  
        return pessoa  
    except HTTPException as e:  
        raise e \# Re-raise known HTTP errors  
    except Exception as e:  
        log.exception(f"Unexpected error during internal profile fetch {profile\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/routes/integrations.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/routes/profiles.py \---  
\`\`\`python  
\# agentos-pessoas/routes/profiles.py  
from fastapi import APIRouter, Depends, HTTPException, status, Request  
from schemas.profile import ProfileCreate, ProfileUpdate, ProfileRead, ProfileFilter \# Ensure ProfileFilter is defined  
from schemas.base import MsgDetail  
from services.profile\_service import ProfileService  
\# Import dependencies from updated auth utils  
from utils.auth import get\_current\_active\_user, require\_role, require\_authentication  
from loguru import logger \# Import logger  
from typing import List \# Import List

router \= APIRouter()

\# Inject service using Depends  
def get\_profile\_service(service: ProfileService \= Depends(ProfileService)):  
    return service

@router.post(  
    "/",  
    response\_model=ProfileRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Create new profile",  
    \# Use the role checker dependency directly  
    dependencies=\[Depends(require\_role(\["admin"\]))\]  
)  
async def create\_profile(  
    profile\_in: ProfileCreate,  
    service: ProfileService \= Depends(get\_profile\_service) \# Get injected service  
):  
    try:  
        new\_profile \= await service.create\_profile(profile\_in)  
        \# Service now raises HTTPException on duplicate email  
        if not new\_profile:  
             \# Should not happen if service raises correctly, but handle defensively  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Could not create profile.")  
        return new\_profile  
    except HTTPException as e:  
        raise e \# Re-raise specific errors from service  
    except Exception as e:  
        logger.exception(f"Error creating profile for email {profile\_in.email}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error creating profile.")

@router.get(  
    "/",  
    response\_model=List\[ProfileRead\], \# Use List\[\] for type hinting  
    summary="List profiles with filters",  
    \# Allow 'vendedor' as well as 'admin'  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\]  
)  
async def list\_profiles(  
    request: Request,  
    filters: ProfileFilter \= Depends(), \# Assuming ProfileFilter is defined and works as a dependency  
    skip: int \= 0,  
    limit: int \= 100,  
    service: ProfileService \= Depends(get\_profile\_service)  
):  
    trace\_id \= request.state.trace\_id if hasattr(request.state, 'trace\_id') else None  
    try:  
        profiles \= await service.get\_profiles(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
        return profiles  
    except Exception as e:  
        logger.exception("Error listing profiles")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error listing profiles.")

@router.get(  
    "/me",  
    response\_model=ProfileRead,  
    summary="Get current authenticated user's profile",  
    dependencies=\[Depends(require\_authentication)\] \# Just needs login  
)  
async def get\_me(  
    current\_user: dict \= Depends(get\_current\_active\_user), \# Gets user ID and roles  
    service: ProfileService \= Depends(get\_profile\_service)  
):  
    try:  
        \# Assumes the user's profile ID is the same as their token 'sub' (user ID)  
        profile \= await service.get\_profile\_by\_id(current\_user\["id"\])  
        if not profile:  
            logger.error(f"Authenticated user {current\_user\['id'\]} profile not found in DB.")  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Current user profile not found")  
        return profile  
    except HTTPException as e:  
        raise e  
    except Exception as e:  
        logger.exception(f"Error fetching profile for current user {current\_user.get('id')}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error fetching profile.")

@router.get(  
    "/{profile\_id}",  
    response\_model=ProfileRead,  
    summary="Get profile details by ID",  
    responses={  
        404: {"model": MsgDetail, "description": "Profile not found"},  
        403: {"model": MsgDetail, "description": "Access forbidden"}  
    },  
    dependencies=\[Depends(require\_authentication)\] \# Base requirement: must be logged in  
)  
async def get\_profile(  
    profile\_id: str,  
    service: ProfileService \= Depends(get\_profile\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user) \# Get authenticated user info  
):  
    try:  
        \# Authorization Check:  
        user\_roles \= set(current\_user.get("roles", \[\]))  
        is\_admin\_or\_vendedor \= bool({"admin", "vendedor"}.intersection(user\_roles))  
        is\_own\_profile \= (profile\_id \== current\_user.get("id"))

        if not (is\_admin\_or\_vendedor or is\_own\_profile):  
            logger.warning(f"User {current\_user.get('id')} denied access to profile {profile\_id}.")  
            raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Access denied to this profile")

        profile \= await service.get\_profile\_by\_id(profile\_id)  
        if not profile:  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Profile not found")  
        return profile  
    except HTTPException as e:  
        raise e \# Re-raise HTTP exceptions directly  
    except Exception as e:  
        logger.exception(f"Error fetching profile {profile\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error fetching profile.")

@router.put(  
    "/{profile\_id}",  
    response\_model=ProfileRead,  
    summary="Update a profile",  
    responses={  
        404: {"model": MsgDetail, "description": "Profile not found"},  
        400: {"model": MsgDetail, "description": "Invalid data (e.g., email conflict, invalid ID)"}  
        },  
    dependencies=\[Depends(require\_role(\["admin"\]))\] \# Only admins can update profiles  
)  
async def update\_profile(  
    profile\_id: str,  
    profile\_in: ProfileUpdate,  
    service: ProfileService \= Depends(get\_profile\_service)  
):  
    try:  
        updated\_profile \= await service.update\_profile(profile\_id, profile\_in)  
        \# Service now raises 400/404 as appropriate  
        if not updated\_profile:  
             \# This case might occur if service returns None without raising for some reason  
             logger.error(f"Profile update service returned None unexpectedly for ID {profile\_id}")  
             raise HTTPException(status\_code=500, detail="Profile update failed unexpectedly.")  
        return updated\_profile  
    except HTTPException as e:  
        raise e \# Re-raise specific errors from service  
    except Exception as e:  
        logger.exception(f"Error updating profile {profile\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error updating profile.")

@router.delete(  
    "/{profile\_id}",  
    status\_code=status.HTTP\_204\_NO\_CONTENT,  
    summary="Delete a profile",  
    responses={404: {"model": MsgDetail, "description": "Profile not found"}},  
    dependencies=\[Depends(require\_role(\["admin"\]))\] \# Only admins can delete  
)  
async def delete\_profile(  
    profile\_id: str,  
    service: ProfileService \= Depends(get\_profile\_service)  
):  
    try:  
        deleted \= await service.delete\_profile(profile\_id)  
        if not deleted:  
            \# Service returns False if not found or invalid ID  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Profile not found for deletion")  
        return None \# Return No Content response implicitly  
    except HTTPException as e:  
        raise e \# Re-raise specific errors (like 500 from service)  
    except Exception as e:  
        logger.exception(f"Error deleting profile {profile\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error deleting profile.")

@router.put(  
    "/{profile\_id}/roles/{role\_name}",  
    status\_code=status.HTTP\_200\_OK,  
    summary="Add a role to a profile",  
    dependencies=\[Depends(require\_role(\["admin"\]))\]  
)  
async def add\_role(  
    profile\_id: str,  
    role\_name: str,  
    service: ProfileService \= Depends(get\_profile\_service)  
):  
    try:  
        success \= await service.add\_role\_to\_profile(profile\_id, role\_name)  
        if not success:  
            \# Service returns False if profile not found or role couldn't be added (check service impl)  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Profile not found or role could not be added")  
        return {"msg": f"Role '{role\_name}' added or already present for profile {profile\_id}"}  
    except HTTPException as e:  
        raise e  
    except Exception as e:  
        logger.exception(f"Error adding role '{role\_name}' to profile {profile\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error adding role.")

@router.delete(  
    "/{profile\_id}/roles/{role\_name}",  
    status\_code=status.HTTP\_200\_OK, \# 200 OK or 204 No Content? OK with message seems fine.  
    summary="Remove a role from a profile",  
    dependencies=\[Depends(require\_role(\["admin"\]))\]  
)  
async def remove\_role(  
    profile\_id: str,  
    role\_name: str,  
    service: ProfileService \= Depends(get\_profile\_service)  
):  
    try:  
        success \= await service.remove\_role\_from\_profile(profile\_id, role\_name)  
        if not success:  
            \# Service returns False if profile not found  
             raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Profile not found")  
        \# Service returns True even if role wasn't present, so no 404 needed here for role  
        return {"msg": f"Role '{role\_name}' removed from profile {profile\_id}"}  
    except HTTPException as e:  
        raise e  
    except Exception as e:  
        logger.exception(f"Error removing role '{role\_name}' from profile {profile\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error removing role.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/routes/profiles.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/routes/roles.py \---  
\`\`\`python  
\# agentos-pessoas/routes/roles.py  
from fastapi import APIRouter, Depends, HTTPException, status  
from schemas.role import RoleCreate, RoleRead  
from schemas.base import MsgDetail  
from services.role\_service import RoleService  
\# Import updated auth dependency  
from utils.auth import require\_role  
from loguru import logger \# Import logger  
from typing import List \# Import List

router \= APIRouter()

\# Inject service using Depends  
def get\_role\_service(service: RoleService \= Depends(RoleService)):  
    return service

@router.post(  
    "/",  
    response\_model=RoleRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Create new role",  
    \# Use role checker dependency directly  
    dependencies=\[Depends(require\_role(\["admin"\]))\]  
)  
async def create\_role(  
    role\_in: RoleCreate,  
    service: RoleService \= Depends(get\_role\_service) \# Get injected service  
):  
    try:  
        new\_role \= await service.create\_role(role\_in)  
        \# Service raises 400 on duplicate name  
        if not new\_role: \# Should not happen if service raises  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Role already exists or data is invalid.")  
        return new\_role  
    except HTTPException as e:  
        raise e \# Re-raise specific errors from service  
    except Exception as e:  
        logger.exception(f"Error creating role {role\_in.name}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error creating role.")

@router.get(  
    "/",  
    response\_model=List\[RoleRead\], \# Use List\[\] for type hinting  
    summary="List all roles",  
    \# Use role checker dependency directly  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\] \# Allow vendeurs to list roles? Adjust if needed  
)  
async def list\_roles(service: RoleService \= Depends(get\_role\_service)):  
    try:  
        return await service.get\_roles()  
    except Exception as e:  
        logger.exception("Error listing roles")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error listing roles.")

@router.delete(  
    "/{role\_id}",  
    status\_code=status.HTTP\_204\_NO\_CONTENT,  
    summary="Delete a role",  
    responses={  
        404: {"model": MsgDetail, "description": "Role not found"},  
        400: {"model": MsgDetail, "description": "Cannot delete role (e.g., in use)"}  
        },  
    dependencies=\[Depends(require\_role(\["admin"\]))\]  
)  
async def delete\_role(  
    role\_id: str,  
    service: RoleService \= Depends(get\_role\_service)  
):  
    try:  
        \# Service now raises 400 if role is in use, or returns False if not found  
        deleted \= await service.delete\_role(role\_id)  
        if not deleted:  
            \# If service didn't raise 400 (role in use), it means role wasn't found  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Role not found for deletion")  
        return None \# 204 No Content  
    except HTTPException as e:  
        raise e \# Re-raise specific errors (400 from service)  
    except Exception as e:  
        logger.exception(f"Error deleting role {role\_id}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error deleting role.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/routes/roles.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/\_\_init\_\_.py \---  
\`\`\`python  
\# agentos-pessoas/schemas/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/base.py \---  
\`\`\`python  
\# agentos-pessoas/schemas/base.py  
from pydantic import BaseModel, Field  
\# Import BaseSettings and SettingsConfigDict for proper config loading  
from pydantic\_settings import BaseSettings, SettingsConfigDict  
from pathlib import Path  
from loguru import logger \# Import logger for potential warnings

class MsgDetail(BaseModel):  
    msg: str \= Field(..., description="Mensagem descritiva.")

\# Inherit from BaseSettings and add required config variables  
class Settings(BaseSettings):  
    APP\_NAME: str \= "AgentOS Pessoas"  
    LOG\_LEVEL: str \= "INFO"  
    \# MongoDB configuration  
    MONGODB\_URI: str \# MUST be set in environment  
    MONGO\_DB\_NAME: str | None \= None \# Optional: derive from URI if not set

    \# JWT configuration \- MUST match the backend issuing the tokens  
    JWT\_SECRET: str \# MUST be set in environment  
    ALGORITHM: str \= "HS256" \# Default, ensure matches issuer

    \# Optional: Add S2S secret if using static token approach (INSECURE \- plan replacement)  
    INTERNAL\_S2S\_SHARED\_SECRET: str | None \= None

    \# Optional: Host/Port/Reload for local dev via uvicorn  
    HOST: str \= "0.0.0.0"  
    PORT: int \= 8001 \# Use a different default port than main backend  
    RELOAD: bool \= True \# Enable reload for local dev

    model\_config \= SettingsConfigDict(  
        env\_file=str(Path.cwd() / ".env.pessoas"), \# Look for .env.pessoas first  
        \# Fallback to default .env if specific one not found? Or make required?  
        \# env\_file\_alt=str(Path.cwd() / ".env"), \# Example fallback  
        env\_file\_encoding="utf-8",  
        extra="ignore", \# Ignore extra env vars not defined in the model  
        case\_sensitive=False \# Environment variables are typically case-insensitive  
    )

    \# \--- Post-validation/Defaults \---  
    def \_\_init\_\_(self, \*\*values):  
        super().\_\_init\_\_(\*\*values)  
        if self.MONGO\_DB\_NAME is None:  
            try:  
                 \# Attempt to derive DB name from MongoDB URI  
                 db\_name\_from\_uri \= self.MONGODB\_URI.split('/')\[-1\].split('?')\[0\]  
                 if db\_name\_from\_uri:  
                     self.MONGO\_DB\_NAME \= db\_name\_from\_uri  
                     \# logger.info(f"Derived MONGO\_DB\_NAME: {self.MONGO\_DB\_NAME}") \# Logged by connect\_to\_mongo now  
                 else:  
                     self.MONGO\_DB\_NAME \= "agentos\_pessoas" \# Fallback default  
                     logger.warning(f"Could not derive MONGO\_DB\_NAME from URI, defaulting to: {self.MONGO\_DB\_NAME}")  
            except Exception:  
                 self.MONGO\_DB\_NAME \= "agentos\_pessoas" \# Fallback default on error  
                 logger.warning(f"Could not derive MONGO\_DB\_NAME from URI, defaulting to: {self.MONGO\_DB\_NAME}")

        \# Validate critical secrets are set  
        if not self.JWT\_SECRET:  
            logger.critical("FATAL: JWT\_SECRET is not set in environment/config\!")  
            raise ValueError("JWT\_SECRET environment variable is required.")  
        if not self.MONGODB\_URI:  
             logger.critical("FATAL: MONGODB\_URI is not set in environment/config\!")  
             raise ValueError("MONGODB\_URI environment variable is required.")

\# Create settings instance to be used across the application  
try:  
    settings \= Settings()  
    \# Logger might not be fully configured here yet depending on import order  
    \# Log essential info after logger setup in main.py or relevant module  
    \# logger.info(f"Settings loaded for {settings.APP\_NAME}")  
except ValueError as e:  
    logger.critical(f"Missing required configuration: {e}")  
    import sys  
    sys.exit(f"Configuration Error: {e}") \# Exit if essential settings missing  
except Exception as e:  
     logger.critical(f"Unexpected error loading settings: {e}")  
     import sys  
     sys.exit(f"Unexpected Settings Error: {e}")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/base.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/profile.py \---  
\`\`\`python  
\# agentos-pessoas/schemas/profile.py  
from typing import List, Optional  
from pydantic import BaseModel, EmailStr, Field, field\_validator  
from datetime import datetime  
from enum import Enum  
from bson import ObjectId \# Import ObjectId

\# Utility for ObjectId validation (Optional, can use str directly too)  
class PyObjectId(ObjectId):  
    @classmethod  
    def \_\_get\_validators\_\_(cls): yield cls.validate  
    @classmethod  
    def validate(cls, v, field): \# Pydantic v2 field validation  
        if isinstance(v, ObjectId): return v  
        if ObjectId.is\_valid(str(v)): return ObjectId(v)  
        raise ValueError("Invalid ObjectId")  
    @classmethod  
    def \_\_get\_pydantic\_json\_schema\_\_(cls, core\_schema, handler):  
        \# Representation in JSON schema  
        return {"type": "string", "format": "objectid"}

class ProfileType(str, Enum):  
    CLIENTE \= "cliente"  
    VENDEDOR \= "vendedor"  
    REVENDEDOR \= "revendedor"  
    ESTAFETA \= "estafeta"  
    ADMIN \= "admin"  
    SYSTEM \= "system" \# Added system role

class ProfileBase(BaseModel):  
    email: EmailStr \= Field(..., description="Email único do usuário")  
    first\_name: Optional\[str\] \= Field(None, max\_length=100)  
    last\_name: Optional\[str\] \= Field(None, max\_length=100)  
    phone\_number: Optional\[str\] \= Field(None, max\_length=30)  
    profile\_type: ProfileType \= Field(..., description="Tipo principal de perfil")  
    is\_active: bool \= Field(True, description="Indica se o perfil está ativo")  
    roles: List\[str\] \= Field(default\_factory=list, description="Lista de roles associadas ao perfil")

    model\_config \= {  
        "populate\_by\_name": True,  
        "json\_encoders": {datetime: lambda dt: dt.isoformat()}  
    }

class ProfileCreate(ProfileBase):  
    \# Roles are part of ProfileBase now  
    pass

class ProfileUpdate(BaseModel):  
    \# Use Optional for all fields, default is None means no change  
    email: Optional\[EmailStr\] \= None  
    first\_name: Optional\[str\] \= None  
    last\_name: Optional\[str\] \= None  
    phone\_number: Optional\[str\] \= None  
    profile\_type: Optional\[ProfileType\] \= None  
    is\_active: Optional\[bool\] \= None  
    \# Explicitly allow updating roles via PUT? Or separate endpoint?  
    \# roles: Optional\[List\[str\]\] \= None

class ProfileRead(ProfileBase):  
    \# Use alias for \_id field from MongoDB, type as str for API response  
    id: str \= Field(..., description="ID único do perfil", alias="\_id")  
    created\_at: datetime  
    updated\_at: Optional\[datetime\] \= None

    \# Inherits roles from ProfileBase

    model\_config \= {  
        "populate\_by\_name": True,  
        "json\_encoders": {datetime: lambda dt: dt.isoformat()},  
        "from\_attributes": True \# Replaces orm\_mode=True  
    }

\# Filter Schema used in list endpoint  
class ProfileFilter(BaseModel):  
    email: Optional\[str\] \= None  
    name: Optional\[str\] \= None \# Search first or last name  
    profile\_type: Optional\[ProfileType\] \= None  
    is\_active: Optional\[bool\] \= None  
    role: Optional\[str\] \= None \# Filter by a specific role  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/profile.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/role.py \---  
\`\`\`python  
\# agentos-pessoas/schemas/role.py  
from pydantic import BaseModel, Field, field\_validator  
from typing import Optional  
from bson import ObjectId

class RoleBase(BaseModel):  
    name: str \= Field(..., min\_length=2, max\_length=50, description="Nome único da role (e.g., 'admin', 'vendedor')")  
    description: Optional\[str\] \= Field(None, max\_length=255)

    @field\_validator('name')  
    def name\_must\_be\_lowercase\_alphanum\_underscore(cls, v):  
        \# Allow lowercase letters, numbers, and underscore  
        if not all(c.islower() or c.isdigit() or c \== '\_' for c in v):  
            raise ValueError('Role name must be lowercase alphanumeric or underscore')  
        \# Optional: Check if starts/ends with underscore?  
        return v

class RoleCreate(RoleBase):  
    pass

class RoleRead(RoleBase):  
    \# Use alias for \_id, type as str for API response  
    id: str \= Field(..., description="ID único da role", alias="\_id")

    model\_config \= {  
        "populate\_by\_name": True,  
        "from\_attributes": True \# Replaces orm\_mode  
    }

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/schemas/role.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/services/\_\_init\_\_.py \---  
\`\`\`python  
\# agentos-pessoas/services/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/services/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/services/profile\_service.py \---  
\`\`\`python  
\# agentos-pessoas/services/profile\_service.py  
from typing import List, Optional  
from loguru import logger  
from datetime import datetime, timezone  
from pydantic import EmailStr  
from pymongo.errors import DuplicateKeyError  
from bson import ObjectId  
from fastapi import Depends, HTTPException, status \# Import Depends and errors

\# Import schemas and DB access function  
from schemas.profile import ProfileCreate, ProfileUpdate, ProfileRead, ProfileFilter, ProfileBase, ProfileType  
from db.mongo\_client import get\_database  
from motor.motor\_asyncio import AsyncIOMotorDatabase

class ProfileService:  
    \# Use Dependency Injection for database  
    def \_\_init\_\_(self, db: AsyncIOMotorDatabase \= Depends(get\_database)):  
        self.db \= db  
        self.collection \= db\["profiles"\] \# Use 'profiles' collection name  
        logger.debug("ProfileService initialized with DB connection.")

    \# Helper to convert MongoDB doc (with \_id) to ProfileRead schema  
    def \_map\_profile\_doc(self, doc: dict) \-\> ProfileRead | None:  
        if not doc:  
            return None  
        \# Ensure necessary fields are present, handle potential missing keys gracefully  
        doc\['id'\] \= str(doc\['\_id'\]) \# Use alias '\_id' from schema  
        doc.setdefault('roles', \[\]) \# Ensure roles list exists  
        doc.setdefault('is\_active', True) \# Default if missing  
        try:  
            \# Use model\_validate in Pydantic v2 for validation  
            return ProfileRead.model\_validate(doc)  
        except Exception as e:  
             logger.error(f"Failed to map document to ProfileRead schema: {doc}, Error: {e}")  
             \# Return None or raise an internal error? Returning None might hide issues.  
             \# Consider raising a custom mapping error if strictness is needed.  
             return None

    async def create\_profile(self, profile\_in: ProfileCreate) \-\> Optional\[ProfileRead\]:  
        logger.info(f"Attempting to create profile for: {profile\_in.email}")

        \# Prepare profile data for insertion  
        now \= datetime.now(timezone.utc)  
        \# Use model\_dump for Pydantic v2, ensure roles from input are used  
        profile\_doc \= profile\_in.model\_dump()  
        profile\_doc\["created\_at"\] \= now  
        profile\_doc\["updated\_at"\] \= now  
        \# Ensure roles list is properly initialized (even if empty), handle potential None  
        profile\_doc\["roles"\] \= list(set(profile\_in.roles or \[\])) \# Use roles from ProfileBase

        try:  
            \# Insert the new profile document  
            result \= await self.collection.insert\_one(profile\_doc)  
            logger.success(f"Profile created successfully for {profile\_in.email} with ID: {result.inserted\_id}")  
            \# Fetch the created document to return it  
            created\_doc \= await self.collection.find\_one({"\_id": result.inserted\_id})  
            return self.\_map\_profile\_doc(created\_doc)

        except DuplicateKeyError:  
            logger.warning(f"Profile creation failed: Email '{profile\_in.email}' already exists.")  
            \# Re-raise as HTTPException for the route to handle consistently  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Email already exists.")  
        except Exception as e:  
            \# Log the full exception for unexpected errors  
            logger.exception(f"Error creating profile for {profile\_in.email}")  
            raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error during profile creation.")

    async def get\_profiles(self, filters: ProfileFilter, skip: int \= 0, limit: int \= 100, trace\_id: Optional\[str\] \= None) \-\> List\[ProfileRead\]:  
        query \= {}  
        log\_ctx \= logger.bind(trace\_id=trace\_id, skip=skip, limit=limit)  
        if filters:  
            \# Use model\_dump with exclude\_unset=True for filtering  
            filter\_dict \= filters.model\_dump(exclude\_unset=True)  
            log\_ctx.info(f"Listing profiles with filters: {filter\_dict}")

            if filter\_dict.get("email"):  
                \# Case-insensitive regex search for email  
                query\["email"\] \= {"$regex": filter\_dict\["email"\], "$options": "i"}  
            if filter\_dict.get("name"):  
                 \# Case-insensitive search in first OR last name  
                 name\_regex \= {"$regex": filter\_dict\["name"\], "$options": "i"}  
                 query\["$or"\] \= \[{"first\_name": name\_regex}, {"last\_name": name\_regex}\]  
            if filter\_dict.get("profile\_type"):  
                query\["profile\_type"\] \= filter\_dict\["profile\_type"\]  
            if filter\_dict.get("is\_active") is not None:  
                query\["is\_active"\] \= filter\_dict\["is\_active"\]  
            if filter\_dict.get("role"):  
                \# Check if the role exists in the 'roles' array  
                query\["roles"\] \= filter\_dict\["role"\]  
        else:  
             log\_ctx.info("Listing all profiles.")

        try:  
            cursor \= self.collection.find(query).skip(skip).limit(limit)  
            profiles\_docs \= await cursor.to\_list(length=limit)  
            \# Map documents, filtering out any None results from mapping errors  
            mapped\_profiles \= \[self.\_map\_profile\_doc(doc) for doc in profiles\_docs\]  
            return \[p for p in mapped\_profiles if p is not None\]  
        except Exception as e:  
             \# Log full exception for DB errors  
             log\_ctx.exception("Error fetching profiles from database.")  
             \# Return empty list on error for list endpoints  
             return \[\]

    async def get\_profile\_by\_id(self, profile\_id: str, internal\_call: bool \= False) \-\> Optional\[ProfileRead\]:  
        log\_ctx \= logger.bind(profile\_id=profile\_id, internal=internal\_call)  
        log\_ctx.info("Fetching profile by ID.")  
        if not ObjectId.is\_valid(profile\_id):  
            log\_ctx.warning("Invalid profile ID format.")  
            return None  
        try:  
            doc \= await self.collection.find\_one({"\_id": ObjectId(profile\_id)})  
            \# Mapping handles the case where doc is None  
            return self.\_map\_profile\_doc(doc)  
        except Exception as e:  
            log\_ctx.exception("Error fetching profile by ID from database.")  
            return None

    async def update\_profile(self, profile\_id: str, profile\_in: ProfileUpdate) \-\> Optional\[ProfileRead\]:  
        log\_ctx \= logger.bind(profile\_id=profile\_id)  
        log\_ctx.info("Attempting to update profile.")  
        if not ObjectId.is\_valid(profile\_id):  
            log\_ctx.warning("Invalid profile ID format for update.")  
            \# Raise 400 directly for invalid input ID format  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Invalid profile ID format.")

        \# Use model\_dump with exclude\_unset=True to get only provided fields  
        update\_data \= profile\_in.model\_dump(exclude\_unset=True)

        if not update\_data:  
            log\_ctx.warning("No update data provided.")  
            \# Return current profile data if no fields were sent for update  
            return await self.get\_profile\_by\_id(profile\_id)

        \# Set the update timestamp  
        update\_data\["updated\_at"\] \= datetime.now(timezone.utc)

        try:  
             \# Check for email uniqueness if email is being updated  
            if "email" in update\_data:  
                existing\_profile\_with\_email \= await self.collection.find\_one(  
                    {"email": update\_data\["email"\], "\_id": {"$ne": ObjectId(profile\_id)}}  
                )  
                if existing\_profile\_with\_email:  
                    log\_ctx.warning(f"Update failed: Email '{update\_data\['email'\]}' already exists.")  
                    raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Email already in use by another profile.")

            \# Perform the update using find\_one\_and\_update to get the updated doc back  
            updated\_doc \= await self.collection.find\_one\_and\_update(  
                {"\_id": ObjectId(profile\_id)},  
                {"$set": update\_data},  
                \# Use return\_document=True for pymongo \>= 3.ReturnDocument.AFTER behavior  
                return\_document=True  
            )

            if updated\_doc:  
                log\_ctx.success("Profile updated successfully.")  
                return self.\_map\_profile\_doc(updated\_doc)  
            else:  
                \# If find\_one\_and\_update returns None, the document wasn't found  
                log\_ctx.warning("Profile not found for update.")  
                \# Raise 404 Not Found  
                raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Profile not found.")  
        except HTTPException as e:  
             raise e \# Re-raise validation errors (like email conflict)  
        except Exception as e:  
             log\_ctx.exception("Error updating profile in database.")  
             raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error during profile update.")

    async def delete\_profile(self, profile\_id: str) \-\> bool:  
        log\_ctx \= logger.bind(profile\_id=profile\_id)  
        log\_ctx.info("Attempting to delete profile.")  
        if not ObjectId.is\_valid(profile\_id):  
            log\_ctx.warning("Invalid profile ID format for delete.")  
            return False \# Indicate failure for invalid ID  
        try:  
            result \= await self.collection.delete\_one({"\_id": ObjectId(profile\_id)})  
            deleted \= (result.deleted\_count \== 1\)  
            if deleted:  
                log\_ctx.success("Profile deleted successfully.")  
            else:  
                log\_ctx.warning("Profile not found for deletion.")  
            return deleted \# Return True if deleted, False if not found  
        except Exception as e:  
            log\_ctx.exception("Error deleting profile from database.")  
            \# Raise internal error instead of just returning False for unexpected DB issues  
            raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error during profile deletion.")

    async def add\_role\_to\_profile(self, profile\_id: str, role\_name: str) \-\> bool:  
         log\_ctx \= logger.bind(profile\_id=profile\_id, role\_name=role\_name)  
         if not ObjectId.is\_valid(profile\_id):  
             log\_ctx.warning("Invalid profile ID format.")  
             return False \# Or raise 400?  
         log\_ctx.info("Adding role to profile.")  
         try:  
             \# TODO: Validate role\_name exists in roles collection first?  
             \# role\_service \= RoleService(db=self.db) \# Need to instantiate/inject RoleService  
             \# role\_exists \= await role\_service.get\_role\_by\_name(role\_name)  
             \# if not role\_exists: raise HTTPException(status\_code=400, detail=f"Role '{role\_name}' does not exist.")

             result \= await self.collection.update\_one(  
                 {"\_id": ObjectId(profile\_id)},  
                 {"$addToSet": {"roles": role\_name}} \# addToSet prevents duplicates  
             )  
             if result.matched\_count \== 0:  
                 log\_ctx.warning("Profile not found to add role.")  
                 return False \# Profile not found  
             if result.modified\_count \> 0:  
                 log\_ctx.success("Role added to profile.")  
             else:  
                 log\_ctx.info("Role already present for profile.")  
             return True \# Success (added or already present)  
         except Exception as e:  
              log\_ctx.exception("Error adding role to profile.")  
              \# Raise internal error for unexpected DB issues  
              raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error adding role.")

    async def remove\_role\_from\_profile(self, profile\_id: str, role\_name: str) \-\> bool:  
        log\_ctx \= logger.bind(profile\_id=profile\_id, role\_name=role\_name)  
        if not ObjectId.is\_valid(profile\_id):  
            log\_ctx.warning("Invalid profile ID format.")  
            return False \# Or raise 400?  
        log\_ctx.info("Removing role from profile.")  
        try:  
            result \= await self.collection.update\_one(  
                {"\_id": ObjectId(profile\_id)},  
                {"$pull": {"roles": role\_name}} \# Remove role from array  
            )  
            if result.matched\_count \== 0:  
                log\_ctx.warning("Profile not found to remove role.")  
                return False \# Profile not found  
            if result.modified\_count \> 0:  
                log\_ctx.success("Role removed from profile.")  
            else:  
                log\_ctx.warning("Role not found on profile to remove.")  
            \# Consider success even if role wasn't there to remove? True seems reasonable.  
            return True  
        except Exception as e:  
            log\_ctx.exception("Error removing role from profile.")  
            \# Raise internal error for unexpected DB issues  
            raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error removing role.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/services/profile\_service.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/services/role\_service.py \---  
\`\`\`python  
\# agentos-pessoas/services/role\_service.py  
from typing import List, Optional  
from loguru import logger  
import uuid  
from pymongo.errors import DuplicateKeyError  
from bson import ObjectId  
from fastapi import Depends, HTTPException, status \# Import Depends and errors

\# Import schemas and DB access function  
from schemas.role import RoleCreate, RoleRead, RoleBase  
from db.mongo\_client import get\_database  
from motor.motor\_asyncio import AsyncIOMotorDatabase

class RoleService:  
    \# Use Dependency Injection for database  
    def \_\_init\_\_(self, db: AsyncIOMotorDatabase \= Depends(get\_database)):  
        self.db \= db  
        self.collection \= db\["roles"\] \# Use 'roles' collection  
        logger.debug("RoleService initialized with DB connection.")

    \# Helper to convert MongoDB doc to RoleRead schema  
    def \_map\_role\_doc(self, doc: dict) \-\> RoleRead | None:  
        if not doc:  
            return None  
        doc\['id'\] \= str(doc\['\_id'\]) \# Use alias '\_id' from schema  
        try:  
            \# Use model\_validate in Pydantic v2 for validation  
            return RoleRead.model\_validate(doc)  
        except Exception as e:  
            logger.error(f"Failed to map document to RoleRead schema: {doc}, Error: {e}")  
            return None

    async def create\_role(self, role\_in: RoleCreate) \-\> Optional\[RoleRead\]:  
        logger.info(f"Attempting to create role: {role\_in.name}")  
        \# Use model\_dump for Pydantic v2  
        role\_doc \= role\_in.model\_dump()

        try:  
            \# Insert the new role document  
            result \= await self.collection.insert\_one(role\_doc)  
            logger.success(f"Role '{role\_in.name}' created successfully with ID: {result.inserted\_id}")  
            \# Fetch the created document to return it  
            created\_doc \= await self.collection.find\_one({"\_id": result.inserted\_id})  
            return self.\_map\_role\_doc(created\_doc)

        except DuplicateKeyError:  
            logger.warning(f"Role creation failed: Role name '{role\_in.name}' already exists.")  
            \# Raise exception for route handler  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Role name already exists.")  
        except Exception as e:  
            \# Log full exception  
            logger.exception(f"Error creating role '{role\_in.name}'")  
            raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error creating role.")

    async def get\_roles(self) \-\> List\[RoleRead\]:  
        logger.info("Fetching all roles from database.")  
        try:  
            cursor \= self.collection.find({})  
            roles\_docs \= await cursor.to\_list(length=None) \# Fetch all roles  
            \# Map documents, filtering out any None results from mapping errors  
            mapped\_roles \= \[self.\_map\_role\_doc(doc) for doc in roles\_docs\]  
            return \[r for r in mapped\_roles if r is not None\]  
        except Exception as e:  
             logger.exception("Error fetching roles from database.")  
             \# Return empty list on error for list endpoints  
             return \[\]

    async def get\_role\_by\_name(self, role\_name: str) \-\> Optional\[RoleRead\]:  
        logger.debug(f"Fetching role by name: {role\_name}")  
        try:  
            doc \= await self.collection.find\_one({"name": role\_name})  
            \# Mapping handles the case where doc is None  
            return self.\_map\_role\_doc(doc)  
        except Exception as e:  
             logger.exception(f"Error fetching role by name '{role\_name}'")  
             return None

    async def delete\_role(self, role\_id: str) \-\> bool:  
         log\_ctx \= logger.bind(role\_id=role\_id)  
         log\_ctx.info("Attempting to delete role.")  
         if not ObjectId.is\_valid(role\_id):  
             log\_ctx.warning("Invalid role ID format for delete.")  
             return False \# Indicate failure for invalid ID

         \# Check if role is assigned to any user before deletion  
         role\_to\_delete \= await self.collection.find\_one({"\_id": ObjectId(role\_id)})  
         if not role\_to\_delete:  
              log\_ctx.warning("Role not found for deletion.")  
              return False \# Role doesn't exist anyway

         role\_name \= role\_to\_delete.get("name")  
         if role\_name: \# Only check profiles if we found the role name  
             profile\_collection \= self.db\["profiles"\] \# Get profile collection  
             \# Use count\_documents for efficiency  
             assigned\_count \= await profile\_collection.count\_documents({"roles": role\_name})  
             if assigned\_count \> 0:  
                  log\_ctx.warning(f"Cannot delete role {role\_id} ('{role\_name}') as it is assigned to {assigned\_count} profile(s).")  
                  raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Cannot delete role, it is currently assigned to profiles.")  
         else:  
              log\_ctx.warning(f"Could not determine role name for ID {role\_id} to check assignments.")  
              \# Proceed with caution or raise error? Let's proceed for now.

         try:  
            result \= await self.collection.delete\_one({"\_id": ObjectId(role\_id)})  
            deleted \= (result.deleted\_count \== 1\)  
            if deleted:  
                log\_ctx.success("Role deleted successfully.")  
            \# else case already handled by find\_one check above  
            return deleted  
         except HTTPException as e:  
             raise e \# Re-raise the 400 if role is in use  
         except Exception as e:  
            log\_ctx.exception("Error deleting role from database.")  
            \# Raise internal error for unexpected DB issues  
            raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error during role deletion.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/services/role\_service.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/utils/\_\_init\_\_.py \---  
\`\`\`python  
\# agentos-pessoas/utils/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/utils/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/agentos-pessoas/utils/auth.py \---  
\`\`\`python  
\# agentos-pessoas/utils/auth.py  
from fastapi import Depends, HTTPException, status, Request  
from fastapi.security import OAuth2PasswordBearer  
from jose import JWTError, jwt  
from pydantic import BaseModel, ValidationError  
from loguru import logger  
from typing import Optional, List, Annotated \# Import Annotated for Python 3.9+ DI type hints

\# Import settings to get JWT\_SECRET and ALGORITHM  
from schemas.base import settings

\# Load secret and algorithm from settings, ensure they are set  
JWT\_SECRET \= settings.JWT\_SECRET  
ALGORITHM \= settings.ALGORITHM  
if not JWT\_SECRET:  
    logger.critical("FATAL: JWT\_SECRET not configured in settings\!")  
    raise RuntimeError("JWT\_SECRET must be set in the environment variables.")

class TokenData(BaseModel):  
    """Pydantic model for expected JWT payload data."""  
    sub: str \# Subject (usually username or user ID)  
    roles: List\[str\] \= \[\]  
    exp: Optional\[int\] \= None \# Standard expiry claim (Unix timestamp)  
    iat: Optional\[int\] \= None \# Standard issued at claim (Unix timestamp)  
    \# Add any other custom claims present in your tokens

\# Define the scheme. Adjust tokenUrl if auth happens elsewhere.  
\# auto\_error=True means FastAPI will automatically return 401 if token is missing/invalid format.  
oauth2\_scheme \= OAuth2PasswordBearer(tokenUrl=f"/v1/auth/login", auto\_error=True)

\# Define standard exceptions for clarity  
credentials\_exception \= HTTPException(  
    status\_code=status.HTTP\_401\_UNAUTHORIZED,  
    detail="Could not validate credentials",  
    headers={"WWW-Authenticate": "Bearer"},  
)  
expired\_token\_exception \= HTTPException(  
    status\_code=status.HTTP\_401\_UNAUTHORIZED,  
    detail="Token has expired",  
    headers={"WWW-Authenticate": "Bearer error=\\"invalid\_token\\", error\_description=\\"The token has expired\\""},  
)  
forbidden\_exception \= HTTPException(  
    status\_code=status.HTTP\_403\_FORBIDDEN,  
    detail="Operation not permitted" \# Default message  
)

def decode\_access\_token(token: str) \-\> TokenData:  
    """  
    Decodes the JWT token and returns validated payload as TokenData.  
    Raises specific HTTPExceptions on failure (401 Unauthorized).  
    """  
    try:  
        payload \= jwt.decode(  
            token,  
            JWT\_SECRET,  
            algorithms=\[ALGORITHM\]  
            \# options={"verify\_aud": False} \# Add options if needed  
        )  
        \# Validate payload structure using Pydantic  
        token\_data \= TokenData.model\_validate(payload)  
        return token\_data  
    except jwt.ExpiredSignatureError:  
        logger.warning("Token has expired.")  
        raise expired\_token\_exception  
    except (JWTError, ValidationError) as e:  
        logger.error(f"JWT decoding/validation error: {e}")  
        raise credentials\_exception from e \# Chain the exception

async def require\_authentication(token: str \= Depends(oauth2\_scheme)) \-\> TokenData:  
    """Dependency that requires a valid authentication token and returns its data."""  
    \# oauth2\_scheme with auto\_error=True already raises 401 if token is missing/invalid format  
    \# We just need to decode and validate the payload structure/claims  
    return decode\_access\_token(token)

\# Define a type alias for the authenticated user data structure for clarity  
\# This is the basic info derived directly from the token  
AuthenticatedUserInfo \= dict\[str, str | List\[str\]\]

async def get\_current\_active\_user(token\_data: TokenData \= Depends(require\_authentication)) \-\> AuthenticatedUserInfo:  
    """  
    Dependency to get the current authenticated user's basic info (id, roles).  
    Raises 401 if not authenticated.  
    NOTE: Does NOT currently check DB for active status \- assumes token validity implies active user.  
    Enhance this by injecting ProfileService if DB check is needed here.  
    Returns simple dict {'id': str, 'roles': List\[str\]}.  
    """  
    user\_id \= token\_data.sub  
    roles \= token\_data.roles  
    logger.debug(f"Authenticated user retrieved from token: {user\_id}, Roles: {roles}")  
    \# Return dict compatible with role checking  
    return {"id": user\_id, "roles": roles}

\# Dependency using Annotated for cleaner endpoint signatures  
CurrentUser \= Annotated\[AuthenticatedUserInfo, Depends(get\_current\_active\_user)\]

def require\_role(required\_roles: List\[str\]):  
    """Dependency generator to enforce specific role requirements."""  
    async def role\_checker(current\_user: CurrentUser): \# Use Annotated type hint  
        \# current\_user is guaranteed to be authenticated by get\_current\_active\_user  
        user\_roles \= set(current\_user.get("roles", \[\]))  
        required\_roles\_set \= set(required\_roles)

        if not required\_roles\_set.intersection(user\_roles):  
            log \= logger.bind(user\_id=current\_user.get('id'), required=required\_roles, actual=list(user\_roles))  
            log.warning("Authorization failed due to missing required roles.")  
            \# Raise specific 403 Forbidden exception  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Access denied. Requires one of the following roles: {', '.join(required\_roles)}"  
            )  
        \# If check passes, return the user data for potential use in the endpoint  
        return current\_user  
    return role\_checker  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/agentos-pessoas/utils/auth.py \---

\--- START OF FILE AgentOS\_Fusion/fusion\_app/Dockerfile.frontend \---  
\`\`\`dockerfile  
\# fusion\_app/Dockerfile.frontend  
\# Stage 1: Build the Vue application  
FROM node:20-alpine as builder  
WORKDIR /app

\# Copy package files and install dependencies  
COPY package.json yarn.lock ./  
\# Use \--frozen-lockfile for reproducible builds  
RUN yarn install \--frozen-lockfile

\# Copy the rest of the application source code  
COPY . .

\# Build the application  
\# Vite uses environment variables prefixed with VITE\_  
\# Ensure Railway injects VITE\_API\_URL and VITE\_WEBSOCKET\_URL during build  
RUN yarn build

\# Stage 2: Serve application with Nginx  
FROM nginx:1.25-alpine

\# Copy the custom Nginx configuration  
COPY nginx.conf /etc/nginx/conf.d/default.conf

\# Copy the built application from the builder stage  
COPY \--from=builder /app/dist /usr/share/nginx/html

\# Optional: Add healthcheck for Nginx (Railway might have its own)  
\# HEALTHCHECK \--interval=5s \--timeout=3s CMD curl \--fail http://localhost:80 || exit 1

\# Expose port 80  
EXPOSE 80

\# Start Nginx and keep it in the foreground  
CMD \["nginx", "-g", "daemon off;"\]  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/fusion\_app/Dockerfile.frontend \---

\--- START OF FILE AgentOS\_Fusion/fusion\_app/nginx.conf \---  
\`\`\`nginx  
\# fusion\_app/nginx.conf  
\# Optimised Nginx config for SPA with API/WS proxy

\# Define upstream for backend for easier management (optional but good practice)  
\# Replace 'backend' with the actual service name in Railway if needed  
upstream backend\_api {  
    server backend:8000; \# Assumes backend listens on port 8000 internally  
}

server {  
    listen 80;  
    server\_name localhost; \# Domain managed by Railway

    \# Compression settings  
    gzip on;  
    gzip\_vary on;  
    gzip\_proxied any;  
    gzip\_comp\_level 6;  
    gzip\_types text/plain text/css application/json application/javascript application/x-javascript text/xml application/xml application/xml+rss text/javascript image/svg+xml;  
    gzip\_min\_length 1000; \# Don't gzip small files

    \# Root directory and index file  
    root /usr/share/nginx/html;  
    index index.html;

    \# Security Headers (optional but recommended)  
    \# add\_header X-Frame-Options "SAMEORIGIN" always;  
    \# add\_header X-Content-Type-Options "nosniff" always;  
    \# add\_header X-XSS-Protection "1; mode=block" always;  
    \# add\_header Referrer-Policy "strict-origin-when-cross-origin" always;  
    \# add\_header Content-Security-Policy "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self' wss://your-backend-domain.com https://your-backend-domain.com;" always; \# Adjust CSP

    \# Handle static assets with aggressive caching  
    location \~\* \\.(?:css|js|png|jpg|jpeg|gif|ico|svg|woff|woff2|ttf|eot)$ {  
        root /usr/share/nginx/html; \# Ensure root is set correctly  
        expires 1y;  
        add\_header Cache-Control "public, immutable";  
        access\_log off; \# Don't log access for static assets  
        log\_not\_found off; \# Don't log 404s for static assets  
        try\_files $uri \=404; \# Return 404 if static file not found  
    }

    \# Handle SPA routing (frontend routes)  
    location / {  
        try\_files $uri $uri/ /index.html;  
    }

    \# Proxy API requests to the backend  
    location /api/ {  
        proxy\_pass http://backend\_api; \# Use defined upstream

        proxy\_set\_header Host $host;  
        proxy\_set\_header X-Real-IP $remote\_addr;  
        proxy\_set\_header X-Forwarded-For $proxy\_add\_x\_forwarded\_for;  
        \# Use X-Forwarded-Proto from Railway if available, else fallback to $scheme  
        proxy\_set\_header X-Forwarded-Proto $http\_x\_forwarded\_proto;  
        \# Pass scheme if X-Forwarded-Proto is not set by upstream proxy  
        if ($http\_x\_forwarded\_proto \= "") {  
            set $my\_scheme $scheme;  
            proxy\_set\_header X-Forwarded-Proto $my\_scheme;  
        }

        \# Increase timeouts if needed for long API calls  
        proxy\_connect\_timeout 60s;  
        proxy\_read\_timeout 90s; \# Example: 90 seconds for API calls

        \# Standard HTTP proxy settings  
        proxy\_http\_version 1.1;  
        proxy\_set\_header Connection ""; \# Clear Connection header for HTTP/1.1 keep-alive to upstream  
    }

    \# Proxy WebSocket requests  
    location /ws/updates {  
        proxy\_pass http://backend\_api/ws/updates; \# Pass the full path to upstream

        \# Required headers for WebSocket upgrade  
        proxy\_http\_version 1.1;  
        proxy\_set\_header Upgrade $http\_upgrade;  
        proxy\_set\_header Connection "upgrade";

        \# Pass client identification headers  
        proxy\_set\_header Host $host;  
        proxy\_set\_header X-Real-IP $remote\_addr;  
        proxy\_set\_header X-Forwarded-For $proxy\_add\_x\_forwarded\_for;  
        proxy\_set\_header X-Forwarded-Proto $http\_x\_forwarded\_proto;  
         \# Pass scheme if X-Forwarded-Proto is not set by upstream proxy  
        if ($http\_x\_forwarded\_proto \= "") {  
            set $my\_scheme\_ws $scheme;  
            proxy\_set\_header X-Forwarded-Proto $my\_scheme\_ws;  
        }

        \# Increase timeout for long-lived WebSocket connections  
        proxy\_read\_timeout 86400s; \# 24 hours (adjust as needed)  
        proxy\_send\_timeout 86400s;

        \# Disable buffering for WebSockets  
        proxy\_buffering off;  
    }

    \# Deny access to hidden files  
    location \~ /\\. {  
        deny all;  
        access\_log off;  
        log\_not\_found off;  
    }

    \# Optional: Custom error pages  
    \# error\_page 500 502 503 504 /50x.html;  
    \# location \= /50x.html {  
    \#     root /usr/share/nginx/html;  
    \# }  
}  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/fusion\_app/nginx.conf \---

\--- START OF FILE AgentOS\_Fusion/fusion\_app/package.json \---  
\`\`\`json  
{  
  "name": "fusion\_app",  
  "version": "1.0.0",  
  "description": "Frontend for AgentOS Fusion (Vue)",  
  "scripts": {  
    "dev": "vite",  
    "build": "vue-tsc \--noEmit && vite build", \# Add type checking before build  
    "preview": "vite preview"  
  },  
  "dependencies": {  
    "vue": "^3.3.11"  
    \# Add other VUE dependencies here (e.g., vue-router, pinia, axios)  
    \# "axios": "^1.6.5",  
    \# "pinia": "^2.1.7",  
    \# "vue-router": "^4.2.5"  
  },  
  "devDependencies": {  
    "@types/node": "^20.10.5", \# Node types for config files  
    "@vitejs/plugin-vue": "^5.0.2", \# Use latest Vue plugin  
    "typescript": "^5.3.3", \# Use latest stable TypeScript  
    "vite": "^5.0.10", \# Use latest stable Vite  
    "vue-tsc": "^1.8.27" \# TypeScript checker for Vue SFCs  
    \# Add other dev dependencies  
    \# "tailwindcss": "^3.4.0",  
    \# "autoprefixer": "^10.4.16",  
    \# "postcss": "^8.4.32",  
    \# "eslint": "^8.56.0",  
    \# "eslint-plugin-vue": "^9.19.2",  
    \# "prettier": "^3.1.1"  
  },  
  "private": true  
}  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/fusion\_app/package.json \---

\--- START OF FILE AgentOS\_Fusion/fusion\_app/vite.config.ts \---  
\`\`\`typescript  
// fusion\_app/vite.config.ts  
import { defineConfig } from 'vite'  
import vue from '@vitejs/plugin-vue'  
import path from 'path' // Import path for resolving aliases

// https://vitejs.dev/config/  
export default defineConfig({  
  plugins: \[vue()\],  
  resolve: {  
    // Define aliases for easier imports  
    alias: {  
      '@': path.resolve(\_\_dirname, './src'),  
    },  
  },  
  server: {  
    host: '0.0.0.0', // Listen on all network interfaces for Docker/container access  
    port: 5173, // Default Vite dev server port  
    // Optional: Proxy API requests during local development  
    // Useful if backend runs on a different port locally and CORS isn't fully open  
    // proxy: {  
    //   // Proxy requests starting with /api to your local backend  
    //   '/api': {  
    //     target: 'http://localhost:8000', // Your promptos\_backend local URL  
    //     changeOrigin: true,  
    //     // secure: false, // Uncomment if backend uses self-signed cert locally  
    //     // rewrite: (path) \=\> path.replace(/^\\/api/, ''), // Only if backend doesn't expect /api prefix  
    //   },  
    //   // Proxy WebSocket connections starting with /ws  
    //   '/ws': {  
    //      target: 'ws://localhost:8000', // Your promptos\_backend local WebSocket URL  
    //      ws: true, // Enable WebSocket proxying  
    //   }  
    // }  
  },  
  build: {  
    outDir: 'dist', // Default output directory  
    // sourcemap: true, // Generate sourcemaps for easier production debugging (increases size)  
    // Optional: Configure chunk splitting, asset handling, etc.  
    // rollupOptions: {  
    //   output: {  
    //     manualChunks(id) {  
    //       if (id.includes('node\_modules')) {  
    //         return id.toString().split('node\_modules/')\[1\].split('/')\[0\].toString();  
    //       }  
    //     }  
    //   }  
    // }  
  }  
})  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/fusion\_app/vite.config.ts \---

\--- START OF FILE AgentOS\_Fusion/fusion\_app/.dockerignore \---  
\`\`\`  
\# fusion\_app/.dockerignore  
\# Ignore node\_modules, build artifacts, env files, logs, IDE/OS files etc.

\# Node  
node\_modules  
npm-debug.log\*  
yarn-debug.log\*  
yarn-error.log\*

\# Build output  
dist  
build  
.output  
.nuxt  
out

\# Env files  
.env  
.env.\*  
\!.env.example

\# OS / IDE generated files  
.DS\_Store  
Thumbs.db  
.idea  
.vscode  
\*.suo  
\*.user  
\*.userosscache  
\*.sln.docstates

\# Git / Version control  
.git  
.gitignore  
.gitattributes  
.svn  
.hg

\# Test / Coverage reports  
coverage  
.nyc\_output  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/fusion\_app/.dockerignore \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/api/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/endpoints/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/auth.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/endpoints/auth.py  
from fastapi import APIRouter, Depends, HTTPException, status, Response  
from fastapi.security import OAuth2PasswordRequestForm  
from datetime import timedelta  
from typing import Annotated \# For Python 3.9+ type hints

from app.core.security import (  
    authenticate\_user, create\_access\_token, CurrentUser, UserPublic,  
    InactiveUserException, CredentialsException  
)  
from app.main import limiter \# Assuming limiter is configured in main.py  
from app.core.csrf\_utils import generate\_csrf\_token, set\_csrf\_cookie \# Import CSRF utils  
from app.core.logging\_config import logger

router \= APIRouter()

\# Define response model for successful login  
class LoginResponse(BaseModel):  
    access\_token: str  
    token\_type: str \= "bearer"  
    csrf\_token: str \# Include CSRF token in response body

@router.post(  
    "/login",  
    response\_model=LoginResponse,  
    summary="Authenticate user and get JWT and CSRF tokens",  
    \# Apply rate limiting to login endpoint  
    dependencies=\[Depends(limiter.limit("10/minute"))\]  
)  
async def login\_for\_access\_token(  
    response: Response, \# Inject Response object to set cookies  
    form\_data: Annotated\[OAuth2PasswordRequestForm, Depends()\]  
):  
    """  
    Authenticates user with username and password (form data).  
    Returns JWT access token and sets CSRF cookie upon success.  
    """  
    log \= logger.bind(username=form\_data.username)  
    log.info("Login attempt received.")  
    \# Authenticate user \- returns UserInDB object or None/raises  
    user \= await authenticate\_user(form\_data.username, form\_data.password)

    if not user:  
        log.warning("Login failed: Invalid credentials provided.")  
        \# Use the specific exception for clarity  
        raise CredentialsException \# Raises 401

    \# Check if authenticate\_user signaled inactive user (by returning UserInDB with is\_active=False)  
    if not user.is\_active:  
         log.warning("Login failed: User account is inactive.")  
         raise InactiveUserException \# Raises 403

    \# User is valid and active, create tokens  
    access\_token\_expires \= timedelta(minutes=settings.ACCESS\_TOKEN\_EXPIRE\_MINUTES)  
    access\_token \= create\_access\_token(  
        data={"sub": user.username, "roles": user.roles}, \# Include username as subject and roles  
        expires\_delta=access\_token\_expires  
    )

    \# Generate and set CSRF token in HttpOnly cookie  
    csrf\_token \= generate\_csrf\_token()  
    set\_csrf\_cookie(response, csrf\_token)

    log.success("Login successful, tokens issued.")  
    \# Return access token and CSRF token in response body  
    return LoginResponse(access\_token=access\_token, csrf\_token=csrf\_token)

@router.get(  
    "/me",  
    response\_model=UserPublic,  
    summary="Get current authenticated user's details"  
)  
async def read\_users\_me(current\_user: CurrentUser):  
    """  
    Returns the public profile information of the currently authenticated user.  
    Requires a valid JWT Bearer token.  
    """  
    \# The CurrentUser dependency already fetches and validates the user  
    logger.info(f"Returning profile for authenticated user: {current\_user.username}")  
    return current\_user

\# TODO: Add endpoints for token refresh, password reset, user registration if needed.

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/auth.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/files.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/endpoints/files.py  
from fastapi import (  
    APIRouter, Depends, HTTPException, UploadFile, File, Form, Path as FastApiPath, Response  
)  
from fastapi.responses import FileResponse, JSONResponse  
from typing import List, Annotated \# Import Annotated  
import mimetypes \# For guessing content type  
from starlette import status

from app.services.file\_service import FileService  
\# Import correct CurrentUser dependency and security exceptions  
from app.core.security import CurrentUser, UserPublic, ForbiddenException, CredentialsException  
\# Import file operation exceptions  
from app.core.exceptions import (  
    QuotaExceededError, PathTraversalError, InvalidFileNameError, FileOperationError  
)  
\# Import CSRF protection dependency  
from app.core.csrf\_utils import verify\_csrf\_token  
from app.models.file\_models import FileInfo, GenerateFileRequest, ArchiveRequest, QuotaInfo  
from app.core.logging\_config import logger

router \= APIRouter()

\# Dependency function to get the service instance  
def get\_file\_service():  
    \# In a real app, manage service instances better (e.g., context manager, global factory)  
    return FileService()

\# Common dependency for CSRF verification on state-changing endpoints  
CSRFProtected \= Depends(verify\_csrf\_token)

@router.post(  
    "/upload",  
    response\_model=FileInfo,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Upload a file",  
    dependencies=\[CSRFProtected\] \# Apply CSRF protection  
)  
async def upload\_file(  
    currentUser: CurrentUser, \# Use Annotated CurrentUser  
    file: UploadFile \= File(..., description="The file to upload."),  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends() \# Use Annotated for service  
):  
    """  
    Uploads a file to the user's storage space.  
    Checks against maximum upload size and user quota.  
    Requires valid JWT and CSRF token.  
    """  
    user\_id \= currentUser.user\_id \# Get ID from the validated UserPublic model  
    log \= logger.bind(user\_id=user\_id, client\_filename=file.filename)  
    try:  
        saved\_path \= await service.save\_uploaded\_file(user\_id, file)  
        stat\_result \= await asyncio.to\_thread(saved\_path.stat) \# Run stat in thread  
        content\_type, \_ \= mimetypes.guess\_type(saved\_path)  
        return FileInfo(  
            name=saved\_path.name,  
            size\_bytes=stat\_result.st\_size,  
            modified\_at=datetime.fromtimestamp(stat\_result.st\_mtime, tz=timezone.utc),  
            content\_type=content\_type  
        )  
    except (InvalidFileNameError, PathTraversalError) as e:  
        log.warning(f"Upload failed due to invalid name/path: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except QuotaExceededError as e:  
        log.warning(f"Upload failed due to quota: {e}")  
        raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail=str(e))  
    except FileOperationError as e:  
        log.error(f"Upload failed due to file operation error: {e}")  
        if "maximum allowed upload size" in str(e):  
             raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail=str(e))  
        else:  
             raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail=f"Could not save file: {e}")  
    except Exception as e:  
        log.exception("Unexpected error during file upload.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred during upload.")

@router.get(  
    "/",  
    response\_model=List\[FileInfo\],  
    summary="List user's files"  
)  
async def list\_user\_files(  
    currentUser: CurrentUser,  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """Retrieves a list of files in the user's storage space."""  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id)  
    try:  
        files \= await service.list\_files(user\_id)  
        \# Add content type guessing here if desired  
        for f\_info in files:  
             f\_info.content\_type, \_ \= mimetypes.guess\_type(f\_info.name)  
        return files  
    except FileOperationError as e:  
        log.error(f"Failed to list files: {e}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail=str(e))  
    except Exception as e:  
        log.exception("Unexpected error listing files.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred.")

@router.get(  
    "/download/{filename:path}",  
    response\_class=FileResponse,  
    summary="Download a file"  
)  
async def download\_file(  
    currentUser: CurrentUser,  
    filename: str \= FastApiPath(..., description="The name of the file to download."),  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """Downloads a specific file belonging to the user."""  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id, filename=filename)  
    try:  
        safe\_path \= await service.get\_file\_path(user\_id, filename) \# Handles validation and existence check  
        content\_type, encoding \= mimetypes.guess\_type(safe\_path)  
        headers \= {}  
        if encoding:  
             headers\['Content-Encoding'\] \= encoding

        return FileResponse(  
            path=safe\_path,  
            filename=safe\_path.name, \# Send only the base name back to client  
            media\_type=content\_type or 'application/octet-stream',  
            headers=headers  
        )  
    except (InvalidFileNameError, PathTraversalError) as e:  
        log.warning(f"Download rejected due to invalid name/path: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except FileNotFoundError as e:  
        log.warning(f"Download failed, file not found: {e}")  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail=str(e))  
    except Exception as e:  
        log.exception("Unexpected error during file download.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred during download.")

@router.delete(  
    "/{filename:path}",  
    status\_code=status.HTTP\_204\_NO\_CONTENT,  
    summary="Delete a file",  
    dependencies=\[CSRFProtected\] \# Apply CSRF protection  
)  
async def delete\_user\_file(  
    currentUser: CurrentUser,  
    filename: str \= FastApiPath(..., description="The name of the file to delete."),  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """Deletes a specific file belonging to the user."""  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id, filename=filename)  
    try:  
        deleted \= await service.delete\_file(user\_id, filename)  
        if not deleted:  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail=f"File '{filename}' not found.")  
        \# Return 204 No Content (FastAPI handles this automatically for None return)  
        return Response(status\_code=status.HTTP\_204\_NO\_CONTENT)  
    except (InvalidFileNameError, PathTraversalError) as e:  
        log.warning(f"Deletion rejected due to invalid name/path: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except FileOperationError as e:  
        log.error(f"Deletion failed due to file operation error: {e}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail=f"Could not delete file: {e}")  
    except Exception as e:  
        log.exception("Unexpected error during file deletion.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred during deletion.")

@router.post(  
    "/generate",  
    response\_model=FileInfo,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Generate a file from content",  
    dependencies=\[CSRFProtected\] \# Apply CSRF protection  
)  
async def generate\_file\_endpoint(  
    currentUser: CurrentUser,  
    request: GenerateFileRequest, \# Request body  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """Generates a file with the provided content in the user's storage."""  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id, filename=request.filename)  
    try:  
        generated\_path \= await service.generate\_file(user\_id, request.filename, request.content)  
        stat\_result \= await asyncio.to\_thread(generated\_path.stat)  
        content\_type, \_ \= mimetypes.guess\_type(generated\_path)  
        return FileInfo(  
            name=generated\_path.name,  
            size\_bytes=stat\_result.st\_size,  
            modified\_at=datetime.fromtimestamp(stat\_result.st\_mtime, tz=timezone.utc),  
            content\_type=content\_type  
        )  
    except (InvalidFileNameError, PathTraversalError) as e:  
        log.warning(f"Generation failed due to invalid name/path: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except QuotaExceededError as e:  
        log.warning(f"Generation failed due to quota: {e}")  
        raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail=str(e))  
    except FileOperationError as e:  
        log.error(f"Generation failed due to file operation error: {e}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail=f"Could not generate file: {e}")  
    except Exception as e:  
        log.exception("Unexpected error during file generation.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred during generation.")

@router.post(  
    "/extract/{zip\_filename:path}",  
    response\_model=List\[str\],  
    summary="Extract a zip archive",  
    dependencies=\[CSRFProtected\] \# Apply CSRF protection  
)  
async def extract\_zip\_archive(  
    currentUser: CurrentUser,  
    zip\_filename: str \= FastApiPath(..., description="The name of the zip file to extract."),  
    target\_subdir: Optional\[str\] \= Form(None, description="Optional subdirectory name within the user's space to extract into."), \# Use Form for optional field  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """  
    Extracts the contents of a zip file located in the user's storage.  
    Checks quota based on uncompressed size before extraction.  
    """  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id, zip\_filename=zip\_filename, target\_subdir=target\_subdir)  
    try:  
        extracted\_files \= await service.extract\_zip(user\_id, zip\_filename, target\_subdir)  
        return extracted\_files  
    except (InvalidFileNameError, PathTraversalError) as e:  
        log.warning(f"Extraction failed due to invalid name/path: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except FileNotFoundError as e:  
        log.warning(f"Extraction failed, zip file not found: {e}")  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail=str(e))  
    except QuotaExceededError as e:  
        log.warning(f"Extraction failed due to quota: {e}")  
        raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail=str(e))  
    except FileOperationError as e: \# Includes BadZipFile etc.  
        log.error(f"Extraction failed due to file operation error: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=f"Failed to extract archive: {e}") \# Likely user error (bad zip)  
    except Exception as e:  
        log.exception("Unexpected error during zip extraction.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred during extraction.")

@router.post(  
    "/archive",  
    response\_model=FileInfo,  
    summary="Create a zip archive",  
    dependencies=\[CSRFProtected\] \# Apply CSRF protection  
)  
async def create\_zip\_archive(  
    currentUser: CurrentUser,  
    request: ArchiveRequest, \# Request body  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """Creates a zip archive containing specified files from the user's storage."""  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id, archive\_filename=request.archive\_filename)  
    try:  
        archive\_path \= await service.create\_zip(user\_id, request.archive\_filename, request.filenames\_to\_include)  
        stat\_result \= await asyncio.to\_thread(archive\_path.stat)  
        content\_type, \_ \= mimetypes.guess\_type(archive\_path)  
        return FileInfo(  
            name=archive\_path.name,  
            size\_bytes=stat\_result.st\_size,  
            modified\_at=datetime.fromtimestamp(stat\_result.st\_mtime, tz=timezone.utc),  
            content\_type=content\_type \# Should be application/zip  
        )  
    except (InvalidFileNameError, PathTraversalError, ValueError) as e:  
        log.warning(f"Archiving failed due to invalid name/path/input: {e}")  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except FileNotFoundError as e: \# If one of the files\_to\_include is not found  
        log.warning(f"Archiving failed, input file not found: {e}")  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail=str(e))  
    except QuotaExceededError as e:  
        log.warning(f"Archiving failed due to quota estimate: {e}")  
        raise HTTPException(status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE, detail=str(e))  
    except FileOperationError as e:  
        log.error(f"Archiving failed due to file operation error: {e}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail=f"Could not create archive: {e}")  
    except Exception as e:  
        log.exception("Unexpected error during zip creation.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred during archiving.")

@router.get(  
    "/quota",  
    response\_model=QuotaInfo,  
    summary="Get user's storage quota usage"  
)  
async def get\_user\_quota(  
    currentUser: CurrentUser,  
    service: Annotated\[FileService, Depends(get\_file\_service)\] \= Depends()  
):  
    """Retrieves the user's current storage usage and quota."""  
    user\_id \= currentUser.user\_id  
    log \= logger.bind(user\_id=user\_id)  
    try:  
        used, quota \= await service.get\_quota\_usage(user\_id)  
        remaining \= max(0, quota \- used) \# Ensure remaining is not negative  
        percentage \= (used / quota \* 100\) if quota \> 0 else 0  
        return QuotaInfo(  
            used\_bytes=used,  
            quota\_bytes=quota,  
            remaining\_bytes=remaining,  
            percentage\_used=round(percentage, 2\)  
        )  
    except FileOperationError as e: \# Catch errors from get\_quota\_usage  
        log.error(f"Failed to get quota usage: {e}")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail=str(e))  
    except Exception as e:  
        log.exception("Unexpected error getting quota.")  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="An unexpected error occurred getting quota.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/files.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/websocket\_endpoints.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/endpoints/websocket\_endpoints.py  
from fastapi import (  
    APIRouter, WebSocket, WebSocketDisconnect, Depends, Query, HTTPException, status  
)  
from typing import Annotated \# Use Annotated for Depends with type hints  
from app.websocket.connection\_manager import manager \# Import your connection manager  
from app.core.security import decode\_access\_token, TokenPayload, CredentialsException \# Import JWT decoding  
from app.core.logging\_config import logger

router \= APIRouter()

async def get\_current\_user\_ws(  
    websocket: WebSocket,  
    token: Annotated\[str | None, Query()\] \= None \# Get token from query param ?token=...  
) \-\> TokenPayload:  
    """Dependency to authenticate WebSocket connection using JWT from query param."""  
    if token is None:  
        logger.warning("WebSocket connection attempt without token.")  
        await websocket.close(code=status.WS\_1008\_POLICY\_VIOLATION, reason="Missing authentication token")  
        raise WebSocketDisconnect("Missing authentication token") \# Ensure endpoint terminates

    try:  
        token\_data \= decode\_access\_token(token)  
        logger.info(f"WebSocket authenticated for user: {token\_data.sub}")  
        return token\_data  
    except HTTPException as e: \# Catches CredentialsException, ExpiredTokenException  
        logger.warning(f"WebSocket authentication failed: {e.detail}")  
        await websocket.close(code=status.WS\_1008\_POLICY\_VIOLATION, reason=f"Authentication failed: {e.detail}")  
        raise WebSocketDisconnect(f"Authentication failed: {e.detail}")

@router.websocket("/updates") \# Path should align with Nginx proxy  
async def websocket\_endpoint(  
    websocket: WebSocket,  
    token\_data: Annotated\[TokenPayload, Depends(get\_current\_user\_ws)\] \# Use dependency for auth  
):  
    """  
    Handles WebSocket connections for real-time updates.  
    Authenticates using a JWT passed as the 'token' query parameter.  
    Example URL: wss://yourdomain.com/api/v1/ws/updates?token=your\_jwt\_token  
    """  
    \# User is authenticated by the dependency if code reaches here  
    user\_id \= token\_data.sub \# Or another unique identifier from token/DB lookup  
    client\_id \= f"user:{user\_id}" \# Example client ID

    log \= logger.bind(websocket\_client\_id=client\_id)  
    await manager.connect(client\_id, websocket)  
    log.info("WebSocket connection established and user authenticated.")

    try:  
        \# Send initial confirmation or status update  
        await websocket.send\_json({"type": "status", "payload": {"status": "connected", "user\_id": user\_id}})

        \# Loop to receive messages (optional, depends on use case)  
        while True:  
            \# If you expect messages FROM the client:  
            try:  
                 data \= await websocket.receive\_text() \# Or receive\_json()  
                 log.debug(f"Received message: {data}")  
                 \# Process received message here...  
                 \# Example: Echo back  
                 \# await websocket.send\_json({"type": "echo", "payload": data})

            except WebSocketDisconnect as e:  
                 \# Handle client disconnect gracefully  
                 log.info(f"Client disconnected cleanly. Code: {e.code}, Reason: {e.reason}")  
                 break \# Exit the loop  
            except Exception as e:  
                 \# Handle other receive errors  
                 log.exception("Error receiving message from WebSocket client.")  
                 \# Optionally send an error message before closing or breaking  
                 \# await websocket.send\_json({"type": "error", "payload": "Processing error"})  
                 break \# Exit loop on error

    except WebSocketDisconnect as e:  
        \# Catch disconnects that happen outside the receive loop (e.g., during connect/send)  
        log.info(f"WebSocket disconnected outside receive loop. Code: {e.code}, Reason: {e.reason}")  
    except Exception as e:  
        \# Catch unexpected errors during the WebSocket lifecycle  
        log.exception("Unexpected error during WebSocket handling.")  
        \# Ensure connection is attempted to close on server error  
        try:  
             await websocket.close(code=status.WS\_1011\_INTERNAL\_ERROR, reason="Internal server error")  
        except Exception:  
             pass \# Ignore errors during close attempt after another error  
    finally:  
        \# Always ensure disconnection from the manager on exit  
        manager.disconnect(client\_id)  
        log.info("WebSocket connection cleanup complete.")

\# Placeholder for listener logic \- move to listeners.py if it exists  
\# async def start\_redis\_command\_listener(redis\_client): logger.info("Redis listener started (placeholder)")  
\# async def stop\_redis\_command\_listener(): logger.info("Redis listener stopped (placeholder)")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/websocket\_endpoints.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/api.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/api.py  
from fastapi import APIRouter

\# Import endpoint routers  
from app.api.v1.endpoints import auth  
from app.api.v1.endpoints import files  
from app.api.v1.endpoints import websocket\_endpoints  
\# Import other v1 endpoint routers here if they exist  
\# from app.api.v1.endpoints import admin\_panel, agent\_interactions, ...

api\_router \= APIRouter()

\# Include routers with appropriate prefixes and tags  
api\_router.include\_router(auth.router, prefix="/auth", tags=\["Authentication"\])  
api\_router.include\_router(files.router, prefix="/files", tags=\["File Management"\])  
api\_router.include\_router(websocket\_endpoints.router, prefix="/ws", tags=\["WebSocket"\])  
\# Include other routers  
\# api\_router.include\_router(admin\_panel.router, prefix="/admin", tags=\["Admin"\])  
\# api\_router.include\_router(agent\_interactions.router, prefix="/agents", tags=\["Agents"\])

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/api.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/core/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/core/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/core/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/core/csrf\_utils.py \---  
\`\`\`python  
\# promptos\_backend/app/core/csrf\_utils.py  
import secrets  
from fastapi import Request, Response, HTTPException, status  
from app.core.config import settings \# Use settings for cookie parameters  
from app.core.logging\_config import logger \# Use configured logger

CSRF\_COOKIE\_NAME \= "csrftoken"  
CSRF\_HEADER\_NAME \= "X-CSRF-Token"  
\# Get settings from config, with fallbacks just in case  
CSRF\_COOKIE\_SAMESITE \= getattr(settings, "CSRF\_COOKIE\_SAMESITE", "lax")  
\# Important: Set CSRF\_COOKIE\_SECURE=False in .env only for local HTTP development  
CSRF\_COOKIE\_SECURE \= getattr(settings, "CSRF\_COOKIE\_SECURE", True)  
CSRF\_COOKIE\_HTTPONLY \= getattr(settings, "CSRF\_COOKIE\_HTTPONLY", True) \# Keep True  
CSRF\_TOKEN\_BYTES\_LENGTH \= 32

def generate\_csrf\_token() \-\> str:  
    """Generates a secure URL-safe CSRF token."""  
    return secrets.token\_urlsafe(CSRF\_TOKEN\_BYTES\_LENGTH)

def set\_csrf\_cookie(response: Response, token: str):  
    """Sets the CSRF token in an HttpOnly cookie."""  
    response.set\_cookie(  
        key=CSRF\_COOKIE\_NAME,  
        value=token,  
        httponly=CSRF\_COOKIE\_HTTPONLY,  
        samesite=CSRF\_COOKIE\_SAMESITE,  
        secure=CSRF\_COOKIE\_SECURE,  
        \# max\_age=settings.ACCESS\_TOKEN\_EXPIRE\_MINUTES \* 60, \# Optional: Tie to JWT expiry  
        path="/" \# Cookie accessible for all paths  
    )  
    logger.debug("CSRF cookie set.")

async def verify\_csrf\_token(request: Request):  
    """  
    Dependency to verify CSRF token for state-changing methods.  
    Raises HTTPException if verification fails.  
    """  
    \# Only perform CSRF check on state-changing HTTP methods  
    if request.method not in ("POST", "PUT", "DELETE", "PATCH"):  
        logger.debug(f"Skipping CSRF check for safe method: {request.method}")  
        return

    log \= logger.bind(url=str(request.url), method=request.method)  
    try:  
        csrf\_cookie \= request.cookies.get(CSRF\_COOKIE\_NAME)  
        csrf\_header \= request.headers.get(CSRF\_HEADER\_NAME)

        if not csrf\_cookie:  
            log.warning("CSRF verification failed: Missing CSRF cookie.")  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail="CSRF protection failure: Cookie missing." \# Slightly more informative  
            )  
        if not csrf\_header:  
             log.warning("CSRF verification failed: Missing CSRF header.")  
             raise HTTPException(  
                 status\_code=status.HTTP\_403\_FORBIDDEN,  
                 detail="CSRF protection failure: Header missing."  
             )

        \# Use secrets.compare\_digest for timing attack resistance  
        if not secrets.compare\_digest(csrf\_cookie, csrf\_header):  
            log.warning("CSRF verification failed: Token mismatch.")  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail="CSRF protection failure: Token mismatch."  
            )

        log.debug("CSRF token verified successfully.")

    except HTTPException as e:  
        \# Re-raise known HTTP errors  
        raise e  
    except Exception as e:  
        \# Catch unexpected errors during verification  
        log.exception("Unexpected error during CSRF verification.")  
        raise HTTPException(  
            status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR,  
            detail="Internal server error during CSRF verification."  
        )  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/core/csrf\_utils.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/core/exceptions.py \---  
\`\`\`python  
\# promptos\_backend/app/core/exceptions.py

\# File System Related Errors  
class QuotaExceededError(Exception):  
    """Raised when an operation would exceed the user's storage quota."""  
    def \_\_init\_\_(self, user\_id: str, needed: int, remaining: int):  
        self.user\_id \= user\_id  
        self.needed \= needed  
        self.remaining \= remaining  
        super().\_\_init\_\_(f"User {user\_id} quota exceeded. Needs {needed} bytes, only {remaining} bytes remaining.")

class PathTraversalError(ValueError):  
    """Raised when a potentially unsafe path is detected."""  
    def \_\_init\_\_(self, user\_id: str, path: str):  
        self.user\_id \= user\_id  
        self.path \= path  
        super().\_\_init\_\_(f"Potential path traversal detected for user {user\_id}, path: {path}")

class InvalidFileNameError(ValueError):  
    """Raised when a filename is invalid or does not match the required pattern."""  
    def \_\_init\_\_(self, filename: str, reason: str):  
        self.filename \= filename  
        self.reason \= reason  
        super().\_\_init\_\_(f"Invalid filename: '{filename}'. Reason: {reason}")

class FileOperationError(IOError):  
    """Generic error for file operations (read, write, delete, zip)."""  
    pass

\# Add other custom exceptions if needed for specific domains  
\# class ToolRegistryError(KeyError): ...  
\# class MemoryAccessError(Exception): ...  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/core/exceptions.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/db/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/db/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/db/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/models/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/models/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/models/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/services/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/services/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/services/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/services/memory\_resolver.py \---  
\`\`\`python  
\# promptos\_backend/app/services/memory\_resolver.py  
from loguru import logger  
from typing import List, Dict, Any, Optional, Type  
from pydantic import BaseModel, Field \# Import pydantic  
from datetime import datetime, timezone \# Import datetime

\# Use configured clients/settings  
from app.core.redis\_client import get\_redis\_client, redis  
from app.db.mongo\_client import get\_database  
from app.core.config import settings  
\# Import relevant schemas (define if not elsewhere)  
\# from app.db.schemas import WhatsAppMessageDoc as ChatMessage \# Example Alias

\# Placeholder for ChatMessage schema if not defined elsewhere  
class ChatMessage(BaseModel):  
     role: str  
     content: str  
     timestamp: datetime \= Field(default\_factory=lambda: datetime.now(timezone.utc))  
     \# Add other fields as needed (e.g., message\_id, metadata)

class MemoryResolver:  
    """  
    Handles retrieval and storage of chat history, using Redis for short-term  
    cache and MongoDB for long-term persistence and vector search.

    ESBOÇO / SKETCH \- Requires full implementation and error handling.  
    """  
    def \_\_init\_\_(self, chat\_id: str, user\_id: str | None \= None):  
        if not chat\_id:  
            raise ValueError("chat\_id cannot be empty for MemoryResolver")  
        self.chat\_id \= chat\_id  
        self.user\_id \= user\_id  
        self.redis\_key \= f"chat:{self.chat\_id}:history"  
        \# Make cache size configurable?  
        self.max\_redis\_history \= settings.REDIS\_MAX\_HISTORY if hasattr(settings, 'REDIS\_MAX\_HISTORY') else 20

        self.\_redis: Optional\[redis.Redis\] \= None  
        self.\_db: Optional\[Any\] \= None \# Use correct Mongo DB type hint if available  
        self.\_message\_collection: Optional\[Any\] \= None \# Use correct Mongo Collection type hint

        \# Get logger and bind context  
        self.log \= logger.bind(chat\_id=self.chat\_id, user\_id=self.user\_id or "N/A")

    async def \_lazy\_init\_clients(self):  
        """Initializes clients on first use to avoid issues during import."""  
        if self.\_redis is None:  
            try:  
                self.\_redis \= get\_redis\_client()  
            except RuntimeError:  
                 self.log.error("MemoryResolver: Could not get Redis client.")  
                 self.\_redis \= None \# Ensure it stays None if connection fails

        if self.\_db is None:  
            try:  
                self.\_db \= get\_database()  
                self.\_message\_collection \= self.\_db\["chat\_messages"\] \# Adjust collection name  
            except RuntimeError:  
                 self.log.error("MemoryResolver: Could not get Mongo client.")  
                 self.\_db \= None  
                 self.\_message\_collection \= None

    async def \_get\_from\_redis(self) \-\> Optional\[List\[ChatMessage\]\]:  
        """Attempts to retrieve recent history from Redis cache."""  
        await self.\_lazy\_init\_clients()  
        if not self.\_redis: return None

        try:  
            \# Get the latest N messages (Redis stores newest first with LPUSH)  
            raw\_history \= await self.\_redis.lrange(self.redis\_key, 0, self.max\_redis\_history \- 1\)  
            if not raw\_history:  
                 self.log.debug("No history found in Redis cache.")  
                 return None

            history: List\[ChatMessage\] \= \[\]  
            for item in raw\_history:  
                 try:  
                     \# Assume messages stored as JSON strings  
                     data \= json.loads(item)  
                     history.append(ChatMessage.model\_validate(data)) \# Validate with Pydantic v2  
                 except (json.JSONDecodeError, TypeError, ValidationError) as parse\_error:  
                      self.log.error(f"Failed to parse message from Redis cache: '{item\[:100\]}...', Error: {parse\_error}")  
                      \# Decide: skip message, clear cache, or return partial history? Skip for now.  
            \# Redis LPUSH adds to the left (newest), so reverse to get chronological order  
            history.reverse()  
            self.log.debug(f"Retrieved {len(history)} messages from Redis cache.")  
            return history  
        except Exception as e:  
            self.log.exception(f"Error getting history from Redis: {e}")  
            return None

    async def \_get\_from\_mongo(self, limit: int) \-\> Optional\[List\[ChatMessage\]\]:  
        """Fetches recent history from MongoDB as a fallback."""  
        await self.\_lazy\_init\_clients()  
        if not self.\_message\_collection: return None

        self.log.warning("Fetching history from MongoDB (Redis fallback or cache miss).")  
        try:  
            \# Query MongoDB for messages related to this chat\_id, sorted by timestamp descending  
            cursor \= self.\_message\_collection.find(  
                {"chat\_id": self.chat\_id} \# Ensure messages have chat\_id field  
            ).sort("timestamp", \-1).limit(limit) \# Use 'timestamp' or 'createdAt' field  
            mongo\_docs \= await cursor.to\_list(length=limit)

            history: List\[ChatMessage\] \= \[\]  
            for doc in mongo\_docs:  
                try:  
                     \# Map MongoDB doc to ChatMessage Pydantic model  
                     \# Need to handle \_id mapping if ChatMessage expects 'id'  
                     doc\['id'\] \= str(doc.pop('\_id', None)) \# Example \_id handling  
                     history.append(ChatMessage.model\_validate(doc))  
                except (ValidationError, TypeError) as map\_error:  
                     self.log.error(f"Failed to map message from MongoDB: {doc}, Error: {map\_error}")

            \# Results are newest first due to sort, reverse for chronological order  
            history.reverse()  
            self.log.debug(f"Retrieved {len(history)} messages from MongoDB.")  
            return history  
        except Exception as e:  
             self.log.exception(f"Error getting history from MongoDB: {e}")  
             return None

    async def get\_history(self, limit: int \= 10\) \-\> List\[ChatMessage\]:  
        """  
        Gets recent chat history up to the specified limit.  
        Tries Redis cache first, falls back to MongoDB.  
        Returns messages in chronological order (oldest first).  
        """  
        if limit \<= 0: return \[\]  
        self.log.debug(f"Getting chat history (limit: {limit}).")

        \# Try Redis first  
        redis\_history \= await self.\_get\_from\_redis()  
        if redis\_history is not None:  
             \# Return the latest 'limit' messages from the cached history  
             return redis\_history\[-limit:\] \# Get the last 'limit' elements

        \# Fallback to MongoDB if Redis fails or cache empty  
        mongo\_history \= await self.\_get\_from\_mongo(limit=limit) \# Fetch limit directly  
        if mongo\_history:  
             \# Optional: Repopulate Redis cache after fetching from Mongo  
             \# Consider potential race conditions if multiple requests do this  
             \# await self.\_repopulate\_redis\_cache(mongo\_history)  
             return mongo\_history \# Already limited and in correct order  
        else:  
            \# If Mongo also fails or has no history  
            self.log.warning("No chat history found in Redis or MongoDB.")  
            return \[\]

    async def add\_message(self, message: ChatMessage):  
        """Adds a message to long-term (MongoDB) and short-term (Redis) storage."""  
        await self.\_lazy\_init\_clients()  
        self.log.debug(f"Adding message from role {message.role}. Content: '{message.content\[:50\]}...'")

        \# 1\. Add to MongoDB (Persistent storage) \- Do this FIRST  
        mongo\_success \= False  
        if self.\_message\_collection:  
            try:  
                 \# Add chat\_id and potentially user\_id before inserting  
                 message\_doc \= message.model\_dump() \# Pydantic v2  
                 message\_doc\['chat\_id'\] \= self.chat\_id  
                 if self.user\_id: message\_doc\['user\_id'\] \= self.user\_id  
                 \# Ensure timestamp exists  
                 if 'timestamp' not in message\_doc:  
                     message\_doc\['timestamp'\] \= datetime.now(timezone.utc)

                 \# TODO: Handle potential embedding generation here if needed before insert  
                 \# if settings.STORE\_AGENT\_EMBEDDINGS: ...

                 result \= await self.\_message\_collection.insert\_one(message\_doc)  
                 self.log.debug(f"Message added to MongoDB with ID: {result.inserted\_id}")  
                 mongo\_success \= True  
            except Exception as e:  
                 self.log.exception("Failed to add message to MongoDB.")  
                 \# Decide on error handling: raise? log only?  
                 \# If MongoDB fails, should we still cache in Redis? Probably not.  
                 \# raise MemoryAccessError("Failed to persist message to long-term storage") from e  
                 return \# Exit early if persistence fails  
        else:  
             self.log.error("Cannot add message to MongoDB \- connection not available.")  
             \# raise MemoryAccessError("Long-term storage connection unavailable.")  
             return \# Exit early

        \# 2\. Add to Redis cache (only if Mongo succeeded)  
        if mongo\_success and self.\_redis:  
            try:  
                \# Store as JSON string  
                \# Use model\_dump\_json which handles datetime correctly  
                message\_json \= message.model\_dump\_json()  
                pipe \= self.\_redis.pipeline()  
                pipe.lpush(self.redis\_key, message\_json) \# Add to the left (newest)  
                pipe.ltrim(self.redis\_key, 0, self.max\_redis\_history \- 1\) \# Keep list capped  
                \# Optional: Set an expiry on the Redis key?  
                \# pipe.expire(self.redis\_key, timedelta(days=1)) \# Example: Expire cache after 1 day  
                await pipe.execute()  
                self.log.debug("Message added to Redis cache.")  
            except Exception as e:  
                self.log.exception("Failed to add message to Redis cache (MongoDB save was successful).")  
                \# Log the error, but don't raise, as the primary store succeeded.

    async def \_repopulate\_redis\_cache(self, history: List\[ChatMessage\]):  
         """Helper to rebuild the Redis cache from a list of messages."""  
         await self.\_lazy\_init\_clients()  
         if not self.\_redis or not history: return

         self.log.info(f"Attempting to repopulate Redis cache for chat {self.chat\_id} with {len(history)} messages.")  
         try:  
             pipe \= self.\_redis.pipeline()  
             pipe.delete(self.redis\_key) \# Clear existing cache first  
             \# Add messages in reverse order (oldest first) so newest ends up at index 0 after LPUSH  
             for message in reversed(history\[-self.max\_redis\_history:\]): \# Only cache the most recent ones  
                 message\_json \= message.model\_dump\_json()  
                 pipe.lpush(self.redis\_key, message\_json)  
             \# Optional: Trim again just in case and set expiry  
             pipe.ltrim(self.redis\_key, 0, self.max\_redis\_history \- 1\)  
             \# pipe.expire(self.redis\_key, timedelta(days=1))  
             await pipe.execute()  
             self.log.info("Redis cache repopulated.")  
         except Exception as e:  
             self.log.exception("Failed to repopulate Redis cache.")

    async def get\_relevant\_long\_term\_memory(self, query\_embedding: List\[float\], k: int \= 3\) \-\> List\[ChatMessage\]:  
         """Retrieves relevant messages from MongoDB using vector search."""  
         await self.\_lazy\_init\_clients()  
         if not self.\_message\_collection or not settings.USE\_ATLAS\_VECTOR\_SEARCH:  
             self.log.debug("Vector search disabled or DB unavailable.")  
             return \[\]

         self.log.debug(f"Querying vector store (k={k}, index={settings.ATLAS\_VECTOR\_INDEX\_NAME})")  
         try:  
             \# Construct the Atlas Vector Search aggregation pipeline  
             \# This assumes messages are in self.\_message\_collection and have an 'embedding' field  
             pipeline \= \[  
                 {  
                     '$vectorSearch': {  
                         'index': settings.ATLAS\_VECTOR\_INDEX\_NAME,  
                         'path': 'embedding', \# Field containing the vector  
                         'queryVector': query\_embedding,  
                         'numCandidates': settings.ATLAS\_VECTOR\_NUM\_CANDIDATES, \# Number of candidates to consider  
                         'limit': k \# Number of results to return  
                         \# Optional: Add filters here if needed  
                         \# 'filter': { 'chat\_id': self.chat\_id } \# Example: Filter by chat\_id if index spans multiple chats  
                     }  
                 },  
                 { \# Optional: Add fields to project, like the vector search score  
                    '$project': {  
                        '\_id': 1, \# Include \_id  
                        'chat\_id': 1,  
                        'sender\_type': 1,  
                        'role': 1,  
                        'content': 1,  
                        'timestamp': 1,  
                        \# Add other fields needed by ChatMessage schema  
                        'score': { '$meta': 'vectorSearchScore' } \# Get the similarity score  
                    }  
                 }  
             \]

             results\_cursor \= self.\_message\_collection.aggregate(pipeline)  
             results\_docs \= await results\_cursor.to\_list(length=k)

             memory: List\[ChatMessage\] \= \[\]  
             for doc in results\_docs:  
                 self.log.debug(f"Vector search result: Score={doc.get('score', 'N/A')}, Content='{doc.get('content', '')\[:50\]}...'")  
                 \# Map doc to ChatMessage, handling potential errors  
                 try:  
                     doc\['id'\] \= str(doc.pop('\_id', None))  
                     \# Add default timestamp if missing, although unlikely from DB  
                     doc.setdefault('timestamp', datetime.now(timezone.utc))  
                     memory.append(ChatMessage.model\_validate(doc))  
                 except (ValidationError, TypeError) as map\_error:  
                      self.log.error(f"Failed to map vector search result from MongoDB: {doc}, Error: {map\_error}")

             self.log.info(f"Retrieved {len(memory)} relevant memories via vector search.")  
             return memory

         except Exception as e:  
              \# Catch potential errors from Atlas (e.g., index not found, query errors)  
              self.log.exception(f"Error during vector search query: {e}")  
              return \[\]

\# \--- Dependency for FastAPI \---  
\# Example of how to potentially inject this into endpoints  
\# async def get\_memory\_resolver(  
\#     chat\_id: str \= Path(...), \# Get chat\_id from path parameter  
\#     user: UserPublic \= Depends(CurrentUser) \# Get user info if needed  
\# ) \-\> MemoryResolver:  
\#      return MemoryResolver(chat\_id=chat\_id, user\_id=user.user\_id)

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/services/memory\_resolver.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/services/user\_service.py \---  
\`\`\`python  
\# promptos\_backend/app/services/user\_service.py  
from motor.motor\_asyncio import AsyncIOMotorClient, AsyncIOMotorDatabase, AsyncIOMotorCollection  
from bson import ObjectId  
from pymongo.errors import DuplicateKeyError  
from typing import Optional, List, Dict, Any  
from fastapi import Depends, HTTPException, status \# Import Depends and errors

\# Use configured logger and database client  
from app.core.logging\_config import logger  
from app.db.mongo\_client import get\_database  
\# Import correct User schemas  
from app.db.schemas import UserInDB, UserCreate, UserUpdate, UserPublic  
\# Import password hashing utility  
from app.core.security import get\_password\_hash

class UserService:  
    """Service for user-related database operations."""

    \# Use Dependency Injection for the database connection  
    def \_\_init\_\_(self, db: AsyncIOMotorDatabase \= Depends(get\_database)):  
        self.db \= db  
        self.collection: AsyncIOMotorCollection \= db\["users"\] \# Define collection name  
        logger.debug("UserService initialized.")

    async def \_get\_user\_by\_field(self, field: str, value: Any) \-\> Optional\[UserInDB\]:  
        """Helper to fetch user by a specific field."""  
        log \= logger.bind(field=field, value=value)  
        log.debug("Querying user by field.")  
        try:  
            user\_doc \= await self.collection.find\_one({field: value})  
            if user\_doc:  
                \# Validate data against Pydantic model on retrieval  
                return UserInDB.model\_validate(user\_doc)  
            log.debug("User not found.")  
            return None  
        except Exception as e:  
             log.exception("Database error fetching user by field.")  
             \# Avoid leaking detailed errors, maybe raise internal server error  
             return None

    async def get\_user\_by\_username(self, username: str) \-\> Optional\[UserInDB\]:  
        """Fetches a user by their username."""  
        return await self.\_get\_user\_by\_field("username", username)

    async def get\_user\_by\_id(self, user\_id: str) \-\> Optional\[UserInDB\]:  
        """Fetches a user by their MongoDB ObjectId string."""  
        if not ObjectId.is\_valid(user\_id):  
            logger.warning(f"Invalid ObjectId format for user ID: {user\_id}")  
            return None  
        return await self.\_get\_user\_by\_field("\_id", ObjectId(user\_id))

    async def create\_user(self, user\_in: UserCreate) \-\> Optional\[UserInDB\]:  
        """Creates a new user in the database."""  
        log \= logger.bind(username=user\_in.username, email=user\_in.email)  
        log.info("Attempting to create new user.")

        \# Hash the password before storing  
        hashed\_password \= get\_password\_hash(user\_in.password)

        \# Create UserInDB instance for storage  
        user\_db \= UserInDB(  
            \*\*user\_in.model\_dump(exclude={"password"}), \# Exclude plain password  
            hashed\_password=hashed\_password  
            \# created\_at/updated\_at have defaults in schema  
        )

        \# Convert to dict for MongoDB insertion, excluding None values if desired  
        user\_dict \= user\_db.model\_dump(by\_alias=True, exclude\_none=True) \# Use by\_alias for \_id

        try:  
            \# Ensure username and email indexes exist for duplicate checks  
            await self.collection.create\_index("username", unique=True, background=True)  
            if user\_in.email: \# Only create email index if emails are used/required  
                 await self.collection.create\_index("email", unique=True, sparse=True, background=True) \# Sparse allows nulls

            \# Insert the new user document  
            result \= await self.collection.insert\_one(user\_dict)  
            log.success(f"User created successfully with ID: {result.inserted\_id}")

            \# Fetch the created user to return the full UserInDB object  
            created\_user\_doc \= await self.collection.find\_one({"\_id": result.inserted\_id})  
            if created\_user\_doc:  
                return UserInDB.model\_validate(created\_user\_doc)  
            else:  
                \# Should not happen if insert succeeded, but log if it does  
                log.error(f"Failed to fetch newly created user: {result.inserted\_id}")  
                return None

        except DuplicateKeyError as e:  
            field \= "username" if "username" in str(e) else "email" if "email" in str(e) else "unknown"  
            log.warning(f"User creation failed: Duplicate key error for field '{field}'.")  
            \# Raise specific HTTP error for the route handler  
            raise HTTPException(  
                status\_code=status.HTTP\_400\_BAD\_REQUEST,  
                detail=f"User with this {field} already exists."  
            )  
        except Exception as e:  
            log.exception("Error creating user in database.")  
            \# Raise internal server error  
            raise HTTPException(  
                status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR,  
                detail="Internal server error during user creation."  
            )

    async def update\_user(self, user\_id: str, user\_in: UserUpdate) \-\> Optional\[UserInDB\]:  
        """Updates an existing user."""  
        log \= logger.bind(user\_id=user\_id)  
        log.info("Attempting to update user.")

        if not ObjectId.is\_valid(user\_id):  
             log.warning("Invalid ObjectId format for update.")  
             raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Invalid user ID format.")

        \# Get update data, excluding unset fields  
        update\_data \= user\_in.model\_dump(exclude\_unset=True)

        if not update\_data:  
            log.warning("No update data provided.")  
            \# Return the current user state if no updates requested  
            return await self.get\_user\_by\_id(user\_id)

        \# Add updated\_at timestamp  
        update\_data\["updated\_at"\] \= datetime.now(timezone.utc)

        try:  
            \# Check for email uniqueness if email is being updated  
            if "email" in update\_data and update\_data\["email"\] is not None:  
                existing\_user \= await self.collection.find\_one(  
                    {"email": update\_data\["email"\], "\_id": {"$ne": ObjectId(user\_id)}}  
                )  
                if existing\_user:  
                    log.warning(f"Update failed: Email '{update\_data\['email'\]}' already exists.")  
                    raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Email already in use.")

            \# Perform the update  
            updated\_doc \= await self.collection.find\_one\_and\_update(  
                {"\_id": ObjectId(user\_id)},  
                {"$set": update\_data},  
                return\_document=True \# Return the updated document  
            )

            if not updated\_doc:  
                log.warning("User not found for update.")  
                raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="User not found.")

            log.success("User updated successfully.")  
            return UserInDB.model\_validate(updated\_doc)

        except HTTPException as e:  
            raise e \# Re-raise validation/not found errors  
        except Exception as e:  
            log.exception("Error updating user in database.")  
            raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Internal server error during user update.")

    \# Add other methods like delete\_user, update\_password etc. as needed  
    \# async def delete\_user(self, user\_id: str) \-\> bool: ...  
    \# async def update\_password(self, user\_id: str, new\_password: str) \-\> bool: ...

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/services/user\_service.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/tools/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/tools/\_\_init\_\_.py  
\# Import tool functions here to ensure they are registered by the decorator  
\# when the mcp\_service module is loaded.

\# Example:  
\# from .weather\_tool import get\_current\_weather\_tool  
\# from .search\_tool import tavily\_search\_tool  
\# from .internal\_tools import lookup\_order\_tool, handoff\_tool

\# If tools are defined directly in mcp\_service.py, this file might be empty  
\# but is still useful for package structure.  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/tools/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/websocket/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/listeners.py \---  
\`\`\`python  
\# promptos\_backend/app/websocket/listeners.py  
\# Placeholder for WebSocket listener logic (e.g., Redis Pub/Sub)

from app.core.logging\_config import logger  
from app.core.redis\_client import get\_redis\_client, redis \# Import redis for type hint  
from app.websocket.connection\_manager import manager \# Import connection manager  
import asyncio  
import json

\# Flag to control the listener loop  
\_listener\_task: asyncio.Task | None \= None  
\_stop\_event \= asyncio.Event()

async def redis\_listener\_task():  
    """Listens to a Redis channel and broadcasts messages."""  
    log \= logger.bind(service="RedisListener")  
    log.info("Starting Redis listener...")  
    try:  
        \# Ensure Redis client is connected (add error handling)  
        redis\_client \= get\_redis\_client()  
        pubsub \= redis\_client.pubsub()  
        \# Subscribe to the channel(s) you want to listen to  
        await pubsub.subscribe("agent\_commands", "global\_notifications") \# Example channels  
        log.info("Subscribed to Redis channels: agent\_commands, global\_notifications")

        \_stop\_event.clear() \# Ensure event is clear initially

        while not \_stop\_event.is\_set():  
            try:  
                \# Listen for messages with a timeout  
                message \= await pubsub.get\_message(ignore\_subscribe\_messages=True, timeout=1.0)  
                if message and isinstance(message.get("data"), str):  
                    channel \= message.get("channel")  
                    log.debug(f"Received message on channel '{channel}': {message\['data'\]\[:100\]}...")  
                    try:  
                        \# Assume message data is JSON  
                        data\_dict \= json.loads(message\['data'\])  
                        \# Add channel info if needed  
                        data\_dict\['\_\_channel\_\_'\] \= channel  
                        \# Broadcast to all connected WebSocket clients  
                        await manager.broadcast(data\_dict)  
                    except json.JSONDecodeError:  
                        log.error(f"Failed to decode JSON from Redis message on channel '{channel}': {message\['data'\]}")  
                    except Exception as broadcast\_err:  
                         log.exception(f"Error broadcasting message from channel '{channel}'")

                \# Yield control briefly to allow other tasks to run  
                await asyncio.sleep(0.01)

            except redis.ConnectionError:  
                 log.error("Redis connection lost. Attempting to reconnect...")  
                 \# Implement reconnection logic here or rely on redis-py's auto-reconnect  
                 await asyncio.sleep(5) \# Wait before retrying  
            except Exception as e:  
                 log.exception("Error in Redis listener loop.")  
                 await asyncio.sleep(5) \# Prevent fast spinning on error

    except Exception as e:  
         log.exception("Redis listener task failed critically.")  
    finally:  
        log.info("Redis listener task shutting down.")  
        if 'pubsub' in locals() and pubsub:  
            try:  
                await pubsub.unsubscribe()  
                await pubsub.close()  
                log.info("Unsubscribed and closed Redis pubsub.")  
            except Exception as close\_err:  
                 log.error(f"Error closing Redis pubsub: {close\_err}")

async def start\_redis\_command\_listener():  
    """Starts the Redis listener task if not already running."""  
    global \_listener\_task  
    if \_listener\_task is None or \_listener\_task.done():  
        logger.info("Initiating Redis listener task...")  
        \_stop\_event.clear()  
        \_listener\_task \= asyncio.create\_task(redis\_listener\_task())  
    else:  
         logger.warning("Redis listener task already running.")

async def stop\_redis\_command\_listener():  
    """Signals the Redis listener task to stop."""  
    global \_listener\_task  
    if \_listener\_task and not \_listener\_task.done():  
        logger.info("Signaling Redis listener task to stop...")  
        \_stop\_event.set()  
        try:  
            \# Wait briefly for the task to finish cleanly  
            await asyncio.wait\_for(\_listener\_task, timeout=5.0)  
            logger.info("Redis listener task stopped.")  
        except asyncio.TimeoutError:  
            logger.warning("Redis listener task did not stop within timeout. Cancelling.")  
            \_listener\_task.cancel()  
        except Exception as e:  
             logger.exception("Error stopping Redis listener task.")  
        finally:  
            \_listener\_task \= None  
    else:  
        logger.info("Redis listener task not running or already stopped.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/listeners.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/worker/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/tasks.py \---  
\`\`\`python  
\# promptos\_backend/app/worker/tasks.py  
from app.worker.celery\_app import celery\_app  
from app.core.logging\_config import logger  
import time

\# Example task (replace with your actual background tasks)  
@celery\_app.task(bind=True, name="process\_data\_task") \# Give explicit name  
def process\_data(self, data: dict):  
    """Example background task."""  
    task\_id \= self.request.id  
    log \= logger.bind(celery\_task\_id=task\_id, task\_name="process\_data\_task")  
    log.info(f"Starting data processing for data: {data.get('id', 'N/A')}")  
    try:  
        \# Simulate work  
        time.sleep(5)  
        result \= {"processed": True, "input\_id": data.get('id'), "result\_value": data.get('value', 0\) \* 2}  
        log.success("Data processing completed successfully.")  
        return result  
    except Exception as e:  
        log.exception("Error during data processing task.")  
        \# Optional: Retry the task on failure  
        \# raise self.retry(exc=e, countdown=60, max\_retries=3)  
        \# Or just let it fail  
        raise e \# Re-raise exception to mark task as failed

\# Example: Task calling an embedding service  
@celery\_app.task(bind=True, name="generate\_embedding\_task")  
async def generate\_embedding\_async\_task(self, text\_id: str, text\_content: str):  
    """Generates embedding for text content in the background."""  
    task\_id \= self.request.id  
    log \= logger.bind(celery\_task\_id=task\_id, task\_name="generate\_embedding\_task", text\_id=text\_id)  
    log.info("Starting embedding generation task.")  
    try:  
        \# Import service within task function or ensure it's available globally  
        from app.services.embedding\_service import generate\_embedding  
        embedding \= await generate\_embedding(text\_content)  
        if embedding:  
            log.success("Embedding generated successfully.")  
            \# TODO: Store embedding in database associated with text\_id  
            \# Example: await db.collection.update\_one({"\_id": text\_id}, {"$set": {"embedding": embedding}})  
            return {"text\_id": text\_id, "embedding\_length": len(embedding)}  
        else:  
            log.error("Embedding generation failed (returned None).")  
            \# Decide if this should be retried or marked as permanent failure  
            return {"text\_id": text\_id, "error": "Embedding generation failed."}  
    except Exception as e:  
        log.exception("Error during embedding generation task.")  
        raise e \# Re-raise to mark task as failed

\# Add other Celery tasks here...  
\# @celery\_app.task(name="send\_email\_notification")  
\# def send\_email(...): ...  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/tasks.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/main.py \---  
\`\`\`python  
\# promptos\_backend/app/main.py  
from fastapi import FastAPI, Request, status, Depends  
from fastapi.responses import JSONResponse  
from fastapi.exceptions import RequestValidationError  
from starlette.exceptions import HTTPException as StarletteHTTPException  
from pydantic import BaseModel  
from contextlib import asynccontextmanager  
from typing import Optional, List, Any, Union  
from slowapi import Limiter, \_rate\_limit\_exceeded\_handler  
from slowapi.util import get\_remote\_address  
from slowapi.errors import RateLimitExceeded  
from slowapi.middleware import SlowAPIMiddleware  
import asyncio, uuid, time  
from fastapi.middleware.cors import CORSMiddleware  
from datetime import datetime, timezone

\# \--- Core Imports \---  
from app.core.config import settings  
\# Import setup\_logging function and trace\_id\_var  
from app.core.logging\_config import setup\_logging, logger, trace\_id\_var  
from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection, get\_database  
from app.core.redis\_client import connect\_redis, close\_redis, get\_redis\_client  
\# Import custom exceptions for potential handling  
from app.core.exceptions import QuotaExceededError, PathTraversalError, InvalidFileNameError, FileOperationError  
\# Import main API router  
from app.api.v1.api import api\_router  
\# Import WebSocket listener controls (ensure this module exists)  
try:  
    from app.websocket.listeners import start\_redis\_command\_listener, stop\_redis\_command\_listener  
    websocket\_listeners\_enabled \= True  
except ImportError:  
     logger.warning("WebSocket listeners module not found or import failed. Real-time updates via Redis may not work.")  
     websocket\_listeners\_enabled \= False  
     \# Define dummy functions if import fails to prevent NameError  
     async def start\_redis\_command\_listener(\*args, \*\*kwargs): pass  
     async def stop\_redis\_command\_listener(\*args, \*\*kwargs): pass

\# \--- Configure Logging \---  
\# Must be called AFTER settings are loaded by config.py  
setup\_logging()

\# \--- Define Error Response Model \---  
\# Using the one from models/api\_common.py for consistency  
from app.models.api\_common import ErrorResponse, ErrorDetail

\# \--- Custom Exception Handlers \---  
async def http\_exception\_handler(request: Request, exc: StarletteHTTPException):  
    trace\_id \= trace\_id\_var.get() or "N/A"  
    logger.bind(trace\_id=trace\_id).warning(f"HTTP Exception: Status={exc.status\_code}, Detail={exc.detail}")  
    \# Return simple detail string as per StarletteHTTPException standard  
    return JSONResponse(  
        status\_code=exc.status\_code,  
        content={"detail": exc.detail}, \# Match FastAPI's default HTTP exception response  
        headers=getattr(exc, "headers", None) \# Include headers if present in exception  
    )

async def validation\_exception\_handler(request: Request, exc: RequestValidationError):  
    trace\_id \= trace\_id\_var.get() or "N/A"  
    log \= logger.bind(trace\_id=trace\_id)  
    log.warning(f"Validation Error: Path={request.url.path}, Errors={exc.errors()}")  
    \# Format errors into the ErrorResponse structure  
    error\_details \= \[  
        ErrorDetail(loc=list(e.get('loc', \[\])), msg=e.get('msg', ''), type=e.get('type', ''))  
        for e in exc.errors()  
    \]  
    return JSONResponse(  
        status\_code=status.HTTP\_422\_UNPROCESSABLE\_ENTITY,  
        \# Use the ErrorResponse model (or just the list directly)  
        content={"detail": error\_details}  
    )

async def generic\_exception\_handler(request: Request, exc: Exception):  
    trace\_id \= trace\_id\_var.get() or "N/A"  
    log \= logger.bind(trace\_id=trace\_id)  
    \# Use logger.exception to include stack trace for unhandled errors  
    log.exception(f"Unhandled Exception: Path={request.url.path}, ErrorType={type(exc).\_\_name\_\_}")  
    \# Return a generic 500 response  
    return JSONResponse(  
        status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR,  
        content={"detail": "Internal Server Error"},  
        headers={"X-Trace-ID": trace\_id} \# Include trace ID  
    )

\# Specific handlers for custom file exceptions  
async def file\_operation\_exception\_handler(request: Request, exc: FileOperationError):  
    trace\_id \= trace\_id\_var.get() or "N/A"  
    logger.bind(trace\_id=trace\_id).error(f"File Operation Error: {exc}")  
    \# Treat as internal server error generally  
    return JSONResponse(  
        status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR,  
        content={"detail": f"File operation failed: {exc}"},  
        headers={"X-Trace-ID": trace\_id}  
    )

async def quota\_exceeded\_exception\_handler(request: Request, exc: QuotaExceededError):  
    trace\_id \= trace\_id\_var.get() or "N/A"  
    logger.bind(trace\_id=trace\_id).warning(f"Quota Exceeded: {exc}")  
    return JSONResponse(  
        status\_code=status.HTTP\_413\_REQUEST\_ENTITY\_TOO\_LARGE,  
        content={"detail": str(exc)},  
        headers={"X-Trace-ID": trace\_id}  
    )

async def path\_validation\_exception\_handler(request: Request, exc: Union\[PathTraversalError, InvalidFileNameError\]):  
     trace\_id \= trace\_id\_var.get() or "N/A"  
     logger.bind(trace\_id=trace\_id).warning(f"Path/Filename Validation Error: {exc}")  
     return JSONResponse(  
         status\_code=status.HTTP\_400\_BAD\_REQUEST,  
         content={"detail": str(exc)},  
         headers={"X-Trace-ID": trace\_id}  
     )

\# \--- Application Lifespan Management \---  
@asynccontextmanager  
async def lifespan(app: FastAPI):  
    """Handles startup and shutdown events."""  
    logger.info(f"Starting up {settings.PROJECT\_NAME}...")  
    \# Connect to databases/services concurrently  
    try:  
        \# Ensure Redis connects before starting listener that depends on it  
        await connect\_redis()  
        \# Start Redis listener only if module was imported successfully  
        if websocket\_listeners\_enabled:  
            await start\_redis\_command\_listener()  
        \# Connect to Mongo  
        await connect\_to\_mongo()  
        \# TODO: Add other startup tasks (e.g., ensure default roles/users exist)  
        logger.info("Startup complete.")  
    except Exception as e:  
        logger.critical(f"Application startup failed: {e}")  
        \# Re-raise to prevent app from starting in broken state  
        raise RuntimeError(f"Startup error: {e}") from e

    yield \# Application runs here

    logger.info("Shutting down...")  
    \# Shutdown services concurrently  
    shutdown\_tasks \= \[\]  
    if websocket\_listeners\_enabled:  
         shutdown\_tasks.append(stop\_redis\_command\_listener())  
    shutdown\_tasks.append(close\_mongo\_connection())  
    shutdown\_tasks.append(close\_redis())  
    await asyncio.gather(\*shutdown\_tasks, return\_exceptions=True) \# Log exceptions during shutdown  
    logger.info("Shutdown complete.")

\# \--- Rate Limiter \---  
limiter \= Limiter(key\_func=get\_remote\_address, default\_limits=\["500/minute"\])

\# \--- FastAPI Application Instance \---  
app \= FastAPI(  
    title=settings.PROJECT\_NAME,  
    version="1.0.0", \# Add versioning  
    openapi\_url=f"{settings.API\_V1\_STR}/openapi.json",  
    docs\_url="/docs",  
    redoc\_url="/redoc",  
    lifespan=lifespan,  
    \# Register exception handlers  
    exception\_handlers={  
        StarletteHTTPException: http\_exception\_handler,  
        RequestValidationError: validation\_exception\_handler,  
        RateLimitExceeded: \_rate\_limit\_exceeded\_handler,  
        \# Custom file handlers  
        QuotaExceededError: quota\_exceeded\_exception\_handler,  
        PathTraversalError: path\_validation\_exception\_handler,  
        InvalidFileNameError: path\_validation\_exception\_handler,  
        FileOperationError: file\_operation\_exception\_handler,  
        \# Catch-all generic handler (must be last or less specific)  
        Exception: generic\_exception\_handler,  
    }  
)

\# \--- Apply Middlewares \---  
\# Rate Limiting Middleware  
app.state.limiter \= limiter  
app.add\_middleware(SlowAPIMiddleware)

\# Trace ID Logging Middleware  
@app.middleware("http")  
async def log\_requests\_middleware(request: Request, call\_next):  
    """Adds trace\_id to request state and log context."""  
    trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
    request.state.trace\_id \= trace\_id  
    \# Set context var for Loguru formatter  
    token \= trace\_id\_var.set(trace\_id)

    response \= await call\_next(request)

    \# Reset context var after request is done  
    trace\_id\_var.reset(token)  
    \# Add trace ID header to response  
    response.headers\["X-Trace-ID"\] \= trace\_id  
    return response

\# CORS Middleware  
if settings.CORS\_ORIGINS:  
    origins \= \[origin.strip() for origin in settings.CORS\_ORIGINS.split(",")\]  
    logger.info(f"Configuring CORS for origins: {origins}")  
    app.add\_middleware(  
        CORSMiddleware,  
        allow\_origins=origins if settings.CORS\_ORIGINS \!= "\*" else \["\*"\],  
        allow\_credentials=True,  
        allow\_methods=\["\*"\],  
        allow\_headers=\["\*"\], \# Include X-CSRF-Token if using CSRF headers  
    )

\# \--- Include API Routers \---  
app.include\_router(api\_router, prefix=settings.API\_V1\_STR)

\# \--- Root Endpoint \---  
@app.get("/", tags=\["Health Check"\], include\_in\_schema=False)  
async def read\_root():  
    \# Basic health check, DB connection checked during lifespan startup  
    return {"status": "ok", "project": settings.PROJECT\_NAME, "timestamp": datetime.now(timezone.utc)}

\# Note: Running with \`if \_\_name\_\_ \== "\_\_main\_\_":\` is for local dev.  
\# Production runs use Gunicorn or Uvicorn directly pointing to \`app.main:app\`.  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/main.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/Dockerfile \---  
\`\`\`dockerfile  
\# promptos\_backend/Dockerfile  
FROM python:3.11-slim  
ENV PYTHONUNBUFFERED 1  
WORKDIR /app

\# Copy requirements first for better layer caching  
COPY requirements.txt .

\# Install dependencies  
RUN pip install \--no-cache-dir \--upgrade pip && \\  
    pip install \--no-cache-dir \-r requirements.txt

\# Copy the rest of the application code  
COPY . .

\# Set default command to run with Gunicorn for production  
\# Port exposure and binding are handled by Gunicorn config and Docker/Railway settings  
EXPOSE 8000  
CMD \["gunicorn", "-c", "gunicorn\_conf.py", "app.main:app"\]

\# For local development using this Dockerfile (if not using docker-compose),  
\# you might temporarily override the CMD:  
\# docker run \-p 8000:8000 agentos-backend uvicorn app.main:app \--host 0.0.0.0 \--port 8000 \--reload  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/Dockerfile \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/gunicorn\_conf.py \---  
\`\`\`python  
\# promptos\_backend/gunicorn\_conf.py  
import os  
import multiprocessing  
\# Try to import settings, handle potential import error during build/early stages  
try:  
    from app.core.config import settings  
    \_settings\_loaded \= True  
except ImportError:  
    \# Fallback defaults if settings cannot be imported (e.g., during initial setup)  
    print("Warning: Could not import settings for Gunicorn config, using defaults.")  
    \_settings\_loaded \= False  
    settings \= type('obj', (object,), {  
        'GUNICORN\_BIND': '0.0.0.0:8000',  
        'GUNICORN\_WORKERS': None,  
        'GUNICORN\_WORKER\_CLASS': 'uvicorn.workers.UvicornWorker',  
        'LOG\_LEVEL': 'info'  
    })()

\# Calculate workers based on CPU cores  
\# Multiply by 2 and add 1 is a common starting point (adjust based on workload)  
\_workers\_default \= (multiprocessing.cpu\_count() \* 2\) \+ 1  
workers\_from\_env \= getattr(settings, 'GUNICORN\_WORKERS', None)

\# Determine configuration values, using defaults if settings weren't loaded or keys are missing  
bind \= getattr(settings, 'GUNICORN\_BIND', '0.0.0.0:8000')  
\# Use env var if set and valid, otherwise calculate default  
workers \= workers\_from\_env if isinstance(workers\_from\_env, int) and workers\_from\_env \> 0 else \_workers\_default  
worker\_class \= getattr(settings, 'GUNICORN\_WORKER\_CLASS', 'uvicorn.workers.UvicornWorker')  
loglevel \= getattr(settings, 'LOG\_LEVEL', 'info').lower()

\# Logging \- Redirect Gunicorn logs to stdout/stderr for container logging capture  
accesslog \= '-'  
errorlog \= '-'  
\# Use a detailed log format  
access\_log\_format \= '%(h)s %(l)s %(u)s %(t)s "%(r)s" %(s)s %(b)s "%(f)s" "%(a)s" Time:%(L)s ms'

\# Worker settings  
timeout \= 120 \# Increase timeout for potentially long requests  
keepalive \= 5 \# TCP keepalive seconds

\# Preload app can save memory but might cause issues with some libraries (e.g., DB connections)  
\# Test thoroughly if you enable this. Default is False.  
preload\_app \= False

print("-" \* 40\)  
print(f"Gunicorn Configuration:")  
print(f"  Binding to: {bind}")  
print(f"  Workers: {workers} (CPU cores: {multiprocessing.cpu\_count()})")  
print(f"  Worker Class: {worker\_class}")  
print(f"  Log Level: {loglevel}")  
print(f"  Timeout: {timeout}s")  
print(f"  Preload App: {preload\_app}")  
if not \_settings\_loaded:  
    print("  WARNING: Settings module could not be loaded, using fallback defaults.")  
print("-" \* 40\)

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/gunicorn\_conf.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/pyproject.toml \---  
\`\`\`toml  
\# promptos\_backend/pyproject.toml  
\[tool.ruff\]  
\# See https://beta.ruff.rs/docs/configuration/  
\# Same rules as flake8 \+ isort \+ pyupgrade \+ more  
line-length \= 88  
select \= \[  
    "E",  \# pycodestyle errors  
    "W",  \# pycodestyle warnings  
    "F",  \# pyflakes  
    "I",  \# isort  
    "C4", \# flake8-comprehensions  
    "B",  \# flake8-bugbear  
    "UP", \# pyupgrade  
    "ANN",\# flake8-annotations (gradually enable stricter modes like ANN2, ANN4)  
    "S",  \# bandit (security checks)  
    "BLE",\# flake8-blind-except  
    "A",  \# flake8-builtins  
    "T20",\# flake8-print  
    "SIM",\# flake8-simplify  
    "RUF",\# Ruff-specific rules  
\]  
ignore \= \[  
    "E501", \# Line too long (handled by formatter)  
    "B008", \# Do not perform function calls in argument defaults (sometimes intended in FastAPI)  
    "ANN101", \# Missing type annotation for self  
    "ANN102", \# Missing type annotation for cls  
    "ANN401", \# Dynamically typed expressions (Any) \- useful sometimes  
    "S101", \# Use of assert detected (ok in tests)  
    \# "ANN002", \# Missing type annotation for \*args  
    \# "ANN003", \# Missing type annotation for \*\*kwargs  
    \# Ignore others as needed based on project style  
\]  
\# Specify source directories for Ruff to check  
src \= \["app"\]  
\# Exclude files/directories if necessary  
\# exclude \= \["alembic/"\]

\[tool.ruff.format\]  
\# Use double quotes for strings  
quote-style \= "double"  
\# Indent with 4 spaces  
indent-style \= "space"

\[tool.mypy\]  
\# See https://mypy.readthedocs.io/en/stable/config\_file.html  
python\_version \= "3.11"  
\# Strictness flags (enable gradually)  
warn\_return\_any \= true  
warn\_unused\_configs \= true  
\# ignore\_missing\_imports \= true \# Start with true, set to false for stricter checks  
\# disallow\_untyped\_defs \= true \# Enable for full type coverage enforcement  
\# check\_untyped\_defs \= true

\# Where to find source code  
files \= \["app"\]  
exclude \= \["venv", ".venv", "tests/"\] \# Exclude virtualenvs and potentially tests

\# Handle specific libraries  
\# \[\[tool.mypy.overrides\]\]  
\# module \= "motor.\*" \# Example: Ignore missing stubs for motor if needed  
\# ignore\_missing\_imports \= true  
\# \[\[tool.mypy.overrides\]\]  
\# module \= "celery.\*"  
\# ignore\_missing\_imports \= true

\# Pydantic plugin for better model checking  
plugins \= \["pydantic.mypy"\]

\[tool.pytest.ini\_options\]  
\# See https://docs.pytest.org/en/stable/reference/customize.html  
minversion \= "7.0"  
\# Add options: \-v (verbose), \-s (show print), \--cov (coverage), etc.  
\# Require 70% coverage, report missing lines, show terminal summary  
addopts \= "-ra \-q \--cov=app \--cov-report=term-missing \--cov-fail-under=70"  
testpaths \= \[  
    "tests", \# Directory containing test files  
\]  
python\_files \= "test\_\*.py" \# Pattern for test files  
\# Required for testing async code with pytest-asyncio  
asyncio\_mode \= "auto"  
\# Filter warnings (e.g., ignore deprecation warnings from libraries)  
\# filterwarnings \= \[  
\#     "ignore::DeprecationWarning:some\_library.\*",  
\# \]

\[tool.coverage.run\]  
\# Measure branch coverage along with line coverage  
branch \= true  
\# Specify the source code directory to measure coverage for  
source \= \["app"\]  
\# Omit specific files/directories from coverage report  
omit \= \[  
    "app/main.py", \#

Okay, continuing with the generation of the consolidated file contents.

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/pyproject.toml \---  
\`\`\`toml  
\# promptos\_backend/pyproject.toml  
\[tool.ruff\]  
\# See https://beta.ruff.rs/docs/configuration/  
line-length \= 88  
select \= \[  
    "E",  \# pycodestyle errors  
    "W",  \# pycodestyle warnings  
    "F",  \# pyflakes  
    "I",  \# isort  
    "C4", \# flake8-comprehensions  
    "B",  \# flake8-bugbear  
    "UP", \# pyupgrade  
    "ANN",\# flake8-annotations (gradually enable stricter modes like ANN2, ANN4)  
    "S",  \# bandit (security checks)  
    "BLE",\# flake8-blind-except  
    "A",  \# flake8-builtins  
    "T20",\# flake8-print  
    "SIM",\# flake8-simplify  
    "RUF",\# Ruff-specific rules  
\]  
ignore \= \[  
    "E501", \# Line too long (handled by formatter)  
    "B008", \# Do not perform function calls in argument defaults (sometimes intended in FastAPI)  
    "ANN101", \# Missing type annotation for self  
    "ANN102", \# Missing type annotation for cls  
    "ANN401", \# Dynamically typed expressions (Any) \- useful sometimes  
    "S101", \# Use of assert detected (ok in tests)  
    "F401", \# Ignore unused imports in \_\_init\_\_.py files for easier structuring  
    \# "ANN002", \# Missing type annotation for \*args  
    \# "ANN003", \# Missing type annotation for \*\*kwargs  
    \# Ignore others as needed based on project style  
\]  
\# Specify source directories for Ruff to check  
src \= \["app", "tests"\] \# Include tests directory if you have one

\[tool.ruff.format\]  
\# Use double quotes for strings  
quote-style \= "double"  
\# Indent with 4 spaces  
indent-style \= "space"

\[tool.mypy\]  
\# See https://mypy.readthedocs.io/en/stable/config\_file.html  
python\_version \= "3.11"  
\# Strictness flags (enable gradually)  
warn\_return\_any \= true  
warn\_unused\_configs \= true  
ignore\_missing\_imports \= true \# Start with true, set to false for stricter checks  
\# disallow\_untyped\_defs \= true \# Enable for full type coverage enforcement  
\# check\_untyped\_defs \= true

\# Where to find source code  
files \= \["app", "tests"\] \# Include tests directory  
exclude \= \["venv", ".venv"\] \# Exclude virtualenvs

\# Handle specific libraries that might lack stubs  
\[\[tool.mypy.overrides\]\]  
module \= \[  
    "motor.\*",  
    "celery.\*",  
    "redis.\*",  
    "jose.\*",  
    "passlib.\*",  
    "slowapi.\*",  
    "aiofiles.\*",  
    "bson.\*", \# For ObjectId if used directly without PyObjectId wrapper  
    "tavily.\*", \# If using tavily-python  
\]  
ignore\_missing\_imports \= true

\# Pydantic plugin for better model checking  
plugins \= \["pydantic.mypy"\]

\[tool.pytest.ini\_options\]  
\# See https://docs.pytest.org/en/stable/reference/customize.html  
minversion \= "7.0"  
\# Add options: \-v (verbose), \-s (show print), \--cov (coverage), etc.  
\# Require 70% coverage, report missing lines, show terminal summary  
addopts \= "-ra \-q \--cov=app \--cov-report=term-missing \--cov-fail-under=70"  
testpaths \= \[  
    "tests", \# Directory containing test files  
\]  
python\_files \= "test\_\*.py" \# Pattern for test files  
\# Required for testing async code with pytest-asyncio  
asyncio\_mode \= "auto"  
\# Filter warnings (e.g., ignore deprecation warnings from libraries)  
filterwarnings \= \[  
    "ignore::DeprecationWarning", \# Ignore all deprecation warnings (adjust as needed)  
\]

\[tool.coverage.run\]  
\# Measure branch coverage along with line coverage  
branch \= true  
\# Specify the source code directory to measure coverage for  
source \= \["app"\]  
\# Omit specific files/directories from coverage report  
omit \= \[  
    "app/main.py", \# Often hard to test fully  
    "app/core/config.py", \# Config loading  
    "app/db/mongo\_client.py", \# Connection logic might be tested implicitly  
    "app/core/redis\_client.py",  
    "app/core/logging\_config.py",  
    "app/core/csrf\_utils.py", \# Might test via integration tests  
    "app/worker/celery\_app.py", \# Celery app setup  
    "app/api/v1/api.py", \# Router aggregation  
    "app/api/v1/endpoints/websocket\_endpoints.py", \# WS endpoints often need integration tests  
    "app/websocket/\*", \# WS connection logic  
    "app/\_\_init\_\_.py", \# Empty init files  
    "app/\*/\_\_init\_\_.py",  
    \# Add other files/patterns to omit from coverage report  
    "app/services/memory\_resolver.py", \# Omit sketch file  
\]

\[tool.coverage.report\]  
fail\_under \= 70 \# Must match addopts  
show\_missing \= true  
\# Optional: Generate HTML report  
\# html\_dir \= "htmlcov"

\[build-system\]  
\# Standard build system requirements for modern Python packages  
requires \= \["setuptools\>=42", "wheel"\]  
build-backend \= "setuptools.build\_meta"

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/pyproject.toml \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/requirements.txt \---  
\`\`\`txt  
\# AgentOS Fusion Backend Requirements

\# \--- Core Framework \---  
fastapi==0.110.0 \# Or latest stable 0.11x.x  
uvicorn\[standard\]==0.29.0 \# Web server (includes websockets, http-tools)

\# \--- Data & Persistence \---  
motor==3.4.0 \# Async MongoDB driver  
redis\[hiredis\]==5.0.3 \# Async Redis client with C extension for performance  
\# pymongo==4.6.3 \# Usually included by motor, but specify if needed directly

\# \--- Configuration & Validation \---  
pydantic==2.6.4 \# Data validation and settings  
pydantic-settings==2.2.1 \# Loading settings from .env, etc.  
python-dotenv==1.0.1 \# Used by pydantic-settings to load .env files

\# \--- Authentication & Security \---  
python-jose\[cryptography\]==3.3.0 \# JWT handling  
passlib\[bcrypt\]==1.7.4 \# Password hashing

\# \--- Asynchronous Tasks \---  
celery==5.3.6  
\# Required for Celery with Redis broker/backend:  
\# redis library already included above

\# \--- HTTP Client \---  
httpx==0.27.0 \# Async HTTP client (for MCP external calls)

\# \--- File Handling \---  
aiofiles==23.2.1 \# Async file operations

\# \--- Rate Limiting \---  
slowapi==0.1.9

\# \--- Logging \---  
loguru==0.7.2

\# \--- Web Server (Production) \---  
gunicorn==21.2.0

\# \--- External Services / AI \---  
openai==1.16.1 \# OpenAI client library  
tavily-python==0.3.0 \# If using Tavily search tool (ensure version matches)

\# \--- Optional (needed for FastAPI Forms, CSRF might need it) \---  
python-multipart==0.0.9

\# \--- Optional (Monitoring/Error Tracking) \---  
\# sentry-sdk==1.43.0 \# If using Sentry

\# Note: Development tools like ruff, mypy, pytest, pytest-cov, pytest-asyncio  
\# should ideally be in a separate requirements-dev.txt or managed via poetry/pdm.  
\# Add them here if you prefer a single requirements file.  
\# ruff  
\# mypy  
\# pytest  
\# pytest-cov  
\# pytest-asyncio  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/requirements.txt \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/.env.example \---  
\`\`\`dotenv  
\# AgentOS Fusion Backend \- Example Environment Variables  
\# Copy this file to .env and fill in your actual values.  
\# DO NOT COMMIT YOUR ACTUAL .env FILE TO VERSION CONTROL.

\# \--- Core Settings \---  
PROJECT\_NAME="AgentOS Fusion Backend"  
\# Set to "debug", "info", "warning", "error", "critical"  
LOG\_LEVEL="INFO"  
\# Used for signing JWT tokens \- MUST BE KEPT SECRET and be strong (generate one\!)  
\# Example generation: openssl rand \-hex 32  
SECRET\_KEY=your\_very\_strong\_and\_secret\_jwt\_key\_here\_32\_bytes\_or\_more  
ALGORITHM="HS256"  
ACCESS\_TOKEN\_EXPIRE\_MINUTES=60  
\# Origins allowed for CORS requests (comma-separated, or "\*" for wildcard \- NOT recommended for production)  
\# Example: CORS\_ORIGINS=http://localhost:5173,https://your-frontend-domain.com  
CORS\_ORIGINS="\*"  
\# Base path for API routes  
API\_V1\_STR="/api/v1"

\# \--- Database Settings \---  
\# Example MongoDB Atlas URI (replace with your actual connection string)  
MONGODB\_URI="mongodb+srv://\<username\>:\<password\>@\<your-cluster-url\>/\<your-db-name\>?retryWrites=true\&w=majority"  
\# MONGO\_DB\_NAME="agentos\_fusion" \# Optional: specify DB name if not in URI (defaults to name in URI or 'agentos\_fusion')

\# \--- Redis Settings \---  
REDIS\_URL="redis://localhost:6379/0" \# Use DB 0 for general caching  
\# REDIS\_PASSWORD=your\_redis\_password \# Uncomment and set if Redis requires auth

\# \--- Celery Settings \---  
\# Define explicitly or let config.py derive from REDIS\_URL (using different DB numbers)  
CELERY\_BROKER\_URL="redis://localhost:6379/1" \# Use DB 1 for broker  
CELERY\_RESULT\_BACKEND="redis://localhost:6379/2" \# Use DB 2 for results  
\# CELERY\_BROKER\_URL= \# Leave blank to derive from REDIS\_URL  
\# CELERY\_RESULT\_BACKEND= \# Leave blank to derive from REDIS\_URL

\# \--- AI & External Services \---  
OPENAI\_API\_KEY=sk-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx \# MUST BE SET  
TAVILY\_API\_KEY=tvly-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx \# Set if using Tavily search tool  
WEATHERAPI\_KEY= \# Set if using WeatherAPI tool  
STRIPE\_SECRET\_KEY=sk\_test\_xxxxxxxxxxxxxxxx \# Set if using Stripe tool (use test key for dev)  
INTERNAL\_SERVICE\_TOKEN= \# Set if using internal MCP tool example that needs this key

\# \--- Vector Search Settings \---  
USE\_ATLAS\_VECTOR\_SEARCH=false \# Set to true only if using MongoDB Atlas Vector Search  
ATLAS\_VECTOR\_INDEX\_NAME="embedding\_index\_cosine"  
ATLAS\_VECTOR\_NUM\_CANDIDATES=50  
ATLAS\_VECTOR\_LIMIT=3  
STORE\_AGENT\_EMBEDDINGS=false \# Set to true to enable embedding generation/storage  
AGENT\_USE\_VECTOR\_MEMORY=false \# Set to true to enable agent vector memory lookup  
OPENAI\_EMBEDDING\_MODEL="text-embedding-3-small"

\# \--- File Management Settings \---  
\# Ensure this path exists on the server/container and is writable by the app process  
USER\_FILES\_BASE\_PATH="/data/agentos\_user\_files"  
USER\_DEFAULT\_QUOTA\_BYTES=104857600 \# 100 MB  
USER\_MAX\_UPLOAD\_SIZE\_BYTES=52428800 \# 50 MB  
USER\_SAFE\_FILENAME\_REGEX="^\[a-zA-Z0-9\_.-\]+$"

\# \--- CSRF Cookie Settings \---  
CSRF\_COOKIE\_SAMESITE="lax"  
\# Set CSRF\_COOKIE\_SECURE=false for local HTTP development only (e.g., http://localhost)  
CSRF\_COOKIE\_SECURE=true \# Default: MUST be true for production HTTPS  
CSRF\_COOKIE\_HTTPONLY=true \# Default: Keep True

\# \--- Gunicorn (Optional overrides \- defaults usually fine) \---  
\# GUNICORN\_BIND="0.0.0.0:8000"  
\# GUNICORN\_WORKERS= \# Defaults to calculated value if not set  
\# GUNICORN\_WORKER\_CLASS="uvicorn.workers.UvicornWorker"

\# \--- Internal S2S (Placeholder \- Enhance Security) \---  
\# Use a distinct name if also using INTERNAL\_SERVICE\_TOKEN for MCP  
\# INTERNAL\_S2S\_SHARED\_SECRET\_EXAMPLE=a\_very\_secret\_static\_token\_for\_now \# WARNING: Insecure

\# \--- WhatsApp Integration (Optional \- Uncomment and set if used) \---  
\# META\_APP\_SECRET=  
\# META\_ACCESS\_TOKEN=  
\# META\_PHONE\_NUMBER\_ID=  
\# META\_VERIFY\_TOKEN=

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/.env.example \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/websocket\_endpoints.py \---  
\`\`\`python  
\# promptos\_backend/app/api/v1/endpoints/websocket\_endpoints.py  
from fastapi import (  
    APIRouter, WebSocket, WebSocketDisconnect, Depends, Query, HTTPException, status  
)  
from typing import Annotated, Any \# Use Annotated for Depends with type hints  
from app.websocket.connection\_manager import manager \# Import your connection manager  
\# Import JWT decoding and TokenPayload model  
from app.core.security import decode\_access\_token, TokenPayload, CredentialsException, ExpiredTokenException  
from app.core.logging\_config import logger  
import json \# Import json for message handling

router \= APIRouter()

async def get\_current\_user\_ws(  
    websocket: WebSocket,  
    token: Annotated\[str | None, Query()\] \= None \# Get token from query param ?token=...  
) \-\> TokenPayload:  
    """Dependency to authenticate WebSocket connection using JWT from query param."""  
    if token is None:  
        reason \= "Authentication token missing in query parameters."  
        logger.warning(f"WebSocket connection rejected: {reason}")  
        \# Close the connection before raising disconnect  
        await websocket.close(code=status.WS\_1008\_POLICY\_VIOLATION, reason=reason)  
        \# Raise disconnect to ensure endpoint terminates cleanly after closing  
        raise WebSocketDisconnect(code=status.WS\_1008\_POLICY\_VIOLATION, reason=reason)

    try:  
        token\_data \= decode\_access\_token(token)  
        logger.info(f"WebSocket authenticated for user: {token\_data.sub}")  
        \# TODO: Optionally fetch user from DB here to ensure active status if needed  
        \# user \= await get\_user\_from\_db(token\_data.sub) \# Example DB call  
        \# if not user or not user.is\_active: raise InactiveUserException  
        return token\_data  
    except (CredentialsException, ExpiredTokenException) as e:  
        reason \= f"Authentication failed: {e.detail}"  
        logger.warning(f"WebSocket connection rejected: {reason}")  
        await websocket.close(code=status.WS\_1008\_POLICY\_VIOLATION, reason=reason)  
        raise WebSocketDisconnect(code=status.WS\_1008\_POLICY\_VIOLATION, reason=reason)  
    except Exception as e:  
         \# Catch unexpected errors during token decoding/validation  
         reason \= "Internal server error during authentication."  
         logger.exception(f"WebSocket authentication error: {e}")  
         await websocket.close(code=status.WS\_1011\_INTERNAL\_ERROR, reason=reason)  
         raise WebSocketDisconnect(code=status.WS\_1011\_INTERNAL\_ERROR, reason=reason)

@router.websocket("/updates") \# Path should align with Nginx proxy: /api/v1/ws/updates  
async def websocket\_endpoint(  
    websocket: WebSocket,  
    \# Use dependency to authenticate and get token data  
    token\_data: Annotated\[TokenPayload, Depends(get\_current\_user\_ws)\]  
):  
    """  
    Handles authenticated WebSocket connections for real-time updates.  
    Authenticates using a JWT passed as the 'token' query parameter.  
    Example URL: wss://yourdomain.com/api/v1/ws/updates?token=your\_jwt\_token  
    """  
    \# User is authenticated by the dependency if code reaches here  
    user\_id \= token\_data.sub \# Assuming 'sub' holds the unique user identifier  
    \# Create a unique client ID for the connection manager  
    client\_id \= f"user:{user\_id}:{uuid.uuid4()}" \# Add uuid for multiple connections per user

    log \= logger.bind(websocket\_client\_id=client\_id, user\_id=user\_id)

    \# Connect the client using the connection manager  
    await manager.connect(client\_id, websocket)  
    log.info("WebSocket connection established and authenticated.")

    try:  
        \# Send initial confirmation message to the client  
        await websocket.send\_json({"type": "status", "payload": {"status": "connected", "client\_id": client\_id}})

        \# Main loop to listen for messages from the client  
        while True:  
            try:  
                 \# Wait for a message from the client (text or bytes)  
                 raw\_data \= await websocket.receive\_text() \# Or receive\_bytes  
                 log.debug(f"Received raw data: {raw\_data\[:100\]}...") \# Log snippet

                 try:  
                     \# Attempt to parse as JSON  
                     message\_data \= json.loads(raw\_data)  
                     message\_type \= message\_data.get("type")  
                     payload \= message\_data.get("payload")  
                     log.info(f"Received message type: {message\_type}")

                     \# \--- Process different message types from client \---  
                     if message\_type \== "ping":  
                         await websocket.send\_json({"type": "pong"})  
                     elif message\_type \== "subscribe\_topic":  
                         topic \= payload.get("topic")  
                         log.info(f"Client requested subscription to topic: {topic}")  
                         \# TODO: Implement topic subscription logic if needed  
                         await websocket.send\_json({"type": "ack", "payload": f"Subscribed to {topic}"})  
                     elif message\_type \== "agent\_command":  
                          log.info(f"Received agent command: {payload}")  
                          \# TODO: Handle command, maybe queue a Celery task  
                          \# Example: process\_agent\_command\_task.delay(user\_id, payload)  
                          await websocket.send\_json({"type": "ack", "payload": "Command received"})  
                     else:  
                         log.warning(f"Received unknown message type: {message\_type}")  
                         await websocket.send\_json({"type": "error", "payload": "Unknown message type"})

                 except json.JSONDecodeError:  
                     log.warning("Received non-JSON message, treating as plain text.")  
                     \# Handle plain text if necessary, or ignore/error  
                     await websocket.send\_json({"type": "error", "payload": "Invalid JSON format"})  
                 except Exception as processing\_error:  
                      log.exception("Error processing client message.")  
                      await websocket.send\_json({"type": "error", "payload": "Error processing message"})

            except WebSocketDisconnect as e:  
                 \# Client disconnected within the receive loop  
                 log.info(f"Client disconnected. Code: {e.code}, Reason: {e.reason or 'N/A'}")  
                 break \# Exit the loop cleanly

            except Exception as loop\_error:  
                 \# Handle other errors within the loop (e.g., send errors)  
                 log.exception("Error in WebSocket receive/process loop.")  
                 \# Attempt to send error before breaking  
                 try: await websocket.send\_json({"type": "error", "payload": "Internal server error"})  
                 except Exception: pass  
                 break \# Exit loop on significant error

    except WebSocketDisconnect as e:  
        \# Catch disconnects that happen \*outside\* the main receive loop (e.g., during initial send)  
        log.info(f"WebSocket disconnected. Code: {e.code}, Reason: {e.reason or 'N/A'}")  
    except Exception as e:  
        \# Catch unexpected errors during the WebSocket connection lifecycle  
        log.exception("Unexpected error during WebSocket handling.")  
        \# Attempt to close the WebSocket connection gracefully on server error  
        try:  
             await websocket.close(code=status.WS\_1011\_INTERNAL\_ERROR, reason="Internal server error")  
        except RuntimeError as close\_err: \# Catch errors if already closed  
             log.warning(f"Error attempting to close WebSocket after exception: {close\_err}")  
        except Exception as close\_exc:  
             log.error(f"Unexpected error closing WebSocket after exception: {close\_exc}")  
    finally:  
        \# Always ensure disconnection from the manager when exiting  
        manager.disconnect(client\_id)  
        log.info("WebSocket connection cleanup complete.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/api/v1/endpoints/websocket\_endpoints.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/\_\_init\_\_.py \---  
\`\`\`python  
\# promptos\_backend/app/websocket/\_\_init\_\_.py  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/\_\_init\_\_.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/connection\_manager.py \---  
\`\`\`python  
\# promptos\_backend/app/websocket/connection\_manager.py  
from fastapi import WebSocket, WebSocketDisconnect  
from typing import Dict, Set, List \# Use Set for faster lookups if needed  
from app.core.logging\_config import logger  
import asyncio \# For potential concurrent broadcasts  
import json

class ConnectionManager:  
    """  
    Manages active WebSocket connections.  
    Allows broadcasting messages to specific clients or all clients.  
    """  
    def \_\_init\_\_(self):  
        \# Store connections keyed by a unique client\_id (e.g., "user:user\_id:connection\_uuid")  
        self.active\_connections: Dict\[str, WebSocket\] \= {}  
        \# Optional: Store reverse lookup (e.g., user\_id \-\> set of client\_ids) for user-specific broadcasts  
        self.user\_connections: Dict\[str, Set\[str\]\] \= {} \# Example: user\_id \-\> {client\_id1, client\_id2}

    async def connect(self, client\_id: str, websocket: WebSocket, user\_id: str | None \= None):  
        """Accepts a new WebSocket connection and registers it."""  
        await websocket.accept()  
        self.active\_connections\[client\_id\] \= websocket  
        \# Optional: Track connections per user  
        if user\_id:  
            if user\_id not in self.user\_connections:  
                self.user\_connections\[user\_id\] \= set()  
            self.user\_connections\[user\_id\].add(client\_id)  
        logger.info(f"WebSocket connected: {client\_id} (User: {user\_id or 'N/A'})")

    def disconnect(self, client\_id: str, user\_id: str | None \= None):  
        """Removes a WebSocket connection."""  
        if client\_id in self.active\_connections:  
            del self.active\_connections\[client\_id\]  
            \# Optional: Remove from user tracking  
            if user\_id and user\_id in self.user\_connections:  
                self.user\_connections\[user\_id\].discard(client\_id)  
                if not self.user\_connections\[user\_id\]: \# Remove user entry if no connections left  
                    del self.user\_connections\[user\_id\]  
            logger.info(f"WebSocket disconnected: {client\_id} (User: {user\_id or 'N/A'})")  
        \# else: logger.debug(f"Attempted to disconnect non-existent client: {client\_id}")

    async def send\_personal\_message(self, message: dict | str, client\_id: str):  
        """Sends a message directly to a specific client connection."""  
        log \= logger.bind(target\_client\_id=client\_id)  
        websocket \= self.active\_connections.get(client\_id)  
        if websocket:  
            try:  
                if isinstance(message, dict):  
                    await websocket.send\_json(message)  
                else:  
                    await websocket.send\_text(message)  
                log.debug("Personal message sent successfully.")  
            except WebSocketDisconnect:  
                 log.warning("Client disconnected before message could be sent.")  
                 self.disconnect(client\_id) \# Clean up immediately  
            except Exception as e:  
                log.exception("Error sending personal message.")  
                \# Optionally disconnect on send error?  
                \# self.disconnect(client\_id)  
        else:  
            log.warning("Client not found for sending personal message.")

    async def broadcast(self, message: dict | str):  
        """Sends a message to all currently connected clients."""  
        log \= logger.bind(broadcast=True)  
        if not self.active\_connections:  
            log.debug("Broadcast skipped: No active connections.")  
            return

        log.info(f"Broadcasting message to {len(self.active\_connections)} client(s)...")  
        \# Create a list of send tasks to run concurrently  
        send\_tasks \= \[\]  
        \# Iterate over a copy of the keys in case disconnect modifies the dict  
        client\_ids \= list(self.active\_connections.keys())

        for client\_id in client\_ids:  
            websocket \= self.active\_connections.get(client\_id)  
            if websocket:  
                \# Prepare data based on type  
                send\_data \= message if isinstance(message, str) else json.dumps(message)  
                \# Add send task  
                send\_tasks.append(self.\_send\_to\_websocket(websocket, send\_data, client\_id))

        \# Run all send tasks concurrently  
        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        \# Process results and handle disconnections  
        disconnected\_clients \= \[\]  
        for i, result in enumerate(results):  
            client\_id \= client\_ids\[i\]  
            if isinstance(result, Exception):  
                 logger.error(f"Error broadcasting to client {client\_id}: {result}")  
                 \# Assume client disconnected if send failed, mark for removal  
                 disconnected\_clients.append(client\_id)  
            \# else: logger.debug(f"Broadcast successful to client {client\_id}")

        \# Clean up disconnected clients after broadcast attempt  
        for client\_id in disconnected\_clients:  
            self.disconnect(client\_id) \# Handles removal from active\_connections

    async def \_send\_to\_websocket(self, websocket: WebSocket, data: str, client\_id: str):  
        """Helper to send data and handle potential immediate disconnect."""  
        try:  
            await websocket.send\_text(data) \# Always send text (JSON dumped in broadcast)  
        except WebSocketDisconnect:  
             logger.warning(f"Client {client\_id} disconnected during broadcast send.")  
             raise \# Re-raise disconnect to be caught by gather  
        except Exception as e:  
             logger.error(f"Unexpected error sending to {client\_id}: {e}")  
             raise \# Re-raise other errors

    async def broadcast\_to\_user(self, message: dict | str, user\_id: str):  
        """Sends a message to all connections associated with a specific user\_id."""  
        log \= logger.bind(target\_user\_id=user\_id)  
        client\_ids \= self.user\_connections.get(user\_id, set())  
        if not client\_ids:  
            log.debug("No active connections found for user to broadcast to.")  
            return

        log.info(f"Broadcasting message to {len(client\_ids)} connection(s) for user {user\_id}...")  
        \# Similar logic to broadcast, but iterate over specific client\_ids  
        send\_tasks \= \[\]  
        client\_ids\_list \= list(client\_ids) \# Iterate over a copy

        for client\_id in client\_ids\_list:  
             websocket \= self.active\_connections.get(client\_id)  
             if websocket:  
                 send\_data \= message if isinstance(message, str) else json.dumps(message)  
                 send\_tasks.append(self.\_send\_to\_websocket(websocket, send\_data, client\_id))

        results \= await asyncio.gather(\*send\_tasks, return\_exceptions=True)

        disconnected\_clients \= \[\]  
        for i, result in enumerate(results):  
            client\_id \= client\_ids\_list\[i\]  
            if isinstance(result, Exception):  
                 logger.error(f"Error sending user broadcast to client {client\_id}: {result}")  
                 disconnected\_clients.append(client\_id)

        \# Clean up disconnected clients for this user  
        for client\_id in disconnected\_clients:  
            self.disconnect(client\_id, user\_id)

\# Singleton instance of the ConnectionManager  
manager \= ConnectionManager()  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/connection\_manager.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/listeners.py \---  
\`\`\`python  
\# promptos\_backend/app/websocket/listeners.py  
\# Listens to Redis Pub/Sub and broadcasts messages via ConnectionManager

from app.core.logging\_config import logger  
from app.core.redis\_client import get\_redis\_client, redis \# Import redis for type hint  
from app.websocket.connection\_manager import manager \# Import connection manager  
import asyncio  
import json

\# Flag to control the listener loop  
\_listener\_task: asyncio.Task | None \= None  
\_stop\_event \= asyncio.Event()

async def redis\_listener\_task():  
    """Listens to a Redis channel and broadcasts messages."""  
    log \= logger.bind(service="RedisListener")  
    log.info("Starting Redis listener task...")  
    redis\_client: Optional\[redis.Redis\] \= None \# Initialize  
    pubsub: Optional\[redis.client.PubSub\] \= None

    while not \_stop\_event.is\_set():  
        try:  
            \# Get Redis client (handles lazy init/reconnect attempt)  
            if redis\_client is None or not await redis\_client.ping():  
                 log.info("Attempting to get/reconnect Redis client...")  
                 redis\_client \= get\_redis\_client() \# Might raise if connection fails  
                 \# Re-subscribe if we reconnected  
                 if pubsub:  
                      await pubsub.unsubscribe() \# Clean previous state if any  
                      await pubsub.close()  
                 pubsub \= redis\_client.pubsub()  
                 \# TODO: Make channels configurable via settings  
                 await pubsub.subscribe("agent\_commands", "global\_notifications", "user\_updates") \# Example channels  
                 log.info("Subscribed to Redis channels.")

            \# Listen for messages with a timeout  
            message \= await pubsub.get\_message(ignore\_subscribe\_messages=True, timeout=1.0)  
            if message and isinstance(message.get("data"), (str, bytes)):  
                channel \= message.get("channel", b'').decode() \# Decode channel name  
                message\_data\_raw \= message\['data'\]  
                log.debug(f"Received raw message on channel '{channel}'")

                try:  
                    \# Decode if bytes, then parse JSON  
                    message\_data\_str \= message\_data\_raw.decode('utf-8') if isinstance(message\_data\_raw, bytes) else message\_data\_raw  
                    data\_dict \= json.loads(message\_data\_str)

                    \# \--- Message Routing Logic \---  
                    target\_user\_id \= data\_dict.get("target\_user\_id") \# Check for user-specific target

                    if target\_user\_id:  
                        \# Broadcast only to specified user's connections  
                        await manager.broadcast\_to\_user(data\_dict, target\_user\_id)  
                    elif channel \== "global\_notifications":  
                         \# Broadcast to everyone  
                         await manager.broadcast(data\_dict)  
                    else:  
                         \# Default: Broadcast to everyone if no specific target  
                         \# Or handle other channels differently  
                         log.debug(f"Broadcasting message from channel '{channel}' to all clients.")  
                         await manager.broadcast(data\_dict)

                except json.JSONDecodeError:  
                    log.error(f"Failed to decode JSON from Redis message on channel '{channel}': {message\_data\_raw\!r}")  
                except Exception as broadcast\_err:  
                     log.exception(f"Error processing/broadcasting message from channel '{channel}'")

            \# Yield control briefly  
            await asyncio.sleep(0.01)

        except redis.ConnectionError as conn\_err:  
             log.error(f"Redis connection error in listener: {conn\_err}. Retrying connection...")  
             \# Reset clients to trigger reconnection attempt in next loop iteration  
             redis\_client \= None  
             pubsub \= None  
             await asyncio.sleep(5) \# Wait before retrying  
        except RuntimeError as rt\_err: \# Catch errors from get\_redis\_client if connection fails badly  
             log.error(f"Failed to get Redis client in listener: {rt\_err}. Retrying...")  
             await asyncio.sleep(10)  
        except Exception as e:  
             log.exception("Unexpected error in Redis listener loop.")  
             await asyncio.sleep(5) \# Prevent fast spinning on unexpected errors

    \# \--- Cleanup on exit \---  
    log.info("Redis listener task shutting down.")  
    if pubsub:  
        try:  
            await pubsub.unsubscribe()  
            await pubsub.close()  
            log.info("Unsubscribed and closed Redis pubsub.")  
        except Exception as close\_err:  
             log.error(f"Error closing Redis pubsub: {close\_err}")

async def start\_redis\_command\_listener():  
    """Starts the Redis listener task if not already running."""  
    global \_listener\_task  
    if \_listener\_task is None or \_listener\_task.done():  
        logger.info("Initiating Redis listener task...")  
        \_stop\_event.clear()  
        \_listener\_task \= asyncio.create\_task(redis\_listener\_task())  
    else:  
         logger.warning("Redis listener task already running.")

async def stop\_redis\_command\_listener():  
    """Signals the Redis listener task to stop and waits for it."""  
    global \_listener\_task  
    if \_listener\_task and not \_listener\_task.done():  
        logger.info("Signaling Redis listener task to stop...")  
        \_stop\_event.set()  
        try:  
            \# Wait for the task to finish cleanly with a timeout  
            await asyncio.wait\_for(\_listener\_task, timeout=5.0)  
            logger.info("Redis listener task stopped gracefully.")  
        except asyncio.TimeoutError:  
            logger.warning("Redis listener task did not stop within timeout. Cancelling.")  
            \_listener\_task.cancel()  
            try:  
                await \_listener\_task \# Await cancellation  
            except asyncio.CancelledError:  
                 logger.info("Redis listener task cancellation confirmed.")  
            except Exception as e:  
                 logger.exception(f"Error awaiting cancelled listener task: {e}")  
        except Exception as e:  
             logger.exception(f"Error during Redis listener task shutdown: {e}")  
        finally:  
            \_listener\_task \= None \# Ensure task variable is cleared  
    else:  
        logger.info("Redis listener task not running or already stopped.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/websocket/listeners.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/celery\_app.py \---  
\`\`\`python  
\# promptos\_backend/app/worker/celery\_app.py  
from celery import Celery  
\# Import settings correctly  
from app.core.config import settings  
from app.core.logging\_config import logger \# Use configured logger

\# Ensure settings are loaded before Celery app is defined  
if not settings.CELERY\_BROKER\_URL or not settings.CELERY\_RESULT\_BACKEND:  
     logger.critical("FATAL: CELERY\_BROKER\_URL or CELERY\_RESULT\_BACKEND not configured\!")  
     \# Optionally raise error or provide defaults based on REDIS\_URL if that's the intent  
     \# For now, raise to ensure configuration is explicit  
     raise RuntimeError("Celery broker and backend URLs must be configured in settings.")

\# Define Celery app instance  
\# The first argument is the name of the current module \- important for task discovery  
\# Broker and backend are taken directly from settings  
celery\_app \= Celery(  
    "promptos\_backend.app.worker", \# Use module path name  
    broker=settings.CELERY\_BROKER\_URL,  
    backend=settings.CELERY\_RESULT\_BACKEND,  
    \# Automatically discover tasks in modules listed here (relative to Celery app instance location)  
    include=\['app.worker.tasks'\] \# Look for tasks in app/worker/tasks.py  
)

\# Configure Celery using settings object  
celery\_app.conf.update(  
    task\_serializer='json',  
    result\_serializer='json',  
    accept\_content=\['json'\],  
    timezone='UTC', \# Use UTC for consistency  
    enable\_utc=True,  
    \# Basic queue setup (can be expanded for multiple queues)  
    task\_default\_queue="default",  
    task\_default\_exchange="default",  
    task\_default\_routing\_key="default",  
    \# Reliability settings  
    task\_acks\_late=True, \# Acknowledge task \*after\* execution (requires idempotent tasks or careful handling)  
    task\_reject\_on\_worker\_lost=True, \# Requeue task if worker process dies unexpectedly  
    \# Performance settings  
    worker\_prefetch\_multiplier=1, \# Process one message at a time per worker process (good for long tasks)  
    worker\_max\_tasks\_per\_child=100, \# Restart worker process after 100 tasks to free memory  
    \# Logging \- prevent Celery from overriding Loguru setup  
    worker\_hijack\_root\_logger=False,  
    \# Task Defaults  
    task\_ignore\_result=True, \# Don't store results unless explicitly needed (saves backend storage)  
    task\_store\_errors\_even\_if\_ignored=True, \# Store errors even if result is ignored  
    task\_track\_started=True, \# Track when task starts execution  
    \# Retry Defaults  
    task\_default\_retry\_delay=60, \# Default retry delay in seconds  
    \# task\_autoretry\_for=(ConnectionError, TimeoutError), \# Example: Auto-retry specific exceptions  
    \# max\_retries=3, \# Default max retries for auto-retry  
)

\# Example health check task (can be in tasks.py too)  
@celery\_app.task(bind=True, name="health\_check")  
def health\_check\_task(self):  
    \# Use Celery's built-in task logger or Loguru  
    logger.info(f"Celery health check task running. Task ID: {self.request.id}")  
    return {"status": "ok"}

logger.info(f"Celery app configured: Broker={settings.CELERY\_BROKER\_URL}, Backend={settings.CELERY\_RESULT\_BACKEND}")

\# Optional: Define Celery Beat schedule if using periodic tasks  
\# from datetime import timedelta  
\# celery\_app.conf.beat\_schedule \= {  
\#     'cleanup-every-hour': {  
\#         'task': 'app.worker.tasks.cleanup\_old\_data', \# Task defined in tasks.py  
\#         'schedule': timedelta(hours=1),  
\#         \# 'args': (arg1, arg2), \# Optional arguments  
\#     },  
\# }  
\# celery\_app.conf.timezone \= 'UTC' \# Ensure Beat uses UTC

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/celery\_app.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/tasks.py \---  
\`\`\`python  
\# promptos\_backend/app/worker/tasks.py  
from app.worker.celery\_app import celery\_app  
\# Use Loguru logger configured in core  
from app.core.logging\_config import logger  
import time  
import asyncio \# Import asyncio for async tasks

\# Example synchronous task  
@celery\_app.task(bind=True, name="process\_data\_task")  
def process\_data(self, data: dict):  
    """Example background task processing some data."""  
    task\_id \= self.request.id  
    log \= logger.bind(celery\_task\_id=task\_id, task\_name="process\_data\_task")  
    log.info(f"Starting sync data processing for data ID: {data.get('id', 'N/A')}")  
    try:  
        \# Simulate synchronous work  
        time.sleep(2)  
        result \= {  
            "processed": True,  
            "input\_id": data.get('id'),  
            "result\_value": data.get('value', 0\) \* 2,  
            "task\_id": task\_id  
        }  
        log.success("Sync data processing completed successfully.")  
        return result \# Result stored in backend only if task\_ignore\_result=False or explicitly requested  
    except Exception as e:  
        \# Log full exception details  
        log.exception("Error during sync data processing task.")  
        \# Optional: Retry the task  
        \# try:  
        \#     raise self.retry(exc=e, countdown=60, max\_retries=3)  
        \# except MaxRetriesExceededError:  
        \#     log.error("Task failed after max retries.")  
        \# Re-raise exception to mark task as FAILED in Celery  
        raise e

\# Example asynchronous task (requires worker that supports async, e.g., gevent/eventlet or running Celery with async)  
\# Note: Standard Celery worker doesn't directly support asyncio tasks.  
\# You might need to run async functions within the sync task using asyncio.run()  
\# OR configure Celery worker with eventlet/gevent pool.  
\# Let's show the asyncio.run() approach within a sync task for broader compatibility.

@celery\_app.task(bind=True, name="generate\_embedding\_task")  
def generate\_embedding\_task(self, text\_id: str, text\_content: str):  
    """  
    Generates embedding for text content using an async function.  
    Runs the async function within the synchronous Celery task.  
    """  
    task\_id \= self.request.id  
    log \= logger.bind(celery\_task\_id=task\_id, task\_name="generate\_embedding\_task", text\_id=text\_id)  
    log.info("Starting embedding generation task wrapper.")

    async def run\_async\_embedding():  
        \# Import service within the async function if needed, or ensure global availability  
        from app.services.embedding\_service import generate\_embedding  
        log.debug("Calling async generate\_embedding...")  
        return await generate\_embedding(text\_content)

    try:  
        \# Run the async function using asyncio.run() from the sync task context  
        embedding \= asyncio.run(run\_async\_embedding())

        if embedding:  
            log.success("Embedding generated successfully via async call.")  
            \# TODO: Store embedding in database associated with text\_id  
            \# Example (needs async DB client available or run in another async context):  
            \# try:  
            \#      await store\_embedding\_in\_db(text\_id, embedding) \# Needs implementation  
            \#      log.info("Embedding stored successfully.")  
            \# except Exception as db\_err:  
            \#      log.exception("Failed to store generated embedding in DB.")  
            \#      \# Decide if this failure should fail the whole task

            return {"text\_id": text\_id, "embedding\_length": len(embedding), "status": "success"}  
        else:  
            log.error("Embedding generation failed (async function returned None).")  
            return {"text\_id": text\_id, "status": "failed", "error": "Embedding generation failed."}

    except Exception as e:  
        log.exception("Error during async embedding generation task.")  
        raise e \# Re-raise to mark task as FAILED

\# \--- Add your other Celery tasks below \---

\# @celery\_app.task(name="send\_notification")  
\# def send\_notification\_task(user\_id: str, message: str):  
\#     log \= logger.bind(celery\_task\_id=self.request.id, task\_name="send\_notification", user\_id=user\_id)  
\#     log.info("Sending notification...")  
\#     \# ... implementation ...  
\#     log.info("Notification sent.")

\# @celery\_app.task(name="cleanup\_old\_data")  
\# def cleanup\_old\_data():  
\#      log \= logger.bind(celery\_task\_id=self.request.id, task\_name="cleanup\_old\_data")  
\#      log.info("Running cleanup task...")  
\#      \# ... implementation ...  
\#      log.info("Cleanup task finished.")

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/app/worker/tasks.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/gunicorn\_conf.py \---  
\`\`\`python  
\# promptos\_backend/gunicorn\_conf.py  
import os  
import multiprocessing  
\# Try to import settings, handle potential import error during build/early stages  
try:  
    from app.core.config import settings  
    \_settings\_loaded \= True  
except ImportError:  
    \# Fallback defaults if settings cannot be imported (e.g., during initial setup)  
    print("Warning: Could not import settings for Gunicorn config, using defaults.")  
    \_settings\_loaded \= False  
    \# Define a simple fallback object  
    class FallbackSettings:  
        GUNICORN\_BIND \= '0.0.0.0:8000'  
        GUNICORN\_WORKERS \= None  
        GUNICORN\_WORKER\_CLASS \= 'uvicorn.workers.UvicornWorker'  
        LOG\_LEVEL \= 'info'  
    settings \= FallbackSettings()

\# Calculate workers based on CPU cores  
\# Multiply by 2 and add 1 is a common starting point (adjust based on workload)  
\_workers\_default \= (multiprocessing.cpu\_count() \* 2\) \+ 1  
workers\_from\_env \= getattr(settings, 'GUNICORN\_WORKERS', None)

\# Determine configuration values, using defaults if settings weren't loaded or keys are missing  
bind \= getattr(settings, 'GUNICORN\_BIND', '0.0.0.0:8000')  
\# Use env var if set and valid, otherwise calculate default  
workers \= workers\_from\_env if isinstance(workers\_from\_env, int) and workers\_from\_env \> 0 else \_workers\_default  
worker\_class \= getattr(settings, 'GUNICORN\_WORKER\_CLASS', 'uvicorn.workers.UvicornWorker')  
loglevel \= getattr(settings, 'LOG\_LEVEL', 'info').lower()

\# Logging \- Redirect Gunicorn logs to stdout/stderr for container logging capture  
accesslog \= '-'  
errorlog \= '-'  
\# Use a detailed log format consistent with common proxy logs  
access\_log\_format \= '%(h)s %(l)s %(u)s %(t)s "%(r)s" %(s)s %(b)s "%(f)s" "%(a)s" RT:%(L)s ms'

\# Worker settings  
timeout \= 120 \# Increase timeout for potentially long API requests or agent processing  
keepalive \= 5 \# TCP keepalive seconds

\# Preload app can save memory but might cause issues with some libraries (e.g., DB connections on fork)  
\# Test thoroughly if you enable this. Default is False.  
preload\_app \= False

\# Optional: Worker lifecycle hooks (e.g., to re-initialize DB connections if preload\_app=True)  
\# def post\_fork(server, worker):  
\#     \# Example: Re-initialize DB connection pool in worker process  
\#     pass

\# def pre\_fork(server, worker):  
\#     pass

\# Print final configuration being used  
print("-" \* 40\)  
print(f"Gunicorn Configuration:")  
print(f"  Binding to: {bind}")  
print(f"  Workers: {workers} (CPU cores: {multiprocessing.cpu\_count()})")  
print(f"  Worker Class: {worker\_class}")  
print(f"  Log Level: {loglevel}")  
print(f"  Timeout: {timeout}s")  
print(f"  Preload App: {preload\_app}")  
if not \_settings\_loaded:  
    print("  WARNING: Settings module could not be loaded, using fallback defaults.")  
print("-" \* 40\)

\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/gunicorn\_conf.py \---

\--- START OF FILE AgentOS\_Fusion/promptos\_backend/pyproject.toml \---  
\`\`\`toml  
\# promptos\_backend/pyproject.toml  
\[tool.ruff\]  
\# Base configuration for Ruff linter and formatter  
line-length \= 88  
select \= \[  
    "E", "W", \# pycodestyle errors and warnings  
    "F",      \# pyflakes  
    "I",      \# isort  
    "C4",     \# flake8-comprehensions  
    "B",      \# flake8-bugbear (potential bugs)  
    "UP",     \# pyupgrade (syntax upgrades)  
    "ANN",    \# flake8-annotations (type hint checks)  
    "S",      \# bandit (security checks)  
    "SIM",    \# flake8-simplify  
    "T20",    \# flake8-print  
    "RUF",    \# Ruff-specific rules  
\]  
ignore \= \[  
    "E501",   \# Line too long (handled by formatter)  
    "B008",   \# Function calls in argument defaults (sometimes ok in FastAPI)  
    "ANN101", \# Missing type hint for self  
    "ANN102", \# Missing type hint for cls  
    "ANN401", \# Dynamically typed expressions (Any) \- allow for now  
    "S101",   \# Assertions (allow in tests)  
    "F401",   \# Unused imports (allow in \_\_init\_\_.py)  
    \# Add specific ignores as needed per project style/libraries  
    \# "ANN201", \# Missing return type annotation for public function  
\]  
\# Specify source code directories  
src \= \["app", "tests"\] \# Include tests if they exist

\# Exclude specific files or patterns if needed  
\# exclude \= \["alembic/"\]

\# Configure the formatter  
\[tool.ruff.format\]  
quote-style \= "double"  
indent-style \= "space"  
\# docstring-code-format \= true \# Format code examples in docstrings

\# Configure isort within Ruff  
\[tool.ruff.isort\]  
\# Known third-party libraries (helps isort group them)  
known-third-party \= \["fastapi", "pydantic", "loguru", "motor", "redis", "celery", "jose", "passlib", "httpx", "openai", "tavily", "pytest", "aiofiles", "slowapi", "gunicorn", "bson", "uvicorn"\]

\# Mypy static type checking configuration  
\[tool.mypy\]  
python\_version \= "3.11"  
\# Basic checks  
warn\_return\_any \= true  
warn\_unused\_configs \= true  
\# Start with ignoring missing imports, make stricter later  
ignore\_missing\_imports \= true  
\# Target directories  
files \= \["app", "tests"\]  
exclude \= \["venv", ".venv", ".\*/\_\_pycache\_\_", "build", "dist"\]

\# Enable stricter checks gradually:  
\# disallow\_untyped\_defs \= false  
\# check\_untyped\_defs \= false  
\# disallow\_incomplete\_defs \= false  
\# no\_implicit\_optional \= true

\# Handle missing stubs for specific libraries  
\[\[tool.mypy.overrides\]\]  
module \= \[  
    "motor.\*",  
    "celery.\*",  
    "redis.\*",  
    "jose.\*",  
    "passlib.\*",  
    "slowapi.\*",  
    "aiofiles.\*",  
    "bson.\*",  
    "tavily.\*", \# If using tavily-python  
    "gunicorn.\*",  
    "setuptools.\*", \# If used in build scripts  
    \# Add other libraries without stubs here  
\]  
ignore\_missing\_imports \= true

\# Pydantic plugin for better model checking  
plugins \= \["pydantic.mypy"\]

\# Pytest configuration  
\[tool.pytest.ini\_options\]  
minversion \= "7.0"  
\# Default options: show extra info (-ra), quiet (-q), measure coverage (--cov)  
\# Fail if coverage is below 70%  
addopts \= "-ra \-q \--cov=app \--cov-report=term-missing \--cov-fail-under=70"  
testpaths \= \["tests"\] \# Directory containing tests  
python\_files \= "test\_\*.py" \# Test file pattern  
asyncio\_mode \= "auto" \# Enable asyncio test support via pytest-asyncio  
\# Filter out common warnings during tests (adjust as needed)  
filterwarnings \= \[  
    "ignore::DeprecationWarning",  
    \# "error:::.\*" \# Uncomment to treat all warnings as errors  
\]  
\# Add environment variables for tests if needed (use .env for secrets)  
\# env \= \[  
\#     "ENV\_MODE=test",  
\# \]

\# Coverage.py configuration (used by pytest-cov)  
\[tool.coverage.run\]  
branch \= true \# Measure branch coverage  
source \= \["app"\] \# Source directory to measure  
omit \= \[  
    "app/main.py",  
    "app/core/config.py",  
    "app/db/mongo\_client.py",  
    "app/core/redis\_client.py",  
    "app/core/logging\_config.py",  
    "app/core/csrf\_utils.py",  
    "app/worker/celery\_app.py",  
    "app/api/v1/api.py",  
    "app/api/v1/endpoints/websocket\_endpoints.py", \# Hard to unit test WS  
    "app/websocket/\*",  
    "app/\_\_init\_\_.py",  
    "app/\*/\_\_init\_\_.py",  
    "app/services/memory\_resolver.py", \# Omit sketch file  
    \# Add specific files or patterns to exclude from coverage measurement  
    \# "\*/tests/\*",  
    \# "\*/testing/\*",  
\]

\[tool.coverage.report\]  
fail\_under \= 70 \# Must match addopts coverage threshold  
show\_missing \= true \# Show line numbers that are not covered  
\# Optional: exclude specific lines (e.g., debug logs, abstract methods)  
\# exclude\_lines \= \[  
\#     "pragma: no cover",  
\#     "if \_\_name\_\_ \== .\_\_main\_\_.:",  
\#     "raise NotImplementedError",  
\#     "logger.debug",  
\# \]

\# Optional: Generate HTML report for detailed browsing  
\# \[tool.coverage.html\]  
\# directory \= "coverage\_html\_report"

\# Standard Python build system configuration  
\[build-system\]  
requires \= \["setuptools\>=61.0", "wheel"\] \# Specify modern setuptools  
build-backend \= "setuptools.build\_meta"  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/promptos\_backend/pyproject.toml \---

\--- START OF FILE AgentOS\_Fusion/README.md \---  
\`\`\`markdown  
\# AgentOS Fusion

\#\# Overview

AgentOS Fusion is a multi-component system designed for building and deploying AI-powered applications. It integrates a robust backend API, a dedicated user management service, and a frontend interface.

This repository contains the core backend (\`promptos\_backend\`), the user/profile management service (\`agentos-pessoas\`), and the frontend application (\`fusion\_app\`).

\#\# Components

\-   \*\*\`agentos-pessoas\`\*\*: Microservice built with FastAPI for managing user profiles, roles, and permissions. Uses MongoDB for persistence.  
\-   \*\*\`fusion\_app\`\*\*: Frontend application (Vue.js \+ Vite) providing the user interface for interacting with the system. Served via Nginx.  
\-   \*\*\`promptos\_backend\`\*\*: The main backend API (FastAPI) handling core logic, AI agent interactions, tool execution (MCP), data persistence (MongoDB, Redis), WebSocket communication, file management, and user authentication (JWT).

\#\# Features (Backend Focused)

\-   ✅ \*\*Production-Ready:\*\* FastAPI, Gunicorn, async operations.  
\-   🔒 \*\*Secure:\*\* JWT Authentication, CSRF Protection (Double Submit Cookie), Password Hashing (bcrypt), Path Traversal Prevention.  
\-   🧠 \*\*AI Agent Ready:\*\* Tool execution framework (MCP), vector search integration hooks (MongoDB Atlas), OpenAI client integration.  
\-   💾 \*\*Data Persistence:\*\* MongoDB (Motor) for primary data, Redis for caching and potentially Celery backend.  
\-   🗄️ \*\*File Management:\*\* User-specific storage with quota management, upload/download/generate/zip capabilities.  
\-   🔄 \*\*Real-time:\*\* WebSocket support for pushing updates to connected clients (JWT secured).  
\-   ⚙️ \*\*Async Tasks:\*\* Celery integration for background job processing.  
\-   🔧 \*\*Configurable:\*\* Settings managed via Pydantic Settings (from \`.env\` files).  
\-   📊 \*\*Observability:\*\* Structured logging with Loguru and Trace ID injection.  
\-   ⚖️ \*\*Rate Limiting:\*\* Basic rate limiting via SlowAPI.  
\-   🐳 \*\*Dockerized:\*\* Dockerfiles provided for backend, frontend, and \`agentos-pessoas\`. \`docker-compose.yml\` for local development stack.  
\-   ✅ \*\*Quality Assurance:\*\* Configured for Ruff (lint/format), Mypy (type check), Pytest+Cov (testing). Includes basic GitHub Actions CI workflow.

\#\# Getting Started

\#\#\# Prerequisites

\-   Docker & Docker Compose  
\-   Python 3.11+  
\-   Node.js & Yarn (for frontend development)  
\-   Access to MongoDB (local instance or Atlas)  
\-   Access to Redis (local instance or cloud provider)  
\-   OpenAI API Key (and other external service keys as needed)  
\-   Railway CLI (optional, for Railway deployment)

\#\#\# Local Development Setup

1\.  \*\*Clone the repository:\*\*  
    \`\`\`bash  
    git clone \<your-repo-url\>  
    cd AgentOS\_Fusion  
    \`\`\`  
2\.  \*\*Configure Environment Variables:\*\*  
    \*   Copy \`promptos\_backend/.env.example\` to \`promptos\_backend/.env\`.  
    \*   Copy \`agentos-pessoas/.env.example\` (create if needed, based on \`schemas/base.py\`) to \`agentos-pessoas/.env.pessoas\`.  
    \*   Edit the \`.env\` files and fill in your actual database URIs, secrets (generate a strong \`SECRET\_KEY\` and \`JWT\_SECRET\`), API keys, etc.  
3\.  \*\*Build and Run with Docker Compose:\*\* (Recommended for full stack)  
    \`\`\`bash  
    docker-compose up \--build \-d  
    \`\`\`  
    This will build images and start the backend, \`agentos-pessoas\`, frontend (Nginx), MongoDB, and Redis containers.  
4\.  \*\*Access Services:\*\*  
    \*   Frontend: \`http://localhost:\<FRONTEND\_PORT\>\` (Check \`docker-compose.yml\` for frontend port, often 3000 or similar)  
    \*   Backend API Docs: \`http://localhost:8000/docs\`  
    \*   Pessoas API Docs: \`http://localhost:8001/docs\` (Assuming default port 8001\)

\#\#\# Running Services Individually (Alternative)

Refer to the README files within each component directory (\`promptos\_backend\`, \`agentos-pessoas\`, \`fusion\_app\`) for specific instructions on running them outside of Docker Compose (useful for debugging specific services).

\#\# Deployment (Railway)

See \`README\_RAILWAY.md\` for detailed instructions on deploying to Railway using the provided Dockerfiles and configuration.

\#\# 🌐 CORS Configuration

Cross-Origin Resource Sharing (CORS) is handled by the FastAPI backends (\`promptos\_backend\` and \`agentos-pessoas\`). The allowed origins are configured via the \`CORS\_ORIGINS\` environment variable in their respective \`.env\` files (or Railway environment variables).

\-   Set \`CORS\_ORIGINS\` to a comma-separated list of allowed frontend URLs (e.g., \`http://localhost:5173,https://your-frontend.com\`).  
\-   For development, you might use \`\*\` (wildcard), but \*\*this is insecure and NOT recommended for production\*\*. Ensure you restrict origins in your production environment.

\#\# Testing & Quality

\-   \*\*Linting/Formatting:\*\* Use Ruff (\`ruff check .\`, \`ruff format .\`) within each Python service directory (\`promptos\_backend\`, \`agentos-pessoas\`). Configured in \`promptos\_backend/pyproject.toml\`.  
\-   \*\*Type Checking:\*\* Use Mypy (\`mypy .\`) within each Python service directory. Configured in \`promptos\_backend/pyproject.toml\`.  
\-   \*\*Testing:\*\* Run tests using Pytest (\`pytest\`) within each Python service directory. Configured in \`promptos\_backend/pyproject.toml\`. Tests should be located in a \`tests/\` subdirectory.  
\-   \*\*CI:\*\* A basic GitHub Actions workflow (\`.github/workflows/ci.yml\`) is provided to run linting, type checking, and tests automatically on push/pull request.

\#\# Contributing

Please refer to the contribution guidelines (if available) before submitting pull requests.

\#\# License

This project is licensed under the MIT License \- see the \`LICENSE\` file for details (assuming one exists).  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/README.md \---

\--- START OF FILE AgentOS\_Fusion/README\_RAILWAY.md \---  
\`\`\`markdown  
\# Deploying AgentOS Fusion with Railway

This guide assumes you have a Railway account and the \[Railway CLI\](https://docs.railway.app/develop/cli) installed and authenticated.

\#\# Deployment Strategy

We will deploy the three main components (\`promptos\_backend\`, \`agentos-pessoas\`, \`fusion\_app\`) as separate services within a single Railway project. We will also add managed MongoDB and Redis database services via Railway plugins.

\#\# Steps

1\.  \*\*Clone the Repository:\*\*  
    \`\`\`bash  
    git clone \<your-repo-url\>  
    cd AgentOS\_Fusion  
    \`\`\`

2\.  \*\*Create Railway Project:\*\*  
    \*   Using the CLI in the root \`AgentOS\_Fusion\` directory:  
        \`\`\`bash  
        railway init  
        \`\`\`  
        Choose a project name (e.g., \`agentos-fusion\`). Railway might detect the services based on Dockerfiles, but we'll configure them manually for clarity.  
    \*   Or, create a new empty project via the Railway dashboard.

3\.  \*\*Add Database Services:\*\*  
    \*   In your Railway project dashboard, click "Add New" \-\> "Database".  
    \*   Select "MongoDB" and add it. Note the \*\*Connection URL\*\* (Internal Connection String) provided.  
    \*   Select "Redis" and add it. Note the \*\*Connection URL\*\* provided.

4\.  \*\*Configure \`promptos\_backend\` Service:\*\*  
    \*   In Railway, add a new service or configure an auto-detected one.  
    \*   \*\*Source:\*\* Link to your GitHub repository.  
    \*   \*\*Build Settings:\*\*  
        \*   Root Directory: \`promptos\_backend\`  
        \*   Builder: \`Dockerfile\`  
        \*   Dockerfile Path: \`promptos\_backend/Dockerfile\` (should be auto-detected if Root Directory is set)  
    \*   \*\*Variables (Environment Variables):\*\*  
        \*   \`SECRET\_KEY\`: \*\*Generate a strong secret key\*\* (e.g., \`openssl rand \-hex 32\`) and add it here (mark as secret).  
        \*   \`MONGODB\_URI\`: Paste the \*\*Internal Connection String\*\* from the Railway MongoDB service created in step 3\.  
        \*   \`REDIS\_URL\`: Paste the \*\*Internal Connection String\*\* from the Railway Redis service created in step 3\.  
        \*   \`OPENAI\_API\_KEY\`: Your OpenAI key (mark as secret).  
        \*   \`CORS\_ORIGINS\`: The \*\*public URL\*\* of your deployed \`fusion\_app\` service (e.g., \`https://fusion-app-prod.up.railway.app\`). Do \*\*NOT\*\* use \`\*\` in production.  
        \*   \*Add any other required variables\* from \`promptos\_backend/.env.example\` (e.g., \`TAVILY\_API\_KEY\`, file settings if defaults need changing).  
    \*   \*\*Deployments:\*\* Ensure "Auto Deploy" is enabled if desired (deploys on push to the linked branch).  
    \*   \*\*Networking:\*\* Railway should automatically expose port 8000 (defined in \`gunicorn\_conf.py\` and Dockerfile). Generate a public domain name for this service.

5\.  \*\*Configure \`agentos-pessoas\` Service:\*\*  
    \*   Add another new service in Railway.  
    \*   \*\*Source:\*\* Link to your GitHub repository.  
    \*   \*\*Build Settings:\*\*  
        \*   Root Directory: \`agentos-pessoas\`  
        \*   Builder: \`Dockerfile\` (You'll need to create one for this service \- see example below)  
        \*   Dockerfile Path: \`agentos-pessoas/Dockerfile\`  
    \*   \*\*Variables:\*\*  
        \*   \`JWT\_SECRET\`: Use the \*\*SAME\*\* strong secret key generated for \`SECRET\_KEY\` in the backend service (mark as secret).  
        \*   \`MONGODB\_URI\`: Paste the \*\*Internal Connection String\*\* from the Railway MongoDB service.  
        \*   \`MONGO\_DB\_NAME\`: \`agentos\_pessoas\` (or customize).  
        \*   \*Add other variables if needed by this service\*.  
    \*   \*\*Networking:\*\* This service might only need internal access. You can choose \*not\* to generate a public domain if it's only called by \`promptos\_backend\`. \`promptos\_backend\` can reach it via its internal service name (e.g., \`http://agentos-pessoas:8001\`). Ensure the internal port (8001 by default in \`main.py\`) is accessible.

6\.  \*\*Configure \`fusion\_app\` Service (Frontend):\*\*  
    \*   Add another new service.  
    \*   \*\*Source:\*\* Link to your GitHub repository.  
    \*   \*\*Build Settings:\*\*  
        \*   Root Directory: \`fusion\_app\`  
        \*   Builder: \`Dockerfile\`  
        \*   Dockerfile Path: \`fusion\_app/Dockerfile.frontend\`  
    \*   \*\*Variables:\*\*  
        \*   \`VITE\_API\_URL\`: The \*\*public URL\*\* generated for your \`promptos\_backend\` service (e.g., \`https://your-backend-domain.up.railway.app/api/v1\`).  
        \*   \`VITE\_WEBSOCKET\_URL\`: The \*\*public WebSocket URL\*\* for your \`promptos\_backend\` service (using \`wss://\`, e.g., \`wss://your-backend-domain.up.railway.app/api/v1/ws/updates\`).  
    \*   \*\*Networking:\*\* Railway should automatically expose port 80 (from Nginx). Generate a public domain name for this service. This will be the main URL users access.

7\.  \*\*Trigger Deployment:\*\*  
    \*   Commit and push all the latest code changes (including the necessary Dockerfiles and configurations) to your linked GitHub branch.  
    \*   Railway should automatically trigger builds and deployments for each service configured with Auto Deploy. Monitor the deployment logs in the Railway dashboard.

\#\# Example Dockerfile for \`agentos-pessoas\`

Create \`AgentOS\_Fusion/agentos-pessoas/Dockerfile\`:

\`\`\`dockerfile  
\# agentos-pessoas/Dockerfile  
FROM python:3.11-slim  
ENV PYTHONUNBUFFERED 1  
WORKDIR /app

COPY requirements.txt .  
RUN pip install \--no-cache-dir \--upgrade pip && \\  
    pip install \--no-cache-dir \-r requirements.txt

COPY . .

\# Use port 8001 by default for this service  
EXPOSE 8001  
\# Run using Uvicorn directly (Gunicorn setup not included for this simpler service)  
CMD \["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8001"\]  
\`\`\`

\#\# Important Notes

\*   \*\*Secrets:\*\* Always mark sensitive environment variables (API Keys, JWT Secrets, Database Passwords) as \*\*secrets\*\* in the Railway variable settings.  
\*   \*\*Internal Communication:\*\* Railway services within the same project can typically communicate using the service name as the hostname (e.g., \`http://promptos-backend:8000\`, \`http://agentos-pessoas:8001\`). Verify this in the Railway documentation or networking settings. The Nginx proxy in \`fusion\_app\` relies on this.  
\*   \*\*CORS:\*\* Ensure \`CORS\_ORIGINS\` in the backend variables correctly lists the public URL of the deployed \`fusion\_app\`.  
\*   \*\*Database Indexing:\*\* The \`lifespan\` managers attempt to create indexes on startup. Monitor logs for the first deployment to ensure this succeeds.  
\*   \*\*File Storage (\`USER\_FILES\_BASE\_PATH\`):\*\* The default path \`/data/agentos\_user\_files\` assumes a persistent volume mounted at \`/data\` or that ephemeral storage is acceptable. For persistent user files on Railway, you will need to configure and attach a \*\*Volume\*\* to the \`promptos\_backend\` service and update \`USER\_FILES\_BASE\_PATH\` to point within that mounted volume (e.g., \`/data/user\_files\`).

This setup provides a robust deployment foundation on Railway. Monitor logs and adjust resources as needed based on application performance.  
\`\`\`  
\--- END OF FILE AgentOS\_Fusion/README\_RAILWAY.md \---

\---

Este conjunto representa o estado final e consolidado que desenvolvemos, incorporando todas as correções e melhorias discutidas. Espero que agora fique claro e funcional para você. Boa sorte\!