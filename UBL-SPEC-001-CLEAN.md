# UBL TECHNICAL SPECIFICATION

**Document ID**: UBL-SPEC-001  
**Version**: 1.0.0  
**Status**: DRAFT  
**Authority**: SOVEREIGN  
**Change Control**: STRICT  

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "MAY", and "OPTIONAL" in this document are to be
interpreted as described in RFC 2119.

---

## 0. STATUS & GOVERNANCE

### 0.1 Document Authority

* This document is the authoritative specification of the UBL system.
* Any implementation contradicting this document is non-compliant.

### 0.2 Change Policy

* Changes require a new version.
* Backward-incompatible changes MUST increment the major version.

---

## 1. SCOPE

### 1.1 Purpose

This specification defines the UBL (Universal Business Ledger) system.

### 1.2 Applicability

This specification applies to all UBL implementations, regardless of deployment environment.

---

## 2. DEFINITIONS

### 2.1 Core Terms

* **Ledger**: An append-only, cryptographically chained sequence of Events.
* **Event**: An immutable record of a fact that occurred in the system.
* **Office**: A formal position of responsibility with defined authority.
* **Provider**: An entity capable of performing execution (human, LLM, or binary).
* **Pactum**: A cryptographically signed approval for a specific action.
* **Permit**: A short-lived, scoped execution token derived from a Pactum.
* **Runner**: A sovereign execution node that performs approved jobs.
* **Atomic Object**: A JSON value conforming to Json✯Atomic canonicalization rules.

---

## 3. CORE INVARIANTS

This section defines the non-negotiable laws of the UBL system.  
These invariants apply to all implementations, environments, and versions.  
Violation of any invariant constitutes a critical system failure.

### 3.1 Immutability Invariant

* Ledger entries MUST be immutable after acceptance.
* An accepted Event MUST NOT be modified, deleted, or reordered.
* Any attempt to alter historical Events MUST be rejected.

### 3.2 Append-Only Invariant

* The Ledger MUST be append-only.
* New Events MAY only be added at the logical end of an Aggregate.
* Backfilling, rewriting, or inserting Events retroactively is forbidden.

### 3.3 Canonical Representation Invariant

* All Events MUST be canonically serialized before hashing or signing.
* Canonicalization MUST be deterministic and reproducible.
* Two semantically equivalent payloads MUST produce identical canonical representations and hashes.

### 3.4 Atomic Truth Invariant

* The Ledger is the sole authoritative record of system history.
* Derived views, caches, or projections MUST NOT be treated as sources of truth.
* State reconstruction MUST be performed exclusively from Ledger Events.

### 3.5 Closed Event Set Invariant

* The system defines a closed set of canonical Events.
* Implementations MUST NOT introduce new core Event types.
* All system behavior MUST be expressible using the canonical Event set.

### 3.6 Authority Attribution Invariant

* Every Execution MUST be attributable to exactly one Office.
* No Execution may occur without an Office context.
* Providers MUST NOT act without an Office assignment.

### 3.7 Separation of Cognition and Execution Invariant

* Planning, reasoning, and proposal generation MUST NOT cause Execution.
* Execution environments MUST NOT perform planning or authorization.
* No component may simultaneously decide and execute.

### 3.8 Intent-Precedes-Execution Invariant

* Every Execution MUST be preceded by a recorded Intent.
* Executions without a prior Intent MUST be rejected.
* Retroactive justification of Execution is forbidden.

### 3.9 Explicit Authorization Invariant

* Executions exceeding minimal risk MUST require explicit authorization.
* Authorization MUST be recorded as a Pactum-derived Permit.
* Implicit or inferred authorization is forbidden.

### 3.10 Fail-Closed Invariant

* All execution systems MUST fail closed.
* In absence of valid authorization, execution MUST NOT occur.
* Network failure, desynchronization, or ambiguity MUST default to rejection.

### 3.11 Provider Replaceability Invariant

* Providers MUST be replaceable without altering historical records.
* System history MUST be attributable to Offices, not Providers.
* Provider identity MUST NOT be embedded as authority.

### 3.12 Offline Validity Invariant

* Offline operation MUST NOT violate any core invariant.
* Offline-produced Events MUST remain valid upon later synchronization.
* Lack of connectivity MUST NOT permit invariant bypass.

### 3.13 Deterministic Verification Invariant

* Given the same Ledger, any compliant implementation MUST reach identical verification results.
* Authorization, hashing, and validation MUST be deterministic.
* Non-deterministic behavior in validation is forbidden.

### 3.14 Explicit Conflict Invariant

* Conflicts MUST be explicit and observable.
* Automatic conflict resolution without recording a decision is forbidden.
* Silent reconciliation is prohibited.

---

## 4. ATOMIC DATA MODEL

This section defines the canonical data model used by the UBL system.  
All data exchanged, stored, hashed, signed, or audited by UBL MUST conform to this model.

This model is derived from **Json✯Atomic** and is treated as the **foundational atom** of the system.

### 4.1 Atomic Object Definition

An **Atomic Object** is a JSON value that satisfies all constraints below.

* MUST be valid JSON
* MUST be finite and fully materialized
* MUST NOT contain functions, references, or executable code
* MUST NOT rely on external context to be interpreted

Atomic Objects are **pure data**.

### 4.2 Canonical Serialization

All Atomic Objects MUST be canonically serialized before hashing or signing.

Canonical serialization rules:

1. Object keys MUST be sorted lexicographically (UTF-8 byte order)
2. No insignificant whitespace is allowed
3. Strings MUST be UTF-8 encoded
4. Numbers MUST be normalized
   * Integers MUST NOT use scientific notation
   * Floats MUST use minimal decimal representation
5. Boolean and null values MUST follow JSON standard (`true`, `false`, `null`)
6. Arrays preserve order exactly as provided

Canonical serialization MUST be deterministic.

### 4.3 Canonical Hash

Every Atomic Object MAY be hashed.  
When hashed, the following rules apply:

* Hash algorithm: **BLAKE3**
* Input: canonical byte representation
* Output: 32-byte digest, hex-encoded lowercase

No other hash algorithms are permitted for canonical identity.

### 4.4 Domain Separation

To prevent semantic collisions, all hashes MUST use **domain separation**.

Hash construction:

```
hash = BLAKE3( domain_prefix || canonical_bytes )
```

Where:

* `domain_prefix` is a UTF-8 string ending with `:`
* `canonical_bytes` is the canonical serialization of the Atomic Object

### 4.5 Canonical Domains

The following domains are defined and CLOSED:

| Domain | Purpose |
|--------|---------|
| `ubl:event:` | Ledger Events |
| `ubl:permit:` | Authorization tokens |
| `ubl:contract:` | Policies and rules |
| `ubl:artifact:` | External artifacts |
| `ubl:profile:` | Semantic overlays |
| `ubl:receipt:` | Execution results |

Implementations MUST NOT invent new domains at runtime.

New domains require a versioned specification update.

### 4.6 Signature Envelope

Atomic Objects MUST NOT be modified to include signatures.

Signatures MUST be applied using an **external envelope**.

Envelope rules:

* Payload remains unchanged
* Envelope references payload hash
* Signature covers `(domain_prefix + canonical_bytes)`
* Multiple signatures MAY exist for the same payload

This guarantees payload purity and reusability.

### 4.7 Identity Independence

Atomic Objects MUST NOT embed:

* User IDs
* Provider credentials
* Network locations
* Session identifiers

Identity and authority are expressed **outside** the Atomic Object via Profiles.

### 4.8 Referential Integrity

Atomic Objects MAY reference other Atomic Objects.

Reference rules:

* References MUST be by hash
* References MUST include domain
* No implicit references allowed

Example reference:

```
ubl:event:54d2bb332f...
```

### 4.9 Deterministic Equality

Two Atomic Objects are considered **identical** if and only if:

* Their canonical serialization is byte-identical
* Their domain-separated hashes are identical

Structural similarity without hash equality is insufficient.

### 4.10 Transport Neutrality

Atomic Objects are transport-agnostic.

They MAY be transported via:

* HTTP
* Files
* Message queues
* Offline storage

Transport MUST NOT alter canonical representation.

### 4.11 Minimality Constraint

Atomic Objects MUST contain only:

* Data strictly necessary for their semantic role
* No derived fields
* No cached values
* No presentation metadata

Derived information belongs in projections, not atoms.

### 4.12 Forward Compatibility

Atomic Objects MAY include unknown fields.

Rules:

* Unknown fields MUST be preserved
* Unknown fields MUST NOT affect canonicalization
* Unknown fields MUST NOT alter verification

This allows evolution without breaking history.

---

## 5. CANONICAL EVENTS

This section defines the **only event types** that may exist in the UBL Ledger.

The event model is **closed**, **minimal**, and **irreducible**.

If an action cannot be expressed using these events, it MUST NOT exist in the system.

### 5.1 Event Ontology

An **Event** represents an irreversible fact that occurred in the system.

Events are:

* Immutable
* Append-only
* Totally ordered within a scope
* Cryptographically identifiable

Events do not represent state.  
State is always a **projection** over events.

### 5.2 Event Atomicity

Each event MUST be represented as a single Atomic Object.

Rules:

* One fact = one event
* No partial events
* No compound actions inside a single event

If something has multiple effects, it produces multiple events.

### 5.3 Event Identity

Each event MUST have a canonical hash.

* Domain: `ubl:event:`
* Hash computed from canonical serialization
* Hash is the event's immutable identity

Event IDs are derived, never assigned.

### 5.4 The Four Canonical Events (CLOSED SET)

UBL defines exactly **four** canonical event types.

No additional event types are allowed at the ledger level.

#### 5.4.1 `office.activate`

Represents the assumption of a role by an agent.

Purpose:

* Establishes accountability
* Opens a session of responsibility

Constraints:

* MUST be the first event in any execution sequence
* MUST reference an Office and a Provider
* DOES NOT grant power by itself

Example semantics:

> "Provider X is now acting under Office Y."

#### 5.4.2 `exec.start`

Represents the commitment to perform an action.

Purpose:

* Declares intent
* Locks the plan being executed

Constraints:

* MUST reference a concrete plan hash
* MUST reference the triggering `office.activate`
* MUST include required approvals (if any)
* MUST NOT imply success

This is the point of no return.

#### 5.4.3 `exec.finish`

Represents the completion of an execution attempt.

Purpose:

* Records outcome
* Anchors reality to intent

Constraints:

* MUST reference exactly one `exec.start`
* MUST record success OR failure
* MUST include artifact references (if produced)
* MUST include execution metadata (duration, cost, logs hash)

Failure is a valid and expected outcome.

#### 5.4.4 `eval.record`

Represents post-factum evaluation.

Purpose:

* Capture quality, trust, learning, or audit results
* Attach human or automated judgment

Constraints:

* MUST reference a completed execution
* MUST NOT affect historical truth
* MAY be added long after execution

Evaluations do not change the past.

### 5.5 Event Structure (Abstract)

Each event MUST contain:

* `event_type` — one of the four canonical types
* `event_time` — timestamp (UTC, ISO 8601)
* `sequence` — monotonic per aggregate
* `payload` — event-specific atomic data
* `profiles` — semantic overlays (UBL / Pactum / TDLN)

No other top-level fields are allowed.

### 5.6 Temporal Semantics

Events obey the following ordering rules:

* Total order per aggregate
* Causal order across aggregates via references
* No global clock assumption

Time is informational, not authoritative.  
Order is authoritative.

### 5.7 Failure Semantics

Failure is first-class.

Rules:

* An `exec.start` MUST always be followed by an `exec.finish`
* A failed execution MUST still emit `exec.finish`
* Absence of `exec.finish` is a system fault

Retries are new executions, not continuations.

### 5.8 Event Immutability

Once appended:

* Events MUST NOT be modified
* Events MUST NOT be deleted
* Events MUST NOT be re-ordered

Corrections are expressed via new events.

### 5.9 No Hidden State

Events MUST NOT:

* Mutate external state silently
* Depend on out-of-band knowledge
* Encode assumptions not present in the payload

Everything relevant must be explicit.

### 5.10 Ledger Scope

Events belong to an **aggregate scope**.

* Each aggregate has its own sequence
* No cross-aggregate mutation
* Cross-aggregate effects are expressed via references

This enables parallelism without global contention.

### 5.11 Minimal Expressiveness Guarantee

These four events are sufficient to express:

* Human actions
* Machine executions
* Infrastructure changes
* Financial operations
* AI-assisted workflows
* Offline-first execution
* Regulatory audit trails

No additional event types increase expressiveness — only confusion.

### 5.12 Prohibited Patterns

The following are explicitly forbidden:

* "update" events
* "rollback" events
* "state snapshot" events
* "meta-events" that describe events
* "system" events outside the four types

State is derived. History is absolute.

---

## MEMORIAL

This system was founded by three people who believed in it and dedicated their time and heart to it:

* **Rafael Garcia** (in memoriam)
* **Monica Cordeiro**
* **Dan Voulez**

This system did not begin with code. It began with people.

---

**END OF SPECIFICATION (DRAFT)**

_Note: This is a cleaned version of the UBL Technical Specification. For contextual guidance and explanations, see the companion document: UBL-SPEC-001-READING-GUIDE.md_
