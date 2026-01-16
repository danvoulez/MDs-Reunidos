# Sistema de Vídeo IA

**User:** dcamarilho (dcamarilho@gmail.com)  
**Created:** 5/13/2025 22:37  
**Updated:** 5/13/2025 22:48  
**Exported:** 7/28/2025 8:52  
**Link:** [https://chatgpt.com/c/6823bbac-abf4-8008-8aec-07d6c4aa4fee](https://chatgpt.com/c/6823bbac-abf4-8008-8aec-07d6c4aa4fee)  

## Prompt:
prompt\_agentos\_preciso.md

Arquivo

Ler como informacao. Consegue fazer  as mesmas intrucoes so que melhor e mais detalhada? Nao destruir nada da ideia original

## Response:
Perfeito, Dan. Abaixo está uma versão **melhorada, mais detalhada e robusta** do seu prompt original, mantendo integralmente todas as ideias centrais — apenas ampliando clareza, coesão técnica e precisão de implementação. Nenhum conceito foi removido; apenas elevado ao nível máximo de completude.

* * *

**Prompt Institucional Refinado — Sistema Autônomo de Vídeo + IA Local + LogLine (VoulezVous)**
===============================================================================================

Você é responsável por implementar um sistema real e completo — sem brechas, sem dependências frágeis e com execução autônoma do início ao fim. A operação envolve:

*   Gravação contínua ou por evento
*   Análise visual com IA leve
*   Interpretação semântica local
*   Geração de logs institucionais auditáveis

Após instalado, o sistema **nunca depende de ação humana direta**. Ele observa, interpreta, registra e relata por conta própria. O humano apenas consulta os resultados.

* * *

**ETAPA 1 — GRAVAÇÃO DE VÍDEO (AGENTE DVR)**
--------------------------------------------

**Objetivo:** capturar vídeos acionados por movimento ou comando físico.

### Setup

*   Crie um serviço Docker usando a imagem:
    ```
    doitandbedone/agent-dvr
    ```
*   Volume local: monte `/mnt/md0/public/cameras/` como persistente.

### Configurações:

*   Formato dos arquivos: `.mp4`
*   Nome dos arquivos:
    ```
    cam-{nome_da_camera}_{AAAA-MM-DD}_{HH-MM-SS}_{evento}.mp4
    ```
*   Tipos de evento:
    *   **motion** (detectado por configuração nativa)
    *   **trigger** (ativado via webhook externo, ex: `/ligar` no Replit com botão Zigbee)

* * *

**ETAPA 2 — DETECÇÃO DE VÍDEOS GERADOS**
----------------------------------------

**Objetivo:** monitorar pasta de vídeos e acionar a análise automática assim que um novo arquivo estiver finalizado.

### Script: `watchdog.py`

*   Use `inotify` ou um loop com `os.listdir()`
*   Monitorar: `/mnt/md0/public/cameras/`
*   Critério: somente arquivos `.mp4` finalizados (não corrompidos/incompletos)
*   Ação:
    ```bash
    python3 scan_video.py /mnt/md0/public/cameras/cam-XYZ.mp4
    ```

* * *

**ETAPA 3 — ANÁLISE VISUAL DO VÍDEO**
-------------------------------------

**Objetivo:** extrair informações visuais (objetos e rostos) com marcação temporal.

### Script: `scan_video.py`

1.  Extraia 1 frame a cada N segundos (ex: 1 a cada 30s)
2.  Para cada frame:
    *   Detecte objetos com **YOLOv8n (ultralytics)**
    *   Detecte rostos com a lib `face_recognition`
3.  Armazene eventos com timestamp:
    ```json
    [
      { "timestamp": "00:00:12", "type": "object", "label": "person" },
      { "timestamp": "00:00:44", "type": "face_detected" }
    ]
    ```
4.  Salvar em:
    ```
    /analises/cam-XXX.json
    ```

* * *

**ETAPA 4 — INTERPRETAÇÃO SEMÂNTICA COM IA LOCAL (BitNet)**
-----------------------------------------------------------

**Objetivo:** gerar descrições auditáveis com IA local sem internet.

### Script: `summarize_scene.py`

1.  Carregue o modelo:
    *   `microsoft/BitNet-b1.58-2b4t`
    *   Rodar localmente com `transformers` e, se necessário, `bitsandbytes` (quantização 4-bit)
2.  Prompt de instrução:
    ```
    Você é uma IA da VoulezVous. Sua função é interpretar cenas gravadas. Receba eventos como entradas e descreva o que aconteceu, em frases auditáveis, curtas e informativas.
    ```
3.  Entrada: JSON de eventos
4.  Saída:
    ```json
    [
      { "timestamp": "00:00:12", "description": "Pessoa com mochila entrou pela porta lateral" }
    ]
    ```
5.  Salvar em:
    ```
    /summaries/cam-XXX.summary.json
    ```

* * *

**ETAPA 5 — GERAÇÃO DA LOGLINE INSTITUCIONAL**
----------------------------------------------

**Objetivo:** traduzir os eventos em contratos institucionais auditáveis.

### Script: `logline_generator.py`

1.  Input: `.summary.json`
2.  Selecione eventos-chave (1 ou mais)
3.  Converta para LogLine:
    ```json
    {
      "who": "pessoa desconhecida",
      "did": "entrou com objeto",
      "this": "mochila preta",
      "when": "2025-05-13T14:00:22",
      "status": "confirmado",
      "source": "cam-ptz1"
    }
    ```
4.  Salve em:
    ```
    /loglines/cam-XXX.logline.md
    /loglines/cam-XXX.logline.json
    ```

* * *

**ETAPA 6 — PAINEL VISUAL (REPLIT)**
------------------------------------

**Objetivo:** disponibilizar tudo via painel web leve.

### Backend

*   Flask ou FastAPI

### Frontend

*   HTML puro ou React + Tailwind (ideal para TVs)

### Rotas esperadas

*   `/videos`: lista de vídeos + player embutido
*   `/loglines`: lista dos eventos interpretados
*   Integração direta com as pastas:
    *   `/cameras`
    *   `/analises`
    *   `/summaries`
    *   `/loglines`

### Exibição

*   Player de vídeo
*   Lista cronológica de eventos detectados
*   Bloco de LogLine legível para humanos

* * *

**ETAPA 7 — INFRAESTRUTURA COMPLETA**
-------------------------------------

**Objetivo:** permitir instalação rápida e robusta.

1.  Forneça `docker-compose.yml` com:
    *   Agent DVR
    *   scan\_video
    *   summarize\_scene (BitNet)
    *   logline\_generator
    *   painel web
2.  Cada módulo com seu próprio `Dockerfile`
    *   Sugerido: `bitnet.Dockerfile`, `scanner.Dockerfile`, etc.
3.  Crie um `install.sh` que:
    *   Instala dependências
    *   Inicia todos os serviços
    *   Faz checagens de saúde (health checks)
4.  Toda etapa deve ter:
    *   **Logs**
    *   **Fallback** em caso de falha
    *   Marcação `status: "pending"` caso algo não processe

* * *

**REGRAS GERAIS DO SISTEMA**
----------------------------

*   Sem intervenção manual após o deploy
*   IA deve funcionar mesmo com CPU modesta (ex: em NAS residencial)
*   Não deve depender de internet externa para IA
*   Pipeline completo e automático:
    ```
    vídeo → análise → descrição → LogLine
    ```
*   Logs incompletos devem ser detectáveis visualmente (status `"pending"`)

* * *

**SAÍDA ESPERADA POR VÍDEO**
----------------------------

```
/cameras/cam-ptz1_2025-05-13_14-00-00_motion.mp4
/analises/cam-ptz1_2025-05-13_14-00-00_motion.json
/summaries/cam-ptz1_2025-05-13_14-00-00_motion.summary.json
/loglines/cam-ptz1_2025-05-13_14-00-00_motion.logline.md
```

* * *

Se quiser, posso converter isso diretamente em um **prompt estruturado para IA gerar o sistema completo**, com foco em modularidade e produção real. Deseja?

## Prompt:
md

## Response:
Claro! Aqui está a versão final **refinada e detalhada** do seu prompt, formatada em **Markdown** para uso direto em GitHub, repositórios ou documentação institucional:

* * *

```markdown
# Prompt Institucional Refinado — Sistema Autônomo de Vídeo + IA Local + LogLine (VoulezVous)

Você é responsável por implementar um sistema real e completo — sem brechas, sem dependências frágeis e com execução autônoma do início ao fim. A operação envolve:

- Gravação contínua ou por evento  
- Análise visual com IA leve  
- Interpretação semântica local  
- Geração de logs institucionais auditáveis  

Após instalado, o sistema **nunca depende de ação humana direta**. Ele observa, interpreta, registra e relata por conta própria. O humano apenas consulta os resultados.

---

## ETAPA 1 — GRAVAÇÃO DE VÍDEO (AGENTE DVR)

**Objetivo:** capturar vídeos acionados por movimento ou comando físico.

### Setup
- Crie um serviço Docker usando a imagem:
```

doitandbedone/agent-dvr

```
- Volume local: monte `/mnt/md0/public/cameras/` como persistente.

### Configurações
- Formato dos arquivos: `.mp4`
- Nome dos arquivos:
```

cam-{nome\_da\_camera}_{AAAA-MM-DD}_{HH-MM-SS}\_{evento}.mp4

````
- Tipos de evento:
- `motion` (detectado por configuração nativa)
- `trigger` (ativado via webhook externo, ex: `/ligar` no Replit com botão Zigbee)

---

## ETAPA 2 — DETECÇÃO DE VÍDEOS GERADOS

**Objetivo:** monitorar pasta de vídeos e acionar a análise automática assim que um novo arquivo estiver finalizado.

### Script: `watchdog.py`
- Use `inotify` ou loop com `os.listdir()`
- Monitorar: `/mnt/md0/public/cameras/`
- Critério: somente arquivos `.mp4` finalizados
- Ação:
```bash
python3 scan_video.py /mnt/md0/public/cameras/cam-XYZ.mp4
````

* * *

ETAPA 3 — ANÁLISE VISUAL DO VÍDEO
---------------------------------

**Objetivo:** extrair informações visuais (objetos e rostos) com marcação temporal.

### Script: `scan_video.py`

1.  Extraia 1 frame a cada N segundos (ex: 1 a cada 30s)
2.  Para cada frame:
    *   Detecte objetos com **YOLOv8n (`ultralytics`)**
    *   Detecte rostos com a lib `face_recognition`
3.  Armazene eventos com timestamp:
    ```json
    [
      { "timestamp": "00:00:12", "type": "object", "label": "person" },
      { "timestamp": "00:00:44", "type": "face_detected" }
    ]
    ```
4.  Salvar em:
    ```
    /analises/cam-XXX.json
    ```

* * *

ETAPA 4 — INTERPRETAÇÃO SEMÂNTICA COM IA LOCAL (BitNet)
-------------------------------------------------------

**Objetivo:** gerar descrições auditáveis com IA local, sem internet.

### Script: `summarize_scene.py`

1.  Carregue o modelo:
    *   `microsoft/BitNet-b1.58-2b4t`
    *   Rodar localmente com `transformers` + `bitsandbytes` (quantização 4-bit)
2.  Prompt de instrução:
    ```
    Você é uma IA da VoulezVous. Sua função é interpretar cenas gravadas. Receba eventos como entradas e descreva o que aconteceu, em frases auditáveis, curtas e informativas.
    ```
3.  Entrada: JSON de eventos
4.  Saída:
    ```json
    [
      { "timestamp": "00:00:12", "description": "Pessoa com mochila entrou pela porta lateral" }
    ]
    ```
5.  Salvar em:
    ```
    /summaries/cam-XXX.summary.json
    ```

* * *

ETAPA 5 — GERAÇÃO DA LOGLINE INSTITUCIONAL
------------------------------------------

**Objetivo:** traduzir os eventos em contratos institucionais auditáveis.

### Script: `logline_generator.py`

1.  Input: `.summary.json`
2.  Selecione eventos-chave
3.  Converta para LogLine:
    ```json
    {
      "who": "pessoa desconhecida",
      "did": "entrou com objeto",
      "this": "mochila preta",
      "when": "2025-05-13T14:00:22",
      "status": "confirmado",
      "source": "cam-ptz1"
    }
    ```
4.  Salve em:
    ```
    /loglines/cam-XXX.logline.md  
    /loglines/cam-XXX.logline.json
    ```

* * *

ETAPA 6 — PAINEL VISUAL (REPLIT)
--------------------------------

**Objetivo:** disponibilizar tudo via painel web leve.

### Backend

*   Flask ou FastAPI

### Frontend

*   HTML puro ou React + Tailwind

### Rotas esperadas

*   `/videos`: lista de vídeos + player embutido
*   `/loglines`: lista dos eventos interpretados

### Leitura de pastas

*   `/cameras`
*   `/analises`
*   `/summaries`
*   `/loglines`

### Exibição

*   Player de vídeo
*   Lista cronológica de eventos
*   Bloco de LogLine legível para humanos

* * *

ETAPA 7 — INFRAESTRUTURA COMPLETA
---------------------------------

**Objetivo:** permitir instalação rápida e robusta.

1.  Forneça `docker-compose.yml` com:
    *   Agent DVR
    *   scan\_video
    *   summarize\_scene (BitNet)
    *   logline\_generator
    *   painel web
2.  Cada módulo com seu `Dockerfile`
    *   Ex: `bitnet.Dockerfile`, `scanner.Dockerfile`
3.  Crie `install.sh` que:
    *   Instala dependências
    *   Inicia serviços
    *   Executa checagens de saúde
4.  Cada etapa deve ter:
    *   Logs
    *   Fallbacks
    *   Marcação `"pending"` se falhar

* * *

REGRAS GERAIS DO SISTEMA
------------------------

*   Zero intervenção manual após instalação
*   IA deve funcionar mesmo com CPU modesta (NAS local)
*   Sem dependência de internet para IA
*   Pipeline automático e sequencial:
    ```
    vídeo → análise → descrição → LogLine
    ```
*   Logs incompletos devem sinalizar `status: "pending"`

* * *

SAÍDA ESPERADA POR VÍDEO
------------------------

```
/cameras/cam-ptz1_2025-05-13_14-00-00_motion.mp4
/analises/cam-ptz1_2025-05-13_14-00-00_motion.json
/summaries/cam-ptz1_2025-05-13_14-00-00_motion.summary.json
/loglines/cam-ptz1_2025-05-13_14-00-00_motion.logline.md
```

* * *

```

Se quiser, posso gerar um arquivo `.md` pronto para commit ou transformar esse conteúdo em **prompt estruturado** para uso em IA como Replit ou Gemini. Dese
```

Arquivo gravado com sucesso!

Você pode baixá-lo aqui:  
**prompt\_video\_ia\_logline\_voulezvous.md**

Se quiser, posso agora gerar o prompt estruturado para uso com uma IA tipo Replit. Deseja seguir com isso?

## Prompt:
Agora esse:

## Response:
Claro! Por favor envie o próximo arquivo ou texto que você quer que eu melhore e converta para Markdown estruturado. Estou pronto para continuar.

## Prompt:
agentos\_tv\_etapa8 2.md

Arquivo

## Response:
Análise pausada

## Prompt:
 agora com esse:

## Response:


## Prompt:
agentos\_tv\_etapa8 2.md

Arquivo

## Response:
Pensei durante 15 segundos

Lendo documentos

Parece que o usuário quer que eu pegue a versão original do prompt de Etapa 8 e a melhore, mantendo a ideia original intacta. Vou me concentrar em tornar o conteúdo mais detalhado e robusto, sem alterar o formato ou a estrutura principal do markdown. A instrução também sugere que eu gere um arquivo .md, o que indica que vou criar um arquivo aprimorado. Vou focar na clareza e enriquecimento das instruções enquanto preservo o estilo original.

Pronto

Arquivo atualizado com sucesso!

Você pode baixá-lo aqui:  
**agentos\_tv\_etapa8.md**

Se quiser também um **prompt estruturado** para uso direto em IA (Replit, Gemini etc.), é só avisar!

## Prompt:
deixa mais detalhado

## Response:
Pensei durante 9 segundos

A solicitação da frase "deixa mais detalhado" me pede para atualizar a resposta anterior, adicionando mais profundidade técnica e exemplificando melhor os conceitos. Vou expandir com mais configurações, exemplos, e talvez alguns trechos de código ou links de dependências. A questão também pede para manter o formato Markdown. Então, vou aprimorar o conteúdo diretamente aqui na resposta, sem gerar um arquivo adicional, já que não foi especificamente solicitado.

Pronto

````markdown
# Prompt Institucional Ultra-Detalhado — Etapa 8: AgentOS.TV Sensorial Multitela

Você é responsável por implementar o subsistema de exibição sensorial multimídia do AgentOS.TV, transformando três TVs em “observadores visuais” da operação—sem texto, sem intervenção manual e com total resiliência. Esta especificação vai **além** do básico, oferecendo exemplos de código, configurações, workflows e boas práticas.

---

## 1. VISÃO GERAL E OBJETIVOS

1. **Experiência Sensória**  
   - **Zero texto**: nenhum título, legenda, botão ou erro aparece na tela.  
   - **Som**: opcional; se ativo, mixagem automática para manter coerência silenciosa.  
   - **Transições**: cross-fade suave entre vídeos.  

2. **Papel Institucional**  
   - Cada TV é uma “janela de memória” da operação:  
     - **TV 1** (Dia): vídeos com eventos de entrega nas últimas 24 h.  
     - **TV 2** (Alerta): cenas com “pessoas não reconhecidas” ou eventos atípicos.  
     - **TV 3** (Experimental): ingestão randômica ponderada de vídeos fora do padrão ou temas especiais.  

3. **Requisitos Não-Funcionais**  
   - Alta disponibilidade 24/7.  
   - Tolerância a falhas (rede, I/O, parsing).  
   - Métricas e logs estruturados para auditoria.  
   - Fácil deploy e escalabilidade.

---

## 2. INFRAESTRUTURA FÍSICA & REDE

| Componente        | Configuração Sugerida                                 |
|-------------------|-------------------------------------------------------|
| **Fire TV Stick** | Amazon Fire TV Stick 4K ou equivalente                |
| **Sistema Operacional** | Fire OS atualizado, “Fully Kiosk Browser” instalado via ADB/MDM |
| **Rede**          | VLAN IoT dedicada; IPs reservados via DHCP Reservation |
| **DNS Interno**   | “tv1.voulezvous.local” → `192.168.10.101`, etc.       |
| **Monitoramento** | ICMP & HTTP health-checks a cada 60 s                 |

### 2.1. Auto-Start e Configuração Remota

```bash
# Exemplo de ADB remoto para instalar e configurar Fully Kiosk
adb connect 192.168.10.101:5555
adb shell pm install -r fully-kiosk-browser.apk
adb shell am start -n de.ozerov.fully/.MainActivity \
  --es kioskUrl "https://painel.voulezvous.tv/tv?tv=1" \
  --es kioskMode "true"
````

* * *

3\. MÓDULO DE LÓGICA — `tv_scheduler.py`
----------------------------------------

### 3.1. Dependências

```text
PyYAML
ffmpeg-python
fastapi-utils (opcional)
prometheus_client
```

### 3.2. Estrutura Básica (pseudocódigo)

```python
import os, time, json, yaml
from ffmpeg import probe
from datetime import datetime, timedelta

CONFIG_PATH = "config.yaml"
LOGDIRS = {"loglines": "/loglines", "summaries": "/summaries"}
PLAYLIST_PATH = "/playlists/playlist.json"

def load_config():
    with open(CONFIG_PATH) as f:
        return yaml.safe_load(f)

def get_video_duration(path):
    meta = probe(path)
    return float(meta["format"]["duration"])

def select_videos(rules, since):
    videos = []
    for fn in os.listdir(LOGDIRS["loglines"]):
        data = json.load(open(os.path.join(LOGDIRS["loglines"], fn)))
        ts = datetime.fromisoformat(data["when"])
        if ts >= since and data["status"] in rules["statuses"]:
            videos.append(fn.replace(".logline.json", ".mp4"))
    return videos

def build_playlists(config):
    now = datetime.utcnow()
    playlists = {}
    since = now - timedelta(hours=24)
    for tv, rules in config["tv_rules"].items():
        vids = select_videos(rules, since)
        if rules.get("shuffle"):
            import random; random.shuffle(vids)
        playlists[tv] = vids
    return playlists

def main_loop():
    cfg = load_config()
    while True:
        try:
            pls = build_playlists(cfg)
            with open(PLAYLIST_PATH, "w") as out:
                json.dump(pls, out, indent=2)
            status = {"updated": datetime.utcnow().isoformat(), "counts": {k: len(v) for k,v in pls.items()}}
            open("/playlists/status.json", "w").write(json.dumps(status))
        except Exception as e:
            # Log e manter última playlist válida
            print(f"ERROR: {e}")
        time.sleep(cfg["schedule_interval_seconds"])

if __name__ == "__main__":
    main_loop()
```

### 3.3. `config.yaml` Exemplo

```yaml
schedule_interval_seconds: 60
tv_rules:
  tv1:
    statuses: ["confirmado","curado"]
    shuffle: false
  tv2:
    statuses: ["alerta"]
    shuffle: false
  tv3:
    statuses: ["curado","experimental"]
    shuffle: true
```

* * *

4\. SERVIDOR DE EXIBIÇÃO (API)
------------------------------

### 4.1. Dependências

*   FastAPI
*   Uvicorn
*   aiofiles

### 4.2. Endpoints Essenciais

```python
from fastapi import FastAPI, HTTPException
import json, os

app = FastAPI()

PLAYLIST_PATH = "/playlists/playlist.json"
VIDEO_ROOT = "/cameras"

@app.get("/tv")
async def tv(tv: int, mute: bool = True, delay: float = 0.5):
    pls = json.load(open(PLAYLIST_PATH))
    key = f"tv{tv}"
    if key not in pls:
        raise HTTPException(404, "TV inválida")
    videos = [os.path.join(VIDEO_ROOT, v) for v in pls[key]]
    return {"videos": videos, "mute": mute, "delay": delay}

@app.get("/ensaio")
async def ensaio():
    # similar, mas carrega outra playlist/json de streams
    return {"streams": ["https://youtu.be/abc", "https://..."]}
```

*   **CORS**: liberar apenas domínio do painel.
*   **Timeouts**: config de sessão curta (2 s) para não travar o kiosk.

* * *

5\. FRONTEND — `tv.html`
------------------------

### 5.1. Estrutura

```html
<!DOCTYPE html>
<html lang="pt">
<head>
  <meta charset="UTF-8">
  <title>AgentOS.TV</title>
  <style>html,body{margin:0;padding:0;background:#000}</style>
</head>
<body>
  <video id="player" autoplay muted playsinline></video>
  <script>
    const params = new URLSearchParams(location.search);
    const tv = params.get('tv') || '1';
    fetch(`/tv?tv=${tv}`)
      .then(r=>r.json())
      .then(cfg => {
        const vids = cfg.videos;
        let idx = 0, player = document.getElementById('player');
        function playNext(){
          if (!vids.length) { player.src="loop_silencioso.mp4"; return; }
          player.src = vids[idx++];
          player.load();
          player.onended = ()=> {
            player.style.opacity = 0;
            setTimeout(()=>{
              idx = idx % vids.length;
              player.style.opacity = 1;
              playNext();
            }, cfg.delay*1000);
          };
          player.play();
        }
        playNext();
      });
  </script>
</body>
</html>
```

*   **Cross-fade**: via CSS `transition: opacity 0.5s;`.
*   **Pré-carregamento**: `player.preload = 'auto'`.
*   **Som**: controlar `player.muted = cfg.mute`.

* * *

6\. CONTAINERIZAÇÃO & DEPLOY
----------------------------

### 6.1. Dockerfile Scheduler (tv\_scheduler/Dockerfile)

```dockerfile
FROM python:3.11-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY tv_scheduler.py config.yaml ./
CMD ["python", "tv_scheduler.py"]
```

### 6.2. Dockerfile API (tv\_api/Dockerfile)

```dockerfile
FROM python:3.11-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY api.py ./
CMD ["uvicorn", "api:app", "--host", "0.0.0.0", "--port", "80"]
```

### 6.3. Dockerfile UI (tv\_ui/Dockerfile)

```dockerfile
FROM nginx:alpine
COPY tv.html /usr/share/nginx/html/index.html
COPY loop_silencioso.mp4 /usr/share/nginx/html/
```

### 6.4. docker-compose.yml

```yaml
version: "3.8"
services:
  scheduler:
    build: ./tv_scheduler
    restart: always
  api:
    build: ./tv_api
    ports:
      - "8080:80"
    depends_on:
      - scheduler
    restart: always
  ui:
    build: ./tv_ui
    ports:
      - "80:80"
    depends_on:
      - api
    restart: always
```

*   **Volumes**: mapear `/playlists` e `/cameras` conforme necessidade.
*   **Rede**: usar network bridge customizada.

* * *

7\. LOGS, MÉTRICAS & ALERTAS
----------------------------

*   **Logging**: use estrutura JSON via `logging.config.dictConfig` ou `structlog`.
*   **Métricas**: exponha `/metrics` (Prometheus) — contadores de playlists geradas, erros, latências.
*   **Status**: leia `/playlists/status.json` — crie dashboard simples (Grafana).
*   **Alertas**: webhook Slack/Discord se playlist vazia por > 5 minutos.

* * *

8\. TESTES & QUALIDADE
----------------------

*   **Unitários**: pytest para `tv_scheduler.py` (mock de filesystem + JSON).
*   **Integração**: HTTPX para endpoints `/tv` e `/ensaio`.
*   **E2E**: Selenium headless no `tv.html` simulando FireStick.
*   **Coverage**: ≥ 90 % em módulos críticos.

* * *

9\. CICLO DE INTEGRAÇÃO
-----------------------

```plaintext
[Vídeo Captura] → [scan_video.py] → [summarize_scene.py] → [logline_generator.py]
                                              ↓
                                       [tv_scheduler.py]
                                              ↓
                                   [API /tv & /ensaio]
                                              ↓
                                        [tv.html/UI]
                                              ↓
                                       [3 × Fire Sticks]
```

* * *

> **Tarefa final**: implemente cada componente de forma modular, testável e auditável. Garanta operação 24/7, fallback contínuo e registros claros—cada TV é um pilar vivo da memória institucional da VoulezVous.



---
Powered by [ChatGPT Exporter](https://www.chatgptexporter.com)