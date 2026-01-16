
# GitHub Actions — Guia Técnico Completo (2025)

GitHub Actions é uma plataforma de automação integrada ao GitHub que permite definir, executar e gerenciar workflows diretamente em seu repositório. Abaixo está um guia técnico completo com todas as funcionalidades principais, atualizações recentes e boas práticas.

---

## 1. Gatilhos (Triggers)

GitHub Actions pode ser ativado por praticamente qualquer evento no GitHub:

### Gatilhos mais comuns:

- `push` – sempre que houver um commit
- `pull_request` – criação ou atualização de PRs
- `workflow_dispatch` – execução manual via botão
- `schedule` – execução agendada via cron
- `release` – novo release publicado
- `issue_comment`, `pull_request_review` – comentários ou revisões

```yaml
on:
  push:
    branches: [main]
  workflow_dispatch:
  schedule:
    - cron: "0 3 * * *"
```

---

## 2. Ambientes e Runners

### Runners hospedados pelo GitHub:
- `ubuntu-latest` (22.04 / 24.04)
- `windows-latest` (incluindo Windows Server 2025)
- `macos-latest` (incluindo Apple Silicon M1/M2)
- ARM64 (beta), GPUs (beta)

### Runners self-hosted:
- Qualquer servidor pode ser configurado como runner
- Ideal para builds pesados, pipelines privados, ou hardware especial

---

## 3. Matrix Strategy (Execução Paralela)

Execute o mesmo job com diferentes versões de sistema operacional, linguagem ou dependências.

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest]
    python-version: [3.10, 3.11]
```

---

## 4. Integração com Secrets e Segurança

### Secrets:
- Armazenados em `Settings > Secrets and variables`
- Acessíveis via `secrets.<NOME>`, ex: `secrets.MONGO_URI`

### Segurança avançada:
- Token `GITHUB_TOKEN` com escopo controlado
- Suporte a OpenID Connect (OIDC) para cloud auth segura
- Permissões de job (`permissions: read-all` / `write-all`)

---

## 5. Uso de Services (containers em tempo real)

Você pode levantar bancos de dados, caches e outros serviços para rodar testes com integração real.

```yaml
services:
  mongo:
    image: mongo:5
    ports:
      - 27017:27017
```

---

## 6. Logs e Armazenamento de Artefatos

### Logs:
- Totalmente visíveis na aba **Actions** do GitHub
- Links diretos para linhas com erro
- Suporte a cores e agrupamento

### Artefatos:
- Upload de arquivos com `actions/upload-artifact`
- Ex: logs, PDFs, builds, relatórios de testes

```yaml
- name: Upload artifact
  uses: actions/upload-artifact@v3
  with:
    name: relatorio-de-teste
    path: ./tests/report.xml
```

---

## 7. Deploy Automatizado

Deploys podem ser feitos para:

- **Railway** (via `railway up` com token)
- **Vercel** (via CLI/API)
- **AWS**, **Azure**, **Firebase**, **Heroku**, **Render**, **DockerHub**

```yaml
- name: Deploy para Railway
  run: railway up --token ${{ secrets.RAILWAY_TOKEN }}
```

---

## 8. GitHub Actions Marketplace

Ações prontos para uso:

- `actions/checkout`: clonar o repositório
- `actions/setup-python`: preparar ambiente Python
- `docker/build-push-action`: build de containers
- `codecov/codecov-action`: cobertura de testes
- `peaceiris/actions-gh-pages`: deploy de sites estáticos

---

## 9. Execução Condicional e Controle de Fluxo

### Fluxo de jobs:
- `needs:` para dependência entre jobs
- `if:` para execução condicional
- `continue-on-error: true` para não travar pipeline

```yaml
jobs:
  test:
    runs-on: ubuntu-latest
  deploy:
    needs: test
    if: github.ref == 'refs/heads/main'
```

---

## 10. Novidades de 2025

- **Descontinuação de `ubuntu-20.04`** (abril/2025)
- **Nova imagem `windows-2025`** com suporte a:
  - Node.js 22, Python 3.13, Go 1.24, .NET 8
- **GitHub Copilot + Actions**:
  - Geração de workflows assistida por IA
- **Melhorias de segurança**:
  - Atestado de artefatos, controle refinado de permissões, autenticação por identidade federada

---

## Boas Práticas

- Use `workflow_dispatch` para testes manuais
- Nomeie workflows com clareza (`name: CI - Build e Testes`)
- Armazene tokens e URIs via `secrets`
- Use `env:` para variáveis comuns
- Crie workflows pequenos e reaproveitáveis

---

Este guia pode ser usado como referência viva para construir pipelines CI/CD, validação de código, deploy, testes com containers e automações avançadas usando GitHub Actions.



---

## 11. Exemplos Reais de Uso

### A. CI com Lint, Testes e Deploy
```yaml
name: CI Pipeline

on: [push, pull_request]

jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions/setup-python@v4
        with:
          python-version: '3.11'
      - run: pip install flake8
      - run: flake8 backend/

  test:
    runs-on: ubuntu-latest
    needs: lint
    services:
      mongo:
        image: mongo:5
        ports: [27017:27017]
    steps:
      - uses: actions/checkout@v3
      - uses: actions/setup-python@v4
        with:
          python-version: '3.11'
      - run: pip install -r backend/requirements.txt
      - run: pytest backend/tests/

  deploy:
    runs-on: ubuntu-latest
    needs: test
    if: github.ref == 'refs/heads/main'
    steps:
      - run: echo "Deploy para produção iniciado"
```

---

### B. Testes com múltiplas versões de Python
```yaml
strategy:
  matrix:
    python: [3.9, 3.10, 3.11]
```

---

## 12. Uso de Templates e Reutilização

GitHub Actions agora permite **reutilizar workflows** com `workflow_call`. Isso é útil para definir pipelines padronizados em múltiplos repositórios.

```yaml
# .github/workflows/call-template.yml
on:
  workflow_call:

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Rodando testes padrão"
```

```yaml
# No repositório que usa o template
on:
  push:
    branches: [main]
jobs:
  call-shared:
    uses: empresa-org/repo-comum/.github/workflows/call-template.yml@main
```

---

## 13. Integração com Ferramentas Externas

- **Slack**: Notificações com `8398a7/action-slack`
- **Discord**: Webhook com `Ilshidur/action-discord`
- **Sentry**: Upload de sourcemaps e rastreamento de erros
- **Codecov**: Upload de cobertura de testes

---

## 14. Observabilidade e Tracing

Para projetos avançados, combine GitHub Actions com:

- **OpenTelemetry**: rastreio distribuído em pipelines
- **Prometheus + Grafana**: para métricas personalizadas
- **Datadog**, **New Relic**, **Honeycomb**: para logs e alertas

---

## 15. Dicas Finais para Projeto AgentOS

- Use `workflow_dispatch` para orquestrar alterações por prompt
- Crie um repositório `actions-library` com templates da Gemini
- Separe workflows por área: `ci.yml`, `deploy.yml`, `audit.yml`, `infra.yml`
- Combine `upload-artifact` com `audit_log` para histórico rastreável
- Crie GitHub Actions com output JSON para serem lidos pelo Vox ou PromptOS

