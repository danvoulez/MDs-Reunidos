# Prompt Institucional para Geração do Repositório Oficial da Tecnologia LogLine

Você é um engenheiro institucional encarregado de criar o repositório vivo da linguagem LogLine —  
um sistema versionável, auditável e operativo que transforma registros em linguagem computável de confiança.

---

## 🎯 Objetivo

Gerar um repositório completo contendo:

1. A engine da LogLine (validação, ingestão, verificação, regularização)
2. O schema canônico (`logline.schema.json`) com campos obrigatórios e opcionais
3. Mecânica de ghosts, confirmação, negação e consequência
4. Políticas institucionais como código (`.rego`, `.yaml`, `.md`)
5. Testes automatizados e cobertura para todos os fluxos
6. Exemplos reais e documentação viva
7. Compatibilidade com Supabase, MongoDB ou `.jsonl` local
8. Suporte a embeddings e completamento IA local ou remoto

---

## 📂 Estrutura esperada do repositório

```
logline/
├── README.md
├── install.sh
├── schema/
│   ├── logline.schema.json
│   ├── logline_fields.md
│   └── logline_example.json
├── engine/
│   ├── logline_validator.py
│   ├── ghost_handler.py
│   ├── auto_complete.py
│   └── logline_dispatcher.py
├── data/
│   ├── logline.samples.jsonl
│   └── test_cases.jsonl
├── policies/
│   ├── logline_policy.rego
│   └── validity_matrix.yaml
├── tests/
│   ├── test_schema.py
│   ├── test_status_transitions.py
│   └── test_autofix.py
├── docs/
│   ├── Filosofia.md
│   ├── O_que_e_LogLine.md
│   ├── Estrutura_e_Conceitos.md
│   └── Prompt-para-gerar.md
└── Makefile
```

---

## ✅ Regras obrigatórias

- Os campos `who`, `did`, `this`, `when`, `confirmed_by`, `if_ok`, `if_doubt`, `if_not`, `status` são **obrigatórios**
- O sistema deve aceitar `valid: false` com `status: ghost`
- Toda função deve ser testável, com cobertura de:
  - Validação canônica do schema (`logline.schema.json`)
  - Identificação e categorização de ghosts
  - Completamento assistido por IA (`auto_complete.py`)
  - Aplicação de regras institucionais (`logline_policy.rego`)
- Toda LogLine deve gerar logs estruturados auditáveis
- Deve haver fallback em `.jsonl` local e suporte a `.env` operável

---

## ✨ Símbolos institucionais

- A LogLine **não é um log** — é uma **afirmação com consequência**
- `ghost` é um tipo válido, com dignidade
- `if_ok`, `if_doubt`, `if_not` são cláusulas contratuais, não comentários
- A IA atua como **testemunha, corretora e completadora**
- O erro não quebra o sistema — ele entra para a linha do tempo

---

## 🔁 Ghosts e recuperação

O sistema deve possuir:

- Aceitação silenciosa de registros incompletos
- Ciclo noturno ou manual de recuperação de ghosts
- Análise estatística de campos ausentes
- Logs que apontem taxa de completude e pontos de ruptura

---

## 🧠 Finalidade

Este repositório é o **núcleo computável da linguagem LogLine**, usado por todos os sistemas da VoulezVous — incluindo FlipApp, TV, AgentOS, automações e validadores — como base confiável para:

- Registro semântico de ações
- Geração de consequência auditável
- Operação assistida por IA com rastreabilidade
- Criação de cultura institucional real

> ⚠️ Nada pode ser deletado sem gerar uma LogLine  
> ⚠️ Nenhum campo pode ser ignorado sem consequência simbólica  
> Este repositório representa a linguagem oficial da consequência institucional.