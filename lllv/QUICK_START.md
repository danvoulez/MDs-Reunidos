# Quick Start: macOS Remote Observability

Comece a usar o sistema de observabilidade macOS em 5 minutos!

## ⚡ Setup Rápido (Rede Local)

### 1. Build do Projeto

```bash
cd lllv
cargo build --release
```

### 2. Inicie o Servidor

```bash
# Em um terminal
./target/release/macos-server --generate-config
./target/release/macos-server
```

Você verá:
```
🚀 Starting macOS Server...
🎯 Starting gRPC server on 0.0.0.0:50051
🌐 Starting HTTP API server on 0.0.0.0:8080
✅ All servers started successfully
```

### 3. Configure o Agente

```bash
# Em outro terminal
./target/release/macos-agent --generate-config

# Edite agent.toml e altere o server_endpoint para localhost
nano agent.toml
# server_endpoint = "http://localhost:50051"

# Inicie o agente
./target/release/macos-agent
```

Você verá:
```
🚀 Starting macOS Agent...
🔌 Connecting to server: http://localhost:50051
✅ Connected to server
📊 Metrics sent successfully
```

### 4. Teste a API

```bash
# Liste agentes
curl http://localhost:8080/api/agents

# Veja métricas
curl http://localhost:8080/api/agents/YOUR-AGENT-ID/metrics
```

## 🌐 Setup com Tailscale (Produção)

### 1. Instale Tailscale

**No Mac mini:**
```bash
brew install tailscale
sudo tailscale up
tailscale ip -4  # Anote o IP (ex: 100.64.0.1)
```

**No Servidor:**
```bash
curl -fsSL https://tailscale.com/install.sh | sh
sudo tailscale up
tailscale ip -4  # Anote o IP (ex: 100.64.0.2)
```

### 2. Configure com IPs do Tailscale

**No Servidor** (`server.toml`):
```toml
grpc_bind_addr = "0.0.0.0:50051"
http_bind_addr = "0.0.0.0:8080"
```

**No Agente (Mac mini)** (`agent.toml`):
```toml
server_endpoint = "http://100.64.0.2:50051"  # IP do servidor Tailscale
```

### 3. Inicie os Serviços

```bash
# No servidor
./target/release/macos-server

# No Mac mini
./target/release/macos-agent
```

### 4. Teste Remotamente

```bash
# De qualquer lugar na rede Tailscale
curl http://100.64.0.2:8080/api/agents
```

## 📋 Comandos Úteis

### Verificar Status

```bash
# Health check
curl http://localhost:8080/health

# Listar agentes
curl http://localhost:8080/api/agents | jq

# Ver métricas de um agente
curl http://localhost:8080/api/agents/mac-mini-001/metrics | jq
```

### Logs Detalhados

```bash
# Agente com debug
./target/release/macos-agent --verbose

# Servidor com debug
./target/release/macos-server --verbose
```

### Recriar Configuração

```bash
# Gerar nova config padrão
./target/release/macos-agent --generate-config
./target/release/macos-server --generate-config
```

## 🔧 Troubleshooting Rápido

### "Failed to connect to server"

1. Verifique se o servidor está rodando:
   ```bash
   netstat -tulpn | grep 50051
   ```

2. Teste conectividade:
   ```bash
   ping <servidor-ip>
   telnet <servidor-ip> 50051
   ```

3. Verifique firewall:
   ```bash
   sudo ufw allow 50051/tcp
   ```

### "No agents found"

1. Verifique se o agente está rodando
2. Veja os logs do agente para erros
3. Confirme que o `server_endpoint` está correto

## 📚 Próximos Passos

1. ✅ Sistema funcionando localmente
2. 📖 Leia [MACOS_REMOTE_SETUP.md](../MACOS_REMOTE_SETUP.md) para configuração avançada
3. 🌐 Configure Tailscale/WireGuard para acesso remoto
4. 🔐 Ative autenticação para produção
5. 📊 Configure alertas e notificações

## 🆘 Precisa de Ajuda?

- 📖 Documentação completa: [MACOS_REMOTE_SETUP.md](../MACOS_REMOTE_SETUP.md)
- 🏗️ Arquitetura: [MACOS_REMOTE_OBSERVABILITY_PLAN.md](../MACOS_REMOTE_OBSERVABILITY_PLAN.md)
- 💬 Issues: https://github.com/danvoulez/MDs-Reunidos/issues

---

**Pronto para começar? Divirta-se! 🚀**
