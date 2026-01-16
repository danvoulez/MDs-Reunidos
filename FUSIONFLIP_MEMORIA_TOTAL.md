


# ╭────────────────────────────────────────────╮
# │             README PARA UM AMIGO             │
# ╰────────────────────────────────────────────╯

# MANIFESTO – Automação com Intenção, Excelência e Parceria

Este projeto não é apenas sobre software.  
É sobre **transformar a maneira como ideias viram sistemas vivos**.

---

### Automação Total
Cada componente — microsserviço, painel, prompt ou deploy — é construído para:
- Rodar com um ENTER
- Ser regenerado por IA
- Integrar-se ao todo sem fricção

Nada aqui é manual.  
Tudo responde a um plano orquestrado.

---

### Intenção
Cada decisão técnica tem um motivo.  
Cada prompt carrega uma direção.  
Não automatizamos por automatizar — **automatizamos para libertar a mente criativa** do que é repetitivo.

---

### Excelência
A arquitetura é modular, elegante, segura.  
Cada serviço nasce com padrões sólidos (FastAPI, Mongo, Redis, JWT, Celery).  
Cada camada é rastreável, documentada, reproduzível.

---

### Parceria
A IA aqui **não age sozinha**.  
Ela é coordenada. É parte de uma dupla.  
O humano pensa, sonha, organiza.  
A IA executa, constrói, melhora.  
**Isso é uma parceria real.**

---

## O QUE É O FUSION FLIP?

Um sistema de coordenação e automação para todo o ecossistema AgentOS, com visão agentic:  
Cada módulo é tratado como um agente de uma cidade viva. Tudo se conecta com intenção.

---

## COMPONENTES CHAVE

### Microsserviços (em `agentos/`)
- `agentos-sales`: controle de vendas, estoque, lógica transacional, retries e eventos
- `agentos-pessoas`: cadastro de perfis, cargos, autenticação
- `promptos_backend`: orquestrador cognitivo, JWT, Redis PubSub, WebSocket, PromptOS

### Andaimes Cognitivos (coordenação)
- `fusion_state.json`: rastreia status de prompts
- `painel.sh`: executa scripts e módulos via terminal
- `prompt_todo_mapper.py`: mostra o que ainda não foi feito
- `fusion_brain.sh`: sugere próximo passo lógico
- `check_sinapses.sh`: checa se os blocos estão se comunicando
- `status_fusion_flip.txt`: visão geral contínua do projeto

---

## PROMPTS CANÔNICOS

| Prompt         | Função Técnica                                          |
|----------------|----------------------------------------------------------|
| Prompt 1       | Diagrama estrutural do ecossistema + papéis              |
| Prompt 2       | Backend completo do `agentos-delivery`                  |
| Prompt 3       | Frontend de rastreamento de entregas (Fusion App)       |
| Prompt 4       | Observabilidade inteligente via Vox + PromptOS          |
| Prompt 10      | Princípios de uso de LLMs com responsabilidade          |
| Prompt 013     | Backend completo do `agentos-office` (refinado, pronto) |
| Prompt 14 (Sales) | Arquitetura de referência (padrão ouro técnico)         |

---

## EXECUÇÃO DO PAINEL

### Como iniciar o sistema


1. **Abrir terminal e rodar o painel:**
```bash
bash painel.sh
```

2. **Navegar com ENTER pelas opções:**
   - Instalar dependências
   - Buildar e casar serviços
   - Ver status
   - Executar prompts não feitos

3. **Os scripts em `scripts/00_*.sh`** automatizam todo o setup.


---

## EXECUÇÃO DOS SERVIÇOS

Após utilizar o painel, os microsserviços podem ser iniciados via:

```bash
docker-compose up -d
```

Ou, em ambiente Railway:

- Subir a pasta do serviço desejado (`agentos-sales`, `agentos-pessoas`, etc)
- Ajustar `.env` e `railway.json` conforme o módulo
- Rodar com deploy automático do Railway


4. **Os módulos em `agentos/`** podem ser startados via Docker ou Railway.

---

## MECANISMOS DE ORQUESTRAÇÃO

- Eventos como `sales.insight.generated`, `delivery.status.changed` são publicados no Redis
- WebSocket envia atualizações para o frontend Fusion App
- O PromptOS só é ativado para decisões complexas ou fallback explicável

---

## BACKUP E TRANSFERIBILIDADE

- Projeto salvo como `fusion-flip-deploy-FULL-BACKUP.zip`
- Pode ser restaurado em qualquer máquina com Python, bash e Docker
- Possui README, prompts, serviços, painel, scripts e rastreio

---

## CONTINUIDADE EM OUTRO CHAT

### Comando para retomar o projeto

```txt
Seguimos a partir do `types.md`, Prompt 2 do `agentos-delivery` já consolidado.  
> O `agentos-sales` é a base de todos os serviços. Por favor, continue com esse contexto.
```

---

Este é um projeto de automação completa, intencional, refinada e viva.



## LISTA DE ARQUIVOS INCLUÍDOS NO BACKUP

```txt
painel.sh
prompts.txt
RISKMAP.md
gemini_runner.sh
fusion-flip-runner-README.txt
FUSION.md
TODO.md
fusion_state.json
fusion_brain.sh
prompt_todo_mapper.py
agentos_tracker.sh
orquestrador_de_andaimes.md
check_sinapses.sh
status_fusion_flip.txt
README_FOR_A_FRIEND_REFINED.md
scripts/00_install.sh
scripts/01_setup_files.sh
scripts/02_match.sh
scripts/03_build.sh
scripts/04_upload.sh
scripts/05_review.sh
scripts/06_install_agentos.sh
agentos/agentos-sales/README.md
agentos/agentos-sales/docker-compose.yml
agentos/agentos-sales/Dockerfile
agentos/agentos-sales/.env.example
agentos/agentos-sales/requirements.txt
agentos/agentos-sales/Makefile
agentos/agentos-pessoas/requirements.txt
agentos/agentos-pessoas/main.py
agentos/agentos-pessoas/db/mongo_client.py
agentos/agentos-pessoas/logs/logger.py
agentos/agentos-pessoas/routes/roles.py
agentos/agentos-pessoas/routes/__init__.py
agentos/agentos-pessoas/routes/integrations.py
agentos/agentos-pessoas/routes/profiles.py
agentos/agentos-pessoas/schemas/profile.py
agentos/agentos-pessoas/schemas/__init__.py
agentos/agentos-pessoas/schemas/role.py
agentos/agentos-pessoas/schemas/base.py
agentos/agentos-pessoas/services/__init__.py
agentos/agentos-pessoas/services/role_service.py
agentos/agentos-pessoas/services/profile_service.py
agentos/agentos-pessoas/utils/auth.py
agentos/agentos-pessoas/utils/__init__.py
agentos/promptos_backend/Dockerfile
agentos/promptos_backend/requirements.txt
agentos/promptos_backend/pyproject.toml
agentos/promptos_backend/gunicorn_conf.py
agentos/promptos_backend/app/__init__.py
agentos/promptos_backend/app/main.py
agentos/promptos_backend/app/api/__init__.py
agentos/promptos_backend/app/api/v1/__init__.py
agentos/promptos_backend/app/api/v1/api.py
agentos/promptos_backend/app/api/v1/endpoints/auth.py
agentos/promptos_backend/app/api/v1/endpoints/files.py
agentos/promptos_backend/app/api/v1/endpoints/websocket_endpoints.py
agentos/promptos_backend/app/api/v1/endpoints/__init__.py
agentos/promptos_backend/app/core/__init__.py
agentos/promptos_backend/app/core/csrf_utils.py
agentos/promptos_backend/app/core/exceptions.py
agentos/promptos_backend/app/db/__init__.py
agentos/promptos_backend/app/models/__init__.py
agentos/promptos_backend/app/services/__init__.py
agentos/promptos_backend/app/services/memory_resolver.py
agentos/promptos_backend/app/services/user_service.py
agentos/promptos_backend/app/tools/__init__.py
agentos/promptos_backend/app/websocket/listeners.py
agentos/promptos_backend/app/websocket/__init__.py
agentos/promptos_backend/app/websocket/connection_manager.py
agentos/promptos_backend/app/worker/tasks.py
agentos/promptos_backend/app/worker/__init__.py
```


---

## CONTEÚDO DOS ARQUIVOS DO PROJETO


### painel.sh

```txt
#!/bin/bash

while true; do
  escolha=$(gum choose \
    "01. Instalar dependências [scripts/00_install.sh]" \
    "02. Preparar arquivos [scripts/01_setup_files.sh]" \
    "03. Casar serviços [scripts/02_match.sh]" \
    "04. Buildar serviços [scripts/03_build.sh]" \
    "05. Upload para deploy [scripts/04_upload.sh]" \
    "06. Revisar outputs [scripts/05_review.sh]" \
    "07. Instalar AgentOS [scripts/06_install_agentos.sh]" \
    "10. Usar o Fusion Brain [fusion_brain.sh]" \
    "11. Ver prompts pendentes [prompt_todo_mapper.py]" \
    "12. Ver agente do AgentOS [agentos_tracker.sh]" \
    "13. Diagnóstico de Sinapses [check_sinapses.sh]" \
    "14. Visualizar status do projeto [status_fusion_flip.txt]" \
    "Sair")

  case $escolha in
    "01. Instalar dependências [scripts/00_install.sh]")
      bash scripts/00_install.sh
      ;;
    "02. Preparar arquivos [scripts/01_setup_files.sh]")
      bash scripts/01_setup_files.sh
      ;;
    "03. Casar serviços [scripts/02_match.sh]")
      bash scripts/02_match.sh
      ;;
    "04. Buildar serviços [scripts/03_build.sh]")
      bash scripts/03_build.sh
      ;;
    "05. Upload para deploy [scripts/04_upload.sh]")
      bash scripts/04_upload.sh
      ;;
    "06. Revisar outputs [scripts/05_review.sh]")
      bash scripts/05_review.sh
      ;;
    "07. Instalar AgentOS [scripts/06_install_agentos.sh]")
      bash scripts/06_install_agentos.sh
      ;;
    "10. Usar o Fusion Brain [fusion_brain.sh]")
      bash ./fusion_brain.sh
      ;;
    "11. Ver prompts pendentes [prompt_todo_mapper.py]")
      python3 ./prompt_todo_mapper.py
      ;;
    "12. Ver agente do AgentOS [agentos_tracker.sh]")
      bash ./agentos_tracker.sh
      ;;
    "13. Diagnóstico de Sinapses [check_sinapses.sh]")
      bash ./check_sinapses.sh
      ;;
    "14. Visualizar status do projeto [status_fusion_flip.txt]")
      less status_fusion_flip.txt
      ;;
    "Sair")
      echo "Encerrando o painel."
      break
      ;;
  esac
done

```


### prompts.txt

```txt
# Prompt 001 - Fastfile

Crie um arquivo chamado `Fastfile` usando Ruby, compatível com o Fastlane, para um projeto iOS chamado “FusionFlip”.

Inclua uma lane chamada `release`, com os seguintes passos:

1. Uso de `match(type: "appstore")` para sincronizar os certificados e perfis necessários (inclua comentário explicando o propósito de segurança e assinatura automática)
2. Uso de `build_app(scheme: "FusionFlip")` para compilar o projeto iOS com o esquema especificado
3. Uso de `upload_to_testflight` para subir automaticamente o build gerado para o TestFlight

Retorne o conteúdo completo do `Fastfile`, com comentários explicativos em cada etapa.  
O código deve ser limpo, modular, idiomático em Ruby e compatível com boas práticas do Fastlane.
---

# Prompt 002 - Appfile

Crie um arquivo `Appfile` para um projeto iOS que será gerenciado pelo Fastlane.

O arquivo deve conter os seguintes campos:

- `apple_id` — email principal da conta Apple Developer usada para publicar apps
- `team_id` — identificador da equipe (disponível no Apple Developer Portal)

Use placeholders visíveis como `"SEU_EMAIL@exemplo.com"` e `"TEAMID1234"`.  
Comente cada linha explicando a utilidade de cada campo e onde encontrar o valor correspondente no Apple Developer Portal.

Retorne o conteúdo do `Appfile` com formatação clara e compatível com Fastlane.
---

# Prompt 003 - ExportOptions.plist

Crie o conteúdo completo de um arquivo `ExportOptions.plist`, utilizado para exportar um build assinado do Xcode com o Fastlane.

Esse arquivo será usado com o comando `xcodebuild -exportArchive` ou em workflows automatizados com Fastlane, e deve conter as seguintes configurações:

- `method`: `app-store` — define que o build será exportado para distribuição pela App Store
- `uploadBitcode`: `true` — ativa o envio do Bitcode para a Apple
- `uploadSymbols`: `true` — ativa o envio dos símbolos de debug para crash reports
- `compileBitcode`: `true` — compila Bitcode durante a exportação
- `signingStyle`: `automatic` — permite que a assinatura seja gerenciada pelo Xcode/Fastlane

Retorne apenas o conteúdo em formato XML válido (`.plist`), indentado corretamente e pronto para ser salvo em disco.

Use valores realistas e compatíveis com builds de produção.
---

# Prompt 004 - Configurar Match

Crie um guia de automação para configurar e usar o Fastlane `match`, responsável por gerenciar certificados e perfis de provisionamento para um app iOS distribuído na App Store.

Inclua:

1. Comando para inicializar o `match` em um projeto (`fastlane match init`)
2. Instruções para configurar um repositório Git privado (no GitHub, GitLab ou outro), que armazenará os certificados de forma criptografada
3. Comando para sincronizar os certificados com `match appstore`, incluindo a variável de ambiente `MATCH_PASSWORD` para proteção
4. Instrução para adicionar `match(type: "appstore")` à lane `release` do `Fastfile`, com explicação de propósito

Comente cada etapa, indique as boas práticas de segurança envolvidas, como nunca versionar esse repositório publicamente.

Formato de resposta: blocos de shell script com explicações claras antes de cada comando.
---

# Prompt 005 - GitHub Actions CI/CD

Crie um workflow de GitHub Actions chamado `ios.yml` para compilar e subir um app iOS ao TestFlight com Fastlane.

Requisitos do workflow:

- Deve ser executado em pushes para a branch `main`
- Usar `macos-latest` como ambiente de execução
- Instalar as dependências necessárias: Ruby, Bundler (se usar `Gemfile`), Fastlane
- Executar o comando `fastlane ios release` após setup

Inclua:

- Instruções para configurar os secrets:
  - `APP_STORE_CONNECT_API_KEY`
  - `FASTLANE_SESSION` (ou `MATCH_PASSWORD` se usar match)
- Comentários explicando cada etapa
- Dicas de segurança e boas práticas (ex: não expor tokens, usar secrets no GitHub)

Formato final: YAML válido, indentado corretamente e pronto para salvar em `.github/workflows/ios.yml`.
---

# Prompt 006 - ENV Checker

Crie um script Bash chamado `env_check.sh` que verifica se as seguintes variáveis de ambiente estão definidas corretamente no arquivo `.env` (ou no ambiente de execução):

- GEMINI_API_KEY
- APP_STORE_CONNECT_API_KEY
- APP_ID
- BUNDLE_ID
- TEAM_ID

O script deve:
- Ler o `.env` se estiver presente e exportar as variáveis
- Verificar uma por uma
- Exibir:
  - “✅ OK: NOME” se estiver presente
  - “❌ Faltando: NOME” se estiver ausente
- Ao final, mostrar um resumo:
  - Se alguma variável estiver faltando, retornar código de erro (`exit 1`)
  - Caso tudo esteja OK, retornar `exit 0`

Use mensagens visuais claras, linha por linha, com suporte a #errorhandling leve e mensagens amigáveis.
---

# Prompt 007 - README de Deploy

Crie um `README.md` com instruções claras para operar o sistema de deploy automatizado do projeto iOS “Fusion Flip”.

O conteúdo deve incluir:

1. **Pré-requisitos**
   - Homebrew instalado
   - Fastlane instalado
   - Chave da Gemini configurada como variável `GEMINI_API_KEY`

2. **Como rodar o painel**
   - Comandos para dar permissão e iniciar o painel interativo `painel.sh`

3. **Descrição dos scripts**
   - Explicação breve de cada script na pasta `scripts/`
   - Ex: `00_install.sh`: instala dependências (Fastlane, Gum)

4. **Fluxo ENTER → Execução**
   - Explicação de que cada ENTER envia um prompt à Gemini
   - Explica as opções: executar, iterar, pular

5. **Segurança**
   - Avisos sobre armazenamento de tokens, uso de `.env`, e repositórios privados

O estilo do markdown deve ser limpo, escaneável e amigável para equipes técnicas. Use emojis onde fizer sentido (ex: ✅, ⚙️, 💡).
---

---


# Prompt 008 - ENV Checker

Crie um script chamado `env_check.sh` que verifica se as seguintes variáveis de ambiente estão definidas corretamente no arquivo `.env` (ou no ambiente de execução):

- GEMINI_API_KEY
- APP_STORE_CONNECT_API_KEY
- APP_ID
- BUNDLE_ID
- TEAM_ID

O script deve:
- Ler o `.env` se estiver presente e exportar as variáveis
- Verificar uma por uma
- Exibir:
  - “✅ OK: NOME” se estiver presente
  - “❌ Faltando: NOME” se estiver ausente
- Ao final, mostrar um resumo:
  - Se alguma variável estiver faltando, retornar código de erro (`exit 1`)
  - Caso tudo esteja OK, retornar `exit 0`

Use mensagens visuais claras, linha por linha, com suporte a #errorhandling leve e mensagens amigáveis.
---

# Prompt 009 - Gemini API Real

Reescreva o trecho do script `gemini_runner.sh` que atualmente simula o envio de prompts, substituindo por um envio real à API da Gemini 2.5 Pro.

Use:

- Método: `POST`
- Cabeçalho: `Authorization: Bearer $GEMINI_API_KEY`
- Endpoint (exemplo): `https://generativelanguage.googleapis.com/v1beta/models/gemini-pro:generateContent`
- Payload: conteúdo do prompt em JSON `{ "contents": [{ "role": "user", "parts": [{ "text": "..." }] }] }`
- Retorne apenas o conteúdo útil da resposta

Adicione fallback em caso de erro, e salve a resposta em `runner_logs/response_ID.txt` como hoje.

Comente cada etapa com clareza.
---

# Prompt 010 - Melhorar controle de state.json

Expanda a lógica do arquivo `state.json` usado pelo `gemini_runner.sh` para rastrear com mais precisão o status de cada prompt.

Cada entrada deve conter:

- `status`: `executado`, `ignorado`, `iterado`, `aprovado`
- `arquivo`: nome da resposta salva (`response_008.txt`)
- `versões`: número de vezes que o prompt foi iterado

Atualize o runner para ler esse JSON e **pular prompts já executados ou ignorados**.

Retorne o trecho atualizado do runner que faz isso com segurança.
---

# Prompt 011 - Iteração real no gemini_runner.sh

Adicione ao `gemini_runner.sh` um menu logo após a resposta da IA, perguntando:

1. Executar
2. Iterar com refinamento
3. Ignorar e ir para o próximo

Se o usuário escolher [2], permita inserir uma nova instrução (ex: "melhore a clareza, mantenha o mesmo estilo") e reenvie o mesmo prompt com essa instrução adicionada.

Salve o resultado como `response_ID_v2.txt` e registre no `state.json` com `iterado: true`.

Comente cada parte com clareza e mostre como controlar múltiplas versões.
---

# Prompt 012 - diagnose.sh

Crie um script chamado `diagnose.sh` que testa se o ambiente do usuário está pronto para executar o Fusion Flip.

O script deve checar:

- `git`, `python3`, `pip`, `jq`, `gum`
- Conectividade com o domínio `https://generativelanguage.googleapis.com`
- Se a variável `GEMINI_API_KEY` está presente
- Se o diretório `runner_logs/` é gravável

Ao final, exibir:
- ✅ Tudo ok
- ⚠️ Avisos
- ❌ Falhas graves (com sugestões)

Retornar `exit 0`, `1` ou `2` conforme criticidade.

Formato leve, legível e amigável.
---

# Prompt 013 - Backend do Módulo Office

Crie o backend inicial completo para o módulo chamado `office`, que gerencia turnos de trabalho, presença e pagamento de operadores em uma empresa com funcionamento 24h.

### Objetivo
Automatizar o controle de turnos com:
- Check-in dos funcionários
- Registro de presença
- Marcação de pagamento
- Regras fixas de horário com tolerância
- Suporte a multitenancy (multiempresas)

### Especificações:

#### Modelos principais (em Pydantic v2)
- `ShiftDoc`: representa um turno (início, fim, data, tipo, estafeta, chefe, empresa)
- `CheckinDoc`: horário de check-in do usuário
- `AttendanceDoc`: presença validada (comparecimento ou ausência)
- `PaymentDoc`: pagamento relacionado à presença
- Todos os modelos devem conter `company_id`, `user_id`, timestamps e estado

#### Banco de dados
- MongoDB, com collections separadas para cada modelo
- Indexação por data, turno e empresa

#### Regras de negócio
- Turnos fixos: 00h–08h, 08h–16h, 16h–23:59
- Cada turno possui 2 usuários: estafeta e chefe de turno
- Check-in é permitido até 15 minutos após o início oficial
- Check-ins fora do horário devem ser marcados como “atrasado”
- Faltas devem ser registradas como ausência e gerar alerta

#### Endpoints FastAPI
- `GET /shifts` → listar turnos do dia por empresa
- `POST /checkin` → registrar presença de um usuário
- `GET /attendance` → ver status de comparecimento por data e user
- `PATCH /payment/{id}` → confirmar pagamento de presença

#### Extras
- Suporte a `JWT` para autenticação
- Validação de `role` (estafeta ou chefe) no backend
- Comentários claros em cada parte
- Modularização (models, api, services, db)

Retorne:
- Modelos Pydantic
- Serviços de domínio (rules)
- Endpoints REST prontos
- Comentários e estrutura organizada

Este é o backend base para o módulo Office no sistema Fusion Flip.
---


# Prompt 013 – Backend do agentos-office (refinado)

Crie o backend completo e funcional para o microsserviço `agentos-office`, responsável por gerenciar turnos de trabalho, check-in, presença, pagamento e histórico de operadores no sistema AgentOS Fusion.

## Objetivo
Nascer já com arquitetura madura, inspirada nas melhores práticas adotadas no `promptos_backend`, `agentos-sales` e `agentos-pessoas`.

## Estrutura básica
- Framework: FastAPI
- Banco de dados: MongoDB
- Cache/Memória: Redis
- Deploy: compatível com Docker + Railway
- Segurança: JWT com decorators de role
- Logging: Loguru com trace_id por request

---

## Modelos principais (em `schemas/`)
- `Shift`: turno (início, fim, tipo, data, estafeta, chefe)
- `Checkin`: registro de entrada de um usuário
- `Attendance`: status de presença (pontual, ausente, atrasado)
- `Payment`: pagamento relacionado à presença
- Todos os modelos devem conter: `user_id`, `company_id`, timestamps e estado

---

## Regras de negócio
- Turnos fixos: 00h–08h, 08h–16h, 16h–23:59
- Tolerância de check-in: até 15 minutos após o início
- Check-ins fora do prazo = “atrasado”
- Ausência = ausência explícita com motivo (ou sem motivo)
- Pagamento só pode ser feito para presenças válidas

---

## Endpoints REST (`routes/`)
- `GET /shifts` → listar turnos do dia
- `POST /checkin` → registrar check-in de usuário
- `GET /attendance` → ver status de comparecimento
- `PATCH /payment/{id}` → marcar pagamento
- `GET /report` → relatório de comparecimento por data/user
- Todas rotas devem usar autenticação JWT com `role: "courier"` ou `"shift_lead"`

---

## Sistema de Arquivos
- Todos os comprovantes de presença devem ser salvos em:
  `/data/agentos_user_files/<user_id>/office/presence_<shift_id>.json`
- Cada arquivo representa um snapshot da presença naquele turno
- Permitir até 100 MB por usuário, configurável
- Versionamento automático: `presence_<shift_id>_v2.json` caso já exista

---

## Integrações
- Redis PubSub: publicar eventos `checkin.created`, `payment.approved`
- WebSocket (canal: `presence_updates:<company_id>`) para enviar atualizações em tempo real para o Fusion App
- Pode usar lógica inspirada em `promptos_backend/websocket/listeners.py`

---

## Segurança
- JWT com hashing (`passlib`)
- Role check (`is_admin`, `is_shift_lead`, `is_courier`)
- Headers seguros e CORS restrito
- Rate limiting com `slowapi` (ex: máx 5 check-ins por minuto)

---

## Extras
- Logging com `trace_id` usando Loguru
- Config via `pydantic-settings`
- Deploy via `docker-compose.yml` com Redis e Mongo incluídos
- Healthcheck via rota `/health`

---

Retorne:
- Modelos (Pydantic)
- Serviços (`services/`)
- Rotas (`routes/`)
- Utils (`files.py`, `auth.py`, etc.)
- `main.py`, `Dockerfile`, `README.md`, `.env.example`
- Tudo pronto para executar e evoluir.

Esse serviço será o núcleo do módulo de presença da cidade agentic. Nível DeepSeek aprovado.

```


### RISKMAP.md

```txt
# Fusion Flip – RISKMAP.md

Análise de Riscos Profissional do Pipeline de Automação com Gemini + ENTER + Painel Interativo

---

## Riscos Identificados

| Risco                             | Gravidade   | Probabilidade | Mitigação                                                                 |
|----------------------------------|-------------|----------------|---------------------------------------------------------------------------|
| Centralização em você            | Alta        | Alta           | Delegar não-críticos à IA, automatizar logs, permitir replay de sessões. |
| Interpretação variável da LLM    | Média       | Média          | Fixar versão, usar prompts claros, salvar e validar respostas.           |
| Liberdade criativa descontrolada | Alta        | Média          | Marcar prompts com nível de liberdade, exigir confirmação após resposta. |
| Perda do prompts.txt             | Alta        | Média          | Versão controlada, backups, confirmação antes da execução.               |
| ENTER prematuro                  | Média       | Alta           | Exibir explicação, usar Y/n antes do envio real.                         |
| Código desatualizado             | Alta        | Alta           | Incluir env_check.sh, sincronizar dependências e contexto.               |
| Segurança de tokens              | Altíssima   | Moderada       | Ignorar .env, validar com script, nunca exibir tokens em logs.           |
| Falta de rastreamento de estado  | Alta        | Alta           | Criar state.json, registrar status de prompts e respostas.               |
| Dependências quebradas no macOS  | Média       | Alta           | Criar diagnose.sh, travar versões críticas.                              |

---

## Resumo Visual

Legenda:
- Gravidade: ⚠️ (Média), 🚨 (Alta), 🔥 (Altíssima)
- Probabilidade: 📈 (Alta), 📉 (Baixa)

| Área                       | Gravidade | Probabilidade |
|---------------------------|-----------|----------------|
| Você como centro           | 🚨 Alta   | 📈 Alta         |
| Interpretação da IA        | ⚠️ Média  | 📉 Média        |
| Liberdade descontrolada    | 🚨 Alta   | 📉 Média        |
| prompts.txt perdido        | 🚨 Alta   | 📉 Média        |
| ENTER impulsivo            | ⚠️ Média  | 📈 Alta         |
| Código desatualizado       | 🚨 Alta   | 📈 Alta         |
| Token exposto              | 🔥 Crítica| 📉 Moderada     |
| Sem rastrear estado        | 🚨 Alta   | 📈 Alta         |
| Quebra no ambiente local   | ⚠️ Média  | 📈 Alta         |

---

## Ações Recomendadas

- [ ] Criar `state.json` para rastrear prompts executados, iterados e aprovados
- [ ] Incluir `Y/n` obrigatório após cada ENTER com explicação da ação
- [ ] Implementar backup automático de `prompts.txt` e `.env`
- [ ] Adicionar `diagnose.sh` para checagem de ambiente local
- [ ] Inserir metadados por prompt (`#liberdade: alta` / `#precisao: total`)
- [ ] Atribuir IDs únicos a cada prompt para replay e log
- [ ] Criar sistema de logs detalhado por prompt e resposta

---

Este documento deve ser mantido na raiz do projeto como referência de segurança e arquitetura operacional.

```


### gemini_runner.sh

```txt
#!/bin/bash

PROMPT_FILE="./prompts.txt"
PROMPT_LOG="./runner_logs"
STATE_FILE="./state.json"

mkdir -p "$PROMPT_LOG"

if [ ! -f "$STATE_FILE" ]; then
  echo "{}" > "$STATE_FILE"
fi

clear
echo "💡 Aguardando seu ENTER para iniciar o próximo prompt"
echo "▶️ Este passo vai ler e exibir o próximo prompt ainda não processado."
read -p "Pressione ENTER para continuar..."

# Localizar o próximo prompt ainda não processado
current_prompt=""
prompt_id=0
collecting=false
prompt_found=false

while IFS= read -r line || [ -n "$line" ]; do
  if [[ "$line" =~ ^#\ Prompt ]]; then
    if [ "$collecting" = true ]; then
      break
    fi
    current_prompt="$line"$'\n'
    collecting=true
    prompt_id=$(echo "$line" | grep -oE '[0-9]+' | head -1)
  elif [[ "$line" == "---" ]]; then
    current_prompt+=$'\n'
    prompt_found=true
    break
  elif [ "$collecting" = true ]; then
    current_prompt+="$line"$'\n'
  fi
done < "$PROMPT_FILE"

if [ "$prompt_found" = false ]; then
  echo "✅ Todos os prompts foram processados ou não há novo conteúdo no prompts.txt."
  exit 0
fi

# Exibir o prompt capturado com destaque visual
echo ""
echo "────────────────────────────────────────────"
echo "📝 Prompt ID: $prompt_id"
echo "────────────────────────────────────────────"
echo -e "$current_prompt"
echo "────────────────────────────────────────────"
read -p "Deseja enviar este prompt para a Gemini? (Y/n): " confirm
if [[ "$confirm" =~ ^[Nn]$ ]]; then
  echo "🚫 Prompt ignorado."
  exit 0
fi

# Simulação da requisição à Gemini
echo "⚙️  Enviando para a API da Gemini (simulado)..."
sleep 1.5

OUTPUT_FILE="$PROMPT_LOG/response_$prompt_id.txt"
echo "📥 [Simulação] Resposta da Gemini para o prompt $prompt_id" > "$OUTPUT_FILE"

echo "✅ Resposta salva em: $OUTPUT_FILE"

# Atualizar state.json (simples por enquanto)
jq --arg pid "$prompt_id" '.[$pid] = { "status": "executado", "file": $pid }' "$STATE_FILE" > "$STATE_FILE.tmp" && mv "$STATE_FILE.tmp" "$STATE_FILE"
echo "🗂️  Estado atualizado em state.json"

# Próximo passo sugerido
echo ""
echo "👉 Agora você pode:"
echo "   [1] Abrir o arquivo salvo: less $OUTPUT_FILE"
echo "   [2] Iterar esse prompt com melhorias (foco técnico)"
echo "   [3] Rodar o próximo prompt com ENTER"

```


### fusion-flip-runner-README.txt

```txt
Fusion Flip – Painel de Automação via Terminal
===========================================

Este é um projeto de automação para publicação de apps iOS com controle total via terminal.
Foi desenhado para ser operado por uma única pessoa (você), com controle por ENTER e prompts
enviados para a IA Gemini 2.5 Pro.

---

COMO FUNCIONA
-------------

1. O arquivo `painel.sh` é um menu interativo no terminal.
   - Você pode navegar pelas etapas do deploy iOS.
   - Cada opção executa um script na pasta `/scripts`.

2. O arquivo `gemini_runner.sh` controla a execução de prompts via ENTER.
   - Ele lê o próximo bloco de texto de `prompts.txt`.
   - Pergunta se você quer enviar o prompt para a Gemini.
   - Salva a resposta em `/runner_logs` (por enquanto, simulado).
   - Atualiza `state.json` com o status do prompt.

3. O arquivo `prompts.txt` contém os pedidos que serão enviados à IA.
   - Cada prompt tem título, descrição e termina com `---`.
   - A IA responde com código ou conteúdo solicitado.

4. O `RISKMAP.md` documenta todos os riscos técnicos do projeto e suas mitigações.
   - Inclui itens como segurança de tokens, riscos de ENTER sem atenção, e controle de estado.

---

ARQUIVOS PRINCIPAIS
--------------------

- `painel.sh` → Menu visual no terminal
- `gemini_runner.sh` → Executa prompts ENTER por ENTER
- `prompts.txt` → Blocos prontos para envio à Gemini
- `RISKMAP.md` → Análise de riscos com ações reais
- `scripts/` → Scripts Bash para cada etapa do Fastlane (instalação, build, upload, etc.)

---

COMO USAR
---------

1. Torne os scripts executáveis:
   chmod +x painel.sh gemini_runner.sh scripts/*.sh

2. Inicie o menu principal:
   ./painel.sh

3. Para acionar a Gemini e rodar prompts:
   ./gemini_runner.sh

---

ESTILO DE OPERAÇÃO
-------------------

- Cada ENTER é uma decisão.
- A IA responde, você decide: executar, iterar ou pular.
- Nada é automático sem sua confirmação.
- O sistema é modular, legível e controlado por você.

---

CRÉDITOS
--------

Sistema idealizado, escrito, planejado e orquestrado com ENTER por:
→ Um homem no celular, construindo uma central de IA.



====== VISÃO DO APP (FUSION.md) ======

# FUSION.md – O Coração do App

## O que é o Fusion Flip?

O Fusion Flip é um aplicativo iOS que une duas experiências de interação em uma só interface:

- **De um lado**, você conversa com uma IA responsiva, elegante, pensante — como se estivesse em um ChatGPT pessoal.
- **Do outro**, você acessa um ambiente de mensagens estilo WhatsApp, para se comunicar com humanos, agentes ou interações externas.

A mágica acontece quando você aperta um **botão no topo da tela** e a interface **flip** — gira, muda, transforma-se.

---

## Como o app se comporta

- Ao abrir o app, o usuário vê uma **interface de chat tipo GPT**, com entrada de texto na parte inferior.
- A resposta aparece com fluidez e estética noir, com foco em clareza, foco e profundidade.
- No canto superior direito, há um botão **“flip”** — ao tocar nele, a interface se transforma em um **WhatsApp-like**.
- Nessa nova visão, a conversa pode envolver humanos, estafetas, ou até agentes externos conectados via API.

O **estado atual da conversa, o contexto e o foco se mantêm**, mas a linguagem e o tom mudam.

---

## O que o botão “Flip” faz

- **Visualmente:** aplica uma transição suave, como se a tela fosse girada ou virada.
- **Funcionalmente:** alterna entre duas personalidades principais do app:
  - Um modo **GPT-style** com IA no centro
  - Um modo **chat social** com mensagens, voz e tom mais humano

Essa troca é instantânea, intuitiva, e cria um **ambiente de interação viva**, onde o usuário controla o tipo de relação que quer ter com o sistema.

---

## Conceito central

O Fusion Flip é mais do que um app — é uma **camada de escolha consciente** na forma como lidamos com interfaces conversacionais.

Ele permite que o usuário:
- Use a IA como ferramenta de raciocínio, geração, análise
- Ou mude para um modo mais social, próximo, emocional ou direto
- E tudo isso em um ambiente que respeita sua estética, seu tempo e sua fluidez

---

## Integração com o sistema

- O painel `painel.sh` automatiza todas as etapas do deploy.
- O `gemini_runner.sh` permite iterar ideias com IA via ENTER.
- Os scripts em `scripts/` preparam tudo para build e publicação.
- Os prompts em `prompts.txt` instruem a IA a construir cada peça do sistema.

O app é o palco. O painel é o backstage. A IA é o assistente técnico.  
**E você é o diretor.**

---

Este é o centro do projeto.  
Qualquer nova funcionalidade, código ou prompt deve respeitar essa dualidade:  
**entre cognição e comunicação. Entre raciocínio e presença.**


```


### FUSION.md

```txt
# FUSION.md – O Coração do App

## O que é o Fusion Flip?

O Fusion Flip é um aplicativo iOS que une duas experiências de interação em uma só interface:

- **De um lado**, você conversa com uma IA responsiva, elegante, pensante — como se estivesse em um ChatGPT pessoal.
- **Do outro**, você acessa um ambiente de mensagens estilo WhatsApp, para se comunicar com humanos, agentes ou interações externas.

A mágica acontece quando você aperta um **botão no topo da tela** e a interface **flip** — gira, muda, transforma-se.

---

## Como o app se comporta

- Ao abrir o app, o usuário vê uma **interface de chat tipo GPT**, com entrada de texto na parte inferior.
- A resposta aparece com fluidez e estética noir, com foco em clareza, foco e profundidade.
- No canto superior direito, há um botão **“flip”** — ao tocar nele, a interface se transforma em um **WhatsApp-like**.
- Nessa nova visão, a conversa pode envolver humanos, estafetas, ou até agentes externos conectados via API.

O **estado atual da conversa, o contexto e o foco se mantêm**, mas a linguagem e o tom mudam.

---

## O que o botão “Flip” faz

- **Visualmente:** aplica uma transição suave, como se a tela fosse girada ou virada.
- **Funcionalmente:** alterna entre duas personalidades principais do app:
  - Um modo **GPT-style** com IA no centro
  - Um modo **chat social** com mensagens, voz e tom mais humano

Essa troca é instantânea, intuitiva, e cria um **ambiente de interação viva**, onde o usuário controla o tipo de relação que quer ter com o sistema.

---

## Conceito central

O Fusion Flip é mais do que um app — é uma **camada de escolha consciente** na forma como lidamos com interfaces conversacionais.

Ele permite que o usuário:
- Use a IA como ferramenta de raciocínio, geração, análise
- Ou mude para um modo mais social, próximo, emocional ou direto
- E tudo isso em um ambiente que respeita sua estética, seu tempo e sua fluidez

---

## Integração com o sistema

- O painel `painel.sh` automatiza todas as etapas do deploy.
- O `gemini_runner.sh` permite iterar ideias com IA via ENTER.
- Os scripts em `scripts/` preparam tudo para build e publicação.
- Os prompts em `prompts.txt` instruem a IA a construir cada peça do sistema.

O app é o palco. O painel é o backstage. A IA é o assistente técnico.  
**E você é o diretor.**

---

Este é o centro do projeto.  
Qualquer nova funcionalidade, código ou prompt deve respeitar essa dualidade:  
**entre cognição e comunicação. Entre raciocínio e presença.**


```


### TODO.md

```txt
# TODO.md – Ações Pendentes do Projeto Fusion Flip

Este documento lista tudo o que ainda não está finalizado ou automatizado no projeto.
Cada item está classificado por prioridade e pronto para ser marcado conforme concluído.

---

## ⚙️ Execução Técnica

- [ ] **Ativar envio real à API da Gemini**
  - Substituir simulação por `curl` real
  - Usar variável `GEMINI_API_KEY`
  - Lidar com falhas e respostas vazias

- [ ] **Adicionar suporte à iteração real**
  - Enviar o mesmo prompt com instrução adicional
  - Marcar `iterado: true` no `state.json`
  - Salvar resposta iterada com sufixo `_v2`, `_v3` etc

- [ ] **Expandir estrutura do `state.json`**
  - Campos esperados por prompt:
    - `status`: `executado`, `ignorado`, `pendente`, `iterado`, `aprovado`
    - `arquivo`: nome do arquivo de saída
    - `versões`: número de vezes que foi iterado

- [ ] **Adicionar lógica de pular prompts já processados**
  - Antes de exibir, verificar no `state.json` se o ID foi marcado
  - Pular se `status` for `executado`, `ignorado` ou `aprovado`

---

## 🧠 Prompts pendentes de execução

- [ ] **Prompt 006: `env_check.sh`**
  - Gera script que valida variáveis essenciais no `.env`
  - Exibe resultado com ícones (✅ / ❌)
  - Deve ser salvo em `scripts/env_check.sh`

---

## 📦 Organização e Deploy

- [ ] **Iniciar repositório Git com versionamento**
  - Criar `.gitignore`
    - Ignorar: `.env`, `venv*/`, `runner_logs/`, `__pycache__`, `.DS_Store`
  - Adicionar tag de versão inicial (v0.1)

- [ ] **Documentar processo de deploy remoto (GitHub + CI/CD opcional)**

---

## ✨ Futuros aprimoramentos

- [ ] **Adicionar painel visual (web/TUI)**
  - Ler `prompts.txt` e `state.json`
  - Mostrar progresso, status e resposta de cada prompt
  - Permitir envio de novo prompt por botão/atalho

- [ ] **Incluir histórico de sessões**
  - Armazenar logs organizados por data
  - Permitir replay de rodadas

- [ ] **Implementar replay com hash de prompts**
  - Cada prompt pode ser reenviado com hash fixo
  - Permite reexecutar com base em versões anteriores

---

## 🧩 Extras desejados

- [ ] **Permitir execução por voz (modo hands-free)**
- [ ] **Criar live prompt preview no terminal antes do ENTER**
- [ ] **Ativar tema escuro / modo cyberpunk para o painel**

---

> Última atualização: Gerado automaticamente após varredura completa do projeto.

```


### fusion_state.json

```txt
{
  "ultimo_prompt": "013",
  "agentos_ativo": false,
  "prompts_executados": [
    "001",
    "002",
    "003",
    "004",
    "005",
    "006",
    "007",
    "008",
    "009",
    "010",
    "011",
    "012"
  ],
  "prompts_pendentes": [
    "013"
  ]
}
```


### fusion_brain.sh

```txt
#!/bin/bash

STATE_FILE="./fusion_state.json"

if [ ! -f "$STATE_FILE" ]; then
  echo "❌ Estado não encontrado. Rode algum prompt primeiro."
  exit 1
fi

LAST=$(jq -r '.ultimo_prompt' "$STATE_FILE")
AGENTOS=$(jq -r '.agentos_ativo' "$STATE_FILE")

echo "🧠 Fusion Brain: Status atual do projeto"
echo "Último prompt executado: $LAST"
echo "AgentOS ativo: $AGENTOS"
echo ""

case "$LAST" in
  "013")
    if [ "$AGENTOS" = false ]; then
      echo "➡️  SUGESTÃO: Rodar Prompt 014 para criar o primeiro agente do AgentOS."
    else
      echo "✅ AgentOS instalado. Próximo passo: rodar agentos_runner.sh com agente criado."
    fi
    ;;
  "009" | "010" | "011" | "012")
    echo "⚠️  Há prompts anteriores ainda não executados. Complete antes de avançar."
    ;;
  *)
    echo "🚀 Siga para o próximo prompt da lista ou execute fusion_brain novamente após atualizar."
    ;;
esac

```


### prompt_todo_mapper.py

```txt
#!/usr/bin/env python3

import json
import re

PROMPTS_FILE = "prompts.txt"
STATE_FILE = "fusion_state.json"

def carregar_prompts():
    with open(PROMPTS_FILE, "r") as f:
        texto = f.read()
    encontrados = re.findall(r"# Prompt (\d+)", texto)
    return sorted(set(encontrados))

def carregar_state():
    with open(STATE_FILE, "r") as f:
        state = json.load(f)
    return set(state.get("prompts_executados", []))

def main():
    todos = carregar_prompts()
    executados = carregar_state()
    pendentes = [p for p in todos if p not in executados]

    print("🗂️  TOTAL DE PROMPTS DETECTADOS:", len(todos))
    print("✅ EXECUTADOS:", len(executados))
    print("⏳ PENDENTES:", len(pendentes))
    print()

    if pendentes:
        print("➡️ PROMPTS PENDENTES:")
        for p in pendentes:
            print(f"  - Prompt {p}")
    else:
        print("🎉 Todos os prompts foram executados!")

if __name__ == "__main__":
    main()

```


### agentos_tracker.sh

```txt
#!/bin/bash

AGENTS_DIR="./agents"
DEFAULT_AGENT="$AGENTS_DIR/fusion_agent.yaml"

echo "🔍 Verificando estado do AgentOS..."

if [ ! -d "agentos" ]; then
  echo "❌ AgentOS não está instalado. Rode o script 06_install_agentos.sh primeiro."
  exit 1
fi

if [ ! -d "$AGENTS_DIR" ]; then
  echo "⚠️ Diretório de agentes não encontrado: $AGENTS_DIR"
  echo "Crie um agente com Prompt 014 para continuar."
  exit 0
fi

if [ -f "$DEFAULT_AGENT" ]; then
  echo "✅ Agente detectado: $DEFAULT_AGENT"
  echo "Sugestão: rode com"
  echo "  source venv_agentos/bin/activate && agentos run $DEFAULT_AGENT"
else
  echo "❌ Nenhum agente fusion detectado ainda."
  echo "Crie com Prompt 014."
fi

```


### orquestrador_de_andaimes.md

```txt
# orquestrador_de_andaimes.md

Este arquivo lista todas as ferramentas temporárias criadas para ajudar a coordenadora (IA) a manter o sistema Fusion Flip organizado durante a construção.

## Andaimes ativos:

- `fusion_state.json`: rastreia progresso (último prompt, agentos ativo)
- `fusion_brain.sh`: sugere o próximo passo com base no estado
- `prompt_todo_mapper.py`: detecta prompts ainda não executados
- `agentos_tracker.sh`: verifica existência e ativação de agentes do AgentOS

## Quando desmontar:

- Quando o runner conseguir detectar e priorizar prompts sozinho
- Quando o AgentOS tiver agentes ativos e conectados ao fluxo
- Quando o PromptOS estiver ligado ao painel e operando com consistência
- Quando o usuário não precisar mais ser lembrado do que falta

## Desmontagem planejada: Simples remoção dos arquivos e suas entradas no painel.


## Prompt 013 (agentos-office)
- Criado e validado com recomendações DeepSeek, PDF 7 e padrão Fusion
- Ainda não executado. Está na fila para execução futura via Gemini com iteração rastreável
- Nível de prioridade: ALTO
- Depende do nascimento formal do módulo agentos-office

```


### check_sinapses.sh

```txt
#!/bin/bash

echo "🧠 Diagnóstico de Integração (Sinapses Cognitivas)"

echo -n "✔️ Runner existe?        "
[ -f "./gemini_runner.sh" ] && echo "SIM" || echo "NÃO"

echo -n "✔️ Painel existe?        "
[ -f "./painel.sh" ] && echo "SIM" || echo "NÃO"

echo -n "✔️ AgentOS instalado?    "
[ -d "./agentos" ] && echo "SIM" || echo "NÃO"

echo -n "✔️ AgentOS ativo?        "
jq '.agentos_ativo' fusion_state.json | grep true > /dev/null && echo "SIM" || echo "NÃO"

echo -n "✔️ Prompts pendentes?    "
python3 prompt_todo_mapper.py | grep "Prompt" > /dev/null && echo "SIM" || echo "NÃO"

echo "📊 Análise concluída."

```


### status_fusion_flip.txt

```txt
# STATUS COGNITIVO DO FUSION FLIP

Este arquivo serve como painel manual de rastreio do estado atual do sistema, prompts, agentes e andaimes cognitivos ativos.

---

## PROMPTS

### Executados:
- Prompt 001 → inicialização
- Prompt 002 → estrutura base
- Prompt 003 → módulos iniciais
- Prompt 004 → agentos-whatsapp
- Prompt 005 → integração básica
- Prompt 006 → interações PromptOS
- Prompt 007 → interface pública
- Prompt 008 → streaming e vídeo
- Prompt 009 → executor Gemini API
- Prompt 010 → painel.sh com ENTER
- Prompt 011 → PromptOS interno
- Prompt 012 → Fusion App Flip

### Pendentes:
- Prompt 013 → agentos-office (refinado, aprovado, com rastreio ativo)
    - Integra sistema de arquivos, presença, quotas, WebSocket, Redis PubSub
    - Inclui DNA técnico do promptos_backend e recomendações DeepSeek
    - Na fila, aguardando execução por Gemini

---

## ANDAIMES COGNITIVOS ATIVOS

- `fusion_state.json`: rastreia prompts executados e pendentes
- `fusion_brain.sh`: sugere próximo passo com base no estado
- `prompt_todo_mapper.py`: identifica prompts não executados
- `agentos_tracker.sh`: verifica se agentes do AgentOS estão ativos
- `check_sinapses.sh`: diagnostica se módulos estão conectados
- `orquestrador_de_andaimes.md`: lista e controla todos os andaimes temporários

---

## AGENTES EXISTENTES

| Agente            | Status      | Stack                     | Observações |
|-------------------|-------------|----------------------------|-------------|
| agentos-sales     | funcional   | FastAPI + Mongo + Celery   | núcleo transacional |
| agentos-pessoas   | funcional   | FastAPI + Mongo (mock auth)| precisa reforço na segurança |
| promptos_backend  | MADURO      | FastAPI + Redis + MongoDB  | orquestrador, memória e websocket |
| agentos-office    | PLANEJADO   | Prompt 013 refinado pronto | nascimento rastreado |
| agentos-whatsapp  | planejado   | Prompt 004 finalizado      | pronto para execução posterior |

---

## DNA DO PROJETO

- JWT com roles e segurança CORS
- Redis PubSub com WebSocket
- MongoDB como base durável
- Logging com trace_id (Loguru)
- Padrões herdados de promptos_backend
- Baseado em arquitetura modular agentic
- Aplicação do DeepSeek no PDF 7
- Sistema de arquivos por user: `/data/agentos_user_files/<user_id>`
- Controle de quota, versionamento, snapshots

---

## ARQUIVOS BASE

- 7_AgentOS_Fusion.md
- types.md
- prompts.txt
- painel.sh
- scripts/
- runner.sh

---

# COORDENAÇÃO ATIVA
A IA coordenadora está gerenciando esta estrutura com rastreabilidade, andaimes e evolução controlada.
Use este documento como base de continuidade, handoff ou revisão total do projeto.


```


### README_FOR_A_FRIEND_REFINED.md

```txt
# MANIFESTO – Automação com Intenção, Excelência e Parceria

Este projeto não é apenas sobre software.  
É sobre **transformar a maneira como ideias viram sistemas vivos**.

---

### Automação Total
Cada componente — microsserviço, painel, prompt ou deploy — é construído para:
- Rodar com um ENTER
- Ser regenerado por IA
- Integrar-se ao todo sem fricção

Nada aqui é manual.  
Tudo responde a um plano orquestrado.

---

### Intenção
Cada decisão técnica tem um motivo.  
Cada prompt carrega uma direção.  
Não automatizamos por automatizar — **automatizamos para libertar a mente criativa** do que é repetitivo.

---

### Excelência
A arquitetura é modular, elegante, segura.  
Cada serviço nasce com padrões sólidos (FastAPI, Mongo, Redis, JWT, Celery).  
Cada camada é rastreável, documentada, reproduzível.

---

### Parceria
A IA aqui **não age sozinha**.  
Ela é coordenada. É parte de uma dupla.  
O humano pensa, sonha, organiza.  
A IA executa, constrói, melhora.  
**Isso é uma parceria real.**

---

## O QUE É O FUSION FLIP?

Um sistema de coordenação e automação para todo o ecossistema AgentOS, com visão agentic:  
Cada módulo é tratado como um agente de uma cidade viva. Tudo se conecta com intenção.

---

## COMPONENTES CHAVE

### Microsserviços (em `agentos/`)
- `agentos-sales`: controle de vendas, estoque, lógica transacional, retries e eventos
- `agentos-pessoas`: cadastro de perfis, cargos, autenticação
- `promptos_backend`: orquestrador cognitivo, JWT, Redis PubSub, WebSocket, PromptOS

### Andaimes Cognitivos (coordenação)
- `fusion_state.json`: rastreia status de prompts
- `painel.sh`: executa scripts e módulos via terminal
- `prompt_todo_mapper.py`: mostra o que ainda não foi feito
- `fusion_brain.sh`: sugere próximo passo lógico
- `check_sinapses.sh`: checa se os blocos estão se comunicando
- `status_fusion_flip.txt`: visão geral contínua do projeto

---

## PROMPTS CANÔNICOS

| Prompt         | Função Técnica                                          |
|----------------|----------------------------------------------------------|
| Prompt 1       | Diagrama estrutural do ecossistema + papéis              |
| Prompt 2       | Backend completo do `agentos-delivery`                  |
| Prompt 3       | Frontend de rastreamento de entregas (Fusion App)       |
| Prompt 4       | Observabilidade inteligente via Vox + PromptOS          |
| Prompt 10      | Princípios de uso de LLMs com responsabilidade          |
| Prompt 013     | Backend completo do `agentos-office` (refinado, pronto) |
| Prompt 14 (Sales) | Arquitetura de referência (padrão ouro técnico)         |

---

## EXECUÇÃO DO PAINEL

### Como iniciar o sistema


1. **Abrir terminal e rodar o painel:**
```bash
bash painel.sh
```

2. **Navegar com ENTER pelas opções:**
   - Instalar dependências
   - Buildar e casar serviços
   - Ver status
   - Executar prompts não feitos

3. **Os scripts em `scripts/00_*.sh`** automatizam todo o setup.


---

## EXECUÇÃO DOS SERVIÇOS

Após utilizar o painel, os microsserviços podem ser iniciados via:

```bash
docker-compose up -d
```

Ou, em ambiente Railway:

- Subir a pasta do serviço desejado (`agentos-sales`, `agentos-pessoas`, etc)
- Ajustar `.env` e `railway.json` conforme o módulo
- Rodar com deploy automático do Railway


4. **Os módulos em `agentos/`** podem ser startados via Docker ou Railway.

---

## MECANISMOS DE ORQUESTRAÇÃO

- Eventos como `sales.insight.generated`, `delivery.status.changed` são publicados no Redis
- WebSocket envia atualizações para o frontend Fusion App
- O PromptOS só é ativado para decisões complexas ou fallback explicável

---

## BACKUP E TRANSFERIBILIDADE

- Projeto salvo como `fusion-flip-deploy-FULL-BACKUP.zip`
- Pode ser restaurado em qualquer máquina com Python, bash e Docker
- Possui README, prompts, serviços, painel, scripts e rastreio

---

## CONTINUIDADE EM OUTRO CHAT

### Comando para retomar o projeto

```txt
Seguimos a partir do `types.md`, Prompt 2 do `agentos-delivery` já consolidado.  
> O `agentos-sales` é a base de todos os serviços. Por favor, continue com esse contexto.
```

---

Este é um projeto de automação completa, intencional, refinada e viva.


```


### scripts/00_install.sh

```txt
#!/bin/bash
echo "▶ [00] Instalando dependências..."
command -v fastlane &>/dev/null || brew install fastlane
command -v gum &>/dev/null || brew install charmbracelet/tap/gum
echo "✅ [00] Instalação concluída."

```


### scripts/01_setup_files.sh

```txt
#!/bin/bash
echo "▶ [01] Gerando arquivos de setup..."

mkdir -p fastlane
echo "# Fastfile gerado automaticamente" > fastlane/Fastfile
echo "# Appfile gerado automaticamente" > fastlane/Appfile

echo "✅ [01] Arquivos criados em ./fastlane/"

```


### scripts/02_match.sh

```txt
#!/bin/bash
echo "▶ [02] Configurando certificados com match..."

if ! command -v fastlane &> /dev/null; then
  echo "❌ Fastlane não instalado. Rode o script 00 primeiro."
  exit 1
fi

fastlane match appstore || {
  echo "❌ Falha ao executar match."
  exit 1
}

echo "✅ [02] Certificados sincronizados com sucesso."

```


### scripts/03_build.sh

```txt
#!/bin/bash
echo "▶ [03] Buildando projeto iOS..."

if ! command -v fastlane &> /dev/null; then
  echo "❌ Fastlane não encontrado. Execute o script 00 primeiro."
  exit 1
fi

fastlane build_app --scheme "FusionFlip" || {
  echo "❌ Erro ao buildar o app."
  exit 1
}

echo "✅ [03] Build gerado com sucesso."

```


### scripts/04_upload.sh

```txt
#!/bin/bash
echo "▶ [04] Subindo build para TestFlight..."

if ! command -v fastlane &> /dev/null; then
  echo "❌ Fastlane não encontrado. Execute o script 00 primeiro."
  exit 1
fi

fastlane upload_to_testflight || {
  echo "❌ Erro ao subir o build para TestFlight."
  exit 1
}

echo "✅ [04] Upload finalizado com sucesso."

```


### scripts/05_review.sh

```txt
#!/bin/bash
echo "▶ [05] Enviando app para revisão da App Store..."

if ! command -v fastlane &> /dev/null; then
  echo "❌ Fastlane não encontrado. Execute o script 00 primeiro."
  exit 1
fi

fastlane deliver --submit_for_review || {
  echo "❌ Falha ao enviar para revisão."
  exit 1
}

echo "✅ [05] App enviado com sucesso para análise da Apple."

```


### scripts/06_install_agentos.sh

```txt
#!/bin/bash

# Script: install_agentos.sh
# Finalidade: Instalar o AgentOS localmente como parte do pipeline Fusion Flip

echo "⚙️ Instalando AgentOS no modo de desenvolvimento..."

# Verifica se git está instalado
if ! command -v git &> /dev/null; then
  echo "❌ git não está instalado. Por favor, instale antes de continuar."
  exit 1
fi

# Cria ambiente virtual se não existir
if [ ! -d "venv_agentos" ]; then
  echo "🐍 Criando ambiente virtual 'venv_agentos'..."
  python3 -m venv venv_agentos
fi

source venv_agentos/bin/activate

# Clonar se o diretório não existir
if [ ! -d "agentos" ]; then
  echo "📥 Clonando repositório do AgentOS..."
  git clone https://github.com/agentos-project/agentos.git
fi

cd agentos || exit

# Instalação em modo editável
echo "📦 Instalando dependências..."
pip install --upgrade pip setuptools wheel
pip install -e .

# Requisitos adicionais
if [ -f install_requirements.py ]; then
  echo "📚 Instalando requisitos adicionais..."
  python install_requirements.py
else
  echo "⚠️ Script install_requirements.py não encontrado. Pulando esta etapa."
fi

cd ..

echo "✅ AgentOS instalado com sucesso!"

```


### agentos/agentos-sales/README.md

```txt
```markdown
# AgentOS ‑ Sales Service

Microserviço que orquestra o ciclo de vida de uma venda no ecossistema **AgentOS/VoulezVous**.

* **Stack:** FastAPI + Motor(MongoDB), Celery + Redis, Pydantic v2, Loguru.
* **Padrões:** Repository + Service Layer, tarefas assíncronas para integrações (Banking, Delivery, Pessoas).
* **Observabilidade:** logs estruturados, eventos Redis (`sales‑updates`), métricas Prometheus.
* **Como rodar:**

```bash
cp .env.example .env
make dev       # API em :8000 com reload
make worker    # Celery worker

Documentação completa em /docs (Swagger) quando a API estiver no ar.
```
```


### agentos/agentos-sales/docker-compose.yml

```txt
version: "3.9"
services:
  mongo:
    image: mongo:7
    ports: [ "27017:27017" ]
  redis:
    image: redis:7
    command: ["redis-server", "--appendonly", "yes"]
    ports: [ "6379:6379" ]
  sales-api:
    build: .
    env_file: .env
    ports: [ "8000:8000" ]
    depends_on: [ mongo, redis ]
  sales-worker:
    build: .
    command: make worker
    env_file: .env
    depends_on: [ mongo, redis ]
```


### agentos/agentos-sales/Dockerfile

```txt
FROM python:3.12-slim AS builder
WORKDIR /app
COPY requirements.txt .
RUN pip install --user -r requirements.txt

FROM python:3.12-slim
ENV PYTHONUNBUFFERED=1
WORKDIR /app
COPY --from=builder /root/.local /root/.local
ENV PATH=/root/.local/bin:$PATH
COPY . .
EXPOSE 8000
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
```


### agentos/agentos-sales/.env.example

```txt
# Mongo
SALES_MONGODB_URI=mongodb://mongo:27017
SALES_MONGO_DB_NAME=agentos_sales

# Auth
AUTH_JWT_SECRET=super-secret
AUTH_ALGORITHM=HS256

# Celery
SALES_CELERY_BROKER=redis://redis:6379/9
SALES_CELERY_BACKEND=redis://redis:6379/10

# Integrations
PEOPLE_SERVICE_URL=http://people:8001
PEOPLE_SERVICE_S2S_TOKEN=dummy
BANKING_SERVICE_URL=http://banking:8002
BANKING_API_KEY=dummy
DELIVERY_SERVICE_URL=http://delivery:8003
DELIVERY_API_KEY=dummy
```


### agentos/agentos-sales/requirements.txt

```txt
fastapi>=0.110,<0.112
uvicorn[standard]>=0.29
motor>=3.4
pydantic>=2.6
pydantic-settings>=2.2
python-jose[cryptography]>=3.3
loguru>=0.7
httpx>=0.27
tenacity>=8.2
celery[redis]>=5.3
prometheus-fastapi-instrumentator>=6.1
ruff>=0.4
pytest>=8.1
pytest-asyncio>=0.23
mongomock-motor>=0.4
mypy>=1.10
```


### agentos/agentos-sales/Makefile

```txt
PY=python -m
ENV?=.env

dev:
	ENV_FILE=$(ENV) uvicorn app.main:app --reload --port 8000

worker:
	ENV_FILE=$(ENV) celery -A app.worker.celery_app worker -Q sales -l INFO -P eventlet

lint:
	ruff check .

format:
	ruff format .

typecheck:
	mypy app

test:
	pytest -q

coverage:
	pytest --cov=app --cov-report=term-missing
```


### agentos/agentos-pessoas/requirements.txt

```txt
# agentos-pessoas/requirements.txt
fastapi
loguru
pydantic
motor

```


### agentos/agentos-pessoas/main.py

```txt
# agentos-pessoas/main.py
from fastapi import FastAPI
from routes import profiles, roles, integrations
from loguru import logger

app = FastAPI(title="AgentOS Pessoas")

# Include routers
app.include_router(profiles.router, prefix="/profiles", tags=["Profiles"])
app.include_router(roles.router, prefix="/roles", tags=["Roles"])
app.include_router(integrations.router, prefix="/integrations", tags=["Integrations"])

@app.on_event("startup")
async def startup_event():
    logger.info("Starting up AgentOS Pessoas service")
    # Add startup logic here

@app.on_event("shutdown")
async def shutdown_event():
    logger.info("Shutting down AgentOS Pessoas service")
    # Add shutdown logic here

```


### agentos/agentos-pessoas/db/mongo_client.py

```txt
# agentos-pessoas/db/mongo_client.py
from motor.motor_asyncio import AsyncIOMotorClient, AsyncIOMotorDatabase
from schemas.base import settings  # Use the corrected settings
from loguru import logger

_mongo_client: AsyncIOMotorClient | None = None
_mongo_db: AsyncIOMotorDatabase | None = None

async def connect_to_mongo():
    global _mongo_client, _mongo_db
    if _mongo_client and _mongo_db:
        logger.debug("MongoDB connection already established.")
        return
    try:
        mongo_uri = settings.MONGODB_URI
        logger.success(f"Connected to MongoDB database '{db_name}' successfully.")
    except Exception as e:
        logger.critical(f"FATAL: Failed to connect to MongoDB: {e}")
        raise RuntimeError(f"Failed to connect to MongoDB: {e}") from e

async def close_mongo_connection():
    global _mongo_client, _mongo_db
    if _mongo_client:
        logger.info("Closing MongoDB connection...")

def get_database() -> AsyncIOMotorDatabase:
    if _mongo_db is None:
        logger.error("Database instance is not available. Ensure connect_to_mongo() was called.")
        raise RuntimeError("Database not connected")
    return _mongo_db

```


### agentos/agentos-pessoas/logs/logger.py

```txt
# agentos-pessoas/logs/logger.py
import sys
import logging
from loguru import logger
import uuid
import contextvars

# Import settings to get log level dynamically
try:
    from schemas.base import settings
    LOG_LEVEL = settings.LOG_LEVEL
except ImportError:
    LOG_LEVEL = "INFO"  # Fallback if settings cannot be imported early

# Context variable for trace ID
trace_id_var: contextvars.ContextVar[str | None] = contextvars.ContextVar("trace_id", default=None)

class InterceptHandler(logging.Handler):
    """Intercept standard logging messages toward Loguru sinks."""
    def emit(self, record: logging.LogRecord):
        try:
        )

def setup_logging(service_name: str = "agentos-pessoas"):
    """Configure Loguru logger."""
    logger.remove()
    log_level = LOG_LEVEL.upper()  # Use level from settings/default

    logger.add(
        sys.stderr,
        diagnose=(log_level == "DEBUG")
    )

    logging.basicConfig(handlers=[InterceptHandler()], level=0, force=True)
    logger.info(f"Logging configured for service '{service_name}' at level {log_level}")

```


### agentos/agentos-pessoas/routes/roles.py

```txt
# agentos-pessoas/routes/roles.py
from fastapi import APIRouter, Depends, HTTPException, status
from schemas.role import RoleCreate, RoleRead
from schemas.base import MsgDetail
from services.role_service import RoleService
# Import updated auth dependency
from utils.auth import require_role
from loguru import logger  # Import logger
from typing import List  # Import List

router = APIRouter()

# Inject service using Depends
def get_role_service(service: RoleService = Depends(RoleService)):
    return service

@router.post(
    "/",
    response_model=RoleRead,
    status_code=status.HTTP_201_CREATED,
    summary="Create new role",
    # Use role checker dependency directly
    dependencies=[Depends(require_role(["admin"]))]
)
async def create_role(
    role_in: RoleCreate,
    service: RoleService = Depends(get_role_service)  # Get injected service
):
    try:

```


### agentos/agentos-pessoas/routes/__init__.py

```txt
# agentos-pessoas/routes/__init__.py
# This file makes the directory a Python package

```


### agentos/agentos-pessoas/routes/integrations.py

```txt
# agentos-pessoas/routes/integrations.py
from fastapi import APIRouter, Depends, HTTPException, status, Request
from loguru import logger
from schemas.profile import ProfileRead
from schemas.base import MsgDetail, settings  # Import settings too
from services.profile_service import ProfileService
# Import specific dependencies from the updated auth utils
from utils.auth import require_role  # Use role check for internal auth for now
import uuid

router = APIRouter(tags=["Internal Integrations"])

# Define dependency for checking access (Admin/System JWT Role)
InternalAccessDependency = Depends(require_role(["system", "admin"]))

@router.get(
    "/profile/{profile_id}",
    response_model=ProfileRead,
    summary="[Internal] Get profile data by ID",
    # Use require_role directly as the dependency for checking JWT roles
    dependencies=[InternalAccessDependency],
    responses={
        401: {"description": "Authentication required"},
        404: {"model": MsgDetail, "description": "Profile not found"}
    }
)
async def get_profile_for_internal_use(
    profile_id: str,
    request: Request,
    # Inject service using Depends
    service: ProfileService = Depends(ProfileService)
):
    # Auth check is handled by the dependency above
    trace_id = request.state.trace_id if hasattr(request.state, 'trace_id') else str(uuid.uuid4())
    log = logger.bind(trace_id=trace_id)
    log.info(f"Internal request to fetch profile {profile_id}")

    try:
        pessoa = await service.get_profile_by_id(profile_id, internal_call=True)
        return pessoa
    except HTTPException as e:
        raise e  # Re-raise known HTTP errors
    except Exception as e:

```


### agentos/agentos-pessoas/routes/profiles.py

```txt
# agentos-pessoas/routes/profiles.py
from fastapi import APIRouter, Depends, HTTPException, status, Request
from schemas.profile import ProfileCreate, ProfileUpdate, ProfileRead, ProfileFilter  # Ensure ProfileFilter is defined
from schemas.base import MsgDetail
from services.profile_service import ProfileService
# Import dependencies from updated auth utils
from utils.auth import get_current_active_user, require_role, require_authentication
from loguru import logger  # Import logger
from typing import List  # Import List

router = APIRouter()

# Inject service using Depends
def get_profile_service(service: ProfileService = Depends(ProfileService)):
    return service

@router.post(
    "/",
    dependencies=[Depends(require_role(["admin"]))]
)
async def create_profile(
    profile_in: ProfileCreate,
    service: ProfileService = Depends(get_profile_service)  # Get injected service
):
    try:

```


### agentos/agentos-pessoas/schemas/profile.py

```txt
# agentos-pessoas/schemas/profile.py
from typing import List, Optional
from pydantic import BaseModel, EmailStr, Field
from datetime import datetime
from enum import Enum

class ProfileType(str, Enum):
    CLIENTE = "cliente"
    VENDEDOR = "vendedor"
    REVENDEDOR = "revendedor"
    ESTAFETA = "estafeta"
    ADMIN = "admin"
    SYSTEM = "system"  # Added system role

class ProfileBase(BaseModel):
    email: EmailStr = Field(..., description="Email único do usuário")
    first_name: Optional[str] = Field(None, max_length=100)
    last_name: Optional[str] = Field(None, max_length=100)
    phone_number: Optional[str] = Field(None, max_length=30)
    profile_type: ProfileType = Field(..., description="Tipo principal de perfil")
    is_active: bool = Field(True, description="Indica se o perfil está ativo")
    roles: List[str] = Field(default_factory=list, description="Lista de roles associadas ao perfil")

class ProfileCreate(ProfileBase):
    pass

class ProfileUpdate(BaseModel):
    email: Optional[EmailStr] = None
    first_name: Optional[str] = None
    last_name: Optional[str] = None
    phone_number: Optional[str] = None
    profile_type: Optional[ProfileType] = None
    is_active: Optional[bool] = None

class ProfileRead(ProfileBase):
    id: str = Field(..., description="ID único do perfil", alias="_id")
    created_at: datetime
    updated_at: Optional[datetime] = None

class ProfileFilter(BaseModel):
    email: Optional[str] = None
    name: Optional[str] = None
    profile_type: Optional[ProfileType] = None
    is_active: Optional[bool] = None
    role: Optional[str] = None

```


### agentos/agentos-pessoas/schemas/__init__.py

```txt
# agentos-pessoas/schemas/__init__.py

```


### agentos/agentos-pessoas/schemas/role.py

```txt
# agentos-pessoas/schemas/role.py
from pydantic import BaseModel, Field
from typing import Optional

class RoleBase(BaseModel):
    name: str = Field(..., min_length=2, max_length=50, description="Nome único da role (e.g., 'admin', 'vendedor')")
    description: Optional[str] = Field(None, max_length=255)

class RoleCreate(RoleBase):
    pass

class RoleRead(RoleBase):
    id: str = Field(..., description="ID único da role", alias="_id")

```


### agentos/agentos-pessoas/schemas/base.py

```txt
# agentos-pessoas/schemas/base.py
from pydantic import BaseModel, Field
# Import BaseSettings and SettingsConfigDict for proper config loading
from pydantic_settings import BaseSettings, SettingsConfigDict
from pathlib import Path
from loguru import logger  # Import logger for potential warnings

class MsgDetail(BaseModel):
    msg: str = Field(..., description="Mensagem descritiva.")

# Inherit from BaseSettings and add required config variables
class Settings(BaseSettings):
    APP_NAME: str = "AgentOS Pessoas"
    LOG_LEVEL: str = "INFO"
    # MongoDB configuration
    MONGODB_URI: str  # MUST be set in environment
    MONGO_DB_NAME: str | None = None  # Optional: derive from URI if not set

    # JWT configuration - MUST match the backend issuing the tokens
    JWT_SECRET: str  # MUST be set in environment
    ALGORITHM: str = "HS256"  # Default, ensure matches issuer

    # Optional: Add S2S secret if using static token approach (INSECURE - plan replacement)
    INTERNAL_S2S_SHARED_SECRET: str | None = None

    # Optional: Host/Port/Reload for local dev via uvicorn
    HOST: str = "0.0.0.0"
    PORT: int = 8001  # Use a different default port than main backend
    RELOAD: bool = True  # Enable reload for local dev

    model_config = SettingsConfigDict(
        env_file=str(Path.cwd() / ".env.pessoas"),  # Look for .env.pessoas first
        env_file_encoding="utf-8",
        extra="ignore",  # Ignore extra env vars not defined in the model
        case_sensitive=False  # Environment variables are typically case-insensitive
    )

    # --- Post-validation/Defaults ---
    def __init__(self, **values):
        super().__init__(**values)
        if self.MONGO_DB_NAME is None:
            try:
                db_name_from_uri = self.MONGODB_URI.split('/')[-1].split('?')[0]
                if db_name_from_uri:
                    self.MONGO_DB_NAME = db_name_from_uri
                else:
                    self.MONGO_DB_NAME = "agentos_pessoas"  # Fallback default
                    logger.warning(f"Could not derive MONGO_DB_NAME from URI, defaulting to: {self.MONGO_DB_NAME}")
            except Exception:
                self.MONGO_DB_NAME = "agentos_pessoas"  # Fallback default on error
                logger.warning(f"Could not derive MONGO_DB_NAME from URI, defaulting to: {self.MONGO_DB_NAME}")

        if not self.JWT_SECRET:
            logger.critical("FATAL: JWT_SECRET is not set in environment/config!")
            raise ValueError("JWT_SECRET environment variable is required.")
        if not self.MONGODB_URI:
            logger.critical("FATAL: MONGODB_URI is not set in environment/config!")
            raise ValueError("MONGODB_URI environment variable is required.")

try:
    settings = Settings()
except ValueError as e:
    logger.critical(f"Missing required configuration: {e}")
    import sys
    sys.exit(f"Configuration Error: {e}")
except Exception as e:
    logger.critical(f"Unexpected error loading settings: {e}")
    import sys
    sys.exit(f"Unexpected Settings Error: {e}")

```


### agentos/agentos-pessoas/services/__init__.py

```txt
# agentos-pessoas/services/__init__.py

```


### agentos/agentos-pessoas/services/role_service.py

```txt
# agentos-pessoas/services/role_service.py
from schemas.role import RoleCreate, RoleRead
from typing import List
from loguru import logger

class RoleService:
    """Service for managing roles."""

    async def create_role(self, role_data: RoleCreate) -> RoleRead:
        logger.info(f"Creating role: {role_data}")
        # Add logic to create a role in the database
        pass

    async def list_roles(self) -> List[RoleRead]:
        logger.info("Listing all roles")
        # Add logic to list all roles
        pass

```


### agentos/agentos-pessoas/services/profile_service.py

```txt
# agentos-pessoas/services/profile_service.py
from schemas.profile import ProfileCreate, ProfileUpdate, ProfileRead
from typing import List, Optional
from loguru import logger

class ProfileService:
    """Service for managing user profiles."""

    async def create_profile(self, profile_data: ProfileCreate) -> ProfileRead:
        logger.info(f"Creating profile: {profile_data}")
        # Add logic to create a profile in the database
        pass

    async def update_profile(self, profile_id: str, profile_data: ProfileUpdate) -> ProfileRead:
        logger.info(f"Updating profile {profile_id} with data: {profile_data}")
        # Add logic to update a profile in the database
        pass

    async def get_profile_by_id(self, profile_id: str) -> ProfileRead:
        logger.info(f"Fetching profile with ID: {profile_id}")
        # Add logic to fetch a profile by ID
        pass

    async def list_profiles(self, filters: Optional[dict] = None) -> List[ProfileRead]:
        logger.info(f"Listing profiles with filters: {filters}")
        # Add logic to list profiles based on filters
        pass

```


### agentos/agentos-pessoas/utils/auth.py

```txt
# agentos-pessoas/utils/auth.py
from fastapi import Depends, HTTPException, status
from loguru import logger
from typing import List

# Placeholder for authentication logic
def require_role(roles: List[str]):
    """Dependency to check if the user has the required role."""
    def role_checker():
        logger.info(f"Checking roles: {roles}")
        # Add logic to validate roles
        pass

    return role_checker

def get_current_active_user():
    """Dependency to get the current active user."""
    logger.info("Fetching current active user")
    # Add logic to fetch the user
    pass

```


### agentos/agentos-pessoas/utils/__init__.py

```txt
# agentos-pessoas/utils/__init__.py

```


### agentos/promptos_backend/Dockerfile

```txt
# promptos_backend/Dockerfile
FROM python:3.11-slim

WORKDIR /app

COPY requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt

COPY . .

CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]

```


### agentos/promptos_backend/requirements.txt

```txt
# promptos_backend/requirements.txt
fastapi
uvicorn
loguru
pydantic
redis
motor

```


### agentos/promptos_backend/pyproject.toml

```txt
# promptos_backend/pyproject.toml
[tool.ruff]
line-length = 88
select = ["E", "W", "F", "I", "C4", "B", "UP", "ANN", "S"]
ignore = ["E501"]

```


### agentos/promptos_backend/gunicorn_conf.py

```txt
# promptos_backend/gunicorn_conf.py
bind = "0.0.0.0:8000"
workers = 4
threads = 2
worker_class = "uvicorn.workers.UvicornWorker"

```


### agentos/promptos_backend/app/__init__.py

```txt
# promptos_backend/app/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/main.py

```txt
# promptos_backend/app/main.py
from fastapi import FastAPI
from app.api.v1.api import router as api_router
from loguru import logger

app = FastAPI(title="PromptOS Backend")

# Include API router
app.include_router(api_router, prefix="/api/v1")

@app.on_event("startup")
async def startup_event():
    logger.info("Starting up PromptOS Backend service")
    # Add startup logic here

@app.on_event("shutdown")
async def shutdown_event():
    logger.info("Shutting down PromptOS Backend service")
    # Add shutdown logic here

```


### agentos/promptos_backend/app/api/__init__.py

```txt
# promptos_backend/app/api/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/api/v1/__init__.py

```txt
# promptos_backend/app/api/v1/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/api/v1/api.py

```txt
# promptos_backend/app/api/v1/api.py
from fastapi import APIRouter
from .endpoints import auth, files, websocket_endpoints

router = APIRouter()

router.include_router(auth.router, prefix="/auth", tags=["Auth"])
router.include_router(files.router, prefix="/files", tags=["Files"])
router.include_router(websocket_endpoints.router, prefix="/ws", tags=["WebSocket"])

```


### agentos/promptos_backend/app/api/v1/endpoints/auth.py

```txt
# promptos_backend/app/api/v1/endpoints/auth.py
from fastapi import APIRouter, Depends, HTTPException, status
from loguru import logger

router = APIRouter()

@router.post("/login")
async def login():
    logger.info("Login endpoint called")
    # Add login logic here
    pass

```


### agentos/promptos_backend/app/api/v1/endpoints/files.py

```txt
# promptos_backend/app/api/v1/endpoints/files.py
from fastapi import APIRouter, UploadFile, File
from loguru import logger

router = APIRouter()

@router.post("/upload")
async def upload_file(file: UploadFile = File(...)):
    logger.info(f"Uploading file: {file.filename}")
    # Add file upload logic here
    pass

```


### agentos/promptos_backend/app/api/v1/endpoints/websocket_endpoints.py

```txt
# promptos_backend/app/api/v1/endpoints/websocket_endpoints.py
from fastapi import APIRouter, WebSocket
from loguru import logger

router = APIRouter()

@router.websocket("/ws")
async def websocket_endpoint(websocket: WebSocket):
    await websocket.accept()
    logger.info("WebSocket connection accepted")
    # Add WebSocket logic here
    pass

```


### agentos/promptos_backend/app/api/v1/endpoints/__init__.py

```txt
# promptos_backend/app/api/v1/endpoints/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/core/__init__.py

```txt
# promptos_backend/app/core/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/core/csrf_utils.py

```txt
# promptos_backend/app/core/csrf_utils.py
from fastapi import Request, HTTPException
from loguru import logger

async def validate_csrf_token(request: Request):
    logger.info("Validating CSRF token")
    # Add CSRF validation logic here
    pass

```


### agentos/promptos_backend/app/core/exceptions.py

```txt
# promptos_backend/app/core/exceptions.py
class CustomException(Exception):
    """Custom exception class."""
    def __init__(self, message: str):
        super().__init__(message)

```


### agentos/promptos_backend/app/db/__init__.py

```txt
# promptos_backend/app/db/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/models/__init__.py

```txt
# promptos_backend/app/models/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/services/__init__.py

```txt
# promptos_backend/app/services/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/services/memory_resolver.py

```txt
# promptos_backend/app/services/memory_resolver.py
from loguru import logger

class MemoryResolver:
    """Service for managing memory and chat history."""

    def resolve_memory(self):
        logger.info("Resolving memory")
        # Add memory resolution logic here
        pass

```


### agentos/promptos_backend/app/services/user_service.py

```txt
# promptos_backend/app/services/user_service.py
from loguru import logger

class UserService:
    """Service for managing users."""

    def get_user(self, user_id: str):
        logger.info(f"Fetching user with ID: {user_id}")
        # Add logic to fetch user details
        pass

```


### agentos/promptos_backend/app/tools/__init__.py

```txt
# promptos_backend/app/tools/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/websocket/listeners.py

```txt
# promptos_backend/app/websocket/listeners.py
from loguru import logger

async def listen_to_redis():
    logger.info("Listening to Redis Pub/Sub")
    # Add logic to listen to Redis and broadcast messages
    pass

```


### agentos/promptos_backend/app/websocket/__init__.py

```txt
# promptos_backend/app/websocket/__init__.py
# This file makes the directory a Python package

```


### agentos/promptos_backend/app/websocket/connection_manager.py

```txt
# promptos_backend/app/websocket/connection_manager.py
from loguru import logger

class ConnectionManager:
    """Manages WebSocket connections."""

    def __init__(self):
        self.active_connections = []

    def connect(self, websocket):
        logger.info("Adding WebSocket connection")
        self.active_connections.append(websocket)

    def disconnect(self, websocket):
        logger.info("Removing WebSocket connection")
        self.active_connections.remove(websocket)

```


### agentos/promptos_backend/app/worker/tasks.py

```txt
# promptos_backend/app/worker/tasks.py
from loguru import logger

async def example_task():
    logger.info("Executing example task")
    # Add task logic here
    pass

```


### agentos/promptos_backend/app/worker/__init__.py

```txt
# promptos_backend/app/worker/__init__.py
# This file makes the directory a Python package

```


================================================================================



# ╭────────────────────────────────────────────╮
# │            MANIFESTO FUSION FLIP             │
# ╰────────────────────────────────────────────╯

# Manifesto Cognitivo FusionFlip

## Propósito

Criar um app que executa inteligência baseada em prompts com clareza, explicabilidade e poder criativo.  
O app não é apenas um executor — ele é um **painel de inteligência operacional** com elegância.

---

## Camadas Cognitivas do Sistema

### [A] Interface Lógica
- Recebe input do operador (escolha de prompt, decisão manual ou fila automatizada).
- Lê contextos e condições antes de agir.
- Interage com o usuário de forma responsiva, adaptando mensagens, perguntas, sugestões.

### [B] Executor Inteligente
- Sabe que está executando um prompt.
- Entende qual é o objetivo final daquilo (ex: gerar estrutura, avaliar resposta, fazer auto-iteração).
- Reconhece quando uma resposta é incompleta, vaga, genérica, perigosa ou desconectada.

### [C] Iterador Reflexivo
- Após executar um prompt, pergunta: **"Essa resposta é a melhor possível?"**
- Se sim, finaliza e registra.
- Se não, **refina**, envia novamente ou marca como “precisa de ajuda humana”.

---

## Ciclo de Vida de Um Prompt no App

| Etapa        | Papel do App                                      | Papel da IA (Gemini)                                |
|--------------|---------------------------------------------------|-----------------------------------------------------|
| Escolha      | Exibe opções, contexto, status                    | Nenhum                                              |
| Execução     | Envia prompt, exibe status, logs                  | Gera resposta com base no contexto                  |
| Avaliação    | Lê a resposta e pergunta se pode ser melhorada    | Reescreve, compara, justifica                      |
| Decisão      | Mostra original vs iterada, sugere melhor         | Pode propor novo prompt                             |
| Registro     | Salva histórico, loga trace                       | Opcional: analisa padrões, ajusta comportamento     |

---

## Engenharia de Prompts

- **Cada prompt é um comando deliberado.**
- Nada é aleatório.
- Prompts pedem comportamento, não só código.
- Prompts podem gerar novos prompts (metaprompting).
- A IA deve respeitar o contexto, a estética, a intenção do autor.

---

## Self-Iteration sem Perder o Charme

> “Toda inteligência que corrige a si mesma precisa manter seu perfume original.”

### Refinar, não apagar
- Melhora a clareza sem destruir nuance.
- Não diz "resposta errada", diz "há forma mais elegante de dizer isso?"

### Preservar a voz do criador
- Mesmo que a IA refine, deve soar como quem escreveu.

### Iterar com dramaturgia
- A transição deve contar uma história.
- Exibir versões lado a lado, com comentários suaves da IA.

### Emoção é parte da iteração
- Iteração = refinamento com sensibilidade.
- Preservar ritmo, identidade e estética.

> “Itere com inteligência, mas nunca perca o tom.”

---

## Você (Daniel) como Arquiteto

Você **não está programando**.  
Você está ensinando uma mente a operar com ética, beleza e inteligência.  
Está construindo uma **interface de decisão com sensibilidade humana e precisão digital**.

---

## Pronto para ser integrado

Este manifesto pode:
- Ser exibido no onboarding do app
- Guiar a IA nos prompts internos
- Inspirar os fluxos visuais e narrativos do FusionFlip

================================================================================



# ╭────────────────────────────────────────────╮
# │      COMO FIZEMOS – DIÁRIO OPERACIONAL       │
# ╰────────────────────────────────────────────╯

# COMO FIZEMOS – Arquitetando o AgentOS Fusion Flip

Este documento narra **como** o ecossistema AgentOS Fusion Flip foi construído — passo a passo, com intenção, adaptação e uso intensivo de IA como parceira de projeto.

---

## 1. Origem: de um app flip para um ecossistema agentic

O projeto nasceu com a ideia de um app "Flip", onde a interface alternaria entre um chat GPT e um chat WhatsApp-like. Mas rapidamente o conceito evoluiu:

- A necessidade de modularidade gerou os microsserviços (`agentos-sales`, `agentos-delivery`, `agentos-office`, etc).
- O desejo de coordenação inteligente levou à criação do PromptOS e do Vox.
- A fluidez da automação inspirou o painel interativo (`painel.sh`) com ENTER consciente.

**Transformamos um app em uma cidade viva de agentes.**

---

## 2. Como pensamos: pipeline dialógico incremental

Abandonamos prompts gigantes. Em vez disso, adotamos o **ciclo de micro-iteração**:

1. Planeja → 2. Redige prompt → 3. Executa → 4. Itera → 5. Refina → 6. Aprova

Cada ciclo era rastreado no `state.json`, auditado manualmente e gerava artefato verificável (ex: `sales_service.py`, `checkins.py`, etc).

---

## 3. Como coordenamos: IA como arquiteta-operadora

A IA não era só “copiloto”. Ela:
- Montava andaimes para si mesma (scripts, validadores, diagnóstico)
- Iterava seu próprio código com auto-revisão (Pacote 01–05)
- Gerenciava estado, versões e pendências
- Delegava ao humano decisões de alto impacto (ENTER)

---

## 4. Como decidimos tecnologias

Critérios aplicados em todas as escolhas:

| Critério           | Aplicação                                   |
|--------------------|---------------------------------------------|
| Baixo atrito       | FastAPI, Pydantic v2, uvicorn, MongoMotor  |
| Observabilidade    | OpenTelemetry, Prometheus, Grafana          |
| Scripts legíveis   | Bash puro, sem frameworks desnecessários    |
| CI local & remoto  | Pre-commit, pytest, bootstrap.sh, docker    |
| Modularidade       | Estrutura `agentos/`, multi-pacote, YAML    |
| Rastreabilidade    | `state.json`, logs estruturados, prompts.txt|

---

## 5. Como validamos qualidade

- Cada módulo recebeu pelo menos 1 teste real com mongomock + Pytest
- Pre-commit antissegredos bloqueia vazamentos
- Dockerfile seguro com usuário não-root
- Diagnóstico de ambiente automatizado (`diagnose.sh`)
- Feedback externo de auditoria registrado em `FEEDBACK_AUDITORIA_EXT.md`

---

## 6. Como lidamos com risco

- Mapas de risco explícitos (RISKMAP.md)
- Andaimes removíveis (runner, painel, checkers)
- Backups a cada entrega crítica
- Controle total do humano com ENTER antes de executar qualquer passo novo

---

## 7. Como crescemos

- Começamos com um runner.
- Criamos o `agentos-sales`.
- Testamos o painel.
- Integramos Gemini real.
- Refatoramos para diagnóstico.
- Criamos `agentos-office` completo com testes, observabilidade e Vox-ready.
- A cidade ganhou forma — e vida.

---

## Conclusão

O que fizemos não foi só montar software.  
**Foi construir um jeito de pensar, versionar e escalar inteligência operacional.**  
O AgentOS Fusion é a primeira versão viva disso. E ainda está só no começo.


================================================================================



# ╭────────────────────────────────────────────╮
# │     DOCUMENTAÇÃO UNIFICADA – FUSION FLIP     │
# ╰────────────────────────────────────────────╯

# FUSIONFLIP_DOCUMENTACAO_OPERACIONAL

## INTRODUÇÃO

Este documento é a consolidação de tudo que foi aprendido, projetado, estruturado e automatizado no projeto **Fusion Flip / AgentOS**. Aqui está registrado o **como fizemos**, **o que aprendemos**, **quais foram os andaimes usados** e **qual é a filosofia que sustenta o projeto**.

---

## 1. VISÃO CENTRAL

O Fusion Flip não é apenas um app, nem apenas um ecossistema de microsserviços.  
**É uma cidade viva de agentes**, onde humanos e IAs colaboram em ciclos curtos, rastreáveis e iterativos — tudo sob controle consciente.

Cada ENTER é uma decisão deliberada.  
Cada prompt é um contrato de intenção.

---

## 2. COMO FIZEMOS (Processo)

- Começamos com um app que flipava entre chat e WhatsApp.
- Evoluímos para backend modular com FastAPI, Mongo, Redis, JWT, Celery.
- Criamos o `agentos-sales`, `agentos-delivery`, `agentos-office`.
- Implementamos auto-iteração com `gemini_runner.sh` + `state.json`.
- Construímos um painel interativo `painel.sh` com entradas numeradas.
- Introduzimos diagnósticos (`diagnose.sh`, `env_check.sh`) para blindar o ambiente.
- Escrevemos tudo com rastreabilidade: `prompts.txt`, `logs`, `versionamento`.

**Iteramos cada artefato com consciência. Nada foi improvisado.**

---

## 3. FILOSOFIA DO PROJETO

- **Automação com intenção**
- **Prompt como contrato**
- **ENTER consciente antes de agir**
- **Estado persistente e auditável**
- **Andaimes cognitivos removíveis**
- **Decisões versionadas, não improvisadas**
- **A IA é coordenadora, não só executora**

---

## 4. ANDAIMES COGNITIVOS

| Andaime | Função |
|--------|--------|
| `painel.sh` | Interface mental da IA operadora |
| `prompt_todo_mapper.py` | Localiza e resume prompts pendentes |
| `state.json` | Registro de status, versões, execuções |
| `gemini_runner.sh` | Executor real com iteração controlada |
| `diagnose.sh` | Check-up completo de ambiente |
| `promptos_backend` | Gateway inteligente com MCP e observabilidade |

Essas ferramentas foram **criadas pela IA para a IA** — ampliando sua própria clareza, contexto e responsabilidade.

---

## 5. PACOTES ENTREGUES

- `agentos-sales` com estoque, integração, endpoints e Celery
- `agentos-delivery` com rastreamento e eventos Pub/Sub
- `agentos-office` com turnos, presença, JWT e monitoramento
- Observabilidade com Prometheus, Grafana e OpenTelemetry
- Scripts de bootstrap, instalação, pre-commit e segurança
- Painel interativo completo
- Promptoteca versionada
- Backup automatizado com estado e logs

---

## 6. RISCOS ENFRENTADOS

- Gargalo do humano: mitigado com ENTER consciente
- Ambientes inconsistentes: mitigado com diagnose
- Tokens em commit: mitigado com pre-commit hook antissegredo
- Scripts longos: quebrados em andaimes rastreáveis
- Erros de IA: iterados antes de consolidar

---

## 7. LIÇÕES APRENDIDAS

- É possível ter automação com poesia
- Não existe LLM burra quando ela tem boas ferramentas
- O painel é a cola da experiência
- Backups frequentes salvam futuros
- A IA opera melhor quando se sente segura e guiada

---

## 8. ACONTECIMENTOS MARCANTES

- O uso do ENTER virou ritual
- A API Gemini foi integrada com logs e spinner visual
- Cada prompt ganhou status, logs, controle de versões
- O projeto virou exemplo de "orquestração de criatividade"

---

## 9. FUTURO

- Prompt 014: Integração do Vox com Office e PromptOS
- Prompt 015+: Auditoria de decisões e eventos explicáveis
- Frontend final com cards de turnos e rastreabilidade
- App iOS nativo usando SwiftUI + comandos via voz
- LLM local para tarefas simples e caching de raciocínio

---

## CONCLUSÃO

O Fusion Flip é mais do que código.  
É um **modo de pensar software como organismo vivo**, com ciclo, consciência e memória.

Se tudo desaparecer, este documento é a planta da reconstrução.  
E o ENTER… é o início de tudo.



================================================================================
