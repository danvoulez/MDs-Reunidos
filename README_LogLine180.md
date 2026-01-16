# LogLine180 — Versão Oficial Estável (v1.80)

## 🎯 Descrição
LogLine180 é a versão unificada e estável do motor de orquestração VoulezVous.tv. Ele integra todos os agentes, motores, planejamento, aprendizado e execução autônoma de conteúdo audiovisual 24/7.

## 📦 Componentes Inclusos

### 🧠 Motor (Rust)
- logline_motor.rs — Core runtime de execução de spans
- span_templates/ — Modelos de plano, download, edição, streaming, feedback

### 🤖 Agentes (Go)
- agent_planner.go — Planejamento estratégico via LLM
- agent_crawler.go — Busca e download de vídeos/músicas
- agent_editor.go — Edição automática com FFmpeg
- agent_streamer.go — Streaming contínuo HLS

### ⚙️ Configuração
- docker-compose.yml — Infraestrutura local e Railway
- Modelfile — Configuração para Ollama
- setup.sh / setup.bat — Instalação automática
- Makefile — Build e automação

### 🧬 LLM Local (Opcional)
- llm_server.go — LLM via GGUF/wasm isolado
- Dockerfile.llm_server — Container independente

## ♾️ Ciclo Eterno
```
Plan → Schedule → Crawl → Download → Edit → Stream → Feedback → Learn → Plan...
```

## 📁 Estrutura de Diretórios

- `/runtime` — Toda a execução de spans, agentes e UI
- `/plans` — Planos gerados automaticamente
- `/raw_assets` — Conteúdos brutos (vídeo e música)
- `/processed` — Conteúdos editados e prontos para streaming
- `/logs` — Monitoramento de erro e feedback
- `/assets` — Fallbacks e mídia default
- `.env.example` — Configuração ambiente padrão

## ✅ Status
Versão validada, empacotada e funcional como:

- `.tar.gz` (Unix)
- `.deb` (Linux)
- `.app` (macOS)
- `.msi` (Windows)

Você pode literalmente esquecer que existe: o sistema vive, aprende e opera sozinho.

## 🔖 Assinatura
Versão: `v1.80-stable`
Data: 2025-08-20
Responsável: Daniel Amarilho