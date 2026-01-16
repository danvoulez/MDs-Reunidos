
# 🧩 Especificação de Integração: AriaMotor + Supabase + Timeline LogLineOS

## 🎯 Objetivo

Transformar o AriaMotor em um runtime institucional completo com:

- Conexão ao Supabase como backend institucional
- Timeline viva, reversível, auditável e derivável
- Execução de spans com rollback e replay
- Persistência segura com autenticação e ACL (RLS)

---

## 🔌 1. Conector Supabase (`src/integrations/supabase_connector.rs`)

### Funções principais:
- `save_span(span: Span) -> Result<()>`
- `load_spans(filter: SpanQuery) -> Vec<Span>`
- `get_user_token() -> Option<User>`
- `configure_policies() -> Result<()>`

### Campos esperados no Supabase:
| Campo         | Tipo        | Descrição                         |
|---------------|-------------|----------------------------------|
| `id`          | UUID        | ID do span                       |
| `type`        | Text        | Tipo do span                     |
| `from`        | Text        | Autor                            |
| `to`          | Text        | Destinatário                     |
| `grammar`     | Text        | Gramática aplicada               |
| `content`     | JSONB       | Conteúdo                         |
| `timestamp`   | Timestamp   | Tempo de criação                 |
| `veredito`    | JSONB       | Resultado, julgamento, erro      |

### Requisitos:
- Autenticar com token Supabase via header `Authorization: Bearer`
- Suporte a RLS por usuário `from`, `to` ou `tenant_id`

---

## 🧭 2. Timeline institucional (`src/timeline/mod.rs`)

### Estrutura central:
```rust
pub struct Timeline {
    pub spans: Vec<Span>,
}
```

### Funções:
- `colapsar(span: Span) -> Result<SpanResult>`
- `replay(span_id: &str) -> Result<SpanResult>`
- `rollback(span_id: &str) -> Result<()>`
- `timeline_state() -> StateSnapshot`
- `query_timeline(filter: TimelineQuery) -> Vec<Span>`

### Tipos especiais:
- `SpanResult`: resultado de execução (ok, erro, reversível)
- `StateSnapshot`: estado derivado de spans até T
- `Veredito`: if/then/else resolvido no tempo

---

## 🔐 3. Policies Supabase

### Tabelas:
- `spans`: contendo todos os registros
- `pessoas`, `papeis`, `circulos`: para controle de acesso

### Políticas:
- `SELECT`: apenas se `auth.uid() = span.from` ou `in_circulo(span.to)`
- `INSERT`: apenas com `type`, `from`, `grammar`, `content`, `timestamp`
- `DELETE`: proibido
- `UPDATE`: apenas campo `veredito`, se `from = auth.uid()`

---

## 🧠 4. Integração com CLI `logline`

```bash
logline colapsar contrato:123
logline despachar contrato:456 para:rafa
logline replay execucao:789
logline rollback erro:991
```

Comandos são transformados em spans, enviados ao Supabase e executados via Timeline.

---

## 🧪 5. Testes esperados

- `span_colapsa_ok.logline`: retorna `veredito.ok`
- `span_colapsa_litigio.logline`: gera `span:type=acionado`
- `span_reversao_ok.logline`: desfaz ação anterior
- `span_replay_total.logline`: reproduz sequência inteira

---

## 📦 Estrutura esperada no projeto

```
aria_motor/
├── src/
│   ├── timeline/
│   │   ├── mod.rs
│   │   └── state.rs
│   ├── integrations/
│   │   └── supabase_connector.rs
│   └── cli/
│       └── logline.rs
├── grammar/
│   └── grammar_constitution.lll
├── config/
│   └── supabase.toml
```

---

## ✅ Resultado esperado

O AriaMotor será capaz de:
- Executar spans com reversão
- Persistir tudo institucionalmente no Supabase
- Obedecer regras de acesso (RLS)
- Rodar como LogLineOS real
