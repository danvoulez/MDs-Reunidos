# macOS Remote Observability System

Sistema completo de **Observabilidade, Intervenção e Controle Remoto** para macOS (Mac mini), escrito em Rust com foco em performance, segurança e baixa latência.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)
![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)
![Status](https://img.shields.io/badge/status-MVP-green.svg)

## 🎯 Características

### Observabilidade
- ✅ **Métricas do Sistema**: CPU, memória, disco, rede em tempo real
- ✅ **Monitoramento de Processos**: Top processos por uso de recursos
- ✅ **Métricas de Rede**: Tráfego, interfaces, conexões ativas
- ✅ **Informações de Disco**: Uso, I/O, partições
- 🔄 **Captura de Tela**: Screenshots sob demanda
- 🔄 **Streaming de Logs**: Logs do sistema macOS em tempo real

### Intervenção
- ✅ **Execução Remota de Comandos**: Com whitelist de segurança
- 🔄 **Gerenciamento de Processos**: Iniciar/parar/reiniciar serviços
- 🔄 **Upload/Download de Arquivos**: Transferência segura
- 🔄 **Terminal Web**: Terminal interativo no navegador

### Controle
- ✅ **API REST**: Endpoints para integração
- ✅ **gRPC Streaming**: Comunicação bidirecional de alta performance
- 🔄 **Dashboard Web**: Interface visual para monitoramento
- 🔄 **Alertas Configuráveis**: Notificações por webhook/email
- ✅ **Autenticação JWT**: Segurança com tokens

## 🏗️ Arquitetura

```
┌──────────────────┐          ┌──────────────────┐
│   Mac mini       │          │   Servidor       │
│   (Agent)        │◄────────►│   Central        │
│                  │  gRPC/   │                  │
│  - Coleta        │  WebSock │  - API REST      │
│  - Execução      │          │  - Dashboard     │
│  - Screenshots   │          │  - Storage       │
└──────────────────┘          └──────────────────┘
        │                              │
        └──────────────────────────────┘
              Tailscale/WireGuard
           (Conexão Segura E2E)
```

### Componentes

1. **`macos_common`**: Tipos compartilhados e schemas protobuf
2. **`macos_agent`**: Agente que roda no Mac mini
3. **`macos_server`**: Servidor central com API REST e gRPC

## 🚀 Quick Start

### Instalação

```bash
# Clone o repositório
git clone https://github.com/danvoulez/MDs-Reunidos.git
cd MDs-Reunidos/lllv

# Build do projeto
cargo build --release

# Binários estarão em target/release/
```

### Configuração Rápida (Rede Local)

#### 1. Inicie o Servidor

```bash
# Gere configuração padrão
./target/release/macos-server --generate-config

# Edite server.toml se necessário
# Inicie o servidor
./target/release/macos-server -c server.toml
```

#### 2. Configure o Agente (Mac mini)

```bash
# Gere configuração padrão
./target/release/macos-agent --generate-config

# Edite agent.toml
# Altere server_endpoint para o IP do servidor
nano agent.toml

# Inicie o agente
./target/release/macos-agent -c agent.toml
```

#### 3. Teste a Conexão

```bash
# Liste agentes conectados
curl http://localhost:8080/api/agents

# Veja métricas
curl http://localhost:8080/api/agents/mac-mini-001/metrics
```

## 📚 Documentação Completa

- **[MACOS_REMOTE_OBSERVABILITY_PLAN.md](../../MACOS_REMOTE_OBSERVABILITY_PLAN.md)**: Arquitetura detalhada e planejamento
- **[MACOS_REMOTE_SETUP.md](../../MACOS_REMOTE_SETUP.md)**: Guia completo de instalação e configuração
- Exemplos de configuração: `crates/*/config/*.example.toml`

## 🌐 Opções de Rede

### Tailscale (Recomendado)
✅ Zero configuração
✅ Funciona através de NAT
✅ Criptografia E2E

```bash
# Instale no Mac mini e servidor
brew install tailscale
sudo tailscale up
```

### WireGuard
✅ 100% self-hosted
✅ Alta performance
✅ Código auditável

### Cloudflare Tunnel
✅ Sem IP público necessário
✅ DDoS protection

### Rede Local
✅ Simples para testes
⚠️ Não funciona fora da LAN

## 🔧 Desenvolvimento

### Estrutura do Projeto

```
lllv/
├── crates/
│   ├── macos_common/       # Tipos compartilhados, protobuf
│   │   ├── proto/          # Schemas gRPC
│   │   └── src/            # Código comum
│   │
│   ├── macos_agent/        # Agente macOS
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── collector.rs   # Coleta de métricas
│   │   │   ├── executor.rs    # Execução de comandos
│   │   │   └── screenshot.rs  # Captura de tela
│   │   └── config/
│   │
│   └── macos_server/       # Servidor central
│       ├── src/
│       │   ├── main.rs
│       │   ├── grpc_server.rs # Servidor gRPC
│       │   ├── http_api.rs    # API REST
│       │   ├── storage.rs     # Armazenamento
│       │   └── auth.rs        # Autenticação
│       └── config/
│
├── Cargo.toml
└── README_MACOS_OBSERVABILITY.md
```

### Build e Testes

```bash
# Build completo
cargo build --release

# Build individual
cargo build --release -p macos_agent
cargo build --release -p macos_server

# Rodar testes
cargo test

# Rodar com logs debug
RUST_LOG=debug cargo run --release -p macos_agent
```

### Adicionar Dependências

```bash
# Para o agent
cd crates/macos_agent
cargo add <crate-name>

# Para o server
cd crates/macos_server
cargo add <crate-name>
```

## 🔐 Segurança

### Whitelist de Comandos

Por padrão, o agente usa whitelist para comandos permitidos:

```toml
# agent.toml
command_whitelist = [
    "echo",
    "ls",
    "ps",
    "df",
]
```

### Autenticação

O servidor suporta autenticação JWT:

```toml
# server.toml
enable_auth = true
jwt_secret = "seu-segredo-aqui"
```

### Criptografia

- **Em Trânsito**: TLS 1.3 (via Tailscale/WireGuard)
- **Em Repouso**: Dados sensíveis criptografados
- **Auditoria**: Todos os comandos são logados

## 📊 API REST

### Endpoints Disponíveis

```bash
# Health check
GET /health

# Listar agentes
GET /api/agents

# Detalhes do agente
GET /api/agents/:agent_id

# Métricas do agente
GET /api/agents/:agent_id/metrics

# Executar comando (futuro)
POST /api/agents/:agent_id/command
```

### Exemplo de Resposta

```json
{
  "success": true,
  "data": {
    "cpu_usage": 15.5,
    "memory_used_gb": 4.2,
    "memory_total_gb": 16.0,
    "disk_usage_percent": 45.3,
    "uptime_seconds": 345600
  }
}
```

## 🎨 Dashboard Web (Futuro)

O dashboard web fornecerá:

- 📈 Gráficos em tempo real de métricas
- 📋 Lista de processos interativa
- 💻 Terminal web para execução de comandos
- 📸 Visualização de screenshots
- ⚙️ Configuração de alertas
- 📊 Histórico de métricas

## 🗺️ Roadmap

### MVP (Completo) ✅
- [x] Protobuf schemas para gRPC
- [x] Agente coleta métricas básicas
- [x] Servidor recebe e armazena métricas
- [x] API REST básica
- [x] Execução de comandos com whitelist
- [x] Autenticação JWT

### Fase 2 (Em Progresso) 🔄
- [ ] Captura de tela funcional
- [ ] Streaming de logs em tempo real
- [ ] Upload/download de arquivos
- [ ] Gerenciamento de processos
- [ ] Dashboard web básico

### Fase 3 (Planejado) 📋
- [ ] Alertas configuráveis
- [ ] Notificações (email, webhook, Slack)
- [ ] Terminal web interativo
- [ ] Histórico de métricas persistente
- [ ] Gráficos avançados

### Fase 4 (Futuro) 🔮
- [ ] Suporte multi-agente
- [ ] Clustering de servidores
- [ ] Integração com Prometheus
- [ ] Plugins e extensões
- [ ] Mobile app

## 📝 Exemplos de Uso

### Coletar Métricas Programaticamente

```rust
use macos_common::proto::mac_os_remote_client::MacOsRemoteClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = MacOsRemoteClient::connect("http://localhost:50051").await?;

    // Solicitar status
    let status = client.get_system_status(StatusRequest {
        agent_id: "mac-mini-001".to_string(),
    }).await?;

    println!("Agent status: {:?}", status);

    Ok(())
}
```

### Executar Comando via API

```bash
curl -X POST http://localhost:8080/api/agents/mac-mini-001/command \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{
    "command": "uptime",
    "args": []
  }'
```

## 🤝 Contribuindo

Contribuições são bem-vindas! Por favor:

1. Fork o repositório
2. Crie uma branch para sua feature (`git checkout -b feature/amazing-feature`)
3. Commit suas mudanças (`git commit -m 'Add amazing feature'`)
4. Push para a branch (`git push origin feature/amazing-feature`)
5. Abra um Pull Request

## 📄 Licença

Este projeto está licenciado sob a Apache License 2.0 - veja o arquivo LICENSE para detalhes.

## 🙏 Agradecimentos

- **Tailscale**: Por facilitar networking peer-to-peer
- **WireGuard**: Por criptografia moderna e performance
- **Rust Community**: Por ferramentas incríveis como tokio, tonic, axum
- **sysinfo**: Por métricas cross-platform

## 📞 Suporte

- 📧 Email: suporte@example.com
- 💬 Issues: https://github.com/danvoulez/MDs-Reunidos/issues
- 📖 Docs: [MACOS_REMOTE_SETUP.md](../../MACOS_REMOTE_SETUP.md)

---

**Feito com ❤️ em Rust**

**Status**: MVP Funcional
**Versão**: 0.1.0
**Última atualização**: 2026-01-19
