# VoulezVous.tv — Instalação Institucional

Sistema de streaming automatizado com inteligência artificial, edição e planejamento autônomos — otimizado para conteúdo adulto, com fallback local e web privado, seguro e resiliente.

---

## 🚀 Requisitos

- Docker + Docker Compose
- Railway CLI (opcional, para deploy remoto)
- Ollama instalado localmente (opcional)
- 2GB RAM disponíveis
- Porta 8080 e 9000 livres

---

## 📦 Conteúdo do Pacote

```
voulezvous_installer/
├── runtime/                     # Motor completo LogLine180 com agentes
├── llm_server.go                # Servidor fallback LLM em Go
├── Dockerfile.llm_server        # Dockerfile Railway
├── plan_default.json            # Plano de backup
├── docker-compose.yml           # Infraestrutura local
├── .env.example                 # Configuração do ambiente
├── setup.sh                     # Instalador principal
```

---

## 🛠️ Instalação (local)

```bash
git clone https://github.com/voulezvous/voulezvous_installer.git
cd voulezvous_installer
bash setup.sh
```

---

## ☁️ Instalação (Railway - Fallback LLM)

```bash
cd voulezvous_installer
railway init
railway up -d
```

---

## 🔄 Ciclo Operacional

1. `agent_planner` planeja novo vídeo com LLM local ou fallback
2. `agent_crawler` busca vídeo e música online conforme plano
3. `agent_editor` edita, corta e cria playlist `.m3u8`
4. `agent_streamer` transmite via HLS contínuo
5. `motor_rust` orquestra spans, estado e aprendizado

---

## 📊 Monitoramento

```bash
make monitor     # Mostra estado dos spans
make trigger     # Força um ciclo manual
make logs        # Mostra logs do motor e agentes
```

---

## 🔐 Observações Legais

- Nenhum conteúdo é enviado a APIs externas
- Toda lógica LLM usa Ollama local ou fallback isolado
- Infra 100% permissiva e privada