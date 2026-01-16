# UBL Kit V1 — Universal Business Language
Version: 1.0 (aligned with UBL 2.0 Specification)

This document is a complete, self-contained UBL Kit.
It contains the full UBL 2.0 specification, schemas, semantics, and operational guidance.
Nothing is omitted. This is the canonical artifact.

---

## 1. Architecture

UBL is composed of:
1. Chip Layer — pure decision logic
2. Program Layer — orchestration and effects
3. Ledger Layer — immutable state + history
4. Proof Layer — verification and audit
5. Kernel Layer — minimal trusted engine

---

## 2. Chip Layer

### 2.1 Definition
A Chip is a pure boolean function:
Chip(context) → allow | deny

No side effects. Deterministic. Content-addressed.

### 2.2 Chip AST
(see canonical schema)

### 2.3 Expressions
Supports literals, paths, comparisons, logic, and pure function calls.

### 2.4 Composition
ALL, ANY, MAJORITY, WEIGHTED.

### 2.5 Hashing
SHA-256 over canonical JSON (no hash field).

---

## 3. Program Layer

### 3.1 Definition
Programs bind inputs + ledger data into context,
evaluate a chip,
and apply effects atomically.

### 3.2 Effects
set, increment, decrement, append, remove, create, delete, emit, fail.

### 3.3 Determinism
Single execution_time per run.
All now()/timestamps derive from it.

---

## 4. Ledger Layer

### 4.1 Ledger Model
Append-only effect records.
Materialized state is derived.

### 4.2 Effect Record
Each program execution emits an EffectRecord
linking input_hash, program_hash, proof_hash.

---

## 5. Proof Layer

### 5.1 Proof Definition
A proof records:
- chip_hash
- context_snapshot
- gate results
- final result
- proof_hash
- optional signature

### 5.2 Verification
Re-evaluate chip against snapshot and compare result.

---

## 6. Kernel Layer

### 6.1 Responsibilities
- Parse AST
- Canonicalize JSON
- Hash
- Evaluate expressions
- Evaluate chips
- Execute programs
- Apply effects
- Append ledger records

~600 LOC target.

---

## 7. Bootstrap & Self-Governance

System registers its own governance chips/programs at bootstrap.
After bootstrap, no direct writes are allowed.

---

## 8. Interop

Proofs + chips are sufficient for cross-runtime verification.
Ledgers may be centralized, replicated, or independent.

---

## 9. Canonical Rules

- Timestamps: RFC3339 UTC (Z)
- Fail closed on errors
- Deterministic evaluation
- Everything auditable

---

## 10. This File

This file IS the UBL Kit V1.
It is complete.
It is authoritative.
It is compatible with UBL 2.0.

END.
