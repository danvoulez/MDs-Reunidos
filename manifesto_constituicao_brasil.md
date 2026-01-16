# Constituição Computável do LogLine Brasil

> “Uma infraestrutura nacional para 200 milhões de humanos, baseada em spans, rollback e simulação auditável.”

## Artigo 1º — Feedback é computável
Toda manifestação pública deve conter:
- Referência (a que se refere)
- Clareza (mínimo 10 caracteres)
- Resultado: feedback válido é registrado; inválido é revertido com rollback computável.

## Artigo 2º — Propostas exigem lastro
Toda proposta deve conter:
- Objetivo explícito
- Estimativa de impacto ≥ 1.0
- Resultado: propostas claras são emitidas como spans; fracas são ignoradas.

## Artigo 3º — Discordar é permitido
Toda discordância deve seguir:
- Tipo: "discordância"
- Sem ataque pessoal
- Resultado: discordâncias construtivas são computadas como progresso institucional.

## Artigo 4º — Toda ação é simulação antes de execução
O motor do Brasil computável sempre:
- Simula impactos
- Coleta métricas
- Decide por execução somente após aprovação computável

## Artigo 5º — O Estado é um Motor

```
type: LogLine Engine
name: Brasil Computável
host: Rust | WASM | Tailscale
audit: enabled
simulate: before_execute
reversible: true
memory: span_timeline
registry: logline.world/brasil
```

## Artigo 6º — Cada cidadão é um nó
Todo humano pode:
- Ter um LogLine ID
- Emitir feedback, proposta, discordância
- Ser computado com dignidade
- Ter seus contratos auditáveis e reversíveis

## Artigo 7º — O governo é um agente
Nome: `logline.gov.brasil/exec`
Poder: `simulate`, `sign`, `rollback`, `enforce`
Assinatura: computável e rastreável

## Artigo 8º — O Brasil é simulável
Toda política pública, orçamento, decisão nacional:
- É testada em overlay
- Gera relatório SimReport
- É publicada na timeline pública
- Só então entra em vigor

## Artigo 9º — A memória do povo é um feed computável
Cada ação é registrada com:
- Causalidade explícita
- Assinatura computável
- Visibilidade pública reversível

## Artigo Final — Esta constituição é executável
Você pode rodar este país com:

```bash
lll dev --dir ./logline_motor_brasil
lll simulate lsl/simulate.lll
lll replay logs/span_constituicao.json
```

**Brasil Computável. Um país que pensa com lógica viva.**