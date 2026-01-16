# CONFORMANCE.md — Pactum RiskPact + UBL–Pactum Profile

This repository is conformance-driven: **behavior is locked by fixtures**.  
An implementation is “conformant” only if it reproduces the same deterministic artifacts (hashes, state, outputs, trace) from the same inputs.

This document covers:

1) **Pactum RiskPact V0.2** conformance (Rust + TypeScript parity)  
2) **UBL–Pactum Profile v0.1** conformance (Agreement → Pactum compilation + execution anchoring)

---

## 1. Conformance Principles

### 1.1 Determinism is the API
For a given `(pact.json, state0.json, envelope.json)` the engine must produce exactly:

- `state1.json`
- `outputs.json`
- `trace.json`
- `receipt.json`

and the receipt’s hashes must recompute correctly.

### 1.2 Fixtures are normative
Fixtures are not “examples”; they are **protocol test vectors**.  
Changing fixture outputs is equivalent to changing the protocol and must be treated as a versioned change.

### 1.3 Stable error tokens
Negative tests match **stable error tokens** (substrings), not full messages.

Examples:
- `PCT_ERR_QUORUM_NOT_MET`
- `PCT_ERR_DUP_SIGNER`
- `PCT_ERR_SEQ_SKIP`
- `PCT_ERR_SEQ_REPLAY`
- `PCT_ERR_ORACLE_ID_MISMATCH`

---

## 2. Repository Layout (recommended)

### 2.1 Pactum fixtures
```
tests/
  fixtures/                # Case1
  fixtures_case2/
  fixtures_case3/
  ...
  fixtures_caseN/
```

Each **positive** fixture directory contains:
- `pact.json`
- `state0.json`
- `envelope.json`
- `expected_state1.json`
- `expected_outputs.json`
- `expected_trace.json`
- `expected_receipt.json`

Each **negative** fixture directory contains:
- `pact.json`
- `state0.json`
- `envelope.json`
- `expected_error.txt`   # contains a single token, e.g. PCT_ERR_SEQ_SKIP

### 2.2 Fixture generators (Rust binaries)
```
src/bin/
  gen_fixtures.rs
  gen_fixtures_case2.rs
  ...
  gen_fixtures_caseN.rs
```

Generators must be **deterministic** (no randomness, no wall-clock dependency).  
Key derivation must be deterministic (e.g. `derive_signing_key("label")`).

### 2.3 TypeScript harness
```
ts/
  src/golden.ts        # runs a positive fixture directory
  src/expect_fail.ts   # runs a negative fixture directory
  package.json         # scripts: golden:caseX, fail:caseY
```

---

## 3. Pactum RiskPact V0.2 — Conformance Commands

### 3.1 Generate all fixtures (Rust)
Run each generator once to refresh on-disk fixtures:

```bash
cargo run --bin gen_fixtures
cargo run --bin gen_fixtures_case2
cargo run --bin gen_fixtures_case3
# ...
cargo run --bin gen_fixtures_caseN
```

### 3.2 Run Rust tests
Run all tests:

```bash
cargo test
```

Or run a specific case:

```bash
cargo test pactum_riskpact_v0_golden
cargo test pactum_riskpact_v0_case7_golden
cargo test pactum_case10_seq_replay_rejects
```

### 3.3 Run TypeScript tests (parity)
From `ts/`:

```bash
npm ci
npm run golden:case1
npm run golden:case2
npm run golden:case3
npm run golden:case7
npm run fail:case4
npm run fail:case5
npm run fail:case6
npm run fail:case8
npm run fail:case9
npm run fail:case10
npm run fail:case11
```

> If a fixture passes in Rust but fails in TypeScript, parity is broken. Treat as a protocol defect.

---

## 4. What a Golden Test MUST Verify

A **golden** test must validate:

1) **Structural equality**
- produced `state1` equals `expected_state1`
- produced `outputs` equals `expected_outputs`
- produced `trace` equals `expected_trace`

2) **Receipt hash correctness**
Recompute and compare:
- `pact_hash = hash_json("pactum:pact:0", pact)`
- `prev_state_hash = hash_json("pactum:state:0", state0)`
- `envelope_hash = hash_json("pactum:envelope:0", envelope)`
- `new_state_hash = hash_json("pactum:state:0", state1)`
- `outputs_hash = hash_json("pactum:outputs:0", outputs)`
- `trace_hash = hash_json("pactum:trace:0", trace)`

3) **Optional `receipt_hash`**
If `expected_receipt.json` contains `receipt_hash`, recompute:
- `hash_json("pactum:receipt:0", receipt_without_receipt_hash)`

---

## 5. What a Negative Test MUST Verify

A **negative** test must:

- call `step_risk_pact_v0(...)`
- assert it returns an error
- assert the error string contains the exact token in `expected_error.txt`

Example:
- if `expected_error.txt` contains `PCT_ERR_SEQ_SKIP`, the runtime must produce an error containing `PCT_ERR_SEQ_SKIP`.

---

## 6. Adding a New Case (Process)

### 6.1 Create generator
1) Copy an existing generator `gen_fixtures_caseX.rs`
2) Build the new fixture directory `tests/fixtures_caseY/`
3) Write inputs (`pact.json`, `state0.json`, `envelope.json`)
4) If positive: run the engine and write expected outputs  
   If negative: write `expected_error.txt` with stable token

### 6.2 Add tests
- Positive: `tests/golden_caseY.rs`
- Negative: `tests/golden_caseY.rs` (reject test) or `tests/fail_caseY.rs`

### 6.3 Add TypeScript script
Add one script per case:
- `golden:caseY` for positive
- `fail:caseY` for negative

### 6.4 Update CI
Add:
- run generator(s)
- run Rust tests
- run TS scripts for the new case

---

## 7. UBL–Pactum Profile v0.1 — Conformance

This profile adds *one more* conformance surface:

### 7.1 Compiler determinism
Given an input UBL Agreement (or the event sequence that creates it), the compiler must deterministically produce:
- `pact.json`
- `pact_hash`

**Conformance fixture should include:**
- `agreement.json` (or `ledger_events.json`)
- `expected_pact.json`
- `expected_pact_hash.txt`

### 7.2 Execution anchoring
Given the compiled `pact.json` + a Pactum envelope, the UBL host must:
- execute the Pactum step
- store the receipt (or receipt hash) as ledger evidence/events
- enable rehydration from receipts

**Conformance fixture should include:**
- `agreement.json`
- `pact.json`
- `state0.json`
- `envelope.json`
- `expected_receipt_hash.txt`
- (optional) expected UBL ledger events emitted by the host

### 7.3 Minimal UBL conformance checks
A profile-conformant UBL host MUST:
- validate TDLN clause parse + hash (reject invalid `.tdln`)
- refuse activation if required clause purposes are missing
- refuse envelope submission that fails Pactum auth rules (or reject at runtime with `PCT_ERR_*`)
- store receipts in a replayable way (event-sourced evidence)

---

## 8. One-liners (recommended)

### Rust: format + lint + tests
```bash
cargo fmt --check && cargo clippy -- -D warnings && cargo test
```

### TypeScript: install + all scripts
```bash
cd ts && npm ci && npm run test:all
```

> Tip: define `test:all` to run all `golden:*` and `fail:*` scripts.

---

## 9. Troubleshooting

### Hash mismatch but JSON “looks the same”
- canonicalization mismatch (key ordering, whitespace, number vs string)
- ensure protocol integers are strings (`"uint"`), not JSON numbers
- verify the exact domain tag used for each hash

### Signature invalid
- ensure message is `tag || 0x00 || raw_hash_bytes`
- ensure hash bytes are 32 raw bytes, not hex string bytes
- ensure `oracle_id == signer_pub` for oracle events

### Quorum failures
- verify distinct signers per `seq`
- verify allowlist membership per oracle class
- ensure `seq` is exactly `round+1` for commits (no skip/replay)

---

## 10. Versioning Policy

- Any change that affects:
  - canonicalization
  - domain tags
  - signature message format
  - state transition semantics
  - trace shape (for existing cases)

  must be treated as a protocol change and requires:
  1) new version identifier (V0.3+), and
  2) new conformance cases (do not silently “update” old fixtures).
