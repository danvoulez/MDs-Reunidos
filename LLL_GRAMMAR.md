# 📘 LLL_GRAMMAR.md — Especificação Oficial da Linguagem `.lll`

`.lll` é a LogLine Language — uma gramática soberana para contratos, ideias, regras, eventos e agentes institucionais. É uma linguagem **declarativa**, **imperativa**, **versionável** e **executável**.

---

## 🎯 Estrutura Mínima Obrigatória

```yaml
tipo: contrato
quem: dan
quando: 2025-08-22T13:00:00Z
conteudo:
  titulo: "Contrato Exemplo"
```

---

## 🧱 Campos Permitidos

| Campo         | Obrigatório | Tipo     | Descrição |
|---------------|-------------|----------|-----------|
| `tipo`        | ✅           | string   | Tipo do contrato (`contrato`, `ideia`, `webhook`, `agente`, etc.) |
| `quem`        | ✅           | string   | Autor ou responsável pela emissão |
| `quando`      | ✅           | datetime | Timestamp ISO ou `epoch_ms` |
| `conteudo`    | ✅           | any      | Corpo principal, pode ser string, dict ou WASM |
| `versao`      | ❌           | string   | Versão semântica do contrato (`1.2.0`) |
| `tense`       | ❌           | string   | Tempo de execução: `present`, `simulate`, `retroactive` |
| `valido_ate`  | ❌           | datetime | Prazo de validade |
| `testemunha`  | ❌           | string   | Pessoa ou mecanismo de validação |
| `colapsar`    | ❌           | condicional | Quando este contrato deve ser colapsado (quantum) |

---

## 🧬 Conteúdo Interpretável

### Declarativo
```yaml
conteudo:
  titulo: "Ajuste de Pagamento"
  valor: 3000
  multa: 10%
```

### Imperativo
```yaml
conteudo: |
  se ${valor} > 5000:
    multa: 20%
  senao:
    multa: 5%
```

### Executável via WASM
```yaml
conteudo:
  wasm_exec: "contracts/regra_pagamento.wasm"
  inputs:
    dias_atraso: 3
```

---

## 🛠️ Validação via CLI

```bash
logline validate arquivo.lll
```

---

## 🔁 Versionamento

- Atribuído via `versao: 1.0.3`
- Pode evoluir com `lip_xxx.lll`
- Cada versão registrada na timeline

---

## 🧠 Contratos Especiais

- `type: ideia` → proposta de ação
- `type: agente` → define um agente (humano ou LLM)
- `type: regra` → cláusulas institucionais
- `type: webhook`, `stream`, `view` → definem canais

---

## 🔒 Segurança

- Todos `.lll` devem ser registrados na `vault/spans/`
- Sua execução gera `invocation.lll`
- Toda alteração gera `revision.lll`

---

## 📦 Timeline

Todos os `.lll` compõem a `timeline.jsonl`, cada linha com:

```json
{
  "arquivo": "contrato_pagamento_v1.0.lll",
  "conteudo": "conteúdo yaml original como string"
}
```

---

## 🧾 Exemplo Completo

```yaml
tipo: contrato
quem: dan
quando: 2025-08-22T13:00:00Z
versao: 1.1.0
tense: present
testemunha: rafa
conteudo:
  titulo: "Contrato de Abertura"
  valor: 12000
  multa: 15%
```

---

> `.lll` é a gramática oficial da Máquina. Toda história institucional começa aqui.
