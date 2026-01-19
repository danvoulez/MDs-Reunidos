# Setup Guide: macOS Remote Observability System

Este guia completo irá ajudá-lo a configurar o sistema de observabilidade, intervenção e controle remoto para macOS.

## Índice

1. [Pré-requisitos](#pré-requisitos)
2. [Instalação](#instalação)
3. [Configuração de Rede](#configuração-de-rede)
4. [Configuração do Servidor](#configuração-do-servidor)
5. [Configuração do Agente (Mac mini)](#configuração-do-agente-mac-mini)
6. [Primeiro Teste](#primeiro-teste)
7. [Deploy em Produção](#deploy-em-produção)
8. [Troubleshooting](#troubleshooting)

---

## Pré-requisitos

### No Mac mini (Agente):
- macOS 11 (Big Sur) ou superior
- Rust 1.70+ instalado
- Acesso à internet
- 500MB de espaço livre

### No Servidor:
- Linux (Ubuntu 22.04 recomendado) ou macOS
- Rust 1.70+ instalado
- 2GB RAM mínimo
- 10GB de espaço em disco

### Instalação do Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

---

## Instalação

### 1. Clone o Repositório

```bash
git clone https://github.com/danvoulez/MDs-Reunidos.git
cd MDs-Reunidos/lllv
```

### 2. Build do Projeto

```bash
# Build de todos os componentes
cargo build --release

# Ou build individual:
cargo build --release -p macos_agent
cargo build --release -p macos_server
```

Os binários estarão em `target/release/`:
- `macos-agent` - Agente para macOS
- `macos-server` - Servidor central

---

## Configuração de Rede

Você tem várias opções para conectar o Mac mini ao servidor. Escolha a que melhor se adapta ao seu cenário.

### Opção 1: Tailscale (Recomendado - Mais Fácil)

#### Vantagens:
✅ Zero configuração de rede
✅ Funciona através de NAT/firewalls
✅ Criptografia E2E automática
✅ Gratuito para uso pessoal (até 20 dispositivos)

#### Setup:

1. **Crie uma conta no Tailscale**:
   - Acesse https://tailscale.com
   - Faça login com Google/GitHub

2. **Instale no Mac mini**:
   ```bash
   # Usando Homebrew
   brew install tailscale

   # Inicie e conecte
   sudo tailscale up
   ```

3. **Instale no Servidor**:
   ```bash
   # Ubuntu/Debian
   curl -fsSL https://tailscale.com/install.sh | sh
   sudo tailscale up
   ```

4. **Obtenha os IPs**:
   ```bash
   # No Mac mini
   tailscale ip -4
   # Exemplo output: 100.64.0.1

   # No Servidor
   tailscale ip -4
   # Exemplo output: 100.64.0.2
   ```

5. **Configure os arquivos de config** usando esses IPs (veja seção Configuração).

### Opção 2: WireGuard (Máximo Controle)

#### Vantagens:
✅ 100% self-hosted
✅ Altíssima performance
✅ Código auditável

#### Setup:

1. **Instale WireGuard**:
   ```bash
   # macOS
   brew install wireguard-tools

   # Ubuntu
   sudo apt install wireguard
   ```

2. **Gere chaves**:
   ```bash
   # No servidor
   wg genkey | tee server_private.key | wg pubkey > server_public.key

   # No Mac mini
   wg genkey | tee client_private.key | wg pubkey > client_public.key
   ```

3. **Configure o servidor** (`/etc/wireguard/wg0.conf`):
   ```ini
   [Interface]
   PrivateKey = <server_private.key>
   Address = 10.0.0.1/24
   ListenPort = 51820

   [Peer]
   PublicKey = <client_public.key>
   AllowedIPs = 10.0.0.2/32
   ```

4. **Configure o cliente** (Mac mini):
   ```ini
   [Interface]
   PrivateKey = <client_private.key>
   Address = 10.0.0.2/24

   [Peer]
   PublicKey = <server_public.key>
   Endpoint = <server-public-ip>:51820
   AllowedIPs = 10.0.0.1/32
   PersistentKeepalive = 25
   ```

5. **Inicie as conexões**:
   ```bash
   # Servidor
   sudo wg-quick up wg0

   # Cliente
   sudo wg-quick up wg0
   ```

### Opção 3: Cloudflare Tunnel (Sem IP Público)

#### Vantagens:
✅ Não precisa de IP público
✅ DDoS protection incluso
✅ Fácil configuração

#### Setup:

1. **Instale cloudflared no Mac mini**:
   ```bash
   brew install cloudflare/cloudflare/cloudflared
   ```

2. **Faça login**:
   ```bash
   cloudflared tunnel login
   ```

3. **Crie um tunnel**:
   ```bash
   cloudflared tunnel create mac-mini-tunnel
   ```

4. **Configure** (`~/.cloudflared/config.yml`):
   ```yaml
   tunnel: mac-mini-tunnel
   credentials-file: /Users/you/.cloudflared/<tunnel-id>.json

   ingress:
     - hostname: macos-agent.yourdomain.com
       service: http://localhost:50051
     - service: http_status:404
   ```

5. **Rode o tunnel**:
   ```bash
   cloudflared tunnel run mac-mini-tunnel
   ```

### Opção 4: Rede Local (Teste/Desenvolvimento)

Se o Mac mini e o servidor estão na mesma rede local:

1. **Descubra o IP do servidor**:
   ```bash
   ip addr show  # Linux
   ifconfig      # macOS
   ```

2. **Use o IP local** (ex: `192.168.1.100`) nos arquivos de configuração.

---

## Configuração do Servidor

### 1. Gere o arquivo de configuração

```bash
cd lllv
./target/release/macos-server --generate-config

# Isto cria server.toml com valores padrão
```

### 2. Edite o arquivo `server.toml`

```toml
grpc_bind_addr = "0.0.0.0:50051"
http_bind_addr = "0.0.0.0:8080"
web_bind_addr = "0.0.0.0:3000"

enable_auth = true
jwt_secret = "mude-isto-para-algo-secreto-e-aleatorio"

log_level = "info"
enable_prometheus = true
```

### 3. Inicie o servidor

```bash
./target/release/macos-server -c server.toml

# Ou com logs verbose:
./target/release/macos-server -c server.toml --verbose
```

Você deverá ver:
```
🚀 Starting macOS Server...
🎯 Starting gRPC server on 0.0.0.0:50051
🌐 Starting HTTP API server on 0.0.0.0:8080
✅ All servers started successfully
```

### 4. Teste a API REST

```bash
curl http://localhost:8080/health

# Deve retornar:
# {"healthy":true,"timestamp":1234567890}
```

---

## Configuração do Agente (Mac mini)

### 1. Gere o arquivo de configuração

```bash
cd lllv
./target/release/macos-agent --generate-config

# Isto cria agent.toml
```

### 2. Edite o arquivo `agent.toml`

```toml
agent_id = "mac-mini-001"

# Use o IP do Tailscale/WireGuard/Cloudflare
server_endpoint = "http://100.64.0.2:50051"  # Tailscale
# OU
# server_endpoint = "http://10.0.0.1:50051"  # WireGuard
# OU
# server_endpoint = "http://192.168.1.100:50051"  # Local

auth_token = "opcional-por-enquanto"

metrics_interval_secs = 5

enable_screenshots = true
enable_command_execution = true

command_whitelist = [
    "echo",
    "ls",
    "ps",
    "df",
    "uptime",
]

log_level = "info"
```

### 3. Inicie o agente

```bash
./target/release/macos-agent -c agent.toml

# Ou com logs verbose:
./target/release/macos-agent -c agent.toml --verbose
```

Você deverá ver:
```
🚀 Starting macOS Agent...
Agent ID: mac-mini-001
Server endpoint: http://100.64.0.2:50051
🔌 Connecting to server: http://100.64.0.2:50051
✅ Connected to server
📊 Metrics sent successfully
```

---

## Primeiro Teste

### 1. Verifique a conexão

No servidor, consulte a API:

```bash
# Liste agentes conectados
curl http://localhost:8080/api/agents

# Deve retornar algo como:
# {
#   "success": true,
#   "data": [
#     {
#       "agent_id": "mac-mini-001",
#       "hostname": "MacMini.local",
#       "last_seen": 1234567890,
#       "is_healthy": true
#     }
#   ]
# }
```

### 2. Veja métricas do agente

```bash
curl http://localhost:8080/api/agents/mac-mini-001/metrics

# Retorna:
# {
#   "success": true,
#   "data": {
#     "cpu_usage": 15.5,
#     "memory_used_gb": 4.2,
#     "memory_total_gb": 16.0,
#     "disk_usage_percent": 45.3,
#     "uptime_seconds": 345600
#   }
# }
```

### 3. Execute um comando (futuro)

```bash
curl -X POST http://localhost:8080/api/agents/mac-mini-001/command \
  -H "Content-Type: application/json" \
  -d '{
    "command": "uptime",
    "args": []
  }'
```

---

## Deploy em Produção

### Servidor (usando systemd no Linux)

1. **Crie um serviço systemd** (`/etc/systemd/system/macos-server.service`):

```ini
[Unit]
Description=macOS Remote Observability Server
After=network.target

[Service]
Type=simple
User=macos-server
WorkingDirectory=/opt/macos-server
ExecStart=/opt/macos-server/macos-server -c /opt/macos-server/server.toml
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
```

2. **Ative e inicie**:

```bash
sudo systemctl enable macos-server
sudo systemctl start macos-server
sudo systemctl status macos-server
```

### Agente (usando launchd no macOS)

1. **Crie um plist** (`~/Library/LaunchAgents/com.macos.agent.plist`):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.macos.agent</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/macos-agent</string>
        <string>-c</string>
        <string>/usr/local/etc/agent.toml</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/var/log/macos-agent.log</string>
    <key>StandardErrorPath</key>
    <string>/var/log/macos-agent-error.log</string>
</dict>
</plist>
```

2. **Carregue o serviço**:

```bash
launchctl load ~/Library/LaunchAgents/com.macos.agent.plist
launchctl start com.macos.agent
```

3. **Verifique o status**:

```bash
launchctl list | grep macos.agent
tail -f /var/log/macos-agent.log
```

---

## Troubleshooting

### Agente não consegue conectar ao servidor

**Sintomas**: `Failed to connect to server`

**Soluções**:
1. Verifique se o servidor está rodando:
   ```bash
   # No servidor
   netstat -tulpn | grep 50051
   ```

2. Teste conectividade:
   ```bash
   # Do Mac mini
   ping <servidor-ip>
   telnet <servidor-ip> 50051
   ```

3. Verifique firewall:
   ```bash
   # Ubuntu
   sudo ufw allow 50051/tcp
   sudo ufw allow 8080/tcp
   ```

4. Verifique Tailscale/WireGuard:
   ```bash
   tailscale status
   # ou
   sudo wg show
   ```

### Métricas não aparecem

**Sintomas**: API retorna agentes mas sem métricas

**Soluções**:
1. Aumente o log level:
   ```toml
   log_level = "debug"
   ```

2. Verifique logs do agente:
   ```bash
   tail -f /var/log/macos-agent.log
   ```

3. Verifique se o intervalo não é muito longo:
   ```toml
   metrics_interval_secs = 5  # Tente valor menor
   ```

### Comando não executa

**Sintomas**: `Command is not whitelisted`

**Soluções**:
1. Adicione o comando ao whitelist:
   ```toml
   command_whitelist = [
       "seu-comando-aqui",
   ]
   ```

2. Ou permita todos (NÃO recomendado):
   ```toml
   command_whitelist = []
   ```

### Alta latência

**Sintomas**: Métricas demoram muito para aparecer

**Soluções**:
1. Use Tailscale/WireGuard ao invés de Cloudflare
2. Reduza o tamanho dos dados coletados
3. Ajuste o intervalo de métricas

---

## Próximos Passos

1. ✅ Sistema básico funcionando
2. 🔄 Implementar dashboard web
3. 🔄 Adicionar alertas
4. 🔄 Implementar upload/download de arquivos
5. 🔄 Adicionar captura de tela ao vivo
6. 🔄 Implementar terminal web interativo

---

## Suporte

Para questões e suporte:
- Abra uma issue no GitHub
- Consulte a documentação completa em `MACOS_REMOTE_OBSERVABILITY_PLAN.md`

---

**Versão**: 1.0
**Última atualização**: 2026-01-19
