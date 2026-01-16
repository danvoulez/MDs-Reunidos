# LogLine — A Computable Institutional Language

> “The git commit of reality.”

LogLine is a **computable institutional language** for recording, interpreting, and executing *real-world* events with intention and accountability. It is deliberately **human‑centric** and **machine‑readable**, so that every meaningful action can be stated in plain language and then validated, simulated, executed, and audited by machines.

This repository houses the baseline **README/whitepaper (v0.1)**, a minimal **grammar sketch**, canonical **examples**, and execution model notes.

---

## Why LogLine

- **Human first**: syntax designed to be legible to non‑developers.
- **Machine strict**: fields are typed and validated; execution is deterministic where possible.
- **Institutional dignity**: each entry encodes agency, responsibility, and reversible outcomes.
- **Single form, many domains**: the same sentence can express deploys, legal acts, social acknowledgements, and operational changes.

---

## Canonical Form

A LogLine is a small, structured sentence — “**who did what to this, when** … with confirmations and fallbacks.”

```yaml
logline: register            # verb (action type)
who: "dan"
what: "publish whitepaper v0.1"
this: "logline.foundation/whitepaper"
when: "2025-09-01T23:13:49Z"
confirmed_by: ["reviewer@logline"]
expect: ["public_url available", "checksum verified"]
if_ok: "archive: whitepaper_v0.1"
if_not: "escalate: maintainer@logline"
status: "proposed"           # proposed | confirmed | rejected | executed | failed | archived
```

**Field sketch**

- `logline`: verb (see **Core Verbs** below)
- `who`: actor/agent (person, org, service account)
- `what`: action description (short, imperative phrase)
- `this`: the subject/object/resource (URI-ish or free text with an identifier)
- `when`: ISO‑8601 timestamp (declared time of intent or fact)
- `confirmed_by`: list of identities required to confirm
- `expect`: list of post‑conditions to be verified
- `if_ok` / `if_not` / `if_doubt`: fallback policy hooks
- `status`: lifecycle marker

> **Note**: The canonical form is content-addressable and signable. Stores may add `id`, `signature`, `provenance`, `attachments`, etc.

---

## Core Verbs (minimal seed set)

- `register` — record a new fact/intent
- `observe` — assert an observed fact
- `affair` — express affect/absence/concern (human signal)
- `commit` — enact a change with intent (e.g., deploy)
- `plan` — propose a sequence of acts
- `simulate` — run non‑destructive trial with expected outcomes
- `run` — execute a plan or unit (idempotent where applicable)
- `audit` — verify state against expectations and policy
- `archive` — freeze and label an artifact/state
- `refine` — produce a better/updated version (with explicit diff/motivation)

> These verbs are **extensible** via namespacing (e.g., `finance.commit`, `legal.register`).

---

## Grammar Sketch (EBNF)

This is a pragmatic sketch to ground implementers. A full grammar lives in the language spec.

```
LogLine      ::= Header Fields
Header       ::= "logline" ":" Verb
Verb         ::= "register" | "observe" | "affair" | "commit" | "plan" | "simulate" | "run" | "audit" | "archive" | "refine" | IdentNS
IdentNS      ::= Ident ( "." Ident )*
Fields       ::= Field*
Field        ::= Key ":" Value
Key          ::= Ident
Value        ::= Scalar | List | Object
Scalar       ::= String | Number | Boolean | Timestamp
List         ::= "-" Value ( NEWLINE "-" Value )*
Object       ::= (Key ":" Value)+
Timestamp    ::= ISO8601
```

---

## Execution Model

1. **Validate** — schema + signature + policy gates (RBAC).
2. **Simulate** — dry‑run the effects; compute `expect` predicates.
3. **Execute** — perform the verb; capture artifacts (logs, ids, URIs).
4. **Confirm** — collect `confirmed_by` signatures (human/agent).
5. **Audit** — assert that `expect` holds; set `status` accordingly.
6. **Fallback** — if not ok: `retry`, `escalate`, `diagnose`, or `rollback` as declared.
7. **Archive** — snapshot the outcome; attach provenance.

**Fallback policy example**

```yaml
fallback_policy:
  if: "status == 'failed'"
  then:
    - when: "error.includes('timeout')"
      do: "retry: 3, delay: 5s"
    - when: "error.includes('perm_denied')"
      do: "escalate: admin@org"
    - else: "llm_diagnose"
```

---

## End‑to‑End Examples

### 1) CI/CD deploy with guardrails
```yaml
logline: commit
who: "ci-bot@lab"
what: "deploy web v1.2.3"
this: "repo://org/web#1.2.3"
when: "2025-09-01T23:13:49Z"
expect: ["healthcheck passes", "error_rate < 0.1%"]
confirmed_by: ["release@org"]
if_ok: "archive: release_notes_v1.2.3"
if_not: "rollback: web v1.2.2"
status: "proposed"
```

### 2) Institutional acknowledgement
```yaml
logline: register
who: "board@org"
what: "approve fellowship for dan"
this: "fellowship://2025/Q4"
when: "2025-09-01T23:13:49Z"
confirmed_by: ["chair@org", "cfo@org"]
expect: ["grant_disbursed == true"]
status: "proposed"
```

### 3) Observational claim with audit
```yaml
logline: observe
who: "ops@store"
what: "inventory recount"
this: "sku://AA-3391"
when: "2025-09-01T23:13:49Z"
expect: ["count == 147", "variance <= 1%"]
status: "proposed"
```

---

## Threats & Safeguards

- **Ambiguity** → mitigated by typed fields + policy checks.
- **Over‑logging** → solved via `materiality` thresholds and retention classes.
- **Privacy** → identities use verifiable credentials; fields support redaction classes; ghost mode patterns are permitted at the store layer.
- **Supply‑chain risk** → signatures + content addressing + reproducible builds for actions touching code/artifacts.

---

## Roadmap (excerpt)

- v0.2 — reference validator (Rust), signer, and store API
- v0.3 — WASM runner; policy DSL; provenance index
- v0.4 — UI workbench; diff/merge for `refine`; multi‑tenant registry

---

## Contributing

Open an issue with a **minimal LogLine** reproducing your idea or bug. PRs should include tests and example entries.

## License

TBD by the LogLine Foundation.