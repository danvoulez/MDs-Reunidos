# lllv — LogLine Live/Logical Vector Engine

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

`lllv` é um motor vetorial local-first, auditável e computável, projetado para substituir bancos de dados vetoriais tradicionais por um sistema de alta performance e soberania de dados.

É parte do ecossistema [LogLineOS](https://logline.world/), integrando-se nativamente com contratos computáveis (`.lll`), spans e workflows.

### 🎆 Desenvolvimento Completo em 5 Fases

✅ **Fase 1: Fundamentos** - Core, Store, Index, CLI
✅ **Fase 2: Inteligência** - Motor computável, Delta, Narrativas
✅ **Fase 3: APIs** - REST Server, Embeddings remotos
✅ **Fase 4: Segurança** - Criptografia ChaCha20, Otimizador autônomo
✅ **Fase 5: Ecossistema** - UI de visualização, Integração web

### 🧠 Diferenciais sobre Vetores Comuns

| Critério | lllv (nosso) | Pinecone / Weaviate / Chroma |
| :--- | :--- | :--- |
| 📦 **Local-first** | ✅ Sim (SQLite, binário único) | ❌ Geralmente client-server |
| 🔒 **Auditabilidade** | ✅ Total (hash, assinatura, rollback) | ❌ Nenhuma |
| 🧬 **Proveniência** | ✅ Rastreável por span/contrato | ❌ Parcial ou nula |
| 📡 **Federado** | ✅ Nativo via LogLine Federation | ❌ Não |
| 💵 **Custo** | ✅ Zero (local) | ❌ Alto (SaaS) |
| 🛠️ **CLI própria** | ✅ Sim (`lllv`) | ❌ Parcial |
| 🌍 **Offline** | ✅ Totalmente funcional | ❌ Não (Pinecone, etc.) |

### ⚙️ Arquitetura

O `lllv` é um workspace Rust composto por múltiplos crates:

*   `lllv_core`: Tipos centrais, assinatura Ed25519, hashing e o formato `Lllv`.
*   `lllv_store`: Backend de armazenamento persistente com SQLite (com criptografia opcional).
*   `lllv_index`: Indexação vetorial de busca aproximada (ANN) com HNSW.
*   `lllv_cli`: Interface de linha de comando para todas as operações.
*   `lllv_api`: Servidor REST (Axum) com otimizador autônomo integrado.
*   `lllv_formats`: Conversores para embeddings externos (OpenAI, etc.).

### 🚀 Começando

**Pré-requisitos:**
*   Rust toolchain (`rustup`)
*   SQLite (geralmente já incluído no sistema)

**Build:**
```bash
# Compila a CLI e a API em modo release (otimizado)
cargo build --workspace --release

# O binário da CLI estará em: ./target/release/lllv
# O binário da API estará em: ./target/release/lllv_api
# Para conveniência, crie um link simbólico:
ln -s ./target/release/lllv /usr/local/bin/lllv
```

### 🔐 Novo: Modo Seguro (Fase 4)

**Criptografia de Dados em Repouso:**
O `lllv` agora suporta criptografia completa dos dados armazenados usando ChaCha20-Poly1305.

```bash
# Gerar uma chave de criptografia segura (32 bytes)
openssl rand -hex 32
# Exemplo: db0b4f960013cd9c0307515d17e378be8f559a62b30a8fd3a72e2b46150fe509

# Definir a chave como variável de ambiente
export LLLV_ENCRYPTION_KEY="db0b4f960013cd9c0307515d17e378be8f559a62b30a8fd3a72e2b46150fe509"

# IMPORTANTE: Apague o banco existente antes de ativar a criptografia
rm ~/.logline/lllv.sqlite

# Agora todos os comandos usarão criptografia automaticamente
lllv ingest --input documento.txt --dim 384
lllv list  # Só funciona com a chave correta
```

⚠️ **Aviso:** Sem a chave de criptografia correta, os dados são inacessíveis. Guarde a chave com segurança!

### 🤖 Novo: Otimizador Autônomo (Fase 4)

A API agora inclui um otimizador em background que mantém o banco de dados limpo automaticamente.

```bash
# Iniciar a API com otimizador ativado
lllv_api \
  --optimizer-interval-secs 3600 \  # Roda a cada hora
  --prune-older-than-days 90         # Remove vetores com mais de 90 dias

# Com criptografia ativada
LLLV_ENCRYPTION_KEY="sua_chave_aqui" lllv_api \
  --optimizer-interval-secs 600 \    # Roda a cada 10 minutos
  --prune-older-than-days 30
```

O otimizador executa duas tarefas:
- **Garbage Collection:** Remove vetores duplicados por hash de conteúdo
- **Pruning:** Remove vetores mais antigos que o limite configurado

### 🛠️ Uso da CLI (`lllv`)

O fluxo padrão é: `keygen` -> `ingest` -> `index-build` -> `query-text`.

**1. Gerar Chaves (opcional, para assinar vetores)**
```bash
lllv keygen --out ./keys
# Gera ./keys/public.key e ./keys/secret.key
```

**2. Ingerir Dados**
```bash
# Ingerir um arquivo de texto, assinar, adicionar metadados e salvar no store
lllv ingest \
  --input ./docs/meu_arquivo.txt \
  --pubkey ./keys/public.key \
  --seckey ./keys/secret.key \
  --workflow "documentacao" \
  --flow "onboarding" \
  --tags "tutorial,v1"

# Ingerir usando embeddings remotos (OpenAI)
export OPENAI_API_KEY="sk-..."
lllv ingest-remote \
  --input ./docs/meu_arquivo.txt \
  --service openai \
  --model text-embedding-3-small \
  --workflow "documentacao"
```

**3. Listar e Gerenciar o Store**
```bash
# Listar os 10 vetores mais recentes do workflow "documentacao"
lllv list --workflow documentacao --limit 10

# Mostrar um vetor específico em JSON
lllv show --id "vector:..."

# Remover duplicados por hash de conteúdo
lllv gc

# Remover vetores com mais de 90 dias
lllv prune --older-than-days 90
```

**4. Construir um Índice**
```bash
# Criar um índice a partir dos vetores do workflow "documentacao"
lllv index-build \
  --store ~/.logline/lllv.sqlite \
  --workflow documentacao \
  --out ~/.logline/indices/docs.lllv.index \
  --dim 384 \
  --norm l2
```

**5. Consultar o Índice**
```bash
# Busca por similaridade de texto
lllv query-text \
  --index ~/.logline/indices/docs.lllv.index \
  --text "como eu começo a usar o sistema?" \
  --dim 384 \
  --topk 5

# Busca por similaridade a outro vetor existente
lllv query-id \
  --index ~/.logline/indices/docs.lllv.index \
  --id "vector:..." \
  --topk 5
```

**6. Calcular Delta entre Vetores**
```bash
# Calcular a diferença estruturada entre dois vetores
lllv delta \
  --id1 "vector:abc123" \
  --id2 "vector:def456"
# Retorna: distância, similaridade, tempo decorrido, mudanças de contexto
```

**7. Gerar Narrativa de Workflow**
```bash
# Visualizar a evolução de um workflow ao longo do tempo
lllv narrative \
  --workflow "meu_projeto" \
  --sort-by delta-score  # ou timestamp
  --limit 50
```

**8. Benchmark**
```bash
lllv bench \
  --index ~/.logline/indices/docs.lllv.index \
  --dim 384 \
  --queries 500
```

### 🔌 Uso da API

A API expõe a funcionalidade via REST, ideal para integrações com apps (Next.js, etc.).

**Rodar o Servidor:**
```bash
lllv_api --store ~/.logline/lllv.sqlite --addr 0.0.0.0:8787
```

**Endpoints Disponíveis:**

*   **GET /health**: Verifica o status da API
    ```bash
    curl http://localhost:8787/health
    ```

*   **POST /narrative**: Obtém a narrativa de evolução de um workflow
    ```bash
    curl -X POST http://localhost:8787/narrative \
      -H 'Content-Type: application/json' \
      -d '{"workflow": "meu_workflow"}'
    ```

### 🌐 Novo: UI de Visualização (Fase 5)

**Visualizador de Narrativas Interativo:**

O `lllv` agora inclui uma interface web para visualizar a evolução de workflows ao longo do tempo.

**Como usar:**

1. **Inicie a API com CORS habilitado** (já incluído na versão mais recente):
   ```bash
   lllv_api --store ~/.logline/lllv.sqlite
   ```

2. **Abra o visualizador no navegador:**
   ```bash
   # MacOS/Linux
   open visualizer.html
   
   # Windows
   start visualizer.html
   ```

3. **Digite o nome do workflow** e clique em "Visualizar Narrativa"

**Características do Visualizador:**
- 🎨 Interface moderna e responsíva
- 📊 Timeline interativa com animações
- 📡 Estatísticas em tempo real
- 🎈 Destaque visual para mudanças significativas
- 👥 Exibição de usuários responsáveis
- ⏱️ Cálculo automático de tempo decorrido

**Integração com Aplicações:**

A API `/narrative` retorna JSON estruturado, facilitando integração com:
- Aplicativos React/Vue/Angular
- Dashboards de monitoramento
- Ferramentas de análise de dados
- Sistemas de auditoria

**Exemplo de resposta da API:**
```json
{
  "workflow": "demo-workflow",
  "initial_state": {
    "timestamp": "2025-09-21T10:00:00Z",
    "vector_id": "vector:abc123"
  },
  "timeline": [
    {
      "timestamp": "2025-09-21T10:05:00Z",
      "vector_id": "vector:def456",
      "user": "alice",
      "delta_score": 0.85,
      "similarity_cosine": 0.92,
      "time_diff_secs": 300
    }
  ]
}
```

### 📄 Formato `SpanVec.lllv`

Cada vetor é um documento JSON autocontido e verificável. Veja o schema oficial em `schemas/lllv.schema.json`.

### 📜 Licença

Este projeto é licenciado sob a [Apache License 2.0](LICENSE).