# LogLineOS v0 — Escopo Fechado & Release Checklist

**One-liner do v0:** *“Instala em 1 comando, roda um contrato-exemplo, gera spans versionados e mostra a timeline local — tudo offline, em Mac/Ubuntu.”*

---

## 1) Escopo do v0 (MVP mesmo)

### 1.1 Instalação & limpeza
- `curl | bash` **com checksum** (sha256 no README).
- Suporte **macOS + Ubuntu** (`brew`/`apt`), **idempotente**.
- **`logline uninstall`** remove binários, serviços e caches.  
**DoD:** `time bash install.sh` < 60s; `uninstall` zera estado.

### 1.2 CLI mínima
Subcomandos obrigatórios:
- `logline run <file.logline>` → executa, imprime resultado e **emite spans**.
- `logline compile <file.logline>` → valida sintaxe e gera **WASM-dummy**.
- `logline spans tail [--filter op=...]` → segue JSONL com filtro simples.
- `logline spans validate <file>` → valida contra **schema v0.1**.
- `logline doctor` → checa deps/paths/portas/permissões.
- `logline version` / `help`.  
**DoD:** Help claro; **exit codes** padronizados (0 ok, 2 usage, 10 deps, 20 compile).

### 1.3 Spans confiáveis (local)
- **Schema v0.1 (JSONL):** `span_id, ts, op, status, duration_ms, attrs{}`.
- Escrita em `~/.logline/spans/main.jsonl`, **rotação diária + compress**.
- **Sem rede por padrão**; export OTLP fica p/ v0.1.  
**DoD:** `spans validate` passa; rotação cria `main-YYYYMMDD.jsonl.gz`.

### 1.4 Serviço local (opcional, simples)
- Daemon **systemd/launchd** chamando `scripts/start.sh`.
- Endpoint **`/healthz`** em `127.0.0.1:8080` → `{status:"ok"}`.
- **Logrotate** 7 dias.  
**DoD:** `systemctl is-active loglineos` = active; `curl /healthz` = ok.

### 1.5 Exemplos (3 arquivos)
- **01-hello.logline** — retorna `42` (ou soma) + 3 spans (`parse/exec/result`).
- **02-contract.logline** — demonstra “guardrail” simples (limite de recurso).
- **03-timeline.logline** — 2 operações encadeadas com `attrs` e `duration`.  
**DoD:** `make demo` roda os 3, imprime resultados e aponta spans gerados.

### 1.6 Docs enxutos
- **README Quickstart (1-min)**, **FAQ curta**, **CHANGELOG**, **LICENSE**.
- GIF/Asciinema 30–45s: instalar → rodar → tail de spans.  
**DoD:** dev novo reproduz em **<5 minutos**.

---

## 2) Fora de escopo (v0.1+)
Homebrew Tap, `.deb`, Terraform/DO, OTLP/collector, parser formal/EBNF, dashboards, alertas, site Docusaurus.

---

## 3) Roteiro de demo (90s)
1. `bash <(curl -fsSL https://.../install.sh)`  
2. `logline run examples/01-hello.logline` → “Resultado: 42”  
3. `logline spans tail` → ver `op=parse/exec/result` c/ `duration_ms`  
4. `logline doctor` → tudo ok  
5. (opcional) `curl -s localhost:8080/healthz` → `{status:"ok"}`

---

## 4) Métricas de sucesso
- **TTFS** (Time To First Success) ≤ **3 min**.
- **Erro de instalação** < **1%** (macOS/Ubuntu limpos).
- **Latência local** do `run 01-hello` < **150 ms** média.
- **Zero rede** por padrão (verificável via `doctor`).
- **100%** dos spans válidos no schema v0.1.

---

## 5) Sequência de entrega (1 sprint, 1–2 semanas)
1. **D1–D2:** shell hygiene + installer/uninstaller + `doctor`.
2. **D3–D4:** CLI subcomandos + schema v0.1 + writer/rotação.
3. **D5:** exemplos 01/02/03 + `spans validate/tail`.
4. **D6:** daemon + `/healthz` + logrotate.
5. **D7:** README/FAQ/CHANGELOG/Asciinema + corte de arestas.
6. **D8:** **Release v0.0.1** (tarball + SHA256) + guia de demo.

---

## 6) Release Checklist (marque tudo antes de publicar)

### 6.1 Instalação
- [ ] `install.sh` idempotente, com `sha256sum` verificado.
- [ ] `logline uninstall` remove binários, serviços e caches.
- [ ] Testado em **macOS** (Intel/ARM) e **Ubuntu 22.04/24.04**.

### 6.2 CLI & UX
- [ ] `run/compile/spans/doctor/version/help` implementados.
- [ ] `exit codes` documentados e cobertos por testes.
- [ ] `--verbose/--quiet` funcionando.

### 6.3 Spans
- [ ] `docs/spec/spans.schema.json` publicado.
- [ ] `spans tail|validate` operam em arquivos >10MB.
- [ ] Rotação diária + compress validada.

### 6.4 Serviço
- [ ] systemd/launchd ativo e resiliente (Restart=always).
- [ ] `/healthz` responde `{status:"ok"}` localmente.
- [ ] logrotate aplicado (retenção 7 dias).

### 6.5 Exemplos & Docs
- [ ] 3 exemplos geram spans coerentes (parse/exec/result).
- [ ] README (Quickstart 1-min), FAQ, LICENSE, CHANGELOG.
- [ ] GIF/Asciinema ancorado no README.

### 6.6 Artefatos de release
- [ ] Tarball **v0.0.1** com **SHA256**.
- [ ] Notas do release com **roteiro de demo** e **TTFS** observado.
- [ ] Link para **issues conhecidas** (se houver).

---

## 7) Aceitação (Go/No-Go)
- [ ] Demo completa em < 5 min num ambiente limpo (Mac e Ubuntu).  
- [ ] TTFS ≤ 3 min; latência `run 01-hello` < 150 ms.  
- [ ] Zero chamadas de rede no default (inspecionado).  
- [ ] 100% spans válidos no schema v0.1.
