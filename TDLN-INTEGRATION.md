# TDLN-INTEGRATION.md — UBL + Pactum (TDLN-native clauses) + “Chip as Text”

This document defines how **TDLN SemanticUnits** integrate with:

- **UBL** (Agreement lifecycle + governance + evidence)
- **Pactum** (deterministic executable kernel + receipts)
- **TDLN-Chip** (optional materialization), with a strict philosophy:

> **The best “chip” is still a text file.**  
> Hardware acceleration is an optimization layer, not the source of truth.  
> The source of truth is the **canonical text** of the SemanticUnit and the **deterministic receipts**.

---

## 1. Integration Goals

1. **TDLN-native clauses:** Agreements store clauses as SemanticUnits (`.tdln`) directly.
2. **Deterministic meaning:** every SemanticUnit has a canonical hash (proof anchor).
3. **Deterministic execution:** SemanticUnits can be compiled/materialized into Pactum kernels that produce receipts.
4. **Chip as text:** a “chip backend” is represented by a *textual artifact* (a manifest / netlist / IR) that is hashable, reviewable, and reproducible.

---

## 2. Clause Contract in UBL

### 2.1 Clause type
UBL clauses containing TDLN MUST use:

- `clause.type = "tdln.semantic_unit"`

### 2.2 Clause content
`clause.content` MUST be UTF-8 JSON representing a TDLN `SemanticUnit` (TDLN v2.0).

### 2.3 Clause metadata
`clause.conditions` SHOULD include:

```json
{
  "tdln_spec_version": "2.0.0",
  "tdln_node_type": "semantic_unit",
  "tdln_id": "su_...",
  "tdln_hash": "blake3:<64hex>",
  "purpose": "riskpact.metric_rule | riskpact.breach_rule | riskpact.settlement_rule",
  "compiler": "ubl-tdln/0.1"
}
```

### 2.4 Required validation (normative)
On Agreement creation/activation, the host MUST:

1. Parse `clause.content` as JSON.
2. Validate minimal SemanticUnit shape (see §3).
3. Recompute the canonical TDLN hash and verify it matches:
   - `SemanticUnit.hash`, and
   - `conditions.tdln_hash` (if present).
4. Refuse activation if any required `purpose` is missing.

Recommended stable errors:
- `UBL_ERR_TDLN_INVALID`
- `UBL_ERR_TDLN_HASH_MISMATCH`
- `UBL_ERR_TDLN_MISSING_PURPOSE`

---

## 3. Minimal TDLN SemanticUnit Contract (Host-Required)

This integration does not require the full TDLN language surface. It requires a minimal contract that supports:

- deterministic hashing
- deterministic extraction of Pactum terms
- optional materialization hints

### 3.1 Required fields
A SemanticUnit MUST contain:

- `tdln_spec_version: "2.0.0"`
- `node_type: "semantic_unit"`
- `id: string`
- `hash: string` (BLAKE3 digest in canonical format, e.g. `blake3:<hex>`)
- `body: object` (the unit’s semantics)
- `meta: object` (optional but recommended)

### 3.2 Canonicalization and hashing (normative)
The host MUST compute `tdln_hash(unit)` exactly as TDLN specifies. Until you vendor the official reference algorithm, use a *temporary, explicitly versioned* rule:

**TDLN_HASH_V0 (temporary):**
1. Remove any fields that are explicitly declared non-hashable by TDLN (if any).
2. Canonicalize JSON:
   - objects: keys sorted lexicographically
   - arrays: preserve order
   - no whitespace
   - UTF-8
3. Compute BLAKE3 over canonical bytes.
4. Encode: `blake3:<lowercase_hex>`

**Important:** This document treats `TDLN_HASH_V0` as a temporary bridge. Once the official TDLN hash spec is imported, bump the integration version and require it.

### 3.3 Purpose registry (recommended)
SemanticUnits used in `pactum-riskpact/0.2` SHOULD declare `meta.purpose` (and/or `clause.conditions.purpose`) from:

- `riskpact.metric_rule`
- `riskpact.breach_rule`
- `riskpact.settlement_rule`
- `riskpact.oracle_policy` (optional)
- `riskpact.dispute_policy` (optional)

The host MUST validate presence of the required purposes for the agreement type.

---

## 4. Deterministic Extraction (TDLN → Pactum)

### 4.1 Rule: extraction must be deterministic
If the host cannot deterministically extract required Pactum terms from a SemanticUnit, it MUST fail compilation.

Stable error:
- `UBL_ERR_TDLN_UNSUPPORTED_EXTRACTION`

### 4.2 Minimal extraction interface (recommended)
Define a narrow “extraction API” over the SemanticUnit’s `body`:

- `metric_id: string`
- `threshold_z: uint-string`
- `duration_d: uint-string`
- `cap_q: uint-string`
- `oracle_quorum_clock: uint-string`
- `oracle_quorum_metric: uint-string`

### 4.3 Suggested extraction pattern: “Anchors”
To keep extraction robust, put explicit anchors in the SemanticUnit:

```json
{
  "body": {
    "anchors": {
      "metric_id": "metric:ETHUSD",
      "threshold_z": "100",
      "duration_d": "60000",
      "cap_q": "1000",
      "oracle_quorum_clock": "2",
      "oracle_quorum_metric": "2"
    },
    "semantics": { "...": "..." }
  }
}
```

The compiler should read only `body.anchors.*` for Pactum parameters.  
Everything else is meaning, provenance, and optional advanced logic.

---

## 5. Pactum Materialization (TDLN → pact.json)

### 5.1 Pactum is the executable kernel
The Pactum `pact.json` is derived deterministically from:

- Agreement parties + keys
- oracle pubkey lists
- extracted anchors from SemanticUnits

### 5.2 Hash linking rules
- `tdln_hash` anchors meaning
- `pact_hash` anchors executable terms

Recommended: include the TDLN hashes inside the Pactum pact IR as metadata:

```json
{
  "terms": { "...": "..." },
  "tdln": {
    "metric_rule_hash": "blake3:...",
    "breach_rule_hash": "blake3:...",
    "settlement_rule_hash": "blake3:..."
  }
}
```

This ties “meaning” to “execution” without making the runtime depend on the full TDLN evaluator.

---

## 6. TDLN-Chip Integration: “Chip as Text”

### 6.1 Philosophy
A “chip backend” must never be an opaque binary blob. The canonical representation is:

- a **text file** IR (netlist / schedule / lowered representation)
- deterministically generated from the SemanticUnit (and/or pact)
- hashable and reviewable
- reproducible from source inputs

### 6.2 Chip artifact contract (recommended)
Represent chip materialization as a text artifact:

- `chip_ir.txt` (or `chip_ir.json`)
- `chip_ir_hash = hash_json("tdln:chip_ir:0", chip_ir_text_or_json)`

Store it as UBL evidence:

- `EvidenceRef { kind: "hash", uri: "tdln-chip:ir", hash: chip_ir_hash }`

### 6.3 Backend selection: optional and non-authoritative
The host MAY choose a backend based on hints:

- default: `software`
- optional: `chip`

But the backend MUST be **conformant**:
- output `state1/outputs/trace/receipt` must match the software backend for the same inputs
- if it cannot, it is not a valid backend for this protocol version

### 6.4 Materialization hints (non-normative)
In a clause’s metadata:

```json
{
  "materialization": {
    "preferred": "software | chip",
    "chip_profile": "tdln-chip/v0",
    "hot_path": true,
    "latency_target_us": "500"
  }
}
```

If present, these are advisory only. The protocol correctness is independent of hints.

---

## 7. Conformance Requirements for TDLN-Chip

A Chip backend is conformant if:

1. For all golden fixtures, `chip_backend(step)` produces identical:
   - `state1`
   - `outputs`
   - `trace`
   - `receipt_hash` (and all receipt component hashes)

2. The chip IR artifact is reproducible:
   - identical inputs → identical `chip_ir.txt` → identical `chip_ir_hash`

Recommended CI policy:
- run golden fixtures against `software`
- optionally run a subset against `chip` if configured
- diff receipts; fail CI on mismatch

---

## 8. Minimal Implementation Checklist

1. Implement `tdln.validateSemanticUnit()` (parse + required fields)
2. Implement `tdln.hashSemanticUnit()` (temporary `TDLN_HASH_V0` unless the official algorithm is vendored)
3. Enforce required `purpose`s for `pactum-riskpact/0.2`
4. Implement `tdln.extractAnchors()` for RiskPact parameters
5. Compile to Pactum `pact.json` including TDLN hash metadata
6. Optional: emit `chip_ir.txt` as evidence (no execution dependency)

---

## 9. Stable Error Tokens (Recommended)

UBL-side:
- `UBL_ERR_TDLN_INVALID`
- `UBL_ERR_TDLN_HASH_MISMATCH`
- `UBL_ERR_TDLN_MISSING_PURPOSE`
- `UBL_ERR_TDLN_UNSUPPORTED_EXTRACTION`

Pactum-side:
- `PCT_ERR_*` (see Pactum SPECIFICATION and CONFORMANCE)

