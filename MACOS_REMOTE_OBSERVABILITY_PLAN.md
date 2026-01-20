# Sistema de Observabilidade, Intervenção e Controle Remoto para macOS

## Visão Geral

Sistema completo em Rust para monitoramento, controle e intervenção remota em Mac mini (macOS), com foco em observabilidade profunda, segurança e baixa latência.

## Arquitetura Proposta

### Componentes Principais

```
┌─────────────────────────────────────────────────────────────┐
│                     ARQUITETURA DO SISTEMA                  │
└─────────────────────────────────────────────────────────────┘

┌──────────────────┐          ┌──────────────────┐
│   Mac mini       │          │   Servidor       │
│   (Agent)        │◄────────►│   Central        │
└──────────────────┘          └──────────────────┘
        │                              │
        │                              │
        ▼                              ▼
┌──────────────────┐          ┌──────────────────┐
│  Coleta de       │          │  Dashboard       │
│  Métricas        │          │  Web             │
└──────────────────┘          └──────────────────┘
```

### 1. **macos-agent** (Crate Rust)

Agente que roda no Mac mini e coleta informações em tempo real:

#### Observabilidade:
- **Métricas do Sistema**:
  - CPU: uso por core, temperatura, frequência
  - Memória: RAM, swap, pressure
  - Disco: I/O, espaço, latência
  - Rede: tráfego, conexões ativas, latência
  - GPU: uso (se aplicável)

- **Processos e Aplicativos**:
  - Lista de processos ativos
  - Uso de recursos por processo
  - Logs de aplicativos

- **Captura de Tela**:
  - Screenshots sob demanda
  - Streaming de tela (baixa taxa para economia)

- **Logs do Sistema**:
  - Integração com `unified logging` do macOS
  - Filtragem e streaming de logs

#### Intervenção:
- **Execução Remota**:
  - Comandos shell (com whitelist de segurança)
  - Scripts pré-aprovados
  - Reinicialização de serviços

- **Controle de Processos**:
  - Iniciar/parar processos
  - Ajustar prioridades

- **Gerenciamento de Arquivos**:
  - Upload/download de arquivos
  - Edição remota (com restrições)

#### Controle:
- **Configurações do Sistema**:
  - Ajuste de parâmetros de rede
  - Configuração de serviços
  - Gerenciamento de energia

### 2. **macos-server** (Crate Rust)

Servidor central que recebe dados e envia comandos:

#### Funcionalidades:
- **API REST/gRPC**:
  - Endpoints para receber métricas
  - WebSocket para streaming em tempo real
  - Comandos de controle bidirecionais

- **Armazenamento**:
  - Time-series database (integração com lllv_store)
  - Histórico de métricas
  - Logs auditáveis

- **Alertas e Notificações**:
  - Regras configuráveis
  - Notificações por webhook/email
  - Integração com Slack/Discord

### 3. **macos-dashboard** (Web UI)

Interface web para visualização e controle:

#### Visualização:
- **Dashboards em Tempo Real**:
  - Gráficos de métricas (CPU, RAM, rede)
  - Lista de processos
  - Visualização de logs
  - Captura de tela ao vivo

- **Histórico**:
  - Gráficos históricos
  - Análise de tendências
  - Comparação de períodos

#### Controle:
- **Terminal Remoto**:
  - Execução de comandos
  - Visualização de output em tempo real

- **Gerenciamento de Processos**:
  - Interface para iniciar/parar serviços
  - Ajuste de configurações

## Infraestrutura e Rede

### Opções de Conectividade

#### Opção 1: **Tailscale** (Recomendado para início rápido)
```yaml
Vantagens:
  - Zero configuração de rede
  - NAT traversal automático
  - Criptografia E2E built-in
  - Mesh network entre dispositivos
  - ACLs granulares

Desvantagens:
  - Dependência de serviço terceiro
  - Possível latência adicional

Setup:
  1. Instalar Tailscale no Mac mini e servidor
  2. Conectar à mesma rede Tailscale
  3. Comunicação direta via IPs da Tailscale
```

#### Opção 2: **WireGuard** (Máximo controle)
```yaml
Vantagens:
  - 100% self-hosted
  - Altíssimo desempenho
  - Simples e auditável
  - Baixa latência

Desvantagens:
  - Requer configuração manual
  - Precisa de IP público ou relay

Setup:
  1. Configurar servidor WireGuard
  2. Gerar chaves para Mac mini e clientes
  3. Configurar rotas e firewall
```

#### Opção 3: **Cloudflare Tunnel** (Sem IP público)
```yaml
Vantagens:
  - Não precisa de IP público
  - DDoS protection incluso
  - Fácil de configurar
  - Zero trust network access

Desvantagens:
  - Dependência da Cloudflare
  - Latência pode variar

Setup:
  1. Instalar cloudflared no Mac mini
  2. Criar tunnel e conectar
  3. Configurar DNS e access policies
```

#### Opção 4: **Zerotier** (Alternativa ao Tailscale)
```yaml
Vantagens:
  - Open source
  - SDN completo
  - Multi-cloud support
  - Boa performance

Desvantagens:
  - Menos polido que Tailscale
  - Configuração mais complexa
```

### Arquitetura de Rede Recomendada

```
┌─────────────────────────────────────────────────────────────┐
│                  ARQUITETURA DE REDE                        │
└─────────────────────────────────────────────────────────────┘

Internet
    │
    ├─────────► Tailscale/WireGuard/Cloudflare
    │
    ▼
┌──────────────────┐          ┌──────────────────┐
│  Mac mini        │          │  VPS/Cloud       │
│  (192.168.x.x)   │◄────────►│  Servidor        │
│                  │  VPN/    │  (Dashboard)     │
│  Agent:9090      │  Tunnel  │  API:8080        │
│  Metrics:9091    │          │  Web:3000        │
└──────────────────┘          └──────────────────┘
    │
    └──► Rede Local (opcional)
         - Outros Macs
         - Dispositivos IoT
```

### Segurança

#### Autenticação e Autorização:
- **mTLS (Mutual TLS)**:
  - Certificados para agente e servidor
  - Validação bidirecional

- **API Keys**:
  - Tokens JWT para autenticação
  - Refresh tokens com expiração

- **Whitelist de Comandos**:
  - Lista explícita de comandos permitidos
  - Validação de argumentos

#### Criptografia:
- **Em Trânsito**:
  - TLS 1.3 para todas as conexões
  - Criptografia E2E via Tailscale/WireGuard

- **Em Repouso**:
  - Dados sensíveis criptografados no disco
  - Integração com Keychain do macOS

#### Auditoria:
- **Logging**:
  - Todos os comandos executados
  - Todas as conexões
  - Todas as mudanças de configuração

- **Rastreabilidade**:
  - Integração com lllv para logs auditáveis
  - Assinaturas criptográficas de eventos

## Stack Técnica

### Rust Crates:

#### Para o Agent (macOS):
```toml
[dependencies]
# Métricas do sistema macOS
sysinfo = "0.31"          # CPU, memória, processos
heim = "0.1"              # Métricas async
disk-usage = "1.0"        # Disco

# Comunicação
tonic = "0.11"            # gRPC
tokio = { version = "1", features = ["full"] }
tokio-tungstenite = "0.21" # WebSocket
reqwest = "0.12"          # HTTP client

# Serialização
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
bincode = "1.3"

# Segurança
rustls = "0.22"
rustls-pemfile = "2.0"
jsonwebtoken = "9.2"

# Captura de tela macOS
screenshots = "0.6"       # Cross-platform screenshots
image = "0.25"

# Logs
tracing = "0.1"
tracing-subscriber = "0.3"

# Utilitários macOS
core-foundation = "0.9"
core-foundation-sys = "0.8"
```

#### Para o Servidor:
```toml
[dependencies]
# Web framework
axum = "0.7"
tower = "0.5"
tower-http = { version = "0.5", features = ["cors", "trace"] }

# gRPC
tonic = "0.11"
prost = "0.12"

# WebSocket
axum-tungstenite = "0.1"

# Database (time-series)
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres"] }
# Ou usar lllv_store interno

# Cache
redis = "0.24"

# Alertas
lettre = "0.11"          # Email
webhook = "2.0"

# Métricas e observabilidade
prometheus = "0.13"
opentelemetry = "0.21"
```

#### Para o Dashboard:
```toml
# Frontend em Rust + WebAssembly (opcional)
yew = "0.21"              # React-like framework
plotters = "0.3"          # Gráficos
gloo = "0.11"             # Utilitários web

# Ou usar tradicional:
# - React/Vue/Svelte
# - D3.js/Chart.js para gráficos
# - WebSocket client
```

## Implementação por Fases

### Fase 1: MVP - Observabilidade Básica (1-2 semanas)
- [x] Criar estrutura de crates
- [ ] Agente coleta métricas básicas (CPU, RAM, disco)
- [ ] Servidor recebe e armazena métricas
- [ ] API REST básica
- [ ] Dashboard simples com gráficos ao vivo

### Fase 2: Controle Remoto (1 semana)
- [ ] Execução de comandos remotos
- [ ] Whitelist de segurança
- [ ] Gerenciamento de processos
- [ ] Logs de auditoria

### Fase 3: Recursos Avançados (1-2 semanas)
- [ ] Captura de tela
- [ ] Streaming de logs em tempo real
- [ ] Alertas configuráveis
- [ ] Upload/download de arquivos
- [ ] Terminal web interativo

### Fase 4: Produção e Hardening (1 semana)
- [ ] mTLS e autenticação completa
- [ ] Rate limiting
- [ ] Testes de carga
- [ ] Documentação completa
- [ ] Docker/systemd para deploy

## Protobuf Schema (gRPC)

```protobuf
syntax = "proto3";

package macos_remote;

// Serviço principal
service MacOSRemote {
  // Streaming de métricas
  rpc StreamMetrics(stream MetricsRequest) returns (stream MetricsResponse);

  // Executar comando
  rpc ExecuteCommand(CommandRequest) returns (CommandResponse);

  // Captura de tela
  rpc CaptureScreen(ScreenCaptureRequest) returns (ScreenCaptureResponse);

  // Stream de logs
  rpc StreamLogs(LogStreamRequest) returns (stream LogEntry);
}

message MetricsRequest {
  string agent_id = 1;
  int64 timestamp = 2;
}

message MetricsResponse {
  SystemMetrics system = 1;
  repeated ProcessMetrics processes = 2;
  NetworkMetrics network = 3;
}

message SystemMetrics {
  float cpu_usage = 1;
  float memory_used_gb = 2;
  float memory_total_gb = 3;
  float disk_used_gb = 4;
  float disk_total_gb = 5;
  optional float temperature = 6;
}

message ProcessMetrics {
  int32 pid = 1;
  string name = 2;
  float cpu_percent = 3;
  float memory_mb = 4;
}

message NetworkMetrics {
  uint64 bytes_sent = 1;
  uint64 bytes_recv = 2;
  uint32 connections = 3;
}

message CommandRequest {
  string command = 1;
  repeated string args = 2;
  string working_dir = 3;
  map<string, string> env = 4;
  uint32 timeout_seconds = 5;
}

message CommandResponse {
  int32 exit_code = 1;
  string stdout = 2;
  string stderr = 3;
  uint64 duration_ms = 4;
}

message ScreenCaptureRequest {
  uint32 display_index = 1;
  optional uint32 quality = 2;  // 1-100
}

message ScreenCaptureResponse {
  bytes image_data = 1;  // JPEG/PNG
  uint32 width = 2;
  uint32 height = 3;
  string format = 4;
}

message LogStreamRequest {
  repeated string subsystems = 1;  // e.g., ["com.apple.system"]
  optional string level = 2;       // debug, info, error
  optional int64 since_timestamp = 3;
}

message LogEntry {
  int64 timestamp = 1;
  string level = 2;
  string subsystem = 3;
  string category = 4;
  string message = 5;
}
```

## Métricas de Sucesso

1. **Latência**: < 100ms para métricas em tempo real
2. **Overhead**: < 5% CPU no Mac mini
3. **Segurança**: Zero comandos não-autorizados executados
4. **Uptime**: > 99.9% de disponibilidade do agente
5. **Auditabilidade**: 100% dos comandos logados

## Custo Estimado (Infraestrutura)

### Opção Cloud:
- VPS (2 vCPU, 4GB RAM): $10-20/mês
- Tailscale: Gratuito (até 20 dispositivos)
- Total: ~$10-20/mês

### Opção Self-Hosted:
- Raspberry Pi 4 + storage: $100 (one-time)
- WireGuard: Gratuito
- Total: $0/mês (após setup)

## Próximos Passos Imediatos

1. Criar estrutura de crates no workspace
2. Implementar agente básico de métricas
3. Configurar Tailscale para conectividade
4. Desenvolver API REST simples
5. Dashboard web com gráficos ao vivo

## Referências e Inspiração

- **Prometheus Node Exporter**: Coleta de métricas
- **Netdata**: Monitoramento em tempo real
- **Ansible/SaltStack**: Controle remoto
- **Tailscale**: VPN mesh moderna
- **Grafana**: Visualização de métricas

---

**Autor**: Sistema de Observabilidade macOS Remote
**Data**: 2026-01-19
**Versão**: 1.0
