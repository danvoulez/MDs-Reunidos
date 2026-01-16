# Relatório de Análise — ledger-aws

## Inventário de Arquivos (por extensão)

- `.tf`: 13
- `.ts`: 12
- `.zip`: 8
- `.md`: 5
- `.yaml`: 4
- `.json`: 3
- `.ndjson`: 3
- `.txt`: 3
- `.backup`: 2
- `(sem extensão)`: 1
- `.sql`: 1
- `.tfstate`: 1
- `.full`: 1
- `.tfvars`: 1
- `.hcl`: 1

## Funções Lambda detectadas (FILE/functions)

- **api_handler** — handlers: FILE/functions/api_handler/index.ts (arquivos TS/JS: 1)
- **db_migration** — handlers: FILE/functions/db_migration/index.ts (arquivos TS/JS: 1)
- **embedding_generator** — handlers: FILE/functions/embedding_generator/index.ts (arquivos TS/JS: 1)
- **kernel_executor** — handlers: FILE/functions/kernel_executor/index-updated.ts, FILE/functions/kernel_executor/index.ts (arquivos TS/JS: 2)
- **onboard_agent** — handlers: FILE/functions/onboard_agent/index.ts (arquivos TS/JS: 1)
- **smoke_runner** — handlers: FILE/functions/smoke_runner/index.ts (arquivos TS/JS: 1)
- **stage0_loader** — handlers: FILE/functions/stage0_loader/index-final.ts, FILE/functions/stage0_loader/index.ts (arquivos TS/JS: 2)
- **timeline_handler** — handlers: FILE/functions/timeline_handler/index.ts (arquivos TS/JS: 1)

## Seeds NDJSON e Prompts YAML (ROW)

- ROW/kernels/01-kernels.ndjson — 5 linhas
- ROW/manifest/03-manifest.ndjson — 1 linhas
- ROW/policies/02-policies.ndjson — 1 linhas
- ROW/memory/basic_memory.yaml — 163 bytes
- ROW/tests/smoke.suite.yaml — 135 bytes
- ROW/prompts/dialogue_block.yaml — 225 bytes
- ROW/bundles/app_bundle.min.yaml — 132 bytes

## Endpoints e Headers relevantes

- Endpoints encontrados no código: /api/chat, /api/enroll, /api/execute, /api/fingerprint, /api/memory, /api/metrics, /api/spans, /api/timeline
- Token/Headers citados: Authorization, X-Logline-Token, authorization
- URLs HTTP API detectadas: (nenhuma evidente nos .tfvars)
- URLs WebSocket detectadas: (nenhuma)

## Banco de Dados

- Referências a Aurora/RDS/Postgres: sim

## Variáveis dos tfvars (parcial)

### terraform.tfvars
- project = loglineos
- aws_region = us-east-1
- environment = dev
- vpc_cidr = 10.0.0.0/16
- RUNTIME_ENV = dev
- LOG_LEVEL = info
- WRITE_TOKEN = CHANGE_ME_WRITE_TOKEN
- seed_tenant = acme
- enable_auto_onboard = false
- enable_auto_smoke = false
- enable_auto_seed = false
### terraform.tfvars.minimal
- project = loglineos
- aws_region = us-east-1
- environment = dev
- vpc_cidr = 10.0.0.0/16
- RUNTIME_ENV = dev
- LOG_LEVEL = info
- WRITE_TOKEN = CHANGE_ME_WRITE_TOKEN
- seed_tenant = acme
- enable_auto_onboard = false
- enable_auto_smoke = false
- enable_auto_seed = false
### terraform.tfvars.full
- project = loglineos
- aws_region = us-east-1
- environment = dev
- vpc_cidr = 10.0.0.0/16
- RUNTIME_ENV = dev
- LOG_LEVEL = info
- WRITE_TOKEN = SEU_TOKEN_FORTE_AQUI
- seed_tenant = acme
- enable_auto_onboard = true
- enable_auto_smoke = true
- enable_auto_seed = true