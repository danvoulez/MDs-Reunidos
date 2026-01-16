# UBL–Pactum Profile v0.1
**UBL host:** `UBL-main` (Universal Business Ledger)  
**Clause format:** TDLN `.tdln v2.0` `SemanticUnit` (JSON)  
**Executable kernel:** Pactum `risk_pact` protocol **V0.2** (deterministic receipts)

This profile defines how to run **TDLN-native clauses** inside a **UBL Agreement**, and how to **materialize** (compile + execute) those clauses as a **Pactum** state machine whose transitions are anchored in the UBL ledger.

If this profile conflicts with `SPECIFICATION.md` of Pactum RiskPact V0.2, the Pactum spec is normative for Pactum artifacts (`pact.json`, `state.json`, `envelope.json`, receipts).

---

## 1. Goals

### 1.1 What this profile achieves
1. **Agreement == Execution (in practice):** a UBL Agreement can be activated into a verifiable execution kernel (Pactum).
2. **TDLN-native clauses:** UBL `terms.clauses[]` carry full `.tdln` SemanticUnits (no natural-language translation step).
3. **Deterministic compilation:** the same Agreement deterministically compiles to the same Pactum `pact_hash`.
4. **Verifiable runtime:** every applied envelope yields a Pactum receipt; UBL stores those receipts as ledger events/evidence.

### 1.2 What this profile does *not* attempt (yet)
- General UBL document coverage (Invoice/Order/etc.). This profile is **Agreement-centric**.
- ZK proofs (future V0.3+).
- Oracle-set rotation (future).

---

## 2. Existing UBL Surfaces Used

This profile intentionally reuses existing UBL structures:

- `AgreementCreated.terms.clauses[]` in `core/schema/ledger.ts`:
  - `id: string`
  - `type: string`
  - `content: string`
  - `conditions?: Record<string, unknown>`

- Agreement hooks in `core/universal/agreement-hooks-processor.ts`:
  - `HookAction { type: string; payload?: ... }`
  - Hook execution via `switch (hook.type)`.

No breaking schema changes are required for the first implementation.

---

## 3. Clause Format: TDLN SemanticUnit in UBL

### 3.1 Clause type
A TDLN clause MUST use:

- `clause.type = "tdln.semantic_unit"`

### 3.2 Clause content encoding
`clause.content` MUST be a UTF-8 string containing **JSON** that parses into a TDLN `SemanticUnit` (TDLN `.tdln v2.0`).

Recommended: store a **canonical JSON string** (no whitespace, stable key ordering if your tooling supports it). Even if you store pretty JSON, verification MUST re-canonicalize before hashing.

### 3.3 Clause conditions (metadata)
`clause.conditions` SHOULD include:

```json
{
  "tdln_spec_version": "2.0.0",
  "tdln_node_type": "semantic_unit",
  "tdln_id": "su_...",
  "tdln_hash": "<64 hex blake3>",
  "purpose": "riskpact.breach_rule | riskpact.metric_rule | riskpact.settlement_rule | ...",
  "compiler": "ubl-pactum-profile/0.1"
}
```

### 3.4 Clause verification rules (normative)
When an Agreement is created or activated, the host MUST validate each `tdln.semantic_unit` clause:

1. `JSON.parse(clause.content)` succeeds
2. The parsed object has:
   - `tdln_spec_version == "2.0.0"` (or a supported compatible version)
   - `node_type == "semantic_unit"`
   - `id` present
   - `hash` present (BLAKE3, 64 hex)
3. `conditions.tdln_hash` (if present) MUST equal the `SemanticUnit.hash`
4. The host MUST re-compute the TDLN canonical hash and verify it equals `SemanticUnit.hash`  
   (Using the canonicalization + BLAKE3 rules defined by TDLN.)

If any check fails, Agreement activation MUST fail (or the Agreement must remain non-activatable) with a stable UBL error code (recommended): `UBL_ERR_TDLN_INVALID`.

---

## 4. Agreement Type: Pactum RiskPact V0.2

### 4.1 Agreement type identifier
Define a UBL Agreement Type:

- `agreementType = "pactum-riskpact/0.2"`

### 4.2 Required roles
The AgreementType definition MUST require at least:

- `party.a` (collateral poster)
- `party.b` (claimant)
- `oracle.clock[]`
- `oracle.metric[]`

Role binding SHOULD resolve to Ed25519 public keys for Pactum.

### 4.3 Required clauses (minimum set)
A `pactum-riskpact/0.2` agreement MUST include TDLN clauses with these purposes:

1. `riskpact.metric_rule`  
   - binds `metric_id` and how to interpret metric inputs

2. `riskpact.breach_rule`  
   - expresses `threshold_z` and breach semantics

3. `riskpact.settlement_rule`  
   - expresses cap/claim semantics and settlement outputs

Optional:
- `riskpact.oracle_policy` (extra restrictions/filters)
- `riskpact.dispute_policy` (ties into UBL dispute model)

---

## 5. Deterministic Compilation: UBL Agreement → Pactum pact.json

### 5.1 Output artifacts
Compilation produces:
- `pact.json` (Pactum IR for `risk_pact`)
- `pact_hash = hash_json("pactum:pact:0", pact.json)` per Pactum spec

### 5.2 Compilation inputs (normative)
The compiler MUST use only:
- Agreement parties + resolved keys
- Agreement terms (TDLN clauses + structured fields)
- Explicit, versioned defaults

The compiler MUST NOT depend on:
- wall-clock time
- random values
- database insertion order
- non-deterministic JSON serialization

### 5.3 Mapping rules (recommended minimum)
The initial compiler can be conservative:

- Parties:
  - `parties.a_pub` ← key of role `party.a`
  - `parties.b_pub` ← key of role `party.b`

- Oracles:
  - `oracles.clock.pubkeys` ← sorted list of keys of `oracle.clock[]`
  - `oracles.metric.pubkeys` ← sorted list of keys of `oracle.metric[]`
  - `quorum` sourced from explicit agreement clause/field (string uint)

- Terms:
  - `metric_id` ← derived from `riskpact.metric_rule` SemanticUnit (deterministic extraction)
  - `threshold_z`, `duration_d`, `cap_q` ← derived from SemanticUnits or structured fields

**Important:** extraction from a SemanticUnit MUST be deterministic. If you cannot deterministically extract, require a structured clause field instead (fail compilation with `UBL_ERR_TDLN_UNSUPPORTED_EXTRACTION`).

### 5.4 Anchoring in UBL
On successful compilation, the host SHOULD record:

- Pact artifact hash (mandatory):
  - `EvidenceRef { kind: "hash", uri: "pactum:pact", hash: pact_hash }`

- Pact JSON (optional but recommended for audit):
  - `EvidenceRef { kind: "hash", uri: "pactum:pact.json", hash: pact_hash, note: "pact.json stored externally" }`

---

## 6. Execution: Pactum inside the UBL Ledger

### 6.1 Envelope submission model
UBL events (oracle feeds, collateral posts, claims) are converted into a Pactum `envelope.json`:

- `clock_event`
- `metric_event`
- `collateral_post`
- `claim_request`

Envelope creation MUST preserve:
- Pactum event signature rules
- Pactum authorization rules (allowlists + party signing)
- Pactum hardening rule: `oracle_id == signer_pub` for oracle events

### 6.2 Recording transitions
When the host executes `step_risk_pact_v0_2(pact, state0, envelope)` it MUST record the resulting receipt in UBL.

Recommended ledger events (new, profile-defined):

- `PactumPactAttached`
  - `{ agreementId, pact_hash, pact_json }`

- `PactumEnvelopeSubmitted`
  - `{ agreementId, envelope_hash, envelope_json }`

- `PactumTransitionCommitted`
  - `{ agreementId, receipt, state_hashes, outputs_hash, trace_hash, receipt_hash? }`

- `PactumTransitionRejected`
  - `{ agreementId, envelope_hash, error_token }`

At minimum, the host MUST store:
- `receipt_hash` (or the full receipt) as an EvidenceRef hash in the Agreement fulfillment/dispute record.

### 6.3 Rehydration rule
The canonical Agreement execution state for a Pactum-enabled agreement MUST be derivable from:
- `pact_hash`
- the latest committed receipt (or receipt chain)
- replay of envelopes (optional for light clients)

---

## 7. Cryptography & Identity

### 7.1 Ed25519 requirement
For a real UBL–Pactum integration, the host MUST support **real Ed25519** signatures (not mock hashes).

- Pactum event `signer_pub` format:
  - `ed25519:<base64url_nopad(pubkey_32)>`
- Pactum event `sig` format:
  - `ed25519sig:<base64url_nopad(sig_64)>`

### 7.2 Key ownership
A UBL `EntityId` that can sign MUST have an associated Ed25519 key pair (or a reference to one). The mapping MUST be stable and retrievable for:
- `party.a`, `party.b`
- oracle entities

### 7.3 Host enforcement
The UBL host MUST enforce Pactum authorization at envelope build time and again at runtime:
- party signatures for party events
- oracle allowlists for oracle events
- `oracle_id == signer_pub`

---

## 8. Conformance & Testing

### 8.1 Fixture design (recommended)
A conformance fixture set should include:

1. `agreement.json` (or the sequence of UBL ledger events that creates/activates it)
2. `pact.json` (compiled output)
3. `state0.json`
4. `envelope.json`
5. Pactum expected outputs:
   - `expected_state1.json`
   - `expected_outputs.json`
   - `expected_trace.json`
   - `expected_receipt.json`

### 8.2 Golden tests
A golden test MUST prove:
- the compiler generates the same `pact_hash`
- Pactum step produces exact expected artifacts
- receipt hashes verify against recomputation

### 8.3 Negative tests
Negative tests MUST validate stable tokens:
- Pactum: `PCT_ERR_*`
- UBL profile: `UBL_ERR_TDLN_INVALID`, `UBL_ERR_TDLN_UNSUPPORTED_EXTRACTION`, etc.

---

## 9. Security Notes

This profile inherits Pactum RiskPact V0.2 invariants:
- quorum required
- anti-gap (`SEQ_SKIP`)
- anti-replay (`SEQ_REPLAY`)
- duplicate signer rejection
- allowlists per oracle class
- `oracle_id == signer_pub` hardening

UBL adds:
- governance lifecycle (activation/fulfillment)
- dispute resolution and evidence anchoring
- access control / role assignment policies

---

## 10. Implementation Plan (Minimal)

1. Add AgreementType `pactum-riskpact/0.2`
2. Add hook action `DeployPactumKernel` (or similar) in `agreement-hooks-processor.ts`
3. Implement TDLN clause validator (parse + hash verify)
4. Implement compiler `Agreement → pact.json`
5. Implement envelope builder `UBL events → Pactum envelope`
6. Store receipts as UBL ledger events/evidence
7. Add conformance fixtures + golden tests

---

## Appendix A — Recommended HookAction

```ts
{
  "type": "DeployPactumKernel",
  "payload": {
    "pactumType": "risk_pact",
    "pactumVersion": "0.2",
    "storePactJson": true,
    "storeEnvelopeJson": true
  }
}
```

---

## Appendix B — Clause purposes (starter set)

- `riskpact.metric_rule`
- `riskpact.breach_rule`
- `riskpact.settlement_rule`
- `riskpact.oracle_policy` (optional)
- `riskpact.dispute_policy` (optional)
