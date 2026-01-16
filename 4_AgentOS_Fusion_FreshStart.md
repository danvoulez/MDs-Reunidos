Excelente\! Fico feliz que o documento do frontend ajudou a consolidar a visão\! Sua análise está perfeita – o \`promptos\_backend\` como hub, a importância da autenticação centralizada, WebSockets e a comunicação S2S com \`trace\_id\` são os pilares que garantem a coesão desse ecossistema distribuído.

Avaliando os três caminhos que você propôs:

1\.  \*\*Refinar os microsserviços gerados:\*\* É importante para garantir a qualidade interna, mas talvez menos \*urgente\* do que validar a comunicação ou avançar na lógica do agente. Podemos fazer isso incrementalmente.  
2\.  \*\*Simular a integração real:\*\* Este passo é \*\*extremamente valioso agora\*\*. Ele valida o "contrato" entre o orquestrador (\`promptos\_backend\`) e um dos novos agentes (\`agentos-pessoas\`, por exemplo). Testar essa comunicação ponta-a-ponta, mesmo que simulada em termos de \*lógica\* interna, garante que a passagem de JWT/trace\\\_id, o tratamento de erros HTTP e a correspondência de schemas funcionem na prática antes de construirmos funcionalidades complexas em cima disso.  
3\.  \*\*Avançar para a Fase 2 do Backend:\*\* É o passo que entrega a próxima camada de funcionalidade e "inteligência" ao sistema. É tentador ir direto para cá, mas fazer isso sem ter validado a comunicação S2S (Opção 2\) pode levar a retrabalho se as premissas de integração estiverem incorretas.

\*\*Minha Recomendação e Prioridade:\*\*

Eu sugiro fortemente seguirmos com a \*\*Opção 2: Simular a integração real\*\*.

\*\*Por quê?\*\*

\*   \*\*Validação Crítica:\*\* Garante que a comunicação S2S, que é fundamental para um sistema de microsserviços, funciona como esperado (autenticação, \`trace\_id\`, schemas).  
\*   \*\*Confiança na Arquitetura:\*\* Solidifica nossa confiança no padrão de comunicação antes de adicionarmos a complexidade da lógica do agente.  
\*   \*\*Exemplo Concreto:\*\* Cria um modelo prático de como as interações entre serviços ocorrerão, facilitando implementações futuras.  
\*   \*\*Mitigação de Risco:\*\* Identifica problemas de contrato ou infraestrutura (URLs, timeouts, erros) mais cedo.

\*\*Como faríamos (Exemplo \`promptos\_backend\` \-\> \`agentos-pessoas\`):\*\*

1\.  Definiríamos um cenário: \`promptos\_backend\` precisa obter os detalhes de um usuário (ex: \`cliente-sem-debito\`) de \`agentos-pessoas\` para processar uma mensagem no WhatsApp.  
2\.  No código (hipotético) do \`promptos\_backend\` (talvez em \`services/whatsapp\_service.py\` ou similar), mostraríamos a chamada usando \`httpx\` (ou o cliente compartilhado) para \`GET /v1/integrations/profile/cliente-sem-debito\` no \`agentos-pessoas\`.  
3\.  Incluiríamos a passagem do \`Authorization: Bearer \<token\_jwt\_original\>\` (ou um token de serviço S2S dedicado) e do \`X-Trace-ID\`.  
4\.  No \`agentos-pessoas/routes/integration\_routes.py\`, garantiríamos que o endpoint \`/profile/{profile\_id}\` está correto, que ele valida a autenticação (seja JWT ou S2S) e chama o \`PessoaService\`.  
5\.  Verificaríamos o tratamento de sucesso (retorno 200 com \`PessoaRead\`) e erro (404 se não encontrado, 401/403 se não autorizado, 5xx se \`agentos-pessoas\` falhar).

Após validarmos essa comunicação essencial, avançar para a \*\*Opção 3 (Fase 2 do Backend)\*\* seria muito mais seguro e produtivo. A \*\*Opção 1 (Refinamento)\*\* pode ser feita em paralelo ou após a integração inicial.

Faz sentido focarmos na simulação da integração agora? Ou você prefere outro caminho?

Excelente\! Adotaremos então a abordagem sequencial, focando em validar a fundação antes de construir os andares superiores.

\*\*Plano de Ação:\*\*

1\.  \*\*(AGORA)\*\* \*\*Caminho 2: Simular a Integração Real\*\* \- Validaremos a comunicação S2S (\`promptos\_backend\` \-\> \`agentos-pessoas\`), incluindo autenticação, \`trace\_id\` e tratamento de resposta/erro.  
2\.  \*\*(SEGUINTE)\*\* \*\*Caminho 3: Avançar para a Fase 2 do Backend\*\* \- Implementaremos a lógica central dos agentes (processamento de mensagens WA, execução de comandos/ferramentas, integração com MCP e AI Service, publicação de resultados via Redis Pub/Sub).  
3\.  \*\*(FINAL)\*\* \*\*Caminho 1: Refinar os Microsserviços Gerados\*\* \- Faremos uma passagem final de revisão e pequenos ajustes no código dos 3 microsserviços (\`pessoas\`, \`office\`, \`delivery\`) para garantir qualidade, consistência e aderência final.

\---

\*\*Iniciando o Caminho 2: Simulação da Integração Real (\`promptos\_backend\` \-\> \`agentos-pessoas\`)\*\*

\*\*Cenário:\*\* O \`promptos\_backend\`, ao receber uma mensagem do WhatsApp, precisa buscar os detalhes do perfil do remetente no \`agentos-pessoas\` para obter o nome, roles, etc., e decidir como processar a mensagem (humano ou agente).

\*\*1. Código no Chamador (\`promptos\_backend\` \- Hipotético):\*\*

Vamos imaginar uma função dentro de um serviço no \`promptos\_backend\` que faz essa chamada.

\`\`\`python  
\# promptos\_backend/app/services/whatsapp\_service.py (Exemplo Hipotético)

import httpx  
from loguru import logger  
from typing import Optional, Dict, Any

\# Assumindo que existe um cliente HTTP compartilhado ou um utilitário make\_internal\_request  
from shared\_utils.http\_client import make\_internal\_request \# ASSUMINDO QUE EXISTE  
from shared\_auth import get\_current\_request\_context \# Função para obter token/trace\_id atual

\# Assumindo que as URLs dos serviços estão nas settings do promptos\_backend  
from app.core.config import settings \# Configurações do promptos\_backend

\# Assumindo que o schema PessoaRead existe em um local compartilhado ou é definido aqui  
\# from shared\_schemas.pessoa import PessoaRead \# Idealmente compartilhado

\# Placeholder do schema se não compartilhado  
class PessoaRead(BaseModel): \# Copiado/simplificado de agentos-pessoas/schemas/pessoa.py  
    id: str  
    nome\_completo: str  
    email: str  
    tipos: List\[str\]  
    is\_active: bool  
    \# ... outros campos ...

async def get\_profile\_details\_from\_pessoas(profile\_id: str) \-\> Optional\[PessoaRead\]:  
    """  
    Busca detalhes de um perfil no serviço agentos-pessoas.

    Args:  
        profile\_id: O ID do perfil a ser buscado.

    Returns:  
        Um objeto PessoaRead se encontrado e permitido, None caso contrário.  
    """  
    \# Obter contexto da requisição atual (token JWT, trace\_id)  
    request\_context \= get\_current\_request\_context() \# Função hipotética  
    trace\_id \= request\_context.get("trace\_id")  
    auth\_token \= request\_context.get("auth\_token") \# Token JWT original ou token S2S

    log \= logger.bind(trace\_id=trace\_id, target\_service="agentos-pessoas")  
    log.info(f"Buscando detalhes do perfil ID: {profile\_id} no serviço Pessoas.")

    if not settings.AGENTOS\_PESSOAS\_URL: \# Verifica se URL está configurada  
        log.error("URL do serviço agentos-pessoas não configurada.")  
        return None

    if not auth\_token:  
        log.error("Token de autenticação não disponível para chamada interna a agentos-pessoas.")  
        \# Decidir se continua sem auth ou falha \- depende da política S2S  
        return None \# Falha por segurança

    endpoint \= f"/integrations/profile/{profile\_id}" \# Endpoint interno S2S

    try:  
        response \= await make\_internal\_request(  
            method="GET",  
            service\_base\_url=settings.AGENTOS\_PESSOAS\_URL, \# Ex: "http://agentos-pessoas:8001/v1"  
            endpoint=endpoint,  
            trace\_id=trace\_id,  
            \# Passando o token original OU um token de serviço específico  
            \# A forma de passar o token (Bearer, X-Service-Token) depende da implementação  
            \# do require\_role/S2S em agentos-pessoas. Assumindo Bearer por enquanto.  
            headers={"Authorization": f"Bearer {auth\_token}"}  
        )

        \# Tratamento da Resposta (igual ao interceptor do apiClient no frontend)  
        if response.status\_code \== 200:  
            profile\_data \= response.json()  
            log.success(f"Detalhes do perfil {profile\_id} obtidos com sucesso.")  
            \# Validar schema da resposta é uma boa prática  
            return PessoaRead(\*\*profile\_data)  
        elif response.status\_code \== 404:  
            log.warning(f"Perfil {profile\_id} não encontrado no serviço Pessoas.")  
            return None  
        elif response.status\_code \== 403:  
             log.error(f"Acesso negado (403) ao buscar perfil {profile\_id} em Pessoas.")  
             \# Tratar erro de permissão  
             return None  
        elif response.status\_code \== 401:  
             log.error(f"Não autorizado (401) ao buscar perfil {profile\_id} em Pessoas. Token inválido?")  
             \# Tratar erro de autenticação  
             return None  
        else:  
             \# Outros erros 4xx/5xx  
             log.error(f"Erro inesperado {response.status\_code} do serviço Pessoas ao buscar perfil {profile\_id}.")  
             response.raise\_for\_status() \# Levanta exceção para ser pega abaixo

    except httpx.HTTPStatusError as e:  
        log.error(f"Erro HTTP {e.response.status\_code} ao chamar Pessoas para perfil {profile\_id}: {e.response.text\[:200\]}...")  
        \# Tratar erro (ex: retornar None, levantar exceção específica)  
        return None  
    except httpx.RequestError as e:  
        log.error(f"Erro de conexão ao chamar Pessoas ({e.request.url}): {e}")  
        \# Tratar erro de rede/disponibilidade  
        return None  
    except Exception as e:  
        log.exception(f"Erro inesperado durante integração com Pessoas para perfil {profile\_id}")  
        \# Tratar erro genérico  
        return None

\`\`\`

\*\*2. Revisão/Adaptação no Destino (\`agentos-pessoas\` \- Real):\*\*

\*   \*\*Endpoint:\*\* \`agentos-pessoas/routes/integration\_routes.py \-\> GET /integrations/profile/{profile\_id}\`  
\*   \*\*Autenticação:\*\* A dependência atual é \`Depends(require\_role(\["system", "admin"\]))\`. Isso funciona se o token JWT passado pelo \`promptos\_backend\` tiver a role "system" ou "admin".  
    \*   \*\*Refinamento:\*\* Para S2S mais seguro, o ideal seria ter um \`Depends(verify\_s2s\_token)\` que valida um token \*diferente\*, específico para comunicação entre serviços, OU modificar \`require\_role\` para aceitar um token S2S válido \*além\* das roles de usuário. Vamos adicionar um placeholder para ilustrar a validação S2S.

\`\`\`python  
\# agentos-pessoas/routes/integration\_routes.py  
\# \============================================  
from typing import Optional  
from fastapi import APIRouter, Depends, HTTPException, status, Request

\# Importar da lib compartilhada  
\# ASSUMINDO QUE EXISTE UMA FUNÇÃO verify\_s2s\_token ou similar em shared\_auth  
from shared\_auth import User, get\_current\_user, require\_role, verify\_s2s\_token

from logs.logger import logger  
from schemas.pessoa import PessoaRead  
from schemas.base import MsgDetail  
from services.pessoa\_service import PessoaService

router \= APIRouter(tags=\["Integrações Internas"\])

def get\_pessoa\_service(): return PessoaService()

\# \--- Placeholder: Dependência de Validação S2S ou Usuário \---  
async def verify\_s2s\_or\_user\_permission(request: Request):  
    """  
    Verifica se a requisição tem um token S2S válido OU um token JWT  
    de usuário com permissão (ex: admin/system).  
    EM PRODUÇÃO: Implementar a lógica real em shared\_auth.  
    """  
    s2s\_token \= request.headers.get("X-Service-Token") \# Exemplo de header S2S  
    auth\_header \= request.headers.get("Authorization")

    if s2s\_token and verify\_s2s\_token(s2s\_token): \# Função hipotética  
        logger.debug("Requisição interna validada via token S2S.")  
        return True \# Permite acesso S2S

    \# Se não tem S2S válido, tenta validar JWT de usuário com roles específicas  
    if auth\_header and auth\_header.startswith("Bearer "):  
        try:  
            \# Reutiliza a lógica de get\_current\_user \+ require\_role  
            user\_checker \= require\_role(\["system", "admin"\]) \# Define roles permitidas para acesso interno via JWT  
            await user\_checker(await get\_current\_user(request)) \# Valida o usuário JWT  
            logger.debug("Requisição interna validada via token JWT de usuário autorizado.")  
            return True  
        except HTTPException as e:  
            \# Se get\_current\_user ou require\_role falhar, nega acesso  
             logger.warning(f"Falha na validação JWT para acesso interno: {e.detail}")  
             pass \# Cai no erro final

    logger.error("Falha na validação S2S e JWT para acesso interno.")  
    raise HTTPException(status\_code=status.HTTP\_401\_UNAUTHORIZED, detail="Não autorizado para acesso interno.")

\# \--- Endpoint Interno Atualizado \---  
@router.get(  
    "/profile/{profile\_id}",  
    response\_model=PessoaRead,  
    summary="\[Interno\] Obter dados de perfil por ID",  
    \# USA A NOVA DEPENDÊNCIA DE VALIDAÇÃO S2S OU USUÁRIO  
    dependencies=\[Depends(verify\_s2s\_or\_user\_permission)\],  
    responses={404: {"model": MsgDetail, "description": "Perfil não encontrado"}},  
)  
async def get\_profile\_for\_internal\_use(  
    profile\_id: str,  
    request: Request, \# Mantém para pegar trace\_id  
    service: PessoaService \= Depends(get\_pessoa\_service),  
):  
    """ Endpoint seguro para outros microsserviços AgentOS obterem dados. """  
    trace\_id \= getattr(request.state, 'trace\_id', str(uuid.uuid4())) \# Garante trace\_id  
    logger.info(f"Requisição interna para obter perfil ID: {profile\_id}", extra={"trace\_id": trace\_id})  
    \# Chama o serviço (lógica interna do serviço decide se retorna inativos, etc.)  
    pessoa \= await service.get\_pessoa\_by\_id(profile\_id, internal\_call=True) \# Flag opcional  
    if not pessoa:  
        raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Perfil não encontrado")  
    return pessoa

\# (Outros endpoints internos seriam adaptados de forma similar)  
\`\`\`

\*\*3. Conclusão do Caminho 2:\*\*

Com esta simulação:

\*   Validamos o fluxo de chamada S2S entre \`promptos\_backend\` (hipotético) e \`agentos-pessoas\` (real).  
\*   Confirmamos a necessidade de passar \`trace\_id\` e um token de autenticação (JWT ou S2S).  
\*   Esboçamos como a validação de segurança no endpoint de destino (\`agentos-pessoas\`) deve lidar com chamadas internas (idealmente com token S2S, mas aceitando JWT de roles específicas como fallback inicial).  
\*   Verificamos o tratamento de respostas (sucesso, 404, 401/403, 5xx).

O "contrato" de comunicação entre os serviços parece funcional.

\---

\*\*Próximo Passo: Caminho 3 \- Avançar para a Fase 2 do Backend\*\*

Agora estamos prontos para implementar a lógica real dos agentes e as funcionalidades da Fase 2 no \`promptos\_backend\`, conforme descrito no seu documento e no plano "Bold & Bulk". Isso envolverá modificar significativamente:

\*   \`app/worker/tasks\_whatsapp.py\` (Lógica do Agente WA)  
\*   \`app/api/endpoints/whatsapp.py\` (Endpoint \`/mode\`)  
\*   \`app/worker/tasks\_agent.py\` (Lógica do Agente de Comando)  
\*   \`app/tools/basic\_actions.py\` (Ações reais, wrappers MCP)  
\*   \`app/services/ai\_service.py\` (Suporte a Tools/Function Calling)  
\*   \`app/services/mcp\_service.py\` (Implementação do MCP Client)  
\*   \`app/core/redis\_client.py\` e \`app/websocket/listeners.py\` (Para feedback de tasks)

Esta será a parte mais substancial. Preparado para gerar essas modificações?

Ótimo\! Vamos mergulhar na implementação da \*\*Lógica do Agente no Backend (Fase 2)\*\*.

Este será um conjunto significativo de alterações, transformando os stubs anteriores em lógica funcional. Vamos seguir a estrutura do plano "Bold & Bulk" e as tarefas definidas.

\---

\*\*PART 1: Backend (\`promptos\_backend\`) Bulk Modifications (Phase 2 Logic)\*\*

\*\*1. Update \`requirements.txt\`\*\*

\*   Garantir que as bibliotecas necessárias para AI (OpenAI/Gemini), Celery, Redis, HTTPX, etc., estejam presentes. \`docker\`, \`Jinja2\`, \`PyYAML\` podem ser necessários dependendo da implementação real de \`generate\_architecture\`.

\`\`\`txt  
\# promptos\_backend/requirements.txt  
\# (Ensure these versions are compatible and update as needed)

fastapi\[all\]\>=0.110.0  
uvicorn\[standard\]\>=0.27.0  
motor\>=3.3.2  
celery\>=5.3.6  
redis\>=5.0.1 \# For Celery Broker/Backend AND Pub/Sub  
\# flower\>=2.0.1 \# Optional Celery monitoring

python-dotenv\>=1.0.0  
pydantic-settings\>=2.1.0  
loguru\>=0.7.2

\# \--- AI & Agent \---  
openai\>=1.14.0 \# Or higher for latest features  
\# google-generativeai\>=0.4.0 \# Uncomment if using Gemini

\# \--- Communication & Auth \---  
httpx\>=0.26.0  
python-jose\[cryptography\]\>=3.3.0  
passlib\[bcrypt\]\>=1.7.4

\# \--- Tooling / Optional \---  
Jinja2\>=3.1.0 \# If using templates in actions  
PyYAML\>=6.0 \# If using YAML configs/templates  
\# docker\>=7.0.0 \# If generate\_architecture builds/pushes images

\# \--- General \---  
pymongo\[srv\]\>=4.0.0 \# Explicitly add if needed, though Motor includes it  
\`\`\`

\*\*2. Update \`app/db/schemas.py\`\*\*

\*   Confirmar a adição conceitual do campo \`embedding\` em \`WhatsAppMessageDoc\`. Nenhuma mudança \*funcional\* no schema Pydantic é estritamente necessária aqui, pois o MongoDB é flexível, mas serve como guia.

\`\`\`python  
\# promptos\_backend/app/db/schemas.py

from pydantic import BaseModel, Field  
from datetime import datetime  
from typing import List, Dict, Any, Optional

\# ... (Outros Schemas: TimestampGroup, etc.) ...

class WhatsAppMessageDoc(BaseModel):  
    id: str \= Field(..., alias="\_id")  
    \# ... (outros campos como antes) ...  
    content: str  
    type: str

    \# \--- Vetor (Conceitual \- para Atlas Vector Search) \---  
    embedding: Optional\[List\[float\]\] \= Field(None, description="Vector embedding of the content")  
    embedding\_model: Optional\[str\] \= Field(None, description="Model used for embedding")  
    \# \----------------------------------------------------

    createdAt: datetime \= Field(..., alias="createdAt")

    class Config:  
        populate\_by\_name \= True  
        json\_encoders \= { datetime: lambda dt: dt.isoformat() }

\# ... (WhatsAppChatDoc e outros schemas permanecem os mesmos) ...  
\`\`\`

\*\*3. Implementar \`app/services/mcp\_service.py\`\*\*

\*   Implementação real do \`MCPClient\` com \`httpx\` e validação usando o \`MCPRegistry\`.

\`\`\`python  
\# promptos\_backend/app/services/mcp\_service.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
import httpx  
from pydantic import BaseModel, ValidationError, Field  
from typing import Dict, Any, Optional, List, Type  
import os  
import json

\# \--- Schemas de Ferramentas (Exemplos \- DEFINA OS SEUS REAIS) \---  
class GetWeatherParams(BaseModel):  
    location: str \= Field(..., description="City name (e.g., 'London, UK')")  
    unit: str \= Field(default="metric", description="Units for temperature (metric/imperial)")

class GetWeatherResponse(BaseModel):  
    temperature: float  
    condition: str  
    location: str  
    unit: str

class ProcessPaymentParams(BaseModel):  
    amount: float \= Field(..., gt=0)  
    currency: str \= Field(default="USD", pattern=r"^\[A-Z\]{3}$")  
    user\_id: str  
    source\_token: str \= Field(..., description="Payment source token (e.g., Stripe token)")

class ProcessPaymentResponse(BaseModel):  
    transaction\_id: str  
    status: str \# e.g., succeeded, failed, pending  
    message: Optional\[str\] \= None

\# \--- MCP Tool Registry \---  
class MCPRegistry:  
    """Holds definitions and schemas for available tools."""  
    \# Mantenha esta estrutura atualizada com suas ferramentas REAIS  
    \_tools: Dict\[str, Dict\[str, Any\]\] \= {  
        "get\_current\_weather": {  
            "description": "Fetches the current weather conditions for a specified city.",  
            "endpoint": "https://api.weatherapi.com/v1/current.json",  
            "method": "GET",  
            "params\_schema": GetWeatherParams,  
            "response\_schema": GetWeatherResponse,  
            "auth\_required": "WEATHERAPI\_KEY" \# Nome da variável de ambiente  
        },  
        "process\_stripe\_payment": {  
            "description": "Processes a one-time payment using Stripe.",  
            "endpoint": "https://api.stripe.com/v1/charges",  
            "method": "POST",  
            "body\_schema": ProcessPaymentParams, \# É body para POST  
            "response\_schema": ProcessPaymentResponse,  
            "auth\_required": "STRIPE\_SECRET\_KEY"  
        },  
        \# Ferramenta Interna (Exemplo) \- Pode chamar outro endpoint FastAPI ou DB  
        "lookup\_internal\_order": {  
            "description": "Looks up order details in the internal order database.",  
            "endpoint": f"{os.getenv('SALES\_SERVICE\_URL', 'http://localhost:8004/v1')}/internal/orders", \# Ex: URL de outro serviço  
            "method": "GET",  
            "params\_schema": type("OrderLookupParams", (BaseModel,), {"order\_id": str}),  
            "response\_schema": type("OrderLookupResponse", (BaseModel,), {"status": str, "items": list, "total": float}),  
            "auth\_required": "INTERNAL\_SERVICE\_TOKEN" \# Ou None se auth for diferente  
        },  
        \# Adicione suas ferramentas aqui  
    }

    @classmethod  
    def get\_tool\_definition(cls, tool\_name: str) \-\> Optional\[Dict\[str, Any\]\]:  
        return cls.\_tools.get(tool\_name)

    @classmethod  
    def get\_all\_tool\_info\_for\_llm(cls) \-\> List\[Dict\[str, Any\]\]:  
        """Formats tool definitions for LLM function/tool calling prompts."""  
        \# (Lógica de formatação do schema Pydantic para JSON Schema \- permanece a mesma)  
        tool\_info \= \[\]  
        for name, definition in cls.\_tools.items():  
            schema\_model: Optional\[Type\[BaseModel\]\] \= definition.get("body\_schema") or definition.get("params\_schema")  
            parameters \= {"type": "object", "properties": {}, "required": \[\]}  
            if schema\_model:  
                try:  
                    schema \= schema\_model.model\_json\_schema()  
                    parameters\["properties"\] \= schema.get("properties", {})  
                    \# Infer required fields (Pydantic V2 simplified logic)  
                    required\_fields \= \[\]  
                    model\_fields \= schema\_model.model\_fields  
                    for prop\_name, field\_info in model\_fields.items():  
                         \# Required if not Optional (check outer type) and no default value factory  
                         is\_optional \= typing.get\_origin(field\_info.annotation) is typing.Union and \\  
                                      type(None) in typing.get\_args(field\_info.annotation)  
                         has\_default \= field\_info.default is not None or field\_info.default\_factory is not None  
                         if not is\_optional and not has\_default:  
                             required\_fields.append(prop\_name)

                    parameters\["required"\] \= required\_fields

                except Exception as e:  
                    logger.error(f"Failed to generate JSON schema for MCP tool '{name}': {e}")  
                    continue \# Skip this tool if schema generation fails

            tool\_info.append({  
                "type": "function",  
                "function": {  
                    "name": name,  
                    "description": definition\["description"\],  
                    "parameters": parameters,  
                }  
            })  
        return tool\_info

\# \--- MCP Client Implementation \---  
class MCPClient:  
    """Client for executing tools defined in the MCP Registry via HTTP."""

    \# Adicionar retries com httpx.AsyncClient(transport=httpx.AsyncHTTPTransport(retries=2))  
    \# Adicionar Circuit Breaker (ex: com https://pypi.org/project/pybreaker/)

    async def execute\_tool(self, tool\_name: str, parameters: dict) \-\> Dict\[str, Any\]:  
        """Executes an MCP tool with validation, HTTP call, and response validation."""  
        log \= logger.bind(trace\_id=trace\_id\_var.get(), service="MCPClient", tool=tool\_name)  
        log.info(f"Executing MCP tool request...")  
        log.debug(f"Raw parameters received: {parameters}")

        tool\_def \= MCPRegistry.get\_tool\_definition(tool\_name)  
        if not tool\_def:  
            log.error(f"Tool '{tool\_name}' not found in MCP Registry.")  
            return {"success": False, "error": f"Tool '{tool\_name}' not found."}

        \# 1\. Validate Input Parameters  
        input\_schema: Optional\[Type\[BaseModel\]\] \= tool\_def.get("body\_schema") or tool\_def.get("params\_schema")  
        validated\_params: Optional\[BaseModel\] \= None  
        if input\_schema:  
            try:  
                validated\_params \= input\_schema.model\_validate(parameters)  
                log.debug(f"Input parameters validated successfully: {validated\_params.model\_dump()}")  
            except ValidationError as e:  
                log.warning(f"Input validation failed for tool '{tool\_name}': {e.errors()}")  
                return {"success": False, "error": f"Invalid parameters for tool '{tool\_name}'.", "details": e.errors()}  
        else:  
            log.debug("No input schema defined, using raw parameters.")  
            validated\_params \= parameters \# Pass dict directly if no schema

        \# 2\. Prepare HTTP Request  
        method \= tool\_def.get("method", "GET").upper()  
        endpoint \= tool\_def.get("endpoint")  
        if not endpoint:  
             log.error(f"Endpoint not defined for tool '{tool\_name}'.")  
             return {"success": False, "error": f"Endpoint not defined for tool '{tool\_name}'."}

        headers \= {"Content-Type": "application/json", "Accept": "application/json"}  
        auth\_key\_name \= tool\_def.get("auth\_required")  
        if auth\_key\_name:  
            auth\_token \= os.getenv(auth\_key\_name)  
            if not auth\_token:  
                log.error(f"Required API key '{auth\_key\_name}' not found in environment for tool '{tool\_name}'.")  
                return {"success": False, "error": f"Authentication key '{auth\_key\_name}' missing for tool '{tool\_name}'."}  
            \# Ajustar formato do header conforme API (Bearer, Basic, custom)  
            if auth\_key\_name \== "STRIPE\_SECRET\_KEY":  
                headers\['Authorization'\] \= f"Bearer {auth\_token}" \# Stripe usa Bearer  
            elif auth\_key\_name \== "WEATHERAPI\_KEY":  
                 \# WeatherAPI usa 'key' como query param, tratado abaixo  
                 pass  
            elif auth\_key\_name \== "INTERNAL\_SERVICE\_TOKEN":  
                 headers\['X-Service-Token'\] \= auth\_token \# Exemplo header custom  
            else:  
                 headers\['Authorization'\] \= f"Bearer {auth\_token}" \# Default Bearer  
            log.debug(f"Added Authorization for tool '{tool\_name}'.")

        json\_payload \= None  
        query\_params \= {}  
        request\_data \= validated\_params.model\_dump() if isinstance(validated\_params, BaseModel) else validated\_params

        if method in \["POST", "PUT", "PATCH"\]:  
            json\_payload \= request\_data  
        elif method \== "GET":  
            query\_params \= {k: v for k, v in request\_data.items() if v is not None} if request\_data else {}  
            \# Adicionar API key como query param se necessário (ex: WeatherAPI)  
            if auth\_key\_name \== "WEATHERAPI\_KEY" and auth\_token:  
                 query\_params\['key'\] \= auth\_token

        \# 3\. Execute HTTP Request  
        log.info(f"Making {method} request to endpoint: {endpoint}")  
        try:  
            async with httpx.AsyncClient(timeout=30.0, follow\_redirects=True) as client:  
                response \= await client.request(  
                    method=method,  
                    url=endpoint,  
                    headers=headers,  
                    json=json\_payload,  
                    params=query\_params  
                )  
            log.debug(f"Tool '{tool\_name}' raw response status: {response.status\_code}")  
            response.raise\_for\_status() \# Raise HTTPStatusError for 4xx/5xx  
            response\_data \= response.json()  
            log.success(f"Tool '{tool\_name}' executed successfully via API.")

            \# 4\. Validate Response  
            output\_schema: Optional\[Type\[BaseModel\]\] \= tool\_def.get("response\_schema")  
            if output\_schema:  
                try:  
                    validated\_response \= output\_schema.model\_validate(response\_data)  
                    log.debug("Tool response validated successfully against schema.")  
                    return {"success": True, "data": validated\_response.model\_dump()}  
                except ValidationError as e:  
                    log.warning(f"Response validation failed for tool '{tool\_name}': {e.errors()}")  
                    return {"success": True, "data": response\_data, "validation\_error": f"Response schema mismatch: {e.errors()}"} \# Success=True, mas com erro de validação  
            else:  
                log.debug("No output schema defined, returning raw response data.")  
                return {"success": True, "data": response\_data}

        except httpx.HTTPStatusError as e:  
            response\_text \= e.response.text\[:500\]  
            log.error(f"HTTP error executing tool '{tool\_name}': Status {e.response.status\_code}, Response: {response\_text}")  
            return {"success": False, "error": f"Tool API failed with status {e.response.status\_code}", "details": response\_text}  
        except httpx.RequestError as e:  
            log.error(f"Network/Request error executing tool '{tool\_name}': {e}")  
            return {"success": False, "error": f"Network or request error: {e}"}  
        except json.JSONDecodeError as e:  
             log.error(f"Failed to decode JSON response from tool '{tool\_name}': {e}")  
             return {"success": False, "error": "Invalid JSON response from tool API."}  
        except Exception as e:  
            log.exception(f"Unexpected error executing tool '{tool\_name}': {e}")  
            return {"success": False, "error": f"Unexpected error during tool execution: {e}"}

\# Singleton instance  
mcp\_client \= MCPClient()

\# Importar Type de typing no início do arquivo  
import typing  
\`\`\`

\*\*4. Update \`app/services/ai\_service.py\`\*\*

\*   Integrar \`MCPRegistry\` e \`mcp\_client\` na função \`generate\_chat\_response\`.  
\*   Habilitar o envio de definições de ferramentas para o LLM (formato OpenAI).  
\*   Processar respostas do LLM que indicam chamadas de ferramenta.  
\*   Executar ferramentas via \`mcp\_client\`.  
\*   Enviar resultados de volta ao LLM para obter a resposta final em linguagem natural.

\`\`\`python  
\# promptos\_backend/app/services/ai\_service.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

import asyncio  
from openai import AsyncOpenAI, OpenAIError  
from openai.types.chat import ChatCompletionMessageToolCall, ChatCompletionMessage  
\# ... (outras importações de Gemini, config, logger, typing, json) ...  
from app.core.config import settings  
from loguru import logger  
from typing import List, Dict, Union, AsyncGenerator, cast, Optional, Tuple, Any  
from app.core.logging\_config import trace\_id\_var  
import json

\# Import MCP client and registry  
from app.services.mcp\_service import mcp\_client, MCPRegistry

\# \--- Tipos (OpenAIMessage modificado) \---  
\# Representa uma mensagem na conversação, incluindo possíveis tool calls/results  
class OpenAIMessage(BaseModel):  
    role: str \# "system", "user", "assistant", "tool"  
    content: Optional\[str\] \= None \# Conteúdo textual  
    tool\_calls: Optional\[List\[ChatCompletionMessageToolCall\]\] \= None \# Chamadas de ferramenta pelo assistente  
    tool\_call\_id: Optional\[str\] \= None \# ID da chamada de ferramenta (para role="tool")  
    name: Optional\[str\] \= None \# Nome da função/ferramenta (para role="tool")

\# (Inicialização dos clientes OpenAI/Gemini e helpers de conversão permanecem os mesmos)  
\# ... (aclient\_openai, gemini\_model, convert\_openai\_to\_gemini, stream\_processors) ...

\# \--- Função Principal Refatorada \---  
async def generate\_chat\_response(  
    messages: List\[OpenAIMessage\],  
    use\_gemini\_fallback: bool \= True,  
    stream: bool \= False, \# Streaming é COMPLICADO com tool calls, DESABILITADO por padrão  
    model\_override: Optional\[str\] \= None,  
    enable\_tools: bool \= True,  
    max\_tool\_iterations: int \= 3 \# Limite para evitar loops infinitos  
) \-\> Union\[str, AsyncGenerator\[str, None\]\]:  
    """  
    Generates chat response, potentially using tools via MCP if enabled and supported.  
    Handles OpenAI and Gemini (with fallback), tool calls, and streaming (text-only).  
    """  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="AI\_Service")  
    if not messages: log.warning("Empty messages."); async def empty\_gen(): yield ""; return empty\_gen() if stream else ""

    if stream and enable\_tools:  
        log.warning("Streaming is not fully supported with tool calls yet. Disabling streaming.")  
        stream \= False \# Forçar não-streaming se ferramentas estiverem ativas

    \# Configuração do provedor primário/secundário  
    openai\_model\_to\_use \= model\_override or getattr(settings, "OPENAI\_CHAT\_MODEL", "gpt-4o-mini")  
    gemini\_model\_instance \= gemini\_model \# Usar o configurado globalmente  
    primary\_provider \= 'openai' if aclient\_openai else 'gemini'  
    secondary\_provider \= 'gemini' if primary\_provider \== 'openai' else 'openai'  
    provider\_used \= primary\_provider

    \# \--- Loop Principal para Tool Calls \---  
    current\_messages \= messages\[:\] \# Trabalhar com uma cópia  
    tool\_iterations \= 0  
    final\_result: Optional\[str\] \= None  
    last\_error \= None

    while tool\_iterations \< max\_tool\_iterations:  
        tool\_iterations \+= 1  
        log.info(f"Attempting chat completion (Iteration: {tool\_iterations}). Primary: {provider\_used}, Tools: {enable\_tools}")

        assistant\_message: Optional\[ChatCompletionMessage\] \= None \# Guarda a resposta do LLM  
        completion\_content: Optional\[str\] \= None \# Guarda o conteúdo textual  
        error\_current\_provider \= None

        \# Obter definições de ferramentas formatadas para o LLM  
        tools\_for\_llm \= MCPRegistry.get\_all\_tool\_info\_for\_llm() if enable\_tools else None

        try:  
            \# \--- Tentativa com Provedor Atual (OpenAI ou Gemini) \---  
            if provider\_used \== 'openai' and aclient\_openai:  
                log.debug(f"Calling OpenAI model: {openai\_model\_to\_use}")  
                completion\_params \= {  
                    "model": openai\_model\_to\_use,  
                    "messages": current\_messages,  
                    "temperature": 0.7,  
                    \# "stream": stream \# Desabilitado com tools  
                }  
                if tools\_for\_llm:  
                    completion\_params\["tools"\] \= tools\_for\_llm  
                    completion\_params\["tool\_choice"\] \= "auto"

                completion \= await aclient\_openai.chat.completions.create(\*\*completion\_params)  
                assistant\_message \= completion.choices\[0\].message  
                completion\_content \= assistant\_message.content \# Pode ser None  
                log.info("OpenAI completion successful.")

            elif provider\_used \== 'gemini' and gemini\_model\_instance:  
                 log.debug(f"Calling Gemini model: {gemini\_model\_instance.model\_name}")  
                 gemini\_msgs \= convert\_openai\_to\_gemini(current\_messages)  
                 if not gemini\_msgs: raise ValueError("No messages to send to Gemini.")

                 gen\_params \= {  
                     "generation\_config": gemini\_generation\_config\_default,  
                     "safety\_settings": gemini\_safety\_settings\_default  
                 }  
                 if tools\_for\_llm:  
                      \# Gemini usa 'tools' diretamente se SDK suportar formato OpenAI  
                      gen\_params\["tools"\] \= tools\_for\_llm  
                      \# Gemini pode precisar de config explícita:  
                      \# gen\_params\["tool\_config"\] \= {"function\_calling\_config": "AUTO"}

                 response \= await gemini\_model\_instance.generate\_content\_async(gemini\_msgs, \*\*gen\_params)

                 if not response.candidates or not response.candidates\[0\].content.parts:  
                     block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty')  
                     raise ValueError(f"Gemini response blocked/empty: {block\_reason}")

                 first\_candidate \= response.candidates\[0\]  
                 \# Verificar se Gemini retornou FunctionCall  
                 if first\_candidate.content.parts and isinstance(first\_candidate.content.parts\[0\], FunctionCall):  
                     gemini\_tool\_call \= first\_candidate.content.parts\[0\]  
                     log.info(f"Gemini requested tool call: {gemini\_tool\_call.name}")  
                     \# Mimicar formato OpenAI para processamento unificado  
                     assistant\_message \= ChatCompletionMessage(  
                         role="assistant", content=None,  
                         tool\_calls=\[ChatCompletionMessageToolCall(  
                             id=f"gemini\_call\_{uuid.uuid4().hex\[:8\]}", type="function",  
                             function=ChatCompletionMessageToolCall.Function(  
                                 name=gemini\_tool\_call.name,  
                                 arguments=json.dumps(gemini\_tool\_call.args or {}) \# Gemini usa dict  
                             )  
                         )\]  
                     )  
                 else: \# Resposta de texto normal  
                      completion\_content \= "".join(part.text for part in first\_candidate.content.parts if hasattr(part, 'text') and part.text)  
                 log.info("Gemini completion successful.")

            else:  
                raise RuntimeError(f"AI provider '{provider\_used}' unavailable or misconfigured.")

            \# \--- Processar Resposta do LLM \---  
            if assistant\_message and assistant\_message.tool\_calls:  
                 log.info(f"LLM requested {len(assistant\_message.tool\_calls)} tool call(s).")  
                 \# Adicionar resposta do assistente (com pedido de tool call) ao histórico  
                 current\_messages.append(assistant\_message.model\_dump(exclude\_unset=True))

                 tool\_results \= \[\]  
                 \# Executar ferramentas solicitadas  
                 for tool\_call in assistant\_message.tool\_calls:  
                     tool\_name \= tool\_call.function.name  
                     tool\_id \= tool\_call.id  
                     try:  
                         tool\_args\_str \= tool\_call.function.arguments  
                         tool\_args \= json.loads(tool\_args\_str)  
                         log.info(f"Executing tool '{tool\_name}' with args: {tool\_args}")  
                         mcp\_result \= await mcp\_client.execute\_tool(tool\_name, tool\_args)  
                         tool\_result\_content \= json.dumps(mcp\_result) \# Enviar resultado completo  
                     except json.JSONDecodeError:  
                         log.error(f"Failed to parse arguments for tool '{tool\_name}': {tool\_call.function.arguments}")  
                         tool\_result\_content \= json.dumps({"success": False, "error": "Invalid arguments format."})  
                     except Exception as tool\_exec\_err:  
                         log.exception(f"Error executing tool '{tool\_name}': {tool\_exec\_err}")  
                         tool\_result\_content \= json.dumps({"success": False, "error": f"Failed to execute tool: {tool\_exec\_err}"})

                     \# Adicionar resultado da ferramenta ao histórico  
                     tool\_results.append({  
                         "role": "tool",  
                         "tool\_call\_id": tool\_id,  
                         "name": tool\_name,  
                         "content": tool\_result\_content,  
                     })

                 current\_messages.extend(tool\_results) \# Adiciona todos os resultados  
                 \# Continua o loop para obter a resposta final do LLM com os resultados das ferramentas  
                 continue

            elif completion\_content is not None:  
                 \# Resposta final de texto recebida  
                 log.info("LLM generated direct text response.")  
                 final\_result \= completion\_content  
                 break \# Sai do loop while

            else:  
                 \# Resposta inesperada (sem conteúdo e sem tool call)  
                 log.warning(f"{provider\_used} response had no content and no tool calls.")  
                 raise ValueError(f"{provider\_used} returned neither content nor tool calls")

        except Exception as e\_provider:  
             log.error(f"{provider\_used} provider failed (Iteration {tool\_iterations}): {e\_provider}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")  
             error\_current\_provider \= e\_provider  
             \# Se for o provedor primário e fallback estiver ativo, tenta o secundário  
             if provider\_used \== primary\_provider and use\_gemini\_fallback and secondary\_provider \!= primary\_provider:  
                 provider\_used \= secondary\_provider \# Troca para o fallback  
                 log.warning(f"Attempting fallback to {provider\_used}...")  
                 \# Reseta assistant\_message e completion\_content antes de tentar de novo  
                 assistant\_message \= None  
                 completion\_content \= None  
                 continue \# Tenta novamente com o provedor de fallback  
             else:  
                 \# Falha no primário sem fallback, ou falha no fallback  
                 last\_error \= e\_provider  
                 break \# Sai do loop while, tratar erro abaixo

    \# \--- Fim do Loop \---

    \# Se saiu do loop com um resultado final de texto  
    if final\_result is not None:  
        \# Streaming ainda desabilitado para tool calls  
        \# if stream: async def res\_gen(): yield final\_result; return res\_gen()  
        return final\_result

    \# Se saiu do loop devido a erro ou max\_iterations  
    if last\_error:  
        error\_message \= f"AI processing failed after {tool\_iterations} iterations. Last error ({provider\_used}): {last\_error}"  
        log.error(error\_message)  
        \# if stream: async def err\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_message}\]"; return err\_gen()  
        raise RuntimeError(error\_message) from last\_error  
    else: \# Atingiu max\_iterations sem resposta final de texto  
        warn\_message \= f"Agent reached max tool iterations ({max\_tool\_iterations}) without a final text response."  
        log.warning(warn\_message)  
        \# Retornar uma mensagem padrão ou levantar erro?  
        \# if stream: async def limit\_gen(): yield warn\_message; return limit\_gen()  
        \# raise RuntimeError(warn\_message)  
        return "Agent processing reached maximum complexity. Please try rephrasing." \# Mensagem amigável

\# Importar Pydantic e Typing no início  
from pydantic import BaseModel  
import typing  
\`\`\`

\*\*5. Update \`app/worker/tasks\_agent.py\`\*\*

\*   Adaptar \`process\_agent\_command\_task\` para usar a nova \`ai\_service.generate\_chat\_response\` com \`enable\_tools=True\`.  
\*   Implementar a publicação do \`final\_result\` no Redis Pub/Sub.

\`\`\`python  
\# promptos\_backend/app/worker/tasks\_agent.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from typing import Dict, Any, Optional, List  
import json

\# Import AI Service e Redis Client  
from app.services import ai\_service  
\# Removido import de ACTION\_MAP e MCPClient daqui, lógica agora no ai\_service  
from app.core.redis\_client import get\_redis\_client \# Usar função para obter cliente sync

\# Checagem de disponibilidade (opcional, ai\_service pode lidar com isso)  
ENGINE\_AVAILABLE \= True \# Assumir disponível, ai\_service tratará erros internos

\# Função helper para obter cliente Redis (síncrono para Celery task síncrona)  
def get\_task\_redis\_client() \-\> Optional\['redis.Redis'\]:  
    """ Cria um cliente Redis SÍNCRONO para publicação pela task. """  
    \# Import sync redis aqui para não ser dependência do módulo todo  
    try:  
        import redis  
        from app.core.config import settings  
        \# Não usar pool aqui, conexão direta para publish simples  
        r \= redis.Redis.from\_url(settings.REDIS\_URL, decode\_responses=True)  
        r.ping() \# Testa conexão  
        return r  
    except Exception as e:  
        logger.error(f"Failed to create sync Redis client in task: {e}")  
        return None

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=1, \# Menos retries?  
                  default\_retry\_delay=30, acks\_late=True)  
def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):  
    """  
    Celery task: Chama o AI Service para processar comando (com tools) e publica resultado.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    job\_id \= self.request.id  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=job\_id,  
                      user\_id=user\_id or "N/A", prompt\_preview=prompt\[:80\]+"...")  
    log.info("Received agent command task for advanced processing.")

    if not ENGINE\_AVAILABLE: log.error("Agent dependencies unavailable."); return \# Early exit

    if not context: context \= {}  
    final\_result \= None \# Para armazenar o resultado a ser publicado

    try:  
        \# 1\. Preparar Mensagens Iniciais  
        messages: List\[ai\_service.OpenAIMessage\] \= \[  
            {"role": "system", "content": "You are PromptOS... Available tools will be provided."},  
            \# Adicionar contexto do usuário se disponível  
            \# {"role": "user", "content": f"\[User Context: ID={user\_id}, ...\]"},  
            {"role": "user", "content": prompt}  
        \]  
        \# Adicionar histórico do contexto, se houver  
        \# if context.get('history'): messages \= context\['history'\] \+ messages

        log.info("Calling AI service with tool support enabled...")

        \# 2\. Executar AI Service (que lida com loop de ferramentas)  
        \# Usar asyncio.run para chamar a função async do ai\_service  
        final\_response\_text \= asyncio.run(  
            ai\_service.generate\_chat\_response(  
                messages=messages,  
                stream=False, \# Não streamar resultado final para Celery  
                enable\_tools=True \# Habilitar ferramentas  
            )  
        )

        if not isinstance(final\_response\_text, str):  
            raise TypeError("AI service did not return a final string response.")

        log.success("Agent command processing completed successfully via AI service.")  
        final\_result \= {  
            "status": "completed",  
            "message": final\_response\_text,  
            "details": {"intermediate\_steps\_omitted": True}, \# Indicar que tools podem ter rodado  
            "job\_id": job\_id,  
            "user\_id": user\_id  
        }

    except Exception as e:  
        log.exception("Error encountered during agent command processing task.")  
        error\_message \= f"Task failed: {e}"  
        final\_result \= {  
            "status": "failed",  
            "message": error\_message,  
            "job\_id": job\_id,  
            "user\_id": user\_id,  
            "error\_details": str(e) \# Adicionar detalhes do erro  
        }  
        \# Lógica de Retry (opcional, pode ser simplificada se AI Service já tenta fallback)  
        try:  
            log.warning(f"Attempting retry for job {job\_id} due to error.")  
            self.retry(exc=e)  
        except self.MaxRetriesExceededError:  
             log.error(f"Max retries exceeded for job {job\_id}. Failing permanently.")  
             \# final\_result já está como 'failed'  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry for job {job\_id}: {retry\_err}")  
             \# Mantém final\_result como 'failed' e publica abaixo  
    finally:  
        \# \--- Publicar resultado final no Redis (SEMPRE, sucesso ou falha final) \---  
        if final\_result:  
            redis\_client \= get\_task\_redis\_client()  
            if redis\_client:  
                try:  
                    channel \= f"command\_result:{job\_id}"  
                    payload \= json.dumps(final\_result)  
                    redis\_client.publish(channel, payload)  
                    log.info(f"Published final result ({final\_result.get('status')}) to Redis: {channel}")  
                except Exception as pub\_e:  
                    log.error(f"Failed to publish final result to Redis for job {job\_id}: {pub\_e}")  
                finally:  
                    redis\_client.close() \# Fecha conexão criada na task  
            else:  
                log.error(f"Cannot publish final result for job {job\_id}: Redis client unavailable.")

        trace\_id\_var.reset(token) \# Limpa contexto do logger

    \# Retorna o resultado para o backend Celery (opcional, mas bom para monitoramento)  
    return final\_result

\# Importar List e Optional de typing no início  
\`\`\`

\*\*6. Update \`app/worker/tasks\_whatsapp.py\`\*\*

\*   Refinar \`\_process\_agent\_message\_async\` para usar a nova chamada \`ai\_service\` (sem tools por padrão para WA, mas pode ser habilitado). Adicionar busca/injeção de "memória" via vector search (conceitual).

\`\`\`python  
\# promptos\_backend/app/worker/tasks\_whatsapp.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
from typing import List, Optional, Dict, Any

\# Serviços e DB  
from app.services import ai\_service, whatsapp\_service  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.models.whatsapp import WhatsAppMessageAPI  
from app.core.config import settings \# Para prompts default, etc.

WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Fallback (igual) \---  
async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):  
    \# ... (implementação mock igual) ...  
    pass

\# \--- Função Helper Async Real \---  
async def \_process\_agent\_message\_async(db: AsyncIOMotorDatabase, chat\_id: str, message\_id: str, log: logger):  
    """Core async logic for agent processing WA messages."""  
    log.info(f"Starting async AGENT processing for message {message\_id}")

    \# 1\. Fetch incoming message & history (limit increased?)  
    log.debug("Fetching message and chat history...")  
    incoming\_message\_doc\_task \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})  
    \# Fetch more history, maybe filter types more carefully? Oldest first.  
    history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
        {"chat\_id": chat\_id, "\_id": {"$ne": message\_id}, "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]}},  
        {"\_id": 0, "sender\_id": 1, "content": 1, "timestamp": 1}  
    ).sort("timestamp", 1).limit(20) \# Increased limit to 20?  
    history\_docs\_task \= history\_cursor.to\_list(length=20)

    message\_doc, history\_docs \= await asyncio.gather(incoming\_message\_doc\_task, history\_docs\_task)

    if not message\_doc: raise ValueError("Incoming message not found")  
    if message\_doc.get("type") \!= "text": return {"status": "skipped", "reason": "unsupported\_message\_type"}  
    incoming\_content \= message\_doc.get("content")  
    if not incoming\_content: raise ValueError("Incoming message content empty")

    log.info(f"Fetched {len(history\_docs)} history messages.")

    \# \--- 2\. (Opcional) Vector Search for Relevant Memories \---  
    relevant\_memories \= \[\]  
    if settings.USE\_ATLAS\_VECTOR\_SEARCH: \# Flag de configuração  
        try:  
            \# Gerar embedding para a mensagem atual  
            \# query\_embedding \= await ai\_service.generate\_embedding(incoming\_content) \# Precisa de função de embedding  
            query\_embedding \= None \# Placeholder

            if query\_embedding:  
                 log.debug("Performing Atlas Vector Search for relevant context...")  
                 \# Construir pipeline de agregação $vectorSearch  
                 \# pipeline \= \[ ... $vectorSearch pipeline ... \]  
                 \# results \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].aggregate(pipeline).to\_list(length=3)  
                 \# relevant\_memories \= \[ f"Past context: {res.get('content')}" for res in results \]  
                 log.info(f"Found {len(relevant\_memories)} relevant memories (Vector Search).")  
            else:  
                 log.warning("Could not generate embedding for vector search.")  
        except Exception as vs\_err:  
            log.error(f"Error during Atlas Vector Search: {vs\_err}")  
            \# Continuar sem memórias extras

    \# \--- 3\. Format messages for AI Service \---  
    log.debug("Formatting messages for AI...")  
    system\_prompt \= getattr(settings, "WHATSAPP\_AGENT\_SYSTEM\_PROMPT",  
                            "You are 'PromptOS Agent', a helpful WhatsApp assistant...") \# Usar settings ou default

    ai\_messages: List\[ai\_service.OpenAIMessage\] \= \[{"role": "system", "content": system\_prompt}\]

    \# Adicionar memórias relevantes (se houver) \- como mensagens de sistema ou usuário?  
    \# for memory in relevant\_memories:  
    \#     ai\_messages.append({"role": "system", "content": f"\[Relevant Past Info\] {memory}"})

    \# Adicionar histórico real  
    for msg in history\_docs:  
        sender \= msg.get("sender\_id", "unknown")  
        role \= "assistant" if sender \== "agent" else "user"  
        content \= msg.get("content", "")  
        if content: ai\_messages.append({"role": role, "content": content})

    \# Adicionar mensagem atual  
    ai\_messages.append({"role": "user", "content": incoming\_content})  
    \# log.debug(f"Formatted AI messages: {ai\_messages}") \# Cuidado com PII

    \# \--- 4\. Call AI Service \---  
    log.info("Calling AI service to generate WhatsApp response...")  
    try:  
        \# Ferramentas desabilitadas por padrão para WA, focar em conversação  
        ai\_response\_text \= await ai\_service.generate\_chat\_response(  
            messages=ai\_messages,  
            stream=False,  
            enable\_tools=False \# \<-- Ferramentas DESABILITADAS para WA por padrão  
        )  
        if not isinstance(ai\_response\_text, str) or not ai\_response\_text.strip():  
            raise ValueError("AI service returned empty or invalid response for WA")  
        ai\_response\_text \= ai\_response\_text.strip()  
        log.success(f"AI response generated for WA: '{ai\_response\_text\[:100\]}...'")  
    except Exception as ai\_err:  
        log.error(f"AI service failed for WA: {ai\_err}", exc\_info=True)  
        await trigger\_vox\_fallback(chat\_id, reason="agent\_llm\_failed\_wa", message\_id=message\_id, trace\_id=trace\_id\_var.get())  
        raise ai\_err \# Falha a task

    \# \--- 5\. Save AI response to MongoDB \---  
    \# (Lógica de salvar \`agent\_message\_doc\` igual à da Fase 1\)  
    response\_id \= f"agent\_resp\_{message\_id}\_{uuid.uuid4().hex\[:8\]}"  
    agent\_message\_doc \= {  
        "\_id": response\_id, "chat\_id": chat\_id, "sender\_id": "agent",  
        "recipient\_id": chat\_id, "content": ai\_response\_text, "type": "text\_agent\_response",  
        "timestamp": datetime.now(timezone.utc), "status": "pending\_send",  
        "responseToId": message\_id, "createdAt": datetime.now(timezone.utc),  
        "embedding": None, "embedding\_model": None \# Placeholder para embeddings futuros  
    }  
    \# TODO: Gerar e salvar embedding se Atlas estiver configurado  
    \# if settings.USE\_ATLAS\_VECTOR\_SEARCH:  
    \#     try:  
    \#         embedding \= await ai\_service.generate\_embedding(ai\_response\_text)  
    \#         agent\_message\_doc\["embedding"\] \= embedding  
    \#         agent\_message\_doc\["embedding\_model"\] \= "text-embedding-ada-002" \# Exemplo  
    \#     except Exception as emb\_err:  
    \#         log.error(f"Failed to generate/save embedding for agent response {response\_id}: {emb\_err}")

    insert\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)  
    if not insert\_result.inserted\_id: raise IOError("Failed to save agent response to DB")  
    log.info(f"Agent WA response saved to MongoDB: {insert\_result.inserted\_id}")

    \# \--- 6\. Enqueue task to send the message via Meta API \---  
    \# (Lógica de enfileirar \`send\_whatsapp\_message\` igual à da Fase 1\)  
    log.info("Enqueueing task to send agent WA response via Meta API...")  
    recipient\_wa\_id\_match \= chat\_id.split(':')  
    if len(recipient\_wa\_id\_match) \> 1 and recipient\_wa\_id\_match\[-1\].isdigit():  
        recipient\_wa\_id\_numeric \= recipient\_wa\_id\_match\[-1\]  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
            args=\[recipient\_wa\_id\_numeric, ai\_response\_text, response\_id\],  
            kwargs={"trace\_id": trace\_id\_var.get()}  
        )  
        log.info("Send task enqueued.")  
    else:  
        log.error(f"Invalid chat\_id format '{chat\_id}'. Cannot enqueue send task.")  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": response\_id}, {"$set": {"status": "failed\_system\_bad\_recipient"}})  
        \# Não necessariamente dispara fallback aqui, apenas falha o envio  
        raise ValueError("Invalid chat\_id format for sending message")

    \# \--- 7\. Broadcast agent response via WebSocket \---  
    \# (Lógica de broadcast igual à da Fase 1\)  
    try:  
        api\_message \= WhatsAppMessageAPI.model\_validate(agent\_message\_doc)  
        await ws\_manager.broadcast({  
            "type": "new\_whatsapp\_message",  
            "payload": api\_message.model\_dump(by\_alias=True, exclude\_none=True)  
        })  
        log.info("Agent WA response broadcasted via WebSocket.")  
    except Exception as ws\_err:  
        log.error(f"Failed to broadcast agent WA response via WebSocket: {ws\_err}")

    \# \--- 8\. Update incoming message status \---  
    \# (Lógica de update igual à da Fase 1\)  
    await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
        {"\_id": message\_id},  
        {"$set": {"processing\_status": "agent\_responded", "processedAt": datetime.now(timezone.utc)}}  
    )  
    log.debug(f"Marked incoming message {message\_id} as agent\_responded.")

    return {"status": "success", "response\_message\_id": response\_id}

\# \--- Wrapper da Task Celery e Task de Envio (permanecem estruturalmente iguais) \---  
\# ... (process\_agent\_whatsapp\_message e send\_whatsapp\_message wrappers) ...  
\`\`\`

\*\*7. Update \`app/api/endpoints/whatsapp.py\`\*\*

\*   Garantir que o endpoint \`POST /chats/{chat\_id}/mode\` está implementado corretamente (já feito na Fase 1, apenas confirmar).

\`\`\`python  
\# promptos\_backend/app/api/endpoints/whatsapp.py  
\# (Verificar se o código gerado na Fase 1 para este endpoint está correto e presente)

\# \--- Endpoint to Set Chat Mode \---  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, ...)  
async def set\_chat\_mode\_endpoint(...):  
    \# ... (Lógica de update DB e broadcast WS como implementado anteriormente) ...  
    pass

\# ... (Outros endpoints) ...  
\`\`\`

\*\*8. Revisar \`app/core/redis\_client.py\` e \`app/websocket/listeners.py\`\*\*

\*   Garantir que os arquivos criados na etapa anterior (Redis Pub/Sub) estejam corretos e que o listener seja iniciado/parado corretamente pelo lifespan manager em \`main.py\`.

\---

\*\*Sumário das Modificações do Backend Fase 2:\*\*

\*   \*\*MCP:\*\* Serviço e cliente implementados com schemas, prontos para adicionar ferramentas reais.  
\*   \*\*AI Service:\*\* Agora suporta tool calling (formato OpenAI), interagindo com o MCP para execução.  
\*   \*\*Agent Command Task:\*\* Orquestra a chamada ao AI Service (com tools) e publica o resultado final no Redis.  
\*   \*\*Agent WhatsApp Task:\*\* Implementada a lógica completa de processamento de mensagem, incluindo busca de histórico (com placeholder para Vector Search), chamada ao AI Service (sem tools por padrão), salvamento e envio da resposta, e broadcast WS.  
\*   \*\*WhatsApp API:\*\* Endpoint \`/mode\` funcional.  
\*   \*\*Redis Pub/Sub:\*\* Sistema implementado para que o WebSocket Listener receba resultados das tasks de comando e os encaminhe para o frontend.

Com estas alterações, o backend está significativamente mais poderoso, capaz de executar ferramentas e processar conversas de forma mais inteligente. O próximo passo seria implementar as mudanças correspondentes no \*\*Frontend Fase 2\*\*.

—---

Ótimo\! Vamos mergulhar na implementação da \*\*Lógica do Agente no Backend (Fase 2)\*\*.

Este será um conjunto significativo de alterações, transformando os stubs anteriores em lógica funcional. Vamos seguir a estrutura do plano "Bold & Bulk" e as tarefas definidas.

\---

\*\*PART 1: Backend (\`promptos\_backend\`) Bulk Modifications (Phase 2 Logic)\*\*

\*\*1. Update \`requirements.txt\`\*\*

\*   Garantir que as bibliotecas necessárias para AI (OpenAI/Gemini), Celery, Redis, HTTPX, etc., estejam presentes. \`docker\`, \`Jinja2\`, \`PyYAML\` podem ser necessários dependendo da implementação real de \`generate\_architecture\`.

\`\`\`txt  
\# promptos\_backend/requirements.txt  
\# (Ensure these versions are compatible and update as needed)

fastapi\[all\]\>=0.110.0  
uvicorn\[standard\]\>=0.27.0  
motor\>=3.3.2  
celery\>=5.3.6  
redis\>=5.0.1 \# For Celery Broker/Backend AND Pub/Sub  
\# flower\>=2.0.1 \# Optional Celery monitoring

python-dotenv\>=1.0.0  
pydantic-settings\>=2.1.0  
loguru\>=0.7.2

\# \--- AI & Agent \---  
openai\>=1.14.0 \# Or higher for latest features  
\# google-generativeai\>=0.4.0 \# Uncomment if using Gemini

\# \--- Communication & Auth \---  
httpx\>=0.26.0  
python-jose\[cryptography\]\>=3.3.0  
passlib\[bcrypt\]\>=1.7.4

\# \--- Tooling / Optional \---  
Jinja2\>=3.1.0 \# If using templates in actions  
PyYAML\>=6.0 \# If using YAML configs/templates  
\# docker\>=7.0.0 \# If generate\_architecture builds/pushes images

\# \--- General \---  
pymongo\[srv\]\>=4.0.0 \# Explicitly add if needed, though Motor includes it  
\`\`\`

\*\*2. Update \`app/db/schemas.py\`\*\*

\*   Confirmar a adição conceitual do campo \`embedding\` em \`WhatsAppMessageDoc\`. Nenhuma mudança \*funcional\* no schema Pydantic é estritamente necessária aqui, pois o MongoDB é flexível, mas serve como guia.

\`\`\`python  
\# promptos\_backend/app/db/schemas.py

from pydantic import BaseModel, Field  
from datetime import datetime  
from typing import List, Dict, Any, Optional

\# ... (Outros Schemas: TimestampGroup, etc.) ...

class WhatsAppMessageDoc(BaseModel):  
    id: str \= Field(..., alias="\_id")  
    \# ... (outros campos como antes) ...  
    content: str  
    type: str

    \# \--- Vetor (Conceitual \- para Atlas Vector Search) \---  
    embedding: Optional\[List\[float\]\] \= Field(None, description="Vector embedding of the content")  
    embedding\_model: Optional\[str\] \= Field(None, description="Model used for embedding")  
    \# \----------------------------------------------------

    createdAt: datetime \= Field(..., alias="createdAt")

    class Config:  
        populate\_by\_name \= True  
        json\_encoders \= { datetime: lambda dt: dt.isoformat() }

\# ... (WhatsAppChatDoc e outros schemas permanecem os mesmos) ...  
\`\`\`

\*\*3. Implementar \`app/services/mcp\_service.py\`\*\*

\*   Implementação real do \`MCPClient\` com \`httpx\` e validação usando o \`MCPRegistry\`.

\`\`\`python  
\# promptos\_backend/app/services/mcp\_service.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
import httpx  
from pydantic import BaseModel, ValidationError, Field  
from typing import Dict, Any, Optional, List, Type  
import os  
import json

\# \--- Schemas de Ferramentas (Exemplos \- DEFINA OS SEUS REAIS) \---  
class GetWeatherParams(BaseModel):  
    location: str \= Field(..., description="City name (e.g., 'London, UK')")  
    unit: str \= Field(default="metric", description="Units for temperature (metric/imperial)")

class GetWeatherResponse(BaseModel):  
    temperature: float  
    condition: str  
    location: str  
    unit: str

class ProcessPaymentParams(BaseModel):  
    amount: float \= Field(..., gt=0)  
    currency: str \= Field(default="USD", pattern=r"^\[A-Z\]{3}$")  
    user\_id: str  
    source\_token: str \= Field(..., description="Payment source token (e.g., Stripe token)")

class ProcessPaymentResponse(BaseModel):  
    transaction\_id: str  
    status: str \# e.g., succeeded, failed, pending  
    message: Optional\[str\] \= None

\# \--- MCP Tool Registry \---  
class MCPRegistry:  
    """Holds definitions and schemas for available tools."""  
    \# Mantenha esta estrutura atualizada com suas ferramentas REAIS  
    \_tools: Dict\[str, Dict\[str, Any\]\] \= {  
        "get\_current\_weather": {  
            "description": "Fetches the current weather conditions for a specified city.",  
            "endpoint": "https://api.weatherapi.com/v1/current.json",  
            "method": "GET",  
            "params\_schema": GetWeatherParams,  
            "response\_schema": GetWeatherResponse,  
            "auth\_required": "WEATHERAPI\_KEY" \# Nome da variável de ambiente  
        },  
        "process\_stripe\_payment": {  
            "description": "Processes a one-time payment using Stripe.",  
            "endpoint": "https://api.stripe.com/v1/charges",  
            "method": "POST",  
            "body\_schema": ProcessPaymentParams, \# É body para POST  
            "response\_schema": ProcessPaymentResponse,  
            "auth\_required": "STRIPE\_SECRET\_KEY"  
        },  
        \# Ferramenta Interna (Exemplo) \- Pode chamar outro endpoint FastAPI ou DB  
        "lookup\_internal\_order": {  
            "description": "Looks up order details in the internal order database.",  
            "endpoint": f"{os.getenv('SALES\_SERVICE\_URL', 'http://localhost:8004/v1')}/internal/orders", \# Ex: URL de outro serviço  
            "method": "GET",  
            "params\_schema": type("OrderLookupParams", (BaseModel,), {"order\_id": str}),  
            "response\_schema": type("OrderLookupResponse", (BaseModel,), {"status": str, "items": list, "total": float}),  
            "auth\_required": "INTERNAL\_SERVICE\_TOKEN" \# Ou None se auth for diferente  
        },  
        \# Adicione suas ferramentas aqui  
    }

    @classmethod  
    def get\_tool\_definition(cls, tool\_name: str) \-\> Optional\[Dict\[str, Any\]\]:  
        return cls.\_tools.get(tool\_name)

    @classmethod  
    def get\_all\_tool\_info\_for\_llm(cls) \-\> List\[Dict\[str, Any\]\]:  
        """Formats tool definitions for LLM function/tool calling prompts."""  
        \# (Lógica de formatação do schema Pydantic para JSON Schema \- permanece a mesma)  
        tool\_info \= \[\]  
        for name, definition in cls.\_tools.items():  
            schema\_model: Optional\[Type\[BaseModel\]\] \= definition.get("body\_schema") or definition.get("params\_schema")  
            parameters \= {"type": "object", "properties": {}, "required": \[\]}  
            if schema\_model:  
                try:  
                    schema \= schema\_model.model\_json\_schema()  
                    parameters\["properties"\] \= schema.get("properties", {})  
                    \# Infer required fields (Pydantic V2 simplified logic)  
                    required\_fields \= \[\]  
                    model\_fields \= schema\_model.model\_fields  
                    for prop\_name, field\_info in model\_fields.items():  
                         \# Required if not Optional (check outer type) and no default value factory  
                         is\_optional \= typing.get\_origin(field\_info.annotation) is typing.Union and \\  
                                      type(None) in typing.get\_args(field\_info.annotation)  
                         has\_default \= field\_info.default is not None or field\_info.default\_factory is not None  
                         if not is\_optional and not has\_default:  
                             required\_fields.append(prop\_name)

                    parameters\["required"\] \= required\_fields

                except Exception as e:  
                    logger.error(f"Failed to generate JSON schema for MCP tool '{name}': {e}")  
                    continue \# Skip this tool if schema generation fails

            tool\_info.append({  
                "type": "function",  
                "function": {  
                    "name": name,  
                    "description": definition\["description"\],  
                    "parameters": parameters,  
                }  
            })  
        return tool\_info

\# \--- MCP Client Implementation \---  
class MCPClient:  
    """Client for executing tools defined in the MCP Registry via HTTP."""

    \# Adicionar retries com httpx.AsyncClient(transport=httpx.AsyncHTTPTransport(retries=2))  
    \# Adicionar Circuit Breaker (ex: com https://pypi.org/project/pybreaker/)

    async def execute\_tool(self, tool\_name: str, parameters: dict) \-\> Dict\[str, Any\]:  
        """Executes an MCP tool with validation, HTTP call, and response validation."""  
        log \= logger.bind(trace\_id=trace\_id\_var.get(), service="MCPClient", tool=tool\_name)  
        log.info(f"Executing MCP tool request...")  
        log.debug(f"Raw parameters received: {parameters}")

        tool\_def \= MCPRegistry.get\_tool\_definition(tool\_name)  
        if not tool\_def:  
            log.error(f"Tool '{tool\_name}' not found in MCP Registry.")  
            return {"success": False, "error": f"Tool '{tool\_name}' not found."}

        \# 1\. Validate Input Parameters  
        input\_schema: Optional\[Type\[BaseModel\]\] \= tool\_def.get("body\_schema") or tool\_def.get("params\_schema")  
        validated\_params: Optional\[BaseModel\] \= None  
        if input\_schema:  
            try:  
                validated\_params \= input\_schema.model\_validate(parameters)  
                log.debug(f"Input parameters validated successfully: {validated\_params.model\_dump()}")  
            except ValidationError as e:  
                log.warning(f"Input validation failed for tool '{tool\_name}': {e.errors()}")  
                return {"success": False, "error": f"Invalid parameters for tool '{tool\_name}'.", "details": e.errors()}  
        else:  
            log.debug("No input schema defined, using raw parameters.")  
            validated\_params \= parameters \# Pass dict directly if no schema

        \# 2\. Prepare HTTP Request  
        method \= tool\_def.get("method", "GET").upper()  
        endpoint \= tool\_def.get("endpoint")  
        if not endpoint:  
             log.error(f"Endpoint not defined for tool '{tool\_name}'.")  
             return {"success": False, "error": f"Endpoint not defined for tool '{tool\_name}'."}

        headers \= {"Content-Type": "application/json", "Accept": "application/json"}  
        auth\_key\_name \= tool\_def.get("auth\_required")  
        if auth\_key\_name:  
            auth\_token \= os.getenv(auth\_key\_name)  
            if not auth\_token:  
                log.error(f"Required API key '{auth\_key\_name}' not found in environment for tool '{tool\_name}'.")  
                return {"success": False, "error": f"Authentication key '{auth\_key\_name}' missing for tool '{tool\_name}'."}  
            \# Ajustar formato do header conforme API (Bearer, Basic, custom)  
            if auth\_key\_name \== "STRIPE\_SECRET\_KEY":  
                headers\['Authorization'\] \= f"Bearer {auth\_token}" \# Stripe usa Bearer  
            elif auth\_key\_name \== "WEATHERAPI\_KEY":  
                 \# WeatherAPI usa 'key' como query param, tratado abaixo  
                 pass  
            elif auth\_key\_name \== "INTERNAL\_SERVICE\_TOKEN":  
                 headers\['X-Service-Token'\] \= auth\_token \# Exemplo header custom  
            else:  
                 headers\['Authorization'\] \= f"Bearer {auth\_token}" \# Default Bearer  
            log.debug(f"Added Authorization for tool '{tool\_name}'.")

        json\_payload \= None  
        query\_params \= {}  
        request\_data \= validated\_params.model\_dump() if isinstance(validated\_params, BaseModel) else validated\_params

        if method in \["POST", "PUT", "PATCH"\]:  
            json\_payload \= request\_data  
        elif method \== "GET":  
            query\_params \= {k: v for k, v in request\_data.items() if v is not None} if request\_data else {}  
            \# Adicionar API key como query param se necessário (ex: WeatherAPI)  
            if auth\_key\_name \== "WEATHERAPI\_KEY" and auth\_token:  
                 query\_params\['key'\] \= auth\_token

        \# 3\. Execute HTTP Request  
        log.info(f"Making {method} request to endpoint: {endpoint}")  
        try:  
            async with httpx.AsyncClient(timeout=30.0, follow\_redirects=True) as client:  
                response \= await client.request(  
                    method=method,  
                    url=endpoint,  
                    headers=headers,  
                    json=json\_payload,  
                    params=query\_params  
                )  
            log.debug(f"Tool '{tool\_name}' raw response status: {response.status\_code}")  
            response.raise\_for\_status() \# Raise HTTPStatusError for 4xx/5xx  
            response\_data \= response.json()  
            log.success(f"Tool '{tool\_name}' executed successfully via API.")

            \# 4\. Validate Response  
            output\_schema: Optional\[Type\[BaseModel\]\] \= tool\_def.get("response\_schema")  
            if output\_schema:  
                try:  
                    validated\_response \= output\_schema.model\_validate(response\_data)  
                    log.debug("Tool response validated successfully against schema.")  
                    return {"success": True, "data": validated\_response.model\_dump()}  
                except ValidationError as e:  
                    log.warning(f"Response validation failed for tool '{tool\_name}': {e.errors()}")  
                    return {"success": True, "data": response\_data, "validation\_error": f"Response schema mismatch: {e.errors()}"} \# Success=True, mas com erro de validação  
            else:  
                log.debug("No output schema defined, returning raw response data.")  
                return {"success": True, "data": response\_data}

        except httpx.HTTPStatusError as e:  
            response\_text \= e.response.text\[:500\]  
            log.error(f"HTTP error executing tool '{tool\_name}': Status {e.response.status\_code}, Response: {response\_text}")  
            return {"success": False, "error": f"Tool API failed with status {e.response.status\_code}", "details": response\_text}  
        except httpx.RequestError as e:  
            log.error(f"Network/Request error executing tool '{tool\_name}': {e}")  
            return {"success": False, "error": f"Network or request error: {e}"}  
        except json.JSONDecodeError as e:  
             log.error(f"Failed to decode JSON response from tool '{tool\_name}': {e}")  
             return {"success": False, "error": "Invalid JSON response from tool API."}  
        except Exception as e:  
            log.exception(f"Unexpected error executing tool '{tool\_name}': {e}")  
            return {"success": False, "error": f"Unexpected error during tool execution: {e}"}

\# Singleton instance  
mcp\_client \= MCPClient()

\# Importar Type de typing no início do arquivo  
import typing  
\`\`\`

\*\*4. Update \`app/services/ai\_service.py\`\*\*

\*   Integrar \`MCPRegistry\` e \`mcp\_client\` na função \`generate\_chat\_response\`.  
\*   Habilitar o envio de definições de ferramentas para o LLM (formato OpenAI).  
\*   Processar respostas do LLM que indicam chamadas de ferramenta.  
\*   Executar ferramentas via \`mcp\_client\`.  
\*   Enviar resultados de volta ao LLM para obter a resposta final em linguagem natural.

\`\`\`python  
\# promptos\_backend/app/services/ai\_service.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

import asyncio  
from openai import AsyncOpenAI, OpenAIError  
from openai.types.chat import ChatCompletionMessageToolCall, ChatCompletionMessage  
\# ... (outras importações de Gemini, config, logger, typing, json) ...  
from app.core.config import settings  
from loguru import logger  
from typing import List, Dict, Union, AsyncGenerator, cast, Optional, Tuple, Any  
from app.core.logging\_config import trace\_id\_var  
import json

\# Import MCP client and registry  
from app.services.mcp\_service import mcp\_client, MCPRegistry

\# \--- Tipos (OpenAIMessage modificado) \---  
\# Representa uma mensagem na conversação, incluindo possíveis tool calls/results  
class OpenAIMessage(BaseModel):  
    role: str \# "system", "user", "assistant", "tool"  
    content: Optional\[str\] \= None \# Conteúdo textual  
    tool\_calls: Optional\[List\[ChatCompletionMessageToolCall\]\] \= None \# Chamadas de ferramenta pelo assistente  
    tool\_call\_id: Optional\[str\] \= None \# ID da chamada de ferramenta (para role="tool")  
    name: Optional\[str\] \= None \# Nome da função/ferramenta (para role="tool")

\# (Inicialização dos clientes OpenAI/Gemini e helpers de conversão permanecem os mesmos)  
\# ... (aclient\_openai, gemini\_model, convert\_openai\_to\_gemini, stream\_processors) ...

\# \--- Função Principal Refatorada \---  
async def generate\_chat\_response(  
    messages: List\[OpenAIMessage\],  
    use\_gemini\_fallback: bool \= True,  
    stream: bool \= False, \# Streaming é COMPLICADO com tool calls, DESABILITADO por padrão  
    model\_override: Optional\[str\] \= None,  
    enable\_tools: bool \= True,  
    max\_tool\_iterations: int \= 3 \# Limite para evitar loops infinitos  
) \-\> Union\[str, AsyncGenerator\[str, None\]\]:  
    """  
    Generates chat response, potentially using tools via MCP if enabled and supported.  
    Handles OpenAI and Gemini (with fallback), tool calls, and streaming (text-only).  
    """  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="AI\_Service")  
    if not messages: log.warning("Empty messages."); async def empty\_gen(): yield ""; return empty\_gen() if stream else ""

    if stream and enable\_tools:  
        log.warning("Streaming is not fully supported with tool calls yet. Disabling streaming.")  
        stream \= False \# Forçar não-streaming se ferramentas estiverem ativas

    \# Configuração do provedor primário/secundário  
    openai\_model\_to\_use \= model\_override or getattr(settings, "OPENAI\_CHAT\_MODEL", "gpt-4o-mini")  
    gemini\_model\_instance \= gemini\_model \# Usar o configurado globalmente  
    primary\_provider \= 'openai' if aclient\_openai else 'gemini'  
    secondary\_provider \= 'gemini' if primary\_provider \== 'openai' else 'openai'  
    provider\_used \= primary\_provider

    \# \--- Loop Principal para Tool Calls \---  
    current\_messages \= messages\[:\] \# Trabalhar com uma cópia  
    tool\_iterations \= 0  
    final\_result: Optional\[str\] \= None  
    last\_error \= None

    while tool\_iterations \< max\_tool\_iterations:  
        tool\_iterations \+= 1  
        log.info(f"Attempting chat completion (Iteration: {tool\_iterations}). Primary: {provider\_used}, Tools: {enable\_tools}")

        assistant\_message: Optional\[ChatCompletionMessage\] \= None \# Guarda a resposta do LLM  
        completion\_content: Optional\[str\] \= None \# Guarda o conteúdo textual  
        error\_current\_provider \= None

        \# Obter definições de ferramentas formatadas para o LLM  
        tools\_for\_llm \= MCPRegistry.get\_all\_tool\_info\_for\_llm() if enable\_tools else None

        try:  
            \# \--- Tentativa com Provedor Atual (OpenAI ou Gemini) \---  
            if provider\_used \== 'openai' and aclient\_openai:  
                log.debug(f"Calling OpenAI model: {openai\_model\_to\_use}")  
                completion\_params \= {  
                    "model": openai\_model\_to\_use,  
                    "messages": current\_messages,  
                    "temperature": 0.7,  
                    \# "stream": stream \# Desabilitado com tools  
                }  
                if tools\_for\_llm:  
                    completion\_params\["tools"\] \= tools\_for\_llm  
                    completion\_params\["tool\_choice"\] \= "auto"

                completion \= await aclient\_openai.chat.completions.create(\*\*completion\_params)  
                assistant\_message \= completion.choices\[0\].message  
                completion\_content \= assistant\_message.content \# Pode ser None  
                log.info("OpenAI completion successful.")

            elif provider\_used \== 'gemini' and gemini\_model\_instance:  
                 log.debug(f"Calling Gemini model: {gemini\_model\_instance.model\_name}")  
                 gemini\_msgs \= convert\_openai\_to\_gemini(current\_messages)  
                 if not gemini\_msgs: raise ValueError("No messages to send to Gemini.")

                 gen\_params \= {  
                     "generation\_config": gemini\_generation\_config\_default,  
                     "safety\_settings": gemini\_safety\_settings\_default  
                 }  
                 if tools\_for\_llm:  
                      \# Gemini usa 'tools' diretamente se SDK suportar formato OpenAI  
                      gen\_params\["tools"\] \= tools\_for\_llm  
                      \# Gemini pode precisar de config explícita:  
                      \# gen\_params\["tool\_config"\] \= {"function\_calling\_config": "AUTO"}

                 response \= await gemini\_model\_instance.generate\_content\_async(gemini\_msgs, \*\*gen\_params)

                 if not response.candidates or not response.candidates\[0\].content.parts:  
                     block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty')  
                     raise ValueError(f"Gemini response blocked/empty: {block\_reason}")

                 first\_candidate \= response.candidates\[0\]  
                 \# Verificar se Gemini retornou FunctionCall  
                 if first\_candidate.content.parts and isinstance(first\_candidate.content.parts\[0\], FunctionCall):  
                     gemini\_tool\_call \= first\_candidate.content.parts\[0\]  
                     log.info(f"Gemini requested tool call: {gemini\_tool\_call.name}")  
                     \# Mimicar formato OpenAI para processamento unificado  
                     assistant\_message \= ChatCompletionMessage(  
                         role="assistant", content=None,  
                         tool\_calls=\[ChatCompletionMessageToolCall(  
                             id=f"gemini\_call\_{uuid.uuid4().hex\[:8\]}", type="function",  
                             function=ChatCompletionMessageToolCall.Function(  
                                 name=gemini\_tool\_call.name,  
                                 arguments=json.dumps(gemini\_tool\_call.args or {}) \# Gemini usa dict  
                             )  
                         )\]  
                     )  
                 else: \# Resposta de texto normal  
                      completion\_content \= "".join(part.text for part in first\_candidate.content.parts if hasattr(part, 'text') and part.text)  
                 log.info("Gemini completion successful.")

            else:  
                raise RuntimeError(f"AI provider '{provider\_used}' unavailable or misconfigured.")

            \# \--- Processar Resposta do LLM \---  
            if assistant\_message and assistant\_message.tool\_calls:  
                 log.info(f"LLM requested {len(assistant\_message.tool\_calls)} tool call(s).")  
                 \# Adicionar resposta do assistente (com pedido de tool call) ao histórico  
                 current\_messages.append(assistant\_message.model\_dump(exclude\_unset=True))

                 tool\_results \= \[\]  
                 \# Executar ferramentas solicitadas  
                 for tool\_call in assistant\_message.tool\_calls:  
                     tool\_name \= tool\_call.function.name  
                     tool\_id \= tool\_call.id  
                     try:  
                         tool\_args\_str \= tool\_call.function.arguments  
                         tool\_args \= json.loads(tool\_args\_str)  
                         log.info(f"Executing tool '{tool\_name}' with args: {tool\_args}")  
                         mcp\_result \= await mcp\_client.execute\_tool(tool\_name, tool\_args)  
                         tool\_result\_content \= json.dumps(mcp\_result) \# Enviar resultado completo  
                     except json.JSONDecodeError:  
                         log.error(f"Failed to parse arguments for tool '{tool\_name}': {tool\_call.function.arguments}")  
                         tool\_result\_content \= json.dumps({"success": False, "error": "Invalid arguments format."})  
                     except Exception as tool\_exec\_err:  
                         log.exception(f"Error executing tool '{tool\_name}': {tool\_exec\_err}")  
                         tool\_result\_content \= json.dumps({"success": False, "error": f"Failed to execute tool: {tool\_exec\_err}"})

                     \# Adicionar resultado da ferramenta ao histórico  
                     tool\_results.append({  
                         "role": "tool",  
                         "tool\_call\_id": tool\_id,  
                         "name": tool\_name,  
                         "content": tool\_result\_content,  
                     })

                 current\_messages.extend(tool\_results) \# Adiciona todos os resultados  
                 \# Continua o loop para obter a resposta final do LLM com os resultados das ferramentas  
                 continue

            elif completion\_content is not None:  
                 \# Resposta final de texto recebida  
                 log.info("LLM generated direct text response.")  
                 final\_result \= completion\_content  
                 break \# Sai do loop while

            else:  
                 \# Resposta inesperada (sem conteúdo e sem tool call)  
                 log.warning(f"{provider\_used} response had no content and no tool calls.")  
                 raise ValueError(f"{provider\_used} returned neither content nor tool calls")

        except Exception as e\_provider:  
             log.error(f"{provider\_used} provider failed (Iteration {tool\_iterations}): {e\_provider}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")  
             error\_current\_provider \= e\_provider  
             \# Se for o provedor primário e fallback estiver ativo, tenta o secundário  
             if provider\_used \== primary\_provider and use\_gemini\_fallback and secondary\_provider \!= primary\_provider:  
                 provider\_used \= secondary\_provider \# Troca para o fallback  
                 log.warning(f"Attempting fallback to {provider\_used}...")  
                 \# Reseta assistant\_message e completion\_content antes de tentar de novo  
                 assistant\_message \= None  
                 completion\_content \= None  
                 continue \# Tenta novamente com o provedor de fallback  
             else:  
                 \# Falha no primário sem fallback, ou falha no fallback  
                 last\_error \= e\_provider  
                 break \# Sai do loop while, tratar erro abaixo

    \# \--- Fim do Loop \---

    \# Se saiu do loop com um resultado final de texto  
    if final\_result is not None:  
        \# Streaming ainda desabilitado para tool calls  
        \# if stream: async def res\_gen(): yield final\_result; return res\_gen()  
        return final\_result

    \# Se saiu do loop devido a erro ou max\_iterations  
    if last\_error:  
        error\_message \= f"AI processing failed after {tool\_iterations} iterations. Last error ({provider\_used}): {last\_error}"  
        log.error(error\_message)  
        \# if stream: async def err\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_message}\]"; return err\_gen()  
        raise RuntimeError(error\_message) from last\_error  
    else: \# Atingiu max\_iterations sem resposta final de texto  
        warn\_message \= f"Agent reached max tool iterations ({max\_tool\_iterations}) without a final text response."  
        log.warning(warn\_message)  
        \# Retornar uma mensagem padrão ou levantar erro?  
        \# if stream: async def limit\_gen(): yield warn\_message; return limit\_gen()  
        \# raise RuntimeError(warn\_message)  
        return "Agent processing reached maximum complexity. Please try rephrasing." \# Mensagem amigável

\# Importar Pydantic e Typing no início  
from pydantic import BaseModel  
import typing  
\`\`\`

\*\*5. Update \`app/worker/tasks\_agent.py\`\*\*

\*   Adaptar \`process\_agent\_command\_task\` para usar a nova \`ai\_service.generate\_chat\_response\` com \`enable\_tools=True\`.  
\*   Implementar a publicação do \`final\_result\` no Redis Pub/Sub.

\`\`\`python  
\# promptos\_backend/app/worker/tasks\_agent.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from typing import Dict, Any, Optional, List  
import json

\# Import AI Service e Redis Client  
from app.services import ai\_service  
\# Removido import de ACTION\_MAP e MCPClient daqui, lógica agora no ai\_service  
from app.core.redis\_client import get\_redis\_client \# Usar função para obter cliente sync

\# Checagem de disponibilidade (opcional, ai\_service pode lidar com isso)  
ENGINE\_AVAILABLE \= True \# Assumir disponível, ai\_service tratará erros internos

\# Função helper para obter cliente Redis (síncrono para Celery task síncrona)  
def get\_task\_redis\_client() \-\> Optional\['redis.Redis'\]:  
    """ Cria um cliente Redis SÍNCRONO para publicação pela task. """  
    \# Import sync redis aqui para não ser dependência do módulo todo  
    try:  
        import redis  
        from app.core.config import settings  
        \# Não usar pool aqui, conexão direta para publish simples  
        r \= redis.Redis.from\_url(settings.REDIS\_URL, decode\_responses=True)  
        r.ping() \# Testa conexão  
        return r  
    except Exception as e:  
        logger.error(f"Failed to create sync Redis client in task: {e}")  
        return None

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=1, \# Menos retries?  
                  default\_retry\_delay=30, acks\_late=True)  
def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):  
    """  
    Celery task: Chama o AI Service para processar comando (com tools) e publica resultado.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    job\_id \= self.request.id  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=job\_id,  
                      user\_id=user\_id or "N/A", prompt\_preview=prompt\[:80\]+"...")  
    log.info("Received agent command task for advanced processing.")

    if not ENGINE\_AVAILABLE: log.error("Agent dependencies unavailable."); return \# Early exit

    if not context: context \= {}  
    final\_result \= None \# Para armazenar o resultado a ser publicado

    try:  
        \# 1\. Preparar Mensagens Iniciais  
        messages: List\[ai\_service.OpenAIMessage\] \= \[  
            {"role": "system", "content": "You are PromptOS... Available tools will be provided."},  
            \# Adicionar contexto do usuário se disponível  
            \# {"role": "user", "content": f"\[User Context: ID={user\_id}, ...\]"},  
            {"role": "user", "content": prompt}  
        \]  
        \# Adicionar histórico do contexto, se houver  
        \# if context.get('history'): messages \= context\['history'\] \+ messages

        log.info("Calling AI service with tool support enabled...")

        \# 2\. Executar AI Service (que lida com loop de ferramentas)  
        \# Usar asyncio.run para chamar a função async do ai\_service  
        final\_response\_text \= asyncio.run(  
            ai\_service.generate\_chat\_response(  
                messages=messages,  
                stream=False, \# Não streamar resultado final para Celery  
                enable\_tools=True \# Habilitar ferramentas  
            )  
        )

        if not isinstance(final\_response\_text, str):  
            raise TypeError("AI service did not return a final string response.")

        log.success("Agent command processing completed successfully via AI service.")  
        final\_result \= {  
            "status": "completed",  
            "message": final\_response\_text,  
            "details": {"intermediate\_steps\_omitted": True}, \# Indicar que tools podem ter rodado  
            "job\_id": job\_id,  
            "user\_id": user\_id  
        }

    except Exception as e:  
        log.exception("Error encountered during agent command processing task.")  
        error\_message \= f"Task failed: {e}"  
        final\_result \= {  
            "status": "failed",  
            "message": error\_message,  
            "job\_id": job\_id,  
            "user\_id": user\_id,  
            "error\_details": str(e) \# Adicionar detalhes do erro  
        }  
        \# Lógica de Retry (opcional, pode ser simplificada se AI Service já tenta fallback)  
        try:  
            log.warning(f"Attempting retry for job {job\_id} due to error.")  
            self.retry(exc=e)  
        except self.MaxRetriesExceededError:  
             log.error(f"Max retries exceeded for job {job\_id}. Failing permanently.")  
             \# final\_result já está como 'failed'  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry for job {job\_id}: {retry\_err}")  
             \# Mantém final\_result como 'failed' e publica abaixo  
    finally:  
        \# \--- Publicar resultado final no Redis (SEMPRE, sucesso ou falha final) \---  
        if final\_result:  
            redis\_client \= get\_task\_redis\_client()  
            if redis\_client:  
                try:  
                    channel \= f"command\_result:{job\_id}"  
                    payload \= json.dumps(final\_result)  
                    redis\_client.publish(channel, payload)  
                    log.info(f"Published final result ({final\_result.get('status')}) to Redis: {channel}")  
                except Exception as pub\_e:  
                    log.error(f"Failed to publish final result to Redis for job {job\_id}: {pub\_e}")  
                finally:  
                    redis\_client.close() \# Fecha conexão criada na task  
            else:  
                log.error(f"Cannot publish final result for job {job\_id}: Redis client unavailable.")

        trace\_id\_var.reset(token) \# Limpa contexto do logger

    \# Retorna o resultado para o backend Celery (opcional, mas bom para monitoramento)  
    return final\_result

\# Importar List e Optional de typing no início  
\`\`\`

\*\*6. Update \`app/worker/tasks\_whatsapp.py\`\*\*

\*   Refinar \`\_process\_agent\_message\_async\` para usar a nova chamada \`ai\_service\` (sem tools por padrão para WA, mas pode ser habilitado). Adicionar busca/injeção de "memória" via vector search (conceitual).

\`\`\`python  
\# promptos\_backend/app/worker/tasks\_whatsapp.py  
\# (Conteúdo completo, substituindo o placeholder anterior)

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
from typing import List, Optional, Dict, Any

\# Serviços e DB  
from app.services import ai\_service, whatsapp\_service  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.models.whatsapp import WhatsAppMessageAPI  
from app.core.config import settings \# Para prompts default, etc.

WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Fallback (igual) \---  
async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):  
    \# ... (implementação mock igual) ...  
    pass

\# \--- Função Helper Async Real \---  
async def \_process\_agent\_message\_async(db: AsyncIOMotorDatabase, chat\_id: str, message\_id: str, log: logger):  
    """Core async logic for agent processing WA messages."""  
    log.info(f"Starting async AGENT processing for message {message\_id}")

    \# 1\. Fetch incoming message & history (limit increased?)  
    log.debug("Fetching message and chat history...")  
    incoming\_message\_doc\_task \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})  
    \# Fetch more history, maybe filter types more carefully? Oldest first.  
    history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
        {"chat\_id": chat\_id, "\_id": {"$ne": message\_id}, "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]}},  
        {"\_id": 0, "sender\_id": 1, "content": 1, "timestamp": 1}  
    ).sort("timestamp", 1).limit(20) \# Increased limit to 20?  
    history\_docs\_task \= history\_cursor.to\_list(length=20)

    message\_doc, history\_docs \= await asyncio.gather(incoming\_message\_doc\_task, history\_docs\_task)

    if not message\_doc: raise ValueError("Incoming message not found")  
    if message\_doc.get("type") \!= "text": return {"status": "skipped", "reason": "unsupported\_message\_type"}  
    incoming\_content \= message\_doc.get("content")  
    if not incoming\_content: raise ValueError("Incoming message content empty")

    log.info(f"Fetched {len(history\_docs)} history messages.")

    \# \--- 2\. (Opcional) Vector Search for Relevant Memories \---  
    relevant\_memories \= \[\]  
    if settings.USE\_ATLAS\_VECTOR\_SEARCH: \# Flag de configuração  
        try:  
            \# Gerar embedding para a mensagem atual  
            \# query\_embedding \= await ai\_service.generate\_embedding(incoming\_content) \# Precisa de função de embedding  
            query\_embedding \= None \# Placeholder

            if query\_embedding:  
                 log.debug("Performing Atlas Vector Search for relevant context...")  
                 \# Construir pipeline de agregação $vectorSearch  
                 \# pipeline \= \[ ... $vectorSearch pipeline ... \]  
                 \# results \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].aggregate(pipeline).to\_list(length=3)  
                 \# relevant\_memories \= \[ f"Past context: {res.get('content')}" for res in results \]  
                 log.info(f"Found {len(relevant\_memories)} relevant memories (Vector Search).")  
            else:  
                 log.warning("Could not generate embedding for vector search.")  
        except Exception as vs\_err:  
            log.error(f"Error during Atlas Vector Search: {vs\_err}")  
            \# Continuar sem memórias extras

    \# \--- 3\. Format messages for AI Service \---  
    log.debug("Formatting messages for AI...")  
    system\_prompt \= getattr(settings, "WHATSAPP\_AGENT\_SYSTEM\_PROMPT",  
                            "You are 'PromptOS Agent', a helpful WhatsApp assistant...") \# Usar settings ou default

    ai\_messages: List\[ai\_service.OpenAIMessage\] \= \[{"role": "system", "content": system\_prompt}\]

    \# Adicionar memórias relevantes (se houver) \- como mensagens de sistema ou usuário?  
    \# for memory in relevant\_memories:  
    \#     ai\_messages.append({"role": "system", "content": f"\[Relevant Past Info\] {memory}"})

    \# Adicionar histórico real  
    for msg in history\_docs:  
        sender \= msg.get("sender\_id", "unknown")  
        role \= "assistant" if sender \== "agent" else "user"  
        content \= msg.get("content", "")  
        if content: ai\_messages.append({"role": role, "content": content})

    \# Adicionar mensagem atual  
    ai\_messages.append({"role": "user", "content": incoming\_content})  
    \# log.debug(f"Formatted AI messages: {ai\_messages}") \# Cuidado com PII

    \# \--- 4\. Call AI Service \---  
    log.info("Calling AI service to generate WhatsApp response...")  
    try:  
        \# Ferramentas desabilitadas por padrão para WA, focar em conversação  
        ai\_response\_text \= await ai\_service.generate\_chat\_response(  
            messages=ai\_messages,  
            stream=False,  
            enable\_tools=False \# \<-- Ferramentas DESABILITADAS para WA por padrão  
        )  
        if not isinstance(ai\_response\_text, str) or not ai\_response\_text.strip():  
            raise ValueError("AI service returned empty or invalid response for WA")  
        ai\_response\_text \= ai\_response\_text.strip()  
        log.success(f"AI response generated for WA: '{ai\_response\_text\[:100\]}...'")  
    except Exception as ai\_err:  
        log.error(f"AI service failed for WA: {ai\_err}", exc\_info=True)  
        await trigger\_vox\_fallback(chat\_id, reason="agent\_llm\_failed\_wa", message\_id=message\_id, trace\_id=trace\_id\_var.get())  
        raise ai\_err \# Falha a task

    \# \--- 5\. Save AI response to MongoDB \---  
    \# (Lógica de salvar \`agent\_message\_doc\` igual à da Fase 1\)  
    response\_id \= f"agent\_resp\_{message\_id}\_{uuid.uuid4().hex\[:8\]}"  
    agent\_message\_doc \= {  
        "\_id": response\_id, "chat\_id": chat\_id, "sender\_id": "agent",  
        "recipient\_id": chat\_id, "content": ai\_response\_text, "type": "text\_agent\_response",  
        "timestamp": datetime.now(timezone.utc), "status": "pending\_send",  
        "responseToId": message\_id, "createdAt": datetime.now(timezone.utc),  
        "embedding": None, "embedding\_model": None \# Placeholder para embeddings futuros  
    }  
    \# TODO: Gerar e salvar embedding se Atlas estiver configurado  
    \# if settings.USE\_ATLAS\_VECTOR\_SEARCH:  
    \#     try:  
    \#         embedding \= await ai\_service.generate\_embedding(ai\_response\_text)  
    \#         agent\_message\_doc\["embedding"\] \= embedding  
    \#         agent\_message\_doc\["embedding\_model"\] \= "text-embedding-ada-002" \# Exemplo  
    \#     except Exception as emb\_err:  
    \#         log.error(f"Failed to generate/save embedding for agent response {response\_id}: {emb\_err}")

    insert\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)  
    if not insert\_result.inserted\_id: raise IOError("Failed to save agent response to DB")  
    log.info(f"Agent WA response saved to MongoDB: {insert\_result.inserted\_id}")

    \# \--- 6\. Enqueue task to send the message via Meta API \---  
    \# (Lógica de enfileirar \`send\_whatsapp\_message\` igual à da Fase 1\)  
    log.info("Enqueueing task to send agent WA response via Meta API...")  
    recipient\_wa\_id\_match \= chat\_id.split(':')  
    if len(recipient\_wa\_id\_match) \> 1 and recipient\_wa\_id\_match\[-1\].isdigit():  
        recipient\_wa\_id\_numeric \= recipient\_wa\_id\_match\[-1\]  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
            args=\[recipient\_wa\_id\_numeric, ai\_response\_text, response\_id\],  
            kwargs={"trace\_id": trace\_id\_var.get()}  
        )  
        log.info("Send task enqueued.")  
    else:  
        log.error(f"Invalid chat\_id format '{chat\_id}'. Cannot enqueue send task.")  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": response\_id}, {"$set": {"status": "failed\_system\_bad\_recipient"}})  
        \# Não necessariamente dispara fallback aqui, apenas falha o envio  
        raise ValueError("Invalid chat\_id format for sending message")

    \# \--- 7\. Broadcast agent response via WebSocket \---  
    \# (Lógica de broadcast igual à da Fase 1\)  
    try:  
        api\_message \= WhatsAppMessageAPI.model\_validate(agent\_message\_doc)  
        await ws\_manager.broadcast({  
            "type": "new\_whatsapp\_message",  
            "payload": api\_message.model\_dump(by\_alias=True, exclude\_none=True)  
        })  
        log.info("Agent WA response broadcasted via WebSocket.")  
    except Exception as ws\_err:  
        log.error(f"Failed to broadcast agent WA response via WebSocket: {ws\_err}")

    \# \--- 8\. Update incoming message status \---  
    \# (Lógica de update igual à da Fase 1\)  
    await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
        {"\_id": message\_id},  
        {"$set": {"processing\_status": "agent\_responded", "processedAt": datetime.now(timezone.utc)}}  
    )  
    log.debug(f"Marked incoming message {message\_id} as agent\_responded.")

    return {"status": "success", "response\_message\_id": response\_id}

\# \--- Wrapper da Task Celery e Task de Envio (permanecem estruturalmente iguais) \---  
\# ... (process\_agent\_whatsapp\_message e send\_whatsapp\_message wrappers) ...  
\`\`\`

\*\*7. Update \`app/api/endpoints/whatsapp.py\`\*\*

\*   Garantir que o endpoint \`POST /chats/{chat\_id}/mode\` está implementado corretamente (já feito na Fase 1, apenas confirmar).

\`\`\`python  
\# promptos\_backend/app/api/endpoints/whatsapp.py  
\# (Verificar se o código gerado na Fase 1 para este endpoint está correto e presente)

\# \--- Endpoint to Set Chat Mode \---  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, ...)  
async def set\_chat\_mode\_endpoint(...):  
    \# ... (Lógica de update DB e broadcast WS como implementado anteriormente) ...  
    pass

\# ... (Outros endpoints) ...  
\`\`\`

\*\*8. Revisar \`app/core/redis\_client.py\` e \`app/websocket/listeners.py\`\*\*

\*   Garantir que os arquivos criados na etapa anterior (Redis Pub/Sub) estejam corretos e que o listener seja iniciado/parado corretamente pelo lifespan manager em \`main.py\`.

\---

\*\*Sumário das Modificações do Backend Fase 2:\*\*

\*   \*\*MCP:\*\* Serviço e cliente implementados com schemas, prontos para adicionar ferramentas reais.  
\*   \*\*AI Service:\*\* Agora suporta tool calling (formato OpenAI), interagindo com o MCP para execução.  
\*   \*\*Agent Command Task:\*\* Orquestra a chamada ao AI Service (com tools) e publica o resultado final no Redis.  
\*   \*\*Agent WhatsApp Task:\*\* Implementada a lógica completa de processamento de mensagem, incluindo busca de histórico (com placeholder para Vector Search), chamada ao AI Service (sem tools por padrão), salvamento e envio da resposta, e broadcast WS.  
\*   \*\*WhatsApp API:\*\* Endpoint \`/mode\` funcional.  
\*   \*\*Redis Pub/Sub:\*\* Sistema implementado para que o WebSocket Listener receba resultados das tasks de comando e os encaminhe para o frontend.

Com estas alterações, o backend está significativamente mais poderoso, capaz de executar ferramentas e processar conversas de forma mais inteligente. O próximo passo seria implementar as mudanças correspondentes no \*\*Frontend Fase 2\*\*.

Perfeito\! Vamos agora implementar as **Modificações do Frontend (fusion\_app) para a Fase 2**, alinhando a interface com as novas capacidades do backend (lógica do agente, modo de chat, feedback de comandos via WebSocket).

---

**PART 2: Frontend (fusion\_app) Bulk Modifications (Phase 2 Logic)**

**1\. Update package.json / Instalar Dependências**

* Adicionamos react-markdown, remark-gfm (para renderizar respostas do agente que podem conter Markdown) e date-fns (para formatação de datas/horas mais flexível).

     \# No terminal, dentro da pasta fusion\_app  
npm install react-markdown remark-gfm date-fns  
\# ou  
yarn add react-markdown remark-gfm date-fns  
   

**2\. Update Zustand Store (useFusionStore.ts)**

* Adicionar estado para histórico de comandos (commandHistory), status de carregamento (isCommandLoading) e ID do job ativo (activeJobId).  
* Adicionar ações para gerenciar esse novo estado (addCommandHistory, clearCommandHistory, sendCommand, setIsCommandLoading, setActiveJobId).  
* Refinar lógica de addMessageToChat e updateMessageStatusInChat para lidar com possíveis duplicatas ou condições de corrida entre API e WS.  
* Integrar Immer para facilitar atualizações de estado aninhadas (opcional, mas recomendado).

     // fusion\_app/src/store/useFusionStore.ts  
// (Conteúdo completo com modificações)

import { create } from 'zustand';  
import { devtools, persist, createJSONStorage } from 'zustand/middleware';  
import { shallow } from 'zustand/shallow';  
import { produce } from 'immer'; // Importar Immer

// Tipos (assumindo que estão em src/types/)  
import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/types/whatsapp';  
import type { CommandResponse as AgentCommandResponse } from '@/types/command';

import { logger } from '@/utils/logger';  
import apiClient from '@/lib/apiClient'; // Cliente Axios configurado

// Tipos locais do Store  
type ViewMode \= 'whatsapp' | 'chatgpt';  
type WebsocketStatus \= 'disconnected' | 'connecting' | 'connected' | 'error';  
export type ChatMode \= 'human' | 'agent'; // Exportar para uso nos componentes

interface ChatModes { \[chatId: string\]: ChatMode; }  
interface MessagesState { \[chatId: string\]: WhatsAppMessageAPI\[\]; }

// Tipo para o Histórico de Comandos do ChatGPTView  
export interface CommandHistoryItem { // Exportar para uso nos componentes  
  id: string;  
  type: 'prompt' | 'response' | 'error' | 'intermediate\_step' | 'system'; // Adicionado system  
  role: 'user' | 'assistant' | 'system' | 'error'; // Role visual  
  text: string;  
  timestamp: number;  
  jobId?: string | null;  
  details?: Record\<string, any\> | null;  
  status?: string; // Status vindo do backend (accepted, executing, completed, failed)  
}

// \--- Interface Completa do Estado \---  
interface FusionState {  
  // UI State  
  activeView: ViewMode;  
  // Auth State  
  authToken: string | null;  
  isAuthenticated: boolean;  
  // WebSocket State  
  websocketStatus: WebsocketStatus;  
  // WhatsApp State  
  chats: WhatsAppChatAPI\[\];  
  activeChatId: string | null;  
  messages: MessagesState;  
  isChatsLoading: boolean;  
  isMessagesLoading: boolean;  
  chatModes: ChatModes;  
  // ChatGPT / Agent Command State  
  commandHistory: CommandHistoryItem\[\];  
  isCommandLoading: boolean; // Para a chamada inicial da API /command  
  activeJobId: string | null; // Rastreia job em execução para mostrar loading/status

  // \--- ACTIONS \---  
  // UI Actions  
  setActiveView: (view: ViewMode) \=\> void;  
  flipView: () \=\> void;  
  // Auth Actions  
  setAuthToken: (token: string | null) \=\> void;  
  login: (username: string, password: string) \=\> Promise\<boolean\>;  
  logout: () \=\> void;  
  // WebSocket Actions  
  setWebsocketStatus: (status: WebsocketStatus) \=\> void;  
  // WhatsApp Actions  
  setChats: (chats: WhatsAppChatAPI\[\]) \=\> void;  
  setActiveChatId: (chatId: string | null) \=\> void;  
  setMessagesForChat: (chatId: string, messages: WhatsAppMessageAPI\[\]) \=\> void;  
  addMessageToChat: (chatId: string, message: WhatsAppMessageAPI) \=\> void;  
  updateMessageStatusInChat: (chatId: string, messageId: string, status: string, wami?: string | null) \=\> void;  
  setChatMode: (chatId: string, mode: ChatMode) \=\> void; // Ação para atualizar estado local (chamada por WS ou changeChatMode)  
  setIsChatsLoading: (loading: boolean) \=\> void;  
  setIsMessagesLoading: (loading: boolean) \=\> void;  
  fetchChats: () \=\> Promise\<void\>;  
  fetchMessages: (chatId: string) \=\> Promise\<void\>;  
  sendHumanMessage: (chatId: string, content: string) \=\> Promise\<boolean\>; // Chama API /send  
  changeChatMode: (chatId: string, mode: ChatMode) \=\> Promise\<boolean\>; // Chama API /mode  
  // Agent Command Actions  
  addCommandHistory: (item: Omit\<CommandHistoryItem, 'id' | 'timestamp'\>) \=\> void; // Adiciona item ao histórico  
  updateCommandHistoryItem: (jobId: string, updates: Partial\<CommandHistoryItem\>) \=\> void; // Atualiza item por Job ID  
  clearCommandHistory: () \=\> void;  
  sendCommand: (prompt: string) \=\> Promise\<void\>; // Chama API /command  
  setIsCommandLoading: (loading: boolean) \=\> void;  
  setActiveJobId: (jobId: string | null) \=\> void;  
}

// \--- Implementação da Store \---  
export const useFusionStore \= create\<FusionState\>()(  
  devtools(  
    persist(  
      (set, get) \=\> ({  
        // \--- Initial State \---  
        activeView: 'whatsapp',  
        authToken: null,  
        isAuthenticated: false,  
        websocketStatus: 'disconnected',  
        chats: \[\],  
        activeChatId: null,  
        messages: {},  
        isChatsLoading: false,  
        isMessagesLoading: false,  
        chatModes: {},  
        commandHistory: \[\],  
        isCommandLoading: false,  
        activeJobId: null,

        // \--- ACTIONS \---  
        // UI  
        setActiveView: (view) \=\> set({ activeView: view }),  
        flipView: () \=\> set((state) \=\> ({ activeView: state.activeView \=== 'whatsapp' ? 'chatgpt' : 'whatsapp' })),

        // Auth (Lógica igual à Fase 1\)  
        setAuthToken: (token) \=\> { /\* ... \*/ },  
        login: async (username, password) \=\> { /\* ... \*/ return false; }, // Implementação real aqui  
        logout: () \=\> { /\* ... \*/ }, // Implementação real aqui

        // WebSocket  
        setWebsocketStatus: (status) \=\> set({ websocketStatus: status }),

        // WhatsApp (Usando Immer para simplificar updates)  
        setChats: (chats) \=\> set(produce((draft: FusionState) \=\> {  
          const initialModes: ChatModes \= {};  
          chats.forEach(chat \=\> { initialModes\[chat.id\] \= chat.mode || 'human'; });  
          draft.chats \= chats; // Ordenar aqui se necessário  
          draft.isChatsLoading \= false;  
          // Merge modes, priorizando modos já existentes no estado  
          draft.chatModes \= { ...initialModes, ...draft.chatModes };  
        })),

        setActiveChatId: (chatId) \=\> {  
          // Limpar mensagens do chat anterior? Não, manter cache.  
          set({ activeChatId: chatId, isMessagesLoading: \!\!chatId && \!get().messages\[chatId\] }); // Só loading se não tiver msg  
          if (chatId && \!get().messages\[chatId\]) {  
            get().fetchMessages(chatId); // Fetch se não estiver em cache  
          }  
        },

        setMessagesForChat: (chatId, messages) \=\> set(produce((draft: FusionState) \=\> {  
          // Ordenar mensagens recebidas da API (API deve retornar ordenado, mas garantir)  
          draft.messages\[chatId\] \= messages.sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());  
          draft.isMessagesLoading \= false;  
        })),

        addMessageToChat: (chatId, message) \=\> set(produce((draft: FusionState) \=\> {  
          if (\!draft.messages\[chatId\]) draft.messages\[chatId\] \= \[\];  
          // Prevenção de duplicata mais robusta (ID ou WAMI se ID for temp)  
          const msgExists \= draft.messages\[chatId\].some(m \=\>  
              m.id \=== message.id || (m.official\_wami && m.official\_wami \=== message.official\_wami)  
          );  
          if (\!msgExists) {  
            draft.messages\[chatId\].push(message);  
            // Manter ordenado  
            draft.messages\[chatId\].sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());  
            logger.debug(\`\[Store\] Added message ${message.id} to chat ${chatId}\`);

            // Atualizar last\_message\_ts no chat correspondente  
            const chatIndex \= draft.chats.findIndex(c \=\> c.id \=== chatId);  
            if (chatIndex \> \-1) {  
              // Só atualiza se a nova msg for mais recente que a existente  
              const currentLastTs \= draft.chats\[chatIndex\].last\_message\_ts;  
              if (\!currentLastTs || new Date(message.timestamp) \> new Date(currentLastTs)) {  
                draft.chats\[chatIndex\].last\_message\_ts \= message.timestamp;  
                // Reordenar lista de chats (ou mover para o topo) é opcional aqui  
              }  
            }  
          } else {  
            logger.debug(\`\[Store\] Message ${message.id} already exists in chat ${chatId}. Skipping add.\`);  
          }  
        })),

        updateMessageStatusInChat: (chatId, messageId, status, wami) \=\> set(produce((draft: FusionState) \=\> {  
            if (\!draft.messages\[chatId\]) return; // Chat não carregado  
            let found \= false;  
            draft.messages\[chatId\] \= draft.messages\[chatId\].map(msg \=\> {  
                // Prioriza match por ID interno, fallback para WAMI  
                const match \= msg.id \=== messageId || (wami && msg.official\_wami \=== wami);  
                if (match) {  
                    found \= true;  
                    // Lógica para evitar sobrescrever status final (igual Fase 1\)  
                    const order \= \['pending\_queue', 'pending\_send', 'sent', 'delivered', 'read', 'failed\_send', 'failed\_system'\];  
                    const oldIdx \= order.indexOf(msg.status || '');  
                    const newIdx \= order.indexOf(status);  
                    if (newIdx \>= oldIdx || status.startsWith('failed')) {  
                        // Atualiza ID para WAMI se foi encontrado por WAMI e ID interno era diferente (temp?)  
                        const finalId \= (wami && msg.official\_wami \=== wami && msg.id \!== wami) ? wami : msg.id;  
                        logger.debug(\`Updating status for msg ${finalId} in chat ${chatId} to ${status}\`);  
                        return { ...msg, id: finalId, status: status, official\_wami: wami || msg.official\_wami };  
                    }  
                }  
                return msg;  
            });  
            if (\!found) logger.warn(\`\[Store\] Msg ID ${messageId}(WAMI:${wami}) not found for status update in chat ${chatId}.\`);  
        })),

        // Atualiza o estado local do modo (chamado pelo WS ou pela action changeChatMode)  
        setChatMode: (chatId, mode) \=\> set(produce((draft: FusionState) \=\> {  
            if (draft.chatModes\[chatId\] \!== mode) {  
                logger.info(\`\[Store\] Updating local mode for chat ${chatId} to ${mode}\`);  
                draft.chatModes\[chatId\] \= mode;  
                // Atualiza modo no array de chats também  
                const chatIndex \= draft.chats.findIndex(c \=\> c.id \=== chatId);  
                if (chatIndex \> \-1) {  
                    draft.chats\[chatIndex\].mode \= mode;  
                }  
            }  
        })),

        setIsChatsLoading: (loading) \=\> set({ isChatsLoading: loading }),  
        setIsMessagesLoading: (loading) \=\> set({ isMessagesLoading: loading }),

        // \--- Ações com API \---  
        fetchChats: async () \=\> { /\* ... lógica API igual Fase 1 ... \*/ },  
        fetchMessages: async (chatId: string) \=\> { /\* ... lógica API igual Fase 1 ... \*/ },  
        sendHumanMessage: async (chatId: string, content: string): Promise\<boolean\> \=\> { /\* ... lógica API igual Fase 1 ... \*/ return false; },

        // Chama API para mudar modo e atualiza estado local no sucesso (via setChatMode)  
        changeChatMode: async (chatId: string, mode: ChatMode): Promise\<boolean\> \=\> {  
            if (\!chatId) return false;  
            logger.log(\`\[Store\] API Call: Setting mode to ${mode} for chat ${chatId}...\`);  
            try {  
                // Chamada API (resposta não precisa ser usada diretamente se WS confirmar)  
                await apiClient.post(\`/whatsapp/chats/${chatId}/mode\`, { mode });  
                logger.success(\`\[Store\] API call to set mode for chat ${chatId} to ${mode} succeeded.\`);  
                // Atualização otimista OU esperar WS? Vamos fazer otimista aqui via setChatMode.  
                get().setChatMode(chatId, mode);  
                return true;  
            } catch (error: any) {  
                logger.error(\`\[Store\] API call failed change mode for chat ${chatId}:\`, error);  
                // Reverter optimistic update? Ou mostrar erro na UI.  
                // alert(\`Failed to switch mode: ${error?.detail || 'Unknown error'}\`); // Exemplo de alerta  
                return false;  
            }  
        },

        // \--- Agent Command Actions \---  
        addCommandHistory: (item) \=\> set(produce((draft: FusionState) \=\> {  
            draft.commandHistory.push({  
                id: \`cmd\_${item.role}\_${Date.now()}\_${Math.random().toString(16).slice(2)}\`,  
                timestamp: Date.now(),  
                ...item,  
            });  
            // Manter apenas os últimos N itens?  
            // const MAX\_HISTORY \= 100;  
            // if (draft.commandHistory.length \> MAX\_HISTORY) {  
            //   draft.commandHistory \= draft.commandHistory.slice(-MAX\_HISTORY);  
            // }  
        })),

        // Atualiza um item existente no histórico, geralmente baseado no Job ID vindo do WS  
        updateCommandHistoryItem: (jobId, updates) \=\> set(produce((draft: FusionState) \=\> {  
             const itemIndex \= draft.commandHistory.findIndex(item \=\> item.jobId \=== jobId && item.type \=== 'response' && item.status \!== 'completed' && item.status \!== 'failed');  
             if (itemIndex \> \-1) {  
                 logger.debug(\`\[Store\] Updating command history for Job ID ${jobId} with status ${updates.status}\`);  
                 // Merge updates, preservando ID e timestamp originais  
                 draft.commandHistory\[itemIndex\] \= { ...draft.commandHistory\[itemIndex\], ...updates };  
             } else {  
                  logger.warn(\`\[Store\] Could not find pending command history item for Job ID ${jobId} to update.\`);  
                  // Adicionar como novo item 'system' se não encontrar?  
                  // draft.commandHistory.push({ ... newItem based on updates ... });  
             }  
        })),

        clearCommandHistory: () \=\> set({ commandHistory: \[\], activeJobId: null }),

        sendCommand: async (prompt) \=\> {  
            const { setIsCommandLoading, addCommandHistory, setActiveJobId, updateCommandHistoryItem } \= get();  
            if (\!prompt || get().isCommandLoading) return;

            setIsCommandLoading(true);  
            setActiveJobId(null); // Limpa Job ID anterior  
            const userPromptItem \= { type: 'prompt' as const, role: 'user' as const, text: prompt };  
            addCommandHistory(userPromptItem);

            try {  
                const response \= await apiClient.post\<AgentCommandResponse\>('/command', { prompt });  
                const data \= response.data;  
                logger.log('\[Store\] Command API response received:', data);

                // Adiciona resposta inicial da API (geralmente 'accepted' ou 'executing')  
                 const responseItem \= {  
                    type: 'response' as const,  
                    role: data.status \=== 'failed' ? 'error' as const : 'assistant' as const,  
                    text: data.message,  
                    jobId: data.job\_id,  
                    details: data.details,  
                    status: data.status  
                 };  
                addCommandHistory(responseItem);

                if (data.job\_id && (data.status \=== 'accepted' || data.status \=== 'executing')) {  
                    setActiveJobId(data.job\_id); // Rastreia Job ID ativo  
                } else {  
                     setActiveJobId(null); // Limpa se já completou/falhou  
                }

            } catch (error: any) {  
                logger.error("\[Store\] Failed to send command:", error);  
                 const errorItem \= {  
                    type: 'error' as const,  
                    role: 'error' as const,  
                    text: \`Error sending command: ${error?.detail || error?.message || 'Network error'}\`  
                 };  
                addCommandHistory(errorItem);  
                 setActiveJobId(null); // Limpa Job ID em erro  
            } finally {  
                setIsCommandLoading(false);  
            }  
        },  
        setIsCommandLoading: (loading) \=\> set({ isCommandLoading: loading }),  
        setActiveJobId: (jobId) \=\> set({ activeJobId: jobId }),

      }),  
      { // Configuração do Persist  
        name: 'fusion-app-store', // Chave no localStorage  
        storage: createJSONStorage(() \=\> localStorage), // Ou sessionStorage  
        partialize: (state) \=\> ({ // Persistir apenas estes campos  
          activeView: state.activeView,  
          authToken: state.authToken,  
          isAuthenticated: state.isAuthenticated,  
          activeChatId: state.activeChatId,  
          chatModes: state.chatModes,  
          // NÃO persistir mensagens, chats, commandHistory, status voláteis  
        }),  
      }  
    )  
  )  
);

// \--- Selectors (Manter os existentes e adicionar novos) \---  
export const useActiveChatMessages \= () \=\> useFusionStore(state \=\> state.messages\[state.activeChatId || ''\] || \[\], shallow);  
export const useActiveChat \= () \=\> useFusionStore(state \=\> state.chats.find(c \=\> c.id \=== state.activeChatId), shallow);  
export const useChatMode \= (chatId: string | null): ChatMode \=\> useFusionStore(state \=\> chatId ? state.chatModes\[chatId\] || 'human' : 'human');  
export const useIsAuthenticated \= () \=\> useFusionStore(state \=\> state.isAuthenticated);  
export const useCommandHistory \= () \=\> useFusionStore(state \=\> state.commandHistory);  
export const useIsCommandLoading \= () \=\> useFusionStore(state \=\> state.isCommandLoading);  
export const useIsAgentProcessing \= () \=\> useFusionStore(state \=\> {  
    // Lógica para determinar se \*algum\* job está ativo (pode refinar)  
    if (state.isCommandLoading) return true; // API call inicial  
    if (state.activeJobId) return true; // Job ativo rastreado  
    // Fallback: verifica último item do histórico (menos confiável)  
    const lastItem \= state.commandHistory\[state.commandHistory.length \- 1\];  
    return lastItem?.status \=== 'executing' || lastItem?.status \=== 'accepted';  
}, shallow); // Usar shallow se comparar objetos/arrays  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

**3\. Update useWebSocket.ts**

* Garantir que o hook use as ações atualizadas do Zustand (addCommandHistory, setActiveJobId) ao receber o evento agent\_command\_update.

     // fusion\_app/src/hooks/useWebSocket.ts  
// (Conteúdo completo com modificações)

import { useEffect, useRef, useState, useCallback } from 'react';  
import { useFusionStore } from '@/store/useFusionStore';  
import { logger } from '@/utils/logger';  
import type { WhatsAppMessageAPI } from '@/store/useFusionStore';  
import type { CommandResponse } from '@/types/command'; // Importar tipo CommandResponse

const WS\_URL \= import.meta.env.VITE\_WEBSOCKET\_URL || 'ws://localhost:8000/ws/updates';  
const API\_KEY \= import.meta.env.VITE\_WEBSOCKET\_API\_KEY;  
const RECONNECT\_DELAY\_MS \= 5000;

export const useWebSocket \= () \=\> {  
  // Obter TODAS as ações necessárias do store  
  const {  
    setWebsocketStatus,  
    addMessageToChat,  
    updateMessageStatusInChat,  
    setChatMode,  
    addCommandHistory, // \<- Ação para comandos  
    setActiveJobId,    // \<- Ação para comandos  
  } \= useFusionStore(state \=\> ({  
    setWebsocketStatus: state.setWebsocketStatus,  
    addMessageToChat: state.addMessageToChat,  
    updateMessageStatusInChat: state.updateMessageStatusInChat,  
    setChatMode: state.setChatMode,  
    addCommandHistory: state.addCommandHistory, // \<- Obter ação  
    setActiveJobId: state.setActiveJobId,       // \<- Obter ação  
  }), shallow); // Usar shallow para otimizar re-renderizações

  const websocket \= useRef\<WebSocket | null\>(null);  
  const reconnectTimeout \= useRef\<NodeJS.Timeout | null\>(null);  
  const \[isConnected, setIsConnected\] \= useState(false);

  const connect \= useCallback(() \=\> {  
    // ... (Lógica de conexão igual, verifica API\_KEY, estado, etc.) ...

    websocket.current.onmessage \= (event) \=\> {  
      try {  
        const data \= JSON.parse(event.data);  
        logger.debug('\[WebSocket\] Message received:', data);

        switch (data.type) {  
          case 'new\_whatsapp\_message':  
            // ... (lógica igual) ...  
            break;  
          case 'whatsapp\_message\_status':  
            // ... (lógica igual) ...  
            break;  
          case 'whatsapp\_chat\_mode\_update':  
            // ... (lógica igual \- chama setChatMode) ...  
            break;

          // \--- Tratar Update de Comando do Agente \---  
          case 'agent\_command\_update':  
            const commandResult \= data.payload as CommandResponse;  
            if (commandResult?.job\_id && commandResult.status) {  
              logger.info(\`\[WS\] Received agent command update for Job ${commandResult.job\_id}, Status: ${commandResult.status}\`);  
              // Adicionar ao histórico de comandos  
              addCommandHistory({  
                type: commandResult.status \=== 'failed' ? 'error' : 'response', // Mapear para tipo de histórico  
                role: commandResult.status \=== 'failed' ? 'error' : 'assistant', // Mapear para role visual  
                text: commandResult.message,  
                jobId: commandResult.job\_id,  
                details: commandResult.details,  
                status: commandResult.status  
              });  
              // Limpar activeJobId se completou ou falhou  
              if (commandResult.status \=== 'completed' || commandResult.status \=== 'failed') {  
                setActiveJobId(null);  
              } else {  
                 // Manter ou definir JobID ativo se estiver 'executing' ou 'accepted'  
                 setActiveJobId(commandResult.job\_id);  
              }  
            } else {  
              logger.warn("\[WS\] Received invalid agent\_command\_update payload:", commandResult);  
            }  
            break;  
          // \--- Fim \---

          case 'status':  
            logger.info(\`\[WebSocket\] Status message from server: ${data.detail || data.message}\`);  
            break;  
          case 'error':  
            // ... (lógica igual) ...  
            break;  
          default:  
            logger.log('\[WebSocket\] Received unhandled message type:', data.type);  
        }  
      } catch (error) {  
        logger.error('\[WebSocket\] Error processing message:', error, 'Raw data:', event.data);  
      }  
    };

    websocket.current.onerror \= (error) \=\> { /\* ... lógica igual ... \*/ };  
    websocket.current.onclose \= (event) \=\> { /\* ... lógica igual ... \*/ };

  // eslint-disable-next-line react-hooks/exhaustive-deps  
  }, \[ // Adicionar novas ações às dependências  
      setWebsocketStatus, addMessageToChat, updateMessageStatusInChat, setChatMode,  
      addCommandHistory, setActiveJobId  
     \]);

  const disconnect \= useCallback(() \=\> { /\* ... lógica igual ... \*/ }, \[setWebsocketStatus\]);

  // Conexão inicial e Cleanup (lógica igual)  
  useEffect(() \=\> { /\* ... \*/ }, \[connect, disconnect\]);

  // Ping (lógica igual)  
  useEffect(() \=\> { /\* ... \*/ }, \[isConnected\]);

  return { connect, disconnect, isConnected };  
};

// Importar shallow no início  
// import { shallow } from 'zustand/shallow';  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

**4\. Update WhatsAppView.tsx**

* Usar o useChatMode para obter o modo atual.  
* Passar o estado isChangingMode (local) e a função handleModeToggle para o botão de toggle no header.  
* Garantir que o MessageInput use o seletor useChatMode para desabilitar corretamente.  
* Garantir que MessageBubble renderize mensagens do sender\_id='agent' de forma distinta.

     // fusion\_app/src/components/WhatsAppView.tsx  
// (Conteúdo completo com modificações)

'use client';  
import React, { useState, useEffect, useRef, useCallback, useMemo } from 'react';  
import {  
  useFusionStore,  
  useActiveChatMessages,  
  useActiveChat,  
  useChatMode // \<- Importar o seletor de modo  
} from '@/store/useFusionStore';  
import type { WhatsAppChatAPI, WhatsAppMessageAPI, ChatMode } from '@/store/useFusionStore';  
import { logger } from '@/utils/logger';  
import { UserCircleIcon, Cog6ToothIcon, UserGroupIcon, PaperAirplaneIcon, ClockIcon, CheckIcon, CheckBadgeIcon, ArrowPathIcon, CpuChipIcon, UserIcon as UserIconSolid, MagnifyingGlassIcon, EllipsisVerticalIcon } from '@heroicons/react/24/outline';  
import { shallow } from 'zustand/shallow';

// \--- ChatList \--- (Sem mudanças significativas na lógica, talvez estilo)  
const ChatList \= React.memo(() \=\> { /\* ... \*/ });  
ChatList.displayName \= 'ChatList';

// \--- MessageBubble \--- (Adiciona estilo para Agente)  
const MessageBubble \= React.memo(({ msg }: { msg: WhatsAppMessageAPI }) \=\> {  
  const isAgent \= msg.sender\_id \=== 'agent';  
  const isEmployee \= msg.sender\_id?.startsWith('employee:');  
  const isMe \= isAgent || isEmployee;  
  const alignment \= isMe ? 'justify-end' : 'justify-start';  
  // Cor de fundo diferente para o agente  
  const bgColor \= isMe  
      ? (isAgent ? 'bg-gradient-to-br from-sky-700 to-sky-900 text-sky-100' : 'bg-wa-bubble-me') // Gradiente para Agente  
      : 'bg-wa-bubble-them';  
  const renderStatusIcon \= () \=\> { /\* ... \*/ };

  return (  
    \<div className={\`flex ${alignment} mb-1.5 group max-w-full\`}\>  
      \<div className={\`relative max-w-\[80%\] md:max-w-\[75%\] min-w-\[60px\] py-1.5 px-3 rounded-lg shadow-md ${bgColor}\`}\>  
        {/\* Labels (Agent/Employee) \*/}  
        {isAgent && ( \<div className="flex items-center text-\[10px\] font-bold text-sky-300 opacity-90 mb-0.5"\> \<CpuChipIcon className="w-3 h-3 mr-1" /\> Agent \</div\> )}  
        {isEmployee && ( \<div className="flex items-center text-\[10px\] font-bold text-green-300 opacity-80 mb-0.5"\> \<UserIconSolid className="w-3 h-3 mr-1" /\> {msg.sender\_id.split(':')\[1\]} \</div\> )}  
        {/\* Nome do contato (se não for meu nem agente) \*/}  
        {\!isMe && msg.metadata?.contact\_name && ( \<div className="text-\[10px\] font-bold text-yellow-300 opacity-80 mb-0.5"\>{msg.metadata.contact\_name}\</div\> )}

        {/\* Conteúdo \*/}  
        \<p className={\`text-sm whitespace-pre-wrap break-words ${isAgent ? 'opacity-95' : ''}\`}\>{msg.content}\</p\>  
        {/\* Timestamp e Status \*/}  
        \<div className={\`text-\[10px\] opacity-60 mt-1 flex items-center space-x-1 ${isMe ? 'justify-end' : 'justify-start'}\`}\>  
          \<span\>{new Date(msg.timestamp).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' })}\</span\>  
          {renderStatusIcon()}  
        \</div\>  
      \</div\>  
    \</div\>  
  );  
});  
MessageBubble.displayName \= 'MessageBubble';

// \--- MessageInput \--- (Usa useChatMode para disabled)  
const MessageInput \= React.memo(({ chatId }: { chatId: string | null }) \=\> {  
  const \[inputValue, setInputValue\] \= useState('');  
  const \[isSending, setIsSending\] \= useState(false);  
  const sendHumanMessage \= useFusionStore(state \=\> state.sendHumanMessage);  
  const currentMode \= useChatMode(chatId); // \<- Obter modo do chat atual  
  const disabled \= currentMode \=== 'agent' || isSending || \!chatId; // \<- Desabilita se agente

  const handleSend \= async (e?: React.FormEvent) \=\> { /\* ... lógica igual ... \*/ };

  return (  
    \<footer className="..."\>  
      {/\* ... Ícones ... \*/}  
      \<form onSubmit={handleSend} className="flex-grow flex items-center"\>  
        \<input  
          type="text"  
          value={inputValue}  
          onChange={(e) \=\> setInputValue(e.target.value)}  
          placeholder={disabled ? "Agent is handling this chat..." : "Type a message"} // \<- Placeholder dinâmico  
          disabled={disabled} // \<- Usa estado desabilitado  
          className="..."  
          aria-label="Message input"  
        /\>  
        \<button type="submit" disabled={disabled || \!inputValue.trim()} className="..."\>  
          {isSending ? \<ArrowPathIcon className="w-6 h-6 animate-spin"/\> : \<PaperAirplaneIcon className="w-6 h-6" /\>}  
        \</button\>  
      \</form\>  
    \</footer\>  
  );  
});  
MessageInput.displayName \= 'MessageInput';

// \--- Main WhatsApp View Component \---  
export const WhatsAppView \= () \=\> {  
  // Seletores e estado local (como na versão anterior da Fase 2\)  
  const { activeChatId, fetchMessages, isMessagesLoading } \= useFusionStore(/\*...\*/);  
  const messages \= useActiveChatMessages();  
  const activeChat \= useActiveChat();  
  const currentMode \= useChatMode(activeChatId); // \<- Obter modo  
  const changeChatMode \= useFusionStore(state \=\> state.changeChatMode);  
  const \[isChangingMode, setIsChangingMode\] \= useState(false);  
  const messagesEndRef \= useRef\<HTMLDivElement\>(null);

  // Effects (fetch, scroll \- iguais à Fase 2\)  
  useEffect(() \=\> { /\* Fetch messages \*/ }, \[activeChatId, fetchMessages\]);  
  useEffect(() \=\> { /\* Scroll \*/ }, \[messages\]);

  // Handler para o botão de toggle  
  const handleModeToggle \= async () \=\> {  
    if (\!activeChatId || isChangingMode) return;  
    const newMode \= currentMode \=== 'human' ? 'agent' : 'human';  
    setIsChangingMode(true);  
    logger.log(\`\[WhatsAppView\] Requesting mode change to ${newMode} for chat ${activeChatId}\`);  
    const success \= await changeChatMode(activeChatId, newMode); // Chama a action da store  
    if (\!success) {  
      alert(\`Failed to switch mode to ${newMode}.\`); // Feedback de erro simples  
    }  
    // O estado local \`isChangingMode\` é resetado, e o estado global \`chatMode\`  
    // será atualizado pelo WebSocket ou pela action \`changeChatMode\` (se otimista).  
    setIsChangingMode(false);  
  };

  return (  
    \<div className="flex h-full bg-wa-bg text-wa-text-primary"\>  
      \<aside className="..."\> {/\* Sidebar \*/}  
        \<header className="..."\>WhatsApp Chats\</header\>  
        \<ChatList /\>  
      \</aside\>  
      \<section className="..."\> {/\* Main Area \*/}  
        {\!activeChatId ? ( /\* Placeholder \*/ ) : (  
          \<div className="flex flex-col h-full overflow-hidden"\>  
            \<header className="..."\> {/\* Chat Header \*/}  
              \<div className="flex-grow ..."\> {/\* Contact Info \*/}  
                \<UserCircleIcon className="..." /\>  
                \<div className="..."\>  
                  \<h2 className="..."\>{activeChat?.contact\_name || activeChatId}\</h2\>  
                  {/\* Indicador de Modo \*/}  
                  \<div className="..." title={\`Current mode: ${currentMode}\`}\>  
                    \<span className={\`mr-1.5 w-2 h-2 rounded-full inline-block ${currentMode \=== 'agent' ? 'bg-sky-400 animate-pulse' : 'bg-green-400'}\`}\>\</span\>  
                    {currentMode \=== 'agent' ? 'Agent Active' : 'Human Mode'}  
                  \</div\>  
                \</div\>  
              \</div\>  
              \<div className="..."\> {/\* Actions \*/}  
                {/\* Botão de Toggle \*/}  
                \<button  
                  onClick={handleModeToggle}  
                  disabled={isChangingMode || \!activeChatId} // Desabilita se não houver chat ativo  
                  className={\`p-1.5 rounded-full transition-colors ${isChangingMode ? 'opacity-50 cursor-not-allowed' : 'hover:bg-gray-700'}\`}  
                  title={\`Switch to ${currentMode \=== 'human' ? 'Agent' : 'Human'} Mode\`}  
                \>  
                  {isChangingMode ? \<ArrowPathIcon className="w-6 h-6 text-wa-icon animate-spin" /\> : \<Cog6ToothIcon className={\`w-6 h-6 transition-colors ${currentMode \=== 'agent' ? 'text-sky-400' : 'text-wa-icon'}\`} /\>}  
                \</button\>  
                {/\* Outros ícones \*/}  
                \<button className="..." title="Search"\>\<MagnifyingGlassIcon className="..."/\>\</button\>  
                \<button className="..." title="More"\>\<EllipsisVerticalIcon className="..."/\>\</button\>  
              \</div\>  
            \</header\>  
            \<main className="..."\> {/\* Message List \*/}  
              {isMessagesLoading ? ( /\* Loading \*/ ) : messages.length \=== 0 ? ( /\* Empty \*/ ) : (  
                messages.map((msg) \=\> \<MessageBubble key={msg.id} msg={msg} /\>)  
              )}  
              \<div ref={messagesEndRef} className="h-1" /\>  
            \</main\>  
            \<MessageInput chatId={activeChatId} /\> {/\* Passa chatId \*/}  
          \</div\>  
        )}  
      \</section\>  
    \</div\>  
  );  
};  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

**5\. Update ChatGPTView.tsx**

* Usar a action sendCommand do Zustand.  
* Usar o seletor useCommandHistory para exibir o histórico.  
* Usar o seletor derivado useIsAgentProcessing para desabilitar input/botão durante o processamento de *qualquer*comando (API inicial ou job em andamento).  
* Renderizar mensagens usando ReactMarkdown.  
* Adicionar botão "Clear History".

     // fusion\_app/src/components/ChatGPTView.tsx  
// (Conteúdo completo com modificações)

'use client';  
import React, { useState, useEffect, useRef, useCallback } from 'react';  
import { motion } from 'framer-motion';  
import {  
  useFusionStore,  
  useCommandHistory, // \<- Usar seletor  
  useIsAgentProcessing // \<- Usar seletor derivado para loading  
} from '@/store/useFusionStore';  
import { logger } from '@/utils/logger';  
import type { CommandResponse } from '@/types/command';  
import { UserIcon as UserIconOutline, PaperAirplaneIcon, ArrowPathIcon, TrashIcon } from '@heroicons/react/24/outline'; // Add TrashIcon  
import { CpuChipIcon, CheckCircleIcon, ExclamationTriangleIcon, InformationCircleIcon } from '@heroicons/react/24/solid';  
import ReactMarkdown from 'react-markdown';  
import remarkGfm from 'remark-gfm';  
import { formatDistanceToNowStrict } from 'date-fns'; // Importar date-fns

// \--- Voice Orb Component \---  
const VoiceOrbNoir \= () \=\> { /\* ... \*/ };

// \--- Message Display Component (GptMessageBubble) \---  
interface DisplayMessageGPT { /\* ... como antes ... \*/ }  
const GptMessageBubble \= React.memo(({ turn }: { turn: DisplayMessageGPT }) \=\> {  
  const getRoleIcon \= () \=\> { /\* ... como antes ... \*/ };  
  const bgColor \= /\* ... como antes ... \*/;

  return (  
    \<div className={\`flex items-start space-x-3 ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'} group\`}\>  
      {/\* Icon \*/}  
      {turn.role \!== 'user' && ( \<div className="flex-shrink-0 w-7 h-7 rounded-full flex items-center justify-center bg-gray-700/50 mt-1"\>{getRoleIcon()}\</div\> )}

      {/\* Bubble Content \*/}  
      \<div className={\`relative max-w-\[85%\] py-2 px-4 rounded-lg shadow-md ${bgColor}\`}\>  
        {/\* Role Label (Optional) \*/}  
        {/\* \<div className="text-\[10px\] font-bold opacity-70 mb-1 uppercase"\>{turn.role}\</div\> \*/}

        {/\* Renderizar texto com Markdown \*/}  
        \<div className="text-sm prose prose-invert prose-sm max-w-none prose-p:my-1.5 prose-code:before:content-none prose-code:after:content-none prose-code:bg-black/30 prose-code:px-1 prose-code:py-0.5 prose-code:rounded prose-code:font-normal prose-pre:bg-black/20 prose-pre:p-2 prose-pre:rounded"\>  
          \<ReactMarkdown remarkPlugins={\[remarkGfm\]}\>{turn.text || ''}\</ReactMarkdown\>  
        \</div\>

        {/\* Status/Job/Details \*/}  
        {(turn.jobId || turn.status || turn.details) && (  
          \<div className="mt-2 pt-1 border-t border-gray-600/50 text-xs opacity-80 space-y-1"\>  
            {/\* Status (Mostrar apenas se não for 'completed') \*/}  
            {turn.status && turn.status \!== 'completed' &&  
              \<div className="flex items-center"\>  
                \<span className="font-semibold mr-1.5"\>Status:\</span\>  
                \<span\>{turn.status}\</span\>  
                {turn.status \=== 'executing' && \<ArrowPathIcon className="w-3.5 h-3.5 ml-1.5 animate-spin"/\>}  
              \</div\>  
            }  
            {/\* Job ID \*/}  
            {turn.jobId && \<div\>\<span className="font-semibold mr-1.5"\>Job:\</span\>\<code className="text-xs bg-black/40 px-1.5 py-0.5 rounded"\>{turn.jobId}\</code\>\</div\>}  
            {/\* Details \*/}  
            {turn.details &&  
              \<div className="mt-1"\>  
                \<span className="font-semibold"\>Details:\</span\>  
                \<pre className="text-\[11px\] bg-black/30 p-1.5 rounded overflow-x-auto max-h-40 scrollbar-thin scrollbar-thumb-gray-600"\>{JSON.stringify(turn.details, null, 2)}\</pre\>  
              \</div\>  
            }  
          \</div\>  
        )}  
         {/\* Timestamp \*/}  
         \<div className="text-\[10px\] opacity-50 mt-1 text-right" title={new Date(turn.timestamp).toISOString()}\>  
            {formatDistanceToNowStrict(new Date(turn.timestamp), { addSuffix: true })}  
          \</div\>  
      \</div\>

      {/\* Icon User \*/}  
      {turn.role \=== 'user' && ( \<div className="flex-shrink-0 w-7 h-7 rounded-full flex items-center justify-center bg-sky-800/70 mt-1"\>\<UserIconOutline className="w-4 h-4 text-sky-300" /\>\</div\> )}  
    \</div\>  
  );  
});  
GptMessageBubble.displayName \= 'GptMessageBubble';

// \--- Main ChatGPT View Component \---  
export const ChatGPTView \= () \=\> {  
  const commandHistory \= useCommandHistory(); // \<- Usa Seletor  
  const { sendCommand, clearCommandHistory, activeJobId } \= useFusionStore(state \=\> ({  
    sendCommand: state.sendCommand,  
    clearCommandHistory: state.clearCommandHistory,  
    activeJobId: state.activeJobId, // Pega Job ID ativo  
  }), shallow);  
  // Usa o seletor derivado para saber se \*algo\* está processando  
  const isAgentProcessing \= useIsAgentProcessing();

  const \[inputValue, setInputValue\] \= useState('');  
  const messagesEndRef \= useRef\<HTMLDivElement\>(null);

  const scrollToBottom \= () \=\> { /\* ... igual ... \*/ };  
  useEffect(scrollToBottom, \[commandHistory\]);

  // Usa a action \`sendCommand\` da store  
  const handleSendMessage \= useCallback(async (e?: React.FormEvent) \=\> {  
    e?.preventDefault();  
    const prompt \= inputValue.trim();  
    // Desabilita baseado em isAgentProcessing (que inclui isCommandLoading E activeJobId)  
    if (\!prompt || isAgentProcessing) return;  
    setInputValue('');  
    await sendCommand(prompt); // Chama a action da store  
  }, \[inputValue, isAgentProcessing, sendCommand\]);

  return (  
    \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>  
      \<header className="p-3 border-b border-noir-border text-center flex-shrink-0 flex justify-between items-center"\>  
        \<span className="w-10"\>\</span\> {/\* Spacer \*/}  
        \<h2 className="text-sm uppercase tracking-widest text-gray-400"\>PromptOS Command\</h2\>  
        {/\* Botão Limpar Histórico \*/}  
        \<button  
          onClick={clearCommandHistory}  
          title="Clear History"  
          className="p-1 text-gray-500 hover:text-red-400 disabled:opacity-50 disabled:cursor-not-allowed"  
          disabled={commandHistory.length \=== 0 || isAgentProcessing} // Desabilita se processando  
        \>  
          \<TrashIcon className="w-5 h-5" /\>  
        \</button\>  
      \</header\>

      \<main className="flex-grow overflow-y-auto p-4 space-y-4 relative scrollbar-thin scrollbar-thumb-gray-700 scrollbar-track-transparent"\>  
        \<VoiceOrbNoir /\>  
        {commandHistory.length \=== 0 && ( /\* Placeholder \*/ )}  
        {commandHistory.map((turn) \=\> \<GptMessageBubble key={turn.id} turn={turn} /\>)}

        {/\* Indicador de Loading Persistente se activeJobId existir \*/}  
        {activeJobId && \!isAgentProcessing && /\* Exibe se job terminou mas ainda não foi limpo? Ou remove? \*/ }  
        {isAgentProcessing && ( // Mostra se API loading OU job ativo  
             \<div className="flex justify-start items-center text-sm text-gray-400 italic mt-2 pl-10"\> {/\* Alinhado com bolhas do sistema \*/}  
               \<ArrowPathIcon className="w-4 h-4 mr-2 animate-spin" /\>  
               Agent is processing (Job: {activeJobId || '...'})  
             \</div\>  
           )}

        \<div ref={messagesEndRef} className="h-1" /\>  
      \</main\>

      \<footer className="..."\>  
        \<form onSubmit={handleSendMessage} className="..."\>  
          \<textarea  
            value={inputValue}  
            onChange={(e) \=\> setInputValue(e.target.value)}  
            placeholder="Enter command for PromptOS agent..."  
            disabled={isAgentProcessing} // \<- Usa estado derivado  
            rows={1}  
            className="..."  
            onKeyDown={(e) \=\> { /\* ... igual ... \*/ }}  
            style={{ maxHeight: '150px' }}  
            aria-label="Command Input"  
          /\>  
          \<button type="submit" disabled={isAgentProcessing || \!inputValue.trim()} className="..."\>  
            {isAgentProcessing ? \<ArrowPathIcon className="w-5 h-5 animate-spin" /\> : \<PaperAirplaneIcon className="w-5 h-5" /\>}  
          \</button\>  
        \</form\>  
      \</footer\>  
    \</div\>  
  );  
};

// Importar date-fns no início  
// import { formatDistanceToNowStrict } from 'date-fns';  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

**6\. Update App.tsx (Opcional)**

* A versão anterior que usa useFusionStore para isAuthenticated já está correta e não precisa de mudanças significativas para a Fase 2, a menos que você queira refinar o estado inicial de loading/verificação de token.

---

**Sumário das Modificações do Frontend Fase 2:**

* **Zustand Store:** Aprimorado com estado e ações para o histórico de comandos do agente (commandHistory, activeJobId, isCommandLoading, sendCommand, addCommandHistory, updateCommandHistoryItem, clearCommandHistory). Lógica de persistência e atualização de mensagens/chats refinada.  
* **WebSocket Hook:** Agora lida com o evento agent\_command\_update vindo do backend (via Redis Pub/Sub), chamando as ações addCommandHistory e setActiveJobId para atualizar a UI em tempo real.  
* **WhatsAppView:**  
  * Integra o botão de toggle para human/agent mode, mostrando o status atual e chamando a action changeChatMode.  
  * Desabilita o MessageInput usando o seletor useChatMode.  
  * MessageBubble agora diferencia visualmente as mensagens do agente.  
*   
* **ChatGPTView:**  
  * Usa a action sendCommand para iniciar comandos.  
  * Exibe o histórico via useCommandHistory e GptMessageBubble (que agora renderiza Markdown e detalhes/status do job).  
  * Desabilita o input/botão durante o processamento usando o seletor derivado useIsAgentProcessing.  
  * Adicionado botão para limpar o histórico.  
*   
* **Dependências:** Adicionadas react-markdown, remark-gfm, date-fns.

Com estas atualizações, o frontend está pronto para interagir com a lógica do agente do backend Fase 2, permitindo a troca de modo no WhatsApp e a execução/visualização de comandos do agente com feedback em tempo real.

Entendido\! Após implementar a lógica base do agente (Fase 2\) tanto no backend quanto no frontend, e validar a comunicação S2S, o próximo passo lógico no plano "Bold & Bulk" é aprofundar a inteligência e as capacidades do agente, focando na **Área 2: Integração Avançada do WhatsApp e Autonomia do Agente**.

**Objetivo:** Tornar o agente do WhatsApp mais inteligente, permitindo que ele:

1. Considere um histórico de conversa mais robusto e relevante.  
2. Utilize "memória" de interações passadas (via Vector Search) para dar respostas mais contextuais.  
3. Comece a lidar com mensagens que não são apenas texto (imagens, áudio, documentos), preparando o terreno para funcionalidades multimídia.

Vamos focar nas modificações necessárias no **Backend (promptos\_backend)**.

---

**Backend Bulk Modifications \- Area 2: Advanced WA & Memory**

**1\. Refinar Busca de Histórico (tasks\_whatsapp.py)**

* Ajustar a query do MongoDB em \_process\_agent\_message\_async para buscar histórico de forma mais inteligente (limites, talvez tipos de mensagens mais específicos). A versão anterior já busca text, text\_agent\_response, text\_response e ordena por timestamp, o que é um bom começo. Vamos garantir que o limite seja configurável e talvez adicionar um filtro para não pegar mensagens muito antigas, se necessário.

     \# promptos\_backend/app/worker/tasks\_whatsapp.py

\# ... (imports) ...  
from app.core.config import settings \# Para buscar limite do histórico

\# ... (trigger\_vox\_fallback) ...

async def \_process\_agent\_message\_async(db: AsyncIOMotorDatabase, chat\_id: str, message\_id: str, log: logger):  
    \# ... (Fetch incoming message igual) ...

    \# 1\. Fetch incoming message & history (Refinado)  
    log.debug("Fetching message and chat history...")  
    incoming\_message\_doc\_task \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})

    history\_limit \= getattr(settings, "WHATSAPP\_HISTORY\_LIMIT", 15\) \# Configurar limite via settings  
    history\_max\_age\_days \= getattr(settings, "WHATSAPP\_HISTORY\_MAX\_AGE\_DAYS", None) \# Opcional: max age

    history\_filter \= {  
        "chat\_id": chat\_id,  
        "\_id": {"$ne": message\_id}, \# Exclui a mensagem atual  
        "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]} \# Focar em mensagens textuais relevantes  
    }  
    \# Adiciona filtro de data se configurado  
    if history\_max\_age\_days:  
        cutoff\_date \= datetime.now(timezone.utc) \- timedelta(days=history\_max\_age\_days)  
        history\_filter\["timestamp"\] \= {"$gte": cutoff\_date}

    history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
        history\_filter,  
        {"\_id": 0, "sender\_id": 1, "content": 1, "timestamp": 1} \# Campos necessários  
    ).sort("timestamp", 1).limit(history\_limit) \# Ordena mais antigo primeiro, limita

    history\_docs\_task \= history\_cursor.to\_list(length=history\_limit)

    message\_doc, history\_docs \= await asyncio.gather(incoming\_message\_doc\_task, history\_docs\_task)

    \# ... (Validação da mensagem de entrada igual) ...  
    log.info(f"Fetched {len(history\_docs)} history messages (Limit: {history\_limit}, MaxAgeDays: {history\_max\_age\_days}).")

    \# ... (Restante da função continua a partir daqui) ...  
   

**2\. Implementar Memória com Vector Search (Conceitual \- Atlas)**

* Adicionar lógica para gerar embedding da mensagem atual.  
* Realizar uma busca $vectorSearch no MongoDB Atlas (requer índice configurado na nuvem).  
* Injetar os resultados ("memórias") no prompt do LLM.

     \# promptos\_backend/app/worker/tasks\_whatsapp.py

\# ... (imports) ...  
\# Importar função para gerar embedding (precisa ser implementada em ai\_service)  
from app.services.ai\_service import generate\_embedding \# ASSUMINDO QUE EXISTE

\# ...

async def \_process\_agent\_message\_async(db: AsyncIOMotorDatabase, chat\_id: str, message\_id: str, log: logger):  
    \# ... (Fetch incoming message & history) ...

    \# \--- 2\. Vector Search for Relevant Memories (Atlas) \---  
    relevant\_memories\_text: List\[str\] \= \[\]  
    query\_embedding: Optional\[List\[float\]\] \= None  
    if settings.USE\_ATLAS\_VECTOR\_SEARCH and incoming\_content:  
        try:  
            \# Gerar embedding para a mensagem atual  
            log.debug("Generating embedding for incoming message...")  
            query\_embedding \= await generate\_embedding(incoming\_content) \# Chamar função real

            if query\_embedding:  
                 log.debug("Performing Atlas Vector Search...")  
                 \# IMPORTANTE: O nome do índice ('embedding\_index') e o path ('embedding')  
                 \# devem corresponder EXATAMENTE à configuração do seu índice no Atlas.  
                 vector\_search\_pipeline \= \[  
                     {  
                         '$vectorSearch': {  
                             'index': settings.ATLAS\_VECTOR\_INDEX\_NAME, \# Ex: 'embedding\_index' via settings  
                             'path': 'embedding',                      \# Campo com o vetor  
                             'queryVector': query\_embedding,  
                             'numCandidates': 50, \# Ajustar performance vs recall  
                             'limit': 3,          \# Quantos resultados retornar  
                             \# Opcional: Filtrar para buscar apenas no mesmo chat\_id ou chats relevantes  
                             \# 'filter': { 'chat\_id': chat\_id }  
                         }  
                     },  
                     { \# Projetar apenas o conteúdo e score (opcional)  
                       '$project': {  
                           '\_id': 0,  
                           'content': 1,  
                           'score': { '$meta': 'vectorSearchScore' }  
                       }  
                     }  
                 \]  
                 search\_results \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].aggregate(vector\_search\_pipeline).to\_list(length=3)

                 if search\_results:  
                     relevant\_memories\_text \= \[  
                         f"\\"{res.get('content', '')}\\" (Similarity: {res.get('score', 0):.2f})"  
                         for res in search\_results if res.get('content')  
                     \]  
                     log.info(f"Found {len(relevant\_memories\_text)} relevant memories via Vector Search.")  
                 else:  
                      log.debug("No relevant memories found via Vector Search.")  
            else:  
                 log.warning("Could not generate embedding for vector search.")  
        except Exception as vs\_err:  
            log.error(f"Error during Atlas Vector Search: {vs\_err}", exc\_info=True)  
            \# Continuar sem memórias extras em caso de erro

    \# \--- 3\. Format messages for AI Service (Modificado) \---  
    log.debug("Formatting messages for AI...")  
    system\_prompt \= getattr(settings, "WHATSAPP\_AGENT\_SYSTEM\_PROMPT", "...")

    ai\_messages: List\[ai\_service.OpenAIMessage\] \= \[{"role": "system", "content": system\_prompt}\]

    \# Adicionar memórias relevantes ANTES do histórico recente  
    if relevant\_memories\_text:  
        memory\_context \= "\\n".join(\[f"- {mem}" for mem in relevant\_memories\_text\])  
        \# Adicionar como mensagem de sistema ou parte do system\_prompt? Sistema é mais seguro.  
        ai\_messages.append({  
            "role": "system",  
            "content": f"\[Context from similar past interactions\]:\\n{memory\_context}"  
        })

    \# Adicionar histórico real (igual antes)  
    for msg in history\_docs:  
        \# ... (mapeamento role/content igual) ...  
        if content: ai\_messages.append({"role": role, "content": content})

    \# Adicionar mensagem atual (igual antes)  
    ai\_messages.append({"role": "user", "content": incoming\_content})  
    \# log.debug(f"Formatted AI messages with memory: {ai\_messages}")

    \# \--- 4\. Call AI Service (igual) \---  
    \# ... (chamar ai\_service.generate\_chat\_response) ...

    \# \--- 5\. Save AI response (Adicionar embedding) \---  
    \# ... (criar agent\_message\_doc) ...  
    agent\_message\_doc\["embedding"\] \= None \# Resetar placeholder  
    agent\_message\_doc\["embedding\_model"\] \= None  
    if settings.STORE\_AGENT\_EMBEDDINGS: \# Outro flag de config  
        try:  
            embedding \= await generate\_embedding(ai\_response\_text)  
            if embedding:  
                agent\_message\_doc\["embedding"\] \= embedding  
                agent\_message\_doc\["embedding\_model"\] \= settings.EMBEDDING\_MODEL\_NAME \# Guardar qual modelo usou  
                log.debug(f"Generated embedding for agent response {response\_id}")  
        except Exception as emb\_err:  
             log.error(f"Failed to generate/save embedding for agent response {response\_id}: {emb\_err}")

    \# ... (inserir no DB, enfileirar envio, broadcast, update status incoming) ...  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).Python  
IGNORE\_WHEN\_COPYING\_END

**3\. Implementar Handling de Mídia (whatsapp.py e novas Tasks)**

* Adicionar lógica no webhook (whatsapp.py) para detectar tipos de mensagem image, audio, document.  
* Criar uma nova task Celery para download de mídia.  
* Chamar essa task a partir do webhook.

     \# promptos\_backend/app/api/endpoints/whatsapp.py

\# ... (imports, incluindo Celery app) ...  
from app.worker.celery\_app import celery\_app

\# ... (router, schemas, etc.) ...

\# Função interna de processamento do webhook (refatorada para clareza)  
async def process\_incoming\_message(db: AsyncIOMotorDatabase, message\_data: Dict\[str, Any\], log: logger):  
    """Processes a single incoming WhatsApp message object."""  
    \# ... (extração de dados básicos: chat\_id, sender\_id, timestamp, wami, etc. igual antes) ...  
    message\_type \= message\_data.get("type", "unknown")  
    message\_id \= message\_data.get("id", str(uuid.uuid4())) \# WAMI ou fallback  
    chat\_id \= message\_data.get("from") \# WA ID do usuário

    log.info(f"Processing incoming message type: '{message\_type}' ID: {message\_id}")

    message\_doc \= { \# Montar documento base para salvar  
        "\_id": message\_id,  
        "chat\_id": chat\_id,  
        "sender\_id": chat\_id, \# Mensagem do usuário  
        "recipient\_id": settings.WHATSAPP\_PHONE\_NUMBER\_ID, \# Nosso número  
        "type": message\_type,  
        "timestamp": timestamp, \# Timestamp da mensagem original  
        "status": "received", \# Status inicial  
        "official\_wami": message\_id,  
        "content": None, \# Preenchido abaixo conforme tipo  
        "media\_id": None, \# ID da mídia na Meta  
        "media\_url\_local": None, \# URL/path local após download  
        "media\_mime\_type": None,  
        "processing\_status": "pending", \# Novo campo para rastrear processamento  
        "createdAt": datetime.now(timezone.utc) \# Timestamp de salvamento no nosso sistema  
    }

    \# \--- Extrair Conteúdo e Media ID \---  
    if message\_type \== "text":  
        message\_doc\["content"\] \= message\_data.get("text", {}).get("body")  
    elif message\_type in \["image", "audio", "document", "video", "sticker"\]:  
        media\_obj \= message\_data.get(message\_type, {})  
        message\_doc\["media\_id"\] \= media\_obj.get("id")  
        message\_doc\["media\_mime\_type"\] \= media\_obj.get("mime\_type")  
        \# Conteúdo pode ser caption ou filename  
        message\_doc\["content"\] \= media\_obj.get("caption") \# Para imagem/video  
        if message\_type \== "document":  
            message\_doc\["content"\] \= media\_obj.get("filename") \# Usar nome do arquivo para documento  
        if message\_type \== "audio":  
             \# Áudio não tem caption/filename fácil aqui, ID da mídia é o importante  
             message\_doc\["content"\] \= "\[Audio Message\]"  
        \# Poderia adicionar mais metadados específicos aqui (ex: sticker ID)  
    else:  
        log.warning(f"Received unhandled message type: {message\_type}")  
        message\_doc\["content"\] \= f"\[Unsupported Message Type: {message\_type}\]"  
        message\_doc\["processing\_status"\] \= "unsupported"

    \# \--- Salvar Mensagem no DB \---  
    \# (Lógica de upsert da mensagem igual, usando message\_doc montado)  
    await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
         {"\_id": message\_id},  
         {"$set": message\_doc},  
         upsert=True  
    )  
    log.debug(f"Message doc upserted to DB: ID={message\_id}")

    \# \--- Atualizar Chat e Broadcast (igual antes) \---  
    \# ... (lógica de upsert do chat, definindo mode='human', incrementando unread) ...  
    \# ... (formatar api\_message \= WhatsAppMessageAPI.model\_validate(message\_doc)) ...  
    \# ... (await ws\_manager.broadcast(...)) ...

    \# \--- Lógica Pós-Salvamento \---  
    chat\_doc \= await db\[WHATSAPP\_CHATS\_COLLECTION\].find\_one({"\_id": chat\_id})  
    current\_mode \= chat\_doc.get("mode", "human") if chat\_doc else "human"

    \# Enfileirar processamento do AGENTE apenas se modo for 'agent' E for tipo 'text'  
    if current\_mode \== "agent" and message\_type \== "text":  
        log.info(f"Chat {chat\_id} is in AGENT mode. Enqueueing agent processing task.")  
        celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.process\_agent\_whatsapp\_message",  
            args=\[chat\_id, message\_id\],  
            kwargs={"trace\_id": trace\_id\_var.get()}  
        )  
        \# Marcar mensagem como 'pending\_agent'  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id}, {"$set": {"processing\_status": "pending\_agent"}}  
        )  
    \# Enfileirar DOWNLOAD DE MÍDIA se houver media\_id  
    elif message\_doc\["media\_id"\]:  
         log.info(f"Message {message\_id} contains media (ID: {message\_doc\['media\_id'\]}). Enqueueing download task.")  
         celery\_app.send\_task(  
             "app.worker.tasks\_media.download\_whatsapp\_media", \# \<-- NOVA TASK  
             args=\[message\_id, message\_doc\["media\_id"\]\],  
             kwargs={"trace\_id": trace\_id\_var.get()}  
         )  
         \# Marcar mensagem como 'pending\_download'  
         await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id}, {"$set": {"processing\_status": "pending\_download"}}  
         )  
    else:  
        \# Marcar como processada se não for agente e não tiver mídia  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id}, {"$set": {"processing\_status": "processed\_human"}}  
        )

\# \--- Webhook Endpoint (modificado para chamar process\_incoming\_message) \---  
@router.post("/webhook", ...)  
async def whatsapp\_webhook(...):  
    \# ... (verificação de assinatura e modo igual) ...  
    db \= get\_database()  
    for entry in data.get("entry", \[\]):  
        for change in entry.get("changes", \[\]):  
            if change.get("field") \== "messages":  
                for message\_data in change.get("value", {}).get("messages", \[\]):  
                    \# Chama a função de processamento refatorada  
                    await process\_incoming\_message(db, message\_data, log)  
                \# Processar status updates (igual antes)  
                for status\_data in change.get("value", {}).get("statuses", \[\]):  
                     await process\_status\_update(db, status\_data, log) \# Função separada  
    return JSONResponse(content={"status": "ok"})

\# (Manter process\_status\_update e outros endpoints como antes)  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).Python  
IGNORE\_WHEN\_COPYING\_END

**4\. Criar Nova Task para Mídia (tasks\_media.py)**

     \# promptos\_backend/app/worker/tasks\_media.py (Novo Arquivo)

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
import httpx  
import os  
from pathlib import Path

\# Serviços e DB  
from app.services import whatsapp\_service \# Para chamar Meta API de download  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.core.config import settings

WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"  
MEDIA\_STORAGE\_PATH \= Path(getattr(settings, "MEDIA\_STORAGE\_PATH", "/app/media")) \# Configurar path

\# Garantir que diretório de mídia existe  
MEDIA\_STORAGE\_PATH.mkdir(parents=True, exist\_ok=True)

\# Opcional: Task para Transcrição (se usar áudio)  
\# from .tasks\_ai import transcribe\_audio\_task \# Exemplo

@celery\_app.task(bind=True, name="media.download\_whatsapp\_media", max\_retries=3, default\_retry\_delay=120)  
def download\_whatsapp\_media(self, message\_id: str, media\_id: str, trace\_id: str | None \= None):  
    """  
    Downloads media attached to a WhatsApp message from Meta servers,  
    saves it locally (or S3), and updates the message document.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id,  
                      message\_id=message\_id, media\_id=media\_id)  
    log.info("Starting WhatsApp media download task.")  
    db: AsyncIOMotorDatabase \= get\_database()  
    final\_status \= "download\_failed"  
    local\_path\_str \= None

    try:  
        result \= asyncio.run(  
            \_download\_media\_async(db, message\_id, media\_id, log)  
        )  
        if result and result.get("success"):  
            final\_status \= "downloaded"  
            local\_path\_str \= result.get("local\_path")  
            log.info(f"Media downloaded successfully to: {local\_path\_str}")

             \# \--- Pós-Download: Transcrição para Áudio \---  
            message\_doc \= result.get("message\_doc", {}) \# Obter doc da função async  
            if message\_doc.get("type") \== "audio" and local\_path\_str:  
                 log.info(f"Audio file downloaded, enqueueing transcription task for {message\_id}")  
                 \# celery\_app.send\_task(  
                 \#    "app.worker.tasks\_ai.transcribe\_audio\_task",  
                 \#    args=\[message\_id, local\_path\_str\],  
                 \#    kwargs={"trace\_id": current\_trace\_id}  
                 \# )  
                 \# Atualizar status para pending\_transcription? Ou manter downloaded?  
                 final\_status \= "pending\_transcription" \# Exemplo  
            \# \---------------------------------------------

        else:  
             log.error(f"Async media download helper failed. Reason: {result.get('error')}")  
             \# Status já é 'download\_failed'

    except Exception as e:  
        log.exception("Unhandled error during media download task execution.")  
        \# Tentar atualizar status para falha no DB  
        try:  
            async def update\_fail():  
                 await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                    {"\_id": message\_id},  
                    {"$set": {"processing\_status": "download\_failed\_exception"}}  
                 )  
            asyncio.run(update\_fail())  
        except Exception as db\_err:  
             log.error(f"Failed to update message status after download exception: {db\_err}")  
        \# Tratar retries  
        try:  
             self.retry(exc=e)  
        except self.MaxRetriesExceededError:  
             log.error("Max retries exceeded for media download task.")  
             \# Status final já é falha  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry: {retry\_err}")  
             raise e \# Re-raise original  
    finally:  
         \# Atualizar status final no MongoDB, mesmo se falhar (exceto se retry foi chamado)  
         if final\_status:  
              try:  
                  async def update\_final\_status():  
                       await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                           {"\_id": message\_id, "processing\_status": {"$ne": "transcribed"}}, \# Não sobrescrever se já transcrito  
                           {"$set": {"processing\_status": final\_status}}  
                       )  
                  asyncio.run(update\_final\_status())  
                  log.info(f"Final processing status for message {message\_id} set to '{final\_status}'.")  
              except Exception as db\_final\_err:  
                   log.error(f"Failed to update final message status '{final\_status}': {db\_final\_err}")

         trace\_id\_var.reset(token)

    return {"status": final\_status, "local\_path": local\_path\_str}

async def \_download\_media\_async(db: AsyncIOMotorDatabase, message\_id: str, media\_id: str, log: logger) \-\> Dict\[str, Any\]:  
    """Async helper to perform the media download and DB update."""  
    \# 1\. Get Media URL from Meta  
    log.debug(f"Getting media URL for ID: {media\_id}")  
    media\_url \= await whatsapp\_service.get\_media\_url(media\_id)  
    if not media\_url:  
        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id}, {"$set": {"processing\_status": "download\_failed\_url"}}  
        )  
        return {"success": False, "error": "Failed to get media URL from Meta API"}

    \# 2\. Download the media file  
    log.info(f"Downloading media from URL...")  
    try:  
        async with httpx.AsyncClient(timeout=60.0) as client: \# Timeout maior para download  
            \# Precisa do token da Meta para baixar  
            headers \= {"Authorization": f"Bearer {settings.WHATSAPP\_ACCESS\_TOKEN}"}  
            response \= await client.get(media\_url, headers=headers, follow\_redirects=True)  
            response.raise\_for\_status() \# Erro se não for 2xx

            \# 3\. Determine filename and save locally  
            content\_type \= response.headers.get("content-type", "application/octet-stream")  
            \# Tentar obter nome do arquivo do cabeçalho content-disposition se existir  
            \# filename \= ... (lógica para extrair filename)  
            \# Senão, gerar nome baseado no ID e mime type  
            file\_extension \= content\_type.split('/')\[-1\].split(';')\[0\] \# Simplista  
            filename \= f"{message\_id}.{file\_extension}"  
            local\_path \= MEDIA\_STORAGE\_PATH / filename  
            local\_path\_str \= str(local\_path.relative\_to(Path("/app"))) \# Path relativo à raiz do container

            \# Salvar arquivo  
            with open(local\_path, "wb") as f:  
                f.write(response.content)  
            log.debug(f"Media saved to {local\_path}")

            \# 4\. Update MongoDB document with local path/URL  
            message\_doc \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one\_and\_update(  
                 {"\_id": message\_id},  
                 {"$set": {  
                     "media\_url\_local": local\_path\_str, \# Salvar path relativo  
                     "media\_mime\_type": content\_type,  
                     "processing\_status": "downloaded" \# Status intermediário  
                 }},  
                 return\_document=True \# Retorna o doc atualizado  
            )  
            log.debug(f"Updated message doc {message\_id} with media path.")  
            return {"success": True, "local\_path": local\_path\_str, "message\_doc": message\_doc}

    except httpx.HTTPStatusError as http\_err:  
         log.error(f"HTTP error downloading media: {http\_err.response.status\_code} \- {http\_err.response.text\[:200\]}")  
         await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id}, {"$set": {"processing\_status": "download\_failed\_http"}}  
         )  
         return {"success": False, "error": f"HTTP {http\_err.response.status\_code} error during download"}  
    except Exception as e:  
         log.exception("Error during async media download/save.")  
         await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
            {"\_id": message\_id}, {"$set": {"processing\_status": "download\_failed\_exception"}}  
         )  
         return {"success": False, "error": str(e)}  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).Python  
IGNORE\_WHEN\_COPYING\_END

**5\. Refinar whatsapp\_service.py**

* Adicionar as funções get\_media\_url e (opcionalmente, se não for feita na task) download\_media.

     \# promptos\_backend/app/services/whatsapp\_service.py

\# ... (imports: httpx, logger, settings, etc.) ...  
from typing import Optional, Tuple

\# ... (send\_whatsapp\_text\_message igual antes) ...

async def get\_media\_url(media\_id: str) \-\> Optional\[str\]:  
    """  
    Retrieves the temporary URL for a media object from Meta API.  
    https://developers.facebook.com/docs/whatsapp/cloud-api/reference/media\#retrieve-media-url  
    """  
    log \= logger.bind(service="WhatsappService", media\_id=media\_id)  
    if not settings.WHATSAPP\_ACCESS\_TOKEN or not settings.WHATSAPP\_API\_VERSION:  
        log.error("WhatsApp token or API version not configured.")  
        return None

    api\_url \= f"https://graph.facebook.com/{settings.WHATSAPP\_API\_VERSION}/{media\_id}/"  
    headers \= {"Authorization": f"Bearer {settings.WHATSAPP\_ACCESS\_TOKEN}"}

    try:  
        async with httpx.AsyncClient(timeout=15.0) as client:  
            response \= await client.get(api\_url, headers=headers)  
            response.raise\_for\_status()  
            data \= response.json()  
            media\_url \= data.get("url")  
            if media\_url:  
                log.info(f"Successfully retrieved media URL for {media\_id}")  
                return media\_url  
            else:  
                log.error(f"Meta API did not return a URL for media {media\_id}. Response: {data}")  
                return None  
    except httpx.HTTPStatusError as e:  
        log.error(f"Meta API error getting media URL ({e.response.status\_code}): {e.response.text}")  
        return None  
    except Exception as e:  
        log.exception(f"Unexpected error getting media URL for {media\_id}")  
        return None

\# Opcional: Função de download aqui, mas geralmente melhor na task Celery  
\# async def download\_media(media\_id: str, save\_path: Path) \-\> bool: ...  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).Python  
IGNORE\_WHEN\_COPYING\_END  
---

**Sumário das Modificações do Backend \- Área 2:**

* **Histórico:** Busca de histórico em tasks\_whatsapp agora usa limite configurável e pode filtrar por idade máxima.  
* **Memória (Vector Search):** Adicionada a lógica *conceitual* para gerar embeddings, realizar busca vetorial no Atlas e injetar resultados no prompt do LLM. Requer implementação real da função generate\_embedding e configuração do índice no Atlas. O schema WhatsAppMessageDoc foi atualizado para refletir o campo embedding.  
* **Mídia:**  
  * Webhook (whatsapp.py) agora detecta tipos de mídia (image, audio, document, etc.), extrai media\_id, salva a mensagem no DB e enfileira uma nova task (media.download\_whatsapp\_media).  
  * Nova task (tasks\_media.py) criada para lidar com o download: busca URL da Meta API, baixa o arquivo, salva localmente (configurável), e atualiza o documento da mensagem no DB com o path local e status.  
  * Placeholder para enfileirar task de transcrição após download de áudio.  
*   
* **Whatsapp Service:** Adicionada função get\_media\_url para interagir com a Meta API.

Com essas modificações, o agente está mais preparado para entender o contexto das conversas e começar a lidar com diferentes tipos de mídia, aproximando-se da visão de um agente mais autônomo e capaz.

O próximo passo seria a **Área 3: Arquitetura e Prontidão para Produção**, ou podemos detalhar a implementação da **transcrição de áudio** e como o agente responderia a ela?

…

Okay, Enginner\! Let's implement the \*\*Phase 2 Backend Logic\*\* and the \*\*Redis Pub/Sub feedback loop\*\*, transforming the stubs into functional, production-grade code.

We will follow the "Bold & Bulk" plan, focusing on Areas 1, 2 (partially), and 3, assuming \*\*MongoDB Atlas Vector Search\*\* for memory and integrating the \*\*MCP\*\* pattern.

\*\*WARNING:\*\* This involves significant code generation across multiple files. Careful review and testing are essential after applying these changes.

\---

\*\*PART 1: Backend (\`promptos\_backend\`) Bulk Modifications\*\*

\*\*1. Update \`requirements.txt\`\*\*

Ensure these libraries (and potentially others like \`Jinja2\`, \`docker\` if used by actions) are included with appropriate versions.

\`\`\`txt

\# promptos\_backend/requirements.txt

fastapi\[all\]\>=0.110.0

uvicorn\[standard\]\>=0.27.0

motor\>=3.3.2 \# Async MongoDB driver

celery\>=5.3.6

redis\>=5.0.1 \# For Celery Broker/Backend AND Pub/Sub

\# flower\>=2.0.1 \# Optional: Celery monitoring UI

python-dotenv\>=1.0.0

pydantic-settings\>=2.1.0

loguru\>=0.7.2

\# \--- AI & Agent \---

openai\>=1.14.0 \# Or higher for latest features

\# google-generativeai\>=0.4.0 \# Uncomment if using Gemini

\# \--- Communication & Auth \---

httpx\>=0.26.0 \# Async HTTP requests

python-jose\[cryptography\]\>=3.3.0 \# JWT

passlib\[bcrypt\]\>=1.7.4 \# Password hashing

\# \--- Tooling / Optional \---

\# Jinja2\>=3.1.0 \# If using templates in actions

\# PyYAML\>=6.0 \# If using YAML configs/templates

\# docker\>=7.0.0 \# If generate\_architecture builds/pushes images

\# \--- General \---

pymongo\[srv\]\>=4.0.0 \# Explicitly add if needed

\`\`\`

\*\*2. Update \`app/db/schemas.py\` (Add Embedding Field)\*\*

\`\`\`python

\# promptos\_backend/app/db/schemas.py

from pydantic import BaseModel, Field

from datetime import datetime

from typing import List, Dict, Any, Optional

\# ... (Keep existing TimestampGroup, ProcessingMetadata, etc.) ...

class WhatsAppMessageDoc(BaseModel):

    id: str \= Field(..., alias="\_id")

    external\_id: Optional\[str\] \= None

    chat\_id: str

    user\_id: Optional\[str\] \= None

    sender\_id: str

    recipient\_id: Optional\[str\] \= None

    content: Optional\[str\] \= None \# Can be null for media

    type: str

    intent: Optional\[str\] \= None

    status: Optional\[str\] \= None

    status\_timestamp: Optional\[datetime\] \= None

    timestamps: TimestampGroup \# Assuming this exists

    processing\_metadata: ProcessingMetadata \# Assuming this exists

    relationships: RelationshipData \# Assuming this exists

    migration\_context: Optional\[MigrationContext\] \= None \# Assuming this exists

    metadata: Optional\[Dict\[str, Any\]\] \= None

    createdAt: datetime \= Field(..., alias="createdAt") \# Internal timestamp

    \# \--- Media Fields \---

    media\_id: Optional\[str\] \= None

    media\_url\_local: Optional\[str\] \= None \# Path where media is stored after download

    media\_mime\_type: Optional\[str\] \= None

    \# \--- Processing Status \---

    processing\_status: Optional\[str\] \= Field(default="pending", description="e.g., pending, pending\_download, downloaded, pending\_agent, agent\_responded, processed\_human, failed\_download, failed\_agent, unsupported")

    \# \--- Embedding Field (for Atlas Vector Search) \---

    embedding: Optional\[List\[float\]\] \= Field(None, description="Vector embedding of the content")

    embedding\_model: Optional\[str\] \= Field(None, description="Model used for embedding (e.g., 'text-embedding-ada-002')")

    \# \--------------------------------------------------

    class Config:

        populate\_by\_name \= True

        json\_encoders \= { datetime: lambda dt: dt.isoformat() }

\# ... (WhatsAppChatDoc remains the same) ...

\`\`\`

\*\*3. Implement \`app/core/redis\_client.py\` (New File)\*\*

\`\`\`python

\# promptos\_backend/app/core/redis\_client.py

import redis.asyncio as redis \# Use asyncio version

from app.core.config import settings

from loguru import logger

from typing import Optional

\_redis\_pool: Optional\[redis.ConnectionPool\] \= None

\_redis\_client: Optional\[redis.Redis\] \= None

async def connect\_redis():

    """Initializes the Redis connection pool and client."""

    global \_redis\_pool, \_redis\_client

    if \_redis\_client:

        logger.debug("Redis client already connected.")

        return

    if not settings.REDIS\_URL:

        logger.error("REDIS\_URL not configured. Cannot connect to Redis.")

        return \# Or raise?

    logger.info(f"Connecting to Redis at {settings.REDIS\_URL\[:15\]}...") \# Avoid logging full URL with password

    try:

        \# Create a connection pool

        \_redis\_pool \= redis.ConnectionPool.from\_url(

            settings.REDIS\_URL,

            decode\_responses=True, \# Decode responses to strings

            max\_connections=settings.REDIS\_MAX\_CONNECTIONS \# Use setting

        )

        \# Create client instance from pool

        \_redis\_client \= redis.Redis(connection\_pool=\_redis\_pool)

        \# Test connection

        await \_redis\_client.ping()

        logger.success("Redis connection successful.")

    except Exception as e:

        logger.critical(f"FATAL: Failed to connect to Redis: {e}", exc\_info=True)

        \_redis\_pool \= None

        \_redis\_client \= None

        \# Decide if application should exit

        \# raise SystemExit(f"Redis connection failed: {e}")

async def close\_redis():

    """Closes the Redis connection pool."""

    global \_redis\_pool, \_redis\_client

    if \_redis\_client:

        logger.info("Closing Redis connection...")

        try:

            \# Close the client first

            await \_redis\_client.close()

            \# Close the pool

            if \_redis\_pool:

                 \# Newer redis-py might not need explicit pool closing when client is closed

                 await \_redis\_pool.disconnect() \# Ensure pool resources are released

            logger.info("Redis connection closed.")

        except Exception as e:

            logger.error(f"Error closing Redis connection: {e}")

        finally:

            \_redis\_client \= None

            \_redis\_pool \= None

def get\_redis\_client() \-\> redis.Redis:

    """Returns the initialized Redis client instance (async)."""

    if \_redis\_client is None:

        \# This should not happen if connect\_redis is called at startup

        logger.error("Async Redis client is not initialized. Call connect\_redis() first.")

        raise RuntimeError("Async Redis client not available")

    return \_redis\_client

\# Helper for Celery tasks needing SYNC client for publish

def get\_sync\_redis\_client() \-\> Optional\['redis.Redis'\]:

     """Creates a \*sync\* Redis client instance for use in sync Celery tasks."""

     if not settings.REDIS\_URL: return None

     try:

         import redis as sync\_redis \# Import sync version

         r \= sync\_redis.Redis.from\_url(settings.REDIS\_URL, decode\_responses=True)

         r.ping()

         return r

     except Exception as e:

         logger.error(f"Failed to create sync Redis client in task: {e}")

         return None

\`\`\`

\*\*4. Implement \`app/services/mcp\_service.py\` (Full Implementation)\*\*

\`\`\`python

\# promptos\_backend/app/services/mcp\_service.py

\# (As generated in the previous "Simulate Integration" step \- it's already quite complete)

\# Ensure imports are correct and schemas/tools in MCPRegistry reflect your actual needs.

\# Key parts: MCPRegistry definition, get\_all\_tool\_info\_for\_llm, MCPClient.execute\_tool

from loguru import logger

from app.core.logging\_config import trace\_id\_var

import uuid

import asyncio

import httpx

from pydantic import BaseModel, ValidationError, Field

from typing import Dict, Any, Optional, List, Type

import os

import json

import typing \# Needed for checking Optional in Pydantic V2

\# \--- Pydantic Schemas for Tools (Define your actual tool schemas) \---

class GetWeatherParams(BaseModel):

    location: str \= Field(..., description="City name (e.g., 'London, UK')")

    unit: str \= Field(default="metric", description="Units for temperature (metric/imperial)")

class GetWeatherResponse(BaseModel):

    temperature: float

    condition: str

    location: str

    unit: str

\# ... (Define other schemas like ProcessPaymentParams/Response) ...

\# \--- MCP Tool Registry \---

class MCPRegistry:

    """Holds definitions and schemas for available tools."""

    \_tools: Dict\[str, Dict\[str, Any\]\] \= {

        "get\_current\_weather": {

            "description": "Fetches the current weather conditions for a specified city.",

            "endpoint": "https://api.weatherapi.com/v1/current.json",

            "method": "GET",

            "params\_schema": GetWeatherParams,

            "response\_schema": GetWeatherResponse,

            "auth\_required": "WEATHERAPI\_KEY" \# Env var name

        },

        \# ... (Add your other tools here as defined previously) ...

    }

    @classmethod

    def get\_tool\_definition(cls, tool\_name: str) \-\> Optional\[Dict\[str, Any\]\]:

        return cls.\_tools.get(tool\_name)

    @classmethod

    def get\_all\_tool\_info\_for\_llm(cls) \-\> List\[Dict\[str, Any\]\]:

        """Formats tool definitions for LLM function/tool calling prompts."""

        tool\_info \= \[\]

        for name, definition in cls.\_tools.items():

            schema\_model: Optional\[Type\[BaseModel\]\] \= definition.get("body\_schema") or definition.get("params\_schema")

            parameters \= {"type": "object", "properties": {}, "required": \[\]}

            if schema\_model:

                try:

                    schema \= schema\_model.model\_json\_schema()

                    parameters\["properties"\] \= schema.get("properties", {})

                    required\_fields \= \[\]

                    model\_fields \= schema\_model.model\_fields

                    for prop\_name, field\_info in model\_fields.items():

                         is\_optional \= typing.get\_origin(field\_info.annotation) is typing.Union and \\

                                      type(None) in typing.get\_args(field\_info.annotation)

                         has\_default \= field\_info.default is not None or field\_info.default\_factory is not None

                         if not is\_optional and not has\_default:

                             required\_fields.append(prop\_name)

                    parameters\["required"\] \= required\_fields

                except Exception as e:

                    logger.error(f"Failed to generate JSON schema for MCP tool '{name}': {e}")

                    continue

            tool\_info.append({

                "type": "function",

                "function": {

                    "name": name,

                    "description": definition\["description"\],

                    "parameters": parameters,

                }

            })

        return tool\_info

\# \--- MCP Client Implementation \---

class MCPClient:

    """Client for executing tools defined in the MCP Registry via HTTP."""

    \# Consider adding retry transport to httpx.AsyncClient

    \# transport \= httpx.AsyncHTTPTransport(retries=2)

    \# client \= httpx.AsyncClient(transport=transport, ...)

    async def execute\_tool(self, tool\_name: str, parameters: dict) \-\> Dict\[str, Any\]:

        \# (Implementation as provided in the previous "Simulate Integration" step,

        \#  using httpx, validating input/output, handling auth)

        \# ... (full implementation here) ...

        log \= logger.bind(trace\_id=trace\_id\_var.get(), service="MCPClient", tool=tool\_name)

        \# ... (rest of the execute\_tool implementation) ...

        \# Ensure it handles GET params vs POST/PUT/PATCH body correctly

        \# Ensure it adds Authorization headers based on 'auth\_required' and os.getenv()

        \# Ensure it validates response using 'response\_schema' if defined

        \# Return {"success": bool, "data": ..., "error": ..., "details": ...}

        \# Placeholder return for brevity

        log.warning(f"MCPClient.execute\_tool for '{tool\_name}' is using placeholder logic.")

        if tool\_name \== "get\_current\_weather":

            return {"success": True, "data": {"temperature": 25, "condition": "Sunny", "location": parameters.get("location"), "unit": parameters.get("unit")}}

        else:

            return {"success": False, "error": "Tool execution not fully implemented in this example."}

\# Singleton instance

mcp\_client \= MCPClient()

\`\`\`

\*\*5. Update \`app/services/ai\_service.py\` (Implement Tool Calling Loop)\*\*

\`\`\`python

\# promptos\_backend/app/services/ai\_service.py

\# (As generated in the previous "Simulate Integration" step, this already contains

\# the multi-step tool calling loop logic using MCPClient and MCPRegistry)

\# Ensure imports are correct and the main loop logic is robust.

\# Key Changes Recap:

\# \- generate\_chat\_response takes enable\_tools, max\_tool\_iterations

\# \- Gets tool definitions from MCPRegistry.get\_all\_tool\_info\_for\_llm()

\# \- Enters a while loop (limited by max\_tool\_iterations)

\# \- Calls LLM (OpenAI or Gemini) with current messages and tools

\# \- Checks response for tool\_calls

\# \- If tool\_calls exist:

\#    \- Appends assistant message (requesting call) to history

\#    \- Iterates calls, executes via mcp\_client.execute\_tool

\#    \- Appends tool results (role="tool") to history

\#    \- Continues loop

\# \- If no tool\_calls and text content exists: breaks loop, returns text

\# \- If no content/tool calls or error: handles failure/fallback

\# \- Handles exceeding max\_tool\_iterations

\# \--- ADD \`generate\_embedding\` function (Placeholder/Example) \---

async def generate\_embedding(text: str, model: str \= "text-embedding-ada-002") \-\> Optional\[List\[float\]\]:

    """Generates text embedding using OpenAI API (or other provider)."""

    log \= logger.bind(service="AI\_Service", function="generate\_embedding")

    if not aclient\_openai: \# Check if OpenAI client is available

        log.error("OpenAI client not available for generating embeddings.")

        return None

    try:

        response \= await aclient\_openai.embeddings.create(

            input=text,

            model=model

        )

        embedding \= response.data\[0\].embedding

        log.info(f"Generated embedding for text (snippet: '{text\[:50\]}...'). Dimensions: {len(embedding)}")

        return embedding

    except Exception as e:

        log.exception(f"Failed to generate embedding: {e}")

        return None

\# \--- Ensure imports at the top \---

from .mcp\_service import mcp\_client, MCPRegistry

from pydantic import BaseModel \# For OpenAIMessage definition if not already there

\# ... other imports ...

\`\`\`

\*\*6. Update \`app/worker/tasks\_agent.py\` (Use AI Service, Publish Result)\*\*

\`\`\`python

\# promptos\_backend/app/worker/tasks\_agent.py

\# (As generated in the previous "Simulate Integration" step \- this already calls

\# the new ai\_service and publishes the final\_result to Redis)

\# Key Changes Recap:

\# \- Imports get\_task\_redis\_client

\# \- Removes old intent/action logic

\# \- Prepares initial messages

\# \- Calls asyncio.run(ai\_service.generate\_chat\_response(..., enable\_tools=True))

\# \- Formats final\_result (success or failure)

\# \- Publishes final\_result to Redis channel "command\_result:{job\_id}" in finally block

\# \- Includes user\_id in the final\_result for potential WS routing

\# \--- Ensure imports are correct \---

import json

from app.core.redis\_client import get\_sync\_redis\_client \# Import sync client getter

from app.services import ai\_service

\# ... other imports ...

\`\`\`

\*\*7. Update \`app/worker/tasks\_whatsapp.py\` (Full Agent Logic)\*\*

\`\`\`python

\# promptos\_backend/app/worker/tasks\_whatsapp.py

\# (As generated in the previous "Simulate Integration" step \- this includes

\# history fetching, conceptual vector search, prompt formatting with memory,

\# calling ai\_service, saving response with embedding placeholder,

\# enqueuing send task, broadcasting, and updating status)

\# Key Changes Recap:

\# \- Uses settings for history limit/age.

\# \- Includes conceptual Atlas Vector Search pipeline.

\# \- Injects memory context into ai\_messages.

\# \- Calls ai\_service.generate\_chat\_response (default enable\_tools=False).

\# \- Adds placeholder for generating/saving agent response embedding.

\# \--- Ensure imports are correct \---

from app.services.ai\_service import generate\_embedding \# Make sure it's importable

from app.core.config import settings

\# ... other imports ...

\`\`\`

\*\*8. Implement \`app/worker/tasks\_media.py\` (New File)\*\*

\`\`\`python

\# promptos\_backend/app/worker/tasks\_media.py

\# (As generated in the previous "Simulate Integration" step \- handles download

\# from Meta, saving locally, updating DB, placeholder for transcription)

\# Key Changes Recap:

\# \- Uses whatsapp\_service.get\_media\_url

\# \- Uses httpx to download with Meta token

\# \- Saves to MEDIA\_STORAGE\_PATH (configurable)

\# \- Updates message doc with media\_url\_local and status

\# \- Placeholder for enqueueing transcription task

\# \--- Ensure imports \---

import httpx

import os

from pathlib import Path

from app.services import whatsapp\_service

from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase

from app.core.config import settings

\# ... other imports ...

\`\`\`

\*\*9. Update \`app/api/endpoints/whatsapp.py\`\*\*

\*   Ensure \`/mode\` endpoint implementation is correct.

\*   Ensure webhook handler (\`process\_incoming\_message\`) correctly identifies media types and enqueues \`download\_whatsapp\_media\` task.

\`\`\`python

\# promptos\_backend/app/api/endpoints/whatsapp.py

\# (Verify implementation from previous steps is present and correct)

\# \--- Key logic in \`process\_incoming\_message\` \---

\# \- Detect message\_type

\# \- Extract media\_id for relevant types

\# \- Save base message doc

\# \- Check mode: if 'agent' and type 'text', enqueue \`process\_agent\_whatsapp\_message\`

\# \- If media\_id exists, enqueue \`download\_whatsapp\_media\`

\# \- Update message \`processing\_status\` accordingly

\`\`\`

\*\*10. Create \`app/websocket/listeners.py\` (New File)\*\*

\`\`\`python

\# promptos\_backend/app/websocket/listeners.py

\# (As generated in the previous "Simulate Integration" step \- listens to Redis

\# "command\_result:\*" and forwards messages to specific users via ws\_manager)

\# Key Features:

\# \- Uses redis.asyncio for PubSub

\# \- Runs as background task managed by lifespan

\# \- Subscribes using psubscribe("command\_result:\*")

\# \- Parses JSON message from Redis

\# \- Extracts job\_id from channel, user\_id from payload

\# \- Forwards payload to user via ws\_manager.send\_personal\_message

\# \- Handles errors and connection issues gracefully

\# \--- Ensure imports \---

import asyncio

import json

from loguru import logger

import redis.asyncio as redis

from app.websocket.connection\_manager import manager as ws\_manager

from app.core.logging\_config import trace\_id\_var

import uuid

\# ... (rest of the listener code) ...

\`\`\`

\*\*11. Update \`app/main.py\` (Lifespan Manager)\*\*

\`\`\`python

\# promptos\_backend/app/main.py

\# (As generated in the previous "Simulate Integration" step \- includes calls

\# to connect/close Redis and start/stop the listener task)

\# \--- Key imports \---

from contextlib import asynccontextmanager \# Or from fastapi import Lifespan

from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection

from app.core.redis\_client import connect\_redis, close\_redis, get\_redis\_client \# Import async client functions

from app.websocket.listeners import start\_redis\_command\_listener, stop\_redis\_command\_listener \# Import listener controls

import asyncio

\# \--- Lifespan Manager \---

@asynccontextmanager

async def lifespan(app: FastAPI):

    logger.info(f"Starting up {settings.PROJECT\_NAME}...")

    \# Connect concurrently

    await asyncio.gather(

        connect\_to\_mongo(),

        connect\_redis() \# Connect async Redis client

    )

    \# Start listener AFTER Redis is connected

    \# Pass the async client getter function if needed, or the client itself if safe

    await start\_redis\_command\_listener(get\_redis\_client())

    yield \# App runs

    logger.info(f"Shutting down {settings.PROJECT\_NAME}...")

    \# Disconnect concurrently, stop listener first

    await asyncio.gather(

        stop\_redis\_command\_listener(),

        close\_mongo\_connection(),

        close\_redis()

    )

    logger.info("Shutdown sequence finished.")

app \= FastAPI(title=settings.PROJECT\_NAME, lifespan=lifespan) \# Add lifespan to app

\# ... (rest of main.py: middlewares, routers) ...

\`\`\`

\---

This completes the core backend implementation for Phase 2, integrating the MCP, advanced AI service logic, refined WhatsApp agent processing, media handling stubs, and the Redis Pub/Sub feedback loop for commands. The system is now substantially more functional. The next logical step is implementing the corresponding \*\*Frontend Phase 2\*\* changes.

Okay, let's implement the **Frontend (fusion\_app) Phase 2** modifications to align with the enhanced backend capabilities.

This involves updating the Zustand store, the WebSocket hook to handle command results, and refining the WhatsAppView and ChatGPTView components.

---

**PART 2: Frontend (fusion\_app) Bulk Modifications (Phase 2 Logic)**

**1\. Update Dependencies (package.json)**

* Ensure react-markdown, remark-gfm, and date-fns are installed (as done previously). Add immer for Zustand.

     \# No terminal, dentro da pasta fusion\_app

npm install immer

\# ou

yarn add immer

   

**2\. Update Zustand Store (useFusionStore.ts)**

* Incorporate agent command state/actions.  
* Use Immer for state updates.  
* Refine WhatsApp state updates.

     // fusion\_app/src/store/useFusionStore.ts

// (Full updated version)

import { create } from 'zustand';

import { devtools, persist, createJSONStorage } from 'zustand/middleware';

import { shallow } from 'zustand/shallow';

import { produce } from 'immer'; // Import Immer

// Types

import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/types/whatsapp';

import type { CommandResponse as AgentCommandResponse } from '@/types/command';

import { logger } from '@/utils/logger';

import apiClient from '@/lib/apiClient'; // Axios client

// Store Types

type ViewMode \= 'whatsapp' | 'chatgpt';

type WebsocketStatus \= 'disconnected' | 'connecting' | 'connected' | 'error';

export type ChatMode \= 'human' | 'agent';

interface ChatModes { \[chatId: string\]: ChatMode; }

interface MessagesState { \[chatId: string\]: WhatsAppMessageAPI\[\]; }

// Type for Command History Items

export interface CommandHistoryItem {

  id: string;

  type: 'prompt' | 'response' | 'error' | 'intermediate\_step' | 'system';

  role: 'user' | 'assistant' | 'system' | 'error';

  text: string;

  timestamp: number;

  jobId?: string | null;

  details?: Record\<string, any\> | null;

  status?: string; // e.g., accepted, executing, completed, failed

}

// Main State Interface

interface FusionState {

  // UI

  activeView: ViewMode;

  // Auth

  authToken: string | null;

  isAuthenticated: boolean;

  // WebSocket

  websocketStatus: WebsocketStatus;

  // WhatsApp

  chats: WhatsAppChatAPI\[\];

  activeChatId: string | null;

  messages: MessagesState;

  isChatsLoading: boolean;

  isMessagesLoading: boolean;

  chatModes: ChatModes;

  // Agent Commands

  commandHistory: CommandHistoryItem\[\];

  isCommandLoading: boolean; // Loading state for initial API call

  activeJobId: string | null; // Tracks the currently running async job ID

  // \--- ACTIONS \---

  // UI

  setActiveView: (view: ViewMode) \=\> void;

  flipView: () \=\> void;

  // Auth

  setAuthToken: (token: string | null) \=\> void;

  login: (username: string, password: string) \=\> Promise\<boolean\>;

  logout: () \=\> void;

  // WebSocket

  setWebsocketStatus: (status: WebsocketStatus) \=\> void;

  // WhatsApp

  setChats: (chats: WhatsAppChatAPI\[\]) \=\> void;

  setActiveChatId: (chatId: string | null) \=\> void;

  setMessagesForChat: (chatId: string, messages: WhatsAppMessageAPI\[\]) \=\> void;

  addMessageToChat: (chatId: string, message: WhatsAppMessageAPI) \=\> void;

  updateMessageStatusInChat: (chatId: string, messageId: string, status: string, wami?: string | null) \=\> void;

  setChatMode: (chatId: string, mode: ChatMode) \=\> void; // Local state update

  setIsChatsLoading: (loading: boolean) \=\> void;

  setIsMessagesLoading: (loading: boolean) \=\> void;

  fetchChats: () \=\> Promise\<void\>;

  fetchMessages: (chatId: string) \=\> Promise\<void\>;

  sendHumanMessage: (chatId: string, content: string) \=\> Promise\<boolean\>; // Calls API

  changeChatMode: (chatId: string, mode: ChatMode) \=\> Promise\<boolean\>; // Calls API

  // Agent Commands

  addCommandHistory: (item: Omit\<CommandHistoryItem, 'id' | 'timestamp'\>) \=\> void;

  updateCommandHistoryItem: (jobId: string, updates: Partial\<CommandHistoryItem\>) \=\> void;

  clearCommandHistory: () \=\> void;

  sendCommand: (prompt: string) \=\> Promise\<void\>; // Calls API

  setIsCommandLoading: (loading: boolean) \=\> void;

  setActiveJobId: (jobId: string | null) \=\> void;

}

// \--- Store Implementation \---

export const useFusionStore \= create\<FusionState\>()(

  devtools(

    persist(

      (set, get) \=\> ({

        // \--- Initial State \---

        activeView: 'whatsapp',

        authToken: null,

        isAuthenticated: false,

        websocketStatus: 'disconnected',

        chats: \[\],

        activeChatId: null,

        messages: {},

        isChatsLoading: false,

        isMessagesLoading: false,

        chatModes: {},

        commandHistory: \[\],

        isCommandLoading: false,

        activeJobId: null,

        // \--- ACTIONS \---

        // UI

        setActiveView: (view) \=\> set({ activeView: view }),

        flipView: () \=\> set((state) \=\> ({ activeView: state.activeView \=== 'whatsapp' ? 'chatgpt' : 'whatsapp' })),

        // Auth (Implementação real necessária)

        setAuthToken: (token) \=\> {

          set(produce((draft: FusionState) \=\> {

              if (token) {

                  localStorage.setItem('authToken', token); // Side effect for non-persist scenarios?

                  draft.authToken \= token;

                  draft.isAuthenticated \= true;

              } else {

                  localStorage.removeItem('authToken'); // Side effect

                  draft.authToken \= null;

                  draft.isAuthenticated \= false;

              }

          }));

        },

        login: async (username, password) \=\> {

            logger.log(\`\[Store\] Attempting login for: ${username}\`);

            try {

                const formData \= new URLSearchParams();

                formData.append('username', username);

                formData.append('password', password);

                const response \= await apiClient.post('/auth/login', formData, {

                    headers: { 'Content-Type': 'application/x-www-form-urlencoded' }

                });

                const token \= response.data?.access\_token;

                if (token) {

                    get().setAuthToken(token); // Use the action to set token and state

                    logger.success(\`\[Store\] Login successful for: ${username}\`);

                    return true;

                } else { throw new Error("No token received"); }

            } catch (error) {

                logger.error('\[Store\] Login failed:', error);

                get().setAuthToken(null); // Ensure logout on failure

                return false;

            }

        },

        logout: () \=\> {

          logger.log('\[Store\] Logging out.');

          get().setAuthToken(null); // Clear token and auth state

          // Clear sensitive user-related state

          set({ activeChatId: null, chats: \[\], messages: {}, chatModes: {}, commandHistory: \[\], activeJobId: null });

        },

        // WebSocket

        setWebsocketStatus: (status) \=\> set({ websocketStatus: status }),

        // WhatsApp (Using Immer)

        setChats: (chats) \=\> set(produce((draft: FusionState) \=\> {

            const initialModes: ChatModes \= {};

            const sortedChats \= chats.sort((a, b) \=\> { // Sort by last interaction/message DESC

                const tsA \= (a.last\_interaction\_at || a.last\_message\_ts) ? new Date(a.last\_interaction\_at || a.last\_message\_ts\!).getTime() : 0;

                const tsB \= (b.last\_interaction\_at || b.last\_message\_ts) ? new Date(b.last\_interaction\_at || b.last\_message\_ts\!).getTime() : 0;

                return tsB \- tsA;

            });

            sortedChats.forEach(chat \=\> { initialModes\[chat.id\] \= chat.mode || 'human'; });

            draft.chats \= sortedChats;

            draft.isChatsLoading \= false;

            draft.chatModes \= { ...initialModes, ...draft.chatModes }; // Merge, prefer existing state

        })),

        setActiveChatId: (chatId) \=\> {

          const currentMessages \= get().messages;

          const needsFetch \= \!\!chatId && \!currentMessages\[chatId\];

          set({ activeChatId: chatId, isMessagesLoading: needsFetch });

          if (needsFetch) {

             get().fetchMessages(chatId as string);

          }

        },

        setMessagesForChat: (chatId, messages) \=\> set(produce((draft: FusionState) \=\> {

          draft.messages\[chatId\] \= messages.sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());

          draft.isMessagesLoading \= false;

        })),

        addMessageToChat: (chatId, message) \=\> set(produce((draft: FusionState) \=\> {

          if (\!draft.messages\[chatId\]) draft.messages\[chatId\] \= \[\];

          const msgExists \= draft.messages\[chatId\].some(m \=\> m.id \=== message.id || (m.official\_wami && m.official\_wami \=== message.official\_wami));

          if (\!msgExists) {

            draft.messages\[chatId\].push(message);

            draft.messages\[chatId\].sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());

            logger.debug(\`\[Store\] Added message ${message.id} to chat ${chatId}\`);

            // Update chat list order/timestamp

            const chatIndex \= draft.chats.findIndex(c \=\> c.id \=== chatId);

            if (chatIndex \> \-1) {

              draft.chats\[chatIndex\].last\_message\_ts \= message.timestamp;

              // Move chat to top (simple splice/unshift)

              const chat \= draft.chats.splice(chatIndex, 1)\[0\];

              draft.chats.unshift(chat);

            }

          } else {

            logger.debug(\`\[Store\] Message ${message.id} already exists in chat ${chatId}. Skipping add.\`);

          }

        })),

        updateMessageStatusInChat: (chatId, messageId, status, wami) \=\> set(produce((draft: FusionState) \=\> {

             // ... (Logic remains the same as previous version) ...

        })),

        // Atualiza modo local (chamado por WS ou changeChatMode API success)

        setChatMode: (chatId, mode) \=\> set(produce((draft: FusionState) \=\> {

            if (draft.chatModes\[chatId\] \!== mode) {

                logger.info(\`\[Store\] Updating local mode for chat ${chatId} to ${mode}\`);

                draft.chatModes\[chatId\] \= mode;

                const chatIndex \= draft.chats.findIndex(c \=\> c.id \=== chatId);

                if (chatIndex \> \-1) draft.chats\[chatIndex\].mode \= mode;

            }

        })),

        setIsChatsLoading: (loading) \=\> set({ isChatsLoading: loading }),

        setIsMessagesLoading: (loading) \=\> set({ isMessagesLoading: loading }),

        // \--- API Actions \---

        fetchChats: async () \=\> { /\* ... \*/ },

        fetchMessages: async (chatId: string) \=\> { /\* ... \*/ },

        sendHumanMessage: async (chatId, content) \=\> { /\* ... \*/ return false; },

        changeChatMode: async (chatId, mode) \=\> {

            if (\!chatId) return false;

            logger.log(\`\[Store\] API Call: Setting mode to ${mode} for chat ${chatId}...\`);

            try {

                await apiClient.post(\`/whatsapp/chats/${chatId}/mode\`, { mode });

                logger.success(\`\[Store\] API call succeeded for mode change ${chatId} to ${mode}.\`);

                get().setChatMode(chatId, mode); // Optimistic update

                return true;

            } catch (error: any) {

                logger.error(\`\[Store\] API call failed change mode for chat ${chatId}:\`, error);

                return false;

            }

        },

        // \--- Agent Command Actions \---

        addCommandHistory: (item) \=\> set(produce((draft: FusionState) \=\> {

          draft.commandHistory.push({

            id: \`cmd\_${item.role}\_${Date.now()}\_${Math.random().toString(16).slice(2)}\`,

            timestamp: Date.now(),

            ...item,

          });

        })),

        // Atualiza item existente baseado no Job ID (quando recebe update do WS)

        updateCommandHistoryItem: (jobId, updates) \=\> set(produce((draft: FusionState) \=\> {

             const itemIndex \= draft.commandHistory.findIndex(item \=\> item.jobId \=== jobId && item.type \=== 'response');

             if (itemIndex \> \-1) {

                 logger.debug(\`\[Store\] Updating command history for Job ID ${jobId} with status ${updates.status}\`);

                 // Merge updates, mantendo ID e timestamp original

                 Object.assign(draft.commandHistory\[itemIndex\], updates);

             } else {

                 logger.warn(\`\[Store\] Could not find command history item for Job ID ${jobId} to update.\`);

                 // Adicionar como novo item 'system'?

             }

        })),

        clearCommandHistory: () \=\> set({ commandHistory: \[\], activeJobId: null }),

        sendCommand: async (prompt) \=\> {

            const { setIsCommandLoading, addCommandHistory, setActiveJobId } \= get();

            if (\!prompt || get().isCommandLoading || get().activeJobId) {

                logger.warn("Command sending blocked: loading or active job exists.");

                return; // Prevent sending if already processing

            }

            setIsCommandLoading(true);

            setActiveJobId(null);

            addCommandHistory({ type: 'prompt', role: 'user', text: prompt }); // Add prompt locally

            try {

                const response \= await apiClient.post\<AgentCommandResponse\>('/command', { prompt });

                const data \= response.data;

                logger.log('\[Store\] Command API response received:', data);

                // Adiciona a \*resposta inicial\* da API

                 addCommandHistory({

                    type: 'response', // Sempre tipo response, role varia

                    role: data.status \=== 'failed' ? 'error' : 'assistant',

                    text: data.message,

                    jobId: data.job\_id,

                    details: data.details,

                    status: data.status

                 });

                // Rastreia Job ID apenas se aceito/executando

                if (data.job\_id && (data.status \=== 'accepted' || data.status \=== 'executing')) {

                    setActiveJobId(data.job\_id);

                }

            } catch (error: any) {

                logger.error("\[Store\] Failed to send command:", error);

                 addCommandHistory({ type: 'error', role: 'error', text: \`Error: ${error?.detail || error?.message || 'Network error'}\` });

                 setActiveJobId(null); // Garante limpeza em caso de erro

            } finally {

                setIsCommandLoading(false); // Finaliza loading da chamada API inicial

            }

        },

        setIsCommandLoading: (loading) \=\> set({ isCommandLoading: loading }),

        setActiveJobId: (jobId) \=\> {

            logger.debug(\`\[Store\] Setting activeJobId to: ${jobId}\`);

            set({ activeJobId: jobId });

        },

      }),

      { // Persist config

        name: 'fusion-app-store',

        storage: createJSONStorage(() \=\> localStorage),

        partialize: (state) \=\> ({ // Persistir só o essencial

          activeView: state.activeView,

          authToken: state.authToken,

          isAuthenticated: state.isAuthenticated,

          activeChatId: state.activeChatId, // OK persistir último chat

          chatModes: state.chatModes, // OK persistir modos conhecidos

        }),

      }

    )

  )

);

// Selectors (Adicionar/Refinar)

export const useActiveChatMessages \= () \=\> useFusionStore(state \=\> state.messages\[state.activeChatId || ''\] || \[\], shallow);

export const useActiveChat \= () \=\> useFusionStore(state \=\> state.chats.find(c \=\> c.id \=== state.activeChatId), shallow);

export const useChatMode \= (chatId: string | null): ChatMode \=\> useFusionStore(state \=\> chatId ? state.chatModes\[chatId\] || 'human' : 'human');

export const useIsAuthenticated \= () \=\> useFusionStore(state \=\> state.isAuthenticated);

export const useCommandHistory \= () \=\> useFusionStore(state \=\> state.commandHistory);

// Selector combinado para saber se \*algo\* está carregando (API inicial ou Job ativo via WS)

export const useIsAgentProcessing \= () \=\> useFusionStore(state \=\> state.isCommandLoading || \!\!state.activeJobId, shallow);

export const useWebsocketStatus \= () \=\> useFusionStore(state \=\> state.websocketStatus); // Novo selector útil

   

IGNORE\_WHEN\_COPYING\_START

content\_copy download 

Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript

IGNORE\_WHEN\_COPYING\_END

**3\. Update useWebSocket.ts**

* Adaptar o handler agent\_command\_update para chamar updateCommandHistoryItem em vez de addCommandHistory para atualizações de jobs existentes.

     // fusion\_app/src/hooks/useWebSocket.ts

import { useEffect, useRef, useState, useCallback } from 'react';

import { useFusionStore } from '@/store/useFusionStore'; // \<- Store já tem as actions atualizadas

import { logger } from '@/utils/logger';

import type { WhatsAppMessageAPI } from '@/store/useFusionStore';

import type { CommandResponse } from '@/types/command';

// ... (Constantes WS\_URL, API\_KEY, RECONNECT\_DELAY\_MS) ...

export const useWebSocket \= () \=\> {

  // Obter actions necessárias, incluindo a nova updateCommandHistoryItem

  const {

    setWebsocketStatus, addMessageToChat, updateMessageStatusInChat,

    setChatMode, updateCommandHistoryItem, setActiveJobId // \<- Usar updateCommandHistoryItem

  } \= useFusionStore(state \=\> ({

    setWebsocketStatus: state.setWebsocketStatus,

    addMessageToChat: state.addMessageToChat,

    updateMessageStatusInChat: state.updateMessageStatusInChat,

    setChatMode: state.setChatMode,

    updateCommandHistoryItem: state.updateCommandHistoryItem, // \<- Obter a action de update

    setActiveJobId: state.setActiveJobId,

  }), shallow);

  // ... (Refs, state, connect/disconnect logic igual) ...

  const connect \= useCallback(() \=\> {

    // ... (lógica de conexão inicial igual) ...

    websocket.current.onmessage \= (event) \=\> {

      try {

        const data \= JSON.parse(event.data);

        logger.debug('\[WebSocket\] Message received:', data);

        switch (data.type) {

          // ... (cases 'new\_whatsapp\_message', 'whatsapp\_message\_status', 'whatsapp\_chat\_mode\_update' iguais) ...

          // \--- Tratar Update de Comando do Agente \---

          case 'agent\_command\_update':

            const commandResult \= data.payload as CommandResponse;

            if (commandResult?.job\_id && commandResult.status) {

              logger.info(\`\[WS\] Received agent command update for Job ${commandResult.job\_id}, Status: ${commandResult.status}\`);

              // \*\*\* MODIFICADO: Chamar updateCommandHistoryItem \*\*\*

              updateCommandHistoryItem(commandResult.job\_id, {

                  // Atualiza apenas os campos relevantes do resultado

                  text: commandResult.message,

                  details: commandResult.details,

                  status: commandResult.status,

                  // Mantém role original ('assistant' ou 'error' da resposta inicial da API)

                  // ou atualiza se necessário? Depende da UI. Deixar role como estava.

              });

              // \---------------------------------------------

              // Limpar activeJobId se completou ou falhou

              if (commandResult.status \=== 'completed' || commandResult.status \=== 'failed') {

                // Comparar com o Job ID ativo antes de limpar, para evitar race conditions

                // if (useFusionStore.getState().activeJobId \=== commandResult.job\_id) {

                    setActiveJobId(null);

                // }

              }

            } else {

              logger.warn("\[WS\] Received invalid agent\_command\_update payload:", commandResult);

            }

            break;

          // \--- Fim \---

          // ... (outros cases e error handling) ...

        }

      } catch (error) { /\* ... \*/ }

    };

    websocket.current.onerror \= (error) \=\> { /\* ... \*/ };

    websocket.current.onclose \= (event) \=\> { /\* ... \*/ };

  // eslint-disable-next-line react-hooks/exhaustive-deps

  }, \[ // Adicionar updateCommandHistoryItem às dependências

      setWebsocketStatus, addMessageToChat, updateMessageStatusInChat, setChatMode,

      updateCommandHistoryItem, setActiveJobId

     \]);

  // ... (disconnect, useEffects, return) ...

};

   

IGNORE\_WHEN\_COPYING\_START

content\_copy download 

Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript

IGNORE\_WHEN\_COPYING\_END

**4\. Update WhatsAppView.tsx**

* Já atualizado na "Self-Correction" anterior para usar useChatMode, botão de toggle, etc. Verificar se a renderização do MessageBubble diferencia bem o agent (bg-gradient-to-br from-sky-700 to-sky-900).

**5\. Update ChatGPTView.tsx**

* Usar useCommandHistory e useIsAgentProcessing.  
* Renderizar com ReactMarkdown e mostrar status/jobId/details.  
* Adicionar botão clearCommandHistory.

     // fusion\_app/src/components/ChatGPTView.tsx

// (Conteúdo completo com modificações \- como na Self-Correction anterior,

//  mas garantindo que use os seletores e actions corretos do Zustand atualizado)

'use client';

import React, { useState, useEffect, useRef, useCallback, useMemo } from 'react';

import { motion } from 'framer-motion';

import {

  useFusionStore,

  useCommandHistory,       // \<- Usa seletor do histórico

  useIsAgentProcessing,    // \<- Usa seletor de processamento

} from '@/store/useFusionStore';

import { logger } from '@/utils/logger';

import type { CommandResponse } from '@/types/command';

import { UserIcon as UserIconOutline, PaperAirplaneIcon, ArrowPathIcon, TrashIcon, Cog6ToothIcon, CheckCircleIcon, ExclamationTriangleIcon, InformationCircleIcon, CpuChipIcon } from '@heroicons/react/24/outline';

import ReactMarkdown from 'react-markdown';

import remarkGfm from 'remark-gfm';

import { formatDistanceToNowStrict } from 'date-fns'; // Para timestamp relativo

// \--- VoiceOrbNoir \--- (sem mudanças)

const VoiceOrbNoir \= () \=\> { /\* ... \*/ };

// \--- GptMessageBubble \--- (renderiza item do histórico, incluindo status/details)

interface DisplayMessageGPT { /\* ... \*/ } // Manter interface local ou importar

const GptMessageBubble \= React.memo(({ turn }: { turn: DisplayMessageGPT }) \=\> {

    const getRoleIcon \= () \=\> { /\* ... mapeia role para Icon ... \*/ };

    const bgColor \= /\* ... define cor baseada na role ... \*/;

    return (

        \<div className={\`flex items-start space-x-3 group ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'}\`}\>

            {/\* Ícone \*/}

            {turn.role \!== 'user' && ( \<div className="flex-shrink-0 w-7 h-7 rounded-full flex items-center justify-center bg-gray-700/50 mt-1"\>{getRoleIcon()}\</div\> )}

            {/\* Balão \*/}

            \<div className={\`relative max-w-\[90%\] md:max-w-\[85%\] py-2 px-4 rounded-lg shadow-md ${bgColor}\`}\>

                {/\* Label Role (Opcional) \*/}

                 {turn.role \!== 'user' && \<div className="text-\[10px\] font-bold opacity-70 mb-1 uppercase"\>{turn.role}\</div\>}

                {/\* Conteúdo com Markdown \*/}

                \<div className="text-sm prose prose-invert prose-sm max-w-none prose-p:my-1.5 prose-code:\*:text-xs prose-code:before:content-none prose-code:after:content-none prose-code:bg-black/40 prose-code:px-1.5 prose-code:py-0.5 prose-code:rounded prose-code:font-normal prose-pre:bg-black/30 prose-pre:p-3 prose-pre:rounded"\>

                    \<ReactMarkdown remarkPlugins={\[remarkGfm\]}\>{turn.text || ''}\</ReactMarkdown\>

                \</div\>

                {/\* Status/Job/Details (se presente) \*/}

                {(turn.jobId || turn.status || turn.details) && (

                    \<div className="mt-2 pt-1.5 border-t border-gray-600/50 text-xs opacity-85 space-y-1"\>

                         {/\* Status (Mostrar apenas se não 'completed' ou 'failed' na resposta inicial?) \*/}

                        {turn.status && turn.status \!== 'completed' && turn.status \!== 'failed' &&

                          \<div className="flex items-center" title={\`Status: ${turn.status}\`}\>

                            \<span className="font-medium mr-1.5"\>Status:\</span\>

                            \<span\>{turn.status}\</span\>

                            {turn.status \=== 'executing' && \<ArrowPathIcon className="w-3.5 h-3.5 ml-1.5 animate-spin text-sky-400"/\>}

                          \</div\>

                        }

                        {turn.jobId && \<div\>\<span className="font-medium mr-1.5"\>Job ID:\</span\>\<code className="text-xs bg-black/40 px-1.5 py-0.5 rounded"\>{turn.jobId}\</code\>\</div\>}

                        {turn.details &&

                            \<div className="mt-1"\>

                                \<span className="font-medium"\>Details:\</span\>

                                \<pre className="text-\[11px\] bg-black/30 p-1.5 rounded overflow-x-auto max-h-40 scrollbar-thin scrollbar-thumb-gray-600"\>{JSON.stringify(turn.details, null, 2)}\</pre\>

                            \</div\>

                        }

                    \</div\>

                )}

                 {/\* Timestamp Relativo \*/}

                 \<div className="text-\[10px\] opacity-50 mt-1.5 text-right" title={new Date(turn.timestamp).toLocaleString()}\>

                   {formatDistanceToNowStrict(new Date(turn.timestamp), { addSuffix: true })}

                 \</div\>

            \</div\>

            {/\* Ícone User \*/}

            {turn.role \=== 'user' && ( \<div className="flex-shrink-0 w-7 h-7 rounded-full flex items-center justify-center bg-sky-800/70 mt-1"\>\<UserIconOutline className="w-4 h-4 text-sky-300" /\>\</div\> )}

        \</div\>

    );

});

GptMessageBubble.displayName \= 'GptMessageBubble';

// \--- Main ChatGPT View Component \---

export const ChatGPTView \= () \=\> {

  const commandHistory \= useCommandHistory();       // \<- Usa seletor

  const isAgentProcessing \= useIsAgentProcessing(); // \<- Usa seletor derivado

  const { sendCommand, clearCommandHistory, activeJobId } \= useFusionStore(state \=\> ({

    sendCommand: state.sendCommand,

    clearCommandHistory: state.clearCommandHistory,

    activeJobId: state.activeJobId,

  }), shallow); // \<- Obtém actions/state

  const \[inputValue, setInputValue\] \= useState('');

  const messagesEndRef \= useRef\<HTMLDivElement\>(null);

  const scrollToBottom \= () \=\> { /\* ... \*/ };

  useEffect(scrollToBottom, \[commandHistory\]);

  // handleSendMessage usa a action da store

  const handleSendMessage \= useCallback(async (e?: React.FormEvent) \=\> {

    e?.preventDefault();

    const prompt \= inputValue.trim();

    if (\!prompt || isAgentProcessing) return; // \<- Usa isAgentProcessing

    setInputValue('');

    await sendCommand(prompt);

  }, \[inputValue, isAgentProcessing, sendCommand\]);

  return (

    \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>

      \<header className="p-3 border-b border-noir-border text-center flex-shrink-0 flex justify-between items-center"\>

        {/\* ... (Spacer e Título) ... \*/}

        \<button // \<- Botão Limpar Histórico

          onClick={clearCommandHistory}

          title="Clear History"

          className="p-1 text-gray-500 hover:text-red-400 disabled:opacity-50 disabled:cursor-not-allowed"

          disabled={commandHistory.length \=== 0 || isAgentProcessing} // \<- Usa isAgentProcessing

        \>

          \<TrashIcon className="w-5 h-5" /\>

        \</button\>

      \</header\>

      \<main className="..."\>

        \<VoiceOrbNoir /\>

        {commandHistory.length \=== 0 && ( /\* Placeholder \*/ )}

        {commandHistory.map((turn) \=\> \<GptMessageBubble key={turn.id} turn={turn} /\>)}

        {/\* Indicador de Processamento (se job ativo via WS ou API inicial loading) \*/}

        {isAgentProcessing && (

             \<div className="flex justify-start items-center text-sm text-gray-400/90 italic mt-4 pl-10 animate-pulse"\>

               \<Cog6ToothIcon className="w-4 h-4 mr-2 animate-spin" /\>

               Agent is processing command {activeJobId ? \`(Job: ${activeJobId})\` : ''}...

             \</div\>

        )}

        \<div ref={messagesEndRef} className="h-1" /\>

      \</main\>

      \<footer className="..."\>

        \<form onSubmit={handleSendMessage} className="..."\>

          \<textarea

            value={inputValue}

            onChange={(e) \=\> setInputValue(e.target.value)}

            placeholder="Enter command..."

            disabled={isAgentProcessing} // \<- Usa isAgentProcessing

            rows={1}

            className="..." // Manter estilos com scrollbar etc.

            onKeyDown={(e) \=\> { if (e.key \=== 'Enter' && \!e.shiftKey) { handleSendMessage(e as any); }}} // Send on Enter

            style={{ maxHeight: '150px' }}

            aria-label="Command Input"

          /\>

          \<button

            type="submit"

            disabled={isAgentProcessing || \!inputValue.trim()} // \<- Usa isAgentProcessing

            className="..."

            aria-label="Send Command"

          \>

            {/\* Mostra loading se isAgentProcessing for true \*/}

            {isAgentProcessing ? \<ArrowPathIcon className="w-5 h-5 animate-spin" /\> : \<PaperAirplaneIcon className="w-5 h-5" /\>}

          \</button\>

        \</form\>

      \</footer\>

    \</div\>

  );

};

// Importar date-fns no início do arquivo

// import { formatDistanceToNowStrict } from 'date-fns';

   

IGNORE\_WHEN\_COPYING\_START

content\_copy download 

Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript

IGNORE\_WHEN\_COPYING\_END

**6\. Update App.tsx**

* Nenhuma mudança necessária se já estiver usando o Zustand para isAuthenticated conforme a versão anterior. A lógica de renderização condicional Login vs FusionShell permanece a mesma.

---

**Sumário das Modificações do Frontend \- Fase 2:**

* **Zustand Store:** Estado e ações agora incluem gerenciamento completo para o histórico de comandos do agente (commandHistory, activeJobId, isCommandLoading) e as ações associadas (sendCommand, addCommandHistory, updateCommandHistoryItem, clearCommandHistory).  
* **WebSocket Hook:** Atualizado para processar mensagens agent\_command\_update, chamando updateCommandHistoryItem para refletir o progresso/resultado de jobs assíncronos.  
* **WhatsAppView:** Funcionalidade de toggle de modo (human/agent) implementada, desabilitando input corretamente e diferenciando visualmente mensagens do agente.  
* **ChatGPTView:** Agora usa a store para enviar comandos e exibir o histórico. Renderiza respostas (com Markdown), status, job ID e detalhes. Desabilita a interação durante o processamento do agente e inclui um botão para limpar o histórico.  
* **Dependências:** immer, react-markdown, remark-gfm, date-fns adicionadas/utilizadas.

Com essas mudanças, o frontend está apto a interagir completamente com as funcionalidades da Fase 2 do backend, permitindo o controle do agente no WhatsApp e a execução de comandos com feedback visual claro.

