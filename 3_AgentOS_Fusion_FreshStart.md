Okay, Engenheira. Preparando a geração dos três módulos (\`agentos-pessoas\`, \`agentos-office\`, \`agentos-delivery\`) com base na arquitetura canônica do \`agentos-finance\`.

A estrutura será rigorosamente mantida, incluindo a modularidade, logging, autenticação e preparação para produção. O código conterá placeholders lógicos onde integrações complexas (LLM, VOX) ou lógica de negócios detalhada seriam implementadas, mas a arquitetura e as interfaces estarão completas.

\---

\#\#\# Módulo 1: \`agentos-pessoas\`

Este serviço gerencia perfis de usuários e suas roles no ecossistema AgentOS.

\`\`\`python  
\# agentos-pessoas/main.py  
\# \=======================  
import time  
import uuid  
from fastapi import FastAPI, Request, Depends  
from fastapi.middleware.cors import CORSMiddleware  
from starlette.middleware.base import BaseHTTPMiddleware  
from loguru import logger

\# Configuração inicial do logger (será configurado corretamente pelo logger.py)  
from logs.logger import setup\_logging  
from routes import profiles, roles, integrations  \# Importa os roteadores  
from schemas.base import Settings  \# Para carregar configurações (ex: JWT secret)  
\# from utils.auth import verify\_token \# Placeholder para função/classe de verificação JWT  
\# from utils.prometheus import setup\_metrics \# Placeholder para métricas Prometheus

\# Carregar configurações (idealmente de .env ou similar)  
settings \= Settings()

\# Configurar logging  
setup\_logging(service\_name="agentos-pessoas")

app \= FastAPI(  
    title="AgentOS \- Módulo Pessoas",  
    description="Serviço para gerenciamento de perfis e roles.",  
    version="1.0.0",  
)

\# \--- Middlewares \---

\# Middleware para adicionar Trace ID e logar requisições/respostas  
class LoggingMiddleware(BaseHTTPMiddleware):  
    async def dispatch(self, request: Request, call\_next):  
        trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
        with logger.contextualize(trace\_id=trace\_id):  
            start\_time \= time.time()  
            logger.info(f"Recebida requisição: {request.method} {request.url.path}")  
            try:  
                response \= await call\_next(request)  
                process\_time \= time.time() \- start\_time  
                response.headers\["X-Trace-ID"\] \= trace\_id  
                logger.info(  
                    f"Requisição finalizada: {request.method} {request.url.path} "  
                    f"Status={response.status\_code} Tempo={process\_time:.4f}s"  
                )  
                return response  
            except Exception as e:  
                logger.exception(f"Erro não tratado na requisição: {request.method} {request.url.path}")  
                \# Idealmente, retornar uma resposta de erro padronizada aqui  
                raise e

\# Middleware de Autenticação (Exemplo Simples \- Substituir por implementação JWT real)  
async def auth\_middleware(request: Request, call\_next):  
    \# Simulação: Em produção, implementaria a validação JWT  
    auth\_header \= request.headers.get("Authorization")  
    user\_info \= {"id": "guest", "roles": \["guest"\]} \# Default não autenticado  
    if auth\_header and auth\_header.startswith("Bearer "):  
        token \= auth\_header.split(" ")\[1\]  
        try:  
            \# payload \= verify\_token(token, settings.JWT\_SECRET) \# Chamar a função de verificação real  
            \# user\_info \= {"id": payload.get("sub"), "roles": payload.get("roles", \[\])}  
            \# Simulação de usuário autenticado (admin para testes)  
            if token \== "valid-admin-token":  
                 user\_info \= {"id": "admin-user-id", "roles": \["admin", "user"\]}  
            elif token \== "valid-user-token":  
                 user\_info \= {"id": "normal-user-id", "roles": \["user", "cliente"\]}  
            \# Adiciona informações do usuário ao estado da requisição  
            request.state.user \= user\_info  
            logger.info(f"Usuário autenticado: ID={user\_info\['id'\]}, Roles={user\_info\['roles'\]}")  
        except Exception as e: \# Capturar exceções específicas de JWT (ExpiredSignatureError, InvalidTokenError)  
             logger.warning(f"Falha na autenticação JWT: {e}")  
             \# Pode negar a requisição aqui se necessário ou deixar passar como guest  
             request.state.user \= user\_info \# Mantém como guest se falhar  
    else:  
        request.state.user \= user\_info \# Usuário não autenticado/guest  
        logger.info("Nenhum token de autenticação fornecido.")

    response \= await call\_next(request)  
    return response

\# Adicionar Middlewares  
app.add\_middleware(LoggingMiddleware)  
app.add\_middleware(BaseHTTPMiddleware, dispatch=auth\_middleware)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# Configurar origens permitidas em produção  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# Configurar métricas Prometheus (se necessário)  
\# setup\_metrics(app) \# Exemplo: \`starlette\_prometheus\`

\# \--- Roteadores \---  
app.include\_router(profiles.router, prefix="/v1/profiles", tags=\["Profiles"\])  
app.include\_router(roles.router, prefix="/v1/roles", tags=\["Roles"\])  
app.include\_router(integrations.router, prefix="/v1/integrations", tags=\["Integrations"\])

\# \--- Rotas Base \---  
@app.get("/", tags=\["Health Check"\])  
async def read\_root():  
    """ Endpoint raiz para verificação de saúde do serviço. """  
    logger.info("Health check acessado.")  
    return {"status": "ok", "service": "agentos-pessoas", "version": app.version}

\# \--- Inicialização (opcional) \---  
@app.on\_event("startup")  
async def startup\_event():  
    """ Ações a serem executadas na inicialização do serviço. """  
    logger.info("Iniciando serviço agentos-pessoas...")  
    \# Exemplo: Conectar ao banco de dados, inicializar caches, etc.  
    pass

@app.on\_event("shutdown")  
async def shutdown\_event():  
    """ Ações a serem executadas no encerramento do serviço. """  
    logger.info("Encerrando serviço agentos-pessoas...")  
    \# Exemplo: Fechar conexões com banco de dados, limpar recursos.  
    pass

\# Para execução local (ex: uvicorn main:app \--reload)  
\# if \_\_name\_\_ \== "\_\_main\_\_":  
\#     import uvicorn  
\#     uvicorn.run(app, host="0.0.0.0", port=8001)

\`\`\`

\`\`\`python  
\# agentos-pessoas/routes/profiles.py  
\# \=================================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.profile import ProfileCreate, ProfileUpdate, ProfileRead, ProfileFilter  
from schemas.base import MsgDetail \# Esquema padrão para mensagens/erros  
from services.profile\_service import ProfileService  
from utils.auth import get\_current\_active\_user, require\_role \# Funções de Auth

router \= APIRouter()

\# \--- Dependências \---  
\# Instancia o serviço (pode usar injeção de dependência mais avançada)  
def get\_profile\_service():  
    return ProfileService()

\# \--- Endpoints \---

@router.post(  
    "/",  
    response\_model=ProfileRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Criar novo perfil",  
    dependencies=\[Depends(require\_role(\["admin"\]))\], \# Só admin pode criar perfis  
)  
async def create\_profile(  
    profile\_in: ProfileCreate,  
    service: ProfileService \= Depends(get\_profile\_service),  
    \# current\_user: dict \= Depends(get\_current\_active\_user), \# Obtém user da request.state  
):  
    """  
    Cria um novo perfil de usuário (cliente, vendedor, etc.).  
    Requer role 'admin'.  
    """  
    \# logger.info(f"Admin {current\_user\['id'\]} criando perfil: {profile\_in.email}")  
    new\_profile \= await service.create\_profile(profile\_in)  
    if not new\_profile:  
        raise HTTPException(  
            status\_code=status.HTTP\_400\_BAD\_REQUEST,  
            detail="Não foi possível criar o perfil. Verifique os dados.",  
        )  
    return new\_profile

@router.get(  
    "/",  
    response\_model=List\[ProfileRead\],  
    summary="Listar perfis com filtros",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Admin e vendedor podem listar  
)  
async def list\_profiles(  
    request: Request, \# Para obter o trace\_id, se necessário no serviço  
    filters: ProfileFilter \= Depends(), \# Filtros como query parameters  
    skip: int \= 0,  
    limit: int \= 100,  
    service: ProfileService \= Depends(get\_profile\_service),  
):  
    """  
    Lista perfis existentes, com opção de filtros por email, nome, tipo ou role.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    trace\_id \= request.state.trace\_id \# Exemplo de acesso ao trace\_id do middleware  
    profiles \= await service.get\_profiles(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return profiles

@router.get(  
    "/{profile\_id}",  
    response\_model=ProfileRead,  
    summary="Obter detalhes de um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "cliente"\]))\], \# Todos podem ver perfis (ajustar regras se necessário)  
)  
async def get\_profile(  
    profile\_id: str,  
    service: ProfileService \= Depends(get\_profile\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Retorna os detalhes de um perfil específico pelo seu ID.  
    \- Admins/Vendedores podem ver qualquer perfil.  
    \- Clientes/Estafetas só podem ver o próprio perfil (lógica a ser implementada no serviço).  
    """  
    \# Exemplo de verificação de permissão (simplificado)  
    if "admin" not in current\_user\["roles"\] and "vendedor" not in current\_user\["roles"\]:  
        if profile\_id \!= current\_user.get("profile\_id"): \# Supondo que o ID do perfil está no token/user state  
             raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Acesso negado a este perfil")

    profile \= await service.get\_profile\_by\_id(profile\_id)  
    if not profile:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado")  
    return profile

@router.put(  
    "/{profile\_id}",  
    response\_model=ProfileRead,  
    summary="Atualizar um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin"\]))\], \# Só admin pode atualizar perfis  
)  
async def update\_profile(  
    profile\_id: str,  
    profile\_in: ProfileUpdate,  
    service: ProfileService \= Depends(get\_profile\_service),  
):  
    """  
    Atualiza os dados de um perfil existente.  
    Requer role 'admin'.  
    """  
    updated\_profile \= await service.update\_profile(profile\_id, profile\_in)  
    if not updated\_profile:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado para atualização")  
    return updated\_profile

@router.delete(  
    "/{profile\_id}",  
    status\_code=status.HTTP\_204\_NO\_CONTENT,  
    summary="Deletar um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin"\]))\], \# Só admin pode deletar  
)  
async def delete\_profile(  
    profile\_id: str,  
    service: ProfileService \= Depends(get\_profile\_service),  
):  
    """  
    Deleta um perfil permanentemente.  
    Requer role 'admin'.  
    """  
    deleted \= await service.delete\_profile(profile\_id)  
    if not deleted:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado para deleção")  
    return None \# Retorna 204 No Content

@router.get(  
    "/{profile\_id}/score",  
    response\_model=float, \# Ou um schema mais complexo \`TrustScore\`  
    summary="Obter score de confiança de um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Apenas roles internas podem ver score  
)  
async def get\_trust\_score(  
    profile\_id: str,  
    service: ProfileService \= Depends(get\_profile\_service),  
):  
    """  
    Calcula e retorna o score de confiança para um perfil específico.  
    A lógica de cálculo reside no \`ProfileService\`.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    score \= await service.calculate\_trust\_score(profile\_id)  
    if score is None: \# Se o perfil não for encontrado pelo serviço  
         raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado")  
    return score  
\`\`\`

\`\`\`python  
\# agentos-pessoas/routes/roles.py  
\# \===============================  
from typing import List  
from fastapi import APIRouter, Depends, HTTPException, status

from schemas.role import RoleCreate, RoleRead  
from schemas.base import MsgDetail  
from services.role\_service import RoleService  
from utils.auth import require\_role

router \= APIRouter()

def get\_role\_service():  
    return RoleService()

@router.post(  
    "/",  
    response\_model=RoleRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Criar nova role",  
    dependencies=\[Depends(require\_role(\["admin"\]))\],  
)  
async def create\_role(  
    role\_in: RoleCreate,  
    service: RoleService \= Depends(get\_role\_service),  
):  
    """ Cria uma nova role no sistema. Requer role 'admin'. """  
    new\_role \= await service.create\_role(role\_in)  
    if not new\_role:  
         raise HTTPException(status.HTTP\_400\_BAD\_REQUEST, "Role já existe ou dados inválidos.")  
    return new\_role

@router.get(  
    "/",  
    response\_model=List\[RoleRead\],  
    summary="Listar todas as roles",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Ajustar permissões conforme necessário  
)  
async def list\_roles(  
    service: RoleService \= Depends(get\_role\_service),  
):  
    """ Lista todas as roles disponíveis no sistema. """  
    return await service.get\_roles()

@router.post(  
    "/{role\_name}/assign/{profile\_id}",  
    response\_model=MsgDetail,  
    summary="Associar role a um perfil",  
    dependencies=\[Depends(require\_role(\["admin"\]))\],  
    responses={  
        404: {"model": MsgDetail, "description": "Perfil ou Role não encontrada"},  
        400: {"model": MsgDetail, "description": "Associação falhou"},  
    }  
)  
async def assign\_role\_to\_profile(  
    role\_name: str,  
    profile\_id: str,  
    service: RoleService \= Depends(get\_role\_service),  
):  
    """ Associa uma role existente a um perfil de usuário. Requer role 'admin'. """  
    success \= await service.assign\_role(profile\_id, role\_name)  
    if not success:  
        \# O serviço deve logar o motivo específico da falha  
        raise HTTPException(status.HTTP\_400\_BAD\_REQUEST, "Falha ao associar role. Verifique se perfil e role existem.")  
    return {"msg": f"Role '{role\_name}' associada com sucesso ao perfil '{profile\_id}'."}

@router.delete(  
    "/{role\_name}/remove/{profile\_id}",  
    response\_model=MsgDetail,  
    summary="Remover role de um perfil",  
    dependencies=\[Depends(require\_role(\["admin"\]))\],  
     responses={  
        404: {"model": MsgDetail, "description": "Perfil ou Role não encontrada"},  
        400: {"model": MsgDetail, "description": "Remoção falhou"},  
    }  
)  
async def remove\_role\_from\_profile(  
    role\_name: str,  
    profile\_id: str,  
    service: RoleService \= Depends(get\_role\_service),  
):  
    """ Remove a associação de uma role de um perfil. Requer role 'admin'. """  
    success \= await service.remove\_role(profile\_id, role\_name)  
    if not success:  
        raise HTTPException(status.HTTP\_400\_BAD\_REQUEST, "Falha ao remover role. Verifique se a associação existe.")  
    return {"msg": f"Role '{role\_name}' removida com sucesso do perfil '{profile\_id}'."}  
\`\`\`

\`\`\`python  
\# agentos-pessoas/routes/integrations.py  
\# \======================================  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.profile import ProfileRead  
from schemas.base import MsgDetail  
from services.integration\_service import IntegrationService \# Serviço dedicado para integrações  
from utils.auth import require\_role \# Dependência para verificar autenticação interna/serviço

router \= APIRouter()

\# Esta dependência poderia verificar um token de serviço-a-serviço ou role específica  
\# def verify\_internal\_request():  
\#     \# Lógica para validar se a requisição vem de outro serviço AgentOS confiável  
\#     pass

def get\_integration\_service():  
    return IntegrationService()

@router.get(  
    "/profile/{profile\_id}",  
    response\_model=ProfileRead,  
    summary="\[Interno\] Obter perfil para outros serviços",  
    \# dependencies=\[Depends(verify\_internal\_request)\], \# Proteger endpoint para uso interno  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def get\_profile\_for\_internal\_use(  
    profile\_id: str,  
    request: Request, \# Para pegar cabeçalhos como X-Trace-ID  
    service: IntegrationService \= Depends(get\_integration\_service),  
):  
    """  
    Endpoint seguro para outros módulos (ex: Sales, Finance) obterem dados de perfil.  
    A autenticação deve ser robusta (ex: mTLS, token de serviço).  
    """  
    trace\_id \= request.headers.get("X-Trace-ID")  
    profile \= await service.get\_profile\_details(profile\_id, trace\_id=trace\_id)  
    if not profile:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado")  
    return profile

@router.get(  
    "/profile/by\_email/{email}",  
    response\_model=ProfileRead,  
    summary="\[Interno\] Obter perfil por email",  
    \# dependencies=\[Depends(verify\_internal\_request)\],  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def get\_profile\_by\_email\_for\_internal\_use(  
    email: str,  
    request: Request,  
    service: IntegrationService \= Depends(get\_integration\_service),  
):  
    """ Endpoint seguro para buscar perfil por email para outros módulos. """  
    trace\_id \= request.headers.get("X-Trace-ID")  
    profile \= await service.get\_profile\_by\_email(email, trace\_id=trace\_id)  
    if not profile:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado com este email")  
    return profile

\# Outros endpoints de integração conforme necessário...  
\# Ex: Endpoint para validar se um usuário tem uma role específica, etc.

\`\`\`

\`\`\`python  
\# agentos-pessoas/schemas/profile.py  
\# \==================================  
from typing import List, Optional  
from pydantic import BaseModel, EmailStr, Field  
from datetime import datetime  
from enum import Enum

\# Enum para Tipos de Perfil  
class ProfileType(str, Enum):  
    CLIENTE \= "cliente"  
    VENDEDOR \= "vendedor"  
    REVENDEDOR \= "revendedor"  
    ESTAFETA \= "estafeta"  
    ADMIN \= "admin" \# Pode ser um tipo ou apenas uma role

\# Schema Base (campos comuns)  
class ProfileBase(BaseModel):  
    email: EmailStr \= Field(..., description="Email único do usuário.")  
    first\_name: Optional\[str\] \= Field(None, max\_length=100, description="Primeiro nome.")  
    last\_name: Optional\[str\] \= Field(None, max\_length=100, description="Sobrenome.")  
    phone\_number: Optional\[str\] \= Field(None, max\_length=20, description="Número de telefone.")  
    profile\_type: ProfileType \= Field(..., description="Tipo de perfil do usuário.")  
    is\_active: bool \= Field(True, description="Indica se o perfil está ativo.")

\# Schema para Criação  
class ProfileCreate(ProfileBase):  
    \# Pode adicionar campos específicos para criação, como senha (mas não deve ser armazenada aqui)  
    \# A senha geralmente é tratada em um serviço de autenticação separado ou no momento do registro  
    initial\_roles: Optional\[List\[str\]\] \= Field(None, description="Roles iniciais a serem atribuídas.")

\# Schema para Atualização (todos os campos são opcionais)  
class ProfileUpdate(BaseModel):  
    email: Optional\[EmailStr\] \= None  
    first\_name: Optional\[str\] \= None  
    last\_name: Optional\[str\] \= None  
    phone\_number: Optional\[str\] \= None  
    profile\_type: Optional\[ProfileType\] \= None  
    is\_active: Optional\[bool\] \= None  
    \# Roles são gerenciadas em endpoints separados

\# Schema para Leitura (retorno da API)  
class ProfileRead(ProfileBase):  
    id: str \= Field(..., description="ID único do perfil (ex: UUID).")  
    roles: List\[str\] \= Field(\[\], description="Lista de roles associadas ao perfil.")  
    created\_at: datetime \= Field(..., description="Data e hora de criação.")  
    updated\_at: Optional\[datetime\] \= Field(None, description="Data e hora da última atualização.")  
    \# Não incluir dados sensíveis como hash de senha

    class Config:  
        orm\_mode \= True \# Para compatibilidade com ORMs, se usado

\# Schema para Filtros na listagem  
class ProfileFilter(BaseModel):  
    email: Optional\[EmailStr\] \= None  
    name: Optional\[str\] \= None \# Pode buscar em first\_name ou last\_name  
    profile\_type: Optional\[ProfileType\] \= None  
    role: Optional\[str\] \= None \# Filtrar por uma role específica  
    is\_active: Optional\[bool\] \= None

\`\`\`

\`\`\`python  
\# agentos-pessoas/schemas/role.py  
\# \===============================  
from pydantic import BaseModel, Field  
from typing import Optional

class RoleBase(BaseModel):  
    name: str \= Field(..., max\_length=50, description="Nome único da role (ex: 'admin', 'cliente').")  
    description: Optional\[str\] \= Field(None, max\_length=255, description="Descrição da role.")

class RoleCreate(RoleBase):  
    pass

class RoleRead(RoleBase):  
    \# Pode adicionar mais campos se necessário, como permissões associadas  
    id: str \# Supondo que a role também tenha um ID no banco

    class Config:  
        orm\_mode \= True  
\`\`\`

\`\`\`python  
\# agentos-pessoas/schemas/base.py  
\# \===============================  
from pydantic import BaseModel, Field  
from pydantic\_settings import BaseSettings

\# Schema genérico para mensagens de sucesso/erro  
class MsgDetail(BaseModel):  
    msg: str \= Field(..., description="Mensagem descritiva.")

\# Schema para carregar configurações (ex: de variáveis de ambiente)  
class Settings(BaseSettings):  
    APP\_NAME: str \= "AgentOS Pessoas"  
    LOG\_LEVEL: str \= "INFO"  
    \# JWT\_SECRET: str \= "your-very-secret-key" \# Carregar de .env\!  
    \# DATABASE\_URL: str \= "postgresql+asyncpg://user:pass@host/db" \# Exemplo  
    \# SALES\_SERVICE\_URL: str \= "http://agentos-sales:8000/v1"  
    \# FINANCE\_SERVICE\_URL: str \= "http://agentos-finance:8000/v1"

    class Config:  
        env\_file \= '.env' \# Opcional: carregar de um arquivo .env  
        env\_file\_encoding \= 'utf-8'

\`\`\`

\`\`\`python  
\# agentos-pessoas/services/profile\_service.py  
\# \===========================================  
from typing import List, Optional  
from loguru import logger  
import uuid \# Para gerar IDs  
from datetime import datetime, timezone

from schemas.profile import ProfileCreate, ProfileUpdate, ProfileRead, ProfileFilter  
\# from models.profile import Profile \# Importar modelo do ORM, se usar banco de dados  
\# from adapters.database import get\_db\_session \# Exemplo de adapter de DB  
\# from adapters.http\_client import http\_client \# Cliente HTTP configurado (httpx)  
\# from schemas.base import Settings \# Para URLs de outros serviços

\# settings \= Settings()

\# \--- Simulação de Repositório/Banco de Dados (Em memória para exemplo) \---  
\# Em produção, substituir por chamadas a um banco de dados (ex: PostgreSQL com SQLAlchemy/SQLModel)  
fake\_profile\_db \= {}  
fake\_role\_assignment\_db \= {} \# {"profile\_id": \["role1", "role2"\]}

class ProfileService:  
    def \_\_init\_\_(self):  
        \# self.db\_session \= get\_db\_session() \# Injetar sessão do DB  
        \# self.http\_client \= http\_client \# Injetar cliente HTTP  
        logger.info("ProfileService inicializado.")

    async def create\_profile(self, profile\_in: ProfileCreate) \-\> Optional\[ProfileRead\]:  
        """ Cria um novo perfil (simulação). """  
        logger.info(f"Tentando criar perfil para: {profile\_in.email}")  
        \# Verificar se email já existe (simulação)  
        for profile in fake\_profile\_db.values():  
            if profile\["email"\] \== profile\_in.email:  
                logger.warning(f"Email {profile\_in.email} já existe.")  
                return None

        profile\_id \= str(uuid.uuid4())  
        now \= datetime.now(timezone.utc)  
        new\_profile\_data \= profile\_in.model\_dump()  
        new\_profile\_data.update({  
            "id": profile\_id,  
            "created\_at": now,  
            "updated\_at": now,  
            "roles": \[\], \# Roles são gerenciadas separadamente  
        })  
        \# Armazenar no "banco" fake  
        fake\_profile\_db\[profile\_id\] \= new\_profile\_data

        \# Atribuir roles iniciais, se houver  
        if profile\_in.initial\_roles:  
            \# Aqui chamaria o RoleService ou manipularia a tabela de associação  
            fake\_role\_assignment\_db\[profile\_id\] \= list(set(profile\_in.initial\_roles)) \# Garante unicidade  
            new\_profile\_data\["roles"\] \= fake\_role\_assignment\_db\[profile\_id\]  
            logger.info(f"Roles iniciais {profile\_in.initial\_roles} atribuídas ao perfil {profile\_id}")

        logger.success(f"Perfil criado com sucesso: ID={profile\_id}, Email={profile\_in.email}")  
        return ProfileRead(\*\*new\_profile\_data)

    async def get\_profiles(  
        self, filters: ProfileFilter, skip: int \= 0, limit: int \= 100, trace\_id: Optional\[str\] \= None  
    ) \-\> List\[ProfileRead\]:  
        """ Lista perfis com filtros (simulação). """  
        logger.info(f"Listando perfis com filtros: {filters.model\_dump(exclude\_none=True)}, Skip={skip}, Limit={limit}", extra={"trace\_id": trace\_id})

        results \= \[\]  
        for profile\_data in fake\_profile\_db.values():  
             \# Aplicar filtros (exemplo simples)  
            match \= True  
            if filters.email and filters.email not in profile\_data.get("email", ""):  
                match \= False  
            if filters.name and filters.name.lower() not in f"{profile\_data.get('first\_name','')} {profile\_data.get('last\_name','')} ".lower():  
                 match \= False  
            if filters.profile\_type and profile\_data.get("profile\_type") \!= filters.profile\_type:  
                match \= False  
            if filters.is\_active is not None and profile\_data.get("is\_active") \!= filters.is\_active:  
                match \= False  
            if filters.role:  
                 profile\_roles \= fake\_role\_assignment\_db.get(profile\_data\["id"\], \[\])  
                 if filters.role not in profile\_roles:  
                     match \= False

            if match:  
                 \# Adiciona roles atuais ao perfil  
                 profile\_data\_with\_roles \= profile\_data.copy()  
                 profile\_data\_with\_roles\["roles"\] \= fake\_role\_assignment\_db.get(profile\_data\["id"\], \[\])  
                 results.append(ProfileRead(\*\*profile\_data\_with\_roles))

        logger.debug(f"{len(results)} perfis encontrados antes da paginação.")  
        return results\[skip : skip \+ limit\]

    async def get\_profile\_by\_id(self, profile\_id: str) \-\> Optional\[ProfileRead\]:  
        """ Busca um perfil pelo ID (simulação). """  
        logger.info(f"Buscando perfil por ID: {profile\_id}")  
        profile\_data \= fake\_profile\_db.get(profile\_id)  
        if profile\_data:  
            profile\_data\_with\_roles \= profile\_data.copy()  
            profile\_data\_with\_roles\["roles"\] \= fake\_role\_assignment\_db.get(profile\_id, \[\])  
            return ProfileRead(\*\*profile\_data\_with\_roles)  
        logger.warning(f"Perfil não encontrado: ID={profile\_id}")  
        return None

    async def update\_profile(self, profile\_id: str, profile\_in: ProfileUpdate) \-\> Optional\[ProfileRead\]:  
        """ Atualiza um perfil (simulação). """  
        logger.info(f"Tentando atualizar perfil: ID={profile\_id}")  
        profile\_data \= fake\_profile\_db.get(profile\_id)  
        if not profile\_data:  
            logger.warning(f"Perfil não encontrado para atualização: ID={profile\_id}")  
            return None

        update\_data \= profile\_in.model\_dump(exclude\_unset=True) \# Pega só os campos enviados  
        if not update\_data:  
             logger.info(f"Nenhum dado fornecido para atualizar o perfil {profile\_id}.")  
             \# Retorna o perfil atual sem alterações, ou pode retornar erro se preferir  
             profile\_data\["roles"\] \= fake\_role\_assignment\_db.get(profile\_id, \[\])  
             return ProfileRead(\*\*profile\_data)

        \# Validação de email único se o email for alterado  
        if "email" in update\_data and update\_data\["email"\] \!= profile\_data\["email"\]:  
            for pid, pdata in fake\_profile\_db.items():  
                if pid \!= profile\_id and pdata\["email"\] \== update\_data\["email"\]:  
                    logger.warning(f"Email {update\_data\['email'\]} já está em uso por outro perfil.")  
                    \# Em um cenário real, lançaria uma exceção aqui que seria pega na rota  
                    return None \# Simula falha

        profile\_data.update(update\_data)  
        profile\_data\["updated\_at"\] \= datetime.now(timezone.utc)  
        fake\_profile\_db\[profile\_id\] \= profile\_data \# Salva de volta no "banco"

        logger.success(f"Perfil atualizado com sucesso: ID={profile\_id}")  
        profile\_data\_with\_roles \= profile\_data.copy()  
        profile\_data\_with\_roles\["roles"\] \= fake\_role\_assignment\_db.get(profile\_id, \[\])  
        return ProfileRead(\*\*profile\_data\_with\_roles)

    async def delete\_profile(self, profile\_id: str) \-\> bool:  
        """ Deleta um perfil (simulação). """  
        logger.info(f"Tentando deletar perfil: ID={profile\_id}")  
        if profile\_id in fake\_profile\_db:  
            del fake\_profile\_db\[profile\_id\]  
            \# Também remover associações de roles  
            if profile\_id in fake\_role\_assignment\_db:  
                del fake\_role\_assignment\_db\[profile\_id\]  
            logger.success(f"Perfil deletado com sucesso: ID={profile\_id}")  
            return True  
        logger.warning(f"Perfil não encontrado para deleção: ID={profile\_id}")  
        return False

    async def calculate\_trust\_score(self, profile\_id: str) \-\> Optional\[float\]:  
        """ Calcula o score de confiança (placeholder). """  
        logger.info(f"Calculando score de confiança para perfil: ID={profile\_id}")  
        profile \= await self.get\_profile\_by\_id(profile\_id)  
        if not profile:  
            return None

        \# \--- Lógica de Cálculo do Score (Exemplo) \---  
        \# \- Tempo de cadastro  
        \# \- Histórico de transações (requer integração com Sales/Finance)  
        \# \- Verificação de documentos (requer integração)  
        \# \- Atividade na plataforma  
        \# \- Roles (ex: admin/vendedor pode ter score base mais alto)  
        \# \- ... outros fatores ...  
        score \= 0.5 \# Score base

        time\_since\_creation \= datetime.now(timezone.utc) \- profile.created\_at  
        score \+= min(0.1, time\_since\_creation.days / 365 \* 0.1) \# Bônus por tempo (máx 0.1)

        if profile.is\_active:  
            score \+= 0.1

        if "admin" in profile.roles or "vendedor" in profile.roles:  
             score \+= 0.15

        \# Placeholder para chamadas a outros serviços  
        \# try:  
        \#     finance\_history \= await self.http\_client.get(f"{settings.FINANCE\_SERVICE\_URL}/history/{profile\_id}")  
        \#     if finance\_history.status\_code \== 200 and finance\_history.json().get("payment\_count", 0\) \> 5:  
        \#          score \+= 0.1  
        \# except Exception as e:  
        \#     logger.warning(f"Falha ao buscar histórico financeiro para score: {e}")

        score \= max(0.0, min(1.0, score)) \# Garante que o score fique entre 0 e 1  
        logger.info(f"Score calculado para {profile\_id}: {score:.2f}")  
        return score  
\`\`\`

\`\`\`python  
\# agentos-pessoas/services/role\_service.py  
\# \========================================  
from typing import List, Optional  
from loguru import logger  
import uuid  
from datetime import datetime, timezone

from schemas.role import RoleCreate, RoleRead  
\# from models.role import Role \# Modelo ORM  
\# from models.profile import Profile \# Modelo ORM  
\# from adapters.database import get\_db\_session

\# \--- Simulação de Repositório/Banco de Dados \---  
fake\_role\_db \= {  
    "role-admin-uuid": {"id": "role-admin-uuid", "name": "admin", "description": "Administrador do sistema"},  
    "role-cliente-uuid": {"id": "role-cliente-uuid", "name": "cliente", "description": "Usuário final"},  
    "role-vendedor-uuid": {"id": "role-vendedor-uuid", "name": "vendedor", "description": "Agente de vendas"},  
    "role-estafeta-uuid": {"id": "role-estafeta-uuid", "name": "estafeta", "description": "Entregador"},  
}  
\# Usaremos \`fake\_role\_assignment\_db\` do profile\_service para associações

\# Importar a simulação de DB do outro serviço (não ideal, melhor ter um adapter DB comum)  
from .profile\_service import fake\_profile\_db, fake\_role\_assignment\_db

class RoleService:  
    def \_\_init\_\_(self):  
        \# self.db\_session \= get\_db\_session()  
        logger.info("RoleService inicializado.")

    async def create\_role(self, role\_in: RoleCreate) \-\> Optional\[RoleRead\]:  
        """ Cria uma nova role (simulação). """  
        logger.info(f"Tentando criar role: {role\_in.name}")  
        \# Verificar se role já existe  
        for role\_data in fake\_role\_db.values():  
            if role\_data\["name"\] \== role\_in.name:  
                logger.warning(f"Role '{role\_in.name}' já existe.")  
                return None

        role\_id \= f"role-{role\_in.name.lower()}-{str(uuid.uuid4())\[:4\]}" \# ID simples  
        new\_role\_data \= role\_in.model\_dump()  
        new\_role\_data\["id"\] \= role\_id  
        fake\_role\_db\[role\_id\] \= new\_role\_data

        logger.success(f"Role '{role\_in.name}' criada com sucesso: ID={role\_id}")  
        return RoleRead(\*\*new\_role\_data)

    async def get\_roles(self) \-\> List\[RoleRead\]:  
        """ Lista todas as roles (simulação). """  
        logger.info("Listando todas as roles.")  
        return \[RoleRead(\*\*role\_data) for role\_data in fake\_role\_db.values()\]

    async def get\_role\_by\_name(self, role\_name: str) \-\> Optional\[RoleRead\]:  
         """ Busca role pelo nome (simulação). """  
         for role\_data in fake\_role\_db.values():  
              if role\_data\["name"\] \== role\_name:  
                  return RoleRead(\*\*role\_data)  
         return None

    async def assign\_role(self, profile\_id: str, role\_name: str) \-\> bool:  
        """ Associa uma role a um perfil (simulação). """  
        logger.info(f"Tentando associar role '{role\_name}' ao perfil '{profile\_id}'")  
        \# Verificar se perfil e role existem  
        if profile\_id not in fake\_profile\_db:  
            logger.warning(f"Perfil '{profile\_id}' não encontrado para associação de role.")  
            return False  
        role \= await self.get\_role\_by\_name(role\_name)  
        if not role:  
            logger.warning(f"Role '{role\_name}' não encontrada para associação.")  
            return False

        \# Adicionar associação (usando set para evitar duplicatas)  
        if profile\_id not in fake\_role\_assignment\_db:  
            fake\_role\_assignment\_db\[profile\_id\] \= set()  
        fake\_role\_assignment\_db\[profile\_id\].add(role\_name)

        \# Atualizar a lista no perfil principal também (para consistência na simulação)  
        fake\_profile\_db\[profile\_id\]\["roles"\] \= list(fake\_role\_assignment\_db\[profile\_id\])

        logger.success(f"Role '{role\_name}' associada com sucesso ao perfil '{profile\_id}'")  
        return True

    async def remove\_role(self, profile\_id: str, role\_name: str) \-\> bool:  
        """ Remove a associação de uma role de um perfil (simulação). """  
        logger.info(f"Tentando remover role '{role\_name}' do perfil '{profile\_id}'")  
        if profile\_id not in fake\_profile\_db:  
             logger.warning(f"Perfil '{profile\_id}' não encontrado para remoção de role.")  
             return False  
        if profile\_id not in fake\_role\_assignment\_db or role\_name not in fake\_role\_assignment\_db\[profile\_id\]:  
            logger.warning(f"Associação da role '{role\_name}' não encontrada para o perfil '{profile\_id}'.")  
            return False \# Associação não existe

        fake\_role\_assignment\_db\[profile\_id\].remove(role\_name)

         \# Atualizar a lista no perfil principal também  
        fake\_profile\_db\[profile\_id\]\["roles"\] \= list(fake\_role\_assignment\_db\[profile\_id\])

        logger.success(f"Role '{role\_name}' removida com sucesso do perfil '{profile\_id}'")  
        return True

\`\`\`

\`\`\`python  
\# agentos-pessoas/services/integration\_service.py  
\# \===============================================  
from typing import Optional  
from loguru import logger

from schemas.profile import ProfileRead  
\# Usar os serviços existentes para buscar dados  
from .profile\_service import ProfileService

class IntegrationService:  
    def \_\_init\_\_(self):  
        \# Pode injetar outros serviços ou adapters necessários  
        self.profile\_service \= ProfileService()  
        logger.info("IntegrationService inicializado.")

    async def get\_profile\_details(self, profile\_id: str, trace\_id: Optional\[str\] \= None) \-\> Optional\[ProfileRead\]:  
        """ Busca detalhes de um perfil para uso interno. """  
        logger.info(f"Buscando perfil {profile\_id} para integração.", extra={"trace\_id": trace\_id})  
        \# Reutiliza o método do ProfileService  
        profile \= await self.profile\_service.get\_profile\_by\_id(profile\_id)  
        if not profile:  
             logger.warning(f"Perfil {profile\_id} não encontrado para integração.", extra={"trace\_id": trace\_id})  
        return profile

    async def get\_profile\_by\_email(self, email: str, trace\_id: Optional\[str\] \= None) \-\> Optional\[ProfileRead\]:  
        """ Busca perfil por email para uso interno (simulação). """  
        logger.info(f"Buscando perfil por email {email} para integração.", extra={"trace\_id": trace\_id})  
        \# Simulação: Itera sobre o DB fake. Em produção, teria um índice no DB.  
        from .profile\_service import fake\_profile\_db, fake\_role\_assignment\_db \# Acesso direto ao 'DB'  
        for profile\_id, profile\_data in fake\_profile\_db.items():  
             if profile\_data.get("email") \== email:  
                 profile\_data\_with\_roles \= profile\_data.copy()  
                 profile\_data\_with\_roles\["roles"\] \= fake\_role\_assignment\_db.get(profile\_id, \[\])  
                 return ProfileRead(\*\*profile\_data\_with\_roles)

        logger.warning(f"Perfil com email {email} não encontrado para integração.", extra={"trace\_id": trace\_id})  
        return None

    \# Outros métodos de integração conforme necessário...  
    \# Ex: validar\_role(profile\_id, role\_name), etc.

\`\`\`

\`\`\`python  
\# agentos-pessoas/utils/auth.py  
\# \=============================  
\# Placeholder para lógica de autenticação e autorização  
from fastapi import Depends, HTTPException, status, Request  
from fastapi.security import OAuth2PasswordBearer, SecurityScopes  
from jose import JWTError, jwt  
from pydantic import BaseModel  
from loguru import logger

\# Configuração (deve vir de settings)  
JWT\_SECRET \= "your-very-secret-key" \# Substituir por valor seguro carregado de Settings  
ALGORITHM \= "HS256"  
\# ACCESS\_TOKEN\_EXPIRE\_MINUTES \= 30

\# Schema para dados do usuário dentro do token  
class TokenData(BaseModel):  
    username: Optional\[str\] \= None \# Ou 'sub' (subject)  
    roles: List\[str\] \= \[\]

\# Função para verificar o token (exemplo básico)  
\# Em produção, usar biblioteca robusta e validar expiração, audience, issuer, etc.  
def verify\_token(token: str, secret\_key: str) \-\> Optional\[dict\]:  
    try:  
        payload \= jwt.decode(token, secret\_key, algorithms=\[ALGORITHM\])  
        \# Extrair dados relevantes (ex: user\_id/sub, roles)  
        \# Verificar expiração (a biblioteca jwt.decode geralmente faz isso)  
        return payload  
    except JWTError as e:  
        logger.warning(f"Erro na validação do JWT: {e}")  
        raise HTTPException(  
            status\_code=status.HTTP\_401\_UNAUTHORIZED,  
            detail="Token inválido ou expirado",  
            headers={"WWW-Authenticate": "Bearer"},  
        )

\# Dependência para obter o usuário atual da request.state (populado pelo middleware)  
async def get\_current\_user(request: Request) \-\> Optional\[dict\]:  
    user \= getattr(request.state, "user", None)  
    if not user or user\["id"\] \== "guest": \# Considera 'guest' como não autenticado  
        raise HTTPException(  
            status\_code=status.HTTP\_401\_UNAUTHORIZED,  
            detail="Não autenticado",  
            headers={"WWW-Authenticate": "Bearer"},  
        )  
    return user

\# Dependência para obter o usuário atual, permitindo usuários não autenticados (guest)  
async def get\_optional\_current\_user(request: Request) \-\> Optional\[dict\]:  
     return getattr(request.state, "user", {"id": "guest", "roles": \["guest"\]})

\# Dependência combinada: verifica autenticação e retorna usuário  
async def get\_current\_active\_user(current\_user: dict \= Depends(get\_current\_user)) \-\> dict:  
    \# Pode adicionar verificações extras aqui, como checar se user.is\_active no DB  
    \# if not current\_user.get("is\_active"): \# Supondo que 'is\_active' esteja no payload do token ou seja buscado  
    \#     raise HTTPException(status\_code=400, detail="Usuário inativo")  
    return current\_user

\# Dependência para exigir roles específicas  
def require\_role(required\_roles: List\[str\]):  
    async def role\_checker(current\_user: dict \= Depends(get\_current\_active\_user)):  
        user\_roles \= set(current\_user.get("roles", \[\]))  
        required \= set(required\_roles)  
        logger.debug(f"Verificando roles: Usuário tem {user\_roles}, Requerido {required}")  
        if not required.intersection(user\_roles):  
            logger.warning(f"Acesso negado para usuário {current\_user.get('id')}. Roles requeridas: {required\_roles}, Usuário tem: {user\_roles}")  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Acesso negado. Requer uma das roles: {', '.join(required\_roles)}",  
            )  
    return role\_checker

\`\`\`

\`\`\`python  
\# agentos-pessoas/utils/http\_client.py  
\# \====================================  
import httpx  
from loguru import logger  
from schemas.base import Settings \# Para obter URLs base de outros serviços

settings \= Settings()

\# Configuração do cliente HTTP com retries e timeouts  
\# Idealmente, criar um cliente por serviço externo ou usar um pool  
\# Passar o trace\_id entre serviços é crucial

\# Exemplo de configuração de retry (pode ser mais sofisticado)  
retry\_limits \= httpx.Limits(max\_keepalive\_connections=5, max\_connections=10)  
retry\_transport \= httpx.AsyncHTTPTransport(retries=3) \# Tenta 3 vezes em caso de falhas de conexão/servidor (5xx)

http\_client \= httpx.AsyncClient(  
    \# base\_url=settings.SOME\_EXTERNAL\_SERVICE\_URL \# Pode definir um base\_url se chamar sempre o mesmo  
    timeout=10.0, \# Timeout de 10 segundos  
    limits=retry\_limits,  
    transport=retry\_transport,  
    event\_hooks={ \# Adicionar logging nas chamadas HTTP  
        'request': \[lambda request: logger.info(f"Chamada HTTP externa iniciada: {request.method} {request.url}")\],  
        'response': \[lambda response: logger.info(f"Chamada HTTP externa finalizada: Status={response.status\_code} URL={response.url}")\]  
    }  
)

\# Função helper para fazer chamadas internas passando trace\_id  
async def make\_internal\_request(  
    method: str,  
    service\_base\_url: str,  
    endpoint: str,  
    trace\_id: Optional\[str\] \= None,  
    \*\*kwargs  
):  
    headers \= kwargs.pop("headers", {})  
    if trace\_id:  
        headers\["X-Trace-ID"\] \= trace\_id  
    \# Adicionar token de autenticação serviço-a-serviço se necessário  
    \# headers\["Authorization"\] \= f"Bearer {SERVICE\_TOKEN}"

    url \= f"{service\_base\_url}{endpoint}"  
    try:  
        response \= await http\_client.request(method, url, headers=headers, \*\*kwargs)  
        response.raise\_for\_status() \# Lança exceção para 4xx/5xx  
        return response  
    except httpx.HTTPStatusError as e:  
        logger.error(f"Erro na chamada interna {method} {url}: Status={e.response.status\_code} Response='{e.response.text}' TraceID={trace\_id}")  
        raise \# Re-lança para ser tratado no serviço que chamou  
    except httpx.

—-

\`\`\`python  
\# agentos-pessoas/utils/http\_client.py (continuação)  
\# \====================================  
    except httpx.RequestError as e:  
        logger.error(f"Erro de conexão na chamada interna {method} {url}: {e} TraceID={trace\_id}")  
        \# Pode implementar fallback aqui se necessário (ex: tentar outro nó do serviço)  
        raise \# Re-lança para ser tratado no serviço que chamou  
    except Exception as e:  
         logger.exception(f"Erro inesperado na chamada interna {method} {url}: {e} TraceID={trace\_id}")  
         raise

\# Exemplo de uso dentro de um serviço:  
\# async def some\_service\_method(profile\_id: str, trace\_id: str):  
\#     try:  
\#         finance\_response \= await make\_internal\_request(  
\#             "GET",  
\#             settings.FINANCE\_SERVICE\_URL,  
\#             f"/history/{profile\_id}",  
\#             trace\_id=trace\_id  
\#         )  
\#         finance\_data \= finance\_response.json()  
\#         \# ... processar dados ...  
\#     except Exception as e:  
\#         logger.error(f"Falha ao obter dados financeiros para {profile\_id}: {e}")  
\#         \# Lidar com a falha (ex: retornar valor padrão, logar erro específico)

\`\`\`

\`\`\`python  
\# agentos-pessoas/logs/logger.py  
\# \==============================  
import sys  
import json  
from loguru import logger  
from schemas.base import Settings \# Para obter configurações de log

settings \= Settings()

def serialize(record):  
    """ Serializador customizado para incluir trace\_id e outros metadados. """  
    subset \= {  
        "timestamp": record\["time"\].isoformat(),  
        "level": record\["level"\].name,  
        "message": record\["message"\],  
        "name": record\["name"\],  
        "function": record\["function"\],  
        "line": record\["line"\],  
    }  
    \# Adiciona trace\_id se estiver no contexto  
    if "trace\_id" in record\["extra"\]:  
        subset\["trace\_id"\] \= record\["extra"\]\["trace\_id"\]  
    \# Adiciona outros campos extras, se houver  
    for key, value in record\["extra"\].items():  
        if key \!= "trace\_id": \# Evita duplicar  
             subset\[key\] \= value

    return json.dumps(subset)

def create\_log\_sink(log\_format):  
    """ Cria um sink (destino) para o logger baseado no formato desejado. """  
    def sink(message):  
        serialized \= serialize(message.record)  
        print(serialized, file=sys.stderr) \# Em produção, pode enviar para um agregador de logs  
    return sink

def setup\_logging(service\_name: str \= "AgentOSModule", log\_level: str \= settings.LOG\_LEVEL):  
    """ Configura o logger Loguru para o serviço. """  
    logger.remove() \# Remove a configuração padrão

    \# Formato para console (desenvolvimento) \- mais legível  
    console\_format \= (  
        "\<green\>{time:YYYY-MM-DD HH:mm:ss.SSS}\</green\> | "  
        "\<level\>{level: \<8}\</level\> | "  
        "\<cyan\>{name}\</cyan\>:\<cyan\>{function}\</cyan\>:\<cyan\>{line}\</cyan\> | "  
        "\<yellow\>TraceID={extra\[trace\_id\]}\</yellow\> | "  
        "\<level\>{message}\</level\>"  
    )

    \# Formato JSON para produção (estruturado)  
    \# O sink customizado \`create\_log\_sink\` cuida da serialização JSON  
    json\_sink \= create\_log\_sink(serialize)

    \# Adiciona sink para console (com base no ambiente, por exemplo)  
    \# Em produção real, pode querer apenas o log JSON  
    if True: \# Simplificação: sempre adiciona console formatado por cor  
        logger.add(  
            sys.stderr,  
            level=log\_level.upper(),  
            format=console\_format,  
            colorize=True,  
            enqueue=True, \# Torna assíncrono  
            catch=True, \# Captura exceções dentro do logging  
            \# filter=lambda record: "trace\_id" in record\["extra"\] \# Opcional: só logar se tiver trace\_id  
        )

    \# Adiciona sink para JSON (ex: para enviar para ElasticSearch, Datadog, etc.)  
    \# Poderia ser um arquivo, stdout/stderr, ou um handler customizado  
    logger.add(  
        json\_sink, \# Usa a função sink customizada  
        level=log\_level.upper(),  
        enqueue=True,  
        catch=True,  
        \# filter=lambda record: "trace\_id" in record\["extra"\] \# Opcional  
    )

    \# Adiciona rotação de arquivo (opcional)  
    \# logger.add(  
    \#     f"logs/{service\_name}.log",  
    \#     rotation="10 MB", \# Rotaciona quando o arquivo atinge 10MB  
    \#     retention="10 days", \# Mantém logs por 10 dias  
    \#     level=log\_level.upper(),  
    \#     format=serialize, \# Usar formato JSON no arquivo também  
    \#     enqueue=True,  
    \#     catch=True,  
    \# )

    logger.info(f"Logger configurado para {service\_name} com nível {log\_level}")

\# Exemplo de uso no código:  
\# from loguru import logger  
\# logger.bind(trace\_id="some-uuid").info("Esta é uma mensagem de log com trace\_id")  
\# logger.error("Erro encontrado", custom\_field="valor")

\`\`\`

\`\`\`text  
\# agentos-pessoas/requirements.txt  
\# \================================  
fastapi\>=0.100.0,\<0.112.0 \# Fixar versão major/minor é uma boa prática  
uvicorn\[standard\]\>=0.20.0,\<0.25.0  
pydantic\>=2.0.0,\<3.0.0  
pydantic-settings\>=2.0.0,\<3.0.0  
loguru\>=0.7.0,\<0.8.0  
httpx\[http2\]\>=0.25.0,\<0.28.0 \# Incluir suporte a HTTP/2 se necessário  
python-jose\[cryptography\]\>=3.3.0,\<4.0.0 \# Para JWT  
passlib\[bcrypt\]\>=1.7.4,\<2.0.0 \# Para hash de senhas (se gerenciado aqui)  
email-validator\>=2.0.0,\<3.0.0 \# Para validação de EmailStr em Pydantic

\# Opcionais (dependendo da implementação real):  
\# sqlalchemy\[asyncpg\]\>=2.0.0,\<3.0.0 \# Se usar SQLAlchemy com PostgreSQL assíncrono  
\# sqlmodel\>=0.0.8,\<0.1.0 \# Alternativa ao SQLAlchemy  
\# alembic\>=1.9.0,\<2.0.0 \# Para migrações de banco de dados  
\# redis\>=4.5.0,\<6.0.0 \# Se usar Redis para cache ou pub/sub  
\# starlette-prometheus\>=0.9.0,\<1.0.0 \# Para métricas Prometheus  
\# docker\>=6.0.0,\<7.0.0 \# Se precisar interagir com Docker API (menos comum no serviço em si)  
\# openai\>=0.28.0,\<1.0.0 \# Se integrar com OpenAI diretamente (ou DeepSeek/Gemini SDKs)  
\# google-cloud-aiplatform \# Para Gemini via Vertex AI  
\# boto3 \# Se usar AWS (ex: S3, Polly, Transcribe)

\# Dependências de desenvolvimento (podem ir em requirements-dev.txt):  
\# pytest  
\# pytest-asyncio  
\# requests \# Para testes de integração  
\# flake8  
\# black  
\# mypy

\`\`\`

\---  
\#\#\# Módulo 2: \`agentos-office\`

Este serviço gerencia turnos, check-ins/outs e escalas dos colaboradores.

\`\`\`python  
\# agentos-office/main.py  
\# \======================  
import time  
import uuid  
from fastapi import FastAPI, Request, Depends  
from fastapi.middleware.cors import CORSMiddleware  
from starlette.middleware.base import BaseHTTPMiddleware  
from loguru import logger

from logs.logger import setup\_logging \# Reutiliza o logger configurado  
from routes import shifts, check\_ins, schedules, reports \# Importa os roteadores  
from schemas.base import Settings \# Configurações

\# Carregar configurações  
settings \= Settings()

\# Configurar logging  
setup\_logging(service\_name="agentos-office")

app \= FastAPI(  
    title="AgentOS \- Módulo Office",  
    description="Serviço para gerenciamento de turnos, check-ins e escalas.",  
    version="1.0.0",  
)

\# \--- Middlewares (Reutilizar a lógica do agentos-pessoas) \---

\# Middleware de Logging com Trace ID  
class LoggingMiddleware(BaseHTTPMiddleware):  
    async def dispatch(self, request: Request, call\_next):  
        trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
        \# Adiciona trace\_id ao estado para ser acessível nas rotas/serviços  
        request.state.trace\_id \= trace\_id  
        with logger.contextualize(trace\_id=trace\_id):  
            start\_time \= time.time()  
            logger.info(f"Recebida requisição: {request.method} {request.url.path}")  
            try:  
                response \= await call\_next(request)  
                process\_time \= time.time() \- start\_time  
                response.headers\["X-Trace-ID"\] \= trace\_id  
                logger.info(  
                    f"Requisição finalizada: {request.method} {request.url.path} "  
                    f"Status={response.status\_code} Tempo={process\_time:.4f}s"  
                )  
                return response  
            except Exception as e:  
                logger.exception(f"Erro não tratado na requisição: {request.method} {request.url.path}")  
                raise e

\# Middleware de Autenticação (Simulado \- Usar implementação JWT real)  
async def auth\_middleware(request: Request, call\_next):  
    auth\_header \= request.headers.get("Authorization")  
    user\_info \= {"id": "guest", "profile\_id": None, "roles": \["guest"\]} \# Default  
    if auth\_header and auth\_header.startswith("Bearer "):  
        token \= auth\_header.split(" ")\[1\]  
        try:  
            \# payload \= verify\_token(token, settings.JWT\_SECRET) \# Função real de validação  
            \# user\_info \= {"id": payload.get("sub"), "profile\_id": payload.get("profile\_id"), "roles": payload.get("roles", \[\])}  
            \# Simulação  
            if token \== "valid-admin-token":  
                user\_info \= {"id": "admin-user-id", "profile\_id": "admin-profile-id", "roles": \["admin"\]}  
            elif token \== "valid-estafeta-token":  
                user\_info \= {"id": "estafeta-user-id", "profile\_id": "estafeta-123", "roles": \["estafeta"\]}  
            elif token \== "valid-vendedor-token":  
                user\_info \= {"id": "vendedor-user-id", "profile\_id": "vendedor-abc", "roles": \["vendedor"\]}

            request.state.user \= user\_info  
            logger.info(f"Usuário autenticado: ID={user\_info\['id'\]}, Roles={user\_info\['roles'\]}")  
        except Exception as e:  
             logger.warning(f"Falha na autenticação JWT: {e}")  
             request.state.user \= user\_info \# Mantém guest  
    else:  
        request.state.user \= user\_info \# Guest  
        logger.info("Nenhum token de autenticação fornecido.")

    response \= await call\_next(request)  
    return response

\# Adicionar Middlewares  
app.add\_middleware(LoggingMiddleware)  
app.add\_middleware(BaseHTTPMiddleware, dispatch=auth\_middleware)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# Configurar em produção  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# Configurar métricas Prometheus (opcional)  
\# from utils.prometheus import setup\_metrics  
\# setup\_metrics(app)

\# \--- Roteadores \---  
app.include\_router(shifts.router, prefix="/v1/shifts", tags=\["Shifts"\])  
app.include\_router(check\_ins.router, prefix="/v1/check-ins", tags=\["Check-ins"\])  
app.include\_router(schedules.router, prefix="/v1/schedules", tags=\["Schedules"\])  
app.include\_router(reports.router, prefix="/v1/reports", tags=\["Reports"\])

\# \--- Rotas Base \---  
@app.get("/", tags=\["Health Check"\])  
async def read\_root():  
    logger.info("Health check acessado.")  
    return {"status": "ok", "service": "agentos-office", "version": app.version}

\# \--- Inicialização / Encerramento \---  
@app.on\_event("startup")  
async def startup\_event():  
    logger.info("Iniciando serviço agentos-office...")  
    \# Conectar DB, etc.  
    pass

@app.on\_event("shutdown")  
async def shutdown\_event():  
    logger.info("Encerrando serviço agentos-office...")  
    \# Fechar conexões, etc.  
    pass  
\`\`\`

\`\`\`python  
\# agentos-office/routes/shifts.py  
\# \===============================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.shift import ShiftRead, ShiftCreate, ShiftUpdate, ShiftFilter  
from schemas.base import MsgDetail  
from services.shift\_service import ShiftService  
from utils.auth import require\_role, get\_current\_active\_user

router \= APIRouter()

def get\_shift\_service():  
    return ShiftService()

@router.post(  
    "/",  
    response\_model=ShiftRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Criar um novo turno (abertura)",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta"\]))\], \# Quem pode iniciar turno  
)  
async def create\_shift(  
    shift\_in: ShiftCreate,  
    request: Request,  
    service: ShiftService \= Depends(get\_shift\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Inicia um novo turno para o usuário logado.  
    O \`profile\_id\` é obtido do token/usuário autenticado.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    if not profile\_id:  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil não encontrado no token.")

    \# Validação: Impedir criar turno se já houver um aberto para o usuário? (Lógica no serviço)  
    new\_shift \= await service.start\_shift(profile\_id=profile\_id, shift\_data=shift\_in, trace\_id=trace\_id)  
    if not new\_shift:  
        \# O serviço deve logar o motivo específico  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Não foi possível iniciar o turno. Verifique se já existe um turno ativo.")  
    return new\_shift

@router.put(  
    "/{shift\_id}/end",  
    response\_model=ShiftRead,  
    summary="Finalizar um turno existente",  
    responses={  
        404: {"model": MsgDetail, "description": "Turno não encontrado"},  
        403: {"model": MsgDetail, "description": "Acesso negado para finalizar este turno"},  
     },  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta"\]))\],  
)  
async def end\_shift(  
    shift\_id: str,  
    request: Request,  
    service: ShiftService \= Depends(get\_shift\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Marca o horário de término de um turno específico.  
    \- Usuários normais só podem finalizar seus próprios turnos.  
    \- Admins podem finalizar qualquer turno (lógica no serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    user\_roles \= current\_user.get("roles", \[\])

    ended\_shift \= await service.end\_shift(shift\_id=shift\_id, requester\_profile\_id=profile\_id, requester\_roles=user\_roles, trace\_id=trace\_id)

    if ended\_shift is None:  
         raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Turno não encontrado ou já finalizado.")  
    if ended\_shift is False: \# Usar False para indicar falha de permissão  
         raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você não tem permissão para finalizar este turno.")

    return ended\_shift \# Retorna o ShiftRead atualizado

@router.get(  
    "/",  
    response\_model=List\[ShiftRead\],  
    summary="Listar turnos com filtros",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Apenas roles de gestão/admin  
)  
async def list\_shifts(  
    request: Request,  
    filters: ShiftFilter \= Depends(),  
    skip: int \= 0,  
    limit: int \= 100,  
    service: ShiftService \= Depends(get\_shift\_service),  
):  
    """  
    Lista os turnos, com filtros opcionais por profile\_id, status (aberto/fechado), data.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    trace\_id \= request.state.trace\_id  
    shifts \= await service.get\_shifts(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return shifts

@router.get(  
    "/my",  
    response\_model=List\[ShiftRead\],  
    summary="Listar meus próprios turnos",  
    dependencies=\[Depends(require\_role(\["vendedor", "estafeta"\]))\], \# Roles que possuem turnos  
)  
async def list\_my\_shifts(  
    request: Request,  
    \# Adicionar filtros específicos se necessário (ex: data)  
    status: Optional\[str\] \= None, \# Ex: "open", "closed"  
    skip: int \= 0,  
    limit: int \= 50,  
    service: ShiftService \= Depends(get\_shift\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """ Lista os turnos pertencentes ao usuário autenticado. """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil não encontrado.")

    \# Montar filtro para o serviço  
    filters \= ShiftFilter(profile\_id=profile\_id, status=status)  
    shifts \= await service.get\_shifts(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return shifts

@router.get(  
    "/{shift\_id}",  
    response\_model=ShiftRead,  
    summary="Obter detalhes de um turno",  
    responses={404: {"model": MsgDetail, "description": "Turno não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta"\]))\], \# Permitir que o dono veja seu turno  
)  
async def get\_shift(  
    shift\_id: str,  
    request: Request,  
    service: ShiftService \= Depends(get\_shift\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Retorna os detalhes de um turno específico.  
    \- Admins/Vendedores podem ver qualquer turno.  
    \- Outros usuários só podem ver seus próprios turnos (lógica no serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    user\_roles \= current\_user.get("roles", \[\])

    shift \= await service.get\_shift\_by\_id(shift\_id=shift\_id, requester\_profile\_id=profile\_id, requester\_roles=user\_roles, trace\_id=trace\_id)  
    if shift is None:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Turno não encontrado.")  
    if shift is False: \# Falha de permissão  
         raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você não tem permissão para visualizar este turno.")

    return shift

\# PUT / PATCH para atualizar dados do turno (ex: notas) \- Se necessário  
\# DELETE para remover turno (geralmente não recomendado, talvez marcar como cancelado)  
\# @router.delete(...)

\`\`\`

\`\`\`python  
\# agentos-office/routes/check\_ins.py  
\# \==================================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request, UploadFile, File, Form

from schemas.check\_in import CheckInRead, CheckInCreate, CheckInFilter, LocationData  
from schemas.base import MsgDetail  
from services.check\_in\_service import CheckInService  
from utils.auth import require\_role, get\_current\_active\_user  
\# from adapters.vox import process\_audio\_for\_checkin \# Placeholder

router \= APIRouter()

def get\_checkin\_service():  
    return CheckInService()

@router.post(  
    "/",  
    response\_model=CheckInRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Registrar um novo check-in/out",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta"\]))\],  
)  
async def create\_check\_in(  
    request: Request,  
    \# Dados podem vir do corpo JSON ou FormData (se incluir áudio/imagem)  
    check\_in\_type: str \= Form(...), \# "check-in" ou "check-out"  
    latitude: Optional\[float\] \= Form(None),  
    longitude: Optional\[float\] \= Form(None),  
    accuracy: Optional\[float\] \= Form(None),  
    timestamp: Optional\[str\] \= Form(None), \# Frontend pode mandar timestamp específico  
    audio\_file: Optional\[UploadFile\] \= File(None), \# Para check-in por voz via VOX  
    notes: Optional\[str\] \= Form(None),  
    service: CheckInService \= Depends(get\_checkin\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Registra um evento de check-in ou check-out para o usuário logado.  
    Pode incluir dados de localização e, opcionalmente, um áudio para processamento (VOX).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    if not profile\_id:  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil não encontrado no token.")

    location \= None  
    if latitude is not None and longitude is not None:  
        location \= LocationData(latitude=latitude, longitude=longitude, accuracy=accuracy)

    \# Processar áudio, se houver (exemplo placeholder)  
    audio\_content \= None  
    trigger\_info \= None \# Informações extraídas do áudio/sensor  
    if audio\_file:  
        try:  
            \# audio\_content \= await audio\_file.read()  
            \# trigger\_info \= await process\_audio\_for\_checkin(audio\_content, profile\_id, trace\_id)  
            \# Exemplo: O áudio pode conter "check-in na Sede Principal"  
            logger.info(f"Recebido arquivo de áudio para check-in: {audio\_file.filename}")  
            \# Placeholder para simular info extraída  
            trigger\_info \= {"source": "voice", "details": "Check-in via áudio simulado"}  
            \# O serviço usaria 'trigger\_info' para enriquecer o check-in  
        except Exception as e:  
             logger.error(f"Falha ao processar áudio para check-in: {e}", extra={"trace\_id": trace\_id})  
             \# Pode decidir falhar a requisição ou continuar sem os dados do áudio

    checkin\_data \= CheckInCreate(  
        profile\_id=profile\_id, \# Definido pelo usuário logado  
        type=check\_in\_type,  
        location=location,  
        timestamp\_override=timestamp, \# Se o front mandar um timestamp específico  
        notes=notes,  
        trigger\_source=trigger\_info.get("source") if trigger\_info else None,  
        trigger\_details=trigger\_info.get("details") if trigger\_info else None,  
    )

    new\_check\_in \= await service.register\_check\_in(checkin\_data=checkin\_data, trace\_id=trace\_id)  
    if not new\_check\_in:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Falha ao registrar check-in/out.")  
    return new\_check\_in

@router.get(  
    "/",  
    response\_model=List\[CheckInRead\],  
    summary="Listar registros de check-in/out com filtros",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Apenas gestão/admin  
)  
async def list\_check\_ins(  
    request: Request,  
    filters: CheckInFilter \= Depends(),  
    skip: int \= 0,  
    limit: int \= 100,  
    service: CheckInService \= Depends(get\_checkin\_service),  
):  
    """  
    Lista os registros de check-in/out, com filtros por profile\_id, tipo, data, etc.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    trace\_id \= request.state.trace\_id  
    check\_ins \= await service.get\_check\_ins(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return check\_ins

@router.get(  
    "/my",  
    response\_model=List\[CheckInRead\],  
    summary="Listar meus próprios registros de check-in/out",  
    dependencies=\[Depends(require\_role(\["vendedor", "estafeta"\]))\], \# Roles que fazem check-in  
)  
async def list\_my\_check\_ins(  
    request: Request,  
    \# Adicionar filtros específicos se necessário (ex: data, tipo)  
    type: Optional\[str\] \= None,  
    date: Optional\[str\] \= None, \# Ex: "YYYY-MM-DD"  
    skip: int \= 0,  
    limit: int \= 50,  
    service: CheckInService \= Depends(get\_checkin\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """ Lista os registros de check-in/out do usuário autenticado. """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil não encontrado.")

    \# Montar filtro  
    filters \= CheckInFilter(profile\_id=profile\_id, type=type, date=date)  
    check\_ins \= await service.get\_check\_ins(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return check\_ins

\# GET /{check\_in\_id} \- Pode não ser necessário se a listagem for suficiente  
\# @router.get("/{check\_in\_id}", ...)

\# POST /trigger \- Endpoint para receber gatilhos de sensores (VOX, IoT, etc.)  
@router.post(  
    "/trigger",  
    response\_model=CheckInRead, \# Ou talvez só um status 202 Accepted  
    status\_code=status.HTTP\_202\_ACCEPTED,  
    summary="\[Interno\] Receber gatilho de check-in/out de sensor/VOX",  
    \# dependencies=\[Depends(verify\_internal\_request)\], \# Proteger endpoint  
)  
async def handle\_sensor\_trigger(  
    request: Request,  
    \# Payload esperado de VOX ou outro sistema de gatilho  
    trigger\_data: dict, \# Ex: {"sensor\_id": "VOX-SEDE-1", "event\_type": "user\_presence", "profile\_id": "...", "timestamp": "..."}  
    service: CheckInService \= Depends(get\_checkin\_service),  
):  
    """  
    Endpoint para sistemas externos (como VOX) notificarem eventos  
    que devem ser registrados como check-in/out.  
    A autenticação deve ser robusta (mTLS, token de serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Recebido gatilho de sensor/VOX: {trigger\_data}", extra={"trace\_id": trace\_id})

    \# Validar e processar trigger\_data para criar um CheckInCreate  
    \# (A lógica exata depende do payload do gatilho)  
    profile\_id \= trigger\_data.get("profile\_id")  
    event\_type \= trigger\_data.get("event\_type") \# Ex: "user\_entry", "user\_exit"  
    timestamp \= trigger\_data.get("timestamp")  
    source \= trigger\_data.get("sensor\_id", "unknown\_sensor")  
    details \= f"Evento: {event\_type}"

    if not profile\_id or not event\_type:  
         logger.warning("Gatilho recebido inválido (faltando profile\_id ou event\_type)", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Payload do gatilho inválido.")

    \# Mapear event\_type para check-in/check-out  
    check\_in\_type \= "check-in" if "entry" in event\_type.lower() or "presence" in event\_type.lower() else "check-out"

    checkin\_data \= CheckInCreate(  
        profile\_id=profile\_id,  
        type=check\_in\_type,  
        timestamp\_override=timestamp,  
        trigger\_source=source,  
        trigger\_details=details,  
        \# Localização pode vir do sensor ou ser associada à localização do sensor  
    )

    \# Registrar o check-in (pode ser assíncrono se o registro for demorado)  
    await service.register\_check\_in(checkin\_data=checkin\_data, trace\_id=trace\_id)

    \# Retorna 202 Accepted, indicando que o gatilho foi recebido para processamento.  
    \# Opcionalmente, pode retornar o CheckInRead criado se o registro for síncrono.  
    return {"msg": "Gatilho recebido e sendo processado."}

\`\`\`

\`\`\`python  
\# agentos-office/routes/schedules.py  
\# \==================================  
\# TODO: Implementar endpoints para gerenciar escalas (grade semanal)  
\# \- POST /schedules/ : Criar uma escala semanal/diária para um profile\_id  
\# \- GET /schedules/ : Listar escalas (filtros: profile\_id, data, sede)  
\# \- GET /schedules/my : Listar minha escala  
\# \- PUT /schedules/{schedule\_id} : Atualizar uma escala  
\# \- DELETE /schedules/{schedule\_id} : Remover uma escala  
\# Dependências: require\_role(\['admin'\]) para criar/editar/deletar, qualquer user logado para ver a sua.

from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.schedule import ScheduleRead, ScheduleCreate, ScheduleUpdate, ScheduleFilter  
from schemas.base import MsgDetail  
from services.schedule\_service import ScheduleService  
from utils.auth import require\_role, get\_current\_active\_user

router \= APIRouter()

def get\_schedule\_service():  
    return ScheduleService()

@router.post(  
    "/",  
    response\_model=ScheduleRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Criar/Definir escala para um usuário",  
    dependencies=\[Depends(require\_role(\["admin"\]))\],  
)  
async def create\_schedule(  
    schedule\_in: ScheduleCreate,  
    request: Request,  
    service: ScheduleService \= Depends(get\_schedule\_service),  
):  
    """ Cria uma nova entrada na grade de escalas. Requer role 'admin'. """  
    trace\_id \= request.state.trace\_id  
    new\_schedule \= await service.create\_or\_update\_schedule(schedule\_data=schedule\_in, trace\_id=trace\_id)  
    if not new\_schedule:  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Falha ao criar/atualizar escala.")  
    return new\_schedule

@router.get(  
    "/",  
    response\_model=List\[ScheduleRead\],  
    summary="Listar escalas com filtros",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Gestão pode ver todas  
)  
async def list\_schedules(  
    request: Request,  
    filters: ScheduleFilter \= Depends(),  
    skip: int \= 0,  
    limit: int \= 100,  
    service: ScheduleService \= Depends(get\_schedule\_service),  
):  
    """ Lista as escalas com filtros por profile\_id, data, sede. """  
    trace\_id \= request.state.trace\_id  
    schedules \= await service.get\_schedules(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return schedules

@router.get(  
    "/my",  
    response\_model=List\[ScheduleRead\], \# Ou talvez uma visão diferente para o usuário  
    summary="Ver minha escala",  
    dependencies=\[Depends(require\_role(\["vendedor", "estafeta"\]))\], \# Quem tem escala  
)  
async def get\_my\_schedule(  
    request: Request,  
    \# Filtros de data podem ser úteis  
    start\_date: Optional\[str\] \= None, \# YYYY-MM-DD  
    end\_date: Optional\[str\] \= None,   \# YYYY-MM-DD  
    service: ScheduleService \= Depends(get\_schedule\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """ Retorna a escala do usuário logado para um período. """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    if not profile\_id:  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil não encontrado.")

    filters \= ScheduleFilter(profile\_id=profile\_id, start\_date=start\_date, end\_date=end\_date)  
    schedules \= await service.get\_schedules(filters=filters, skip=0, limit=100, trace\_id=trace\_id) \# Limite maior para escala semanal/mensal  
    return schedules

\# PUT e DELETE podem ser necessários para gestão  
\# @router.put("/{schedule\_id}", ...)  
\# @router.delete("/{schedule\_id}", ...)

\`\`\`

\`\`\`python  
\# agentos-office/routes/reports.py  
\# \================================  
\# TODO: Implementar endpoints para gerar relatórios de presença  
\# \- GET /reports/presence/daily : Relatório diário (filtros: data, sede, role)  
\# \- GET /reports/presence/weekly : Relatório semanal  
\# \- GET /reports/presence/summary : Sumário de presença por perfil

from typing import List, Optional, Any  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.report import PresenceReportDaily, PresenceReportSummary \# Schemas específicos para relatórios  
from schemas.base import MsgDetail  
from services.report\_service import ReportService  
from utils.auth import require\_role

router \= APIRouter()

def get\_report\_service():  
    return ReportService()

@router.get(  
    "/presence/daily",  
    response\_model=PresenceReportDaily, \# Ou List\[AlgumSchemaDePresencaDiaria\]  
    summary="Relatório diário de presença",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Gestão/Admin  
)  
async def get\_daily\_presence\_report(  
    request: Request,  
    report\_date: str, \# Formato YYYY-MM-DD  
    sede: Optional\[str\] \= None, \# Filtrar por sede/localização  
    role: Optional\[str\] \= None, \# Filtrar por role  
    service: ReportService \= Depends(get\_report\_service),  
):  
    """  
    Gera um relatório de presença para um dia específico, com filtros opcionais.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    trace\_id \= request.state.trace\_id  
    try:  
        report \= await service.generate\_daily\_presence\_report(  
            report\_date=report\_date,  
            sede=sede,  
            role=role,  
            trace\_id=trace\_id  
        )  
        return report  
    except ValueError as e: \# Exemplo: Data inválida  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except Exception as e:  
        logger.exception("Erro ao gerar relatório diário de presença", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao gerar relatório.")

@router.get(  
    "/presence/summary",  
    response\_model=List\[PresenceReportSummary\],  
    summary="Sumário de presença por período",  
     dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\],  
)  
async def get\_presence\_summary\_report(  
    request: Request,  
    start\_date: str, \# YYYY-MM-DD  
    end\_date: str,   \# YYYY-MM-DD  
    profile\_id: Optional\[str\] \= None, \# Filtrar por usuário específico  
    role: Optional\[str\] \= None,  
    sede: Optional\[str\] \= None,  
    service: ReportService \= Depends(get\_report\_service),  
):  
    """  
    Gera um sumário de presença (ex: horas trabalhadas, dias presentes)  
    para um período, agrupado por usuário ou geral.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    trace\_id \= request.state.trace\_id  
    try:  
        summary \= await service.generate\_presence\_summary(  
            start\_date=start\_date,  
            end\_date=end\_date,  
            profile\_id=profile\_id,  
            role=role,  
            sede=sede,  
            trace\_id=trace\_id  
        )  
        return summary  
    except ValueError as e:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(e))  
    except Exception as e:  
        logger.exception("Erro ao gerar sumário de presença", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao gerar relatório.")

\# Outros relatórios podem ser adicionados (ex: pontualidade, horas extras, etc.)

\`\`\`

\`\`\`python  
\# agentos-office/schemas/shift.py  
\# \===============================  
from typing import Optional, List  
from pydantic import BaseModel, Field  
from datetime import datetime, date  
from enum import Enum

class ShiftStatus(str, Enum):  
    OPEN \= "open"  
    CLOSED \= "closed"  
    \# CANCELLED \= "cancelled" \# Outro status possível

class ShiftBase(BaseModel):  
    profile\_id: str \= Field(..., description="ID do perfil associado ao turno.")  
    start\_time: datetime \= Field(..., description="Data e hora de início do turno.")  
    end\_time: Optional\[datetime\] \= Field(None, description="Data e hora de fim do turno (se fechado).")  
    notes: Optional\[str\] \= Field(None, max\_length=500, description="Notas adicionais sobre o turno.")  
    \# start\_location: Optional\[LocationData\] \# Poderia associar localização ao início/fim  
    \# end\_location: Optional\[LocationData\]

class ShiftCreate(BaseModel):  
    \# profile\_id é inferido do usuário logado na rota  
    notes: Optional\[str\] \= Field(None, max\_length=500)  
    \# start\_time é definido pelo servidor no momento da criação

class ShiftUpdate(BaseModel): \# Usado internamente, talvez não precise de rota direta  
    end\_time: Optional\[datetime\] \= None  
    notes: Optional\[str\] \= None  
    \# Status é gerenciado pelo end\_time

class ShiftRead(ShiftBase):  
    id: str \= Field(..., description="ID único do turno.")  
    status: ShiftStatus \= Field(..., description="Status atual do turno (open/closed).")  
    duration\_minutes: Optional\[float\] \= Field(None, description="Duração do turno em minutos (calculado se fechado).")  
    created\_at: datetime  
    updated\_at: datetime

    class Config:  
        orm\_mode \= True

class ShiftFilter(BaseModel):  
    profile\_id: Optional\[str\] \= None  
    status: Optional\[ShiftStatus\] \= None  
    start\_date: Optional\[date\] \= Field(None, description="Filtrar por data de início (YYYY-MM-DD)")  
    end\_date: Optional\[date\] \= Field(None, description="Filtrar por data de término (YYYY-MM-DD)")  
    \# Adicionar mais filtros se necessário (ex: sede, se aplicável)  
\`\`\`

\`\`\`python  
\# agentos-office/schemas/check\_in.py  
\# \==================================  
from typing import Optional, Literal  
from pydantic import BaseModel, Field, validator  
from datetime import datetime, date

class LocationData(BaseModel):  
    latitude: float  
    longitude: float  
    accuracy: Optional\[float\] \= None \# Precisão em metros, se disponível

class CheckInType(str, Enum):  
    CHECK\_IN \= "check-in"  
    CHECK\_OUT \= "check-out"

class CheckInBase(BaseModel):  
    profile\_id: str \= Field(..., description="ID do perfil que realizou o check-in/out.")  
    type: CheckInType \= Field(..., description="Tipo de evento (check-in ou check-out).")  
    timestamp: datetime \= Field(..., description="Data e hora exata do evento.")  
    location: Optional\[LocationData\] \= Field(None, description="Localização GPS no momento do evento.")  
    notes: Optional\[str\] \= Field(None, max\_length=255, description="Notas adicionais.")  
    trigger\_source: Optional\[str\] \= Field(None, description="Origem do gatilho (ex: 'manual', 'voice', 'sensor:VOX-SEDE-1').")  
    trigger\_details: Optional\[str\] \= Field(None, description="Detalhes adicionais do gatilho.")

class CheckInCreate(BaseModel):  
    profile\_id: str \# Preenchido pelo serviço/rota  
    type: CheckInType  
    location: Optional\[LocationData\] \= None  
    timestamp\_override: Optional\[datetime\] \= Field(None, description="Permite especificar um timestamp (ex: de um sensor). Se None, usa now().")  
    notes: Optional\[str\] \= None  
    trigger\_source: Optional\[str\] \= None  
    trigger\_details: Optional\[str\] \= None

class CheckInRead(CheckInBase):  
    id: str \= Field(..., description="ID único do registro de check-in/out.")  
    \# Herdado: profile\_id, type, timestamp, location, notes, trigger\_source, trigger\_details  
    created\_at: datetime \# Momento em que o registro foi salvo no sistema

    class Config:  
        orm\_mode \= True

class CheckInFilter(BaseModel):  
    profile\_id: Optional\[str\] \= None  
    type: Optional\[CheckInType\] \= None  
    date: Optional\[date\] \= Field(None, description="Filtrar por data específica (YYYY-MM-DD).")  
    start\_datetime: Optional\[datetime\] \= None  
    end\_datetime: Optional\[datetime\] \= None  
    trigger\_source: Optional\[str\] \= None  
    \# Adicionar filtros por localização (ex: dentro de uma área) pode ser complexo  
\`\`\`

\`\`\`python  
\# agentos-office/schemas/schedule.py  
\# \==================================  
from typing import Optional, List  
from pydantic import BaseModel, Field, validator  
from datetime import date, time

class ScheduleEntry(BaseModel):  
    """ Define um bloco de trabalho em um dia específico. """  
    start\_time: time \= Field(..., description="Horário de início do turno agendado.")  
    end\_time: time \= Field(..., description="Horário de fim do turno agendado.")  
    notes: Optional\[str\] \= Field(None, description="Observações para este bloco.")

class ScheduleBase(BaseModel):  
    profile\_id: str \= Field(..., description="ID do perfil para o qual a escala se aplica.")  
    schedule\_date: date \= Field(..., description="Data específica da escala.")  
    sede: Optional\[str\] \= Field(None, description="Sede ou local de trabalho associado (se aplicável).")  
    entries: List\[ScheduleEntry\] \= Field(..., description="Blocos de horário para o dia.")

class ScheduleCreate(ScheduleBase):  
    pass \# Assume que todos os campos são necessários para criar

class ScheduleUpdate(BaseModel):  
    \# Permite atualizar campos específicos de uma escala existente  
    sede: Optional\[str\] \= None  
    entries: Optional\[List\[ScheduleEntry\]\] \= None

class ScheduleRead(ScheduleBase):  
    id: str \= Field(..., description="ID único da entrada da escala.")  
    created\_at: datetime  
    updated\_at: datetime

    class Config:  
        orm\_mode \= True

class ScheduleFilter(BaseModel):  
    profile\_id: Optional\[str\] \= None  
    start\_date: Optional\[date\] \= Field(None, description="Data inicial do período (YYYY-MM-DD)")  
    end\_date: Optional\[date\] \= Field(None, description="Data final do período (YYYY-MM-DD)")  
    sede: Optional\[str\] \= None  
\`\`\`

\`\`\`python  
\# agentos-office/schemas/report.py  
\# \================================  
from typing import List, Optional, Dict, Any  
from pydantic import BaseModel, Field  
from datetime import date, time

\# Schema para um item no relatório diário  
class DailyPresenceItem(BaseModel):  
    profile\_id: str  
    profile\_name: Optional\[str\] \= None \# Nome pode ser enriquecido buscando no agentos-pessoas  
    role: Optional\[str\] \= None \# Role principal no dia  
    first\_check\_in: Optional\[time\] \= None  
    last\_check\_out: Optional\[time\] \= None  
    total\_duration\_minutes: Optional\[float\] \= None \# Duração total entre primeiro check-in e último check-out  
    shift\_start: Optional\[time\] \= None \# Horário de início do turno no dia (se houver)  
    shift\_end: Optional\[time\] \= None   \# Horário de fim do turno no dia (se houver)  
    is\_present: bool \= Field(False, description="Indica se houve alguma atividade no dia.")  
    notes: Optional\[List\[str\]\] \= None \# Compilado de notas de check-in/out

\# Schema para o relatório diário completo  
class PresenceReportDaily(BaseModel):  
    report\_date: date  
    generated\_at: datetime  
    filters\_applied: Dict\[str, Any\] \# Quais filtros foram usados (sede, role)  
    presence\_data: List\[DailyPresenceItem\]

\# Schema para o sumário de presença por usuário  
class PresenceReportSummary(BaseModel):  
    profile\_id: str  
    profile\_name: Optional\[str\] \= None  
    role: Optional\[str\] \= None \# Role mais comum no período?  
    period\_start\_date: date  
    period\_end\_date: date  
    total\_days\_present: int \= 0  
    total\_hours\_recorded: float \= 0.0 \# Baseado na duração dos turnos ou check-ins/outs  
    average\_daily\_hours: Optional\[float\] \= None  
    \# Outras métricas podem ser adicionadas: pontualidade, dias de ausência, etc.  
\`\`\`

\`\`\`python  
\# agentos-office/schemas/base.py  
\# \==============================  
\# Reutilizar a estrutura do agentos-pessoas  
from pydantic import BaseModel, Field  
from pydantic\_settings import BaseSettings

class MsgDetail(BaseModel):  
    msg: str \= Field(..., description="Mensagem descritiva.")

class Settings(BaseSettings):  
    APP\_NAME: str \= "AgentOS Office"  
    LOG\_LEVEL: str \= "INFO"  
    \# JWT\_SECRET: str \= "your-very-secret-key-office" \# Usar segredo diferente ou o mesmo? Depende da estratégia.  
    \# DATABASE\_URL: str \= "postgresql+asyncpg://user:pass@host/db\_office"  
    \# PESSOAS\_SERVICE\_URL: str \= "http://agentos-pessoas:8001/v1" \# URL para chamar o serviço Pessoas

    class Config:  
        env\_file \= '.env'  
        env\_file\_encoding \= 'utf-8'

\`\`\`

\`\`\`python  
\# agentos-office/services/shift\_service.py  
\# \========================================  
from typing import List, Optional, Union  
from loguru import logger  
import uuid  
from datetime import datetime, timezone, timedelta

from schemas.shift import ShiftCreate, ShiftUpdate, ShiftRead, ShiftFilter, ShiftStatus  
\# from models.shift import Shift \# Modelo ORM  
\# from adapters.database import get\_db\_session  
\# from adapters.http\_client import make\_internal\_request, http\_client \# Para chamar Pessoas  
\# from schemas.base import Settings

\# settings \= Settings()

\# \--- Simulação de Banco de Dados \---  
fake\_shift\_db \= {} \# { "shift\_id": { ... shift data ... } }

class ShiftService:  
    def \_\_init\_\_(self):  
        \# self.db\_session \= get\_db\_session()  
        logger.info("ShiftService inicializado.")

    async def start\_shift(self, profile\_id: str, shift\_data: ShiftCreate, trace\_id: Optional\[str\] \= None) \-\> Optional\[ShiftRead\]:  
        """ Inicia um novo turno para o perfil. """  
        logger.info(f"Iniciando turno para profile\_id={profile\_id}", extra={"trace\_id": trace\_id})

        \# Validação: Verificar se já existe um turno aberto para este usuário  
        for shift in fake\_shift\_db.values():  
            if shift\["profile\_id"\] \== profile\_id and shift\["status"\] \== ShiftStatus.OPEN:  
                logger.warning(f"Tentativa de iniciar turno, mas já existe um aberto para profile\_id={profile\_id}", extra={"trace\_id": trace\_id})  
                return None \# Ou levantar exceção específica

        shift\_id \= str(uuid.uuid4())  
        now \= datetime.now(timezone.utc)

        new\_shift \= {  
            "id": shift\_id,  
            "profile\_id": profile\_id,  
            "start\_time": now,  
            "end\_time": None,  
            "notes": shift\_data.notes,  
            "status": ShiftStatus.OPEN,  
            "duration\_minutes": None,  
            "created\_at": now,  
            "updated\_at": now,  
        }  
        fake\_shift\_db\[shift\_id\] \= new\_shift  
        logger.success(f"Turno iniciado com sucesso: shift\_id={shift\_id}, profile\_id={profile\_id}", extra={"trace\_id": trace\_id})  
        return ShiftRead(\*\*new\_shift)

    async def end\_shift(self, shift\_id: str, requester\_profile\_id: str, requester\_roles: List\[str\], trace\_id: Optional\[str\] \= None) \-\> Union\[ShiftRead, None, bool\]:  
        """ Finaliza um turno existente. """  
        logger.info(f"Tentando finalizar turno shift\_id={shift\_id} por requester\_profile\_id={requester\_profile\_id}", extra={"trace\_id": trace\_id})  
        shift \= fake\_shift\_db.get(shift\_id)

        if not shift:  
            logger.warning(f"Turno shift\_id={shift\_id} não encontrado para finalizar.", extra={"trace\_id": trace\_id})  
            return None \# Não encontrado  
        if shift\["status"\] \== ShiftStatus.CLOSED:  
            logger.warning(f"Turno shift\_id={shift\_id} já está finalizado.", extra={"trace\_id": trace\_id})  
            return None \# Já fechado

        \# Verificação de permissão  
        is\_admin \= "admin" in requester\_roles  
        is\_owner \= shift\["profile\_id"\] \== requester\_profile\_id  
        if not is\_owner and not is\_admin:  
            logger.warning(f"Permissão negada para requester\_profile\_id={requester\_profile\_id} finalizar shift\_id={shift\_id} (não é dono nem admin).", extra={"trace\_id": trace\_id})  
            return False \# Falha de permissão

        now \= datetime.now(timezone.utc)  
        shift\["end\_time"\] \= now  
        shift\["status"\] \= ShiftStatus.CLOSED  
        shift\["updated\_at"\] \= now

        \# Calcular duração  
        if shift\["start\_time"\]:  
             duration \= shift\["end\_time"\] \- shift\["start\_time"\]  
             shift\["duration\_minutes"\] \= duration.total\_seconds() / 60

        fake\_shift\_db\[shift\_id\] \= shift \# Salvar atualização  
        logger.success(f"Turno finalizado com sucesso: shift\_id={shift\_id}", extra={"trace\_id": trace\_id})  
        return ShiftRead(\*\*shift)

    async def get\_shifts(self, filters: ShiftFilter, skip: int, limit: int, trace\_id: Optional\[str\] \= None) \-\> List\[ShiftRead\]:  
        """ Lista turnos com filtros (simulação). """  
        logger.info(f"Listando turnos com filtros: {filters.model\_dump(exclude\_none=True)}", extra={"trace\_id": trace\_id})  
        results \= \[\]  
        for shift\_data in fake\_shift\_db.values():  
            match \= True  
            if filters.profile\_id and shift\_data\["profile\_id"\] \!= filters.profile\_id:  
                match \= False  
            if filters.status and shift\_data\["status"\] \!= filters.status:  
                match \= False  
            \# Filtro de data (simplificado: verifica se start\_time cai no dia)  
            if filters.start\_date and shift\_data\["start\_time"\].date() \< filters.start\_date:  
                 match \= False  
            if filters.end\_date and shift\_data\["start\_time"\].date() \> filters.end\_date:  
                 match \= False  
            \# Adicionar mais filtros aqui...

            if match:  
                results.append(ShiftRead(\*\*shift\_data))

        \# Ordenar por start\_time descendente (mais recentes primeiro)  
        results.sort(key=lambda s: s.start\_time, reverse=True)

        return results\[skip : skip \+ limit\]

    async def get\_shift\_by\_id(self, shift\_id: str, requester\_profile\_id: str, requester\_roles: List\[str\], trace\_id: Optional\[str\] \= None) \-\> Union\[ShiftRead, None, bool\]:  
        """ Busca um turno pelo ID com verificação de permissão. """  
        logger.info(f"Buscando turno shift\_id={shift\_id}", extra={"trace\_id": trace\_id})  
        shift\_data \= fake\_shift\_db.get(shift\_id)  
        if not shift\_data:  
            logger.warning(f"Turno shift\_id={shift\_id} não encontrado.", extra={"trace\_id": trace\_id})  
            return None \# Não encontrado

        \# Verificação de permissão  
        is\_admin \= "admin" in requester\_roles  
        is\_vendedor \= "vendedor" in requester\_roles \# Vendedor pode ver todos? Ou só os da sua equipe? (Simplificado aqui)  
        is\_owner \= shift\_data\["profile\_id"\] \== requester\_profile\_id

        if not is\_owner and not is\_admin and not is\_vendedor: \# Ajustar lógica de permissão conforme regra de negócio  
            logger.warning(f"Permissão negada para requester\_profile\_id={requester\_profile\_id} visualizar shift\_id={shift\_id}.", extra={"trace\_id": trace\_id})  
            return False \# Permissão negada

        return ShiftRead(\*\*shift\_data)

\`\`\`

\`\`\`python  
\# agentos-office/services/check\_in\_service.py  
\# \===========================================  
from typing import List, Optional  
from loguru import logger  
import uuid  
from datetime import datetime, timezone, date

from schemas.check\_in import CheckInCreate, CheckInRead, CheckInFilter, CheckInType  
\# from models.check\_in import CheckIn \# Modelo ORM  
\# from adapters.database import get\_db\_session  
\# from adapters.http\_client import make\_internal\_request \# Para buscar dados do perfil, se necessário

\# \--- Simulação de Banco de Dados \---  
fake\_check\_in\_db \= {} \# { "check\_in\_id": { ... check-in data ... } }

class CheckInService:  
    def \_\_init\_\_(self):  
        \# self.db\_session \= get\_db\_session()  
        logger.info("CheckInService inicializado.")

    async def register\_check\_in(self, checkin\_data: CheckInCreate, trace\_id: Optional\[str\] \= None) \-\> Optional\[CheckInRead\]:  
        """ Registra um novo evento de check-in/out. """  
        logger.info(f"Registrando {checkin\_data.type} para profile\_id={checkin\_data.profile\_id}, Source={checkin\_data.trigger\_source}", extra={"trace\_id": trace\_id})

        check\_in\_id \= str(uuid.uuid4())  
        now \= datetime.now(timezone.utc)  
        event\_timestamp \= checkin\_data.timestamp\_override or now \# Usa override se fornecido

        \# Validação: Pode haver regras, ex: não pode dar check-out sem check-in no mesmo dia?  
        \# (Lógica complexa, omitida na simulação)

        new\_check\_in \= {  
            "id": check\_in\_id,  
            "profile\_id": checkin\_data.profile\_id,  
            "type": checkin\_data.type,  
            "timestamp": event\_timestamp,  
            "location": checkin\_data.location.model\_dump() if checkin\_data.location else None,  
            "notes": checkin\_data.notes,  
            "trigger\_source": checkin\_data.trigger\_source,  
            "trigger\_details": checkin\_data.trigger\_details,  
            "created\_at": now, \# Momento do registro no sistema  
        }  
        fake\_check\_in\_db\[check\_in\_id\] \= new\_check\_in  
        logger.success(f"Check-in/out registrado: id={check\_in\_id}, type={checkin\_data.type}, profile\_id={checkin\_data.profile\_id}", extra={"trace\_id": trace\_id})  
        return CheckInRead(\*\*new\_check\_in)

    async def get\_check\_ins(self, filters: CheckInFilter, skip: int, limit: int, trace\_id: Optional\[str\] \= None) \-\> List\[CheckInRead\]:  
        """ Lista registros de check-in/out com filtros (simulação). """  
        logger.info(f"Listando check-ins com filtros: {filters.model\_dump(exclude\_none=True)}", extra={"trace\_id": trace\_id})  
        results \= \[\]  
        for checkin\_data in fake\_check\_in\_db.values():  
            match \= True  
            if filters.profile\_id and checkin\_data\["profile\_id"\] \!= filters.profile\_id:  
                match \= False  
            if filters.type and checkin\_data\["type"\] \!= filters.type:  
                match \= False  
            \# Filtro de data/datetime  
            event\_dt \= checkin\_data\["timestamp"\]  
            if filters.date and event\_dt.date() \!= filters.date:  
                match \= False  
            if filters.start\_datetime and event\_dt \< filters.start\_datetime:  
                 match \= False  
            if filters.end\_datetime and event\_dt \> filters.end\_datetime:  
                 match \= False  
            if filters.trigger\_source and checkin\_data\["trigger\_source"\] \!= filters.trigger\_source:  
                 match \= False  
            \# Adicionar mais filtros aqui...

            if match:  
                results.append(CheckInRead(\*\*checkin\_data))

        \# Ordenar por timestamp descendente (mais recentes primeiro)  
        results.sort(key=lambda c: c.timestamp, reverse=True)

        return results\[skip : skip \+ limit\]

\`\`\`

\`\`\`python  
\# agentos-office/services/schedule\_service.py  
\# \===========================================  
\# Placeholder para a lógica de negócios de gestão de escalas  
from typing import List, Optional  
from loguru import logger  
import uuid  
from datetime import datetime, timezone, date

from schemas.schedule import ScheduleCreate, ScheduleRead, ScheduleFilter  
\# from models.schedule import Schedule \# ORM  
\# from adapters.database import get\_db\_session  
\# from adapters.http\_client import make\_internal\_request, Settings \# Chamar Pessoas

\# \--- Simulação de Banco de Dados \---  
fake\_schedule\_db \= {} \# { "schedule\_id": { ... schedule data ... } }

class ScheduleService:  
    def \_\_init\_\_(self):  
        \# self.db \= get\_db\_session()  
        logger.info("ScheduleService inicializado.")

    async def create\_or\_update\_schedule(self, schedule\_data: ScheduleCreate, trace\_id: Optional\[str\] \= None) \-\> Optional\[ScheduleRead\]:  
        """ Cria ou atualiza a escala para um profile\_id em uma data específica. """  
        log\_msg \= f"Criando/atualizando escala para profile\_id={schedule\_data.profile\_id}, date={schedule\_data.schedule\_date}"  
        logger.info(log\_msg, extra={"trace\_id": trace\_id})

        \# Lógica de validação:  
        \# \- O profile\_id existe? (Consultar agentos-pessoas)  
        \# \- Os horários são válidos? (end\_time \> start\_time)  
        \# \- Evitar sobreposição de escalas para o mesmo profile?

        \# Simulação: Se já existir para profile+data, atualiza, senão cria.  
        existing\_id \= None  
        for sid, sdata in fake\_schedule\_db.items():  
            if sdata\["profile\_id"\] \== schedule\_data.profile\_id and sdata\["schedule\_date"\] \== schedule\_data.schedule\_date:  
                 existing\_id \= sid  
                 break

        now \= datetime.now(timezone.utc)  
        schedule\_id \= existing\_id or str(uuid.uuid4())

        new\_schedule \= schedule\_data.model\_dump()  
        new\_schedule\["id"\] \= schedule\_id  
        new\_schedule\["created\_at"\] \= fake\_schedule\_db.get(schedule\_id, {}).get("created\_at", now) \# Mantem created\_at original  
        new\_schedule\["updated\_at"\] \= now  
        \# Converter time para string ou formato adequado para JSON/DB fake  
        for entry in new\_schedule.get("entries", \[\]):  
             entry\["start\_time"\] \= entry\["start\_time"\].isoformat()  
             entry\["end\_time"\] \= entry\["end\_time"\].isoformat()  
        \# Converter date para string  
        new\_schedule\["schedule\_date"\] \= new\_schedule\["schedule\_date"\].isoformat()

        fake\_schedule\_db\[schedule\_id\] \= new\_schedule  
        action \= "atualizada" if existing\_id else "criada"  
        logger.success(f"Escala {action} com sucesso: id={schedule\_id}", extra={"trace\_id": trace\_id})

        \# Re-parsear para retornar o objeto Pydantic correto  
        \# (Isso é gambiarra da simulação, com ORM seria direto)  
        new\_schedule\["schedule\_date"\] \= date.fromisoformat(new\_schedule\["schedule\_date"\])  
        for entry in new\_schedule.get("entries", \[\]):  
            entry\["start\_time"\] \= time.fromisoformat(entry\["start\_time"\])  
            entry\["end\_time"\] \= time.fromisoformat(entry\["end\_time"\])

        return ScheduleRead(\*\*new\_schedule)

    async def get\_schedules(self, filters: ScheduleFilter, skip: int, limit: int, trace\_id: Optional\[str\] \= None) \-\> List\[ScheduleRead\]:  
        """ Lista escalas com filtros (simulação). """  
        logger.info(f"Listando escalas com filtros: {filters.model\_dump(exclude\_none=True)}", extra={"trace\_id": trace\_id})  
        results \= \[\]  
        for schedule\_data\_raw in fake\_schedule\_db.values():  
             \# Simulação precisa re-parsear datas/horas armazenadas como string  
            schedule\_data \= schedule\_data\_raw.copy()  
            schedule\_data\["schedule\_date"\] \= date.fromisoformat(schedule\_data\["schedule\_date"\])  
            \# entries não precisam ser re-parseadas para filtragem básica

            match \= True  
            if filters.profile\_id and schedule\_data\["profile\_id"\] \!= filters.profile\_id:  
                match \= False  
            if filters.start\_date and schedule\_data\["schedule\_date"\] \< filters.start\_date:  
                 match \= False  
            if filters.end\_date and schedule\_data\["schedule\_date"\] \> filters.end\_date:  
                 match \= False  
            if filters.sede and schedule\_data.get("sede") \!= filters.sede:  
                 match \= False

            if match:  
                 \# Re-parsear entries antes de criar o objeto Read  
                 for entry in schedule\_data.get("entries", \[\]):  
                      entry\["start\_time"\] \= time.fromisoformat(entry\["start\_time"\])  
                      entry\["end\_time"\] \= time.fromisoformat(entry\["end\_time"\])  
                 results.append(ScheduleRead(\*\*schedule\_data))

        \# Ordenar por data e depois profile\_id  
        results.sort(key=lambda s: (s.schedule\_date, s.profile\_id))

        return results\[skip : skip \+ limit\]

\`\`\`

\`\`\`python  
\# agentos-office/services/report\_service.py  
\# \=========================================  
from typing import List, Optional, Dict, Any  
from loguru import logger  
from datetime import datetime, date, time, timedelta, timezone  
from collections import defaultdict

from schemas.report import PresenceReportDaily, DailyPresenceItem, PresenceReportSummary  
\# from schemas.base import Settings  
\# from adapters.http\_client import make\_internal\_request, http\_client \# Chamar Pessoas  
\# Importar serviços internos para buscar dados  
from .check\_in\_service import CheckInService, CheckInFilter, CheckInRead  
from .shift\_service import ShiftService, ShiftFilter, ShiftRead  
from .schedule\_service import ScheduleService, ScheduleFilter, ScheduleRead

\# settings \= Settings()  
\# PESSOAS\_URL \= settings.PESSOAS\_SERVICE\_URL

class ReportService:  
    def \_\_init\_\_(self):  
        self.check\_in\_service \= CheckInService()  
        self.shift\_service \= ShiftService()  
        self.schedule\_service \= ScheduleService()  
        \# Cache simples para nomes/roles (em produção, usar Redis ou similar)  
        self.profile\_cache \= {}  
        logger.info("ReportService inicializado.")

    async def \_get\_profile\_info(self, profile\_id: str, trace\_id: Optional\[str\] \= None) \-\> Dict\[str, Any\]:  
        """ Helper para buscar dados do perfil (com cache simples). """  
        if profile\_id in self.profile\_cache:  
             \# TODO: Adicionar TTL ao cache  
             return self.profile\_cache\[profile\_id\]

        logger.debug(f"Buscando dados do perfil {profile\_id} no serviço Pessoas.", extra={"trace\_id": trace\_id})  
        try:  
            \# response \= await make\_internal\_request("GET", PESSOAS\_URL, f"/integrations/profile/{profile\_id}", trace\_id=trace\_id)  
            \# profile\_data \= response.json()

            \# Simulação: Retorna dados fakes  
            profile\_data \= {  
                "id": profile\_id,  
                "first\_name": f"User\_{profile\_id\[:4\]}",  
                "last\_name": "Test",  
                "roles": \["estafeta"\] if "estafeta" in profile\_id else \["vendedor"\],  
            }  
            \# Fim Simulação

            info \= {  
                "name": f"{profile\_data.get('first\_name', '')} {profile\_data.get('last\_name', '')}".strip(),  
                "roles": profile\_data.get("roles", \[\])  
            }  
            self.profile\_cache\[profile\_id\] \= info  
            return info  
        except Exception as e:  
            logger.error(f"Falha ao buscar dados do perfil {profile\_id}: {e}", extra={"trace\_id": trace\_id})  
            return {"name": "Erro ao buscar nome", "roles": \[\]}

    async def generate\_daily\_presence\_report(  
        self, report\_date: str, sede: Optional\[str\], role: Optional\[str\], trace\_id: Optional\[str\] \= None  
    ) \-\> PresenceReportDaily:  
        """ Gera o relatório diário de presença. """  
        logger.info(f"Gerando relatório diário de presença para {report\_date}, Sede={sede}, Role={role}", extra={"trace\_id": trace\_id})  
        try:  
            report\_dt \= date.fromisoformat(report\_date)  
        except ValueError:  
            logger.warning(f"Formato de data inválido para relatório: {report\_date}", extra={"trace\_id": trace\_id})  
            raise ValueError("Formato de data inválido. Use YYYY-MM-DD.")

        \# 1\. Buscar todos os check-ins do dia  
        check\_in\_filter \= CheckInFilter(date=report\_dt)  
        \# Não filtrar por profile\_id aqui, pegar todos e filtrar depois se role/sede for especificado  
        all\_check\_ins\_today \= await self.check\_in\_service.get\_check\_ins(filters=check\_in\_filter, skip=0, limit=1000, trace\_id=trace\_id) \# Limite alto

        \# 2\. Buscar turnos que iniciaram ou terminaram no dia (ou estavam ativos)  
        \# (A lógica exata de filtro de turno pode variar)  
        shift\_filter \= ShiftFilter(start\_date=report\_dt, end\_date=report\_dt) \# Simplificado: turnos que começaram no dia  
        all\_shifts\_today \= await self.shift\_service.get\_shifts(filters=shift\_filter, skip=0, limit=1000, trace\_id=trace\_id)

        \# 3\. Buscar escalas para o dia (para saber quem \*deveria\* estar presente)  
        schedule\_filter \= ScheduleFilter(start\_date=report\_dt, end\_date=report\_dt, sede=sede) \# Filtrar por sede aqui se fornecido  
        schedules\_today \= await self.schedule\_service.get\_schedules(filters=schedule\_filter, skip=0, limit=1000, trace\_id=trace\_id)

        \# 4\. Processar e agregar dados por profile\_id  
        presence\_items\_map \= defaultdict(lambda: DailyPresenceItem(profile\_id="", is\_present=False)) \# Usar dict para agregar

        \# Processar check-ins  
        profiles\_with\_activity \= set()  
        for ci in all\_check\_ins\_today:  
            pid \= ci.profile\_id  
            profiles\_with\_activity.add(pid)  
            if pid not in presence\_items\_map:  
                 presence\_items\_map\[pid\] \= DailyPresenceItem(profile\_id=pid)

            presence\_items\_map\[pid\].is\_present \= True  
            ts \= ci.timestamp.time() \# Pega só a hora

            if ci.type \== CheckInType.CHECK\_IN:  
                if presence\_items\_map\[pid\].first\_check\_in is None or ts \< presence\_items\_map\[pid\].first\_check\_in:  
                    presence\_items\_map\[pid\].first\_check\_in \= ts  
            elif ci.type \== CheckInType.CHECK\_OUT:  
                 if presence\_items\_map\[pid\].last\_check\_out is None or ts \> presence\_items\_map\[pid\].last\_check\_out:  
                     presence\_items\_map\[pid\].last\_check\_out \= ts

            if ci.notes:  
                if presence\_items\_map\[pid\].notes is None: presence\_items\_map\[pid\].notes \= \[\]  
                presence\_items\_map\[pid\].notes.append(f"{ci.timestamp.strftime('%H:%M')} ({ci.type}): {ci.notes}")

        \# Processar turnos (para pegar start/end e duração se não houver check-ins)  
        for shift in all\_shifts\_today:  
             pid \= shift.profile\_id  
             profiles\_with\_activity.add(pid)  
             if pid not in presence\_items\_map:  
                 presence\_items\_map\[pid\] \= DailyPresenceItem(profile\_id=pid)

             presence\_items\_map\[pid\].is\_present \= True \# Teve turno, estava presente  
             if shift.start\_time.date() \== report\_dt:  
                 start\_t \= shift.start\_time.time()  
                 if presence\_items\_map\[pid\].shift\_start is None or start\_t \< presence\_items\_map\[pid\].shift\_start:  
                     presence\_items\_map\[pid\].shift\_start \= start\_t  
                     \# Se não houver check-in, usar horário do turno como fallback  
                     if presence\_items\_map\[pid\].first\_check\_in is None: presence\_items\_map\[pid\].first\_check\_in \= start\_t

             if shift.end\_time and shift.end\_time.date() \== report\_dt:  
                 end\_t \= shift.end\_time.time()  
                 if presence\_items\_map\[pid\].shift\_end is None or end\_t \> presence\_items\_map\[pid\].shift\_end:  
                     presence\_items\_map\[pid\].shift\_end \= end\_t  
                     if presence\_items\_map\[pid\].last\_check\_out is None: presence\_items\_map\[pid\].last\_check\_out \= end\_t

             \# Calcular duração total (usar check-ins se disponíveis, senão turno)  
             first \= presence\_items\_map\[pid\].first\_check\_in or presence\_items\_map\[pid\].shift\_start  
             last \= presence\_items\_map\[pid\].last\_check\_out or presence\_items\_map\[pid\].shift\_end  
             if first and last:  
                 \# Precisa combinar com a data para calcular timedelta  
                 start\_dt \= datetime.combine(report\_dt, first, tzinfo=timezone.utc) \# Assumindo UTC  
                 end\_dt \= datetime.combine(report\_dt, last, tzinfo=timezone.utc)  
                 if end\_dt \> start\_dt:  
                     duration \= (end\_dt \- start\_dt).total\_seconds() / 60  
                     presence\_items\_map\[pid\].total\_duration\_minutes \= duration

        \# Incluir pessoas escaladas que não tiveram atividade (ausentes)  
        scheduled\_profiles \= set(s.profile\_id for s in schedules\_today)  
        absent\_profiles \= scheduled\_profiles \- profiles\_with\_activity  
        for pid in absent\_profiles:  
             if pid not in presence\_items\_map: \# Garante que não sobrescreva se já existia por algum motivo  
                 presence\_items\_map\[pid\] \= DailyPresenceItem(profile\_id=pid, is\_present=False, notes=\["Ausente (escalado)"\])

        \# 5\. Enriquecer com dados do perfil e aplicar filtro de role (se houver)  
        final\_presence\_list: List\[DailyPresenceItem\] \= \[\]  
        all\_profile\_ids \= list(presence\_items\_map.keys())  
        profile\_infos \= {pid: await self.\_get\_profile\_info(pid, trace\_id) for pid in all\_profile\_ids}

        for pid, item in presence\_items\_map.items():  
            profile\_info \= profile\_infos.get(pid, {})  
            item.profile\_name \= profile\_info.get("name", pid)  
            item.role \= ", ".join(profile\_info.get("roles", \[\])) \# Pega todas as roles

            \# Aplicar filtro de role (se especificado)  
            if role and role not in profile\_info.get("roles", \[\]):  
                continue \# Pula este usuário se não tiver a role filtrada

            \# Aplicar filtro de sede (se não foi aplicado na busca de escala)  
            \# Isso exigiria saber a sede do usuário ou do turno/checkin. Simplicado aqui.

            final\_presence\_list.append(item)

        \# Ordenar resultado final (ex: por nome)  
        final\_presence\_list.sort(key=lambda x: x.profile\_name or x.profile\_id)

        report \= PresenceReportDaily(  
            report\_date=report\_dt,  
            generated\_at=datetime.now(timezone.utc),  
            filters\_applied={"date": report\_date, "sede": sede, "role": role},  
            presence\_data=final\_presence\_list  
        )  
        logger.success(f"Relatório diário gerado para {report\_date} com {len(final\_presence\_list)} entradas.", extra={"trace\_id": trace\_id})  
        return report

    async def generate\_presence\_summary(  
        self, start\_date: str, end\_date: str, profile\_id: Optional\[str\],  
        role: Optional\[str\], sede: Optional\[str\], trace\_id: Optional\[str\] \= None  
    ) \-\> List\[PresenceReportSummary\]:  
        """ Gera um sumário de presença para um período. """  
        logger.info(f"Gerando sumário de presença de {start\_date} a {end\_date}", extra={"trace\_id": trace\_id})  
        \# TODO: Implementar lógica similar ao relatório diário, mas agregando por período.  
        \# 1\. Definir datas de início e fim.  
        \# 2\. Buscar todos os check-ins e turnos relevantes no período.  
        \# 3\. Iterar dia a dia (ou buscar dados agregados se o DB permitir).  
        \# 4\. Calcular métricas (dias presentes, horas totais) por profile\_id.  
        \# 5\. Enriquecer com dados do perfil.  
        \# 6\. Aplicar filtros (profile\_id, role, sede).  
        \# 7\. Retornar lista de PresenceReportSummary.

        \# Simulação básica:  
        summary\_list \= \[\]  
        \# Supondo que temos uma lista de profile\_ids para gerar o sumário  
        pids\_to\_process \= \[\]  
        if profile\_id:  
             pids\_to\_process \= \[profile\_id\]  
        else:  
             \# Pegar todos os PIDs unicos de checkins/shifts no período (ou de Pessoas com a role/sede?)  
             \# Simulação:  
             pids\_to\_process \= list(set(c\["profile\_id"\] for c in fake\_check\_in\_db.values()))\[:5\] \# Pega alguns

        start\_dt \= date.fromisoformat(start\_date)  
        end\_dt \= date.fromisoformat(end\_date)

        for pid in pids\_to\_process:  
            profile\_info \= await self.\_get\_profile\_info(pid, trace\_id)  
            \# Filtrar por role aqui  
            if role and role not in profile\_info.get("roles", \[\]):  
                continue

            \# Lógica de cálculo (simulada)  
            days\_present \= 0  
            total\_minutes \= 0  
            current\_date \= start\_dt  
            while current\_date \<= end\_dt:  
                 \# Verificar se houve check-in ou turno neste dia para este pid  
                 \# (Consulta simulada ao fake\_db)  
                 has\_activity \= any(  
                     (c\["profile\_id"\] \== pid and c\["timestamp"\].date() \== current\_date)  
                     for c in fake\_check\_in\_db.values()  
                 ) or any(  
                     (s\["profile\_id"\] \== pid and s\["start\_time"\].date() \== current\_date)  
                     for s in fake\_shift\_db.values()  
                 )

                 if has\_activity:  
                     days\_present \+= 1  
                     \# Calcular horas do dia (lógica complexa, simulação simples)  
                     daily\_minutes \= sum(  
                         s\["duration\_minutes"\]  
                         for s in fake\_shift\_db.values()  
                         if s\["profile\_id"\] \== pid and s\["start\_time"\].date() \== current\_date and s\["duration\_minutes"\]  
                     )  
                     if daily\_minutes \== 0: daily\_minutes \= 8 \* 60 \# Default 8h se não achar turno fechado  
                     total\_minutes \+= daily\_minutes

                 current\_date \+= timedelta(days=1)

            summary \= PresenceReportSummary(  
                profile\_id=pid,  
                profile\_name=profile\_info.get("name"),  
                role=", ".join(profile\_info.get("roles", \[\])),  
                period\_start\_date=start\_dt,  
                period\_end\_date=end\_dt,  
                total\_days\_present=days\_present,  
                total\_hours\_recorded=round(total\_minutes / 60, 2),  
                average\_daily\_hours=round((total\_minutes / days\_present / 60\) if days\_present \> 0 else 0, 2\)  
            )  
            summary\_list.append(summary)

        logger.success(f"Sumário de presença gerado com {len(summary\_list)} entradas.", extra={"trace\_id": trace\_id})  
        return summary\_list

\`\`\`

\`\`\`python  
\# agentos-office/utils/auth.py  
\# \============================  
\# Reutilizar exatamente o mesmo arquivo utils/auth.py do agentos-pessoas  
\# (Copiar o conteúdo ou usar um módulo compartilhado/lib interna)  
\# Placeholder para lógica de autenticação e autorização  
from typing import List, Optional \# Adicionado para compatibilidade  
from fastapi import Depends, HTTPException, status, Request  
from fastapi.security import OAuth2PasswordBearer, SecurityScopes  
from jose import JWTError, jwt  
from pydantic import BaseModel  
from loguru import logger

\# Configuração (deve vir de settings)  
JWT\_SECRET \= "your-very-secret-key-office" \# Pode ser diferente ou igual ao Pessoas  
ALGORITHM \= "HS256"

\# Schema para dados do usuário dentro do token  
class TokenData(BaseModel):  
    username: Optional\[str\] \= None \# Ou 'sub'  
    profile\_id: Optional\[str\] \= None \# Importante para este módulo  
    roles: List\[str\] \= \[\]

\# Função para verificar o token (exemplo básico)  
def verify\_token(token: str, secret\_key: str) \-\> Optional\[dict\]:  
    try:  
        payload \= jwt.decode(token, secret\_key, algorithms=\[ALGORITHM\])  
        return payload  
    except JWTError as e:  
        logger.warning(f"Erro na validação do JWT: {e}")  
        raise HTTPException(  
            status\_code=status.HTTP\_401\_UNAUTHORIZED,  
            detail="Token inválido ou expirado",  
            headers={"WWW-Authenticate": "Bearer"},  
        )

\# Dependência para obter o usuário atual da request.state (populado pelo middleware)  
async def get\_current\_user(request: Request) \-\> Optional\[dict\]:  
    user \= getattr(request.state, "user", None)  
    if not user or user\["id"\] \== "guest":  
        raise HTTPException(  
            status\_code=status.HTTP\_401\_UNAUTHORIZED,  
            detail="Não autenticado",  
            headers={"WWW-Authenticate": "Bearer"},  
        )  
    return user

\# Dependência combinada: verifica autenticação e retorna usuário  
async def get\_current\_active\_user(current\_user: dict \= Depends(get\_current\_user)) \-\> dict:  
    \# Adicionar verificações se necessário (ex: user inativo)  
    if not current\_user.get("profile\_id"):  
         logger.warning(f"Usuário autenticado ID={current\_user.get('id')} sem 'profile\_id' no token.")  
         \# Decidir se isso é um erro ou não dependendo do caso de uso  
         \# raise HTTPException(status\_code=400, detail="ID do perfil não encontrado no token de autenticação.")  
    return current\_user

\# Dependência para exigir roles específicas  
def require\_role(required\_roles: List\[str\]):  
    async def role\_checker(current\_user: dict \= Depends(get\_current\_active\_user)):  
        user\_roles \= set(current\_user.get("roles", \[\]))  
        required \= set(required\_roles)  
        logger.debug(f"Verificando roles: Usuário tem {user\_roles}, Requerido {required}")  
        if not required.intersection(user\_roles):  
            logger.warning(f"Acesso negado para usuário {current\_user.get('id')}. Roles requeridas: {required\_roles}, Usuário tem: {user\_roles}")  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Acesso negado. Requer uma das roles: {', '.join(required\_roles)}",  
            )  
    return role\_checker

\`\`\`

\`\`\`python  
\# agentos-office/utils/http\_client.py  
\# \===================================  
\# Reutilizar exatamente o mesmo arquivo utils/http\_client.py do agentos-pessoas  
\# (Copiar o conteúdo ou usar um módulo compartilhado/lib interna)  
import httpx  
from loguru import logger  
from typing import Optional \# Adicionado para compatibilidade  
from schemas.base import Settings \# Para obter URLs base de outros serviços

settings \= Settings()

retry\_limits \= httpx.Limits(max\_keepalive\_connections=5, max\_connections=10)  
retry\_transport \= httpx.AsyncHTTPTransport(retries=3)

http\_client \= httpx.AsyncClient(  
    timeout=10.0,  
    limits=retry\_limits,  
    transport=retry\_transport,  
    event\_hooks={  
        'request': \[lambda request: logger.info(f"Chamada HTTP externa iniciada: {request.method} {request.url}")\],  
        'response': \[lambda response: logger.info(f"Chamada HTTP externa finalizada: Status={response.status\_code} URL={response.url}")\]  
    }  
)

async def make\_internal\_request(  
    method: str,  
    service\_base\_url: str,  
    endpoint: str,  
    trace\_id: Optional\[str\] \= None,  
    \*\*kwargs  
):  
    headers \= kwargs.pop("headers", {})  
    if trace\_id:  
        headers\["X-Trace-ID"\] \= trace\_id  
    \# headers\["Authorization"\] \= f"Bearer {SERVICE\_TOKEN}" \# Autenticação S2S

    url \= f"{service\_base\_url}{endpoint}"  
    try:  
        response \= await http\_client.request(method, url, headers=headers, \*\*kwargs)  
        response.raise\_for\_status()  
        return response  
    except httpx.HTTPStatusError as e:  
        logger.error(f"Erro na chamada interna {method} {url}: Status={e.response.status\_code} Response='{e.response.text}' TraceID={trace\_id}")  
        raise  
    except httpx.RequestError as e:  
        logger.error(f"Erro de conexão na chamada interna {method} {url}: {e} TraceID={trace\_id}")  
        raise  
    except Exception as e:  
         logger.exception(f"Erro inesperado na chamada interna {method} {url}: {e} TraceID={trace\_id}")  
         raise

\`\`\`

\`\`\`python  
\# agentos-office/logs/logger.py  
\# \=============================  
\# Reutilizar exatamente o mesmo arquivo logs/logger.py do agentos-pessoas  
\# (Copiar o conteúdo ou usar um módulo compartilhado/lib interna)  
import sys  
import json  
from loguru import logger  
from schemas.base import Settings \# Para obter configurações de log

settings \= Settings()

def serialize(record):  
    subset \= {  
        "timestamp": record\["time"\].isoformat(),  
        "level": record\["level"\].name,  
        "message": record\["message"\],  
        "name": record\["name"\],  
        "function": record\["function"\],  
        "line": record\["line"\],  
    }  
    if "trace\_id" in record\["extra"\]:  
        subset\["trace\_id"\] \= record\["extra"\]\["trace\_id"\]  
    for key, value in record\["extra"\].items():  
        if key \!= "trace\_id":  
             subset\[key\] \= value  
    return json.dumps(subset)

def create\_log\_sink(log\_format):  
    def sink(message):  
        serialized \= serialize(message.record)  
        print(serialized, file=sys.stderr)  
    return sink

def setup\_logging(service\_name: str \= "AgentOSModule", log\_level: str \= settings.LOG\_LEVEL):  
    logger.remove()  
    console\_format \= (  
        "\<green\>{time:YYYY-MM-DD HH:mm:ss.SSS}\</green\> | "  
        "\<level\>{level: \<8}\</level\> | "  
        "\<cyan\>{name}\</cyan\>:\<cyan\>{function}\</cyan\>:\<cyan\>{line}\</cyan\> | "  
        "\<yellow\>TraceID={extra\[trace\_id\]}\</yellow\> | "  
        "\<level\>{message}\</level\>"  
    )  
    json\_sink \= create\_log\_sink(serialize)

    \# Adiciona sink para console  
    logger.add(  
        sys.stderr,  
        level=log\_level.upper(),  
        format=console\_format,  
        colorize=True,  
        enqueue=True,  
        catch=True,  
    )  
    \# Adiciona sink para JSON  
    logger.add(  
        json\_sink,  
        level=log\_level.upper(),  
        enqueue=True,  
        catch=True,  
    )  
    logger.info(f"Logger configurado para {service\_name} com nível {log\_level}")

\`\`\`

\`\`\`text  
\# agentos-office/requirements.txt  
\# \===============================  
\# Reutilizar a base do agentos-pessoas, ajustando se necessário  
fastapi\>=0.100.0,\<0.112.0  
uvicorn\[standard\]\>=0.20.0,\<0.25.0  
pydantic\>=2.0.0,\<3.0.0  
pydantic-settings\>=2.0.0,\<3.0.0  
loguru\>=0.7.0,\<0.8.0  
httpx\[http2\]\>=0.25.0,\<0.28.0  
python-jose\[cryptography\]\>=3.3.0,\<4.0.0 \# Para JWT

\# Dependências específicas do Office (podem já estar na base)  
\# \- Nenhuma óbvia além das básicas e de comunicação/auth

\# Opcionais (considerar se usados):  
\# sqlalchemy\[asyncpg\]\>=2.0.0,\<3.0.0  
\# sqlmodel\>=0.0.8,\<0.1.0  
\# alembic\>=1.9.0,\<2.0.0  
\# redis\>=4.5.0,\<6.0.0  
\# starlette-prometheus\>=0.9.0,\<1.0.0  
\# python-dateutil \# Pode ser útil para manipulação de datas/horas complexas

\`\`\`

\---  
\#\#\# Módulo 3: \`agentos-delivery\`

Este serviço gerencia o ciclo de vida das entregas.

\`\`\`python  
\# agentos-delivery/main.py  
\# \========================  
import time  
import uuid  
from fastapi import FastAPI, Request, Depends  
from fastapi.middleware.cors import CORSMiddleware  
from starlette.middleware.base import BaseHTTPMiddleware  
from loguru import logger

from logs.logger import setup\_logging \# Reutiliza logger  
from routes import deliveries, assignments, confirmations \# Importa roteadores  
from schemas.base import Settings \# Configurações

\# Carregar configurações  
settings \= Settings()

\# Configurar logging  
setup\_logging(service\_name="agentos-delivery")

app \= FastAPI(  
    title="AgentOS \- Módulo Delivery",  
    description="Serviço para gerenciamento de entregas.",  
    version="1.0.0",  
)

\# \--- Middlewares (Reutilizar a lógica dos outros módulos) \---

\# Middleware de Logging com Trace ID  
class LoggingMiddleware(BaseHTTPMiddleware):  
    async def dispatch(self, request: Request, call\_next):  
        trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
        request.state.trace\_id \= trace\_id  
        with logger.contextualize(trace\_id=trace\_id):  
            start\_time \= time.time()  
            logger.info(f"Recebida requisição: {request.method} {request.url.path}")  
            try:  
                response \= await call\_next(request)  
                process\_time \= time.time() \- start\_time  
                response.headers\["X-Trace-ID"\] \= trace\_id  
                logger.info(  
                    f"Requisição finalizada: {request.method} {request.url.path} "  
                    f"Status={response.status\_code} Tempo={process\_time:.4f}s"  
                )  
                return response  
            except Exception as e:  
                logger.exception(f"Erro não tratado na requisição: {request.method} {request.url.path}")  
                raise e

\# Middleware de Autenticação (Simulado \- Usar implementação JWT real)  
async def auth\_middleware(request: Request, call\_next):  
    auth\_header \= request.headers.get("Authorization")  
    user\_info \= {"id": "guest", "profile\_id": None, "roles": \["guest"\]} \# Default  
    if auth\_header and auth\_header.startswith("Bearer "):  
        token \= auth\_header.split(" ")\[1\]  
        try:  
            \# payload \= verify\_token(token, settings.JWT\_SECRET)  
            \# user\_info \= {"id": payload.get("sub"), "profile\_id": payload.get("profile\_id"), "roles": payload.get("roles", \[\])}  
            \# Simulação  
            if token \== "valid-admin-token":  
                user\_info \= {"id": "admin-user-id", "profile\_id": "admin-profile-id", "roles": \["admin"\]}  
            elif token \== "valid-estafeta-token":  
                 user\_info \= {"id": "estafeta-user-id", "profile\_id": "estafeta-123", "roles": \["estafeta"\]}  
            elif token \== "valid-cliente-token":  
                 user\_info \= {"id": "cliente-user-id", "profile\_id": "cliente-xyz", "roles": \["cliente"\]}  
            elif token \== "valid-vendedor-token":  
                user\_info \= {"id": "vendedor-user-id", "profile\_id": "vendedor-abc", "roles": \["vendedor"\]}

            request.state.user \= user\_info  
            logger.info(f"Usuário autenticado: ID={user\_info\['id'\]}, Roles={user\_info\['roles'\]}")  
        except Exception as e:  
             logger.warning(f"Falha na autenticação JWT: {e}")  
             request.state.user \= user\_info \# Guest  
    else:  
        request.state.user \= user\_info \# Guest  
        logger.info("Nenhum token de autenticação fornecido.")

    response \= await call\_next(request)  
    return response

\# Adicionar Middlewares  
app.add\_middleware(LoggingMiddleware)  
app.add\_middleware(BaseHTTPMiddleware, dispatch=auth\_middleware)  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# Configurar em produção  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# Prometheus (opcional)  
\# setup\_metrics(app)

\# \--- Roteadores \---  
app.include\_router(deliveries.router, prefix="/v1/deliveries", tags=\["Deliveries"\])  
app.include\_router(assignments.router, prefix="/v1/assignments", tags=\["Assignments"\]) \# Para associar estafetas  
app.include\_router(confirmations.router, prefix="/v1/confirmations", tags=\["Confirmations"\]) \# Para confirmar entrega

\# \--- Rotas Base \---  
@app.get("/", tags=\["Health Check"\])  
async def read\_root():  
    logger.info("Health check acessado.")  
    return {"status": "ok", "service": "agentos-delivery", "version": app.version}

\# \--- Inicialização / Encerramento \---  
@app.on\_event("startup")  
async def startup\_event():  
    logger.info("Iniciando serviço agentos-delivery...")  
    \# Conectar DB, etc.  
    pass

@app.on\_event("shutdown")  
async def shutdown\_event():  
    logger.info("Encerrando serviço agentos-delivery...")  
    \# Fechar conexões, etc.  
    pass  
\`\`\`

\`\`\`python  
\# agentos-delivery/routes/deliveries.py  
\# \=====================================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.delivery import DeliveryRead, DeliveryCreate, DeliveryUpdate, DeliveryFilter  
from schemas.base import MsgDetail  
from services.delivery\_service import DeliveryService  
from utils.auth import require\_role, get\_current\_active\_user

router \= APIRouter()

def get\_delivery\_service():  
    return DeliveryService()

@router.post(  
    "/",  
    response\_model=DeliveryRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Criar uma nova entrega (normalmente via integração)",  
    \# dependencies=\[Depends(require\_role(\["admin", "sales\_integration"\]))\], \# Acesso restrito  
)  
async def create\_delivery(  
    delivery\_in: DeliveryCreate, \# Payload vem de Sales ou Admin  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    \# current\_user: dict \= Depends(get\_current\_active\_user), \# Para log de quem criou  
):  
    """  
    Cria um novo registro de entrega. Geralmente acionado por outros serviços (ex: Sales)  
    após um pedido ser confirmado e pronto para envio.  
    Requer permissão apropriada (admin ou token de serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    \# requester\_id \= current\_user.get("id", "system") \# Quem está criando  
    logger.info(f"Recebida solicitação para criar entrega para order\_id={delivery\_in.order\_id}", extra={"trace\_id": trace\_id})

    \# Validações (ex: order\_id existe? payment\_id existe?) devem ocorrer no serviço,  
    \# potencialmente chamando outros serviços.  
    new\_delivery \= await service.create\_delivery(delivery\_data=delivery\_in, trace\_id=trace\_id)  
    if not new\_delivery:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Não foi possível criar a entrega. Verifique os dados e dependências (pedido, pagamento).")  
    return new\_delivery

@router.get(  
    "/",  
    response\_model=List\[DeliveryRead\],  
    summary="Listar entregas com filtros",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta"\]))\], \# Quem pode ver entregas  
)  
async def list\_deliveries(  
    request: Request,  
    filters: DeliveryFilter \= Depends(),  
    skip: int \= 0,  
    limit: int \= 100,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Lista as entregas com filtros opcionais.  
    \- Admin/Vendedor: Podem ver todas (ou filtrar por vendedor/cliente associado).  
    \- Estafeta: Vê apenas as entregas atribuídas a ele (lógica no serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    user\_roles \= current\_user.get("roles", \[\])

    \# Ajustar filtros com base na role  
    if "estafeta" in user\_roles and "admin" not in user\_roles:  
        if filters.assigned\_to\_profile\_id and filters.assigned\_to\_profile\_id \!= profile\_id:  
             \# Estafeta tentando ver entrega de outro estafeta  
              raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você só pode ver suas próprias entregas.")  
        filters.assigned\_to\_profile\_id \= profile\_id \# Força a ver apenas as suas  
        logger.info(f"Estafeta {profile\_id} listando suas entregas.", extra={"trace\_id": trace\_id})

    deliveries \= await service.get\_deliveries(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return deliveries

@router.get(  
    "/my",  
    response\_model=List\[DeliveryRead\],  
    summary="Listar minhas entregas (Estafeta)",  
    dependencies=\[Depends(require\_role(\["estafeta"\]))\],  
)  
async def list\_my\_deliveries(  
    request: Request,  
    \# Filtros adicionais? (ex: status, data)  
    status: Optional\[str\] \= None,  
    skip: int \= 0,  
    limit: int \= 50,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """ Retorna a lista de entregas atribuídas ao estafeta logado. """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil (estafeta) não encontrado.")

    filters \= DeliveryFilter(assigned\_to\_profile\_id=profile\_id, status=status)  
    deliveries \= await service.get\_deliveries(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return deliveries

@router.get(  
    "/{delivery\_id}",  
    response\_model=DeliveryRead,  
    summary="Obter detalhes de uma entrega",  
    responses={404: {"model": MsgDetail, "description": "Entrega não encontrada"}},  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta", "cliente"\]))\], \# Clientes podem ver suas entregas?  
)  
async def get\_delivery(  
    delivery\_id: str,  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Retorna os detalhes de uma entrega específica.  
    Acesso controlado por role (lógica no serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    user\_roles \= current\_user.get("roles", \[\])

    delivery \= await service.get\_delivery\_by\_id(  
        delivery\_id=delivery\_id,  
        requester\_profile\_id=profile\_id,  
        requester\_roles=user\_roles,  
        trace\_id=trace\_id  
    )

    if delivery is None:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada.")  
    if delivery is False: \# Falha de permissão  
         raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você não tem permissão para visualizar esta entrega.")

    return delivery

@router.patch(  
    "/{delivery\_id}",  
    response\_model=DeliveryRead,  
    summary="Atualizar status ou dados de uma entrega",  
    responses={404: {"model": MsgDetail, "description": "Entrega não encontrada"}},  
    dependencies=\[Depends(require\_role(\["admin", "estafeta"\]))\], \# Quem pode atualizar status  
)  
async def update\_delivery\_status(  
    delivery\_id: str,  
    update\_data: DeliveryUpdate, \# Schema com campos atualizáveis (status, notes, etc)  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Atualiza o status ou outras informações de uma entrega.  
    \- Estafeta pode atualizar status (ex: 'EM\_ROTA', 'TENTATIVA\_FALHOU').  
    \- Admin pode atualizar outros campos.  
    A lógica de transição de status válida está no serviço.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id")  
    user\_roles \= current\_user.get("roles", \[\])

    updated\_delivery \= await service.update\_delivery(  
        delivery\_id=delivery\_id,  
        update\_data=update\_data,  
        requester\_profile\_id=profile\_id,  
        requester\_roles=user\_roles,  
        trace\_id=trace\_id  
    )

    if updated\_delivery is None:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada para atualização.")  
    if updated\_delivery is False: \# Falha de permissão ou transição de status inválida  
         \# O serviço deve logar o motivo específico  
         raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Atualização não permitida (permissão ou status inválido).")

    return updated\_delivery

\# GET /history/by\_client/{client\_profile\_id}  
\# GET /history/by\_vendor/{vendor\_profile\_id}  
\# Seriam implementados de forma similar ao list\_deliveries, ajustando o filtro.

\`\`\`

\`\`\`python  
\# agentos-delivery/routes/assignments.py  
\# \======================================  
from fastapi import APIRouter, Depends, HTTPException, status, Request

from schemas.delivery import DeliveryRead \# Retorna a entrega atualizada  
from schemas.assignment import AssignmentPayload \# Schema para o payload da associação  
from schemas.base import MsgDetail  
from services.assignment\_service import AssignmentService \# Serviço dedicado  
from utils.auth import require\_role

router \= APIRouter()

def get\_assignment\_service():  
    return AssignmentService()

@router.post(  
    "/{delivery\_id}/assign",  
    response\_model=DeliveryRead,  
    summary="Atribuir um estafeta a uma entrega",  
    responses={  
        404: {"model": MsgDetail, "description": "Entrega ou Estafeta não encontrado"},  
        400: {"model": MsgDetail, "description": "Atribuição inválida (ex: entrega já atribuída ou finalizada)"},  
     },  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\], \# Quem pode atribuir  
)  
async def assign\_delivery\_to\_courier(  
    delivery\_id: str,  
    payload: AssignmentPayload, \# Contém o profile\_id do estafeta  
    request: Request,  
    service: AssignmentService \= Depends(get\_assignment\_service),  
    \# current\_user: dict \= Depends(get\_current\_active\_user), \# Para log  
):  
    """  
    Associa um estafeta (pelo seu \`profile\_id\`) a uma entrega específica.  
    Requer role 'admin' ou 'vendedor'.  
    """  
    trace\_id \= request.state.trace\_id  
    estafeta\_profile\_id \= payload.estafeta\_profile\_id

    \# O serviço validará se o profile\_id é de um estafeta ativo, se a entrega pode ser atribuída, etc.  
    updated\_delivery \= await service.assign\_courier(  
        delivery\_id=delivery\_id,  
        estafeta\_profile\_id=estafeta\_profile\_id,  
        trace\_id=trace\_id  
    )

    if updated\_delivery is None:  
         raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega ou Estafeta não encontrado.")  
    if updated\_delivery is False: \# Falha na lógica de atribuição  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Não foi possível atribuir a entrega (verifique status atual ou se estafeta é válido).")

    return updated\_delivery

@router.post(  
    "/{delivery\_id}/unassign",  
    response\_model=DeliveryRead,  
    summary="Desatribuir um estafeta de uma entrega",  
     responses={  
        404: {"model": MsgDetail, "description": "Entrega não encontrada"},  
        400: {"model": MsgDetail, "description": "Desatribuição inválida"},  
     },  
    dependencies=\[Depends(require\_role(\["admin", "vendedor"\]))\],  
)  
async def unassign\_delivery\_from\_courier(  
    delivery\_id: str,  
    request: Request,  
    service: AssignmentService \= Depends(get\_assignment\_service),  
):  
    """ Remove a associação de um estafeta de uma entrega (se possível). """  
    trace\_id \= request.state.trace\_id

    updated\_delivery \= await service.unassign\_courier(delivery\_id=delivery\_id, trace\_id=trace\_id)

    if updated\_delivery is None:  
         raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada.")  
    if updated\_delivery is False:  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Não foi possível desatribuir (verifique o status da entrega).")

    return updated\_delivery

\`\`\`

\`\`\`python  
\# agentos-delivery/routes/confirmations.py  
\# \========================================  
from typing import Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request, UploadFile, File, Form

from schemas.delivery import DeliveryRead \# Retorna entrega confirmada  
from schemas.confirmation import ConfirmationPayload, LocationData \# Schema específico  
from schemas.base import MsgDetail  
from services.confirmation\_service import ConfirmationService \# Serviço dedicado  
from utils.auth import require\_role, get\_current\_active\_user  
\# from adapters.vox import process\_audio\_for\_confirmation \# Placeholder

router \= APIRouter()

def get\_confirmation\_service():  
    return ConfirmationService()

@router.post(  
    "/{delivery\_id}/confirm",  
    response\_model=DeliveryRead,  
    summary="Confirmar a entrega (via app, voz ou sensor)",  
    responses={  
        404: {"model": MsgDetail, "description": "Entrega não encontrada"},  
        400: {"model": MsgDetail, "description": "Confirmação inválida (status, dados)"},  
        403: {"model": MsgDetail, "description": "Permissão negada"},  
     },  
    dependencies=\[Depends(require\_role(\["admin", "estafeta"\]))\], \# Quem pode confirmar  
)  
async def confirm\_delivery(  
    delivery\_id: str,  
    request: Request,  
    \# Dados podem vir de Form para suportar áudio/imagem  
    confirmation\_type: str \= Form(..., description="Tipo de confirmação (ex: 'recipient\_signature', 'photo', 'voice', 'sensor')"),  
    recipient\_name: Optional\[str\] \= Form(None, description="Nome de quem recebeu (se aplicável)"),  
    latitude: Optional\[float\] \= Form(None),  
    longitude: Optional\[float\] \= Form(None),  
    accuracy: Optional\[float\] \= Form(None),  
    notes: Optional\[str\] \= Form(None),  
    audio\_file: Optional\[UploadFile\] \= File(None, description="Áudio de confirmação por voz"),  
    \# image\_file: Optional\[UploadFile\] \= File(None, description="Foto como prova de entrega"), \# Exemplo  
    service: ConfirmationService \= Depends(get\_confirmation\_service),  
    current\_user: dict \= Depends(get\_current\_active\_user),  
):  
    """  
    Registra a confirmação de uma entrega. Pode ser acionado pelo estafeta via app,  
    por comando de voz (VOX), ou por um sensor na entrega.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.get("profile\_id") \# Profile do estafeta (ou admin)  
    user\_roles \= current\_user.get("roles", \[\])

    location \= None  
    if latitude is not None and longitude is not None:  
        location \= LocationData(latitude=latitude, longitude=longitude, accuracy=accuracy)

    audio\_transcript \= None  
    sensor\_data \= None  
    confirmation\_method \= confirmation\_type \# Inicial

    if audio\_file:  
        confirmation\_method \= "voice"  
        logger.info(f"Recebido áudio para confirmação da entrega {delivery\_id}", extra={"trace\_id": trace\_id})  
        try:  
             \# audio\_content \= await audio\_file.read()  
             \# result \= await process\_audio\_for\_confirmation(audio\_content, delivery\_id, trace\_id)  
             \# audio\_transcript \= result.get("transcript")  
             \# recipient\_name \= recipient\_name or result.get("recipient\_name") \# Pode extrair nome da voz  
             \# Placeholder:  
             audio\_transcript \= "Simulação: Entrega confirmada por voz."  
        except Exception as e:  
             logger.error(f"Falha ao processar áudio de confirmação: {e}", extra={"trace\_id": trace\_id})  
             \# Pode falhar ou continuar sem transcrição

    \# Lógica similar para \`image\_file\` ou dados de sensor viriam aqui

    payload \= ConfirmationPayload(  
        confirmation\_type=confirmation\_method,  
        recipient\_name=recipient\_name,  
        location=location,  
        notes=notes,  
        audio\_transcript=audio\_transcript,  
        \# photo\_url=... \# Se usar imagem  
        \# sensor\_data=... \# Se usar sensor  
    )

    confirmed\_delivery \= await service.confirm\_delivery(  
        delivery\_id=delivery\_id,  
        payload=payload,  
        requester\_profile\_id=profile\_id,  
        requester\_roles=user\_roles,  
        trace\_id=trace\_id  
    )

    if confirmed\_delivery is None:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada para confirmação.")  
    if confirmed\_delivery is False:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Confirmação inválida (verifique status da entrega ou dados fornecidos).")  
    \# Se o serviço retornar um erro de permissão específico:  
    \# elif confirmed\_delivery \== "PERMISSION\_DENIED":  
    \#     raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você não tem permissão para confirmar esta entrega.")

    return confirmed\_delivery

\# Endpoint para receber confirmação via gatilho de sensor/VOX (similar ao Office)  
@router.post(  
    "/{delivery\_id}/trigger\_confirm",  
    response\_model=DeliveryRead,  
    status\_code=status.HTTP\_202\_ACCEPTED, \# Aceito para processamento  
    summary="\[Interno\] Receber gatilho de confirmação de sensor/VOX",  
    \# dependencies=\[Depends(verify\_internal\_request)\], \# Proteger  
)  
async def handle\_confirmation\_trigger(  
    delivery\_id: str,  
    request: Request,  
    trigger\_data: dict, \# Payload do gatilho (ex: {"sensor\_id": "VOX-CLIENTE-XYZ", "event": "delivery\_received", ...})  
    service: ConfirmationService \= Depends(get\_confirmation\_service),  
):  
    """ Endpoint para sistemas externos (VOX, sensor IoT) notificarem a confirmação. """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Recebido gatilho de confirmação para entrega {delivery\_id}: {trigger\_data}", extra={"trace\_id": trace\_id})

    \# Extrair dados do trigger\_data para montar ConfirmationPayload  
    \# A lógica depende do formato do gatilho  
    confirmation\_type \= trigger\_data.get("source", "sensor")  
    notes \= trigger\_data.get("details", f"Confirmado via {confirmation\_type}")  
    location \= None \# Pode vir do sensor  
    recipient\_name \= trigger\_data.get("recipient\_info") \# Se o gatilho identificar quem recebeu

    payload \= ConfirmationPayload(  
        confirmation\_type=confirmation\_type,  
        recipient\_name=recipient\_name,  
        location=None, \# Preencher se disponível  
        notes=notes,  
        \# outros campos conforme trigger\_data  
    )

    \# Chamar o serviço para processar a confirmação  
    \# O requester\_profile\_id pode ser um ID de sistema ou associado ao sensor/cliente  
    await service.confirm\_delivery(  
        delivery\_id=delivery\_id,  
        payload=payload,  
        requester\_profile\_id="system\_trigger",  
        requester\_roles=\["system"\], \# Role especial para gatilhos  
        trace\_id=trace\_id  
    )

    return {"msg": "Gatilho de confirmação recebido e sendo processado."}

\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/delivery.py  
\# \====================================  
from typing import Optional, List  
from pydantic import BaseModel, Field  
from datetime import datetime, date  
from enum import Enum

\# Status possíveis da entrega  
class DeliveryStatus(str, Enum):  
    PENDING \= "PENDENTE"             \# Aguardando atribuição/processamento  
    ASSIGNED \= "ATRIBUIDA"           \# Atribuída a um estafeta  
    IN\_TRANSIT \= "EM\_ROTA"           \# Estafeta iniciou a rota de entrega  
    DELIVERY\_ATTEMPTED \= "TENTATIVA\_ENTREGA" \# Tentativa de entrega falhou  
    DELIVERED \= "ENTREGUE"           \# Entrega confirmada com sucesso  
    CANCELLED \= "CANCELADA"          \# Entrega cancelada  
    RETURNED \= "DEVOLVIDA"           \# Mercadoria retornada ao remetente

class Address(BaseModel): \# Schema simples para endereço  
    street: str  
    number: Optional\[str\] \= None  
    complement: Optional\[str\] \= None  
    neighborhood: str  
    city: str  
    state: str  
    zip\_code: str  
    \# geo\_location: Optional\[LocationData\] \# Poderia ter lat/lon do endereço

class DeliveryBase(BaseModel):  
    order\_id: str \= Field(..., description="ID do pedido no módulo Sales.")  
    \# payment\_id: Optional\[str\] \= Field(None, description="ID do pagamento no módulo Banking/Finance.") \# Opcional aqui? Ou gerenciado por Sales?  
    customer\_profile\_id: str \= Field(..., description="ID do perfil do cliente (em Pessoas).")  
    vendor\_profile\_id: Optional\[str\] \= Field(None, description="ID do perfil do vendedor (em Pessoas).") \# Quem vendeu  
    delivery\_address: Address \= Field(..., description="Endereço de entrega.")  
    estimated\_delivery\_date: Optional\[date\] \= Field(None, description="Data estimada para entrega.")  
    status: DeliveryStatus \= Field(default=DeliveryStatus.PENDING, description="Status atual da entrega.")  
    notes: Optional\[str\] \= Field(None, description="Notas gerais sobre a entrega.")

class DeliveryCreate(BaseModel): \# Campos necessários para criar via API  
    order\_id: str  
    customer\_profile\_id: str  
    vendor\_profile\_id: Optional\[str\] \= None  
    delivery\_address: Address  
    estimated\_delivery\_date: Optional\[date\] \= None  
    \# Status inicial é PENDING por padrão

class DeliveryUpdate(BaseModel): \# Campos que podem ser atualizados via PATCH  
    status: Optional\[DeliveryStatus\] \= None  
    notes: Optional\[str\] \= None \# Permite adicionar/sobrescrever notas  
    \# Outros campos podem ser atualizáveis por roles específicas (ex: admin mudar endereço?)

class DeliveryRead(DeliveryBase):  
    id: str \= Field(..., description="ID único da entrega.")  
    assigned\_to\_profile\_id: Optional\[str\] \= Field(None, description="ID do estafeta atribuído (em Pessoas).")  
    \# History/Tracking pode ser um sub-objeto ou endpoint separado  
    tracking\_history: Optional\[List\[dict\]\] \= Field(None, description="Histórico de eventos da entrega (status, timestamp, location).") \# Exemplo  
    confirmation\_details: Optional\[dict\] \= Field(None, description="Detalhes da confirmação (quem recebeu, hora, etc.).") \# Exemplo  
    created\_at: datetime  
    updated\_at: datetime

    class Config:  
        orm\_mode \= True

class DeliveryFilter(BaseModel):  
    status: Optional\[DeliveryStatus\] \= None  
    customer\_profile\_id: Optional\[str\] \= None  
    vendor\_profile\_id: Optional\[str\] \= None  
    assigned\_to\_profile\_id: Optional\[str\] \= None \# Filtrar por estafeta  
    order\_id: Optional\[str\] \= None  
    start\_date: Optional\[date\] \= Field(None, description="Filtrar por data de criação/estimativa inicial")  
    end\_date: Optional\[date\] \= Field(None, description="Filtrar por data de criação/estimativa final")  
    city: Optional\[str\] \= None \# Filtrar por cidade de entrega  
    zip\_code: Optional\[str\] \= None \# Filtrar por CEP  
\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/assignment.py  
\# \======================================  
from pydantic import BaseModel, Field

class AssignmentPayload(BaseModel):  
    estafeta\_profile\_id: str \= Field(..., description="ID do perfil do estafeta a ser atribuído.")  
\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/confirmation.py  
\# \========================================  
from typing import Optional  
from pydantic import BaseModel, Field  
from datetime import datetime

class LocationData(BaseModel): \# Reutilizar ou definir localmente  
    latitude: float  
    longitude: float  
    accuracy: Optional\[float\] \= None

class ConfirmationPayload(BaseModel):  
    confirmation\_type: str \= Field(..., description="Método de confirmação (ex: 'recipient\_signature', 'photo', 'voice', 'sensor', 'manual').")  
    recipient\_name: Optional\[str\] \= Field(None, description="Nome da pessoa que recebeu a entrega.")  
    location: Optional\[LocationData\] \= Field(None, description="Localização no momento da confirmação.")  
    notes: Optional\[str\] \= Field(None, description="Notas adicionais sobre a confirmação.")  
    audio\_transcript: Optional\[str\] \= Field(None, description="Transcrição do áudio de confirmação (se aplicável).")  
    photo\_url: Optional\[str\] \= Field(None, description="URL da foto de confirmação (se aplicável).")  
    sensor\_data: Optional\[dict\] \= Field(None, description="Dados do sensor que confirmou (se aplicável).")  
    \# timestamp: Optional\[datetime\] \= Field(default\_factory=lambda: datetime.now(timezone.utc), description="Timestamp da confirmação.") \# O serviço pode definir isso  
\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/base.py  
\# \================================  
\# Reutilizar a estrutura dos outros módulos  
from pydantic import BaseModel, Field  
from pydantic\_settings import BaseSettings

class MsgDetail(BaseModel):  
    msg: str \= Field(..., description="Mensagem descritiva.")

class Settings(BaseSettings):  
    APP\_NAME: str \= "AgentOS Delivery"  
    LOG\_LEVEL: str \= "INFO"  
    \# JWT\_SECRET: str \= "your-very-secret-key-delivery"  
    \# DATABASE\_URL: str \= "postgresql+asyncpg://user:pass@host/db\_delivery"  
    \# PESSOAS\_SERVICE\_URL: str \= "http://agentos-pessoas:8001/v1"  
    \# SALES\_SERVICE\_URL: str \= "http://agentos-sales:8000/v1" \# Assumindo que existe  
    \# FINANCE\_SERVICE\_URL: str \= "http://agentos-finance:8000/v1" \# Ou banking

    class Config:  
        env\_file \= '.env'  
        env\_file\_encoding \= 'utf-8'  
\`\`\`

\`\`\`python  
\# agentos-delivery/services/delivery\_service.py  
\# \=============================================  
from typing import List, Optional, Union  
from loguru import logger  
import uuid  
from datetime import datetime, timezone

from schemas.delivery import DeliveryCreate, DeliveryUpdate, DeliveryRead, DeliveryFilter, DeliveryStatus  
from schemas.base import Settings  
\# from models.delivery import Delivery \# ORM  
\# from adapters.database import get\_db\_session  
\# from adapters.http\_client import make\_internal\_request \# Para validar IDs em Pessoas, Sales, Finance

\# settings \= Settings()

\# \--- Simulação de Banco de Dados \---  
fake\_delivery\_db \= {} \# { "delivery\_id": { ... delivery data ... } }

class DeliveryService:  
    def \_\_init\_\_(self):  
        \# self.db \= get\_db\_session()  
        logger.info("DeliveryService inicializado.")

    async def \_validate\_dependencies(self, delivery\_data: DeliveryCreate, trace\_id: Optional\[str\] \= None) \-\> bool:  
        """ Valida se IDs externos (pedido, cliente, vendedor) existem. """  
        logger.debug(f"Validando dependências para order\_id={delivery\_data.order\_id}", extra={"trace\_id": trace\_id})  
        \# try:  
            \# Chamada para Sales para validar order\_id  
            \# await make\_internal\_request("GET", settings.SALES\_SERVICE\_URL, f"/orders/{delivery\_data.order\_id}/minimal", trace\_id=trace\_id)

            \# Chamada para Pessoas para validar customer\_profile\_id  
            \# await make\_internal\_request("GET", settings.PESSOAS\_SERVICE\_URL, f"/integrations/profile/{delivery\_data.customer\_profile\_id}", trace\_id=trace\_id)

            \# Validar vendor\_profile\_id se fornecido  
            \# if delivery\_data.vendor\_profile\_id:  
            \#     await make\_internal\_request("GET", settings.PESSOAS\_SERVICE\_URL, f"/integrations/profile/{delivery\_data.vendor\_profile\_id}", trace\_id=trace\_id)

            \# Validar pagamento se necessário (chamada para Finance/Banking)

            \# Simulação: Assume que tudo é válido  
            logger.info("Validação de dependências (simulada) OK.", extra={"trace\_id": trace\_id})  
            return True  
        \# except Exception as e:  
        \#     logger.error(f"Falha na validação de dependências para order\_id={delivery\_data.order\_id}: {e}", extra={"trace\_id": trace\_id})  
        \#     return False

    async def create\_delivery(self, delivery\_data: DeliveryCreate, trace\_id: Optional\[str\] \= None) \-\> Optional\[DeliveryRead\]:  
        """ Cria um novo registro de entrega. """  
        logger.info(f"Tentando criar entrega para order\_id={delivery\_data.order\_id}", extra={"trace\_id": trace\_id})

        \# 1\. Validar IDs externos (pedido, cliente, vendedor)  
        if not await self.\_validate\_dependencies(delivery\_data, trace\_id):  
            return None \# Falha na validação

        \# 2\. Verificar se já existe entrega para este pedido (evitar duplicatas)  
        for delivery in fake\_delivery\_db.values():  
            if delivery\["order\_id"\] \== delivery\_data.order\_id:  
                 logger.warning(f"Entrega para order\_id={delivery\_data.order\_id} já existe.", extra={"trace\_id": trace\_id})  
                 return None \# Ou retornar a existente?

        \# 3\. Criar o registro  
        delivery\_id \= str(uuid.uuid4())  
        now \= datetime.now(timezone.utc)

        new\_delivery \= {  
            "id": delivery\_id,  
            "order\_id": delivery\_data.order\_id,  
            "customer\_profile\_id": delivery\_data.customer\_profile\_id,  
            "vendor\_profile\_id": delivery\_data.vendor\_profile\_id,  
            "delivery\_address": delivery\_data.delivery\_address.model\_dump(), \# Armazena como dict  
            "estimated\_delivery\_date": delivery\_data.estimated\_delivery\_date.isoformat() if delivery\_data.estimated\_delivery\_date else None,  
            "status": DeliveryStatus.PENDING, \# Status inicial  
            "notes": None,  
            "assigned\_to\_profile\_id": None,  
            "tracking\_history": \[{"status": DeliveryStatus.PENDING, "timestamp": now.isoformat(), "notes": "Entrega criada."}\], \# Inicia histórico  
            "confirmation\_details": None,  
            "created\_at": now,  
            "updated\_at": now,  
        }

        fake\_delivery\_db\[delivery\_id\] \= new\_delivery  
        logger.success(f"Entrega criada com sucesso: id={delivery\_id}, order\_id={delivery\_data.order\_id}", extra={"trace\_id": trace\_id})

        \# Re-parsear para retornar o objeto Pydantic  
        read\_data \= new\_delivery.copy()  
        read\_data\["created\_at"\] \= now  
        read\_data\["updated\_at"\] \= now  
        read\_data\["estimated\_delivery\_date"\] \= delivery\_data.estimated\_delivery\_date  
        read\_data\["delivery\_address"\] \= delivery\_data.delivery\_address \# Mantém o objeto Pydantic  
        \# Histórico e confirmação precisam ser parseados se retornados  
        read\_data\["tracking\_history"\] \= \[{"status": DeliveryStatus.PENDING, "timestamp": now, "notes": "Entrega criada."}\]

        return DeliveryRead(\*\*read\_data)

    async def get\_deliveries(self, filters: DeliveryFilter, skip: int, limit: int, trace\_id: Optional\[str\] \= None) \-\> List\[DeliveryRead\]:  
        """ Lista entregas com filtros (simulação). """  
        logger.info(f"Listando entregas com filtros: {filters.model\_dump(exclude\_none=True)}", extra={"trace\_id": trace\_id})  
        results \= \[\]  
        for delivery\_id, delivery\_data\_raw in fake\_delivery\_db.items():  
             \# Simulação precisa re-parsear para comparar  
            delivery\_data \= delivery\_data\_raw.copy()  
            delivery\_data\["estimated\_delivery\_date"\] \= date.fromisoformat(delivery\_data\["estimated\_delivery\_date"\]) if delivery\_data.get("estimated\_delivery\_date") else None  
            \# delivery\_address é dict, comparar campos individuais  
            \# created\_at/updated\_at são objetos datetime

            match \= True  
            if filters.status and delivery\_data\["status"\] \!= filters.status: match \= False  
            if filters.customer\_profile\_id and delivery\_data\["customer\_profile\_id"\] \!= filters.customer\_profile\_id: match \= False  
            if filters.vendor\_profile\_id and delivery\_data.get("vendor\_profile\_id") \!= filters.vendor\_profile\_id: match \= False  
            if filters.assigned\_to\_profile\_id and delivery\_data.get("assigned\_to\_profile\_id") \!= filters.assigned\_to\_profile\_id: match \= False  
            if filters.order\_id and delivery\_data\["order\_id"\] \!= filters.order\_id: match \= False  
            \# Filtros de data (comparar com created\_at ou estimated\_delivery\_date?)  
            compare\_date \= delivery\_data\["created\_at"\].date() \# Usar created\_at para filtro de data por padrão  
            if filters.start\_date and compare\_date \< filters.start\_date: match \= False  
            if filters.end\_date and compare\_date \> filters.end\_date: match \= False  
            \# Filtros de endereço  
            address \= delivery\_data.get("delivery\_address", {})  
            if filters.city and address.get("city") \!= filters.city: match \= False  
            if filters.zip\_code and address.get("zip\_code") \!= filters.zip\_code: match \= False

            if match:  
                 \# Re-parsear para criar o objeto Read corretamente  
                 read\_data \= delivery\_data\_raw.copy()  
                 read\_data\["created\_at"\] \= delivery\_data\_raw\["created\_at"\] \# Já é datetime  
                 read\_data\["updated\_at"\] \= delivery\_data\_raw\["updated\_at"\] \# Já é datetime  
                 read\_data\["estimated\_delivery\_date"\] \= date.fromisoformat(read\_data\["estimated\_delivery\_date"\]) if read\_data.get("estimated\_delivery\_date") else None  
                 read\_data\["delivery\_address"\] \= Address(\*\*read\_data\["delivery\_address"\]) \# Parse dict para Address  
                 \# Parse tracking\_history e confirmation\_details se existirem e forem complexos  
                 if read\_data.get("tracking\_history"):  
                      read\_data\["tracking\_history"\] \= \[{\*\*item, "timestamp": datetime.fromisoformat(item\["timestamp"\])} for item in read\_data\["tracking\_history"\]\]  
                 \# confirmation\_details é deixado como dict na simulação

                 results.append(DeliveryRead(\*\*read\_data))

        \# Ordenar (ex: por data de criação descendente)  
        results.sort(key=lambda d: d.created\_at, reverse=True)

        return results\[skip : skip \+ limit\]

    async def get\_delivery\_by\_id(  
        self, delivery\_id: str, requester\_profile\_id: Optional\[str\], requester\_roles: List\[str\], trace\_id: Optional\[str\] \= None  
    ) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Busca uma entrega pelo ID com verificação de permissão. """  
        logger.info(f"Buscando entrega id={delivery\_id}", extra={"trace\_id": trace\_id})  
        delivery\_data\_raw \= fake\_delivery\_db.get(delivery\_id)  
        if not delivery\_data\_raw:  
            logger.warning(f"Entrega id={delivery\_id} não encontrada.", extra={"trace\_id": trace\_id})  
            return None \# Não encontrada

        delivery\_data \= delivery\_data\_raw.copy() \# Evitar modificar o "DB"

        \# Verificação de permissão  
        is\_admin \= "admin" in requester\_roles  
        is\_vendedor \= "vendedor" in requester\_roles  
        is\_estafeta \= "estafeta" in requester\_roles  
        is\_cliente \= "cliente" in requester\_roles

        is\_owner\_cliente \= is\_cliente and delivery\_data\["customer\_profile\_id"\] \== requester\_profile\_id  
        is\_owner\_vendedor \= is\_vendedor and delivery\_data.get("vendor\_profile\_id") \== requester\_profile\_id  
        is\_assigned\_estafeta \= is\_estafeta and delivery\_data.get("assigned\_to\_profile\_id") \== requester\_profile\_id

        \# Regra: Admin vê tudo. Vendedor vê as suas vendas. Estafeta vê as suas atribuições. Cliente vê as suas compras.  
        allowed \= is\_admin or is\_owner\_vendedor or is\_assigned\_estafeta or is\_owner\_cliente  
        \# Vendedor pode ver todas? Regra de negócio a definir. Aqui, só as dele.

        if not allowed:  
            logger.warning(f"Permissão negada para profile\_id={requester\_profile\_id} visualizar entrega id={delivery\_id}.", extra={"trace\_id": trace\_id})  
            return False \# Permissão negada

        \# Re-parsear para retornar o objeto Read corretamente  
        read\_data \= delivery\_data\_raw.copy()  
        read\_data\["created\_at"\] \= delivery\_data\_raw\["created\_at"\]  
        read\_data\["updated\_at"\] \= delivery\_data\_raw\["updated\_at"\]  
        read\_data\["estimated\_delivery\_date"\] \= date.fromisoformat(read\_data\["estimated\_delivery\_date"\]) if read\_data.get("estimated\_delivery\_date") else None  
        read\_data\["delivery\_address"\] \= Address(\*\*read\_data\["delivery\_address"\])  
        if read\_data.get("tracking\_history"):  
            read\_data\["tracking\_history"\] \= \[{\*\*item, "timestamp": datetime.fromisoformat(item\["timestamp"\])} for item in read\_data\["tracking\_history"\]\]

        return DeliveryRead(\*\*read\_data)

    async def update\_delivery(  
        self, delivery\_id: str, update\_data: DeliveryUpdate,  
        requester\_profile\_id: Optional\[str\], requester\_roles: List\[str\], trace\_id: Optional\[str\] \= None  
    ) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Atualiza dados da entrega (principalmente status). """  
        logger.info(f"Tentando atualizar entrega id={delivery\_id} com dados: {update\_data.model\_dump(exclude\_unset=True)}", extra={"trace\_id": trace\_id})  
        delivery\_data\_raw \= fake\_delivery\_db.get(delivery\_id)  
        if not delivery\_data\_raw:  
            logger.warning(f"Entrega id={delivery\_id} não encontrada para atualização.", extra={"trace\_id": trace\_id})  
            return None \# Não encontrada

        delivery\_data \= delivery\_data\_raw.copy() \# Trabalhar com cópia  
        current\_status \= delivery\_data\["status"\]  
        update\_payload \= update\_data.model\_dump(exclude\_unset=True)

        \# \--- Lógica de Permissão e Transição de Status \---  
        is\_admin \= "admin" in requester\_roles  
        is\_estafeta \= "estafeta" in requester\_roles  
        is\_assigned\_estafeta \= is\_estafeta and delivery\_data.get("assigned\_to\_profile\_id") \== requester\_profile\_id

        can\_update \= False  
        allowed\_updates \= {}

        \# Permissões básicas: Admin pode mudar quase tudo, Estafeta pode mudar status específicos  
        if is\_admin:  
            can\_update \= True  
            allowed\_updates \= update\_payload \# Admin pode tentar mudar qualquer campo no payload  
        elif is\_assigned\_estafeta:  
             \# Estafeta só pode mudar status e notas (e só para status específicos)  
             allowed\_statuses\_for\_estafeta \= \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.DELIVERY\_ATTEMPTED\] \# Não pode confirmar aqui  
             if "status" in update\_payload and update\_payload\["status"\] in allowed\_statuses\_for\_estafeta:  
                 can\_update \= True  
                 allowed\_updates\["status"\] \= update\_payload\["status"\]  
             if "notes" in update\_payload: \# Estafeta pode adicionar notas  
                  can\_update \= True \# Mesmo sem mudar status, pode adicionar nota  
                  allowed\_updates\["notes"\] \= update\_payload\["notes"\]  
        \# Outras roles (vendedor, cliente) não podem atualizar por este método padrão

        if not can\_update:  
             logger.warning(f"Permissão negada ou atualização inválida para profile\_id={requester\_profile\_id} na entrega id={delivery\_id}.", extra={"trace\_id": trace\_id})  
             return False \# Permissão negada ou campo inválido para a role

        \# Validação de Transição de Status (exemplo simples)  
        new\_status \= allowed\_updates.get("status")  
        if new\_status:  
             valid\_transition \= self.\_is\_valid\_status\_transition(current\_status, new\_status, is\_admin)  
             if not valid\_transition:  
                 logger.warning(f"Transição de status inválida de {current\_status} para {new\_status} na entrega id={delivery\_id}.", extra={"trace\_id": trace\_id})  
                 return False \# Transição inválida

        \# \--- Aplicar Atualizações \---  
        now \= datetime.now(timezone.utc)  
        updated \= False  
        if "status" in allowed\_updates and delivery\_data\["status"\] \!= allowed\_updates\["status"\]:  
            delivery\_data\["status"\] \= allowed\_updates\["status"\]  
            \# Adicionar ao histórico  
            if delivery\_data.get("tracking\_history"):  
                 delivery\_data\["tracking\_history"\].append({  
                     "status": allowed\_updates\["status"\],  
                     "timestamp": now.isoformat(),  
                     "notes": f"Status atualizado por {requester\_profile\_id or 'sistema'}.",  
                     \# "location": ... \# Poderia adicionar localização da atualização  
                 })  
            updated \= True

        if "notes" in allowed\_updates:  
             \# Anexar nota ou sobrescrever? Anexar é geralmente melhor.  
             current\_notes \= delivery\_data.get("notes", "") or ""  
             new\_note \= allowed\_updates\["notes"\]  
             timestamp\_note \= now.strftime('%Y-%m-%d %H:%M')  
             delivery\_data\["notes"\] \= f"{current\_notes}\\n\[{timestamp\_note} \- {requester\_profile\_id or 'sistema'}\]: {new\_note}".strip()  
             \# Também adicionar ao histórico?  
             if delivery\_data.get("tracking\_history"):  
                   delivery\_data\["tracking\_history"\]\[-1\]\["notes"\] \+= f" | Nota: {new\_note}" \# Adiciona à última entrada  
             updated \= True

        \# Atualizar outros campos permitidos (ex: admin pode mudar endereço?)

        if not updated:  
             logger.info(f"Nenhuma alteração detectada para entrega id={delivery\_id}. Retornando estado atual.", extra={"trace\_id": trace\_id})  
        else:  
             delivery\_data\["updated\_at"\] \= now  
             fake\_delivery\_db\[delivery\_id\] \= delivery\_data \# Salvar de volta no "DB"  
             logger.success(f"Entrega id={delivery\_id} atualizada com sucesso.", extra={"trace\_id": trace\_id})

        \# Re-parsear para retornar o objeto Read  
        read\_data \= delivery\_data.copy()  
        read\_data\["created\_at"\] \= delivery\_data\_raw\["created\_at"\] \# Usar original  
        read\_data\["updated\_at"\] \= delivery\_data\["updated\_at"\]  
        read\_data\["estimated\_delivery\_date"\] \= date.fromisoformat(delivery\_data\["estimated\_delivery\_date"\]) if delivery\_data.get("estimated\_delivery\_date") else None  
        read\_data\["delivery\_address"\] \= Address(\*\*delivery\_data\["delivery\_address"\])  
        if read\_data.get("tracking\_history"):  
             read\_data\["tracking\_history"\] \= \[{\*\*item, "timestamp": datetime.fromisoformat(item\["timestamp"\])} for item in read\_data\["tracking\_history"\]\]

        return DeliveryRead(\*\*read\_data)

    def \_is\_valid\_status\_transition(self, current\_status: DeliveryStatus, new\_status: DeliveryStatus, is\_admin: bool) \-\> bool:  
        """ Define as regras de transição de status válidas. """  
        \# Estados Finais (não podem mudar, exceto por admin talvez)  
        final\_states \= \[DeliveryStatus.DELIVERED, DeliveryStatus.CANCELLED, DeliveryStatus.RETURNED\]  
        if current\_status in final\_states and not is\_admin:  
             return False \# Só admin pode reverter estado final

        \# Exemplo de regras:  
        transitions \= {  
            DeliveryStatus.PENDING: \[DeliveryStatus.ASSIGNED, DeliveryStatus.CANCELLED\],  
            DeliveryStatus.ASSIGNED: \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.PENDING, DeliveryStatus.CANCELLED\], \# Pode desatribuir/cancelar  
            DeliveryStatus.IN\_TRANSIT: \[DeliveryStatus.DELIVERY\_ATTEMPTED, DeliveryStatus.DELIVERED, DeliveryStatus.RETURNED, DeliveryStatus.CANCELLED\], \# DELIVERED via confirmação  
            DeliveryStatus.DELIVERY\_ATTEMPTED: \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.RETURNED, DeliveryStatus.CANCELLED, DeliveryStatus.DELIVERED\], \# Pode tentar de novo ou confirmar  
        }  
        \# Admin pode ter mais flexibilidade  
        if is\_admin:  
            return True \# Admin pode forçar qualquer transição (cuidado\!)

        return new\_status in transitions.get(current\_status, \[\])

\`\`\`

\`\`\`python  
\# agentos-delivery/services/assignment\_service.py  
\# \===============================================  
from typing import Optional, Union  
from loguru import logger  
from datetime import datetime, timezone

from schemas.delivery import DeliveryRead, DeliveryStatus  
from schemas.base import Settings  
\# Importar DeliveryService para interagir com o "DB" e buscar/atualizar entregas  
from .delivery\_service import DeliveryService, fake\_delivery\_db  
\# from adapters.http\_client import make\_internal\_request \# Para validar estafeta em Pessoas

\# settings \= Settings()

class AssignmentService:  
    def \_\_init\_\_(self):  
        self.delivery\_service \= DeliveryService() \# Para reutilizar get\_delivery\_by\_id e parsing  
        logger.info("AssignmentService inicializado.")

    async def \_validate\_estafeta(self, estafeta\_profile\_id: str, trace\_id: Optional\[str\] \= None) \-\> bool:  
        """ Valida se o profile\_id pertence a um estafeta ativo. """  
        logger.debug(f"Validando estafeta profile\_id={estafeta\_profile\_id}", extra={"trace\_id": trace\_id})  
        \# try:  
            \# response \= await make\_internal\_request("GET", settings.PESSOAS\_SERVICE\_URL, f"/integrations/profile/{estafeta\_profile\_id}", trace\_id=trace\_id)  
            \# profile\_data \= response.json()  
            \# Simulação:  
            profile\_data \= {"roles": \["estafeta"\], "is\_active": True} if "estafeta" in estafeta\_profile\_id else {"roles": \["cliente"\], "is\_active": True}

            \# if profile\_data.get("is\_active") and "estafeta" in profile\_data.get("roles", \[\]):  
            \#     logger.info(f"Estafeta {estafeta\_profile\_id} validado com sucesso.", extra={"trace\_id": trace\_id})  
            \#     return True  
            \# else:  
            \#     logger.warning(f"Falha na validação: Profile {estafeta\_profile\_id} não é um estafeta ativo.", extra={"trace\_id": trace\_id})  
            \#     return False  
            return "estafeta" in profile\_data.get("roles", \[\]) and profile\_data.get("is\_active", False)

        \# except Exception as e:  
        \#     logger.error(f"Erro ao validar estafeta {estafeta\_profile\_id}: {e}", extra={"trace\_id": trace\_id})  
        \#     return False

    async def assign\_courier(self, delivery\_id: str, estafeta\_profile\_id: str, trace\_id: Optional\[str\] \= None) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Atribui um estafeta a uma entrega. """  
        logger.info(f"Tentando atribuir estafeta {estafeta\_profile\_id} à entrega {delivery\_id}", extra={"trace\_id": trace\_id})

        delivery\_data\_raw \= fake\_delivery\_db.get(delivery\_id)  
        if not delivery\_data\_raw:  
            logger.warning(f"Entrega {delivery\_id} não encontrada para atribuição.", extra={"trace\_id": trace\_id})  
            return None \# Entrega não encontrada

        delivery\_data \= delivery\_data\_raw.copy()  
        current\_status \= delivery\_data\["status"\]

        \# 1\. Validar se a entrega pode ser atribuída  
        allowed\_statuses \= \[DeliveryStatus.PENDING\] \# Só pode atribuir se estiver pendente  
        if current\_status not in allowed\_statuses:  
            logger.warning(f"Não é possível atribuir entrega {delivery\_id}. Status atual: {current\_status}", extra={"trace\_id": trace\_id})  
            return False \# Estado inválido

        \# 2\. Validar o estafeta  
        if not await self.\_validate\_estafeta(estafeta\_profile\_id, trace\_id):  
            logger.warning(f"Estafeta {estafeta\_profile\_id} inválido para atribuição.", extra={"trace\_id": trace\_id})  
            return False \# Estafeta inválido

        \# 3\. Realizar a atribuição e atualizar status  
        now \= datetime.now(timezone.utc)  
        delivery\_data\["assigned\_to\_profile\_id"\] \= estafeta\_profile\_id  
        delivery\_data\["status"\] \= DeliveryStatus.ASSIGNED  
        delivery\_data\["updated\_at"\] \= now

        \# Adicionar ao histórico  
        if delivery\_data.get("tracking\_history"):  
            delivery\_data\["tracking\_history"\].append({  
                "status": DeliveryStatus.ASSIGNED,  
                "timestamp": now.isoformat(),  
                "notes": f"Atribuído ao estafeta {estafeta\_profile\_id}.",  
            })

        fake\_delivery\_db\[delivery\_id\] \= delivery\_data \# Salvar

        logger.success(f"Estafeta {estafeta\_profile\_id} atribuído com sucesso à entrega {delivery\_id}", extra={"trace\_id": trace\_id})

        \# Retornar o objeto DeliveryRead atualizado (reutilizando parsing do DeliveryService)  
        read\_obj \= await self.delivery\_service.get\_delivery\_by\_id(delivery\_id, requester\_profile\_id="system", requester\_roles=\["admin"\], trace\_id=trace\_id)  
        return read\_obj

    async def unassign\_courier(self, delivery\_id: str, trace\_id: Optional\[str\] \= None) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Desatribui um estafeta de uma entrega. """  
        logger.info(f"Tentando desatribuir estafeta da entrega {delivery\_id}", extra={"trace\_id": trace\_id})

        delivery\_data\_raw \= fake\_delivery\_db.get(delivery\_id)  
        if not delivery\_data\_raw:  
            logger.warning(f"Entrega {delivery\_id} não encontrada para desatribuição.", extra={"trace\_id": trace\_id})  
            return None \# Não encontrada

        delivery\_data \= delivery\_data\_raw.copy()  
        current\_status \= delivery\_data\["status"\]  
        assigned\_courier \= delivery\_data.get("assigned\_to\_profile\_id")

        if not assigned\_courier:  
             logger.warning(f"Entrega {delivery\_id} não possui estafeta atribuído.", extra={"trace\_id": trace\_id})  
             return False \# Nada a fazer

        \# Validar se pode desatribuir (ex: não pode se já estiver em rota?)  
        allowed\_statuses \= \[DeliveryStatus.ASSIGNED\] \# Só pode desatribuir se estava só 'ASSIGNED'  
        if current\_status not in allowed\_statuses:  
             logger.warning(f"Não é possível desatribuir entrega {delivery\_id}. Status atual: {current\_status}", extra={"trace\_id": trace\_id})  
             return False \# Estado inválido

        \# Remover atribuição e reverter status para PENDENTE  
        now \= datetime.now(timezone.utc)  
        delivery\_data\["assigned\_to\_profile\_id"\] \= None  
        delivery\_data\["status"\] \= DeliveryStatus.PENDING  
        delivery\_data\["updated\_at"\] \= now

        \# Adicionar ao histórico  
        if delivery\_data.get("tracking\_history"):  
            delivery\_data\["tracking\_history"\].append({  
                "status": DeliveryStatus.PENDING,  
                "timestamp": now.isoformat(),  
                "notes": f"Estafeta {assigned\_courier} desatribuído.",  
            })

        fake\_delivery\_db\[delivery\_id\] \= delivery\_data \# Salvar

        logger.success(f"Estafeta desatribuído com sucesso da entrega {delivery\_id}", extra={"trace\_id": trace\_id})

        \# Retornar objeto atualizado  
        read\_obj \= await self.delivery\_service.get\_delivery\_by\_id(delivery\_id, requester\_profile\_id="system", requester\_roles=\["admin"\], trace\_id=trace\_id)  
        return read\_obj

\`\`\`

\`\`\`python  
\# agentos-delivery/services/confirmation\_service.py  
\# \=================================================  
from typing import Optional, Union, List, Any  
from loguru import logger  
from datetime import datetime, timezone

from schemas.delivery import DeliveryRead, DeliveryStatus  
from schemas.confirmation import ConfirmationPayload  
\# Importar DeliveryService para interagir com o "DB"  
from .delivery\_service import DeliveryService, fake\_delivery\_db

class ConfirmationService:  
    def \_\_init\_\_(self):  
        self.delivery\_service \= DeliveryService()  
        logger.info("ConfirmationService inicializado.")

    async def confirm\_delivery(  
        self, delivery\_id: str, payload: ConfirmationPayload,  
        requester\_profile\_id: Optional\[str\], requester\_roles: List\[str\], trace\_id: Optional\[str\] \= None  
    ) \-\> Union\[DeliveryRead, None, bool, str\]: \# Pode retornar string para erro específico  
        """ Processa a confirmação de uma entrega. """  
        logger.info(f"Tentando confirmar entrega id={delivery\_id} por profile={requester\_profile\_id}. Tipo: {payload.confirmation\_type}", extra={"trace\_id": trace\_id})

        delivery\_data\_raw \= fake\_delivery\_db.get(delivery\_id)  
        if not delivery\_data\_raw:  
            logger.warning(f"Entrega {delivery\_id} não encontrada para confirmação.", extra={"trace\_id": trace\_id})  
            return None \# Não encontrada

        delivery\_data \= delivery\_data\_raw.copy()  
        current\_status \= delivery\_data\["status"\]  
        assigned\_courier \= delivery\_data.get("assigned\_to\_profile\_id")

        \# 1\. Validar permissão  
        is\_admin \= "admin" in requester\_roles  
        is\_assigned\_estafeta \= requester\_profile\_id and assigned\_courier \== requester\_profile\_id  
        is\_system\_trigger \= requester\_profile\_id \== "system\_trigger" \# Confirmação via sensor/VOX

        if not is\_admin and not is\_assigned\_estafeta and not is\_system\_trigger:  
            logger.warning(f"Permissão negada para profile\_id={requester\_profile\_id} confirmar entrega id={delivery\_id}.", extra={"trace\_id": trace\_id})  
            \# return "PERMISSION\_DENIED" \# Retorna string específica para erro 403 na rota  
            return False

        \# 2\. Validar status atual da entrega  
        \# Pode confirmar se está EM\_ROTA ou após TENTATIVA\_FALHOU  
        allowed\_statuses \= \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.DELIVERY\_ATTEMPTED\]  
        if current\_status not in allowed\_statuses:  
            logger.warning(f"Não é possível confirmar entrega {delivery\_id}. Status atual: {current\_status}", extra={"trace\_id": trace\_id})  
            return False \# Estado inválido

        \# 3\. Processar payload e atualizar entrega  
        now \= datetime.now(timezone.utc)  
        delivery\_data\["status"\] \= DeliveryStatus.DELIVERED  
        delivery\_data\["updated\_at"\] \= now

        \# Armazenar detalhes da confirmação  
        confirmation\_details \= payload.model\_dump()  
        confirmation\_details\["confirmed\_at"\] \= now.isoformat()  
        confirmation\_details\["confirmed\_by\_profile\_id"\] \= requester\_profile\_id  
        delivery\_data\["confirmation\_details"\] \= confirmation\_details

        \# Adicionar ao histórico  
        history\_notes \= f"Entrega confirmada via {payload.confirmation\_type}."  
        if payload.recipient\_name: history\_notes \+= f" Recebido por: {payload.recipient\_name}."  
        if payload.notes: history\_notes \+= f" Notas: {payload.notes}."

        if delivery\_data.get("tracking\_history"):  
            delivery\_data\["tracking\_history"\].append({  
                "status": DeliveryStatus.DELIVERED,  
                "timestamp": now.isoformat(),  
                "notes": history\_notes,  
                "location": payload.location.model\_dump() if payload.location else None,  
            })

        fake\_delivery\_db\[delivery\_id\] \= delivery\_data \# Salvar

        logger.success(f"Entrega id={delivery\_id} confirmada com sucesso.", extra={"trace\_id": trace\_id})

        \# \--- Ações Pós-Confirmação (Opcional) \---  
        \# Notificar outros sistemas (ex: Sales, Finance, Cliente)  
        \# await self.\_notify\_confirmation(delivery\_id, confirmation\_details, trace\_id)

        \# Retornar objeto atualizado  
        read\_obj \= await self.delivery\_service.get\_delivery\_by\_id(delivery\_id, requester\_profile\_id="system", requester\_roles=\["admin"\], trace\_id=trace\_id)  
        return read\_obj

    async def \_notify\_confirmation(self, delivery\_id: str, details: dict, trace\_id: Optional\[str\] \= None):  
         """ Placeholder para notificar outros serviços sobre a confirmação. """  
         logger.info(f"Notificando sistemas sobre confirmação da entrega {delivery\_id}", extra={"trace\_id": trace\_id})  
         \# Ex: Chamar endpoint em Sales para atualizar status do pedido  
         \# Ex: Enviar notificação para o cliente  
         pass

\`\`\`

\`\`\`python  
\# agentos-delivery/utils/auth.py  
\# \==============================  
\# Reutilizar exatamente o mesmo arquivo utils/auth.py dos outros módulos  
\# (Copiar o conteúdo ou usar um módulo compartilhado/lib interna)  
from typing import List, Optional  
from fastapi import Depends, HTTPException, status, Request  
from fastapi.security import OAuth2PasswordBearer, SecurityScopes  
from jose import JWTError, jwt  
from pydantic import BaseModel  
from loguru import logger

JWT\_SECRET \= "your-very-secret-key-delivery" \# Ajustar segredo  
ALGORITHM \= "HS256"

class TokenData(BaseModel):  
    username: Optional\[str\] \= None  
    profile\_id: Optional\[str\] \= None  
    roles: List\[str\] \= \[\]

def verify\_token(token: str, secret\_key: str) \-\> Optional\[dict\]:  
    try:  
        payload \= jwt.decode(token, secret\_key, algorithms=\[ALGORITHM\])  
        return payload  
    except JWTError as e:  
        logger.warning(f"Erro na validação do JWT: {e}")  
        raise HTTPException(  
            status\_code=status.HTTP\_401\_UNAUTHORIZED,  
            detail="Token inválido ou expirado",  
            headers={"WWW-Authenticate": "Bearer"},  
        )

async def get\_current\_user(request: Request) \-\> Optional\[dict\]:  
    user \= getattr(request.state, "user", None)  
    if not user or user\["id"\] \== "guest":  
        raise HTTPException(  
            status\_code=status.HTTP\_401\_UNAUTHORIZED,  
            detail="Não autenticado",  
            headers={"WWW-Authenticate": "Bearer"},  
        )  
    return user

async def get\_current\_active\_user(current\_user: dict \= Depends(get\_current\_user)) \-\> dict:  
    return current\_user

def require\_role(required\_roles: List\[str\]):  
    async def role\_checker(current\_user: dict \= Depends(get\_current\_active\_user)):  
        user\_roles \= set(current\_user.get("roles", \[\]))  
        required \= set(required\_roles)  
        logger.debug(f"Verificando roles: Usuário tem {user\_roles}, Requerido {required}")  
        \# Adicionar role 'system' para permitir triggers internos autenticados  
        if "system" in user\_roles and "system" in required\_roles:  
            return \# Permite acesso de sistema se requerido  
        if not required.intersection(user\_roles):  
            logger.warning(f"Acesso negado para usuário {current\_user.get('id')}. Roles requeridas: {required\_roles}, Usuário tem: {user\_roles}")  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Acesso negado. Requer uma das roles: {', '.join(required\_roles)}",  
            )  
    return role\_checker  
\`\`\`

\`\`\`python  
\# agentos-delivery/utils/http\_client.py  
\# \=====================================  
\# Reutilizar exatamente o mesmo arquivo utils/http\_client.py dos outros módulos  
\# (Copiar o conteúdo ou usar um módulo compartilhado/lib interna)  
import httpx  
from loguru import logger  
from typing import Optional  
from schemas.base import Settings

settings \= Settings()

retry\_limits \= httpx.Limits(max\_keepalive\_connections=5, max\_connections=10)  
retry\_transport \= httpx.AsyncHTTPTransport(retries=3)

http\_client \= httpx.AsyncClient(  
    timeout=10.0,  
    limits=retry\_limits,  
    transport=retry\_transport,  
    event\_hooks={  
        'request': \[lambda request: logger.info(f"Chamada HTTP externa iniciada: {request.method} {request.url}")\],  
        'response': \[lambda response: logger.info(f"Chamada HTTP externa finalizada: Status={response.status\_code} URL={response.url}")\]  
    }  
)

async def make\_internal\_request(  
    method: str,  
    service\_base\_url: str,  
    endpoint: str,  
    trace\_id: Optional\[str\] \= None,  
    \*\*kwargs  
):  
    headers \= kwargs.pop("headers", {})  
    if trace\_id:  
        headers\["X-Trace-ID"\] \= trace\_id  
    \# headers\["Authorization"\] \= f"Bearer {SERVICE\_TOKEN}"

    url \= f"{service\_base\_url}{endpoint}"  
    try:  
        response \= await http\_client.request(method, url, headers=headers, \*\*kwargs)  
        response.raise\_for\_status()  
        return response  
    except httpx.HTTPStatusError as e:  
        logger.error(f"Erro na chamada interna {method} {url}: Status={e.response.status\_code} Response='{e.response.text}' TraceID={trace\_id}")  
        raise  
    except httpx.RequestError as e:  
        logger.error(f"Erro de conexão na chamada interna {method} {url}: {e} TraceID={trace\_id}")  
        raise  
    except Exception as e:  
         logger.exception(f"Erro inesperado na chamada interna {method} {url}: {e} TraceID={trace\_id}")  
         raise  
\`\`\`

\`\`\`python  
\# agentos-delivery/logs/logger.py  
\# \===============================  
\# Reutilizar exatamente o mesmo arquivo logs/logger.py dos outros módulos  
\# (Copiar o conteúdo ou usar um módulo compartilhado/lib interna)  
import sys  
import json  
from loguru import logger  
from schemas.base import Settings

settings \= Settings()

def serialize(record):  
    subset \= {  
        "timestamp": record\["time"\].isoformat(),  
        "level": record\["level"\].name,  
        "message": record\["message"\],  
        "name": record\["name"\],  
        "function": record\["function"\],  
        "line": record\["line"\],  
    }  
    if "trace\_id" in record\["extra"\]:  
        subset\["trace\_id"\] \= record\["extra"\]\["trace\_id"\]  
    for key, value in record\["extra"\].items():  
        if key \!= "trace\_id":  
             subset\[key\] \= value  
    return json.dumps(subset)

def create\_log\_sink(log\_format):  
    def sink(message):  
        serialized \= serialize(message.record)  
        print(serialized, file=sys.stderr)  
    return sink

def setup\_logging(service\_name: str \= "AgentOSModule", log\_level: str \= settings.LOG\_LEVEL):  
    logger.remove()  
    console\_format \= (  
        "\<green\>{time:YYYY-MM-DD HH:mm:ss.SSS}\</green\> | "  
        "\<level\>{level: \<8}\</level\> | "  
        "\<cyan\>{name}\</cyan\>:\<cyan\>{function}\</cyan\>:\<cyan\>{line}\</cyan\> | "  
        "\<yellow\>TraceID={extra\[trace\_id\]}\</yellow\> | "  
        "\<level\>{message}\</level\>"  
    )  
    json\_sink \= create\_log\_sink(serialize)

    logger.add(  
        sys.stderr, level=log\_level.upper(), format=console\_format, colorize=True, enqueue=True, catch=True,  
    )  
    logger.add(  
        json\_sink, level=log\_level.upper(), enqueue=True, catch=True,  
    )  
    logger.info(f"Logger configurado para {service\_name} com nível {log\_level}")  
\`\`\`

\`\`\`text  
\# agentos-delivery/requirements.txt  
\# \=================================  
\# Reutilizar a base dos outros módulos  
fastapi\>=0.100.0,\<0.112.0  
uvicorn\[standard\]\>=0.20.0,\<0.25.0  
pydantic\>=2.0.0,\<3.0.0  
pydantic-settings\>=2.0.0,\<3.0.0  
loguru\>=0.7.0,\<0.8.0  
httpx\[http2\]\>=0.25.0,\<0.28.0  
python-jose\[cryptography\]\>=3.3.0,\<4.0.0 \# Para JWT

\# Dependências específicas do Delivery (se houver)  
\# \- Potencialmente bibliotecas geoespaciais se houver lógica complexa de rotas/distâncias (ex: geopy)  
\# \- Bibliotecas para interagir com mapas/APIs de roteamento (Google Maps, Mapbox, etc.)

\# Opcionais:  
\# sqlalchemy\[asyncpg\]\>=2.0.0,\<3.0.0  
\# sqlmodel\>=0.0.8,\<0.1.0  
\# alembic\>=1.9.0,\<2.0.0  
\# redis\>=4.5.0,\<6.0.0  
\# starlette-prometheus\>=0.9.0,\<1.0.0

\`\`\`

\---

Engenheira, os três módulos (\`agentos-pessoas\`, \`agentos-office\`, \`agentos-delivery\`) foram gerados seguindo a arquitetura e padrões especificados, baseados na referência do \`agentos-finance\`.

\*\*Observações Importantes:\*\*

1\.  \*\*Banco de Dados:\*\* A persistência foi simulada com dicionários em memória (\`fake\_...\_db\`). A implementação real exigiria a substituição por um banco de dados (SQL ou NoSQL) com um ORM/ODM (como SQLAlchemy, SQLModel, Beanie) e a configuração de \`adapters/database.py\`. As migrações (Alembic) também seriam necessárias.  
2\.  \*\*Autenticação:\*\* A lógica JWT (\`utils/auth.py\` e middleware) é um placeholder funcional, mas simplificado. A implementação real deve usar segredos seguros (via \`Settings\`), validar expiração, \`aud\`, \`iss\`, e potencialmente usar chaves assimétricas (RS256). A geração de tokens normalmente ocorreria em um serviço de autenticação dedicado ou no \`agentos-pessoas\`.  
3\.  \*\*Integrações:\*\* As chamadas entre serviços (\`utils/http\_client.py\` e \`make\_internal\_request\`) estão estruturadas, mas as chamadas específicas (ex: validar IDs, buscar dados) dentro dos serviços são placeholders comentados. A implementação real exigiria a definição das URLs nos \`Settings\` e a lógica de tratamento de respostas/erros. A autenticação serviço-a-serviço (mTLS, token de serviço) deve ser implementada.  
4\.  \*\*VOX/Sensores:\*\* A integração com VOX e sensores (endpoints \`/trigger\`, processamento de áudio/imagem em \`routes/check\_ins.py\` e \`routes/confirmations.py\`) é representada por placeholders. A implementação real dependeria das APIs específicas do VOX e dos formatos de dados dos sensores.  
5\.  \*\*LLMs/Documentos:\*\* Os requisitos de fallback de LLM e verificação de documentos não foram explicitamente aplicados nesses módulos, pois seus domínios (Pessoas, Office, Delivery) não os exigiam diretamente nas funcionalidades solicitadas. Se necessário, a estrutura de \`adapters/llm.py\` ou \`adapters/document\_verifier.py\` poderia ser adicionada seguindo o padrão \`Finance\`.  
6\.  \*\*Docker/Prometheus:\*\* A estrutura de arquivos é compatível com Docker. Um \`Dockerfile\` padrão para FastAPI/Uvicorn seria adicionado a cada módulo. Para Prometheus, a biblioteca \`starlette-prometheus\` pode ser descomentada e configurada em \`main.py\` para expor métricas básicas (\`/metrics\`).  
7\.  \*\*Reutilização de Código:\*\* Os arquivos \`logs/logger.py\`, \`utils/auth.py\`, \`utils/http\_client.py\`, e \`schemas/base.py\` são quase idênticos entre os módulos. Em um cenário real, eles seriam extraídos para uma biblioteca interna compartilhada (\`agentos-core-lib\`, por exemplo) para evitar duplicação.  
8\.  \*\*Testes:\*\* Testes unitários e de integração são cruciais para produção e não foram incluídos nesta geração inicial.

Os módulos estão estruturados e prontos para a implementação detalhada da lógica de negócios e integração com a infraestrutura real (DB, Auth, VOX, etc.).

Okay, Engenheira. Entendido. Vamos gerar os três novos microsserviços (\`agentos-pessoas\`, \`agentos-office\`, \`agentos-delivery\`) seguindo estritamente a arquitetura validada e reutilizando os componentes compartilhados (Auth, Logger).

O foco será na lógica específica de cada serviço: rotas, schemas, modelos (optando por \*\*MongoDB com Pydantic/Beanie\*\* como base, pela flexibilidade comum em microserviços, a menos que haja forte indicação relacional), e serviços.

\---

\#\#\# 1\. \`agentos-pessoas\`

\*\*Função:\*\* Gerenciar perfis de pessoas (clientes, estafetas, vendedores, revendedores, admins)  
\*\*Database:\*\* MongoDB (adequado para perfis e busca flexível)

\`\`\`python  
\# agentos-pessoas/main.py  
\# \=======================  
from fastapi import FastAPI, Request, Depends  
from fastapi.middleware.cors import CORSMiddleware  
from loguru import logger \# Importa o logger padrão configurado externamente  
import time  
import uuid

\# Assume que get\_current\_user e User vêm de um módulo de autenticação compartilhado  
\# from shared\_auth import get\_current\_user, User \# Exemplo de importação

\# Importar Roteadores  
from routes import pessoa\_routes, integration\_routes

\# Importar Configurações (assumindo que segue o padrão)  
from schemas.base import Settings

settings \= Settings()

\# \--- Configuração do Logger (assumindo que a lib compartilhada faz isso) \---  
\# logger.configure(...) \# Configuração feita externamente, apenas usamos o logger importado  
logger.add(lambda \_: None) \# Placeholder para garantir que o logger está 'ativo' se não configurado externamente  
logger.info(f"Iniciando serviço: {settings.APP\_NAME}")

\# \--- App FastAPI \---  
app \= FastAPI(  
    title=settings.APP\_NAME,  
    description="Serviço para gerenciamento de perfis e roles no AgentOS.",  
    version="1.0.0",  
)

\# \--- Middlewares Essenciais \---  
\# CORS  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=settings.CORS\_ORIGINS.split(",") if settings.CORS\_ORIGINS else \["\*"\], \# Carregar de settings  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# Middleware para adicionar Trace ID e logar requisições/respostas  
@app.middleware("http")  
async def log\_requests(request: Request, call\_next):  
    trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
    request.state.trace\_id \= trace\_id \# Disponibiliza para rotas/serviços

    with logger.contextualize(trace\_id=trace\_id):  
        start\_time \= time.time()  
        logger.info(f"--\> {request.method} {request.url.path}")

        try:  
            response \= await call\_next(request)  
            process\_time \= time.time() \- start\_time  
            response.headers\["X-Trace-ID"\] \= trace\_id  
            logger.info(  
                f"\<-- {request.method} {request.url.path} Status={response.status\_code} Tempo={process\_time:.4f}s"  
            )  
            return response  
        except Exception as e:  
            logger.exception(f"\<-- {request.method} {request.url.path} Erro não tratado\!")  
            \# Idealmente, retornar erro padronizado aqui  
            raise e

\# Middleware de Autenticação (NÃO GERAR \- Vem da lib compartilhada)  
\# app.add\_middleware(AuthenticationMiddleware, ...) \# Apenas como exemplo conceitual

\# \--- Roteadores \---  
app.include\_router(pessoa\_routes.router, prefix="/v1", tags=\["Pessoas"\])  
app.include\_router(integration\_routes.router, prefix="/v1/integrations", tags=\["Integrações Internas"\])

\# \--- Rotas Base \---  
@app.get("/", tags=\["Health Check"\])  
async def read\_root():  
    """ Endpoint raiz para verificação de saúde do serviço. """  
    logger.info("Health check acessado.")  
    return {"status": "ok", "service": settings.APP\_NAME, "version": app.version}

\# \--- Eventos Startup/Shutdown (para conexão DB, etc.) \---  
@app.on\_event("startup")  
async def startup\_event():  
    """ Conecta ao banco de dados na inicialização. """  
    logger.info("Executando evento de startup...")  
    \# Importar e inicializar conexão com DB (ex: Beanie)  
    \# from models.database import init\_db  
    \# await init\_db()  
    logger.info("Conexão com o banco de dados (simulada) estabelecida.")  
    logger.info(f"{settings.APP\_NAME} iniciado e pronto.")

@app.on\_event("shutdown")  
async def shutdown\_event():  
    """ Ações de encerramento. """  
    logger.info("Executando evento de shutdown...")  
    \# Fechar conexões, etc.  
    logger.info(f"{settings.APP\_NAME} encerrado.")

\# Para execução local (ex: uvicorn main:app \--reload \--port 8001\)  
\# if \_\_name\_\_ \== "\_\_main\_\_":  
\#     import uvicorn  
\#     uvicorn.run(app, host="0.0.0.0", port=settings.PORT)  
\`\`\`

\`\`\`python  
\# agentos-pessoas/routes/pessoa\_routes.py  
\# \=======================================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Query, Request

\# Assume User e get\_current\_user vêm da lib compartilhada  
\# from shared\_auth import User, get\_current\_user, require\_role  
\# Placeholder para simulação:  
from schemas.auth import User, get\_current\_user, require\_role

from schemas.pessoa import PessoaCreate, PessoaRead, PessoaUpdate, PessoaFilter, PessoaScore, PessoaFinanceiroResumo  
from schemas.base import MsgDetail  
from services.pessoa\_service import PessoaService  
from services.integration\_service import IntegrationService \# Para resumo financeiro  
from loguru import logger \# Logger compartilhado

router \= APIRouter(prefix="/pessoas", tags=\["Pessoas"\])

\# \--- Dependências \---  
def get\_pessoa\_service():  
    return PessoaService()

def get\_integration\_service():  
    return IntegrationService()

\# \--- Endpoints \---

@router.post(  
    "/",  
    response\_model=PessoaRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Criar novo perfil de pessoa",  
    dependencies=\[Depends(require\_role(\["admin", "system"\]))\], \# Apenas Admin ou Sistema pode criar  
)  
async def create\_pessoa(  
    pessoa\_in: PessoaCreate,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
    current\_user: User \= Depends(get\_current\_user), \# Para log de auditoria  
):  
    """  
    Cria um novo perfil de pessoa (cliente, vendedor, estafeta, etc.).  
    Requer role 'admin' ou 'system' (para criação via outros serviços).  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Usuário '{current\_user.username}' (Roles: {current\_user.roles}) criando perfil: {pessoa\_in.email}", extra={"trace\_id": trace\_id})  
    try:  
        new\_pessoa \= await service.create\_pessoa(pessoa\_data=pessoa\_in, creator\_id=current\_user.id)  
        if not new\_pessoa:  
            \# Serviço deve logar a razão específica (ex: email duplicado)  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Não foi possível criar o perfil. Verifique os dados (ex: email já existe?).")  
        return new\_pessoa  
    except ValueError as ve: \# Captura erros de validação específicos do serviço  
         logger.warning(f"Erro de validação ao criar pessoa: {ve}", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception("Erro inesperado ao criar pessoa.", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao criar perfil.")

@router.get(  
    "/{pessoa\_id}",  
    response\_model=PessoaRead,  
    summary="Obter detalhes de um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def get\_pessoa(  
    pessoa\_id: str,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
    current\_user: User \= Depends(get\_current\_user), \# Qualquer user logado pode tentar ver (serviço aplica regras)  
):  
    """  
    Retorna os detalhes de um perfil específico pelo seu ID.  
    A visibilidade pode depender das roles do usuário solicitante (lógica no serviço).  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Usuário '{current\_user.username}' buscando perfil ID: {pessoa\_id}", extra={"trace\_id": trace\_id})  
    pessoa \= await service.get\_pessoa\_by\_id(pessoa\_id)  
    if not pessoa:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado")

    \# TODO: Adicionar lógica de permissão aqui ou no serviço, se necessário  
    \# Ex: Cliente só pode ver o próprio perfil, vendedor vê clientes, etc.  
    \# if "cliente" in current\_user.roles and pessoa.id \!= current\_user.profile\_id:  
    \#     raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Acesso negado")

    return pessoa

@router.get(  
    "/search/",  
    response\_model=List\[PessoaRead\],  
    summary="Buscar perfis por nome, email, telefone ou tipo",  
)  
async def search\_pessoas(  
    request: Request,  
    query: Optional\[str\] \= Query(None, description="Termo de busca (nome, email, telefone)"),  
    tipo: Optional\[str\] \= Query(None, description="Filtrar por tipo de perfil (cliente, vendedor, etc.)"),  
    is\_active: Optional\[bool\] \= Query(None, description="Filtrar por status ativo/inativo"),  
    skip: int \= 0,  
    limit: int \= 50,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
    current\_user: User \= Depends(require\_role(\["admin", "vendedor", "system"\])), \# Quem pode buscar  
):  
    """  
    Busca perfis com base em um termo de busca e/ou filtros.  
    Requer role 'admin', 'vendedor' ou 'system'.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Busca de perfis: query='{query}', tipo='{tipo}', active='{is\_active}' por '{current\_user.username}'", extra={"trace\_id": trace\_id})  
    filters \= PessoaFilter(query=query, tipo=tipo, is\_active=is\_active)  
    pessoas \= await service.search\_pessoas(filters=filters, skip=skip, limit=limit)  
    return pessoas

@router.get(  
    "/{pessoa\_id}/score",  
    response\_model=PessoaScore,  
    summary="Obter score de confiabilidade de um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "financeiro", "system"\]))\], \# Roles internas que usam score  
)  
async def get\_pessoa\_score(  
    pessoa\_id: str,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Calcula e retorna o score de confiabilidade para um perfil específico.  
    Acessível por roles internas definidas.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Calculando score para perfil ID: {pessoa\_id}, solicitado por '{current\_user.username}'", extra={"trace\_id": trace\_id})  
    score\_data \= await service.calculate\_trust\_score(pessoa\_id)  
    if score\_data is None:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado para cálculo de score.")  
    return score\_data

@router.get(  
    "/{pessoa\_id}/resumo",  
    response\_model=PessoaFinanceiroResumo,  
    summary="Obter resumo financeiro de um perfil (integração)",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado ou sem dados financeiros"}},  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "financeiro", "system"\]))\],  
)  
async def get\_pessoa\_resumo\_financeiro(  
    pessoa\_id: str,  
    request: Request,  
    integration\_service: IntegrationService \= Depends(get\_integration\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Busca um resumo financeiro (ex: saldo devedor, limite) para o perfil,  
    consultando o módulo \`agentos-finance\`. Acessível por roles internas.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Buscando resumo financeiro para perfil ID: {pessoa\_id}, solicitado por '{current\_user.username}'", extra={"trace\_id": trace\_id})

    \# Verifica se a pessoa existe primeiro (opcional, integração pode fazer isso)  
    \# pessoa \= await PessoaService().get\_pessoa\_by\_id(pessoa\_id) \# Instancia nova ou injeta  
    \# if not pessoa:  
    \#     raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado.")

    try:  
        resumo \= await integration\_service.get\_finance\_summary(pessoa\_id, trace\_id=trace\_id)  
        if resumo is None:  
             raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Resumo financeiro não encontrado para este perfil.")  
        return resumo  
    except HTTPException as http\_exc: \# Re-propaga erros HTTP da chamada interna  
        raise http\_exc  
    except Exception as e:  
        logger.exception(f"Erro ao buscar resumo financeiro para {pessoa\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_503\_SERVICE\_UNAVAILABLE, detail="Não foi possível obter o resumo financeiro no momento.")

\# PATCH /{pessoa\_id} \- Para atualizações parciais (ex: nome, telefone, status)  
@router.patch(  
    "/{pessoa\_id}",  
    response\_model=PessoaRead,  
    summary="Atualizar dados de um perfil",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin", "system"\]))\], \# Só Admin/Sistema pode atualizar dados  
)  
async def update\_pessoa(  
    pessoa\_id: str,  
    pessoa\_update: PessoaUpdate,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """ Atualiza parcialmente os dados de um perfil existente. """  
    trace\_id \= request.state.trace\_id  
    update\_data \= pessoa\_update.model\_dump(exclude\_unset=True) \# Pega só os campos enviados  
    if not update\_data:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Nenhum dado fornecido para atualização.")

    logger.info(f"Usuário '{current\_user.username}' atualizando perfil ID: {pessoa\_id} com dados: {update\_data}", extra={"trace\_id": trace\_id})  
    try:  
        updated\_pessoa \= await service.update\_pessoa(pessoa\_id, update\_data, current\_user.id)  
        if updated\_pessoa is None:  
             raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado para atualização.")  
        return updated\_pessoa  
    except ValueError as ve:  
         logger.warning(f"Erro de validação ao atualizar pessoa {pessoa\_id}: {ve}", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception(f"Erro inesperado ao atualizar pessoa {pessoa\_id}.", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao atualizar perfil.")

\# DELETE /{pessoa\_id} \- Desativar perfil (Soft delete é preferível)  
@router.delete(  
    "/{pessoa\_id}",  
    status\_code=status.HTTP\_204\_NO\_CONTENT,  
    summary="Desativar um perfil (Soft Delete)",  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
    dependencies=\[Depends(require\_role(\["admin"\]))\], \# Só Admin pode desativar  
)  
async def deactivate\_pessoa(  
    pessoa\_id: str,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """ Marca um perfil como inativo (soft delete). """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Admin '{current\_user.username}' desativando perfil ID: {pessoa\_id}", extra={"trace\_id": trace\_id})  
    success \= await service.deactivate\_pessoa(pessoa\_id, current\_user.id)  
    if not success:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado para desativação.")  
    return None \# Retorna 204 No Content  
\`\`\`

\`\`\`python  
\# agentos-pessoas/routes/integration\_routes.py  
\# \============================================  
\# Rotas seguras para comunicação interna entre serviços AgentOS  
from typing import Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request

\# Assume User e get\_current\_user vêm da lib compartilhada  
\# Usar um mecanismo de autenticação S2S (Service-to-Service) aqui é ideal,  
\# como um token de serviço ou mTLS, em vez de depender de um user comum.  
\# Para simplificar, usaremos require\_role(\['system'\]) ou similar.  
\# from shared\_auth import User, get\_current\_user, require\_role, verify\_service\_token  
\# Placeholder para simulação:  
from schemas.auth import User, get\_current\_user, require\_role

from schemas.pessoa import PessoaRead  
from schemas.base import MsgDetail  
from services.pessoa\_service import PessoaService  
from loguru import logger

router \= APIRouter(tags=\["Integrações Internas"\])

\# \--- Dependências \---  
def get\_pessoa\_service():  
    return PessoaService()

\# Dependência para validar token de serviço (exemplo conceitual)  
\# async def verify\_s2s\_token(request: Request):  
\#     auth\_header \= request.headers.get("X-Service-Token") \# Cabeçalho customizado  
\#     if not verify\_service\_token(auth\_header): \# Função da lib compartilhada  
\#         raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Token de serviço inválido")

\# \--- Endpoints Internos \---

@router.get(  
    "/profile/{profile\_id}",  
    response\_model=PessoaRead,  
    summary="\[Interno\] Obter dados de perfil por ID",  
    dependencies=\[Depends(require\_role(\["system", "admin"\]))\], \# Depende do token S2S ou role de sistema/admin  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def get\_profile\_for\_internal\_use(  
    profile\_id: str,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
):  
    """  
    Endpoint seguro para outros microsserviços AgentOS obterem dados de um perfil.  
    Requer autenticação de serviço confiável.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Requisição interna para obter perfil ID: {profile\_id}", extra={"trace\_id": trace\_id})  
    pessoa \= await service.get\_pessoa\_by\_id(profile\_id, internal\_call=True) \# Flag para bypassar algumas regras?  
    if not pessoa:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado")  
    return pessoa

@router.get(  
    "/profile/by\_email/{email}",  
    response\_model=PessoaRead,  
    summary="\[Interno\] Obter dados de perfil por Email",  
    dependencies=\[Depends(require\_role(\["system", "admin"\]))\],  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def get\_profile\_by\_email\_for\_internal\_use(  
    email: str,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
):  
    """ Endpoint seguro para buscar perfil por email. """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Requisição interna para obter perfil por email: {email}", extra={"trace\_id": trace\_id})  
    pessoa \= await service.get\_pessoa\_by\_email(email)  
    if not pessoa:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado com este email")  
    return pessoa

\# Outros endpoints de integração conforme necessidade...  
\# Ex: Validar se um profile\_id existe e tem uma role específica  
@router.get(  
    "/profile/{profile\_id}/validate\_role/{role\_name}",  
    response\_model=bool,  
    summary="\[Interno\] Validar se perfil tem uma role específica",  
    dependencies=\[Depends(require\_role(\["system", "admin"\]))\],  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def validate\_profile\_role(  
    profile\_id: str,  
    role\_name: str,  
    request: Request,  
    service: PessoaService \= Depends(get\_pessoa\_service),  
):  
    """ Verifica se um perfil existe e possui a role especificada. """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Requisição interna para validar role '{role\_name}' para perfil ID: {profile\_id}", extra={"trace\_id": trace\_id})  
    is\_valid \= await service.validate\_role(profile\_id, role\_name)  
    \# O serviço retorna False se o perfil não existe ou não tem a role  
    if is\_valid is None: \# Indica que o perfil não foi encontrado  
         raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado.")  
    return is\_valid

\`\`\`

\`\`\`python  
\# agentos-pessoas/schemas/pessoa.py  
\# \=================================  
from typing import List, Optional, Dict, Any  
from pydantic import BaseModel, EmailStr, Field, validator  
from datetime import datetime  
from enum import Enum

\# Tipos de Perfil (Roles primárias)  
class TipoPessoa(str, Enum):  
    CLIENTE \= "cliente"  
    VENDEDOR \= "vendedor"  
    REVENDEDOR \= "revendedor"  
    ESTAFETA \= "estafeta"  
    ADMIN \= "admin"  
    INTERNO \= "interno" \# Para usuários de escritório, etc.  
    SYSTEM \= "system"   \# Para integrações

class PessoaBase(BaseModel):  
    """ Campos base para um perfil de pessoa. """  
    nome\_completo: str \= Field(..., max\_length=150, description="Nome completo.")  
    email: EmailStr \= Field(..., description="Email único para login e contato.")  
    telefone: Optional\[str\] \= Field(None, max\_length=20, description="Número de telefone principal.")  
    tipos: List\[TipoPessoa\] \= Field(..., description="Lista de tipos/roles associadas a este perfil.")  
    \# Endereço pode ser um sub-documento ou uma lista deles  
    \# endereco\_principal: Optional\[Endereco\] \= None  
    is\_active: bool \= Field(True, description="Indica se o perfil está ativo no sistema.")  
    meta\_data: Optional\[Dict\[str, Any\]\] \= Field({}, description="Campo genérico para dados adicionais não estruturados.")

class PessoaCreate(PessoaBase):  
    """ Schema para criação de um novo perfil. """  
    \# Senha não é armazenada aqui, tratada pelo serviço de Auth  
    pass

class PessoaUpdate(BaseModel):  
    """ Schema para atualização parcial (PATCH). Todos os campos são opcionais. """  
    nome\_completo: Optional\[str\] \= Field(None, max\_length=150)  
    email: Optional\[EmailStr\] \= None \# Atualizar email pode ter implicações de login  
    telefone: Optional\[str\] \= Field(None, max\_length=20)  
    tipos: Optional\[List\[TipoPessoa\]\] \= None \# Cuidado ao atualizar roles  
    is\_active: Optional\[bool\] \= None  
    meta\_data: Optional\[Dict\[str, Any\]\] \= None  
    \# endereco\_principal: Optional\[Endereco\] \= None

class PessoaRead(PessoaBase):  
    """ Schema completo para leitura (retorno da API). """  
    id: str \= Field(..., description="ID único do perfil (ex: MongoDB ObjectId).")  
    \# O ideal é usar Field alias se o nome no DB for diferente (\_id)  
    \# id: str \= Field(..., alias="\_id", description="ID único do perfil.")

    created\_at: datetime \= Field(..., description="Data e hora de criação.")  
    updated\_at: datetime \= Field(..., description="Data e hora da última atualização.")  
    \# created\_by: Optional\[str\] \= None \# ID do usuário que criou  
    \# updated\_by: Optional\[str\] \= None \# ID do usuário que atualizou

    class Config:  
        orm\_mode \= True \# Para compatibilidade com ORMs/ODMs  
        \# Se usar alias \_id:  
        \# populate\_by\_name \= True  
        \# json\_encoders \= {ObjectId: str} \# Se usar ObjectId diretamente

class PessoaFilter(BaseModel):  
    """ Schema para filtros de busca. """  
    query: Optional\[str\] \= None \# Busca em nome, email, telefone  
    tipo: Optional\[TipoPessoa\] \= None  
    is\_active: Optional\[bool\] \= None

class PessoaScore(BaseModel):  
    """ Schema para o score de confiabilidade. """  
    profile\_id: str  
    score: float \= Field(..., ge=0, le=1, description="Score normalizado entre 0 e 1.")  
    last\_calculated: datetime  
    factors: Optional\[Dict\[str, Any\]\] \= Field(None, description="Fatores considerados no cálculo (debug/info).")

class PessoaFinanceiroResumo(BaseModel):  
    """ Schema para o resumo financeiro (dados vêm do serviço Finance). """  
    profile\_id: str  
    saldo\_devedor: Optional\[float\] \= Field(None, description="Valor atual em débito.")  
    limite\_credito: Optional\[float\] \= Field(None, description="Limite de crédito disponível.")  
    status\_financeiro: Optional\[str\] \= Field(None, description="Ex: 'Regular', 'Inadimplente', 'Bloqueado'")  
    last\_update: Optional\[datetime\] \= Field(None, description="Data da última atualização dos dados financeiros.")  
    \# Outros campos relevantes do financeiro...

\`\`\`

\`\`\`python  
\# agentos-pessoas/schemas/base.py  
\# \===============================  
from pydantic import BaseModel, Field  
from pydantic\_settings import BaseSettings, SettingsConfigDict  
from typing import Optional

class MsgDetail(BaseModel):  
    """ Schema padrão para mensagens de erro/detalhe. """  
    msg: str \= Field(..., description="Mensagem descritiva.")

class Settings(BaseSettings):  
    """ Carrega configurações do ambiente ou .env file. """  
    APP\_NAME: str \= "AgentOS Pessoas"  
    LOG\_LEVEL: str \= "INFO"  
    PORT: int \= 8001 \# Porta padrão para este serviço

    \# Configs de Banco de Dados (Exemplo MongoDB)  
    MONGO\_URL: str \= "mongodb://localhost:27017"  
    MONGO\_DB\_NAME: str \= "agentos\_pessoas\_db"

    \# URLs de outros serviços para integração  
    FINANCE\_SERVICE\_URL: Optional\[str\] \= "http://localhost:8000/v1" \# URL do agentos-finance

    \# Configs de Auth (podem vir da lib compartilhada também)  
    \# JWT\_SECRET: str \= "..."  
    \# ALGORITHM: str \= "HS256"

    \# Configs de CORS  
    CORS\_ORIGINS: Optional\[str\] \= "\*" \# Lista separada por vírgula ou "\*"

    \# Modelo de configuração para Pydantic V2  
    model\_config \= SettingsConfigDict(env\_file='.env', env\_file\_encoding='utf-8', extra='ignore')

\`\`\`

\`\`\`python  
\# agentos-pessoas/schemas/auth.py (Placeholder Simulado)  
\# \================================  
\# Em um projeto real, isso viria de uma biblioteca compartilhada  
\# ou seria definido no serviço de autenticação.  
from pydantic import BaseModel  
from typing import List, Optional  
from fastapi import Request, HTTPException, status, Depends

class User(BaseModel):  
    id: str  
    username: str  
    email: Optional\[str\] \= None  
    roles: List\[str\] \= \[\]  
    is\_active: bool \= True  
    profile\_id: Optional\[str\] \= None \# ID do perfil em agentos-pessoas

\# Simulação da dependência \`get\_current\_user\`  
async def get\_current\_user(request: Request) \-\> User:  
    \# Lógica FAKE: Extrai de um header ou retorna usuário fixo para teste  
    auth\_header \= request.headers.get("Authorization")  
    if auth\_header \== "Bearer admin-token":  
        return User(id="admin-user-id", username="admin", roles=\["admin", "system"\], profile\_id="admin-profile-id")  
    elif auth\_header \== "Bearer vendedor-token":  
        return User(id="vendedor-user-id", username="vendedor1", roles=\["vendedor"\], profile\_id="vendedor-profile-id")  
    elif auth\_header \== "Bearer cliente-token":  
         return User(id="cliente-user-id", username="cliente1", roles=\["cliente"\], profile\_id="cliente-profile-id")  
    elif auth\_header \== "Bearer system-token":  
        return User(id="system-internal", username="system", roles=\["system"\]) \# Token S2S  
    else:  
        \# Em produção, o middleware de auth já barraria aqui se não autenticado  
        \# Mas para teste, podemos permitir passar ou lançar 401  
        raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Not authenticated (simulated)")  
    \# A lógica real validaria o JWT e buscaria/construiria o User

\# Simulação da dependência \`require\_role\`  
def require\_role(required\_roles: List\[str\]):  
    async def role\_checker(current\_user: User \= Depends(get\_current\_user)):  
        user\_roles \= set(current\_user.roles)  
        required \= set(required\_roles)  
        \# print(f"DEBUG AUTH: User roles: {user\_roles}, Required: {required}") \# Debug  
        if not required.intersection(user\_roles):  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Acesso negado. Requer uma das roles: {', '.join(required\_roles)}",  
            )  
    return role\_checker

\`\`\`

\`\`\`python  
\# agentos-pessoas/models/database.py (Exemplo com Beanie/Motor)  
\# \=============================================================  
\# from motor.motor\_asyncio import AsyncIOMotorClient  
\# from beanie import init\_beanie  
\# from schemas.base import Settings  
\# from loguru import logger  
\# import asyncio

\# \# Importar modelos Beanie (Documentos) \- Devem estar em models/  
\# from models.pessoa\_model import PessoaDocument

\# settings \= Settings()

\# async def init\_db():  
\#     """ Inicializa a conexão com o MongoDB e o Beanie. """  
\#     logger.info(f"Conectando ao MongoDB: {settings.MONGO\_URL} DB: {settings.MONGO\_DB\_NAME}")  
\#     try:  
\#         client \= AsyncIOMotorClient(settings.MONGO\_URL)  
\#         \# Opcional: Forçar conexão e verificar status  
\#         await client.admin.command('ping')

\#         await init\_beanie(  
\#             database=client\[settings.MONGO\_DB\_NAME\],  
\#             document\_models=\[  
\#                 PessoaDocument,  
\#                 \# Adicionar outros documentos/modelos aqui  
\#             \]  
\#         )  
\#         logger.success("Conexão com Beanie/MongoDB estabelecida com sucesso.")  
\#     except Exception as e:  
\#         logger.exception(f"Falha ao conectar/inicializar o banco de dados: {e}")  
\#         \# Decide se a aplicação deve parar ou tentar reconectar  
\#         raise RuntimeError("Não foi possível inicializar o banco de dados.") from e

\# \# Opcional: Função para obter o cliente DB se necessário em outros lugares  
\# \# async def get\_db\_client() \-\> AsyncIOMotorClient:  
\# \#    return AsyncIOMotorClient(settings.MONGO\_URL)

\`\`\`

\`\`\`python  
\# agentos-pessoas/models/pessoa\_model.py (Exemplo com Beanie)  
\# \============================================================  
\# from beanie import Document, Indexed  
\# from pydantic import Field, EmailStr  
\# from typing import List, Optional, Dict, Any  
\# from datetime import datetime  
\# from schemas.pessoa import TipoPessoa \# Reutiliza o Enum

\# class PessoaDocument(Document):  
\#     """ Modelo Beanie para o documento Pessoa no MongoDB. """  
\#     \# id é gerenciado pelo Beanie (\_id no Mongo)

\#     nome\_completo: str \= Field(max\_length=150)  
\#     email: Indexed(EmailStr, unique=True) \# Indexado e único  
\#     telefone: Optional\[str\] \= Field(None, max\_length=20, index=True) \# Indexado para busca  
\#     tipos: List\[TipoPessoa\] \= Field(index=True) \# Indexado para filtro  
\#     is\_active: bool \= Field(default=True, index=True) \# Indexado para filtro  
\#     meta\_data: Optional\[Dict\[str, Any\]\] \= {}

\#     \# Timestamps gerenciados automaticamente  
\#     created\_at: datetime \= Field(default\_factory=datetime.utcnow)  
\#     updated\_at: datetime \= Field(default\_factory=datetime.utcnow)

\#     \# Campos de auditoria (opcional)  
\#     created\_by: Optional\[str\] \= None  
\#     updated\_by: Optional\[str\] \= None

\#     \# Score (pode ser um campo calculado ou armazenado)  
\#     trust\_score: Optional\[float\] \= Field(None, ge=0, le=1)  
\#     score\_last\_calculated: Optional\[datetime\] \= None

\#     class Settings:  
\#         name \= "pessoas" \# Nome da collection no MongoDB

\#     \# Métodos do modelo (opcional, mas útil)  
\#     \# Ex: @classmethod async def find\_by\_email(cls, email: str): ...  
\#     \# Ex: async def calculate\_score(self): ...

\`\`\`

\`\`\`python  
\# agentos-pessoas/services/pessoa\_service.py  
\# \==========================================  
from typing import List, Optional, Dict, Any  
from datetime import datetime, timezone  
from loguru import logger  
import re \# Para busca com regex

from schemas.pessoa import PessoaCreate, PessoaRead, PessoaUpdate, PessoaFilter, PessoaScore, TipoPessoa  
\# from models.pessoa\_model import PessoaDocument \# Importar modelo Beanie/DB  
\# Simulação sem DB real:  
from .simulated\_db import fake\_pessoas\_db, update\_timestamp, get\_next\_id

class PessoaService:  
    """ Lida com a lógica de negócios para perfis de pessoas. """

    async def create\_pessoa(self, pessoa\_data: PessoaCreate, creator\_id: Optional\[str\] \= None) \-\> Optional\[PessoaRead\]:  
        """ Cria um novo perfil, validando dados únicos. """  
        logger.debug(f"Serviço: Criando pessoa com email {pessoa\_data.email}")

        \# \--- Validação (simulada \- com DB real, usar índices unique) \---  
        existing \= await self.get\_pessoa\_by\_email(pessoa\_data.email)  
        if existing:  
            logger.warning(f"Email '{pessoa\_data.email}' já cadastrado.")  
            \# Não levanta exceção aqui, retorna None para a rota decidir  
            return None

        \# \--- Criação (simulada) \---  
        new\_id \= get\_next\_id()  
        now \= datetime.now(timezone.utc)  
        pessoa\_doc\_data \= pessoa\_data.model\_dump()  
        pessoa\_doc\_data.update({  
            "id": new\_id,  
            "created\_at": now,  
            "updated\_at": now,  
            "created\_by": creator\_id,  
            "updated\_by": creator\_id,  
            "is\_active": True, \# Default  
            \# Campos calculados/default  
            "trust\_score": 0.5, \# Score inicial padrão  
            "score\_last\_calculated": now,  
        })  
        fake\_pessoas\_db\[new\_id\] \= pessoa\_doc\_data  
        logger.success(f"Perfil criado com sucesso: ID={new\_id}, Email={pessoa\_data.email}")

        \# Com Beanie:  
        \# try:  
        \#     pessoa\_doc \= PessoaDocument(\*\*pessoa\_data.model\_dump(), created\_by=creator\_id, updated\_by=creator\_id)  
        \#     await pessoa\_doc.insert()  
        \#     logger.success(f"Perfil criado com sucesso: ID={pessoa\_doc.id}, Email={pessoa\_doc.email}")  
        \#     return PessoaRead.model\_validate(pessoa\_doc) \# Converte Document para Schema Read  
        \# except Exception as e: \# Capturar erros de duplicidade do DB, etc.  
        \#     logger.error(f"Erro do DB ao criar pessoa: {e}")  
        \#     return None

        return PessoaRead(\*\*pessoa\_doc\_data)

    async def get\_pessoa\_by\_id(self, pessoa\_id: str, internal\_call: bool \= False) \-\> Optional\[PessoaRead\]:  
        """ Busca um perfil pelo ID. """  
        logger.debug(f"Serviço: Buscando pessoa por ID: {pessoa\_id}")  
        pessoa\_data \= fake\_pessoas\_db.get(pessoa\_id)

        \# Com Beanie:  
        \# pessoa\_doc \= await PessoaDocument.get(pessoa\_id)  
        \# pessoa\_data \= pessoa\_doc.model\_dump() if pessoa\_doc else None

        if not pessoa\_data:  
            logger.warning(f"Pessoa com ID '{pessoa\_id}' não encontrada.")  
            return None

        \# Em chamadas não internas, não retornar inativos? (Regra de negócio)  
        if not internal\_call and not pessoa\_data.get('is\_active', True):  
             logger.warning(f"Tentativa de acesso a perfil inativo ID '{pessoa\_id}' por chamada externa.")  
             return None \# Ou retornar com flag/erro específico?

        return PessoaRead(\*\*pessoa\_data)

    async def get\_pessoa\_by\_email(self, email: str) \-\> Optional\[PessoaRead\]:  
        """ Busca um perfil pelo Email. """  
        logger.debug(f"Serviço: Buscando pessoa por Email: {email}")  
        \# Simulação (ineficiente):  
        for pid, data in fake\_pessoas\_db.items():  
            if data.get("email") \== email:  
                logger.info(f"Pessoa encontrada por email: ID={pid}")  
                return PessoaRead(\*\*data)

        \# Com Beanie (eficiente):  
        \# pessoa\_doc \= await PessoaDocument.find\_one(PessoaDocument.email \== email)  
        \# if pessoa\_doc:  
        \#     return PessoaRead.model\_validate(pessoa\_doc)

        logger.warning(f"Pessoa com email '{email}' não encontrada.")  
        return None

    async def search\_pessoas(self, filters: PessoaFilter, skip: int, limit: int) \-\> List\[PessoaRead\]:  
        """ Busca perfis com base em filtros. """  
        logger.debug(f"Serviço: Buscando pessoas com filtros: {filters.model\_dump(exclude\_none=True)}")  
        results \= \[\]

        \# \--- Lógica de busca (simulada) \---  
        query\_regex \= None  
        if filters.query:  
            \# Regex simples e case-insensitive para busca em nome, email, telefone  
            query\_regex \= re.compile(re.escape(filters.query), re.IGNORECASE)

        for pid, data in fake\_pessoas\_db.items():  
            match \= True  
            \# Filtro por tipo  
            if filters.tipo and filters.tipo not in data.get("tipos", \[\]):  
                match \= False  
            \# Filtro por status ativo  
            if filters.is\_active is not None and data.get("is\_active") \!= filters.is\_active:  
                match \= False  
            \# Filtro por query (se os outros filtros passaram)  
            if match and query\_regex:  
                found\_in\_query \= False  
                if query\_regex.search(data.get("nome\_completo", "")): found\_in\_query \= True  
                if query\_regex.search(data.get("email", "")): found\_in\_query \= True  
                if query\_regex.search(data.get("telefone", "")): found\_in\_query \= True  
                if not found\_in\_query:  
                    match \= False

            if match:  
                results.append(PessoaRead(\*\*data))

        \# \--- Com Beanie \---  
        \# query\_conditions \= \[\]  
        \# if filters.tipo:  
        \#     query\_conditions.append(PessoaDocument.tipos \== filters.tipo)  
        \# if filters.is\_active is not None:  
        \#     query\_conditions.append(PessoaDocument.is\_active \== filters.is\_active)  
        \# if filters.query:  
        \#     regex\_filter \= {"$regex": filters.query, "$options": "i"}  
        \#     query\_conditions.append(  
        \#         {"$or": \[  
        \#             {"nome\_completo": regex\_filter},  
        \#             {"email": regex\_filter},  
        \#             {"telefone": regex\_filter}  
        \#         \]}  
        \#     )  
        \# final\_query \= {"$and": query\_conditions} if query\_conditions else {}  
        \# pessoa\_docs \= await PessoaDocument.find(final\_query).skip(skip).limit(limit).to\_list()  
        \# results \= \[PessoaRead.model\_validate(doc) for doc in pessoa\_docs\]

        logger.info(f"Busca encontrou {len(results)} perfis (antes da paginação). Limit={limit}, Skip={skip}")  
        \# Aplicar paginação na lista simulada  
        paginated\_results \= results\[skip : skip \+ limit\]  
        return paginated\_results

    async def calculate\_trust\_score(self, pessoa\_id: str) \-\> Optional\[PessoaScore\]:  
        """ Calcula ou recupera o score de confiabilidade. """  
        logger.debug(f"Serviço: Calculando score para pessoa ID: {pessoa\_id}")  
        pessoa\_data \= fake\_pessoas\_db.get(pessoa\_id)  
        if not pessoa\_data:  
            logger.warning(f"Pessoa ID '{pessoa\_id}' não encontrada para score.")  
            return None

        \# \--- Lógica de Cálculo (Heurística Simples) \---  
        \# Fatores:  
        \# \- Tempo de cadastro?  
        \# \- Histórico financeiro (inadimplência)? \- Requer integração  
        \# \- Histórico de entregas (devoluções)? \- Requer integração  
        \# \- Perfil completo?  
        \# \- Tipo de perfil? (Admin/Vendedor pode ter base maior?)

        score \= 0.5 \# Base  
        factors \= {"base": score}  
        now \= datetime.now(timezone.utc)

        \# Exemplo: Bônus por tempo de cadastro  
        created\_at \= pessoa\_data.get("created\_at")  
        if created\_at:  
            days\_since\_creation \= (now \- created\_at).days  
            time\_bonus \= min(0.2, (days\_since\_creation / 365\) \* 0.1) \# Max 0.2 após 2 anos  
            score \+= time\_bonus  
            factors\["tempo\_cadastro\_bonus"\] \= round(time\_bonus, 3\)

        \# Exemplo: Penalidade se inativo  
        if not pessoa\_data.get("is\_active", True):  
            score \-= 0.3  
            factors\["penalidade\_inativo"\] \= \-0.3

        \# Exemplo: Bônus/Penalidade por tipo  
        if TipoPessoa.ADMIN in pessoa\_data.get("tipos", \[\]):  
             score \= max(score, 0.8) \# Garante score alto para admin  
             factors\["ajuste\_tipo\_admin"\] \= score  
        elif TipoPessoa.CLIENTE in pessoa\_data.get("tipos", \[\]):  
             \# Placeholder: Buscaria inadimplência no Finance  
             \# inadimplente \= await IntegrationService().is\_inadimplente(pessoa\_id)  
             inadimplente \= False \# Simulação  
             if inadimplente:  
                  score \-= 0.4  
                  factors\["penalidade\_inadimplencia"\] \= \-0.4

        \# Normalizar score para ficar entre 0 e 1  
        final\_score \= max(0.0, min(1.0, score))  
        factors\["score\_bruto"\] \= round(score, 3\)

        \# Atualizar no DB (simulado)  
        pessoa\_data\["trust\_score"\] \= final\_score  
        pessoa\_data\["score\_last\_calculated"\] \= now  
        update\_timestamp(pessoa\_data) \# Atualiza updated\_at

        \# Com Beanie:  
        \# await PessoaDocument.find\_one(PessoaDocument.

\`\`\`python  
\# agentos-pessoas/services/pessoa\_service.py (continuação)  
\# \==========================================

    \# ... (continuação de calculate\_trust\_score)  
        \# Com Beanie:  
        \# await PessoaDocument.find\_one(PessoaDocument.id \== pessoa\_id).update(  
        \#     {"$set": {"trust\_score": final\_score, "score\_last\_calculated": now}}  
        \# )

        logger.info(f"Score calculado para ID {pessoa\_id}: {final\_score:.3f}")  
        return PessoaScore(  
            profile\_id=pessoa\_id,  
            score=final\_score,  
            last\_calculated=now,  
            factors=factors \# Inclui fatores para debug/transparência  
        )

    async def update\_pessoa(self, pessoa\_id: str, update\_data: Dict\[str, Any\], updater\_id: Optional\[str\] \= None) \-\> Optional\[PessoaRead\]:  
        """ Atualiza parcialmente um perfil existente. """  
        logger.debug(f"Serviço: Atualizando pessoa ID: {pessoa\_id} com dados: {update\_data}")  
        pessoa\_data \= fake\_pessoas\_db.get(pessoa\_id)  
        if not pessoa\_data:  
            logger.warning(f"Pessoa ID '{pessoa\_id}' não encontrada para atualização.")  
            return None

        \# Validação de email único se o email for alterado  
        if "email" in update\_data and update\_data\["email"\] \!= pessoa\_data.get("email"):  
            existing \= await self.get\_pessoa\_by\_email(update\_data\["email"\])  
            if existing and existing.id \!= pessoa\_id:  
                logger.warning(f"Tentativa de atualizar para email '{update\_data\['email'\]}' que já existe (ID: {existing.id}).")  
                raise ValueError(f"O email '{update\_data\['email'\]}' já está em uso por outro perfil.") \# Levanta erro p/ rota

        \# Aplicar atualizações (simulado)  
        now \= datetime.now(timezone.utc)  
        updated\_fields \= list(update\_data.keys())  
        for key, value in update\_data.items():  
            if key in pessoa\_data: \# Apenas atualiza campos existentes no modelo simulado  
                pessoa\_data\[key\] \= value

        pessoa\_data\["updated\_at"\] \= now  
        pessoa\_data\["updated\_by"\] \= updater\_id

        \# Com Beanie:  
        \# try:  
        \#     pessoa\_doc \= await PessoaDocument.get(pessoa\_id)  
        \#     if not pessoa\_doc: return None  
        \#  
        \#     \# Validação de email único antes de salvar  
        \#     if "email" in update\_data and update\_data\["email"\] \!= pessoa\_doc.email:  
        \#          existing \= await PessoaDocument.find\_one(PessoaDocument.email \== update\_data\["email"\])  
        \#          if existing and existing.id \!= pessoa\_doc.id:  
        \#              raise ValueError(f"O email '{update\_data\['email'\]}' já está em uso.")  
        \#  
        \#     update\_query \= {"$set": {\*\*update\_data, "updated\_at": now, "updated\_by": updater\_id}}  
        \#     await pessoa\_doc.update(update\_query)  
        \#     \# Recarregar para obter dados atualizados (ou usar find\_one\_and\_update)  
        \#     updated\_doc \= await PessoaDocument.get(pessoa\_id)  
        \#     logger.success(f"Perfil ID {pessoa\_id} atualizado com sucesso. Campos: {updated\_fields}")  
        \#     return PessoaRead.model\_validate(updated\_doc)  
        \# except Exception as e:  
        \#     logger.error(f"Erro do DB ao atualizar pessoa {pessoa\_id}: {e}")  
        \#     \# Pode ser um erro de validação do Beanie/Pydantic também  
        \#     raise \# Re-levanta para a rota tratar

        logger.success(f"Perfil ID {pessoa\_id} atualizado (simulado). Campos: {updated\_fields}")  
        return PessoaRead(\*\*pessoa\_data)

    async def deactivate\_pessoa(self, pessoa\_id: str, deactivator\_id: Optional\[str\] \= None) \-\> bool:  
        """ Marca um perfil como inativo (soft delete). """  
        logger.debug(f"Serviço: Desativando pessoa ID: {pessoa\_id}")  
        pessoa\_data \= fake\_pessoas\_db.get(pessoa\_id)  
        if not pessoa\_data:  
            logger.warning(f"Pessoa ID '{pessoa\_id}' não encontrada para desativação.")  
            return False

        if not pessoa\_data.get("is\_active", True):  
            logger.info(f"Perfil ID '{pessoa\_id}' já estava inativo.")  
            return True \# Já estava inativo, considera sucesso

        \# Aplicar desativação (simulado)  
        now \= datetime.now(timezone.utc)  
        pessoa\_data\["is\_active"\] \= False  
        pessoa\_data\["updated\_at"\] \= now  
        pessoa\_data\["updated\_by"\] \= deactivator\_id

        \# Com Beanie:  
        \# result \= await PessoaDocument.find\_one(PessoaDocument.id \== pessoa\_id).update(  
        \#     {"$set": {"is\_active": False, "updated\_at": now, "updated\_by": deactivator\_id}}  
        \# )  
        \# success \= result.modified\_count \> 0  
        \# if success:  
        \#     logger.success(f"Perfil ID {pessoa\_id} desativado com sucesso.")  
        \# else:  
        \#     \# Pode não ter encontrado ou já estava inativo  
        \#     existing \= await PessoaDocument.get(pessoa\_id)  
        \#     if not existing: return False \# Não encontrado  
        \#     if not existing.is\_active: return True \# Já inativo

        logger.success(f"Perfil ID {pessoa\_id} desativado (simulado).")  
        return True

    async def validate\_role(self, pessoa\_id: str, role\_name: str) \-\> Optional\[bool\]:  
        """ Verifica se um perfil existe, está ativo e possui a role especificada. """  
        logger.debug(f"Serviço: Validando role '{role\_name}' para pessoa ID: {pessoa\_id}")  
        pessoa\_data \= fake\_pessoas\_db.get(pessoa\_id)

        \# Com Beanie:  
        \# pessoa\_doc \= await PessoaDocument.get(pessoa\_id)  
        \# pessoa\_data \= pessoa\_doc.model\_dump() if pessoa\_doc else None

        if not pessoa\_data:  
            logger.warning(f"Perfil ID '{pessoa\_id}' não encontrado para validação de role.")  
            return None \# Retorna None para indicar perfil não encontrado

        is\_active \= pessoa\_data.get("is\_active", False)  
        has\_role \= False  
        try:  
            \# Tenta converter role\_name para o Enum TipoPessoa  
            required\_role\_enum \= TipoPessoa(role\_name.lower())  
            has\_role \= required\_role\_enum in pessoa\_data.get("tipos", \[\])  
        except ValueError:  
             logger.warning(f"Role '{role\_name}' inválida ou não reconhecida.")  
             has\_role \= False \# Role inválida

        result \= is\_active and has\_role  
        logger.info(f"Validação de role para ID {pessoa\_id}: Ativo={is\_active}, TemRole({role\_name})={has\_role} \-\> Resultado={result}")  
        return result

\`\`\`

\`\`\`python  
\# agentos-pessoas/services/integration\_service.py  
\# \===============================================  
\# (Serviço para encapsular chamadas a outros microsserviços)  
from typing import Optional  
from loguru import logger  
import httpx \# Usar um cliente HTTP configurado (pode vir de utils)

\# Importar schemas necessários  
from schemas.pessoa import PessoaFinanceiroResumo  
from schemas.base import Settings  
\# from utils.http\_client import http\_client, make\_internal\_request \# Idealmente viria de utils

\# Simulação do cliente HTTP  
class MockHTTPClient:  
    async def get(self, url, headers=None, params=None):  
        logger.debug(f"MOCK HTTP GET: {url} Headers: {headers} Params: {params}")  
        if "agentos-finance" in url and "/resumo-financeiro/" in url:  
            pessoa\_id \= url.split("/")\[-1\]  
            \# Simular resposta do Finance  
            if pessoa\_id \== "cliente-com-debito":  
                return httpx.Response(200, json={  
                    "profile\_id": pessoa\_id,  
                    "saldo\_devedor": 150.75,  
                    "limite\_credito": 500.0,  
                    "status\_financeiro": "Inadimplente",  
                    "last\_update": datetime.now(timezone.utc).isoformat()  
                })  
            elif pessoa\_id \== "cliente-sem-debito":  
                return httpx.Response(200, json={  
                    "profile\_id": pessoa\_id,  
                    "saldo\_devedor": 0.0,  
                    "limite\_credito": 1000.0,  
                    "status\_financeiro": "Regular",  
                    "last\_update": datetime.now(timezone.utc).isoformat()  
                })  
            else:  
                return httpx.Response(404, json={"msg": "Resumo financeiro não encontrado"})  
        return httpx.Response(404) \# Default not found

http\_client \= MockHTTPClient() \# Usar o mock para simulação

settings \= Settings()

class IntegrationService:  
    """ Lida com chamadas para outros serviços AgentOS. """

    async def get\_finance\_summary(self, pessoa\_id: str, trace\_id: Optional\[str\] \= None) \-\> Optional\[PessoaFinanceiroResumo\]:  
        """ Busca o resumo financeiro no serviço agentos-finance. """  
        if not settings.FINANCE\_SERVICE\_URL:  
            logger.error("URL do serviço Finance não configurada (FINANCE\_SERVICE\_URL).")  
            return None \# Ou levantar erro?

        endpoint \= f"/integrations/resumo-financeiro/{pessoa\_id}" \# Exemplo de endpoint no Finance  
        url \= f"{settings.FINANCE\_SERVICE\_URL}{endpoint}"  
        headers \= {"X-Trace-ID": trace\_id} if trace\_id else {}  
        \# Adicionar token S2S aqui: headers\["X-Service-Token"\] \= "..."

        try:  
            \# Com cliente real:  
            \# response \= await make\_internal\_request("GET", settings.FINANCE\_SERVICE\_URL, endpoint, trace\_id)  
            \# Usando mock:  
            response \= await http\_client.get(url, headers=headers)

            if response.status\_code \== 200:  
                data \= response.json()  
                logger.info(f"Resumo financeiro recebido para {pessoa\_id} do serviço Finance.")  
                return PessoaFinanceiroResumo(\*\*data)  
            elif response.status\_code \== 404:  
                logger.warning(f"Resumo financeiro não encontrado para {pessoa\_id} no serviço Finance.")  
                return None  
            else:  
                \# Logar erro HTTP vindo do outro serviço  
                logger.error(f"Erro ao buscar resumo financeiro para {pessoa\_id} de {url}. Status: {response.status\_code}, Response: {response.text}")  
                \# Levantar exceção para a rota tratar como 503 ou similar  
                raise HTTPException(status\_

\`\`\`python  
\# agentos-pessoas/services/integration\_service.py (continuação)  
\# \===============================================  
        except httpx.HTTPStatusError as e: \# Erro HTTP retornado pelo serviço Finance  
             logger.error(f"Erro HTTP {e.response.status\_code} ao chamar serviço Finance para {pessoa\_id}: {e.response.text}", extra={"trace\_id": trace\_id})  
             \# Re-lançar como HTTPException para a rota tratar  
             raise HTTPException(status\_code=e.response.status\_code, detail=f"Erro ao comunicar com o serviço Finance: {e.response.text}")  
        except httpx.RequestError as e: \# Erro de conexão/rede  
             logger.error(f"Erro de conexão ao chamar serviço Finance ({e.request.url}): {e}", extra={"trace\_id": trace\_id})  
             raise HTTPException(status\_code=status.HTTP\_503\_SERVICE\_UNAVAILABLE, detail="Serviço Finance indisponível no momento.")  
        except Exception as e:  
             logger.exception(f"Erro inesperado ao processar integração com Finance para {pessoa\_id}", extra={"trace\_id": trace\_id})  
             raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno durante integração.")

\`\`\`

\`\`\`python  
\# agentos-pessoas/services/simulated\_db.py  
\# \========================================  
\# Simulação de banco de dados em memória para desenvolvimento/teste  
from datetime import datetime, timezone, date  
from typing import Dict, Any  
import copy

\# \--- Banco de Dados Falso \---  
fake\_pessoas\_db: Dict\[str, Dict\[str, Any\]\] \= {  
    "admin-profile-id": {  
        "id": "admin-profile-id",  
        "nome\_completo": "Admin VoulezVous",  
        "email": "admin@voulezvous.com.br",  
        "telefone": "11999990000",  
        "tipos": \["admin", "system"\],  
        "is\_active": True,  
        "meta\_data": {"notes": "Usuário administrador principal."},  
        "created\_at": datetime(2023, 1, 1, 10, 0, 0, tzinfo=timezone.utc),  
        "updated\_at": datetime(2023, 1, 1, 10, 0, 0, tzinfo=timezone.utc),  
        "created\_by": "system\_init",  
        "updated\_by": "system\_init",  
        "trust\_score": 1.0,  
        "score\_last\_calculated": datetime(2023, 1, 1, 10, 0, 0, tzinfo=timezone.utc),  
    },  
    "vendedor-profile-id": {  
        "id": "vendedor-profile-id",  
        "nome\_completo": "Vendedor Um",  
        "email": "vendedor1@voulezvous.com.br",  
        "telefone": "11988881111",  
        "tipos": \["vendedor"\],  
        "is\_active": True,  
        "meta\_data": {},  
        "created\_at": datetime(2023, 5, 10, 9, 0, 0, tzinfo=timezone.utc),  
        "updated\_at": datetime(2023, 10, 15, 14, 30, 0, tzinfo=timezone.utc),  
        "created\_by": "admin-user-id",  
        "updated\_by": "admin-user-id",  
        "trust\_score": 0.8,  
        "score\_last\_calculated": datetime(2023, 10, 15, 14, 30, 0, tzinfo=timezone.utc),  
    },  
     "cliente-com-debito": {  
        "id": "cliente-com-debito",  
        "nome\_completo": "Cliente Devedor Exemplo",  
        "email": "devedor@email.com",  
        "telefone": "21977772222",  
        "tipos": \["cliente"\],  
        "is\_active": True,  
        "meta\_data": {"source": "importacao\_legacy"},  
        "created\_at": datetime(2023, 8, 20, 11, 0, 0, tzinfo=timezone.utc),  
        "updated\_at": datetime(2023, 11, 1, 8, 0, 0, tzinfo=timezone.utc),  
        "created\_by": "system\_import",  
        "updated\_by": "system\_finance\_update",  
        "trust\_score": 0.2, \# Score baixo devido a débito (simulado)  
        "score\_last\_calculated": datetime(2023, 11, 1, 8, 0, 0, tzinfo=timezone.utc),  
    },  
     "cliente-sem-debito": {  
        "id": "cliente-sem-debito",  
        "nome\_completo": "Cliente Bom Pagador",  
        "email": "cliente.feliz@email.com",  
        "telefone": "31966663333",  
        "tipos": \["cliente"\],  
        "is\_active": True,  
        "meta\_data": {},  
        "created\_at": datetime(2024, 1, 15, 15, 0, 0, tzinfo=timezone.utc),  
        "updated\_at": datetime(2024, 1, 15, 15, 0, 0, tzinfo=timezone.utc),  
        "created\_by": "vendedor-profile-id",  
        "updated\_by": "vendedor-profile-id",  
        "trust\_score": 0.9,  
        "score\_last\_calculated": datetime(2024, 1, 15, 15, 0, 0, tzinfo=timezone.utc),  
    },  
}

\# \--- Helpers para Simulação \---  
\_next\_id\_counter \= 1

def get\_next\_id() \-\> str:  
    """ Gera um ID incremental simples para simulação. """  
    global \_next\_id\_counter  
    new\_id \= f"simulated-id-{\_next\_id\_counter}"  
    \_next\_id\_counter \+= 1  
    return new\_id

def update\_timestamp(record: Dict\[str, Any\]):  
    """ Atualiza o campo updated\_at de um registro simulado. """  
    record\["updated\_at"\] \= datetime.now(timezone.utc)

def reset\_db():  
    """ Reseta o DB falso para testes (se necessário). """  
    global fake\_pessoas\_db, \_next\_id\_counter  
    \# Recria a partir de uma cópia profunda do estado inicial, se houver um  
    \# Ou simplesmente limpa e reinicia o contador  
    fake\_pessoas\_db \= {}  
    \_next\_id\_counter \= 1  
    print("Simulated DB reset.")

\`\`\`

\`\`\`python  
\# agentos-pessoas/utils/\_\_init\_\_.py  
\# \=================================  
\# Diretório para helpers específicos do serviço Pessoas.  
\# Pode conter validações complexas, formatadores, etc., que não se encaixam  
\# nos schemas ou serviços.  
\# Por enquanto, pode ficar vazio se não houver helpers específicos necessários.  
\`\`\`

\`\`\`python  
\# agentos-pessoas/logs/logger.py  
\# \==============================  
\# Este arquivo deve apenas importar e possivelmente re-exportar  
\# o logger configurado centralmente.

\# Assume que existe uma lib compartilhada 'shared\_utils' ou similar  
\# from shared\_utils.logging import logger  
\# from loguru import logger \# Ou importa diretamente se configurado globalmente

\# Placeholder se não houver lib compartilhada ainda:  
from loguru import logger  
import sys

\# Configuração mínima para evitar erros se não configurado externamente  
\# Em produção, esta configuração seria ignorada pela central.  
logger.remove()  
logger.add(sys.stderr, level="DEBUG", format="{time} {level} {message}")  
logger.info("Logger (placeholder) inicializado para agentos-pessoas.")

\# Exporta o logger para uso no serviço  
\_\_all\_\_ \= \["logger"\]  
\`\`\`

\`\`\`text  
\# agentos-pessoas/requirements.txt  
\# \================================  
\# As dependências base (FastAPI, Uvicorn, Loguru, Pydantic, Pydantic-Settings)  
\# são assumidas como fornecidas pelo ambiente base ou Dockerfile.  
\# Listar apenas as dependências \*específicas\* ou \*adicionais\* para este serviço.

\# Para validação de EmailStr em Pydantic (se não estiver no base)  
email-validator\>=2.0.0,\<3.0.0

\# Para MongoDB com Beanie (se usar a implementação Beanie)  
\# beanie\>=1.20.0,\<2.0.0  
\# motor\>=3.0.0,\<4.0.0  
\# pymongo\>=4.0.0,\<5.0.0 \# Dependência do Motor

\# Se precisar de manipulação avançada de datas/timezone (além do datetime padrão)  
\# python-dateutil\>=2.8.0,\<3.0.0

\# Se precisar de HTTP Client (httpx), mas NÃO deve ser listado aqui se for da lib compartilhada.  
\# httpx\>=0.25.0,\<0.28.0

\# NOTA: Mantenha esta lista o mais enxuta possível,  
\#       dependendo do que é fornecido pelo ambiente/base.  
\`\`\`

\---

Engenheira, o serviço \`agentos-pessoas\` foi gerado. Ele inclui:

\*   \`main.py\`: Configuração do FastAPI, middlewares essenciais (log, trace\_id) e roteadores.  
\*   \`routes/\`: Endpoints para CRUD de pessoas, busca, score e resumo financeiro, com autenticação baseada em roles (simulada). Rota de integração interna.  
\*   \`schemas/\`: Modelos Pydantic para criação, leitura, atualização, filtros e respostas específicas (Score, Resumo Financeiro).  
\*   \`models/\`: Estrutura para modelos de banco de dados (exemplo Beanie comentado).  
\*   \`services/\`: Lógica de negócio desacoplada das rotas, incluindo validações, cálculo de score (simulado) e integração com outros serviços (simulada). Inclui DB simulado.  
\*   \`utils/\`: Diretório preparado para helpers específicos.  
\*   \`logs/logger.py\`: Importa o logger padrão (com fallback simples).  
\*   \`requirements.txt\`: Lista dependências específicas (ex: \`email-validator\`).

A implementação do banco de dados e a integração real com Auth e outros serviços são os próximos passos lógicos após esta estrutura base.

Posso prosseguir com a geração do \`agentos-office\`?

Perfeito. Vamos gerar o microsserviço \`agentos-office\`.

\---

\#\#\# 2\. \`agentos-office\`

\*\*Função:\*\* Gestão física e de turnos no escritório  
\*\*Database:\*\* MongoDB (adequado para logs de eventos como turnos e check-ins)

\`\`\`python  
\# agentos-office/main.py  
\# \======================  
from fastapi import FastAPI, Request, Depends  
from fastapi.middleware.cors import CORSMiddleware  
from loguru import logger \# Importa o logger padrão compartilhado  
import time  
import uuid

\# Assume que get\_current\_user e User vêm de um módulo de autenticação compartilhado  
\# from shared\_auth import get\_current\_user, User \# Exemplo

\# Importar Roteadores  
from routes import turno\_routes, presenca\_routes

\# Importar Configurações  
from schemas.base import Settings

settings \= Settings()

\# \--- Configuração do Logger (Feita externamente) \---  
logger.info(f"Iniciando serviço: {settings.APP\_NAME}")

\# \--- App FastAPI \---  
app \= FastAPI(  
    title=settings.APP\_NAME,  
    description="Serviço para gestão de turnos e presença no escritório AgentOS.",  
    version="1.0.0",  
)

\# \--- Middlewares Essenciais \---  
\# CORS  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=settings.CORS\_ORIGINS.split(",") if settings.CORS\_ORIGINS else \["\*"\],  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# Middleware para Log e Trace ID (Reutilizado)  
@app.middleware("http")  
async def log\_requests(request: Request, call\_next):  
    trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
    request.state.trace\_id \= trace\_id

    with logger.contextualize(trace\_id=trace\_id):  
        start\_time \= time.time()  
        logger.info(f"--\> {request.method} {request.url.path}")

        try:  
            response \= await call\_next(request)  
            process\_time \= time.time() \- start\_time  
            response.headers\["X-Trace-ID"\] \= trace\_id  
            logger.info(  
                f"\<-- {request.method} {request.url.path} Status={response.status\_code} Tempo={process\_time:.4f}s"  
            )  
            return response  
        except Exception as e:  
            logger.exception(f"\<-- {request.method} {request.url.path} Erro não tratado\!")  
            raise e

\# \--- Roteadores \---  
app.include\_router(turno\_routes.router, prefix="/v1", tags=\["Turnos"\])  
app.include\_router(presenca\_routes.router, prefix="/v1", tags=\["Presença"\])

\# \--- Rotas Base \---  
@app.get("/", tags=\["Health Check"\])  
async def read\_root():  
    logger.info("Health check acessado.")  
    return {"status": "ok", "service": settings.APP\_NAME, "version": app.version}

\# \--- Eventos Startup/Shutdown \---  
@app.on\_event("startup")  
async def startup\_event():  
    logger.info("Executando evento de startup...")  
    \# Conectar ao DB  
    \# from models.database import init\_db  
    \# await init\_db()  
    logger.info("Conexão com o banco de dados (simulada) estabelecida.")  
    logger.info(f"{settings.APP\_NAME} iniciado e pronto.")

@app.on\_event("shutdown")  
async def shutdown\_event():  
    logger.info("Executando evento de shutdown...")  
    logger.info(f"{settings.APP\_NAME} encerrado.")

\# Para execução local (ex: uvicorn main:app \--reload \--port 8002\)  
\# if \_\_name\_\_ \== "\_\_main\_\_":  
\#     import uvicorn  
\#     uvicorn.run(app, host="0.0.0.0", port=settings.PORT)  
\`\`\`

\`\`\`python  
\# agentos-office/routes/turno\_routes.py  
\# \=====================================  
from typing import List  
from fastapi import APIRouter, Depends, HTTPException, status, Request

\# Assume User e get\_current\_user vêm da lib compartilhada  
\# from shared\_auth import User, get\_current\_user, require\_role  
\# Placeholder:  
from schemas.auth import User, get\_current\_user, require\_role

from schemas.turno import TurnoRead, TurnoCreateResponse, TurnoEndPayload \# Schemas específicos  
from schemas.base import MsgDetail  
from services.turno\_service import TurnoService  
from loguru import logger

router \= APIRouter(prefix="/turnos", tags=\["Turnos"\])

\# \--- Dependências \---  
def get\_turno\_service():  
    return TurnoService()

\# \--- Endpoints \---

@router.post(  
    "/start",  
    response\_model=TurnoCreateResponse, \# Retorna o ID do turno iniciado  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Iniciar um novo turno para o usuário logado",  
    \# Define quais roles podem iniciar turno  
    dependencies=\[Depends(require\_role(\["estafeta", "vendedor", "revendedor", "interno", "admin"\]))\],  
)  
async def start\_turno(  
    request: Request,  
    service: TurnoService \= Depends(get\_turno\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Registra o início de um turno para o usuário autenticado.  
    Impede o início se já houver um turno ativo para o mesmo usuário.  
    O \`profile\_id\` é obtido do \`current\_user\`.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    if not profile\_id:  
        logger.warning(f"Tentativa de iniciar turno sem profile\_id para usuário {current\_user.id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Usuário autenticado não possui ID de perfil associado.")

    logger.info(f"Usuário '{current\_user.username}' (Profile: {profile\_id}) iniciando turno.", extra={"trace\_id": trace\_id})  
    try:  
        turno\_id \= await service.start\_shift(profile\_id=profile\_id, user\_id=current\_user.id)  
        if turno\_id is None:  
             \# Serviço retorna None se já existe turno ativo  
             raise HTTPException(status\_code=status.HTTP\_409\_CONFLICT, detail="Já existe um turno ativo para este usuário.")  
        return TurnoCreateResponse(turno\_id=turno\_id)  
    except Exception as e:  
        logger.exception(f"Erro ao iniciar turno para profile {profile\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao iniciar turno.")

@router.post(  
    "/end",  
    response\_model=TurnoRead, \# Retorna o turno finalizado  
    summary="Finalizar o turno ativo do usuário logado",  
    responses={  
        404: {"model": MsgDetail, "description": "Nenhum turno ativo encontrado para finalizar."},  
        400: {"model": MsgDetail, "description": "Erro ao finalizar turno."},  
    },  
    dependencies=\[Depends(require\_role(\["estafeta", "vendedor", "revendedor", "interno", "admin"\]))\],  
)  
async def end\_turno(  
    payload: Optional\[TurnoEndPayload\] \= None, \# Permite adicionar notas ao finalizar  
    request: Request \= None,  
    service: TurnoService \= Depends(get\_turno\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Registra o fim do turno atualmente ativo para o usuário autenticado.  
    Permite adicionar notas opcionais no momento da finalização.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    if not profile\_id:  
        logger.warning(f"Tentativa de finalizar turno sem profile\_id para usuário {current\_user.id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Usuário autenticado não possui ID de perfil associado.")

    notes \= payload.notes if payload else None  
    logger.info(f"Usuário '{current\_user.username}' (Profile: {profile\_id}) finalizando turno. Notas: {notes}", extra={"trace\_id": trace\_id})  
    try:  
        ended\_turno \= await service.end\_shift(profile\_id=profile\_id, notes=notes)  
        if ended\_turno is None:  
             raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Nenhum turno ativo encontrado para este usuário.")  
        return ended\_turno  
    except ValueError as ve: \# Erros específicos do serviço  
         logger.warning(f"Erro ao finalizar turno para profile {profile\_id}: {ve}", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception(f"Erro ao finalizar turno para profile {profile\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao finalizar turno.")

@router.get(  
    "/{user\_profile\_id}",  
    response\_model=List\[TurnoRead\],  
    summary="Listar turnos de um usuário específico",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "interno"\]))\], \# Apenas gestão/admin podem ver turnos de outros  
)  
async def list\_turnos\_by\_user(  
    user\_profile\_id: str,  
    request: Request,  
    \# Adicionar filtros de data se necessário  
    \# start\_date: Optional\[date\] \= None,  
    \# end\_date: Optional\[date\] \= None,  
    skip: int \= 0,  
    limit: int \= 100,  
    service: TurnoService \= Depends(get\_turno\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Lista os registros de turno para um \`profile\_id\` específico.  
    Requer permissão de administrador ou gestão.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Usuário '{current\_user.username}' listando turnos para profile\_id: {user\_profile\_id}", extra={"trace\_id": trace\_id})  
    turnos \= await service.get\_shifts\_by\_profile(profile\_id=user\_profile\_id, skip=skip, limit=limit)  
    return turnos

@router.get(  
    "/my/list",  
    response\_model=List\[TurnoRead\],  
    summary="Listar meus próprios turnos",  
    dependencies=\[Depends(require\_role(\["estafeta", "vendedor", "revendedor", "interno", "admin"\]))\],  
)  
async def list\_my\_turnos(  
    request: Request,  
    skip: int \= 0,  
    limit: int \= 50,  
    service: TurnoService \= Depends(get\_turno\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """ Lista os últimos turnos registrados pelo usuário autenticado. """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Usuário autenticado não possui ID de perfil associado.")

    logger.info(f"Usuário '{current\_user.username}' listando seus próprios turnos (Profile: {profile\_id}).", extra={"trace\_id": trace\_id})  
    turnos \= await service.get\_shifts\_by\_profile(profile\_id=profile\_id, skip=skip, limit=limit)  
    return turnos  
\`\`\`

\`\`\`python  
\# agentos-office/routes/presenca\_routes.py  
\# \========================================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request, Body  
from datetime import date

\# Assume User e get\_current\_user vêm da lib compartilhada  
\# from shared\_auth import User, get\_current\_user, require\_role, require\_service\_token \# Token para trigger  
\# Placeholder:  
from schemas.auth import User, get\_current\_user, require\_role

from schemas.presenca import (  
    CheckInCreate, CheckInRead, LocationData, PresencaDiariaReport,  
    TriggerPayload, TriggerResponse  
)  
from schemas.base import MsgDetail  
from services.presenca\_service import PresencaService  
from loguru import logger

router \= APIRouter(prefix="/presenca", tags=\["Presença"\])

\# \--- Dependências \---  
def get\_presenca\_service():  
    return PresencaService()

\# \--- Endpoints \---

\# POST /check-in e /check-out podem ser unificados se o payload indicar o tipo,  
\# mas separar pode ser mais claro para o front-end/usuário.

@router.post(  
    "/check-in",  
    response\_model=CheckInRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Registrar um check-in manual",  
    dependencies=\[Depends(require\_role(\["estafeta", "vendedor", "revendedor", "interno", "admin"\]))\],  
)  
async def register\_check\_in(  
    checkin\_data: CheckInCreate, \# Payload pode incluir localização, notas  
    request: Request,  
    service: PresencaService \= Depends(get\_presenca\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Registra um evento de check-in para o usuário logado.  
    Pode incluir dados de localização (mock ou real) e notas.  
    O \`profile\_id\` é obtido do \`current\_user\`.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Usuário autenticado não possui ID de perfil associado.")

    logger.info(f"Usuário '{current\_user.username}' (Profile: {profile\_id}) registrando CHECK-IN. Dados: {checkin\_data.model\_dump()}", extra={"trace\_id": trace\_id})  
    try:  
        new\_checkin \= await service.register\_event(  
            profile\_id=profile\_id,  
            event\_type="check-in",  
            location=checkin\_data.location,  
            notes=checkin\_data.notes,  
            trigger\_source="manual" \# Indica que foi via API/App  
        )  
        return new\_checkin  
    except Exception as e:  
        logger.exception(f"Erro ao registrar check-in para profile {profile\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao registrar check-in.")

@router.post(  
    "/check-out",  
    response\_model=CheckInRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Registrar um check-out manual",  
    dependencies=\[Depends(require\_role(\["estafeta", "vendedor", "revendedor", "interno", "admin"\]))\],  
)  
async def register\_check\_out(  
    checkout\_data: CheckInCreate, \# Reutiliza schema, mas o tipo é implícito  
    request: Request,  
    service: PresencaService \= Depends(get\_presenca\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Registra um evento de check-out para o usuário logado.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Usuário autenticado não possui ID de perfil associado.")

    logger.info(f"Usuário '{current\_user.username}' (Profile: {profile\_id}) registrando CHECK-OUT. Dados: {checkout\_data.model\_dump()}", extra={"trace\_id": trace\_id})  
    try:  
        new\_checkout \= await service.register\_event(  
            profile\_id=profile\_id,  
            event\_type="check-out",  
            location=checkout\_data.location,  
            notes=checkout\_data.notes,  
            trigger\_source="manual"  
        )  
        return new\_checkout  
    except Exception as e:  
        logger.exception(f"Erro ao registrar check-out para profile {profile\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao registrar check-out.")

@router.post(  
    "/trigger",  
    response\_model=TriggerResponse,  
    status\_code=status.HTTP\_202\_ACCEPTED, \# Aceito para processamento assíncrono  
    summary="\[Interno\] Receber gatilho de presença (VOX, Sensor, RFID)",  
    \# dependencies=\[Depends(require\_service\_token)\], \# Autenticação S2S  
)  
async def handle\_presence\_trigger(  
    payload: TriggerPayload, \# Payload genérico do gatilho  
    request: Request,  
    service: PresencaService \= Depends(get\_presenca\_service),  
    \# Sem current\_user aqui, a autenticação é via token de serviço/API Key  
):  
    """  
    Endpoint para sistemas externos (VOX, sensores) notificarem eventos de presença.  
    Requer autenticação de serviço confiável (ex: API Key, token S2S).  
    O processamento pode ser assíncrono.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Recebido gatilho de presença via '{payload.source}'. Evento: {payload.event\_type}. Dados: {payload.data}", extra={"trace\_id": trace\_id})

    \# Validação básica do payload (feita pelos schemas Pydantic)  
    if not payload.profile\_id\_associated: \# Precisa saber a quem associar o evento  
        logger.warning("Gatilho de presença recebido sem ID de perfil associado.", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="ID do perfil associado é obrigatório no gatilho.")

    try:  
        \# O serviço interpretará o event\_type e data para registrar check-in/out  
        event\_id \= await service.handle\_trigger(payload, trace\_id=trace\_id)

        if event\_id:  
             msg \= f"Gatilho de {payload.source} processado com sucesso. Evento ID: {event\_id}"  
             logger.success(msg, extra={"trace\_id": trace\_id})  
             return TriggerResponse(status="received", message=msg, event\_id=event\_id)  
        else:  
             msg \= f"Gatilho de {payload.source} recebido, mas não resultou em novo evento (ex: duplicado, inválido)."  
             logger.warning(msg, extra={"trace\_id": trace\_id})  
             return TriggerResponse(status="ignored", message=msg)

    except ValueError as ve: \# Erro na interpretação do trigger pelo serviço  
         logger.warning(f"Erro ao processar gatilho de presença: {ve}", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception("Erro inesperado ao processar gatilho de presença.", extra={"trace\_id": trace\_id})  
        \# Retorna 202 mesmo em erro interno para não bloquear o chamador,  
        \# mas loga o erro para investigação. Poderia retornar 500 também.  
        return TriggerResponse(status="error", message="Erro interno ao processar o gatilho.")

@router.get(  
    "/{dia}",  
    response\_model=PresencaDiariaReport,  
    summary="Obter relatório de presença consolidado para um dia",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "interno"\]))\], \# Gestão/Admin  
)  
async def get\_relatorio\_presenca\_diaria(  
    dia: date, \# FastAPI converte automaticamente YYYY-MM-DD para date  
    request: Request,  
    \# Adicionar filtros opcionais? (ex: sede, departamento)  
    \# sede: Optional\[str\] \= None,  
    service: PresencaService \= Depends(get\_presenca\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Gera e retorna um relatório consolidado de presença (check-ins, check-outs, turnos)  
    para todos os usuários relevantes no dia especificado.  
    Requer permissão de administrador ou gestão.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Usuário '{current\_user.username}' solicitando relatório de presença para o dia: {dia}", extra={"trace\_id": trace\_id})  
    try:  
        report \= await service.generate\_daily\_presence\_report(report\_date=dia, trace\_id=trace\_id)  
        return report  
    except Exception as e:  
        logger.exception(f"Erro ao gerar relatório de presença para {dia}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao gerar relatório de presença.")

\`\`\`

\`\`\`python  
\# agentos-office/schemas/turno.py  
\# \===============================  
from typing import Optional  
from pydantic import BaseModel, Field  
from datetime import datetime

class TurnoBase(BaseModel):  
    """ Campos base de um registro de turno. """  
    profile\_id: str \= Field(..., description="ID do perfil (Pessoas) associado ao turno.")  
    user\_id: Optional\[str\] \= Field(None, description="ID do usuário (Auth) que iniciou/finalizou.") \# Para auditoria  
    start\_time: datetime \= Field(..., description="Timestamp exato do início do turno.")  
    end\_time: Optional\[datetime\] \= Field(None, description="Timestamp exato do fim do turno (se finalizado).")  
    duration\_minutes: Optional\[float\] \= Field(None, description="Duração calculada em minutos (após finalizar).")  
    notes: Optional\[str\] \= Field(None, max\_length=500, description="Notas adicionais sobre o turno.")

class TurnoRead(TurnoBase):  
    """ Schema para leitura de um turno completo. """  
    id: str \= Field(..., description="ID único do registro de turno (ex: MongoDB ObjectId).")  
    \# Se usar Beanie/Mongo:  
    \# id: str \= Field(..., alias="\_id")

    is\_active: bool \= Field(..., description="True se o turno ainda está em andamento (end\_time is None).")  
    created\_at: datetime

    class Config:  
        orm\_mode \= True  
        \# populate\_by\_name \= True \# Se usar alias \_id

class TurnoCreateResponse(BaseModel):  
    """ Resposta ao iniciar um turno com sucesso. """  
    turno\_id: str \= Field(..., description="ID do turno recém-criado.")

class TurnoEndPayload(BaseModel):  
    """ Payload opcional para finalizar um turno. """  
    notes: Optional\[str\] \= Field(None, max\_length=500, description="Notas a serem adicionadas ao finalizar.")  
\`\`\`

\`\`\`python  
\# agentos-office/schemas/presenca.py  
\# \==================================  
from typing import Optional, List, Dict, Any, Literal  
from pydantic import BaseModel, Field, validator  
from datetime import datetime, date, time

class LocationData(BaseModel):  
    """ Schema para dados de localização. """  
    latitude: Optional\[float\] \= None  
    longitude: Optional\[float\] \= None  
    accuracy: Optional\[float\] \= Field(None, description="Precisão em metros.")  
    source: Optional\[str\] \= Field(None, description="Origem da localização (ex: 'gps', 'network', 'sensor', 'mock').")

class CheckInBase(BaseModel):  
    """ Campos base de um evento de check-in/out. """  
    profile\_id: str \= Field(..., description="ID do perfil (Pessoas) associado.")  
    event\_type: Literal\["check-in", "check-out"\] \= Field(..., description="Tipo do evento.")  
    timestamp: datetime \= Field(..., description="Timestamp exato do evento.")  
    location: Optional\[LocationData\] \= Field(None, description="Localização no momento do evento.")  
    trigger\_source: Optional\[str\] \= Field(None, description="Origem do evento (ex: 'manual', 'vox', 'sensor:rfid-entrada', 'api').")  
    trigger\_details: Optional\[Dict\[str, Any\]\] \= Field(None, description="Dados adicionais do gatilho.")  
    notes: Optional\[str\] \= Field(None, max\_length=255, description="Notas adicionais.")

class CheckInCreate(BaseModel):  
    """ Schema para registrar check-in/out manualmente. """  
    \# profile\_id vem do usuário logado  
    \# event\_type é implícito pela rota (/check-in ou /check-out)  
    location: Optional\[LocationData\] \= None  
    notes: Optional\[str\] \= None

class CheckInRead(CheckInBase):  
    """ Schema para leitura de um registro de check-in/out. """  
    id: str \= Field(..., description="ID único do registro (ex: MongoDB ObjectId).")  
    \# id: str \= Field(..., alias="\_id")  
    created\_at: datetime \# Timestamp de quando o registro foi criado no sistema

    class Config:  
        orm\_mode \= True  
        \# populate\_by\_name \= True

class CheckInFilter(BaseModel):  
    """ Schema para filtros de busca de check-ins. """  
    profile\_id: Optional\[str\] \= None  
    event\_type: Optional\[Literal\["check-in", "check-out"\]\] \= None  
    start\_datetime: Optional\[datetime\] \= None  
    end\_datetime: Optional\[datetime\] \= None  
    trigger\_source: Optional\[str\] \= None

\# \--- Schemas para Relatório de Presença \---

class PresencaItem(BaseModel):  
    """ Representa a presença de um usuário no relatório diário. """  
    profile\_id: str  
    nome\_completo: Optional\[str\] \= Field(None, description="Nome obtido do serviço Pessoas.")  
    roles: Optional\[List\[str\]\] \= Field(None, description="Roles obtidas do serviço Pessoas.")  
    primeiro\_check\_in: Optional\[time\] \= None  
    ultimo\_check\_out: Optional\[time\] \= None  
    turno\_inicio\_planejado: Optional\[time\] \= Field(None, description="Início do turno planejado na escala (se houver).")  
    turno\_fim\_planejado: Optional\[time\] \= Field(None, description="Fim do turno planejado na escala (se houver).")  
    turno\_inicio\_real: Optional\[time\] \= Field(None, description="Início real do turno registrado.")  
    turno\_fim\_real: Optional\[time\] \= Field(None, description="Fim real do turno registrado.")  
    duracao\_turno\_real\_min: Optional\[float\] \= Field(None, description="Duração do turno real em minutos.")  
    presente: bool \= Field(False, description="Indica se houve alguma atividade (check-in ou turno) no dia.")  
    observacoes: List\[str\] \= Field(\[\], description="Compilado de notas relevantes do dia.")

class PresencaDiariaReport(BaseModel):  
    """ Schema para o relatório diário completo. """  
    data\_relatorio: date  
    gerado\_em: datetime  
    \# filtros\_aplicados: Optional\[Dict\[str, Any\]\] \= None \# Ex: sede  
    usuarios: List\[PresencaItem\]

\# \--- Schemas para Gatilhos (Triggers) \---

class TriggerPayload(BaseModel):  
    """ Payload genérico esperado de um gatilho externo (VOX, Sensor). """  
    source: str \= Field(..., description="Identificador da origem do gatilho (ex: 'vox-sala-reuniao', 'sensor-porta-entrada', 'rfid-catraca-1').")  
    event\_type: str \= Field(..., description="Tipo de evento detectado (ex: 'user\_entered', 'user\_exited', 'presence\_detected', 'voice\_command:checkin').")  
    timestamp: Optional\[datetime\] \= Field(default\_factory=lambda: datetime.now(timezone.utc), description="Timestamp do evento (se não informado, usa o atual).")  
    profile\_id\_associated: Optional\[str\] \= Field(None, description="ID do perfil (Pessoas) associado ao evento, se identificado pela origem.")  
    location\_associated: Optional\[LocationData\] \= Field(None, description="Localização associada ao sensor/evento.")  
    data: Optional\[Dict\[str, Any\]\] \= Field({}, description="Dados brutos ou adicionais específicos do gatilho.")

class TriggerResponse(BaseModel):  
    """ Resposta ao receber um gatilho. """  
    status: Literal\["received", "ignored", "error"\]  
    message: str  
    event\_id: Optional\[str\] \= Field(None, description="ID do evento de CheckIn/Out criado, se aplicável.")  
\`\`\`

\`\`\`python  
\# agentos-office/schemas/base.py  
\# \==============================  
from pydantic import BaseModel, Field  
from pydantic\_settings import BaseSettings, SettingsConfigDict  
from typing import Optional

class MsgDetail(BaseModel):  
    msg: str \= Field(..., description="Mensagem descritiva.")

class Settings(BaseSettings):  
    APP\_NAME: str \= "AgentOS Office"  
    LOG\_LEVEL: str \= "INFO"  
    PORT: int \= 8002

    MONGO\_URL: str \= "mongodb://localhost:27017"  
    MONGO\_DB\_NAME: str \= "agentos\_office\_db"

    \# URLs de outros serviços  
    PESSOAS\_SERVICE\_URL: Optional\[str\] \= "http://localhost:8001/v1" \# URL base do agentos-pessoas

    \# Configs de Auth (herdadas/configuradas externamente)  
    \# JWT\_SECRET: str \= "..."

    CORS\_ORIGINS: Optional\[str\] \= "\*"

    model\_config \= SettingsConfigDict(env\_file='.env', env\_file\_encoding='utf-8', extra='ignore')

\`\`\`

\`\`\`python  
\# agentos-office/schemas/auth.py (Placeholder Simulado)  
\# \================================  
\# Copiado do agentos-pessoas para simular a dependência  
from pydantic import BaseModel  
from typing import List, Optional  
from fastapi import Request, HTTPException, status, Depends

class User(BaseModel):  
    id: str  
    username: str  
    email: Optional\[str\] \= None  
    roles: List\[str\] \= \[\]  
    is\_active: bool \= True  
    profile\_id: Optional\[str\] \= None \# Essencial para este serviço

async def get\_current\_user(request: Request) \-\> User:  
    auth\_header \= request.headers.get("Authorization")  
    if auth\_header \== "Bearer admin-token":  
        return User(id="admin-user-id", username="admin", roles=\["admin", "system"\], profile\_id="admin-profile-id")  
    elif auth\_header \== "Bearer vendedor-token":  
        return User(id="vendedor-user-id", username="vendedor1", roles=\["vendedor"\], profile\_id="vendedor-profile-id")  
    elif auth\_header \== "Bearer estafeta-token":  
        return User(id="estafeta-user-id", username="estafeta1", roles=\["estafeta"\], profile\_id="estafeta-123")  
    elif auth\_header \== "Bearer interno-token":  
        return User(id="interno-user-id", username="interno1", roles=\["interno"\], profile\_id="interno-abc")  
    elif auth\_header \== "Bearer system-token":  
        return User(id="system-internal", username="system", roles=\["system"\])  
    else:  
        raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Not authenticated (simulated)")

def require\_role(required\_roles: List\[str\]):  
    async def role\_checker(current\_user: User \= Depends(get\_current\_user)):  
        user\_roles \= set(current\_user.roles)  
        required \= set(required\_roles)  
        if not required.intersection(user\_roles):  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Acesso negado. Requer uma das roles: {', '.join(required\_roles)}",  
            )  
    return role\_checker

\# Simulação de token S2S (simplista)  
\# async def require\_service\_token(request: Request):  
\#     token \= request.headers.get("X-Service-Token")  
\#     if token \!= "VALID-SERVICE-KEY-OFFICE": \# Chave secreta hardcoded (NÃO FAZER EM PROD)  
\#         raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Token de serviço inválido ou ausente")

\`\`\`

\`\`\`python  
\# agentos-office/models/database.py (Placeholder)  
\# \===============================================  
\# (Mesma estrutura de placeholder do agentos-pessoas)  
\# from motor.motor\_asyncio import AsyncIOMotorClient  
\# from beanie import init\_beanie  
\# from schemas.base import Settings  
\# from loguru import logger

\# from models.turno\_model import TurnoDocument  
\# from models.checkin\_model import CheckInDocument

\# settings \= Settings()

\# async def init\_db():  
\#     logger.info(f"Conectando ao MongoDB: {settings.MONGO\_URL} DB: {settings.MONGO\_DB\_NAME}")  
\#     try:  
\#         client \= AsyncIOMotorClient(settings.MONGO\_URL)  
\#         await client.admin.command('ping')  
\#         await init\_beanie(  
\#             database=client\[settings.MONGO\_DB\_NAME\],  
\#             document\_models=\[  
\#                 TurnoDocument,  
\#                 CheckInDocument,  
\#             \]  
\#         )  
\#         logger.success("Conexão com Beanie/MongoDB estabelecida.")  
\#     except Exception as e:  
\#         logger.exception(f"Falha ao conectar/inicializar o banco de dados: {e}")  
\#         raise RuntimeError("Não foi possível inicializar o banco de dados.") from e

\`\`\`

\`\`\`python  
\# agentos-office/models/turno\_model.py (Placeholder Beanie)  
\# \========================================================  
\# from beanie import Document, Indexed  
\# from pydantic import Field  
\# from typing import Optional  
\# from datetime import datetime

\# class TurnoDocument(Document):  
\#     profile\_id: Indexed(str)  
\#     user\_id: Optional\[str\] \= None \# Auditoria  
\#     start\_time: datetime  
\#     end\_time: Optional\[datetime\] \= Field(None, index=True) \# Index para buscar turnos ativos  
\#     duration\_minutes: Optional\[float\] \= None  
\#     notes: Optional\[str\] \= Field(None, max\_length=500)  
\#     created\_at: datetime \= Field(default\_factory=datetime.utcnow)

\#     class Settings:  
\#         name \= "turnos"  
\#         indexes \= \[  
\#             \[("profile\_id", 1), ("start\_time", \-1)\], \# Índice composto para buscar turnos de um usuário  
\#         \]  
\`\`\`

\`\`\`python  
\# agentos-office/models/checkin\_model.py (Placeholder Beanie)  
\# \==========================================================  
\# from beanie import Document, Indexed, Link \# Link se referenciar TurnoDocument  
\# from pydantic import Field  
\# from typing import Optional, Dict, Any, Literal  
\# from datetime import datetime  
\# from schemas.presenca import LocationData \# Reusa schema

\# class CheckInDocument(Document):  
\#     profile\_id: Indexed(str)  
\#     event\_type: Literal\["check-in", "check-out"\]  
\#     timestamp: Indexed(datetime) \# Index para buscas por data/hora  
\#     location: Optional\[LocationData\] \= None  
\#     trigger\_source: Optional\[str\] \= Field(None, index=True) \# Index para filtrar por origem  
\#     trigger\_details: Optional\[Dict\[str, Any\]\] \= None  
\#     notes: Optional\[str\] \= Field(None, max\_length=255)  
\#     created\_at: datetime \= Field(default\_factory=datetime.utcnow)  
\#     \# turno\_ref: Optional\[Link\[TurnoDocument\]\] \= None \# Opcional: linkar ao turno ativo no momento

\#     class Settings:  
\#         name \= "checkins"  
\#         indexes \= \[  
\#             \[("profile\_id", 1), ("timestamp", \-1)\], \# Índice composto  
\#         \]  
\`\`\`

\`\`\`python  
\# agentos-office/services/turno\_service.py  
\# \========================================  
from typing import List, Optional  
from datetime import datetime, timezone  
from loguru import logger

from schemas.turno import TurnoRead  
\# from models.turno\_model import TurnoDocument \# Beanie  
\# Simulação:  
from .simulated\_db import fake\_turnos\_db, get\_next\_id, update\_timestamp

class TurnoService:  
    """ Lógica de negócios para gerenciamento de turnos. """

    async def find\_active\_shift(self, profile\_id: str) \-\> Optional\[dict\]:  
        """ Encontra um turno ativo para o profile\_id (simulado). """  
        for turno\_id, turno\_data in fake\_turnos\_db.items():  
            if turno\_data.get("profile\_id") \== profile\_id and turno\_data.get("end\_time") is None:  
                return turno\_data  
        return None  
        \# Com Beanie:  
        \# return await TurnoDocument.find\_one(  
        \#     TurnoDocument.profile\_id \== profile\_id,  
        \#     TurnoDocument.end\_time \== None  
        \# )

    async def start\_shift(self, profile\_id: str, user\_id: Optional\[str\]) \-\> Optional\[str\]:  
        """ Inicia um novo turno se não houver um ativo. """  
        logger.debug(f"Serviço: Tentando iniciar turno para profile\_id={profile\_id}")

        active\_shift \= await self.find\_active\_shift(profile\_id)  
        if active\_shift:  
            logger.warning(f"Não foi possível iniciar turno: Já existe um turno ativo (ID: {active\_shift.get('id')}) para profile\_id={profile\_id}")  
            return None \# Indica que já existe um turno ativo

        \# Criar novo turno (simulado)  
        turno\_id \= get\_next\_id("turno")  
        now \= datetime.now(timezone.utc)  
        new\_turno\_data \= {  
            "id": turno\_id,  
            "profile\_id": profile\_id,  
            "user\_id": user\_id,  
            "start\_time": now,  
            "end\_time": None,  
            "duration\_minutes": None,  
            "notes": None,  
            "created\_at": now,  
            \# Campos extras do Read (calculados)  
            "is\_active": True,  
        }  
        fake\_turnos\_db\[turno\_id\] \= new\_turno\_data

        \# Com Beanie:  
        \# new\_turno\_doc \= TurnoDocument(profile\_id=profile\_id, user\_id=user\_id, start\_time=now)  
        \# await new\_turno\_doc.insert()  
        \# turno\_id \= str(new\_turno\_doc.id)

        logger.success(f"Turno iniciado com sucesso: ID={turno\_id} para profile\_id={profile\_id}")  
        return turno\_id

    async def end\_shift(self, profile\_id: str, notes: Optional\[str\] \= None) \-\> Optional\[TurnoRead\]:  
        """ Finaliza o turno ativo para o profile\_id. """  
        logger.debug(f"Serviço: Tentando finalizar turno para profile\_id={profile\_id}")

        active\_shift\_data \= await self.find\_active\_shift(profile\_id)  
        if not active\_shift\_data:  
            logger.warning(f"Nenhum turno ativo encontrado para finalizar para profile\_id={profile\_id}")  
            return None

        \# Finalizar turno (simulado)  
        now \= datetime.now(timezone.utc)  
        start\_time \= active\_shift\_data.get("start\_time")  
        duration\_minutes \= None  
        if start\_time:  
            duration \= now \- start\_time  
            duration\_minutes \= round(duration.total\_seconds() / 60, 2\)

        active\_shift\_data\["end\_time"\] \= now  
        active\_shift\_data\["duration\_minutes"\] \= duration\_minutes  
        active\_shift\_data\["is\_active"\] \= False \# Adiciona campo calculado para o Read  
        if notes:  
            current\_notes \= active\_shift\_data.get("notes") or ""  
            active\_shift\_data\["notes"\] \= f"{current\_notes}\\n\[Finalização\]: {notes}".strip()  
        \# Simular update\_timestamp se necessário (não faz parte do modelo base simulado)

        \# Com Beanie:  
        \# active\_shift\_doc \= await TurnoDocument.get(str(active\_shift\_data.id)) \# Rebuscar pelo ID  
        \# if not active\_shift\_doc: return None \# Double check  
        \#  
        \# start\_time \= active\_shift\_doc.start\_time  
        \# duration\_minutes \= round((now \- start\_time).total\_seconds() / 60, 2\)  
        \# update\_payload \= {"end\_time": now, "duration\_minutes": duration\_minutes}  
        \# if notes:  
        \#     current\_notes \= active\_shift\_doc.notes or ""  
        \#     update\_payload\["notes"\] \= f"{current\_notes}\\n\[Finalização\]: {notes}".strip()  
        \#  
        \# await active\_shift\_doc.update({"$set": update\_payload})  
        \# \# Recarregar para retornar dados atualizados  
        \# ended\_turno\_doc \= await TurnoDocument.get(str(active\_shift\_data.id))  
        \# ended\_turno\_read \= TurnoRead.model\_validate(ended\_turno\_doc)  
        \# ended\_turno\_read.is\_active \= False \# Set campo calculado

        logger.success(f"Turno ID {active\_shift\_data.get('id')} finalizado para profile\_id={profile\_id}")  
        \# Retornar o schema Read a partir dos dados atualizados  
        return TurnoRead(\*\*active\_shift\_data)

    async def get\_shifts\_by\_profile(self, profile\_id: str, skip: int, limit: int) \-\> List\[TurnoRead\]:  
        """ Lista os turnos de um usuário, mais recentes primeiro. """  
        logger.debug(f"Serviço: Buscando turnos para profile\_id={profile\_id}, skip={skip}, limit={limit}")  
        user\_shifts \= \[\]  
        \# Simulação (ineficiente):  
        for turno\_id, turno\_data in fake\_turnos\_db.items():  
            if turno\_data.get("profile\_id

\`\`\`python  
\# agentos-office/services/turno\_service.py (continuação)  
\# \========================================  
    \# ... (continuação de get\_shifts\_by\_profile)  
            if turno\_data.get("profile\_id") \== profile\_id:  
                \# Adicionar campo calculado 'is\_active' para o Read  
                read\_data \= turno\_data.copy()  
                read\_data\["is\_active"\] \= read\_data.get("end\_time") is None  
                user\_shifts.append(TurnoRead(\*\*read\_data))

        \# Ordenar por start\_time descendente (mais recentes primeiro)  
        user\_shifts.sort(key=lambda t: t.start\_time, reverse=True)

        \# Aplicar paginação  
        paginated\_shifts \= user\_shifts\[skip : skip \+ limit\]  
        logger.info(f"Encontrados {len(user\_shifts)} turnos para profile\_id={profile\_id}. Retornando {len(paginated\_shifts)}.")  
        return paginated\_shifts

        \# Com Beanie:  
        \# turno\_docs \= await TurnoDocument.find(TurnoDocument.profile\_id \== profile\_id)\\  
        \#     .sort(-TurnoDocument.start\_time)\\  
        \#     .skip(skip)\\  
        \#     .limit(limit)\\  
        \#     .to\_list()  
        \#  
        \# results \= \[\]  
        \# for doc in turno\_docs:  
        \#     read\_model \= TurnoRead.model\_validate(doc)  
        \#     read\_model.is\_active \= doc.end\_time is None  
        \#     results.append(read\_model)  
        \# logger.info(f"Encontrados {len(results)} turnos (DB) para profile\_id={profile\_id}.")  
        \# return results

\`\`\`

\`\`\`python  
\# agentos-office/services/presenca\_service.py  
\# \===========================================  
from typing import List, Optional, Dict, Any, Literal  
from datetime import datetime, date, time, timedelta, timezone  
from loguru import logger  
from collections import defaultdict  
import asyncio \# Para buscar nomes em paralelo no relatório

from schemas.presenca import (  
    CheckInRead, LocationData, PresencaDiariaReport, PresencaItem,  
    TriggerPayload, CheckInFilter  
)  
\# from models.checkin\_model import CheckInDocument \# Beanie  
\# from models.turno\_model import TurnoDocument \# Beanie  
from .turno\_service import TurnoService \# Para buscar turnos no relatório  
\# Simulação:  
from .simulated\_db import fake\_checkins\_db, fake\_turnos\_db, get\_next\_id  
\# Integração (simulada):  
from services.integration\_service import IntegrationService

class PresencaService:  
    """ Lógica de negócios para registros de presença (check-in/out) e relatórios. """

    def \_\_init\_\_(self):  
        \# Injetar outros serviços se necessário  
        self.turno\_service \= TurnoService()  
        self.integration\_service \= IntegrationService() \# Para buscar nomes/roles

    async def register\_event(  
        self,  
        profile\_id: str,  
        event\_type: Literal\["check-in", "check-out"\],  
        location: Optional\[LocationData\],  
        notes: Optional\[str\],  
        trigger\_source: str,  
        trigger\_details: Optional\[Dict\[str, Any\]\] \= None,  
        timestamp: Optional\[datetime\] \= None \# Permite timestamp externo (ex: trigger)  
    ) \-\> CheckInRead:  
        """ Registra um evento de check-in ou check-out. """  
        event\_ts \= timestamp or datetime.now(timezone.utc)  
        logger.debug(f"Serviço: Registrando evento '{event\_type}' para profile\_id={profile\_id} via {trigger\_source} em {event\_ts}")

        \# Validações (exemplo):  
        \# \- Verificar se já existe um check-in/out muito próximo para evitar duplicatas?  
        \# \- Associar ao turno ativo?

        \# Criação (simulada)  
        event\_id \= get\_next\_id("checkin")  
        now \= datetime.now(timezone.utc) \# created\_at timestamp  
        new\_event\_data \= {  
            "id": event\_id,  
            "profile\_id": profile\_id,  
            "event\_type": event\_type,  
            "timestamp": event\_ts,  
            "location": location.model\_dump() if location else None,  
            "trigger\_source": trigger\_source,  
            "trigger\_details": trigger\_details,  
            "notes": notes,  
            "created\_at": now,  
        }  
        fake\_checkins\_db\[event\_id\] \= new\_event\_data

        \# Com Beanie:  
        \# checkin\_doc \= CheckInDocument(  
        \#     profile\_id=profile\_id,  
        \#     event\_type=event\_type,  
        \#     timestamp=event\_ts,  
        \#     location=location,  
        \#     trigger\_source=trigger\_source,  
        \#     trigger\_details=trigger\_details,  
        \#     notes=notes  
        \# )  
        \# await checkin\_doc.insert()  
        \# event\_id \= str(checkin\_doc.id)

        logger.success(f"Evento '{event\_type}' (ID: {event\_id}) registrado para profile\_id={profile\_id}")  
        return CheckInRead(\*\*new\_event\_data)

    async def handle\_trigger(self, payload: TriggerPayload, trace\_id: Optional\[str\]) \-\> Optional\[str\]:  
        """ Processa um gatilho externo e registra o evento de presença correspondente. """  
        logger.info(f"Processando gatilho de '{payload.source}' para profile {payload.profile\_id\_associated}", extra={"trace\_id": trace\_id})

        \# 1\. Mapear event\_type do gatilho para "check-in" ou "check-out"  
        \#    (Esta lógica depende MUITO dos tipos de eventos dos sensores)  
        event\_type: Optional\[Literal\["check-in", "check-out"\]\] \= None  
        if "enter" in payload.event\_type.lower() or "checkin" in payload.event\_type.lower() or "entry" in payload.event\_type.lower():  
            event\_type \= "check-in"  
        elif "exit" in payload.event\_type.lower() or "checkout" in payload.event\_type.lower() or "leave" in payload.event\_type.lower():  
            event\_type \= "check-out"  
        else:  
            logger.warning(f"Tipo de evento do gatilho não mapeado: '{payload.event\_type}'. Ignorando.", extra={"trace\_id": trace\_id})  
            return None \# Ignora gatilhos não reconhecidos

        \# 2\. Preparar dados para registro  
        profile\_id \= payload.profile\_id\_associated  
        location \= payload.location\_associated  
        notes \= f"Evento via {payload.source}: {payload.event\_type}. Dados: {payload.data}"  
        trigger\_source \= f"trigger:{payload.source}"  
        trigger\_details \= payload.data

        \# 3\. Registrar o evento  
        try:  
            registered\_event \= await self.register\_event(  
                profile\_id=profile\_id,  
                event\_type=event\_type,  
                location=location,  
                notes=notes,  
                trigger\_source=trigger\_source,  
                trigger\_details=trigger\_details,  
                timestamp=payload.timestamp \# Usa o timestamp do gatilho  
            )  
            return registered\_event.id  
        except Exception as e:  
             \# Loga o erro mas não levanta exceção para não falhar a rota do trigger (status 202\)  
             logger.exception(f"Erro ao registrar evento a partir do gatilho de {payload.source}", extra={"trace\_id": trace\_id})  
             return None

    async def generate\_daily\_presence\_report(self, report\_date: date, trace\_id: Optional\[str\]) \-\> PresencaDiariaReport:  
        """ Gera o relatório consolidado de presença para a data especificada. """  
        logger.info(f"Gerando relatório de presença para data: {report\_date}", extra={"trace\_id": trace\_id})  
        start\_dt \= datetime.combine(report\_date, time.min, tzinfo=timezone.utc)  
        end\_dt \= datetime.combine(report\_date, time.max, tzinfo=timezone.utc)

        \# 1\. Buscar todos os CheckIns do dia  
        checkins\_today \= \[\]  
        \# Simulação:  
        for cid, data in fake\_checkins\_db.items():  
            ts \= data\['timestamp'\]  
            \# Atenção: Comparação de data precisa considerar timezone ou ser feita em date()  
            if start\_dt.date() \<= ts.date() \<= end\_dt.date():  
                 checkins\_today.append(data)  
        \# Com Beanie:  
        \# checkins\_docs \= await CheckInDocument.find(  
        \#     CheckInDocument.timestamp \>= start\_dt,  
        \#     CheckInDocument.timestamp \<= end\_dt  
        \# ).to\_list()  
        \# checkins\_today \= \[doc.model\_dump() for doc in checkins\_docs\]

        \# 2\. Buscar todos os Turnos que ocorreram (início ou fim) no dia  
        turnos\_today \= \[\]  
         \# Simulação:  
        for tid, data in fake\_turnos\_db.items():  
             start \= data\['start\_time'\]  
             end \= data.get('end\_time')  
             \# Inclui se começou no dia OU terminou no dia OU estava ativo durante o dia  
             if (start\_dt.date() \<= start.date() \<= end\_dt.date()) or \\  
                (end and start\_dt.date() \<= end.date() \<= end\_dt.date()) or \\  
                (start.date() \< start\_dt.date() and (not end or end.date() \>= start\_dt.date())): \# Começou antes e terminou no dia ou depois  
                 turnos\_today.append(data)  
        \# Com Beanie (query mais complexa):  
        \# turno\_docs \= await TurnoDocument.find(  
        \#     { "$or": \[  
        \#         {"start\_time": {"$gte": start\_dt, "$lte": end\_dt}},  
        \#         {"end\_time": {"$gte": start\_dt, "$lte": end\_dt}},  
        \#         {"start\_time": {"$lt": start\_dt}, "end\_time": {"$gte": start\_dt}}, \# Transpassou o início do dia  
        \#         {"start\_time": {"$lt": start\_dt}, "end\_time": None} \# Começou antes e ainda ativo  
        \#     \]}  
        \# ).to\_list()  
        \# turnos\_today \= \[doc.model\_dump() for doc in turno\_docs\]

        \# 3\. Obter lista única de Profile IDs envolvidos  
        profile\_ids \= set(c\['profile\_id'\] for c in checkins\_today) | set(t\['profile\_id'\] for t in turnos\_today)  
        logger.debug(f"Perfis com atividade no dia {report\_date}: {len(profile\_ids)}", extra={"trace\_id": trace\_id})

        \# 4\. Buscar informações dos perfis (nome, roles) em paralelo  
        profile\_infos \= await self.integration\_service.get\_bulk\_profile\_info(list(profile\_ids), trace\_id)

        \# 5\. Processar dados por perfil  
        report\_items: List\[PresencaItem\] \= \[\]  
        for pid in profile\_ids:  
            user\_info \= profile\_infos.get(pid, {"nome\_completo": f"Perfil {pid}", "roles": \["desconhecido"\]})  
            item \= PresencaItem(profile\_id=pid, nome\_completo=user\_info\["nome\_completo"\], roles=user\_info\["roles"\])

            \# Encontrar check-ins do usuário  
            user\_checkins \= \[c for c in checkins\_today if c\['profile\_id'\] \== pid\]  
            user\_checkins.sort(key=lambda x: x\['timestamp'\])

            if user\_checkins:  
                item.presente \= True  
                first\_ci \= next((c for c in user\_checkins if c\['event\_type'\] \== 'check-in'), None)  
                last\_co \= next((c for c in reversed(user\_checkins) if c\['event\_type'\] \== 'check-out'), None)  
                if first\_ci: item.primeiro\_check\_in \= first\_ci\['timestamp'\].time()  
                if last\_co: item.ultimo\_check\_out \= last\_co\['timestamp'\].time()  
                item.observacoes.extend(\[f"{c\['timestamp'\].strftime('%H:%M')} \[{c\['event\_type'\].upper()}\] via {c.get('trigger\_source','N/A')}{': ' \+ c\['notes'\] if c.get('notes') else ''}" for c in user\_checkins\])

            \# Encontrar turno(s) do usuário no dia  
            \# Simplificação: considera o primeiro turno iniciado no dia ou o que estava ativo  
            user\_turnos \= \[t for t in turnos\_today if t\['profile\_id'\] \== pid\]  
            user\_turnos.sort(key=lambda x: x\['start\_time'\])

            if user\_turnos:  
                 item.presente \= True \# Se teve turno, estava presente  
                 \# Pega o turno mais relevante (ex: o primeiro iniciado no dia)  
                 relevant\_turno \= user\_turnos\[0\]  
                 item.turno\_inicio\_real \= relevant\_turno\['start\_time'\].time()  
                 if relevant\_turno.get('end\_time'):  
                     item.turno\_fim\_real \= relevant\_turno\['end\_time'\].time()  
                     item.duracao\_turno\_real\_min \= relevant\_turno.get('duration\_minutes')  
                 if relevant\_turno.get('notes'):  
                     item.observacoes.append(f"Notas Turno: {relevant\_turno\['notes'\]}")  
                 \# TODO: Buscar turno planejado na escala (requer integração com Schedule, se existir)

            report\_items.append(item)

        \# Ordenar relatório final (ex: por nome)  
        report\_items.sort(key=lambda x: x.nome\_completo or x.profile\_id)

        final\_report \= PresencaDiariaReport(  
            data\_relatorio=report\_date,  
            gerado\_em=datetime.now(timezone.utc),  
            usuarios=report\_items,  
        )  
        logger.success(f"Relatório de presença para {report\_date} gerado com {len(report\_items)} usuários.", extra={"trace\_id": trace\_id})  
        return final\_report  
\`\`\`

\`\`\`python  
\# agentos-office/services/integration\_service.py  
\# \==============================================  
\# Serviço para buscar dados de outros módulos, como Pessoas  
from typing import List, Dict, Any, Optional  
from loguru import logger  
import httpx  
import asyncio

from schemas.base import Settings  
\# from utils.http\_client import http\_client, make\_internal\_request \# Ideal

\# Simulação:  
from services.simulated\_db import fake\_pessoas\_externas\_db \# DB externo simulado  
settings \= Settings()

class IntegrationService:  
    """ Lida com chamadas para outros serviços AgentOS (ex: Pessoas). """

    async def get\_profile\_info(self, profile\_id: str, trace\_id: Optional\[str\]) \-\> Optional\[Dict\[str, Any\]\]:  
         """ Busca dados básicos de um perfil no serviço Pessoas. """  
         logger.debug(f"Integração: Buscando info do perfil {profile\_id}", extra={"trace\_id": trace\_id})  
         if not settings.PESSOAS\_SERVICE\_URL:  
              logger.warning("URL do serviço Pessoas não configurada (PESSOAS\_SERVICE\_URL). Retornando None.", extra={"trace\_id": trace\_id})  
              return None

         \# Simulação: Busca no DB externo simulado  
         profile\_data \= fake\_pessoas\_externas\_db.get(profile\_id)  
         if profile\_data:  
              return {  
                  "id": profile\_id,  
                  "nome\_completo": profile\_data.get("nome\_completo"),  
                  "roles": profile\_data.get("tipos", \["desconhecido"\]),  
                  "is\_active": profile\_data.get("is\_active", False)  
              }  
         else:  
              logger.warning(f"Perfil {profile\_id} não encontrado na simulação externa.", extra={"trace\_id": trace\_id})  
              return None

         \# Implementação Real com HTTPX:  
         \# endpoint \= f"/integrations/profile/{profile\_id}" \# Endpoint seguro em Pessoas  
         \# try:  
         \#     response \= await make\_internal\_request("GET", settings.PESSOAS\_SERVICE\_URL, endpoint, trace\_id=trace\_id)  
         \#     if response.status\_code \== 200:  
         \#         data \= response.json()  
         \#         return {  
         \#             "id": data.get("id"),  
         \#             "nome\_completo": data.get("nome\_completo"),  
         \#             "roles": data.get("tipos", \[\]),  
         \#             "is\_active": data.get("is\_active", False)  
         \#         }  
         \#     elif response.status\_code \== 404:  
         \#          logger.warning(f"Perfil {profile\_id} não encontrado no serviço Pessoas.", extra={"trace\_id": trace\_id})  
         \#          return None  
         \#     else:  
         \#          logger.error(f"Erro {response.status\_code} ao buscar perfil {profile\_id} em Pessoas: {response.text}", extra={"trace\_id": trace\_id})  
         \#          return None \# Falha na comunicação  
         \# except Exception as e:  
         \#      logger.exception(f"Erro na chamada de integração para buscar perfil {profile\_id}", extra={"trace\_id": trace\_id})  
         \#      return None

    async def get\_bulk\_profile\_info(self, profile\_ids: List\[str\], trace\_id: Optional\[str\]) \-\> Dict\[str, Dict\[str, Any\]\]:  
        """ Busca informações de múltiplos perfis em paralelo. """  
        logger.debug(f"Integração: Buscando info para {len(profile\_ids)} perfis.", extra={"trace\_id": trace\_id})  
        tasks \= \[self.get\_profile\_info(pid, trace\_id) for pid in profile\_ids\]  
        results \= await asyncio.gather(\*tasks)

        profile\_map \= {}  
        for profile\_data in results:  
            if profile\_data and profile\_data.get("id"):  
                profile\_map\[profile\_data\["id"\]\] \= profile\_data  
            \# Se profile\_data for None (erro ou não encontrado), ele não entra no map

        logger.info(f"Informações obtidas para {len(profile\_map)} de {len(profile\_ids)} perfis solicitados.", extra={"trace\_id": trace\_id})  
        return profile\_map

\`\`\`

\`\`\`python  
\# agentos-office/services/simulated\_db.py  
\# \=======================================  
from datetime import datetime, timezone, timedelta  
from typing import Dict, Any, Optional

\# \--- Banco de Dados Falsos para Office \---  
fake\_turnos\_db: Dict\[str, Dict\[str, Any\]\] \= {}  
fake\_checkins\_db: Dict\[str, Dict\[str, Any\]\] \= {}

\# \--- Simulação de Dados Externos (de Pessoas) \---  
fake\_pessoas\_externas\_db: Dict\[str, Dict\[str, Any\]\] \= {  
    "admin-profile-id": {"nome\_completo": "Admin Office", "tipos": \["admin"\], "is\_active": True},  
    "vendedor-profile-id": {"nome\_completo": "Vendedor Office", "tipos": \["vendedor"\], "is\_active": True},  
    "estafeta-123": {"nome\_completo": "Estafeta Um Dois Tres", "tipos": \["estafeta"\], "is\_active": True},  
    "interno-abc": {"nome\_completo": "Interno Alpha Beta", "tipos": \["interno"\], "is\_active": True},  
    "profile-inativo": {"nome\_completo": "Usuário Inativo", "tipos": \["cliente"\], "is\_active": False},  
}

\# \--- Helpers \---  
\_next\_turno\_id \= 1  
\_next\_checkin\_id \= 1

def get\_next\_id(type: str \= "item") \-\> str:  
    global \_next\_turno\_id, \_next\_checkin\_id  
    if type \== "turno":  
        new\_id \= f"turno-sim-{\_next\_turno\_id}"  
        \_next\_turno\_id \+= 1  
        return new\_id  
    elif type \== "checkin":  
        new\_id \= f"checkin-sim-{\_next\_checkin\_id}"  
        \_next\_checkin\_id \+= 1  
        return new\_id  
    else:  
        return f"sim-id-{datetime.now().strftime('%f')}"

def update\_timestamp(record: Dict\[str, Any\]):  
    \# Placeholder, não usado diretamente nos modelos simulados aqui  
    pass

def reset\_office\_db():  
    global fake\_turnos\_db, fake\_checkins\_db, \_next\_turno\_id, \_next\_checkin\_id  
    fake\_turnos\_db \= {}  
    fake\_checkins\_db \= {}  
    \_next\_turno\_id \= 1  
    \_next\_checkin\_id \= 1  
    print("Simulated Office DB reset.")

\# Popular com alguns dados iniciais para teste?  
def seed\_office\_db():  
    now \= datetime.now(timezone.utc)  
    \# Turno ativo para estafeta  
    tid1 \= get\_next\_id("turno")  
    fake\_turnos\_db\[tid1\] \= {  
        "id": tid1, "profile\_id": "estafeta-123", "user\_id": "estafeta-user-id",  
        "start\_time": now \- timedelta(hours=2), "end\_time": None, "duration\_minutes": None,  
        "notes": "Turno de entrega da manhã", "created\_at": now \- timedelta(hours=2)  
    }  
    \# Check-in do estafeta  
    cid1 \= get\_next\_id("checkin")  
    fake\_checkins\_db\[cid1\] \= {  
        "id": cid1, "profile\_id": "estafeta-123", "event\_type": "check-in",  
        "timestamp": now \- timedelta(hours=2, minutes=5), "location": {"latitude": \-23.5, "longitude": \-46.6, "source": "gps"},  
        "trigger\_source": "manual", "notes": "Iniciando rota", "created\_at": now \- timedelta(hours=2, minutes=5)  
    }  
    \# Turno finalizado para vendedor  
    tid2 \= get\_next\_id("turno")  
    fake\_turnos\_db\[tid2\] \= {  
        "id": tid2, "profile\_id": "vendedor-profile-id", "user\_id": "vendedor-user-id",  
        "start\_time": now \- timedelta(days=1, hours=8), "end\_time": now \- timedelta(days=1, hours=0),  
        "duration\_minutes": 8 \* 60, "notes": "Visita a clientes", "created\_at": now \- timedelta(days=1, hours=8)  
    }  
    \# Check-in e out do vendedor  
    cid2 \= get\_next\_id("checkin")  
    fake\_checkins\_db\[cid2\] \= {  
        "id": cid2, "profile\_id": "vendedor-profile-id", "event\_type": "check-in",  
        "timestamp": now \- timedelta(days=1, hours=8, minutes=2), "location": None,  
        "trigger\_source": "trigger:rfid-catraca-1", "created\_at": now \- timedelta(days=1, hours=8, minutes=2)  
    }  
    cid3 \= get\_next\_id("checkin")  
    fake\_checkins\_db\[cid3\] \= {  
        "id": cid3, "profile\_id": "vendedor-profile-id", "event\_type": "check-out",  
        "timestamp": now \- timedelta(days=1, hours=0, minutes=5), "location": None,  
        "trigger\_source": "trigger:rfid-catraca-1", "created\_at": now \- timedelta(days=1, hours=0, minutes=5)  
    }

\# seed\_office\_db() \# Descomente para popular ao iniciar

\`\`\`

\`\`\`python  
\# agentos-office/utils/\_\_init\_\_.py  
\# \================================  
\# (Vazio por enquanto, para helpers específicos do Office)  
\`\`\`

\`\`\`python  
\# agentos-office/logs/logger.py  
\# \=============================  
\# (Reutiliza o mesmo padrão do agentos-pessoas)

\# Assume que existe uma lib compartilhada 'shared\_utils' ou similar  
\# from shared\_utils.logging import logger  
\# from loguru import logger \# Ou importa diretamente se configurado globalmente

\# Placeholder:  
from loguru import logger  
import sys

logger.remove()  
logger.add(sys.stderr, level="DEBUG", format="{time} {level} {message}")  
logger.info("Logger (placeholder) inicializado para agentos-office.")

\_\_all\_\_ \= \["logger"\]  
\`\`\`

\`\`\`text  
\# agentos-office/requirements.txt  
\# \===============================  
\# Dependências específicas do Office.  
\# As básicas (FastAPI, Uvicorn, etc.) são assumidas como fornecidas.

\# Nenhuma dependência \*extra\* óbvia é necessária para esta implementação simulada.  
\# Se usar Beanie/Mongo:  
\# beanie\>=1.20.0,\<2.0.0  
\# motor\>=3.0.0,\<4.0.0  
\# pymongo\>=4.0.0,\<5.0.0

\# Se a lógica de localização se tornar complexa:  
\# geopy\>=2.0.0,\<3.0.0

\# Se precisar de integração com RFID/Sensores específicos:  
\# (Bibliotecas do fabricante ou protocolos como MQTT \- paho-mqtt)

\# NOTA: Manter enxuto.  
\`\`\`

\---

Engenheira, o serviço \`agentos-office\` está gerado, seguindo a estrutura e reutilizando componentes conforme solicitado. Ele inclui:

\*   \`main.py\`: Setup do FastAPI, middlewares e roteadores.  
\*   \`routes/\`: Endpoints para iniciar/finalizar turnos, listar turnos (próprios e de outros), registrar check-in/out, receber gatilhos de sensores e gerar relatório de presença diária. Autenticação por role aplicada.  
\*   \`schemas/\`: Modelos Pydantic para Turno, Check-in/out, Localização, Gatilhos e Relatório de Presença.  
\*   \`models/\`: Placeholders para modelos Beanie (\`TurnoDocument\`, \`CheckInDocument\`).  
\*   \`services/\`: Lógica para gerenciar turnos (ativos/finalizados), registrar eventos de presença, processar gatilhos e gerar o relatório diário (com integração simulada para buscar nomes/roles). Inclui DB simulado.  
\*   \`utils/\` e \`logs/logger.py\`: Estrutura padrão.  
\*   \`requirements.txt\`: Vazio ou com dependências específicas (ex: Beanie).

Este módulo está pronto para a implementação do banco de dados real e a integração com o sistema de autenticação compartilhado e os gatilhos de VOX/Sensores.

Podemos prosseguir para o último módulo, \`agentos-delivery\`?

Okay, Engenheira. Gerando o último módulo: \`agentos-delivery\`.

\---

\#\#\# 3\. \`agentos-delivery\`

\*\*Função:\*\* Gerenciar as entregas associadas às vendas  
\*\*Database:\*\* MongoDB (adequado para histórico de rastreamento e flexibilidade)

\`\`\`python  
\# agentos-delivery/main.py  
\# \========================  
from fastapi import FastAPI, Request, Depends  
from fastapi.middleware.cors import CORSMiddleware  
from loguru import logger \# Importa o logger padrão compartilhado  
import time  
import uuid

\# Assume que get\_current\_user e User vêm de um módulo de autenticação compartilhado  
\# from shared\_auth import get\_current\_user, User \# Exemplo

\# Importar Roteadores  
from routes import delivery\_routes

\# Importar Configurações  
from schemas.base import Settings

settings \= Settings()

\# \--- Configuração do Logger (Feita externamente) \---  
logger.info(f"Iniciando serviço: {settings.APP\_NAME}")

\# \--- App FastAPI \---  
app \= FastAPI(  
    title=settings.APP\_NAME,  
    description="Serviço para gerenciamento de entregas AgentOS.",  
    version="1.0.0",  
)

\# \--- Middlewares Essenciais \---  
\# CORS  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=settings.CORS\_ORIGINS.split(",") if settings.CORS\_ORIGINS else \["\*"\],  
    allow\_credentials=True,  
    allow\_methods=\["\*"\],  
    allow\_headers=\["\*"\],  
)

\# Middleware para Log e Trace ID (Reutilizado)  
@app.middleware("http")  
async def log\_requests(request: Request, call\_next):  
    trace\_id \= request.headers.get("X-Trace-ID", str(uuid.uuid4()))  
    request.state.trace\_id \= trace\_id

    with logger.contextualize(trace\_id=trace\_id):  
        start\_time \= time.time()  
        logger.info(f"--\> {request.method} {request.url.path}")

        try:  
            response \= await call\_next(request)  
            process\_time \= time.time() \- start\_time  
            response.headers\["X-Trace-ID"\] \= trace\_id  
            logger.info(  
                f"\<-- {request.method} {request.url.path} Status={response.status\_code} Tempo={process\_time:.4f}s"  
            )  
            return response  
        except Exception as e:  
            logger.exception(f"\<-- {request.method} {request.url.path} Erro não tratado\!")  
            raise e

\# \--- Roteadores \---  
\# Agrupando todas as rotas de entrega sob /v1/entregas  
app.include\_router(delivery\_routes.router, prefix="/v1/entregas", tags=\["Entregas"\])

\# \--- Rotas Base \---  
@app.get("/", tags=\["Health Check"\])  
async def read\_root():  
    logger.info("Health check acessado.")  
    return {"status": "ok", "service": settings.APP\_NAME, "version": app.version}

\# \--- Eventos Startup/Shutdown \---  
@app.on\_event("startup")  
async def startup\_event():  
    logger.info("Executando evento de startup...")  
    \# Conectar ao DB  
    \# from models.database import init\_db  
    \# await init\_db()  
    logger.info("Conexão com o banco de dados (simulada) estabelecida.")  
    logger.info(f"{settings.APP\_NAME} iniciado e pronto.")

@app.on\_event("shutdown")  
async def shutdown\_event():  
    logger.info("Executando evento de shutdown...")  
    logger.info(f"{settings.APP\_NAME} encerrado.")

\# Para execução local (ex: uvicorn main:app \--reload \--port 8003\)  
\# if \_\_name\_\_ \== "\_\_main\_\_":  
\#     import uvicorn  
\#     uvicorn.run(app, host="0.0.0.0", port=settings.PORT)  
\`\`\`

\`\`\`python  
\# agentos-delivery/routes/delivery\_routes.py  
\# \==========================================  
from typing import List, Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request, Query, Body  
from datetime import date

\# Assume User e get\_current\_user vêm da lib compartilhada  
\# from shared\_auth import User, get\_current\_user, require\_role  
\# Placeholder:  
from schemas.auth import User, get\_current\_user, require\_role

from schemas.delivery import (  
    DeliveryRead, DeliveryCreate, DeliveryUpdateStatus, DeliveryFilter,  
    DeliveryConfirmationPayload, Address \# Import Address se usado em filtros  
)  
from schemas.base import MsgDetail  
from services.delivery\_service import DeliveryService  
from loguru import logger

router \= APIRouter() \# Prefixo /v1/entregas definido no main.py

\# \--- Dependências \---  
def get\_delivery\_service():  
    return DeliveryService()

\# \--- Endpoints \---

@router.post(  
    "/",  
    response\_model=DeliveryRead,  
    status\_code=status.HTTP\_201\_CREATED,  
    summary="Registrar uma nova entrega",  
    \# Quem pode criar? Sistema (via Sales) ou Admin manualmente?  
    dependencies=\[Depends(require\_role(\["system", "admin"\]))\],  
)  
async def create\_delivery(  
    delivery\_in: DeliveryCreate,  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user), \# Para auditoria  
):  
    """  
    Cria um novo registro de entrega, tipicamente acionado após a confirmação  
    de um pedido e pagamento. Requer privilégios de sistema ou administrador.  
    Valida a existência do pedido, cliente, etc., via serviços de integração.  
    """  
    trace\_id \= request.state.trace\_id  
    logger.info(f"Usuário/Sistema '{current\_user.username}' criando entrega para pedido ID: {delivery\_in.order\_id}", extra={"trace\_id": trace\_id})  
    try:  
        new\_delivery \= await service.create\_delivery(delivery\_data=delivery\_in, creator\_id=current\_user.id, trace\_id=trace\_id)  
        if not new\_delivery:  
            \# Serviço deve logar a razão específica (ex: pedido inválido, cliente não encontrado)  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Não foi possível criar a entrega. Verifique os dados e dependências (pedido, cliente, pagamento).")  
        return new\_delivery  
    except ValueError as ve: \# Erros de validação do serviço  
        logger.warning(f"Erro de validação ao criar entrega: {ve}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception(f"Erro inesperado ao criar entrega para pedido {delivery\_in.order\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao criar entrega.")

@router.patch(  
    "/{delivery\_id}/status",  
    response\_model=DeliveryRead,  
    summary="Atualizar o status de uma entrega",  
    responses={  
        404: {"model": MsgDetail, "description": "Entrega não encontrada"},  
        400: {"model": MsgDetail, "description": "Atualização de status inválida"},  
        403: {"model": MsgDetail, "description": "Permissão negada"},  
    },  
    \# Quem pode atualizar status? Estafeta (o seu) e Admin (qualquer um)  
    dependencies=\[Depends(require\_role(\["estafeta", "admin"\]))\],  
)  
async def update\_delivery\_status(  
    delivery\_id: str,  
    update\_payload: DeliveryUpdateStatus, \# Schema específico para mudança de status  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Atualiza o status de uma entrega (ex: PENDENTE \-\> ATRIBUIDA, ATRIBUIDA \-\> EM\_ROTA, etc.).  
    \- Estafetas só podem atualizar entregas atribuídas a eles e para status permitidos.  
    \- Admins podem forçar atualizações.  
    A lógica de transição válida e permissões é tratada no serviço.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    user\_roles \= current\_user.roles

    logger.info(f"Usuário '{current\_user.username}' (Profile: {profile\_id}) atualizando status da entrega {delivery\_id} para {update\_payload.status}. Notas: {update\_payload.notes}", extra={"trace\_id": trace\_id})

    try:  
        updated\_delivery \= await service.update\_status(  
            delivery\_id=delivery\_id,  
            new\_status=update\_payload.status,  
            notes=update\_payload.notes,  
            location=update\_payload.location, \# Opcional: localização no momento da atualização  
            updater\_profile\_id=profile\_id,  
            updater\_roles=user\_roles,  
            trace\_id=trace\_id  
        )

        if updated\_delivery is None:  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada.")  
        if updated\_delivery is False: \# Indica erro de permissão ou transição inválida  
            \# O serviço logou a razão específica  
            raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Atualização de status inválida ou não permitida.")

        return updated\_delivery  
    except ValueError as ve: \# Erros específicos (ex: status desconhecido)  
         logger.warning(f"Erro ao atualizar status da entrega {delivery\_id}: {ve}", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception(f"Erro inesperado ao atualizar status da entrega {delivery\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao atualizar status.")

@router.patch(  
    "/{delivery\_id}/confirm",  
    response\_model=DeliveryRead,  
    summary="Confirmar a conclusão de uma entrega",  
     responses={  
        404: {"model": MsgDetail, "description": "Entrega não encontrada"},  
        400: {"model": MsgDetail, "description": "Confirmação inválida (status atual, dados)"},  
        403: {"model": MsgDetail, "description": "Permissão negada"},  
    },  
    \# Quem pode confirmar? Estafeta (a sua) ou Admin. Trigger S2S também (lógica no serviço).  
    dependencies=\[Depends(require\_role(\["estafeta", "admin", "system"\]))\],  
)  
async def confirm\_delivery(  
    delivery\_id: str,  
    payload: DeliveryConfirmationPayload, \# Dados da confirmação  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user), \# Ou token S2S validado  
):  
    """  
    Registra a confirmação de uma entrega (ENTREGUE).  
    Pode ser acionado pelo estafeta (app), admin, ou sistema (voz, sensor).  
    Requer que a entrega esteja em um status apropriado (ex: EM\_ROTA).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    user\_roles \= current\_user.roles  
    is\_system\_call \= "system" in user\_roles

    source \= "system" if is\_system\_call else f"user:{current\_user.username}"  
    logger.info(f"Confirmação da entrega {delivery\_id} recebida de '{source}'. Tipo: {payload.confirmation\_type}", extra={"trace\_id": trace\_id})

    try:  
        confirmed\_delivery \= await service.confirm\_delivery(  
            delivery\_id=delivery\_id,  
            confirmation\_data=payload,  
            confirmer\_profile\_id=profile\_id,  
            confirmer\_roles=user\_roles,  
            trace\_id=trace\_id  
        )  
        if confirmed\_delivery is None:  
            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada para confirmação.")  
        if confirmed\_delivery is False:  
             raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Confirmação inválida (verifique status da entrega ou dados fornecidos).")

        return confirmed\_delivery  
    except ValueError as ve:  
         logger.warning(f"Erro ao confirmar entrega {delivery\_id}: {ve}", extra={"trace\_id": trace\_id})  
         raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail=str(ve))  
    except Exception as e:  
        logger.exception(f"Erro inesperado ao confirmar entrega {delivery\_id}", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Erro interno ao confirmar entrega.")

@router.get(  
    "/ativas",  
    response\_model=List\[DeliveryRead\],  
    summary="Listar entregas ativas (não finalizadas)",  
    \# Quem pode ver? Admin, Vendedor, Estafeta (filtrado para ele)  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta"\]))\],  
)  
async def list\_active\_deliveries(  
    request: Request,  
    \# Filtros adicionais podem ser úteis: por estafeta, por data estimada, por região?  
    assigned\_to: Optional\[str\] \= Query(None, alias="estafeta\_id", description="Filtrar por ID de perfil do estafeta atribuído."),  
    skip: int \= 0,  
    limit: int \= 100,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Lista as entregas que ainda não foram finalizadas (DELIVERED, CANCELLED, RETURNED).  
    \- Admins/Vendedores veem todas as ativas (ou podem filtrar).  
    \- Estafetas veem apenas as suas ativas.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    user\_roles \= current\_user.roles

    filters \= DeliveryFilter(is\_active=True) \# Filtro base para ativas

    if "estafeta" in user\_roles and "admin" not in user\_roles:  
        \# Estafeta só pode ver as suas  
        if assigned\_to and assigned\_to \!= profile\_id:  
             raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você só pode filtrar pelas suas próprias entregas ativas.")  
        filters.assigned\_to\_profile\_id \= profile\_id  
        logger.info(f"Estafeta '{current\_user.username}' listando suas entregas ATIVAS.", extra={"trace\_id": trace\_id})  
    elif assigned\_to:  
        \# Admin/Vendedor filtrando por estafeta específico  
        filters.assigned\_to\_profile\_id \= assigned\_to  
        logger.info(f"Usuário '{current\_user.username}' listando entregas ATIVAS para estafeta ID: {assigned\_to}", extra={"trace\_id": trace\_id})  
    else:  
         logger.info(f"Usuário '{current\_user.username}' listando todas as entregas ATIVAS.", extra={"trace\_id": trace\_id})

    deliveries \= await service.get\_deliveries(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return deliveries

@router.get(  
    "/cliente/{cliente\_id}",  
    response\_model=List\[DeliveryRead\],  
    summary="Obter histórico de entregas por cliente",  
    dependencies=\[Depends(require\_role(\["admin", "vendedor", "cliente"\]))\], \# Cliente pode ver o próprio histórico  
)  
async def get\_deliveries\_by\_client(  
    cliente\_id: str, \# ID do perfil do cliente  
    request: Request,  
    \# Filtros opcionais: status, período  
    status\_filter: Optional\[str\] \= Query(None, alias="status", description="Filtrar por status da entrega"),  
    skip: int \= 0,  
    limit: int \= 50,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Retorna o histórico de entregas associadas a um ID de perfil de cliente.  
    \- Clientes só podem acessar seu próprio histórico.  
    \- Admins/Vendedores podem acessar o histórico de qualquer cliente (dependendo das regras).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    user\_roles \= current\_user.roles

    \# Verificação de Permissão  
    if "cliente" in user\_roles and cliente\_id \!= profile\_id:  
        logger.warning(f"Cliente '{current\_user.username}' (Profile: {profile\_id}) tentando acessar histórico do cliente {cliente\_id}.", extra={"trace\_id": trace\_id})  
        raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Você só pode visualizar seu próprio histórico de entregas.")

    logger.info(f"Usuário '{current\_user.username}' buscando histórico de entregas para cliente ID: {cliente\_id}. Status: {status\_filter}", extra={"trace\_id": trace\_id})  
    filters \= DeliveryFilter(customer\_profile\_id=cliente\_id, status=status\_filter)  
    deliveries \= await service.get\_deliveries(filters=filters, skip=skip, limit=limit, trace\_id=trace\_id)  
    return deliveries

@router.get(  
    "/hoje",  
    response\_model=List\[DeliveryRead\],  
    summary="Listar entregas do dia para o estafeta logado",  
    dependencies=\[Depends(require\_role(\["estafeta"\]))\],  
)  
async def get\_today\_deliveries\_for\_courier(  
    request: Request,  
    \# Opcional: filtrar por status (ex: só as PENDENTES ou EM\_ROTA do dia)  
    status\_filter: Optional\[str\] \= Query(None, alias="status", description="Filtrar por status específico"),  
    skip: int \= 0, \# Geralmente não precisa de skip/limit para entregas do dia  
    limit: int \= 200, \# Limite alto  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Retorna a lista de entregas atribuídas ao estafeta logado que estão  
    agendadas ou deveriam ocorrer hoje (ou que estão ativas).  
    A lógica exata de "entregas de hoje" pode variar (data estimada, data de criação, etc.).  
    Aqui, focaremos nas ativas atribuídas ao estafeta.  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    if not profile\_id:  
        raise HTTPException(status\_code=status.HTTP\_400\_BAD\_REQUEST, detail="Usuário estafeta não possui ID de perfil associado.")

    today \= date.today()  
    logger.info(f"Estafeta '{current\_user.username}' (Profile: {profile\_id}) buscando suas entregas de hoje ({today}). Status: {status\_filter}", extra={"trace\_id": trace\_id})

    \# Filtro: Atribuídas ao estafeta E status ativo OU status finalizado HOJE?  
    \# Simplificação: Pegar todas atribuídas ao estafeta que não estão em status final antigo.  
    filters \= DeliveryFilter(  
        assigned\_to\_profile\_id=profile\_id,  
        status=status\_filter, \# Aplica filtro de status se fornecido  
        \# Adicionar filtro de data se a lógica exigir (ex: estimated\_delivery\_date \== today)  
        \# date\_filter\_field="estimated\_delivery\_date", \# Campo a ser usado para filtro de data  
        \# date\_filter\_value=today,  
    )  
    deliveries \= await service.get\_deliveries(  
        filters=filters,  
        skip=skip,  
        limit=limit,  
        exclude\_final\_statuses\_before=today, \# Lógica customizada no serviço para excluir antigas finalizadas  
        trace\_id=trace\_id  
    )  
    return deliveries

@router.get(  
    "/{delivery\_id}",  
    response\_model=DeliveryRead,  
    summary="Obter detalhes de uma entrega específica",  
     responses={404: {"model": MsgDetail, "description": "Entrega não encontrada"}},  
     dependencies=\[Depends(require\_role(\["admin", "vendedor", "estafeta", "cliente", "system"\]))\],  
)  
async def get\_delivery\_details(  
    delivery\_id: str,  
    request: Request,  
    service: DeliveryService \= Depends(get\_delivery\_service),  
    current\_user: User \= Depends(get\_current\_user),  
):  
    """  
    Retorna os detalhes completos de uma entrega pelo seu ID.  
    Acesso é controlado por role e propriedade (cliente vê a sua, estafeta a sua, etc.).  
    """  
    trace\_id \= request.state.trace\_id  
    profile\_id \= current\_user.profile\_id  
    user\_roles \= current\_user.roles

    logger.info(f"Usuário '{current\_user.username}' buscando detalhes da entrega ID: {delivery\_id}", extra={"trace\_id": trace\_id})  
    delivery \= await service.get\_delivery\_by\_id(  
        delivery\_id=delivery\_id,  
        requester\_profile\_id=profile\_id,  
        requester\_roles=user\_roles,  
        trace\_id=trace\_id  
    )

    if delivery is None:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Entrega não encontrada.")  
    if delivery is False: \# Indica erro de permissão pelo serviço  
        raise HTTPException(status\_code=status.HTTP\_403\_FORBIDDEN, detail="Acesso negado a esta entrega.")

    return delivery  
\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/delivery.py  
\# \====================================  
from typing import Optional, List, Dict, Any, Literal  
from pydantic import BaseModel, Field, validator  
from datetime import datetime, date  
from enum import Enum

\# Status possíveis da entrega  
class DeliveryStatus(str, Enum):  
    PENDING \= "PENDENTE"                \# Aguardando atribuição/processamento inicial  
    ASSIGNED \= "ATRIBUIDA"              \# Atribuída a um estafeta  
    IN\_TRANSIT \= "EM\_ROTA"              \# Estafeta iniciou a rota de entrega  
    DELIVERY\_ATTEMPTED \= "TENTATIVA\_ENTREGA" \# Tentativa de entrega falhou  
    DELIVERED \= "ENTREGUE"              \# Entrega confirmada com sucesso  
    CANCELLED \= "CANCELADA"             \# Entrega cancelada (antes ou durante)  
    RETURNED \= "DEVOLVIDA"              \# Mercadoria retornada ao remetente (após tentativa ou cancelamento)

\# Sub-schema para Endereço  
class Address(BaseModel):  
    street: str  
    number: Optional\[str\] \= None  
    complement: Optional\[str\] \= None  
    neighborhood: Optional\[str\] \= None \# Bairro  
    city: str  
    state: str \# UF  
    zip\_code: str \# CEP  
    country: str \= "BR" \# Default  
    \# geo\_location: Optional\[LocationData\] \# Pode ser adicionado

\# Sub-schema para Localização (reutilizado)  
class LocationData(BaseModel):  
    latitude: Optional\[float\] \= None  
    longitude: Optional\[float\] \= None  
    accuracy: Optional\[float\] \= Field(None, description="Precisão em metros.")  
    source: Optional\[str\] \= Field(None, description="Origem da localização.")

\# Sub-schema para Histórico de Rastreamento  
class TrackingEvent(BaseModel):  
    status: DeliveryStatus  
    timestamp: datetime  
    notes: Optional\[str\] \= None  
    location: Optional\[LocationData\] \= None  
    updated\_by\_profile\_id: Optional\[str\] \= None \# Quem atualizou

\# Schema Base para Entrega  
class DeliveryBase(BaseModel):  
    order\_id: str \= Field(..., description="ID do pedido no módulo Sales.")  
    customer\_profile\_id: str \= Field(..., description="ID do perfil do cliente (Pessoas).")  
    vendor\_profile\_id: Optional\[str\] \= Field(None, description="ID do perfil do vendedor (Pessoas).") \# Quem vendeu  
    delivery\_address: Address \= Field(..., description="Endereço de entrega.")  
    estimated\_delivery\_date: Optional\[date\] \= Field(None, description="Data estimada para entrega.")  
    status: DeliveryStatus \= Field(default=DeliveryStatus.PENDING, description="Status atual da entrega.")  
    assigned\_to\_profile\_id: Optional\[str\] \= Field(None, description="ID do estafeta atribuído (Pessoas).")  
    shipping\_cost: Optional\[float\] \= Field(None, description="Custo do frete.")  
    delivery\_instructions: Optional\[str\] \= Field(None, description="Instruções especiais de entrega.")  
    package\_details: Optional\[Dict\[str, Any\]\] \= Field(None, description="Detalhes do pacote (peso, dimensões, etc.).") \# Ex: {"weight\_kg": 1.5, "dimensions\_cm": "30x20x10"}

\# Schema para Criação de Entrega  
class DeliveryCreate(BaseModel):  
    order\_id: str  
    customer\_profile\_id: str  
    vendor\_profile\_id: Optional\[str\] \= None  
    delivery\_address: Address  
    estimated\_delivery\_date: Optional\[date\] \= None  
    shipping\_cost: Optional\[float\] \= None  
    delivery\_instructions: Optional\[str\] \= None  
    package\_details: Optional\[Dict\[str, Any\]\] \= None  
    \# assigned\_to\_profile\_id pode ser definido depois ou aqui se já souber  
    assigned\_to\_profile\_id: Optional\[str\] \= None  
    \# Status inicial é sempre PENDING

\# Schema para Atualização de Status (PATCH /status)  
class DeliveryUpdateStatus(BaseModel):  
    status: DeliveryStatus \= Field(..., description="O novo status desejado para a entrega.")  
    notes: Optional\[str\] \= Field(None, max\_length=500, description="Notas explicando a mudança de status.")  
    location: Optional\[LocationData\] \= Field(None, description="Localização no momento da atualização de status (opcional).")

\# Schema para Confirmação de Entrega (PATCH /confirm)  
class DeliveryConfirmationPayload(BaseModel):  
    confirmation\_type: str \= Field(..., description="Método de confirmação (ex: 'recipient\_signature', 'photo', 'voice', 'sensor', 'manual\_courier').")  
    recipient\_name: Optional\[str\] \= Field(None, description="Nome da pessoa que recebeu a entrega (se aplicável).")  
    recipient\_document: Optional\[str\] \= Field(None, description="Documento de quem recebeu (se aplicável e permitido).")  
    location: Optional\[LocationData\] \= Field(None, description="Localização no momento da confirmação.")  
    notes: Optional\[str\] \= Field(None, description="Notas adicionais sobre a confirmação.")  
    confirmation\_data: Optional\[Dict\[str, Any\]\] \= Field(None, description="Dados adicionais da confirmação (ex: URL da foto, transcrição de voz, dados do sensor).")

\# Schema Completo para Leitura (GET)  
class DeliveryRead(DeliveryBase):  
    id: str \= Field(..., description="ID único da entrega (ex: MongoDB ObjectId).")  
    \# id: str \= Field(..., alias="\_id") \# Se usar Beanie/Mongo

    tracking\_history: List\[TrackingEvent\] \= Field(\[\], description="Histórico de eventos da entrega.")  
    confirmation\_details: Optional\[Dict\[str, Any\]\] \= Field(None, description="Detalhes da confirmação quando status é ENTREGUE.") \# Armazena o payload da confirmação  
    created\_at: datetime  
    updated\_at: datetime  
    created\_by: Optional\[str\] \= None \# ID do usuário/sistema que criou  
    \# updated\_by: Optional\[str\] \= None \# Quem fez a última atualização (pode estar no último evento do history)

    class Config:  
        orm\_mode \= True  
        \# populate\_by\_name \= True

\# Schema para Filtros de Busca (GET /)  
class DeliveryFilter(BaseModel):  
    status: Optional\[DeliveryStatus\] \= None  
    customer\_profile\_id: Optional\[str\] \= None  
    vendor\_profile\_id: Optional\[str\] \= None  
    assigned\_to\_profile\_id: Optional\[str\] \= None  
    order\_id: Optional\[str\] \= None  
    start\_date: Optional\[date\] \= Field(None, description="Filtrar por data de criação/estimativa inicial (campo definido no serviço)")  
    end\_date: Optional\[date\] \= Field(None, description="Filtrar por data de criação/estimativa final")  
    city: Optional\[str\] \= Field(None, description="Filtrar por cidade de entrega")  
    zip\_code: Optional\[str\] \= Field(None, description="Filtrar por CEP de entrega")  
    is\_active: Optional\[bool\] \= Field(None, description="Filtro especial para buscar entregas 'ativas' (não finalizadas). Lógica no serviço.")

\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/base.py  
\# \================================  
from pydantic import BaseModel, Field  
from pydantic\_settings import BaseSettings, SettingsConfigDict  
from typing import Optional

class MsgDetail(BaseModel):  
    msg: str \= Field(..., description="Mensagem descritiva.")

class Settings(BaseSettings):  
    APP\_NAME: str \= "AgentOS Delivery"  
    LOG\_LEVEL: str \= "INFO"  
    PORT: int \= 8003

    MONGO\_URL: str \= "mongodb://localhost:27017"  
    MONGO\_DB\_NAME: str \= "agentos\_delivery\_db"

    \# URLs de outros serviços  
    PESSOAS\_SERVICE\_URL: Optional\[str\] \= "http://localhost:8001/v1"  
    SALES\_SERVICE\_URL: Optional\[str\] \= "http://localhost:8004/v1" \# Assumindo porta 8004 para Sales  
    BANKING\_SERVICE\_URL: Optional\[str\] \= "http://localhost:8005/v1" \# Assumindo porta 8005 para Banking/Finance

    CORS\_ORIGINS: Optional\[str\] \= "\*"

    model\_config \= SettingsConfigDict(env\_file='.env', env\_file\_encoding='utf-8', extra='ignore')

\`\`\`

\`\`\`python  
\# agentos-delivery/schemas/auth.py (Placeholder Simulado)  
\# \======================================================  
\# Copiado do agentos-pessoas para simular a dependência  
from pydantic import BaseModel  
from typing import List, Optional  
from fastapi import Request, HTTPException, status, Depends

class User(BaseModel):  
    id: str  
    username: str  
    email: Optional\[str\] \= None  
    roles: List\[str\] \= \[\]  
    is\_active: bool \= True  
    profile\_id: Optional\[str\] \= None \# ID do perfil em agentos-pessoas

async def get\_current\_user(request: Request) \-\> User:  
    auth\_header \= request.headers.get("Authorization")  
    \# Adicionar mais tokens simulados conforme necessário  
    if auth\_header \== "Bearer admin-token":  
        return User(id="admin-user-id", username="admin", roles=\["admin", "system"\], profile\_id="admin-profile-id")  
    elif auth\_header \== "Bearer vendedor-token":  
        return User(id="vendedor-user-id", username="vendedor1", roles=\["vendedor"\], profile\_id="vendedor-profile-id")  
    elif auth\_header \== "Bearer estafeta-token":  
         return User(id="estafeta-user-id", username="estafeta1", roles=\["estafeta"\], profile\_id="estafeta-123")  
    elif auth\_header \== "Bearer cliente-token":  
         return User(id="cliente-user-id", username="cliente1", roles=\["cliente"\], profile\_id="cliente-sem-debito")  
    elif auth\_header \== "Bearer system-token":  
        return User(id="system-internal", username="system", roles=\["system"\])  
    else:  
        raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Not authenticated (simulated)")

def require\_role(required\_roles: List\[str\]):  
    async def role\_checker(current\_user: User \= Depends(get\_current\_user)):  
        user\_roles \= set(current\_user.roles)  
        required \= set(required\_roles)  
        if not required.intersection(user\_roles):  
            raise HTTPException(  
                status\_code=status.HTTP\_403\_FORBIDDEN,  
                detail=f"Acesso negado. Requer uma das roles: {', '.join(required\_roles)}",  
            )  
    return role\_checker  
\`\`\`

\`\`\`python  
\# agentos-delivery/models/database.py (Placeholder)  
\# \=================================================  
\# (Mesma estrutura de placeholder dos outros módulos)  
\# from motor.motor\_asyncio import AsyncIOMotorClient  
\# from beanie import init\_beanie  
\# from schemas.base import Settings  
\# from loguru import logger

\# from models.delivery\_model import DeliveryDocument

\# settings \= Settings()

\# async def init\_db():  
\#     logger.info(f"Conectando ao MongoDB: {settings.MONGO\_URL} DB: {settings.MONGO\_DB\_NAME}")  
\#     try:  
\#         client \= AsyncIOMotorClient(settings.MONGO\_URL)  
\#         await client.admin.command('ping')  
\#         await init\_beanie(  
\#             database=client\[settings.MONGO\_DB\_NAME\],  
\#             document\_models=\[  
\#                 DeliveryDocument,  
\#             \]  
\#         )  
\#         logger.success("Conexão com Beanie/MongoDB estabelecida.")  
\#     except Exception as e:  
\#         logger.exception(f"Falha ao conectar/inicializar o banco de dados: {e}")  
\#         raise RuntimeError("Não foi possível inicializar o banco de dados.") from e  
\`\`\`

\`\`\`python  
\# agentos-delivery/models/delivery\_model.py (Placeholder Beanie)  
\# \==============================================================  
\# from beanie import Document, Indexed, Link  
\# from pydantic import Field  
\# from typing import Optional, List, Dict, Any  
\# from datetime import datetime, date  
\# from schemas.delivery import DeliveryStatus, Address, TrackingEvent \# Reusa schemas

\# class DeliveryDocument(Document):  
\#     \# IDs e Referências  
\#     order\_id: Indexed(str)  
\#     customer\_profile\_id: Indexed(str)  
\#     vendor\_profile\_id: Optional\[str\] \= Field(None, index=True)  
\#     assigned\_to\_profile\_id: Optional\[str\] \= Field(None, index=True)

\#     \# Detalhes da Entrega  
\#     delivery\_address: Address  
\#     estimated\_delivery\_date: Optional\[date\] \= Field(None, index=True)  
\#     status: Indexed(DeliveryStatus) \= DeliveryStatus.PENDING  
\#     shipping\_cost: Optional\[float\] \= None  
\#     delivery\_instructions: Optional\[str\] \= None  
\#     package\_details: Optional\[Dict\[str, Any\]\] \= None

\#     \# Rastreamento e Confirmação  
\#     tracking\_history: List\[TrackingEvent\] \= \[\]  
\#     confirmation\_details: Optional\[Dict\[str, Any\]\] \= None

\#     \# Timestamps e Auditoria  
\#     created\_at: datetime \= Field(default\_factory=datetime.utcnow)  
\#     updated\_at: datetime \= Field(default\_factory=datetime.utcnow) \# Atualizado em cada mudança de status/dado  
\#     created\_by: Optional\[str\] \= None

\#     class Settings:  
\#         name \= "deliveries"  
\#         indexes \= \[  
\#             "status", \# Index simples em status  
\#             \[("customer\_profile\_id", 1), ("created\_at", \-1)\], \# Histórico cliente  
\#             \[("assigned\_to\_profile\_id", 1), ("status", 1), ("estimated\_delivery\_date", 1)\], \# Entregas estafeta  
\#             \# Outros índices conforme necessidade de consulta  
\#         \]  
\`\`\`

\`\`\`python  
\# agentos-delivery/services/delivery\_service.py  
\# \=============================================  
from typing import List, Optional, Dict, Any, Union  
from datetime import datetime, date, timezone  
from loguru import logger

from schemas.delivery import (  
    DeliveryCreate, DeliveryRead, DeliveryUpdateStatus, DeliveryFilter,  
    DeliveryStatus, TrackingEvent, LocationData, DeliveryConfirmationPayload, Address  
)  
\# from models.delivery\_model import DeliveryDocument \# Beanie  
\# Integração:  
from services.integration\_service import IntegrationService  
\# Simulação:  
from .simulated\_db import fake\_deliveries\_db, get\_next\_id, update\_timestamp

\# Status finais que indicam que a entrega não está mais "ativa"  
FINAL\_STATUSES \= {DeliveryStatus.DELIVERED, DeliveryStatus.CANCELLED, DeliveryStatus.RETURNED}

class DeliveryService:  
    """ Lógica de negócios para gerenciamento de entregas. """

    def \_\_init\_\_(self):  
        self.integration\_service \= IntegrationService() \# Para validações

    def \_create\_tracking\_event(  
        self,  
        status: DeliveryStatus,  
        notes: Optional\[str\] \= None,  
        location: Optional\[LocationData\] \= None,  
        updater\_profile\_id: Optional\[str\] \= None,  
        timestamp: Optional\[datetime\] \= None  
    ) \-\> TrackingEvent:  
        """ Helper para criar um evento de rastreamento padronizado. """  
        return TrackingEvent(  
            status=status,  
            timestamp=timestamp or datetime.now(timezone.utc),  
            notes=notes,  
            location=location,  
            updated\_by\_profile\_id=updater\_profile\_id  
        )

    def \_parse\_delivery\_read(self, delivery\_data: Dict\[str, Any\]) \-\> DeliveryRead:  
        """ Converte dados do DB (dict) para o schema DeliveryRead. """  
        \# Cuidado com cópias rasas vs profundas se modificar 'delivery\_data'  
        read\_data \= delivery\_data.copy()  
        \# Parsear sub-objetos/datas que podem estar como dict/string no DB simulado  
        if isinstance(read\_data.get("delivery\_address"), dict):  
            read\_data\["delivery\_address"\] \= Address(\*\*read\_data\["delivery\_address"\])  
        if isinstance(read\_data.get("estimated\_delivery\_date"), str):  
            read\_data\["estimated\_delivery\_date"\] \= date.fromisoformat(read\_data\["estimated\_delivery\_date"\])  
        if isinstance(read\_data.get("tracking\_history"), list):  
            parsed\_history \= \[\]  
            for event\_data in read\_data\["tracking\_history"\]:  
                 if isinstance(event\_data.get("timestamp"), str):  
                      event\_data\["timestamp"\] \= datetime.fromisoformat(event\_data\["timestamp"\])  
                 if isinstance(event\_data.get("location"), dict):  
                      event\_data\["location"\] \= LocationData(\*\*event\_data\["location"\])  
                 \# Garante que status seja Enum  
                 event\_data\["status"\] \= DeliveryStatus(event\_data\["status"\])  
                 parsed\_history.append(TrackingEvent(\*\*event\_data))  
            read\_data\["tracking\_history"\] \= parsed\_history  
        \# Parse confirmation\_details se necessário (deixado como dict aqui)  
        \# Garantir que created\_at e updated\_at são datetimes  
        if isinstance(read\_data.get("created\_at"), str):  
             read\_data\["created\_at"\] \= datetime.fromisoformat(read\_data\["created\_at"\])  
        if isinstance(read\_data.get("updated\_at"), str):  
            read\_data\["updated\_at"\] \= datetime.fromisoformat(read\_data\["updated\_at"\])

        return DeliveryRead(\*\*read\_data)  
        \# Com Beanie: return DeliveryRead.model\_validate(delivery\_doc)

    async def \_validate\_delivery\_dependencies(self, delivery\_data: DeliveryCreate, trace\_id: Optional\[str\]) \-\> bool:  
        """ Valida IDs externos (pedido, cliente, vendedor, estafeta). """  
        logger.debug(f"Serviço: Validando dependências para pedido {delivery\_data.order\_id}", extra={"trace\_id": trace\_id})  
        \# Chamar serviço de integração para validar  
        valid\_order \= await self.integration\_service.validate\_order(delivery\_data.order\_id, trace\_id)  
        valid\_customer \= await self.integration\_service.validate\_profile(delivery\_data.customer\_profile\_id, expected\_role="cliente", trace\_id=trace\_id)  
        valid\_vendor \= True \# Vendedor é opcional  
        if delivery\_data.vendor\_profile\_id:  
            valid\_vendor \= await self.integration\_service.validate\_profile(delivery\_data.vendor\_profile\_id, expected\_role="vendedor", trace\_id=trace\_id)  
        valid\_courier \= True \# Estafeta é opcional na criação  
        if delivery\_data.assigned\_to\_profile\_id:  
             valid\_courier \= await self.integration\_service.validate\_profile(delivery\_data.assigned\_to\_profile\_id, expected\_role="estafeta", trace\_id=trace\_id)

        \# Validar pagamento?  
        \# valid\_payment \= await self.integration\_service.validate\_payment\_for\_order(delivery\_data.order\_id, trace\_id)

        if not valid\_order: raise ValueError(f"Pedido ID {delivery\_data.order\_id} inválido ou não encontrado.")  
        if not valid\_customer: raise ValueError(f"Cliente ID {delivery\_data.customer\_profile\_id} inválido ou não é um cliente.")  
        if not valid\_vendor: raise ValueError(f"Vendedor ID {delivery\_data.vendor\_profile\_id} inválido ou não é um vendedor.")  
        if not valid\_courier: raise ValueError(f"Estafeta ID {delivery\_data.assigned\_to\_profile\_id} inválido ou não é um estafeta.")  
        \# if not valid\_payment: raise ValueError(f"Pagamento para pedido {delivery\_data.order\_id} não confirmado.")

        logger.info(f"Dependências validadas para pedido {delivery\_data.order\_id}.", extra={"trace\_id": trace\_id})  
        return True

    async def create\_delivery(self, delivery\_data: DeliveryCreate, creator\_id: Optional\[str\], trace\_id: Optional\[str\]) \-\> Optional\[DeliveryRead\]:  
        """ Cria uma nova entrega após validar dependências. """  
        await self.\_validate\_delivery\_dependencies(delivery\_data, trace\_id) \# Levanta ValueError se inválido

        \# Verificar duplicidade (ex: pela order\_id)  
        \# Com Beanie: existing \= await DeliveryDocument.find\_one(DeliveryDocument.order\_id \== delivery\_data.order\_id)  
        existing \= next((d for d in fake\_deliveries\_db.values() if d\['order\_id'\] \== delivery\_data.order\_id), None)  
        if existing:  
             logger.warning(f"Tentativa de criar entrega duplicada para pedido ID {delivery\_data.order\_id}.", extra={"trace\_id": trace\_id})  
             \# Retornar a existente ou erro? Retornar erro por enquanto.  
             raise ValueError(f"Já existe uma entrega registrada para o pedido {delivery\_data.order\_id}.")

        \# Criação (simulada)  
        delivery\_id \= get\_next\_id("delivery")  
        now \= datetime.now(timezone.utc)  
        status \= DeliveryStatus.ASSIGNED if delivery\_data.assigned\_to\_profile\_id else DeliveryStatus.PENDING

        new\_delivery\_doc \= {  
            "id": delivery\_id,  
            \*\*delivery\_data.model\_dump(), \# Inclui campos do DeliveryCreate  
            "status": status,  
            "tracking\_history": \[\], \# Iniciar vazio, adicionar eventos  
            "confirmation\_details": None,  
            "created\_at": now,  
            "updated\_at": now,  
            "created\_by": creator\_id,  
        }  
        \# Adicionar evento inicial ao histórico  
        initial\_event \= self.\_create\_tracking\_event(  
            status=status,  
            notes="Entrega registrada." \+ (f" Atribuída a {delivery\_data.assigned\_to\_profile\_id}." if status \== DeliveryStatus.ASSIGNED else ""),  
            updater\_profile\_id=creator\_id,  
            timestamp=now  
        )  
        new\_delivery\_doc\["tracking\_history"\].append(initial\_event.model\_dump(mode='json')) \# Armazena como dict

        fake\_deliveries\_db\[delivery\_id\] \= new\_delivery\_doc  
        logger.success(f"Entrega ID {delivery\_id} criada para pedido {delivery\_data.order\_id}", extra={"trace\_id": trace\_id})

        \# Com Beanie:  
        \# doc\_data \= delivery\_data.model\_dump()  
        \# status \= DeliveryStatus.ASSIGNED if doc\_data.get("assigned\_to\_profile\_id") else DeliveryStatus.PENDING  
        \# delivery\_doc \= DeliveryDocument(  
        \#     \*\*doc\_data,  
        \#     status=status,  
        \#     created\_by=creator\_id,  
        \#     created\_at=now,  
        \#     updated\_at=now,  
        \#     tracking\_history=\[\]  
        \# )  
        \# initial\_event \= self.\_create\_tracking\_event(...)  
        \# delivery\_doc.tracking\_history.append(initial\_event)  
        \# await delivery\_doc.insert()  
        \# return self.\_parse\_delivery\_read(delivery\_doc.model\_dump())

        return self.\_parse\_delivery\_read(new\_delivery\_doc)

    def \_check\_permission\_for\_delivery(self, delivery\_data: Dict\[str, Any\], profile\_id: Optional\[str\], roles: List\[str\]) \-\> bool:  
         """ Verifica se o usuário/sistema tem permissão para ver/modificar a entrega. """  
         if "admin" in roles or "system" in roles:  
             return True  
         if "vendedor" in roles and delivery\_data.get("vendor\_profile\_id") \== profile\_id:  
             return True \# Vendedor pode ver/gerenciar as suas vendas  
         if "estafeta" in roles and delivery\_data.get("assigned\_to\_profile\_id") \== profile\_id:  
             return True \# Estafeta pode ver/gerenciar as suas entregas  
         if "cliente" in roles and delivery\_data.get("customer\_profile\_id") \== profile\_id:  
             return True \# Cliente pode ver as suas entregas  
         return False

    async def get\_delivery\_by\_id(self, delivery\_id: str, requester\_profile\_id: Optional\[str\], requester\_roles: List\[str\], trace\_id: Optional\[str\]) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Busca uma entrega por ID e verifica permissão. """  
        logger.debug(f"Serviço: Buscando entrega ID {delivery\_id}", extra={"trace\_id": trace\_id})  
        \# Com Beanie: delivery\_doc \= await DeliveryDocument.get(delivery\_id)  
        delivery\_data \= fake\_deliveries\_db.get(delivery\_id)

        if not delivery\_data:  
            logger.warning(f"Entrega ID {delivery\_id} não encontrada.", extra={"trace\_id": trace\_id})  
            return None \# Not found

        \# Verificar permissão  
        if not self.\_check\_permission\_for\_delivery(delivery\_data, requester\_profile\_id, requester\_roles):  
             logger.warning(f"Acesso negado para profile {requester\_profile\_id} (roles: {requester\_roles}) à entrega {delivery\_id}.", extra={"trace\_id": trace\_id})  
             return False \# Forbidden

        return self.\_parse\_delivery\_read(delivery\_data)

    async def get\_deliveries(  
        self,  
        filters: DeliveryFilter,  
        skip: int,  
        limit: int,  
        exclude\_final\_statuses\_before: Optional\[date\] \= None, \# Filtro especial para /hoje  
        trace\_id: Optional\[str\] \= None  
    ) \-\> List\[DeliveryRead\]:  
        """ Lista entregas com base em filtros complexos. """  
        logger.debug(f"Serviço: Listando entregas com filtros: {filters.model\_dump(exclude\_none=True)}, ExcludeFinalBefore: {exclude\_final\_statuses\_before}", extra={"trace\_id": trace\_id})  
        results \= \[\]

        \# \--- Lógica de Filtragem (Simulada) \---  
        for delivery\_id, data in fake\_deliveries\_db.items():  
            match \= True  
            current\_status \= DeliveryStatus(data\['status'\]) \# Garante Enum

            \# Filtros diretos  
            if filters.status and current\_status \!= filters.status: match \= False  
            if filters.customer\_profile\_id and data.get('customer\_profile\_id') \!= filters.customer\_profile\_id: match \= False  
            if filters.vendor\_profile\_id and data.get('vendor\_profile\_id') \!= filters.vendor\_profile\_id: match \= False  
            if filters.assigned\_to\_profile\_id and data.get('assigned\_to\_profile\_id') \!= filters.assigned\_to\_profile\_id: match \= False  
            if filters.order\_id and data.get('order\_id') \!= filters.order\_id: match \= False

            \# Filtro de Endereço  
            address \= data.get('delivery\_address', {})  
            if filters.city and address.get('city') \!= filters.city: match \= False  
            if filters.zip\_code and address.get('zip\_code') \!= filters.zip\_code: match \= False

            \# Filtro de Data (comparar com created\_at por padrão)  
            compare\_date \= data\['created\_at'\].date()  
            if filters.start\_date and compare\_date \< filters.start\_date: match \= False  
            if filters.end\_date and compare\_date \> filters.end\_date: match \= False

            \# Filtro \`is\_active\` (entregas não finalizadas)  
            if filters.is\_active is True and current\_status in FINAL\_STATUSES: match \= False  
            if filters.is\_active is False and current\_status not in FINAL\_STATUSES: match \= False

            \# Filtro especial para /hoje (excluir finalizadas antes de hoje)  
            if exclude\_final\_statuses\_before and current\_status in FINAL\_STATUSES:  
                 updated\_at\_date \= data\['updated\_at'\].date() \# Data da última atualização (quando foi finalizada)  
                 if updated\_at\_date \< exclude\_final\_statuses\_before:  
                     match \= False \# Exclui finalizadas antigas

            if match:  
                results.append(self.\_parse\_delivery\_read(data))

        \# Ordenar (ex: por data de criação descendente)  
        results.sort(key=lambda d: d.created\_at, reverse=True)

        \# Paginação  
        paginated\_results \= results\[skip : skip \+ limit\]  
        logger.info(f"Busca de entregas encontrou {len(results)} resultados, retornando {len(paginated\_results)}.", extra={"trace\_id": trace\_id})  
        return paginated\_results

        \# Implementação com Beanie seria construindo a query dinamicamente

    def \_is\_valid\_status\_transition(self, current\_status: DeliveryStatus, new\_status: DeliveryStatus, roles: List\[str\]) \-\> bool:  
        """ Define as regras de transição de status permitidas. """  
        is\_admin \= "admin" in roles  
        is\_estafeta \= "estafeta" in roles

        \# Admins podem fazer (quase) tudo? Cuidado com reversão de DELIVERED.  
        if is\_admin:  
             \# Permitir admin cancelar ou retornar a qualquer momento, exceto talvez reverter Delivered?  
             if new\_status in \[DeliveryStatus.CANCELLED, DeliveryStatus.RETURNED\]: return True  
             if current\_status \== DeliveryStatus.DELIVERED and new\_status \!= DeliveryStatus.DELIVERED: return False \# Não permitir reverter entregue?  
             \# return True \# Admin pode forçar outras transições

        \# Transições normais  
        allowed\_transitions \= {  
            DeliveryStatus.PENDING: \[DeliveryStatus.ASSIGNED, DeliveryStatus.CANCELLED\],  
            DeliveryStatus.ASSIGNED: \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.PENDING, DeliveryStatus.CANCELLED\], \# PENDING \= desatribuir  
            DeliveryStatus.IN\_TRANSIT: \[DeliveryStatus.DELIVERY\_ATTEMPTED, DeliveryStatus.DELIVERED, DeliveryStatus.RETURNED, DeliveryStatus.CANCELLED\], \# DELIVERED via confirmação  
            DeliveryStatus.DELIVERY\_ATTEMPTED: \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.RETURNED, DeliveryStatus.CANCELLED, DeliveryStatus.DELIVERED\], \# DELIVERED via confirmação  
            DeliveryStatus.RETURNED: \[\], \# Estado final (exceto por admin)  
            DeliveryStatus.CANCELLED: \[\], \# Estado final (exceto por admin)  
            DeliveryStatus.DELIVERED: \[\], \# Estado final (exceto por admin)  
        }

        valid\_target \= new\_status in allowed\_transitions.get(current\_status, \[\])

        \# Restrições de Role  
        if not valid\_target: return False

        \# Estafeta só pode fazer certas transições  
        if is\_estafeta and not is\_admin:  
            allowed\_for\_estafeta \= \[  
                (DeliveryStatus.ASSIGNED, DeliveryStatus.IN\_TRANSIT),  
                (DeliveryStatus.IN\_TRANSIT, DeliveryStatus.DELIVERY\_ATTEMPTED),  
                (DeliveryStatus.DELIVERY\_ATTEMPTED, DeliveryStatus.IN\_TRANSIT), \# Tentar novamente  
                 \# Confirmação (DELIVERED) é feita por endpoint/lógica separada  
            \]  
            if (current\_status, new\_status) not in allowed\_for\_estafeta:  
                 return False

        return True

    async def update\_status(  
        self, delivery\_id: str, new\_status: DeliveryStatus, notes: Optional\[str\], location: Optional\[LocationData\],  
        updater\_profile\_id: Optional\[str\], updater\_roles: List\[str\], trace\_id: Optional\[str\]  
    ) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Atualiza o status de uma entrega, validando permissão e transição. """  
        logger.debug(f"Serviço: Tentando atualizar status da entrega {delivery\_id} para {new\_status}", extra={"trace\_id": trace\_id})  
        \# Com Beanie: delivery\_doc \= await DeliveryDocument.get(delivery\_id)  
        delivery\_data \= fake\_deliveries\_db.get(delivery\_id)

        if not delivery\_data: return None \# Not found

        \# Checar permissão para \*modificar\* a entrega  
        if not self.\_check\_permission\_for\_delivery(delivery\_data, updater\_profile\_id, updater\_roles):  
             logger.warning(f"Permissão negada para profile {updater\_profile\_id} (roles: {updater\_roles}) atualizar status da entrega {delivery\_id}.", extra={"trace\_id": trace\_id})  
             return False \# Forbidden

        current\_status \= DeliveryStatus(delivery\_data\['status'\])

        \# Validar transição de status  
        if not self.\_is\_valid\_status\_transition(current\_status, new\_status, updater\_roles):  
             logger.warning(f"Transição de status inválida de {current\_status} para {new\_status} para entrega {delivery\_id} por roles {updater\_roles}.", extra={"trace\_id": trace\_id})  
             return False \# Bad Request (Invalid transition)

        \# \--- Atribuição/Desatribuição via mudança de status \---  
        \# Se PENDING \-\> ASSIGNED, precisa validar/salvar o estafeta (idealmente via endpoint dedicado)  
        \# Se ASSIGNED \-\> PENDING, precisa limpar o estafeta  
        assigned\_courier \= delivery\_data.get("assigned\_to\_profile\_id")  
        needs\_courier\_update \= False  
        if new\_status \== DeliveryStatus.ASSIGNED and not assigned\_courier:  
            \# Idealmente, o ID do estafeta viria no payload, não só nas roles do updater  
            \# Vamos assumir que se um estafeta atualiza para IN\_TRANSIT, ele já está atribuído.  
            \# Se um admin atualiza para ASSIGNED, ele deveria ter fornecido o ID via outro campo/rota.  
             logger.warning(f"Tentativa de mudar status para ASSIGNED sem estafeta definido na entrega {delivery\_id}.", extra={"trace\_id": trace\_id})  
             \# return False \# Requer endpoint de atribuição  
             \# Ou atribuir ao updater se ele for estafeta? Perigoso.  
             if "estafeta" in updater\_roles and updater\_profile\_id:  
                 delivery\_data\["assigned\_to\_profile\_id"\] \= updater\_profile\_id  
                 needs\_courier\_update \= True  
             else:  
                  return False \# Não pode atribuir sem saber a quem

        elif new\_status \== DeliveryStatus.PENDING and current\_status \== DeliveryStatus.ASSIGNED:  
            delivery\_data\["assigned\_to\_profile\_id"\] \= None \# Desatribuir  
            needs\_courier\_update \= True

        \# \--- Atualizar Status e Histórico \---  
        now \= datetime.now(timezone.utc)  
        delivery\_data\["status"\] \= new\_status  
        delivery\_data\["updated\_at"\] \= now  
        \# Adicionar evento  
        tracking\_event \= self.\_create\_tracking\_event(  
            status=new\_status,  
            notes=notes,  
            location=location,  
            updater\_profile\_id=updater\_profile\_id,  
            timestamp=now  
        )  
        if not isinstance(delivery\_data.get("tracking\_history"), list): delivery\_data\["tracking\_history"\] \= \[\]  
        delivery\_data\["tracking\_history"\].append(tracking\_event.model\_dump(mode='json'))

        \# Salvar no DB (simulado)  
        update\_timestamp(delivery\_data) \# Helper simulado

        \# Com Beanie:  
        \# update\_payload \= {  
        \#     "status": new\_status,  
        \#     "updated\_at": now,  
        \# }  
        \# if needs\_courier\_update:  
        \#     update\_payload\["assigned\_to\_profile\_id"\] \= delivery\_data\["assigned\_to\_profile\_id"\] \# Novo valor  
        \#  
        \# update\_query \= {  
        \#     "$set": update\_payload,  
        \#     "$push": {"tracking\_history": tracking\_event}  
        \# }  
        \# await delivery\_doc.update(update\_query)  
        \# updated\_doc \= await DeliveryDocument.get(delivery\_id) \# Recarregar

        logger.success(f"Status da entrega {delivery\_id} atualizado para {new\_status}.", extra={"trace\_id": trace\_id})  
        return self.\_parse\_delivery\_read(delivery\_data)

    async def confirm\_delivery(  
        self, delivery\_id: str, confirmation\_data: DeliveryConfirmationPayload,  
        confirmer\_profile\_id: Optional\[str\], confirmer\_roles: List\[str\], trace\_id: Optional\[str\]  
    ) \-\> Union\[DeliveryRead, None, bool\]:  
        """ Processa a confirmação final da entrega. """  
        logger.debug(f"Serviço: Tentando confirmar entrega {delivery\_id}", extra={"trace\_id": trace\_id})  
        \# Com Beanie: delivery\_doc \= await DeliveryDocument.get(delivery\_id)  
        delivery\_data \= fake\_deliveries\_db.get(delivery\_id)

        if not delivery\_data: return None

        \# Checar permissão para confirmar (similar a update\_status, mas focado em estafeta/admin/system)  
        if not self.\_check\_permission\_for\_delivery(delivery\_data, confirmer\_profile\_id, confirmer\_roles):  
             \# Apenas o estafeta atribuído, admin ou sistema podem confirmar  
             is\_system \= "system" in confirmer\_roles  
             is\_assigned \= "estafeta" in confirmer\_roles and delivery\_data.get("assigned\_to\_profile\_id") \== confirmer\_profile\_id  
             if not is\_system and not is\_assigned and not ("admin" in confirmer\_roles):  
                logger.warning(f"Permissão negada para profile {confirmer\_profile\_id} (roles: {confirmer\_roles}) confirmar entrega {delivery\_id}.", extra={"trace\_id": trace\_id})  
                return False

        current\_status \= DeliveryStatus(delivery\_data\['status'\])

        \# Validar se pode confirmar (status atual permite?)  
        allowed\_to\_confirm\_from \= \[DeliveryStatus.IN\_TRANSIT, DeliveryStatus.DELIVERY\_ATTEMPTED\]  
        if current\_status not in allowed\_to\_confirm\_from:  
            logger.warning(f"Não é possível confirmar entrega {delivery\_id}. Status atual: {current\_status}", extra={"trace\_id": trace\_id})  
            return False

        \# \--- Atualizar para ENTREGUE \---  
        now \= datetime.now(timezone.utc)  
        delivery\_data\["status"\] \= DeliveryStatus.DELIVERED  
        delivery\_data\["updated\_at"\] \= now

        \# Armazenar detalhes da confirmação  
        conf\_details \= confirmation\_data.model\_dump(exclude\_unset=True)  
        conf\_details\["confirmed\_at"\] \= now.isoformat()  
        conf\_details\["confirmed\_by\_profile\_id"\] \= confirmer\_profile\_id  
        delivery\_data\["confirmation\_details"\] \= conf\_details

        \# Adicionar evento final ao histórico  
        notes \= f"Entrega confirmada via {confirmation\_data.confirmation\_type}."  
        if confirmation\_data.recipient\_name: notes \+= f" Recebido por: {confirmation\_data.recipient\_name}."  
        if confirmation\_data.notes: notes \+= f" Obs: {confirmation\_data.notes}"  
        tracking\_event \= self.\_create\_tracking\_event(  
            status=DeliveryStatus.DELIVERED,  
            notes=notes,  
            location=confirmation\_data.location,  
            updater\_profile\_id=confirmer\_profile\_id,  
            timestamp=now  
        )  
        if not isinstance(delivery\_data.get("tracking\_history"), list): delivery\_data\["tracking\_history"\] \= \[\]  
        delivery\_data\["tracking\_history"\].append(tracking\_event.model\_dump(mode='json'))

        \# Salvar (simulado)  
        update\_timestamp(delivery\_data)

        \# Com Beanie:  
        \# update\_payload \= {  
        \#     "status": DeliveryStatus.DELIVERED,  
        \#     "updated\_at": now,  
        \#     "confirmation\_details": conf\_details  
        \# }  
        \# update\_query \= {  
        \#     "$set": update\_payload,  
        \#     "$push": {"tracking\_history": tracking\_event}  
        \# }  
        \# await delivery\_doc.update(update\_query)  
        \# updated\_doc \= await DeliveryDocument.get(delivery\_id)

        logger.success(f"Entrega ID {delivery\_id} confirmada com sucesso.", extra={"trace\_id": trace\_id})  
        \# TODO: Disparar notificações pós-entrega (webhook, pub/sub, etc.)  
        \# asyncio.create\_task(self.integration\_service.notify\_delivery\_confirmed(delivery\_id, trace\_id))

        return self.\_parse\_delivery\_read(delivery\_data)

\`\`\`

\`\`\`python  
\# agentos-delivery/services/integration\_service.py  
\# \================================================  
\# Serviço para encapsular chamadas a Pessoas, Sales, Banking  
from typing import Optional, Dict, Any  
from loguru import logger  
import httpx

from schemas.base import Settings  
\# from utils.http\_client import http\_client, make\_internal\_request \# Ideal

\# Simulação:  
from .simulated\_db import fake\_pessoas\_externas\_db, fake\_orders\_externas\_db, fake\_payments\_externas\_db

settings \= Settings()

class IntegrationService:  
    """ Lida com chamadas para outros serviços AgentOS. """

    async def validate\_profile(self, profile\_id: str, expected\_role: Optional\[str\] \= None, trace\_id: Optional\[str\] \= None) \-\> bool:  
        """ Valida se um perfil existe, está ativo e (opcionalmente) tem a role esperada em Pessoas. """  
        logger.debug(f"Integração: Validando perfil {profile\_id}, Role Esperada: {expected\_role}", extra={"trace\_id": trace\_id})  
        if not settings.PESSOAS\_SERVICE\_URL:  
            logger.error("URL do serviço Pessoas não configurada.", extra={"trace\_id": trace\_id}); return False

        \# Simulação:  
        profile\_data \= fake\_pessoas\_externas\_db.get(profile\_id)  
        if not profile\_data or not profile\_data.get("is\_active"):  
            logger.warning(f"Perfil {profile\_id} não encontrado ou inativo na simulação externa.", extra={"trace\_id": trace\_id})  
            return False  
        if expected\_role and expected\_role not in profile\_data.get("tipos", \[\]):  
            logger.warning(f"Perfil {profile\_id} não possui a role esperada '{expected\_role}'. Roles: {profile\_data.get('tipos')}", extra={"trace\_id": trace\_id})  
            return False  
        logger.info(f"Perfil {profile\_id} validado com sucesso (simulação).", extra={"trace\_id": trace\_id})  
        return True

        \# Implementação Real:  
        \# endpoint \= f"/integrations/profile/{profile\_id}" \# Endpoint que retorna dados básicos  
        \# \# Ou endpoint específico de validação: f"/integrations/profile/{profile\_id}/validate\_role/{expected\_role}"  
        \# try:  
        \#     \# response \= await make\_internal\_request("GET", settings.PESSOAS\_SERVICE\_URL, endpoint, trace\_id=trace\_id)  
        \#     \# Lógica para verificar status 200 e roles na resposta  
        \#     return True \# Se valido  
        \# except httpx.HTTPStatusError as e:  
        \#      if e.response.status\_code \== 404: return False \# Não encontrado  
        \#      logger.error(...) \# Outros erros  
        \#      return False  
        \# except Exception as e:  
        \#      logger.exception(...)  
        \#      return False

    async def validate\_order(self, order\_id: str, trace\_id: Optional\[str\]) \-\> bool:  
        """ Valida se um pedido existe e está em status 'pronto para envio' em Sales. """  
        logger.debug(f"Integração: Validando pedido {order\_id}", extra={"trace\_id": trace\_id})  
        if not settings.SALES\_SERVICE\_URL:  
             logger.error("URL do serviço Sales não configurada.", extra={"trace\_id": trace\_id}); return False

        \# Simulação:  
        order\_data \= fake\_orders\_externas\_db.get(order\_id)  
        if order\_data and order\_data.get("status") \== "READY\_FOR\_SHIPPING":  
             logger.info(f"Pedido {order\_id} validado com sucesso (simulação).", extra={"trace\_id": trace\_id})  
             return True  
        logger.warning(f"Pedido {order\_id} não encontrado ou não está pronto para envio na simulação externa. Status: {order\_data.get('status') if order\_data else 'N/A'}", extra={"trace\_id": trace\_id})  
        return False

        \# Implementação Real:  
        \# endpoint \= f"/integrations/orders/{order\_id}/status" \# Exemplo  
        \# try:  
        \#     \# response \= await make\_internal\_request("GET", settings.SALES\_SERVICE\_URL, endpoint, trace\_id=trace\_id)  
        \#     \# return response.status\_code \== 200 and response.json().get("status") \== "READY\_FOR\_SHIPPING"  
        \# except Exception: return False

    async def validate\_payment\_for\_order(self, order\_id: str, trace\_id: Optional\[str\]) \-\> bool:  
        """ Valida se o pagamento associado ao pedido foi confirmado em Banking/Finance. """  
        logger.debug(f"Integração: Validando pagamento para pedido {order\_id}", extra={"trace\_id": trace\_id})  
        if not settings.BANKING\_SERVICE\_URL:  
             logger.error("URL do serviço Banking/Finance não configurada.", extra={"trace\_id": trace\_id}); return False

        \# Simulação:  
        payment\_data \= fake\_payments\_externas\_db.get(order\_id) \# Assume chave é order\_id  
        if payment\_data and payment\_data.get("status") \== "CONFIRMED":  
             logger.info(f"Pagamento para pedido {order\_id} validado com sucesso (simulação).", extra={"trace\_id": trace\_id})  
             return True  
        logger.warning(f"Pagamento para pedido {order\_id} não encontrado ou não confirmado na simulação externa. Status: {payment\_data.get('status') if payment\_data else 'N/A'}", extra={"trace\_id": trace\_id})  
        return False

        \# Implementação Real:  
        \# endpoint \= f"/integrations/payments/by\_order/{order\_id}" \# Exemplo  
        \# try:  
        \#     \# response \= await make\_internal\_request("GET", settings.BANKING\_SERVICE\_URL, endpoint, trace\_id=trace\_id)  
        \#     \# return response.status\_code \== 200 and response.json().get("status") \== "CONFIRMED"  
        \# except Exception: return False

    async def notify\_delivery\_confirmed(self, delivery\_id: str, trace\_id: Optional\[str\]):  
        """ Notifica outros serviços (ex: Sales) que a entrega foi confirmada. """  
        logger.info(f"Integração: Notificando confirmação da entrega {delivery\_id}", extra={"trace\_id": trace\_id})  
        \# Exemplo: Chamar Sales para atualizar o status final do pedido  
        if settings.SALES\_SERVICE\_URL:  
             \# endpoint \= f"/integrations/orders/delivery\_confirmed"  
             \# payload \= {"delivery\_id": delivery\_id, "status": "COMPLETED"}  
             \# try:  
             \#      await make\_internal\_request("POST", settings.SALES\_SERVICE\_URL, endpoint, json=payload, trace\_id=trace\_id)  
             \#      logger.info(f"Notificação de confirmação enviada para Sales para entrega {delivery\_id}.", extra={"trace\_id": trace\_id})  
             \# except Exception as e:  
             \#      logger.error(f"Falha ao notificar Sales sobre confirmação da entrega {delivery\_id}: {e}", extra={"trace\_id": trace\_id})  
             pass \# Simulação não faz nada  
        else:  
            logger.warning("Sales Service URL não configurado, não foi possível notificar.", extra={"trace\_id": trace\_id})

        \# Poderia notificar outros sistemas aqui também (ex: via Pub/Sub)  
\`\`\`

\`\`\`python  
\# agentos-delivery/services/simulated\_db.py  
\# \=========================================  
from datetime import datetime, timezone, date, timedelta  
from typing import Dict, Any

\# \--- Banco de Dados Falso para Delivery \---  
fake\_deliveries\_db: Dict\[str, Dict\[str, Any\]\] \= {}

\# \--- Simulação de Dados Externos (Pessoas, Sales, Banking) \---  
fake\_pessoas\_externas\_db: Dict\[str, Dict\[str, Any\]\] \= {  
    "admin-profile-id": {"nome\_completo": "Admin Delivery", "tipos": \["admin"\], "is\_active": True},  
    "vendedor-profile-id": {"nome\_completo": "Vendedor Delivery", "tipos": \["vendedor"\], "is\_active": True},  
    "estafeta-123": {"nome\_completo": "Estafeta Rápido", "tipos": \["estafeta"\], "is\_active": True},  
    "estafeta-456": {"nome\_completo": "Estafeta Cuidadoso", "tipos": \["estafeta"\], "is\_active": True},  
    "cliente-sem-debito": {"nome\_completo": "Cliente Feliz", "tipos": \["cliente"\], "is\_active": True},  
    "cliente-inativo": {"nome\_completo": "Cliente Sumido", "tipos": \["cliente"\], "is\_active": False},  
}

fake\_orders\_externas\_db: Dict\[str, Dict\[str, Any\]\] \= {  
    "ORDER-1001": {"status": "READY\_FOR\_SHIPPING", "total\_value": 150.0, "customer\_id": "cliente-sem-debito"},  
    "ORDER-1002": {"status": "PROCESSING", "total\_value": 200.0, "customer\_id": "cliente-sem-debito"},  
    "ORDER-1003": {"status": "READY\_FOR\_SHIPPING", "total\_value": 50.0, "customer\_id": "cliente-sem-debito"},  
    "ORDER-INVALID": {"status": "CANCELLED", "total\_value": 10.0, "customer\_id": "cliente-inativo"},  
}

fake\_payments\_externas\_db: Dict\[str, Dict\[str, Any\]\] \= {  
    "ORDER-1001": {"status": "CONFIRMED", "method": "credit\_card"},  
    "ORDER-1003": {"status": "PENDING", "method": "pix"}, \# Pagamento pendente  
}

\# \--- Helpers \---  
\_next\_delivery\_id \= 1

def get\_next\_id(type: str \= "item") \-\> str:  
    global \_next\_delivery\_id  
    if type \== "delivery":  
        new\_id \= f"DELIVERY-SIM-{\_next\_delivery\_id}"  
        \_next\_delivery\_id \+= 1  
        return new\_id  
    else:  
        return f"sim-id-{datetime.now().strftime('%f')}"

def update\_timestamp(record: Dict\[str, Any\]):  
    record\["updated\_at"\] \= datetime.now(timezone.utc)

def reset\_delivery\_db():  
    global fake\_deliveries\_db, \_next\_delivery\_id  
    fake\_deliveries\_db \= {}  
    \_next\_delivery\_id \= 1  
    print("Simulated Delivery DB reset.")

\# Seed com dados?  
def seed\_delivery\_db():  
    now \= datetime.now(timezone.utc)  
    addr1 \= {"street": "Rua das Flores", "number": "123", "city": "São Paulo", "state": "SP", "zip\_code": "01001-001"}  
    addr2 \= {"street": "Av Principal", "complement": "Apto 45", "city": "Rio de Janeiro", "state": "RJ", "zip\_code": "20040-001"}

    \# Entrega Pendente  
    did1 \= get\_next\_id("delivery")  
    fake\_deliveries\_db\[did1\] \= {  
        "id": did1, "order\_id": "ORDER-1001", "customer\_profile\_id": "cliente-sem-debito", "vendor\_profile\_id": "vendedor-profile-id",  
        "delivery\_address": addr1, "estimated\_delivery\_date": (now \+ timedelta(days=2)).date().isoformat(), "status": "PENDENTE",  
        "assigned\_to\_profile\_id": None, "shipping\_cost": 15.50, "delivery\_instructions": "Entregar na portaria.",  
        "package\_details": {"weight\_kg": 0.8}, "tracking\_history": \[{"status": "PENDENTE", "timestamp": now.isoformat(), "notes": "Entrega registrada."}\],  
        "confirmation\_details": None, "created\_at": now, "updated\_at": now, "created\_by": "system-internal"  
    }

    \# Entrega Atribuída  
    did2 \= get\_next\_id("delivery")  
    t\_assign \= now \- timedelta(hours=1)  
    fake\_deliveries\_db\[did2\] \= {  
        "id": did2, "order\_id": "ORDER-1003", "customer\_profile\_id": "cliente-sem-debito", "vendor\_profile\_id": "vendedor-profile-id",  
        "delivery\_address": addr2, "estimated\_delivery\_date": (now \+ timedelta(days=1)).date().isoformat(), "status": "ATRIBUIDA",  
        "assigned\_to\_profile\_id": "estafeta-123", "shipping\_cost": 22.0, "delivery\_instructions": None,  
        "package\_details": {"weight\_kg": 2.1, "dimensions\_cm": "40x30x20"},  
        "tracking\_history": \[  
            {"status": "PENDENTE", "timestamp": (t\_assign \- timedelta(hours=1)).isoformat(), "notes": "Entrega registrada."},  
            {"status": "ATRIBUIDA", "timestamp": t\_assign.isoformat(), "notes": "Atribuído ao estafeta estafeta-123."}  
        \],  
        "confirmation\_details": None, "created\_at": now \- timedelta(hours=2), "updated\_at": t\_assign, "created\_by": "system-internal"  
    }

\# seed\_delivery\_db() \# Descomentar para popular

\`\`\`

\`\`\`python  
\# agentos-delivery/utils/\_\_init\_\_.py  
\# \==================================  
\# (Vazio por enquanto, para helpers específicos do Delivery)  
\`\`\`

\`\`\`python  
\# agentos-delivery/logs/logger.py  
\# \===============================  
\# (Reutiliza o mesmo padrão dos outros módulos)

\# Assume que existe uma lib compartilhada 'shared\_utils' ou similar  
\# from shared\_utils.logging import logger  
\# from loguru import logger \# Ou importa diretamente se configurado globalmente

\# Placeholder:  
from loguru import logger  
import sys

logger.remove()  
logger.add(sys.stderr, level="DEBUG", format="{time} {level} {message}")  
logger.info("Logger (placeholder) inicializado para agentos-delivery.")

\_\_all\_\_ \= \["logger"\]  
\`\`\`

\`\`\`text  
\# agentos-delivery/requirements.txt  
\# \=================================  
\# Dependências específicas do Delivery.  
\# As básicas (FastAPI, Uvicorn, etc.) são assumidas como fornecidas.

\# Se usar Beanie/Mongo:  
\# beanie\>=1.20.0,\<2.0.0  
\# motor\>=3.0.0,\<4.0.0  
\# pymongo\>=4.0.0,\<5.0.0

\# Se precisar de validação/formatação de CEP ou Endereços Brasileiros:  
\# (Existem libs como pycep-correios, mas podem adicionar dependência externa)

\# Se houver lógica de roteamento/mapas:  
\# geopy\>=2.0.0,\<3.0.0  
\# (Ou bibliotecas de APIs específicas: googlemaps, mapbox)

\# NOTA: Manter enxuto.  
\`\`\`

\---

Engenheira, o serviço \`agentos-delivery\` foi concluído. Ele contém:

\*   \`main.py\`: Configuração padrão do FastAPI e middlewares.  
\*   \`routes/delivery\_routes.py\`: Endpoints para criar, atualizar status, confirmar, listar entregas (ativas, por cliente, por estafeta/hoje) e obter detalhes. Autenticação por roles aplicada.  
\*   \`schemas/\`: Modelos Pydantic para Entrega (incluindo Endereço, Localização, Histórico), Payloads de atualização/confirmação e Filtros.  
\*   \`models/\`: Placeholders para modelo Beanie (\`DeliveryDocument\`).  
\*   \`services/\`: Lógica de negócio para criar entregas (validando dependências), atualizar status (com regras de transição e permissão), confirmar entrega, e buscar/filtrar entregas. Serviço de integração simulado para Pessoas, Sales e Banking. DB simulado incluído.  
\*   \`utils/\` e \`logs/logger.py\`: Estrutura padrão.  
\*   \`requirements.txt\`: Lista dependências específicas.

Com isso, os três microsserviços (\`agentos-pessoas\`, \`agentos-office\`, \`agentos-delivery\`) estão estruturados conforme a arquitetura definida, prontos para a implementação final do banco de dados, integrações reais e deploy no ambiente da VoulezVous.

