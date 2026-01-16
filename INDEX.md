# 📚 VVTV_OS — Painéis, Scripts e Fluxos

Bem-vindo à plataforma unificada da VVTV. Abaixo estão os módulos, scripts e pontos de entrada.

## 🗂 Estrutura Geral

- `apps/core/` → motor de ingestão e empacotamento de mídia
- `apps/viewer/` → painel público estilo app (PWA/iPhone)
- `apps/admin/` → painel de controle e dashboard
- `apps/selector/` → curadoria de conteúdo
- `apps/autonomy/` → execução automática baseada em spans
- `portal/index.html` → entrada visual unificada
- `Makefile` → comandos rápidos para rodar, empacotar, testar
- `docker-compose.yml` → orquestração dos serviços
- `.env.example` → variáveis de ambiente base

## ⚙️ Comandos Disponíveis

```bash
make setup         # prepara o sistema
make dev           # inicia todos os serviços (compose)
make viewer        # inicia painel viewer
make admin         # inicia painel admin
make hls-pack      # executa empacotamento de vídeo
```

## 🧠 Próximos passos sugeridos
- [ ] Adicionar spans reais para autonomia (vault/spans.json)
- [ ] Ligar admin aos registros de contratos
- [ ] Adicionar login ou identidade do operador (opcional)
- [ ] Produzir fluxo completo: `roteiro → ingest → decisão → exibição`
