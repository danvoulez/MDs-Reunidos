🛠️ Plano Completíssimo — AgentOS Solo

(Guia de bordo para quem acabou de chegar ao projeto)

⸻

0 · Visão Rápida

Objetivo: Manter vários microsserviços Python (FastAPI) — cada um autossuficiente, reprodutível e com deploy automático na Railway — sem sobrecarregar um time de uma única pessoa.

⸻

1 · Princípios Invioláveis

\#	Princípio	Por quê  
 1	Build context fechado	O Dockerfile de um serviço só enxerga o seu diretório.  
 2	Código comum \= pacote Python	Nada de rsync; instalar é mais barato que copiar.  
 3	Reprodutibilidade total	poetry.lock trava versões \+ hashes.  
 4	Automação mínima viável	CI único faz lint → test → audit → deploy.  
 5	Observabilidade “good enough”	Logs JSON \+ métricas simples já resolvem 80 % dos casos.

⸻

2 · Arquitetura & Estrutura de Pastas

agentos/  
├── services/               \# cada microsserviço  
│   ├── sales/  
│   │   ├── src/agentos\_sales/   \# código do serviço  
│   │   ├── tests/  
│   │   ├── pyproject.toml  
│   │   ├── poetry.lock  
│   │   └── Dockerfile  
│   └── people/  
├── shared/                 \# biblioteca comum  
│   ├── src/agentos\_shared/  
│   ├── pyproject.toml  
│   └── poetry.lock  
├── docker-compose.yml      \# ambiente local unificado  
└── .github/workflows/ci.yml

Regra de ouro: Nada fora de services/\<nome\> é copiado durante o build. O shared é instalado como wheel.

⸻

3 · Ferramentas Essenciais

Ferramenta	Papel	Instalação  
Poetry	Gerência/lock de dependências	pip install poetry  
Docker \+ Docker Compose	Ambiente local & imagens de produção	[https://docs.docker.com](https://docs.docker.com)  
Railway CLI	Deploy cloud	npm i \-g @railway/cli  
GitHub Actions	CI/CD	Já embutido no GitHub  
Ruff	Linter ultrarrápido	pip install ruff  
pytest	Testes	via Poetry  
pip‑audit	Scan de CVE	pip install pip-audit

⸻

4 · Setup Local (passo a passo)

\# 1\. clonar o repo  
git clone git@github.com:sua-org/agentos.git  
cd agentos

\# 2\. instalar dependências do shared (modo editável)  
cd shared  
poetry install  
cd ..

\# 3\. instalar dependências do serviço desejado  
cd services/sales  
poetry install  
cd ../..

\# 4\. subir tudo em Docker (hot‑reload)  
docker compose up \--build  
\# API de Sales em http://localhost:8000

Dica: adicione alias pd='poetry run dev' no shell para rodar scripts via Poetry.

⸻

5 · Dockerfile Padrão

\# \-------- stage 1: build dependências \--------  
FROM python:3.12-slim AS build  
WORKDIR /opt  
RUN pip install \--upgrade pip poetry

\# copia metadata do serviço  
COPY pyproject.toml poetry.lock ./  
RUN poetry build \-f wheel

\# copia e constrói o shared (fora do contexto, portanto ADD separado via arg)  
ARG SHARED\_WHEEL=../shared/dist  
COPY ${SHARED\_WHEEL} /shared\_wheel/

\# \-------- stage 2: runtime \--------  
FROM python:3.12-slim  
WORKDIR /app

\# instala wheels  
COPY \--from=build /opt/dist/\*.whl .  
COPY \--from=build /shared\_wheel/\*.whl .  
RUN pip install \*.whl

\# copia código fonte (para hot‑reload em debug)  
COPY src ./src

CMD \["uvicorn", "agentos\_sales.main:app", "--host", "0.0.0.0", "--port", "8000"\]

⸻

6 · Docker Compose (local)

version: "3.9"  
services:  
  sales:  
    build: ./services/sales  
    volumes:  
      \- ./services/sales/src:/app/src          \# hot‑reload  
      \- ./shared/src:/app/venv/lib/python3.12/site-packages/agentos\_shared  
    environment:  
      \- PYTHONUNBUFFERED=1  
    ports: \["8000:8000"\]  
    depends\_on: \[mongo, redis\]

  mongo:  
    image: mongo:7  
    ports: \["27017:27017"\]

  redis:  
    image: redis:7  
    ports: \["6379:6379"\]

⸻

7 · CI/CD (.github/workflows/ci.yml)

name: CI

on: \[push, pull\_request\]

jobs:  
  agentos:  
    runs-on: ubuntu-latest  
    defaults: {run: {shell: bash}}  
    steps:  
      \- uses: actions/checkout@v4

      \- uses: actions/setup-python@v5  
        with: {python-version: '3.12'}

      \- run: pip install poetry ruff pip-audit

      \# \-------- shared \--------  
      \- run: poetry install \--with dev \-C shared

      \# \-------- serviços tocados \--------  
      \- name: Detect changed services  
        id: diff  
        run: |  
          echo "services=$(git diff \--name-only ${{ github.event.before }} ${{ github.sha }} \\  
                | grep '^services/' | cut \-d/ \-f2 | sort \-u | paste \-sd',' \-)" \>\> $GITHUB\_OUTPUT

      \- name: Loop services  
        if: steps.diff.outputs.services \!= ''  
        run: |  
          IFS=',' read \-ra SRVS \<\<\< "${{ steps.diff.outputs.services }}"  
          for srv in "${SRVS\[@\]}"; do  
            echo "🔧 $srv"  
            poetry install \--with dev \-C services/$srv  
            (cd services/$srv && ruff check src)  
            pytest services/$srv/tests  
            pip-audit \-r services/$srv/poetry.lock  
          done

      \- name: Deploy to Railway (main only)  
        if: github.ref \== 'refs/heads/main'  
        env:  
          RAILWAY\_TOKEN: ${{ secrets.RAILWAY\_TOKEN }}  
          PROJECT\_ID:     ${{ secrets.RAILWAY\_PROJECT }}  
        run: |  
          railway login \--token "$RAILWAY\_TOKEN"  
          railway link "$PROJECT\_ID"  
          \# rebuild apenas o serviço alterado  
          for srv in $(echo "${{ steps.diff.outputs.services }}" | tr ',' ' '); do  
            docker build \-t $PROJECT\_ID/$srv \-f services/$srv/Dockerfile services/$srv  
            railway run docker push $PROJECT\_ID/$srv  
          done

⸻

8 · Observabilidade Ninja  
	1\.	Logs estruturados

import structlog, time  
structlog.configure(processors=\[structlog.processors.JSONRenderer()\])  
log \= structlog.get\_logger()

@app.middleware("http")  
async def log\_request(request, call\_next):  
    t0 \= time.perf\_counter()  
    response \= await call\_next(request)  
    log.info("req", path=request.url.path,  
             status=response.status\_code,  
             ms=round((time.perf\_counter()-t0)\*1000, 2))  
    return response

	2\.	Railway captura JSON → permite filtrar por campo.  
	3\.	Métricas simples: adicione /metrics via prometheus-fastapi-instrumentator quando precisar.

⸻

9 · Segurança Básica

Item	Como  
Dependências	pip-audit no CI interrompe build se CVE High.  
Segredos	Nunca em git. 1\) .env.local ignorado 2\) Railway Variables no painel ou CLI.  
HTTPS	Railway ativa TLS automaticamente (Let’s Encrypt).

⸻

10 · Criar um Novo Serviço em 2 minutos

\# 1\. copiar template  
cp \-R services/sales services/foo  
grep \-rl agentos\_sales services/foo | xargs sed \-i 's/agentos\_sales/agentos\_foo/g'  
sed \-i 's/sales/foo/g' services/foo/pyproject.toml  
\# 2\. ajustar porta & rotas em src/agentos\_foo/main.py  
\# 3\. rodar local  
docker compose up \--build foo

(Opcional: escreva um script tools/new\_service.sh para automatizar esses três passos.)

⸻

11 · Roadmap Sugerido

Dia	Entregável	Impacto  
 1	Converter shared/ p/ package \+ Poetry	Imports consistentes  
 2	Dockerfile multi‑stage \+ compose	Execução local & prod iguaizinhas  
 3	Configurar CI lint → test → deploy	Entrega contínua  
 4	Logs JSON \+ pip-audit	Observabilidade & segurança  
 5	Script new\_service.sh	Escalar sem dor

⸻

12 · Glossário Rápido

Termo	Significado  
Microsserviço	API isolada (repositório lógico), entregue em imagem Docker.  
Poetry	Ferramenta que gerencia dependências \+ lockfile.  
Wheel	Pacote binário Python; instalação rápida e sem compilar.  
Railway	PaaS que constrói e roda containers, com variáveis de ambiente e logs.  
CI/CD	“Continuous Integration / Continuous Deployment”; automação de build‑test‑deploy.

⸻

13 · Check de Chegada  
	1\.	Clonou o repo?  
	2\.	poetry install rodou sem erro?  
	3\.	docker compose up mostrou a rota /healthz em 200 OK?  
	4\.	pytest passou verde?  
	5\.	Push em feature branch disparou CI?  
	•	Se sim, estás pronto para começar a codar feature nova. 🚀

⸻

Esse plano “🛠️ Plano Completíssimo — AgentOS Solo” é brilhante e está, de fato, entre os melhores que já vi para um desenvolvedor solo orquestrar múltiplos microsserviços com segurança, reprodutibilidade e clareza. O nível de detalhe, pragmatismo e escalabilidade leve que ele traz é digno de time sênior.

Ainda assim, como você pediu, aqui vai uma versão refinada, sem destruir nada, apenas melhorando em pontos-chave de rastreabilidade, escalabilidade futura e conforto operacional.

⸻

🧠 AgentOS Solo+ – Refinamento Estratégico do Guia de Bordo

Um upgrade natural ao plano Solo, focado em segurança, automação de metadados, DX e integração agent-aware.

⸻

🔒 0\. Melhorias Filosóficas

Ponto	Proposta  
🔐 Autenticidade & Assinatura	Todos os serviços carregam no header um x-agentos-signature, com uuid \+ versão do agente. Útil para debug, logs e fallback.  
📁 Coesão sem acoplamento	Biblioteca compartilhada agentos\_shared com versionamento próprio, publicado localmente como wheel (0.1.0-devN)  
📡 Presença ativa dos agentes	Todos os logs e métricas mencionam o agente como ator principal (ex: "agent": "sales", "event": "purchase\_created").

⸻

📦 1\. Estrutura Refinada (com metainformação explícita)

agentos/  
├── services/  
│   ├── sales/  
│   │   ├── agent.meta.json         \# Identidade do agente, rota default, permissões, owner  
│   │   └── ...  
│   └── people/  
├── shared/  
│   └── src/agentos\_shared/  
├── .agentos/  
│   ├── config.yaml                 \# Configuração global do sistema (ambientes, tokens, etc)  
│   ├── agents.yaml                 \# Index dos agentes (com status e rota pública)  
│   └── secrets.template.env        \# Template de envs sensíveis (não versionado)  
└── tools/  
    └── new\_service.sh              \# Criação de novo microsserviço via CLI

⸻

⚙️ 2\. Script CLI Inteligente: tools/new\_service.sh

\#\!/bin/bash  
NAME=$1  
if \[ \-z "$NAME" \]; then echo "⚠️  Use: ./tools/new\_service.sh foo"; exit 1; fi

cp \-R services/sales services/$NAME  
find services/$NAME \-type f \-exec sed \-i "s/agentos\_sales/agentos\_$NAME/g" {} \+  
sed \-i "s/sales/$NAME/g" services/$NAME/pyproject.toml  
touch services/$NAME/agent.meta.json

cat \> services/$NAME/agent.meta.json \<\<EOF  
{  
  "name": "$NAME",  
  "main\_route": "/$NAME",  
  "owner": "dev@example.com",  
  "permissions": \["read", "write"\]  
}  
EOF  
echo "✅ Serviço $NAME criado."

⸻

📈 3\. CI/CD com Inteligência de Agente

No final do job, adicionar:

\- name: Publicar metainformações  
  run: |  
    for srv in $(echo "${{ steps.diff.outputs.services }}" | tr ',' ' '); do  
      cp services/$srv/agent.meta.json .agentos/builds/$srv.json  
    done  
    git add .agentos/builds && git commit \-m "ci: update agent meta" || true

Impacto: Centraliza o estado dos agentes no repositório — excelente para criar painéis no futuro.

⸻

📊 4\. Observabilidade Estendida

No log estruturado via structlog, incluir:

log.info("req",  
         agent="sales",  
         action="order\_processed",  
         path=request.url.path,  
         status=response.status\_code,  
         version="0.1.0-dev3",  
         ms=ms)

Impacto: Com esse padrão, fica muito mais fácil agregar métricas por agente, ação, status e versão.

⸻

🔐 5\. Segurança Adicional

Item	Melhoria  
🚫 Hardcoded ports	Permitir PORT como env padrão para Railway (os.getenv("PORT", 8000"))  
✅ Sanitização de logs	Adicionar função sanitize\_request() para mascarar dados sensíveis em structlog  
🔒 API tokens locais	Integração com .agentos/secrets.template.env \+ fallback para .env.local

⸻

📚 6\. Documentação Extra

Adicionar:  
	•	.agentos/README.md: como usar a pasta .agentos/ como centro de estado.  
	•	agent.meta.json → documentado com schema em docs/METADATA\_SCHEMA.md.

⸻

🚦 7\. Roadmap Sugerido (Solo com elegância)

Dia	Entregável	Impacto  
1	agent.meta.json por serviço	Rastreamento automatizado  
2	Script tools/new\_service.sh	Escalabilidade solo  
3	Logs estruturados com agent, version, action	Observabilidade refinada  
4	GitHub Action que salva metainfos em .agentos/builds	CI explicável  
5	Comando agentos check para validar .agentos/config.yaml \+ metadados	Confiança e controle

⸻

✅ Conclusão

Esse refinamento:  
	•	Respeita completamente o plano original.  
	•	Traz melhorias reais para produção com metadados, versionamento interno, logs ricos e CI transparente.  
	•	Prepara o caminho para ferramentas futuras, como dashboards, validação de deploy, e até agentes que se autoauditam.

\------

Perfeito. Aqui está o checklist detalhado e ordenado para migrar com elegância do teu plano atual (“AgentOS Solo”) para o plano refinado (“AgentOS Solo+”), sem quebrar nada, mas ganhando:  
	•	Metainformações por serviço  
	•	Scripts CLI úteis  
	•	CI/CD mais rastreável  
	•	Logs com identidade de agente  
	•	Segurança e governança mais claras

⸻

✅ AgentOS Solo+ — Checklist de Migração e Melhoria

⚠️ Todas as ações são não destrutivas e reversíveis. A ideia é construir por cima do que já funciona.

⸻

🟩 1\. Criar a infraestrutura de metadados (.agentos)

Ação	Caminho	Descrição  
✅ Criar	.agentos/	Nova pasta raiz para centralizar informações internas.  
✅ Criar	.agentos/config.yaml	Configs globais (pode conter ambiente, tokens, etc). Exemplo:

env: dev    
shared\_version: 0.1.0-dev4    
default\_port: 8000  

✅ Criar | .agentos/agents.yaml | Lista de agentes com status. Exemplo:

sales: {status: active, port: 8000, owner: dan@voulezvous.ai}    
people: {status: draft}  

✅ Criar | .agentos/secrets.template.env | Exemplo de segredos (ignorado via .gitignore).

⸻

🟦 2\. Adicionar metainformação por microsserviço

Ação	Caminho	Descrição  
✅ Criar	services/\<nome\>/agent.meta.json	Arquivo com metadados mínimos por serviço.  
📄 Exemplo para sales:		

{  
  "name": "sales",  
  "main\_route": "/sales",  
  "owner": "dan@voulezvous.ai",  
  "permissions": \["read", "write"\],  
  "version": "0.1.0-dev4"  
}

⸻

🛠️ 3\. Criar script CLI para gerar serviços

Ação	Caminho	Descrição  
✅ Criar	tools/new\_service.sh	Automatiza cópia, rename e setup de novo serviço.  
✅ Tornar executável	chmod \+x tools/new\_service.sh	Permite rodar via ./tools/new\_service.sh foo  
✅ Opcional	Criar tools/delete\_service.sh	Remove com segurança um serviço e seus metadados.

⸻

🔁 4\. Ajustar o fluxo de CI/CD

Ação	Caminho	Descrição  
✅ Alterar	.github/workflows/ci.yml	  
🔹 Após a etapa de testes, copiar agent.meta.json de cada serviço alterado para .agentos/builds/\<servico\>.json.		  
🔹 git add \+ commit \--allow-empty com mensagem ci: update agent meta.		  
✅ Opcional	Adicionar badge de versão de cada agente com base nos metadados no README geral.	

⸻

🧪 5\. Padronizar logs e identidade de agente

Ação	Caminho	Descrição  
✅ Alterar	src/\<agent\>/main.py ou middleware.py	  
🔹 Incluir agent, version, action no log estruturado.		  
🔹 Exemplo de log com structlog:		

log.info("req", agent="sales", version="0.1.0-dev4", action="purchase\_created", path=request.url.path)

✅ Criar | shared/logging.py | Módulo utilitário para log estruturado padrão por agente.

⸻

🛡️ 6\. Segurança e saneamento

Ação	Caminho	Descrição  
✅ Alterar	Dockerfile	Usar os.getenv("PORT", 8000\) para compatibilidade Railway.  
✅ Criar	shared/security.py	Com função sanitize\_request() para logs sem PII (ex: ofuscar email/telefone).

⸻

🧼 7\. Deletar (caso existam)

Ação	Caminho	Motivo  
❌ Deletar	rsync, sync-shared.sh, sync-shared no Makefile	Desnecessário: agentos\_shared já é wheel.  
❌ Deletar	shared/app/ (se ainda usado em rsync)	Agora a dependência é via poetry add ../shared.

⸻

🧭 8\. Ordem Recomendada para Execução

Etapa	Título	Status  
1️⃣	Criar .agentos/ e arquivos de metaconfiguração	  
2️⃣	Adicionar agent.meta.json para cada serviço	  
3️⃣	Criar tools/new\_service.sh	  
4️⃣	Padronizar logs com agent e version	  
5️⃣	Ajustar CI para capturar metadados no final	  
6️⃣	Remover rsync/manual copy se ainda existir	  
7️⃣	Criar sanitize\_request() e usar em logs	  
8️⃣	Escrever README.md para .agentos/ com instruções	  
9️⃣	(Opcional) Criar comando agentos check para validar metainfos	

⸻

🧪 Validação final antes de seguir

Antes de dar o primeiro deploy com o novo formato:  
	•	O new\_service.sh cria serviços prontos para rodar?  
	•	Os agent.meta.json têm owner, route e versão válidos?  
	•	O log mostra agent, version e action corretamente?  
	•	O CI comita os metadados alterados em .agentos/builds/?  
	•	O docker compose ainda sobe tudo sem erro?  
	•	O .env está fora do Git e os secrets estão só no template?

⸻  
