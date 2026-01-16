# LogLineOS_Unified

Sistema operacional computável para execução institucional, trajectories, spans e integração nativa com LLMs.  
Esta unificação consolida todas as versões do VVTV, CLI Foundation, Installer, App e LogLine Motor em um único repositório operacional.

---

## 📦 Estrutura

- `apps/` — Interfaces web, admin e mobile.
- `api/` — Lógica de negócio, controladores e rotas.
- `motor/` — Núcleo computacional em Rust (core, folding, workflow).
- `cli/` — CLI oficial (`vv`), com comandos interativos.
- `installer/` — Bootstrap, `.env`, docker-compose e Makefile.
- `llm/` — Modelos, prompts e servidor TypeScript.
- `spans/` — Logger de esforço, auditoria e métricas.
- `vault/` — Cofre seguro, autenticação e chaves.
- `scaffold/` — Geradores e templates.
- `configs/` — Arquivos de planejamento e parâmetros.
- `release/` — Scripts de release final e empacotamento.
- `docs/` — Documentação institucional, técnica e instaladores.

---

## 🚀 Instalação

```bash
git clone https://github.com/voulezvous/LogLineOS_Unified.git
cd LogLineOS_Unified
cp installer/env.example .env
make install
vv install
```

---

## 🧪 CLI `vv` — Comandos disponíveis

- `vv install` → Instala o sistema completo
- `vv run` → Executa o servidor API + UI + LLM
- `vv span` → Inicia logger de trajetória
- `vv simulate` → Executa simulação computável
- `vv deploy` → Empacota release
- `vv init` → Cria nova aplicação dentro do ecossistema
- `vv vault` → Gerencia autenticação e cofre
- `vv prompt` → Testa prompt com LLM local
- `vv scaffold` → Gera novo módulo baseado em template

---

## 🧠 Sobre

Este projeto é parte do ecossistema **LogLine**, um sistema de execução computável por esforço acumulado, spans, enzimas e trajetórias humanas ou científicas.  
Desenvolvido como fundação do `LogLineOS` e do `Minicontratos`.

Para mais informações: [https://voulezvous.tv](https://voulezvous.tv)