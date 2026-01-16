# UBL TECHNICAL SPECIFICATION

**Document ID**: UBL-SPEC-001  
**Version**: 1.0.1  
**Status**: FROZEN  
**Authority**: SOVEREIGN  
**Change Control**: STRICT  

**This version establishes policy pinning as a constitutional invariant.**

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "MAY", and "OPTIONAL" in this document are to be
interpreted as described in RFC 2119.

## VERSION HISTORY

| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2024-12-22 | Initial specification |
| 1.0.1 | 2024-12-23 | Policy Pinning, Pactum binding clarification, artifact tombstoning, attestation levels, cross-aggregate resolution |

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

## 6. OFFICES, PROVIDERS & AUTHORITY MODEL

This section defines **who may act**, **under what authority**, and **why no agent is ever trusted by default**.

Authority in UBL is **structural**, not personal.

### 6.1 Core Principle

> **Actions are authorized by Offices, not by agents.**

An agent may execute an action **only** while occupying an Office, and **only** within the limits of that Office.

### 6.2 Office (Role of Authority)

An **Office** is a formal position of responsibility recorded in the Ledger.

An Office defines:

* What actions are allowed
* Under which conditions
* With what risk ceiling
* With what approval requirements

An Office is:

* Abstract
* Persistent
* Auditable
* Independent of who occupies it

### 6.3 Office Identity

Each Office MUST have:

* `office_id` — canonical identifier  
  Example: `office:deployer`, `office:db_migrator`, `office:media_runner`
* `risk_ceiling` — maximum allowed risk level (L0–L5)
* `allowed_actions` — explicit allowlist
* `approval_policy` — rules for Pactum requirements
* `scope` — where this Office may act (Cloud, Factory, specific runner)

An Office without explicit permissions is powerless.

### 6.4 Provider (Execution Engine)

A **Provider** is the entity that performs execution.

Providers have **capabilities**, not authority.

Examples:

* `provider:human:dan:iphone`
* `provider:llm:openai:gpt-4`
* `provider:llm:local:ollama`
* `provider:binary:rust:voulezvous_tv`
* `provider:node:LAB_512`

Providers are:

* Interchangeable
* Replaceable
* Revocable
* Non-sovereign

### 6.5 Office Occupancy

Authority exists only when a Provider **occupies** an Office.

This is expressed exclusively via the canonical event:

```
office.activate
```

Rules:

* Occupancy is time-bounded
* Occupancy is explicit
* Occupancy is auditable
* No implicit or inherited authority exists

An Office is dormant until activated.

### 6.5-A Provider Attestation Levels

Provider attestation is policy-configurable. The following levels are defined:

| Level | Code | Requirements |
|-------|------|--------------|
| A0 | None | No attestation required |
| A1 | Software | Runtime signature, version hash |
| A2 | Hardware | TPM/Secure Enclave attestation |
| A3 | Certified | Third-party audit certificate |

Policy rules MAY specify minimum attestation level per risk level.

Example policy rule:

* L4 actions REQUIRE `provider_attestation >= A2`
* L5 actions REQUIRE `provider_attestation >= A3`

Attestation is verified at `office.activate` time and recorded in the activation event.

### 6.6 Office Activation Constraints

An `office.activate` event MUST specify:

* `office_id`
* `provider_id`
* Activation timestamp
* Authentication proof (session / passkey / device)

Activation:

* DOES NOT grant unlimited power
* DOES NOT bypass approval requirements
* DOES NOT persist beyond its scope

Activation opens responsibility, not privilege.

### 6.7 Authority Flow (One-Way)

Authority flows strictly:

```
Policy → Office → Approval → Execution
```

Never:

```
Provider → Execution → Justification
```

Providers cannot escalate themselves.

### 6.8 No Provider Trust

The system assumes:

* Providers will fail
* Providers will hallucinate
* Providers will act faster than humans
* Providers will try the easiest path

Therefore:

* Providers are sandboxed
* Providers never hold secrets permanently
* Providers never hold standing credentials
* Providers never bypass approval

### 6.9 Provider Identity Is Non-Persistent

Provider identity:

* Is contextual
* May include device fingerprinting
* May include runtime attestation
* Is not a root of trust

The Ledger does not care _who you are_.  
It cares _which Office you occupied_.

### 6.10 LLMs as Providers

LLMs are treated as Providers with **zero inherent trust**.

Rules:

* LLMs may PLAN freely
* LLMs may EXECUTE only via Office occupancy
* LLMs may NEVER self-approve
* LLMs may NEVER hold permanent credentials

An LLM cannot approve its own action, even if it planned it.

### 6.11 Humans as Providers

Humans are also Providers.

Rules:

* Humans do not bypass the system
* Humans must activate Offices
* Humans must approve when required
* Humans are audited identically to machines

There is no "manual override".

### 6.12 Break-Glass Is Not Software

Emergency authority is **out-of-band**.

Rules:

* No emergency admin key exists in software
* No hidden flag bypasses policy
* Recovery requires physical or cryptographic ceremony
* Recovery produces irreversible audit events

If the system breaks, it breaks visibly.

### 6.13 Accountability Rule

For every irreversible action, the system MUST be able to answer:

* Which Office authorized this?
* Which Provider executed it?
* Which approvals existed?
* Which policy version was in effect?

If any answer is missing, the action MUST NOT execute.

### 6.14 Forbidden Patterns

The following are prohibited:

* "Service accounts" with broad permissions
* Static API keys bound to Providers
* Implicit admin roles
* Role inheritance without explicit activation
* "Trusted" agents

Trust is earned per action, not assumed.

### 6.15 Minimal Sufficiency

This model is sufficient to govern:

* Humans
* LLMs
* Scripts
* Binaries
* Offline nodes
* Future agents not yet invented

No extensions are required.

---

## 7. APPROVALS, PERMITS & RISK MODEL

This section defines **when approval is required**, **how it is expressed**, and **why execution without approval is structurally impossible**.

Approval in UBL is **cryptographic, scoped, time-bound, and irreversible**.

### 7.1 Core Principle

> **No irreversible action may execute without an explicit, verifiable approval trail.**

Approval is not a UI action.  
Approval is a **ledger event with cryptographic consequences**.

### 7.2 Risk Is Computed, Not Declared

Every action proposed to the system MUST be assigned a **risk level**.

Risk level is derived from:

* Action type
* Target scope
* Potential irreversibility
* Cost and blast radius
* Policy version in effect

The requester cannot lower risk.  
Risk is computed by policy.

### 7.3 Risk Levels (L0–L5)

| Level | Definition | Approval Requirement | Examples |
|-------|------------|---------------------|----------|
| **L0** | Read-only | None | Status, logs, queries |
| **L1** | Local reversible write | None | Drafts, notes |
| **L2** | Reversible operation | Audit only | Restart safe service |
| **L3** | External effect | Async human approval | Webhooks, emails |
| **L4** | Infrastructure / cost | Synchronous passkey | Deploy, provision |
| **L5** | Sovereignty / schema | Passkey + quorum | DB migration, key rotation |

Any action ≥ L3 **cannot** execute without approval.

### 7.4 Approval Is Expressed as Pactum

Human approval is recorded via the **Pactum Profile**.

A Pactum represents:

* Intent acknowledgment
* Explicit consent
* Responsibility assumption

Approval is never implicit.

### 7.5 Pactum Requirements (Revised)

A valid Pactum MUST include:

| Field | Type | Description |
|-------|------|-------------|
| `subject_hash` | string | Hash of the exact plan or artifact being approved |
| `policy_hash` | string | Hash of the active policy bundle (REQUIRED for L3+) |
| `risk_level` | L0-L5 | Declared risk level of the action |
| `decision` | enum | APPROVE or REJECT |
| `expires_at` | timestamp | Absolute expiration (UTC, seconds precision) |
| `quorum` | integer | Minimum number of valid signatures required |
| `votes[]` | array | Cryptographic signatures over canonical payload |

If any required field is missing or malformed, the Pactum is invalid.

**Signature Coverage:** Each vote MUST sign the canonical serialization of:

```
(subject_hash || policy_hash || risk_level || expires_at || quorum)
```

Signatures over partial or reordered fields are invalid.

### 7.6 Approval Scope Is Exact

Approvals bind to:

* One subject hash
* One action class
* One time window
* One risk level

Approvals:

* Do not generalize
* Do not roll over
* Do not apply to "similar" actions

A single byte change invalidates approval.

### 7.6-A Expiration Semantics (Normative)

* `expires_at` is an absolute timestamp, not a duration.
* Once `expires_at` passes, the Pactum is invalid. No grace period exists.
* Expired Pactums MUST NOT be used for Permit issuance.
* Expiration is a form of rejection. Expired intents are recorded as `EXPIRED`, not `PENDING`.
* There is no automatic escalation. Expiration is final for that approval attempt.
* A new Pactum may be created for the same intent if the intent itself has not expired.

### 7.7-A Quorum Semantics (Normative)

* Quorum is satisfied when `votes[].length >= quorum` with all signatures valid.
* Signatures may arrive asynchronously from different time zones.
* The order of signature arrival is irrelevant.
* Partial quorum (insufficient signatures) at expiration results in rejection.
* Signatures arriving after expiration are discarded.
* Each signer MUST have authority to approve the risk level (determined by their Office).

### 7.7 Permit (Execution Token)

A **Permit** is a short-lived execution capability derived from an approval.

Permits are:

* Cryptographically signed
* Time-limited (seconds, not minutes)
* Scope-limited
* Single-use

A Permit does not represent trust.  
It represents **temporary consent**.

### 7.8 Permit Generation Rules

A Permit MAY be generated only if:

1. A valid Pactum exists
2. Risk level requirements are satisfied
3. Policy version matches
4. TTL is within bounds
5. Target matches exactly

Permit issuance is logged.

### 7.9 Permit Properties

A Permit MUST encode:

* `office_id`
* `allowed_action`
* `target`
* `subject_hash`
* `risk_level`
* `expires_at`
* `nonce / jti`
* Issuer signature

Permits without expiration are forbidden.

### 7.10 Permit Consumption Rules

Permits:

* Are validated by the Runner
* Are checked before execution
* Are invalidated after use
* Cannot be replayed

Replay = rejection + audit event.

### 7.11 Separation of Approval and Execution

Approval and execution MUST occur in different components.

* Approval: UBL-Cloud / Vault
* Execution: Runner / Factory

No system may approve and execute the same action.

### 7.12 Human Approval Interface

Human approval MUST:

* Use hardware-backed authentication (Passkey / WebAuthn)
* Display the exact plan hash
* Require explicit confirmation
* Produce a signature bound to the decision

Clicking "approve" without seeing the plan is invalid.

### 7.13 Asynchronous vs Synchronous Approval

* **L3** approvals MAY be asynchronous
* **L4–L5** approvals MUST be synchronous
* No background auto-approval exists

Urgency does not bypass rigor.

### 7.14 Failure Modes

If approval fails:

* Action is rejected
* No partial execution occurs
* Failure is logged
* No retry without new approval

Fail-closed is mandatory.

### 7.15 Negative Guarantees

The system explicitly forbids:

* Blanket approvals
* Standing permits
* Time-unbounded approvals
* Provider-issued approvals
* Auto-approval loops

Any attempt triggers audit flags.

### 7.16 Accountability Rule

For every executed action ≥ L3, the system MUST prove:

* Who approved
* What was approved
* When it was approved
* Under which policy
* Under which risk classification

If proof is incomplete, execution is illegal.

---

## 8. RUNNERS, EXECUTION & THE WALL

This section defines **how execution happens**, **where power physically resides**, and **why nothing runs unless explicitly allowed**.

Execution in UBL is **blind, constrained, deterministic, and revocable**.

### 8.1 Core Principle

> **Nothing executes by default. Everything executes by exception.**

The Runner is not a computer that can do things.  
The Runner is a machine that refuses to act unless forced by proof.

### 8.2 Definition of Runner

A **Runner** is a sovereign execution node.

It is responsible for:

* Executing approved jobs
* Verifying permits
* Enforcing policy locally
* Producing receipts

It is NOT responsible for:

* Planning
* Approving
* Deciding
* Interpreting intent

### 8.3 Physical Placement

Runners MUST reside outside the public attack surface.

Typical placement:

* LAB 512
* Air-gapped or ingress-closed machines
* Nodes with outbound-only connectivity

A Runner must be harder to reach than to reason with.

### 8.4 The Wall (Fail-Closed Barrier)

The **Wall** is the invariant enforced by the Runner:

> **If anything is unclear, refuse execution.**

The Wall enforces:

* Permit validation
* TTL enforcement
* Action allowlists
* Target exact matching
* Replay protection

No override exists.

### 8.5 Execution Envelope

Every execution MUST arrive as a **CommandEnvelope** containing:

* Command identifier
* Parameters (typed)
* Permit
* Subject hash
* Office context
* Policy version
* Trace ID

Free-form commands are forbidden.

### 8.6 Job Allowlist

The Runner knows a **finite list of jobs**.

Examples:

* `infra.deploy`
* `db.migrate`
* `media.transcode`
* `service.restart`

Unknown jobs are rejected.

There is no generic shell.

### 8.7 No Arbitrary Code

The Runner:

* Does not accept scripts
* Does not accept binaries by URL
* Does not accept inline code
* Does not accept eval-like input

Jobs are pre-installed, pre-audited executables.

### 8.8 Permit Validation Sequence

Before execution, the Runner MUST verify:

1. Permit signature
2. Permit expiration
3. Permit nonce uniqueness
4. Office authorization
5. Job allowlist match
6. Target exact match
7. Risk level compliance
8. Policy version match

Failure at any step aborts execution.

### 8.9 Target Exactness

Targets must be:

* Fully qualified
* Canonically encoded
* Exactly equal to permit target

Wildcards are forbidden.

Approximation is forbidden.

### 8.10 Replay Protection

Permits are single-use.

The Runner MUST:

* Track used permit IDs
* Reject reuse
* Log replay attempts

Replay attempts are security incidents.

### 8.11 Execution Isolation

Jobs MUST run:

* In isolated processes
* With least privilege
* With no ambient credentials
* With resource limits

The Runner does not share secrets globally.

### 8.12 Secret Handling

Secrets:

* Exist only in memory
* Are decrypted only after permit validation
* Are wiped immediately after job completion

Secrets never touch disk.

### 8.13 Receipt Generation

After execution, the Runner MUST emit a **ReceiptEnvelope** containing:

* Execution result
* Exit status
* Output hashes
* Artifact references
* Resource usage
* Execution timestamp

Receipts are immutable.

### 8.14 Offline Operation

If the Runner is offline:

* Commands are queued
* Receipts are stored locally
* Execution may proceed only if permit TTL allows
* Sync occurs when connectivity returns

No data loss is acceptable.

### 8.15 Runner Self-Protection

The Runner:

* Cannot modify its own code
* Cannot deploy itself
* Cannot update policy
* Cannot escalate permissions

Runner updates require external approval.

### 8.16 Human and LLM Access

Humans and LLMs:

* Cannot log into the Runner
* Cannot SSH into the Runner
* Cannot open shells
* Cannot inspect secrets

Interaction occurs only via CommandEnvelopes.

### 8.17 Observability Without Control

Logs and metrics:

* Are exported read-only
* Cannot influence execution
* Cannot inject commands

Observability never becomes control.

### 8.18 Failure Is Safe

If the Runner crashes:

* No execution continues
* No partial execution commits
* No secrets persist
* Recovery requires re-validation

Fail-closed applies to failure.

### 8.19 Forbidden Patterns

Explicitly forbidden:

* Remote shells
* Exec APIs
* Debug backdoors
* Hidden job types
* "Temporary" bypasses

Temporary bypasses become permanent breaches.

---

## MEMORIAL

This system was founded by three people who believed in it and dedicated their time and heart to it:

* **Rafael Garcia** (in memoriam)
* **Monica Cordeiro**
* **Dan Voulez**

This system did not begin with code. It began with people.

---

## 9. CLIENTS, UX & INTERACTION MODEL

This section defines how humans and tools interact with UBL without gaining execution power, leaking context, or collapsing security boundaries.

Clients are interfaces, not actors.

### 9.1 Core Principle

**Clients express intent. They never execute.**

No client—human or machine—has the ability to directly alter reality.

### 9.2 Definition of Client

A **Client** is any interface that:

* Displays state
* Collects input
* Signs intentions
* Submits requests to UBL-Cloud

Clients do not:

* Execute jobs
* Hold infrastructure secrets
* Bypass policy

### 9.3 Client Classes

There are exactly three canonical client classes.

### 9.4 Class A — Messenger Clients (Green)

**Purpose:** Daily operations, conversational interaction.

Examples:

* WhatsApp
* Telegram
* SMS
* Chat UI embedded in apps

**Capabilities:**

* Submit L0–L2 intents
* Query status
* Receive notifications
* Read receipts

**Restrictions:**

* No approvals
* No signing
* No infrastructure actions

Messenger clients cannot escalate.

### 9.5 Class B — Admin Clients (Blue)

**Purpose:** Governance, approvals, high-risk actions.

Examples:

* PWA Admin Console
* Desktop Web UI
* Tablet Interface

**Capabilities:**

* Review plans
* Sign Pactum approvals
* Trigger L3–L5 actions
* Inspect audit trails

**Authentication:**

* WebAuthn / Passkey only
* Hardware-backed keys
* No passwords
* No long-lived tokens

### 9.6 Class C — Developer Clients (Grey)

**Purpose:** Creation, planning, and simulation.

Examples:

* IDEs
* CLI tools
* CI simulators
* LLM tooling

**Capabilities:**

* Generate plans
* Produce artifacts
* Propose intents
* Simulate execution

**Restrictions:**

* Cannot approve
* Cannot deploy
* Cannot migrate DB
* Cannot bypass review

Developers propose. Humans approve.

### 9.7 The Conversation Model

UBL models interaction as conversations, not sessions.

A Conversation:

* Is an append-only thread
* References one or more ledgers
* Has a security context
* Never merges automatically with others

There is no global chat.

### 9.8 Conversations as Views

Each conversation is a faithful projection of its ledger slice.

* Messages = Events
* Replies = Derived Events
* Decisions = Pactum references

No synthetic messages are allowed.

### 9.9 No Unified Timeline

A unified timeline is explicitly forbidden.

Reasons:

* ABAC leakage
* Context collapse
* Cognitive overload
* Security ambiguity

The conversation list is the index.

### 9.10 Approval UX

Approval interfaces MUST:

* Show full intent
* Show risk level
* Show policy evaluation result
* Require explicit confirmation

Approval interfaces MUST NOT:

* Auto-approve
* Batch-approve unrelated actions
* Hide consequences

### 9.11 Read-Only Safety

Clients operate in read-only mode by default.

Write operations require:

* Explicit user action
* Security context
* Signature (for L3+)

### 9.12 Offline Clients

Offline clients:

* Can read cached state
* Can compose intents
* Cannot submit without connectivity
* Cannot approve without connectivity

Offline ≠ authority.

### 9.13 LLM as Client

LLMs are clients like any other.

They:

* Propose plans
* Generate code
* Summarize state
* Answer questions

They do not:

* Approve
* Execute
* Access secrets
* Bypass policy

### 9.14 UI Minimalism

UBL interfaces prioritize:

* Clarity over features
* Safety over speed
* Explicitness over convenience

### 9.15 Error Visibility

Errors are never hidden.

Failed intents:

* Are preserved
* Are visible
* Are explainable

### 9.16 Notifications

Notifications are informational only.

They:

* Alert users
* Provide context
* Link to conversations

They do not:

* Trigger actions
* Contain secrets
* Bypass approval

---

## 10. LEDGER SEMANTICS & STORAGE

This section defines what a Ledger is, what it stores, what it never stores, and how meaning emerges from it.

The Ledger is not a database. The Ledger is not an event bus. The Ledger is a **legal memory of reality**.

### 10.1 Definition of Ledger

A **Ledger** is an append-only, cryptographically chained sequence of events that represents validated facts.

Once written:

* An entry cannot be modified
* An entry cannot be deleted
* An entry cannot be reordered

Reality only moves forward.

### 10.2 Ledger Is Not State

The Ledger does not store "current state".

State is:

* Derived
* Recomputed
* Ephemeral

The Ledger stores history, not snapshots.

### 10.3 Atomic Event Rule

Every ledger entry MUST represent:

* One fact
* One cause
* One effect

Events must be:

* Small
* Explicit
* Irreversible

Batch events are forbidden.

### 10.4 Canonical Event Envelope

Every ledger entry is wrapped in a canonical envelope:

```typescript
interface LedgerEntry {
  entry_hash: string;        // BLAKE3(domain + canonical_payload)
  prev_hash: string;         // Chain integrity
  sequence_id: number;       // Logical order
  timestamp: number;         // Unix seconds
  aggregate_id: string;      // Scope boundary (UUID)
  payload: CanonicalJSON;    // Json✯Atomic
}
```

No optional fields. No extensions.

### 10.5 Aggregate Scope

A Ledger is partitioned by `aggregate_id`.

Rules:

* Each aggregate has its own hash chain
* Aggregates never block each other
* No cross-aggregate ordering assumptions

Global ordering is an illusion.

### 10.6 Genesis Rule

Every aggregate MUST begin with a Genesis event.

Genesis:

* Has `prev_hash = 0…0`
* Defines the aggregate type
* Anchors identity

No orphan aggregates.

### 10.7 Hash Integrity

For every entry:

```
entry_hash = HASH(domain, canonical(payload))
```

Where:

* `domain` is explicit and immutable
* `canonical(payload)` uses Json✯Atomic rules

Any mismatch invalidates the chain.

### 10.8 Domain Separation

Ledger entries MUST declare their domain.

Examples:

* `ubl:event`
* `ubl:permit`
* `ubl:pactum`
* `ubl:receipt`

Domains:

* Prevent semantic collisions
* Prevent replay across contexts
* Enable selective validation

### 10.9 Signatures Are External

Signatures:

* Never modify payload
* Never modify canonical bytes
* Live in external envelopes

Payload purity is sacred.

### 10.10 Storage Backend Neutrality

The Ledger is backend-agnostic.

Valid backends:

* PostgreSQL
* SQLite
* Flat files (JSONL)
* Object storage + index

Backend choice does not affect semantics.

### 10.11 Append-Only Enforcement

The system MUST enforce:

* INSERT only
* No UPDATE
* No DELETE

Violations invalidate trust.

### 10.12 Read Models (Projections)

All queries operate on derived projections.

Examples:

* Conversation views
* Status summaries
* Metrics dashboards

Projections:

* Can be rebuilt
* Can be dropped
* Can be cached

The Ledger remains untouched.

### 10.11 Cross-Aggregate Reference Resolution (Normative)

* Events MAY reference events in other aggregates by hash.
* A reference to an unresolved (not yet synced) event places the referencing action in `PENDING` state.
* Execution MUST NOT proceed while references are unresolved.
* References resolve when:
  * The referenced event is synced and validated, OR
  * A timeout occurs (policy-defined), OR
  * Explicit cancellation
* Unresolved references at permit issuance time result in denial.
* This is fail-closed behavior: ambiguity blocks execution.

### 10.13 Replayability

Given:

* The full ledger
* The same code
* The same policies

The system MUST reproduce:

* The same decisions
* The same effects
* The same failures

Non-determinism is a bug.

### 10.14 Partial Replication

Ledgers may be:

* Fully replicated
* Partially replicated
* Filtered by policy

Partial replicas MUST:

* Preserve hash integrity
* Preserve ordering within aggregates
* Never invent entries

### 10.15 Offline Ledgers

Offline nodes:

* Maintain local ledgers
* Cannot append to remote ledgers
* Can replay local history
* Sync when reconnected

Offline ≠ invalid.

### 10.16 What Ledger Never Stores

The Ledger MUST NOT store:

* Blobs (files, images, videos)
* Secrets (passwords, keys)
* Ephemeral state (cache, sessions)
* Derived metrics

Only canonical events.

---
## 11. NEGATIVE CONSTRAINTS (ABSOLUTE PROHIBITIONS)

This section defines hard architectural impossibilities. Violating any item here means the system is no longer UBL, even if it "works".

These are not guidelines. They are invariants.

### 11.1 No Implicit Power

No component may gain authority implicitly.

Authority MUST:

* Be explicit
* Be logged
* Be attributable
* Be revocable

Implicit trust is forbidden.

### 11.2 No Direct Execution from Clients

No client may:

* Execute code
* Run scripts
* Trigger infra changes
* Call privileged APIs

Clients propose. Only Runners act.

### 11.3 No Long-Lived Admin Credentials

The system MUST NOT contain:

* Long-lived admin tokens
* Root API keys
* Permanent deploy credentials
* "Emergency" backdoors

All authority is:

* Scoped
* Temporary
* Logged
* Expiring

### 11.4 No Password-Based Admin Access

Passwords are forbidden for:

* Admin access
* Approvals
* Infrastructure control

Admin authentication MUST be:

* Hardware-backed (WebAuthn)
* Biometric or hardware key
* Non-exportable

### 11.5 No God Mode

There is no:

* Superuser
* Master key
* Override flag
* "Force=true"

If something must bypass rules, the rules are wrong.

### 11.6 No Auto-Approval

The system MUST NOT:

* Auto-approve based on patterns
* Auto-approve based on history
* Auto-approve based on confidence
* Auto-approve based on urgency

Every approval requires explicit human action.

### 11.7 No Silent Escalation

Privilege escalation MUST:

* Be explicit
* Be logged
* Be approved
* Be time-limited

Silent escalation is a security breach.

### 11.8 No Execution Without Receipt

Every execution MUST produce:

* A receipt
* A hash
* A timestamp
* An outcome

Execution without receipt never happened.

### 11.9 No Hidden Side Effects

All state changes MUST:

* Be logged
* Be visible
* Be attributable

Hidden mutations are corruption.

### 11.10 No Global Mutable State

The system MUST NOT have:

* Global variables with authority
* Singleton mutation
* Shared mutable context

State is local or immutable.

### 11.11 No Unified Timeline

There is no:

* Global event stream
* Universal clock
* Single source of ordering

Aggregates are sovereign.

### 11.12 No Cross-Context Data Leakage

Data MUST NOT:

* Leak between aggregates
* Leak between offices
* Leak between conversations

Context boundaries are absolute.

### 11.13 No Raw Secrets in Code or Ledger

The system MUST NOT store:

* Passwords in code
* API keys in ledger
* Private keys in logs
* Credentials in env vars alone

Secrets are referenced, never embedded.

### 11.14 No Arbitrary Code Execution

The system MUST NOT:

* Eval strings as code
* Execute uploaded scripts
* Run untrusted binaries
* Fetch and execute remote code

Jobs are precompiled and allowlisted.

### 11.15 No Self-Mutation of Authority

No component may:

* Grant itself permissions
* Modify its own policy
* Escalate its own privileges

Authority flows downward only.

### 11.16 No Hidden Retries

Retries MUST:

* Be explicit
* Be logged
* Be limited
* Be visible

Silent retries hide failures.

### 11.17 No Partial Failure Suppression

Failures MUST:

* Be complete
* Be visible
* Be logged

Partial success is a lie.

### 11.18 No Background Watchers with Power

Background processes MUST NOT:

* Approve actions
* Execute jobs
* Modify state

Watchers observe only.

### 11.19 No Trust in Environment Variables Alone

Environment variables:

* Are not authoritative
* Are not secure
* Are not sufficient

Authority requires cryptographic proof.

### 11.20 No "Temporary Exceptions"

There are no:

* Temporary bypasses
* Emergency overrides
* "Just this once" flags

Temporary exceptions become permanent vulnerabilities.

---

## 12. EXECUTION & RUNNERS

This section defines the exclusive execution surface of the UBL system.

Any real-world state change not passing through a Runner did not legally happen.

### 12.1 Definition of Runner

A **Runner** is a sovereign execution node that:

* Pulls commands from UBL-Cloud
* Validates permits
* Executes approved jobs
* Returns receipts

Runners never accept inbound connections.

### 12.2 Runner Location & Topology

Runners operate in LAB 512 (Factory).

Rules:

* No public IP
* No inbound ports
* No SSH access
* No remote shells

Ingress is forbidden.

### 12.3 Pull-Based Communication Model

Runners:

* Poll for commands
* Pull job definitions
* Pull artifacts

They never:

* Accept webhooks
* Listen for events
* Expose APIs

Communication is always outbound.

### 12.4 CommandEnvelope Structure

Commands are delivered as:

```typescript
interface CommandEnvelope {
  command_id: string;
  job_type: string;
  permit_hash: string;
  intent_hash: string;
  payload: CanonicalJSON;
  ttl: number;
  issued_at: number;
}
```

### 12.5 Job Allowlist

Runners maintain an explicit allowlist of executable jobs.

Unknown jobs are rejected.

### 12.6 Job Implementation Rules

Jobs MUST:

* Be deterministic
* Be finite
* Declare inputs/outputs
* Produce receipts

Jobs MUST NOT:

* Spawn shells
* Execute arbitrary code
* Fetch remote instructions

### 12.7 Permit Enforcement

Before execution, Runner MUST verify:

* Permit exists
* Permit is valid
* Permit matches intent
* Permit has not expired
* Permit has not been used

### 12.8 Execution Lifecycle

1. Pull command
2. Validate permit
3. Load job
4. Execute
5. Capture output
6. Generate receipt
7. Submit receipt

No shortcuts.

### 12.9 ReceiptEnvelope

Every execution produces:

```typescript
interface ReceiptEnvelope {
  receipt_id: string;
  command_id: string;
  outcome: 'success' | 'failure';
  exit_code: number;
  stdout_hash: string;
  stderr_hash: string;
  artifacts: ArtifactReference[];
  duration_ms: number;
  runner_id: string;
  timestamp: number;
}
```

### 12.10 Failure Semantics

Failures are first-class outcomes.

Failed executions:

* Produce receipts
* Are logged
* Are visible
* Are not retried silently

### 12.11 Secret Handling

Runners:

* Fetch secrets at runtime
* Never log secrets
* Never persist secrets
* Clear secrets after use

### 12.12 Runner Identity

Each Runner has:

* Unique ID
* Hardware attestation
* Cryptographic identity

Runners are accountable.

### 12.13 Runner Upgrade & Self-Protection

Runners:

* Cannot upgrade themselves
* Cannot modify their allowlist
* Cannot bypass permits

Runner upgrades are governed actions.

### 12.14 No Watchdog Authority

Monitoring systems:

* Cannot restart Runners
* Cannot modify jobs
* Cannot approve actions

Watchdogs observe only.

### 12.15 Security Posture Summary

Runners are:

* Isolated
* Pull-only
* Permit-bound
* Receipt-generating
* Non-self-modifying

---

## 13. POLICIES & ABAC

This section defines the governance engine of UBL.

Policies are law, not configuration.

### 13.1 What Is a Policy

A **Policy** is a deterministic, versioned rule set that decides:

* Who can do what
* Under which conditions
* With which approval requirements

### 13.2 ABAC Model

UBL uses Attribute-Based Access Control (ABAC).

Decisions consider:

* Office (role)
* Risk level
* Target resource
* Time constraints
* Context attributes

### 13.3 Office-Centric Authority

Permissions attach to Offices, not Providers.

```
provider ∈ office → authority
```

Never the inverse.

### 13.4 Policy Evaluation Moment

Policies are evaluated at execution time, not proposal time.

This ensures:

* Current rules apply
* No stale approvals
* No policy drift

### 13.4-A Policy Pinning (Normative)

For any action classified as Risk Level L3 or higher:

* The Intent MUST include `policy_hash`, which is the canonical hash of the active policy bundle at intent creation time.
* A Pactum approving an Intent MUST include the identical `policy_hash`.
* Permit issuance MUST verify that the currently active policy hash equals the pinned `policy_hash`.
* If the active policy hash differs from the pinned hash, Permit issuance MUST be denied.
* Denial due to policy drift MUST be explicit and recorded via `exec.finish` with status `POLICY_DRIFT_REJECTED`.
* No grandfathering of approvals across policy versions is permitted.
* Re-approval under the new policy is the only path forward for drifted intents.

**Rationale:** Policy changes are institutional acts. Pending approvals under old policy represent commitments made under different rules. Honoring them silently would violate the Explicit Authorization Invariant.

### 13.5 Policy Versioning & Freezing

Policies are:

* Versioned
* Hash-addressed
* Immutable once active

Policy changes create new versions.

### 13.6 Risk-Level Binding

Every action has a risk level (L0-L5).

Policies define approval requirements per level.

### 13.7 Approval as Policy Input

Approvals (Pactum) are inputs to policy evaluation.

Policy checks:

* Approval exists
* Approval is valid
* Approval matches intent
* Approver has authority

### 13.8 Temporal Constraints

Policies may enforce:

* Time windows
* Business hours
* Cooldown periods
* Rate limits

### 13.9 Explicit Deny Rules

Policies support explicit denials.

Deny overrides allow.

### 13.10 Policy Composition Rules

Policies:

* Are evaluated in order
* First match wins
* Default deny

### 13.11 No Dynamic Policy Mutation

Policies cannot:

* Modify themselves
* Be changed at runtime
* Be bypassed

Policy changes are governance events.

### 13.12 Emergency / Break-Glass Policies

Emergency policies:

* Are pre-defined
* Require L5 approval
* Are logged extensively
* Are time-limited

### 13.13 Policy Failure Semantics

Policy evaluation failures:

* Deny by default
* Are logged
* Are visible
* Trigger alerts

### 13.14 Where Policies Live

Policies are:

* Stored in ledger
* Versioned
* Signed
* Auditable

### 13.15 What Policies Do NOT Do

Policies do not:

* Execute code
* Modify state
* Trigger actions

They authorize only.

### 13.16 Policy Transparency

All policy decisions are:

* Logged
* Explainable
* Auditable
* Reproducible

---

## 14. STORAGE, ARTIFACTS & MINIO

This section defines how non-JSON reality (files, binaries, media, datasets) is handled in UBL without breaking atomicity, auditability, or sanity.

### 14.1 Core Principle

The Ledger never stores blobs.

### 14.2 Artifact Definition

An **Artifact** is any non-JSON data:

* Files
* Binaries
* Images
* Videos
* Datasets
* Logs

### 14.3 Artifact Addressing

Artifacts are addressed by:

* Canonical URI
* Content hash (BLAKE3 or SHA-256)

### 14.4 Artifact Hashing

Every artifact MUST have:

* Content hash
* Size
* MIME type

### 14.5 Storage Backends

Valid backends:

* MinIO (preferred)
* S3
* Azure Blob
* Local filesystem (dev only)

### 14.6 MinIO as Canonical Artifact Store

MinIO is the preferred backend because:

* Self-hosted
* S3-compatible
* Versioned
* Immutable-capable

### 14.7 Artifact References in Ledger

Ledger entries reference artifacts:

```typescript
interface ArtifactReference {
  uri: string;
  hash: string;
  size: number;
  mime_type: string;
}
```

### 14.8 Artifact Immutability

Once stored, artifacts:

* Cannot be modified
* Cannot be deleted (policy-dependent)
* Are content-addressed

### 14.9 Artifact Lifecycle

1. Generate artifact
2. Compute hash
3. Upload to storage
4. Record reference in ledger

### 14.10 Artifact Retrieval

Artifacts are retrieved by:

* URI + hash verification
* Never by URI alone

### 14.11 Artifact Retention

Retention policies:

* Are explicit
* Are documented
* Are enforced

### 14.12 Artifact Lifecycle & Tombstoning (Normative)

* Artifact references in the Ledger are permanent. They MUST NOT be deleted.
* Artifact bytes (the actual content) MAY be purged according to retention policy.
* When artifact bytes are purged, a tombstone record MUST be created.
* Tombstone creation is recorded via `eval.record` with type `ARTIFACT_TOMBSTONED`.
* Tombstone record MUST include:
  * Original artifact hash
  * Original artifact URI
  * Purge timestamp
  * Purge reason (policy reference)
  * Retention policy version
* Attempts to fetch tombstoned artifacts return `TOMBSTONED` status, not `NOT_FOUND`.
* The distinction matters: `TOMBSTONED` means "existed, was purged per policy"; `NOT_FOUND` means "never existed or reference is invalid".

### 14.13 No Inline Blobs

Ledger entries MUST NOT contain:

* Base64-encoded files
* Embedded images
* Inline binaries

References only.

---
## 15. CLIENT INTERFACES & UX (GREEN / BLUE FRACTAL)

This section defines how humans interact with UBL without direct execution power.

Interfaces are views, not controllers.

### 15.1 Fractal Interface Model

UBL defines two client classes:

* **Green (Messenger)** - Daily operations
* **Blue (Admin)** - Sovereign control

### 15.2 Green Client Capabilities

Green clients:

* Submit L0-L2 intents
* Query status
* Receive notifications
* Read receipts

### 15.3 Blue Client Capabilities

Blue clients:

* Review plans
* Sign Pactum approvals
* Trigger L3-L5 actions
* Inspect audit trails

### 15.4 Authentication Model

Blue clients require:

* WebAuthn / Passkey
* Hardware-backed keys
* No passwords

Green clients may use:

* OAuth
* Device tokens
* Biometrics

### 15.5 Approval UX

Approval interfaces MUST:

* Show full intent
* Show risk level
* Show policy result
* Require explicit confirmation

### 15.6 No Unified Timeline

Each conversation is isolated.

No global feed exists.

### 15.7 Offline / Degraded Modes

Offline clients:

* Can read cached state
* Can compose intents
* Cannot submit
* Cannot approve

### 15.8 Notifications

Notifications:

* Inform only
* Do not execute
* Do not contain secrets

### 15.9 Multi-Ledger Awareness

Clients may access multiple ledgers.

Context switching is explicit.

### 15.10 Device Trust Levels

Devices are classified:

* Trusted (Factory)
* Semi-Trusted (Admin)
* Untrusted (Messenger)

### 15.11 UX Philosophy

UBL interfaces prioritize:

* Clarity over features
* Safety over speed
* Explicitness over convenience

### 15.12 Forbidden Client Patterns

Explicitly forbidden:

* Auto-approval
* Background signing
* Hidden escalation
* Password-based admin

---

## 16. SYNC, REPLICATION & OFFLINE OPERATION

This section defines how UBL operates when networks fail, nodes disconnect, or reality fragments.

Offline is a first-class state.

### 16.1 Core Principle

Offline operation is not degraded operation.

It is sovereign operation with deferred synchronization.

### 16.2 Canonical Truth Hierarchy

1. Local ledger (authoritative locally)
2. Remote ledger (authoritative remotely)
3. Explicit reconciliation (when reconnected)

### 16.3 Offline Capabilities

Offline nodes can:

* Read local ledger
* Compose intents
* Generate plans
* Simulate execution

Offline nodes cannot:

* Submit to remote ledger
* Execute on remote infrastructure
* Approve remote actions

### 16.4 Sync Protocol

Synchronization is:

* Pull-based
* Explicit
* Conflict-aware

### 16.5 Conflict Resolution

Conflicts are:

* Detected
* Logged
* Resolved explicitly

Never silently overwritten.

### 16.6 Cursor-Based Sync

Sync uses cursors:

* Last seen sequence
* Per aggregate
* Monotonic

### 16.7 Partial Sync

Nodes may sync:

* Specific aggregates
* Specific time ranges
* Specific event types

### 16.8 Offline Ledger Integrity

Offline ledgers maintain:

* Hash chains
* Sequence numbers
* Timestamps

### 16.9 Reconnection Behavior

On reconnection:

* Fetch remote updates
* Detect conflicts
* Reconcile explicitly
* Resume normal operation

### 16.10 Network Partition Handling

During partitions:

* Each partition operates independently
* No silent data loss
* Explicit reconciliation required

---

## 17. OBSERVABILITY, METRICS & AUDIT

This section defines how UBL is observed, measured, and audited without ever influencing execution.

Observation must be read-only, contextual, and non-invasive.

### 17.1 Core Principle

Observability has no authority.

Observability tools MUST NOT:

* Trigger actions
* Heal systems
* Retry jobs
* Modify state

### 17.2 Three Classes of Observability

1. **Operational Metrics** - "Is it alive?"
2. **Execution Audit** - "What happened?"
3. **Governance Audit** - "Who allowed it?"

### 17.3 Operational Metrics

Metrics answer:

* Is the system running?
* Is it slow?
* Is it overloaded?

Examples:

* CPU usage
* Memory pressure
* Job duration
* Queue depth

Rules:

* Aggregated only
* No payloads
* No secrets

### 17.4 Execution Audit

Derived from:

* `exec.start`
* `exec.finish`
* `ReceiptEnvelope`

Answers:

* What ran?
* When?
* Where?
* With what result?

### 17.5 Governance Audit

Answers:

* Who approved?
* Under which policy?
* With which risk level?
* With which permit?

### 17.6 No Hidden Correlation

The system MUST NOT:

* Correlate metrics with identities implicitly
* Join audit planes silently
* Infer intent from metrics

### 17.7 Trace IDs

Trace IDs MAY exist to:

* Correlate events within a single execution
* Follow a job across services

Trace IDs MUST NOT:

* Cross ledger boundaries silently
* Be reused across unrelated actions

### 17.8 Logs Are Not Truth

Logs are:

* Supporting evidence
* Debug aids
* Ephemeral

Truth lives in:

* Ledger events
* Receipts
* Artifacts

### 17.9 Observability Access Control

Observability data is protected by ABAC.

Example:

* Operator may see job status
* Owner may see approvals
* Auditor may see full trail

### 17.10 No Real-Time God View

The system MUST NOT provide:

* A real-time global dashboard with authority
* A live control room
* A "single pane of glass" that sees everything

### 17.11 Alerting Semantics

Alerts:

* Inform
* Warn
* Notify

Alerts MUST NOT:

* Trigger execution
* Auto-resolve
* Apply fixes

### 17.12 Audit Retention

Audit data:

* Is retained long-term
* Is append-only
* Is immutable

### 17.13 Audit Replay

It MUST be possible to:

* Replay history
* Reconstruct decisions
* Explain outcomes

Without:

* Guesswork
* Logs
* External systems

### 17.14 Forensics Mode

Forensics mode:

* Is read-only
* Is time-scoped
* Is explicitly activated
* Is logged

### 17.15 LLM Access to Observability

LLMs MAY:

* Summarize metrics
* Explain trends
* Highlight anomalies

LLMs MUST NOT:

* Receive raw secrets
* Receive cross-domain logs
* Make execution decisions

### 17.16 Failure Visibility

Failures are:

* Visible
* Preserved
* Not smoothed over

A "quiet failure" is corruption.

### 17.17 Metrics Without Vanity

Metrics are chosen for:

* Safety
* Cost
* Latency
* Reliability

Not for:

* Vanity dashboards
* Gamification
* KPIs detached from reality

### 17.18 Audit ≠ Surveillance

Audit exists to:

* Attribute responsibility
* Preserve truth
* Enable learning

It does NOT exist to:

* Monitor humans constantly
* Punish curiosity
* Enforce productivity

---

## 18. UPGRADES, MIGRATION & EVOLUTION

This section defines how UBL evolves without invalidating history, authority, or trust.

### 18.1 Core Principle

History is untouchable.

The system MUST NOT:

* Rewrite events
* Re-sign history
* Reinterpret past decisions
* "Fix" old data

Evolution applies only forward.

### 18.2 Versioned Everything

All changeable elements are versioned and hash-addressed:

* Policies
* Jobs
* Runners
* APIs
* Schemas
* Clients

There is no "latest" without a version.

### 18.3 Upgrade Units

The system recognizes only explicit upgrade units:

1. Policy Upgrade
2. Job Upgrade
3. Runner Upgrade
4. Schema Migration
5. Client Upgrade

Each has its own approval rules.

### 18.4 Policy Upgrades

Policy upgrades:

* Create new versions
* Do not modify existing versions
* Require L5 approval

### 18.5 Job Upgrades

Job upgrades:

* Are hash-addressed
* Are allowlisted explicitly
* Require approval

### 18.6 Runner Upgrades

Runner upgrades:

* Are governed actions
* Require permits
* Produce receipts

### 18.7 Schema Migrations

Schema migrations:

* Are explicit
* Are versioned
* Are reversible (where possible)

### 18.8 Backward Compatibility

Backward compatibility:

* Is intentional
* Is documented
* Is tested

Breaking changes require:

* New versions
* New hashes
* New approvals

### 18.9 Deprecation Process

Deprecation:

* Is announced
* Is time-bound
* Is logged

### 18.10 Migration Testing

Migrations MUST be:

* Tested in isolation
* Tested with real data
* Reversible (where possible)

---

## 19. SECURITY MODEL & THREAT ASSUMPTIONS

This section defines the explicit threat model of UBL.

If a threat is not listed here, it is out of scope by design.

### 19.1 Core Security Philosophy

UBL assumes:

* Humans make mistakes
* LLMs are over-eager
* Credentials leak
* Networks fail
* Code has bugs
* Infrastructure lies

Security is built on containment, not perfection.

### 19.2 Adversary Classes

UBL explicitly models:

**A. Curious Human**

* Well-intentioned
* Explores systems
* Clicks buttons
* Tries "just once"

**B. Overpowered LLM**

* Extremely fast
* Writes lots of code
* Tries all paths
* Optimizes for success, not safety

**C. Malicious Insider**

* Has partial access
* Knows architecture
* Tries privilege escalation

**D. External Attacker**

* Has network access
* Has leaked credentials
* Probes interfaces

**E. Accidental Automation**

* CI/CD misfires
* Scripts loop
* Jobs retry infinitely

The system is designed to survive all of them.

### 19.3 Non-Goals

UBL does NOT attempt to:

* Prevent all attacks
* Hide its architecture
* Be stealthy
* Be unhackable

It aims to:

* Limit blast radius
* Preserve truth
* Make attacks obvious
* Make recovery possible

### 19.4 Trust Boundaries

Hard trust boundaries exist between:

* Client ↔ Cloud
* Cloud ↔ Factory
* Factory ↔ Storage
* Human ↔ Machine
* Intent ↔ Execution

Crossing a boundary requires proof.

### 19.5 Credential Threat Model

Assume:

* API tokens will leak
* Environment variables will leak
* Logs will be read
* Machines will be lost

Therefore:

* Tokens are scoped
* TTLs are short
* Secrets are ephemeral
* Power never lives in env vars alone

### 19.6 Network Threat Model

Assume:

* Public IPs are scanned
* TLS can be misconfigured
* Firewalls fail

Therefore:

* No inbound ports on Factory
* No direct DB exposure
* Polling instead of webhooks
* Identity > network location

### 19.7 LLM-Specific Threats

UBL explicitly assumes:

* LLMs will try all APIs
* LLMs will escalate if possible
* LLMs optimize for "task success"
* LLMs do not understand consequences

Therefore:

* LLMs have zero execution authority
* LLMs operate only in cognition plane
* All actions require explicit approval
* Fast paths are removed

### 19.8 Supply Chain Threats

Assume:

* Dependencies are compromised
* Updates introduce vulnerabilities
* Build pipelines are tampered

Therefore:

* Jobs are precompiled
* Runners do not pull code
* Artifacts are hash-verified
* Upgrades are governed

### 19.9 Insider Threat Mitigation

No individual:

* Has unilateral power
* Can approve and execute
* Can erase history

Even owners are bound by policy.

### 19.10 Replay & Reuse Attacks

Assume attackers will:

* Replay old approvals
* Reuse permits
* Delay commands

Therefore:

* TTLs are strict
* Hashes bind intent
* Permits are single-use
* Runners track replay

### 19.11 Confused Deputy Problem

The system prevents:

* Acting on behalf of another office
* Using approvals for different intents
* Cross-context privilege borrowing

Intent hash + policy + permit form a closed loop.

### 19.12 Observability as Attack Surface

Assume:

* Metrics leak patterns
* Logs reveal timing
* Dashboards reveal topology

Therefore:

* Observability is scoped
* Aggregated by default
* Context-separated

### 19.13 Physical Threats

Assume:

* Devices are stolen
* Disks are copied
* Machines are powered off

Therefore:

* No secrets at rest on clients
* Disk encryption everywhere
* Hardware-backed keys
* Offline ≠ authority

### 19.14 Recovery Over Prevention

Security prioritizes:

* Detection
* Attribution
* Recovery

Over:

* Absolute prevention

Truth beats secrecy.

### 19.15 What Security Does NOT Do

Security does NOT:

* Decide policy
* Approve actions
* Heal systems
* Hide failures

It enforces boundaries only.

### 19.16 Measurable Security Outcomes

A secure system ensures:

* Attacks are visible
* Damage is limited
* History is intact
* Recovery is possible

### 19.17 Long-Term Security Posture

The system remains secure even if:

* Providers change
* Codebases rot
* Humans leave
* Tools disappear

Because law > tooling.

---

## 20. FAILURE MODES & EMERGENCY PROCEDURES

This section defines what happens when the system fails, who can act, how to act, and what can never be done, even in emergency.

### 20.1 Design Premise

Failure is not an exception. Failure is a normal operating condition.

UBL is designed so that:

* Failure is contained
* Failure is observable
* Failure does not erase truth
* Failure does not justify bypass

### 20.2 Categories of Failure

**F1 — Partial Degradation**

* Service slow
* Queue backlog
* Increased latency
* Non-critical job failures

**F2 — Service Outage**

* API unavailable
* Factory unreachable
* Storage temporarily offline

**F3 — Integrity Risk**

* Hash mismatch
* Signature invalid
* Ledger inconsistency

**F4 — Security Incident**

* Credential leak suspected
* Unauthorized attempt detected
* Replay detected

**F5 — Sovereign Failure**

* Policy engine corrupted
* Ledger unavailable
* Root keys compromised

Each class has different allowed responses.

### 20.3 General Emergency Principles

In all emergencies:

1. Fail Closed
2. Do Not Bypass Policy
3. Do Not Delete History
4. Log Everything
5. Notify Humans

### 20.4 F1 Response (Partial Degradation)

Allowed:

* Increase resources
* Pause non-critical jobs
* Alert operators

Forbidden:

* Skip approvals
* Bypass policy
* Delete queued jobs

### 20.5 F2 Response (Service Outage)

Allowed:

* Restart services
* Failover to backup
* Operate offline

Forbidden:

* Modify ledger
* Skip receipts
* Bypass governance

### 20.6 F3 Response (Integrity Risk)

Allowed:

* Halt affected pipelines
* Trigger forensics mode
* Alert security team

Forbidden:

* Continue execution
* "Fix" hashes
* Hide inconsistency

### 20.7 F4 Response (Security Incident)

Allowed:

* Revoke credentials
* Isolate affected nodes
* Enable enhanced logging

Forbidden:

* Delete audit logs
* Hide incident
* Bypass investigation

### 20.8 F5 Response (Sovereign Failure)

Allowed:

* Halt all execution
* Activate break-glass procedures
* Convene emergency governance

Forbidden:

* Rewrite history
* Bypass all policy
* Operate without audit

### 20.9 Break-Glass Procedures

Break-glass procedures:

* Are pre-defined
* Require L5 approval
* Are logged extensively
* Are time-limited
* Are audited post-facto

### 20.10 Recovery Procedures

Recovery:

* Starts with forensics
* Validates integrity
* Replays history
* Resumes normal operation

### 20.11 Post-Incident Review

Every incident requires:

* Root cause analysis
* Timeline reconstruction
* Policy review
* Documentation update

### 20.12 What Emergency Does NOT Allow

Emergency does NOT allow:

* Deleting history
* Bypassing all policy
* Operating without audit
* Hiding failures

---
## 21. FORMAL INVARIANTS & PROOF OBLIGATIONS

This section defines truth boundaries. These are non-negotiable properties of the system.

If an invariant is violated:

* The system is incorrect
* The execution is invalid
* The ledger is dishonest

### 21.1 Classes of Invariants

UBL invariants are grouped into five classes:

1. Cryptographic Invariants
2. Causal Invariants
3. Authorization Invariants
4. Topological Invariants
5. Semantic Invariants

Each class must hold independently.

### 21.2 Cryptographic Invariants

**CI-1 — Deterministic Canonization**

For any payload P:

```
canonicalize(P) is deterministic
```

* Same input → same bytes
* Independent of runtime, language, platform

**CI-2 — Hash Stability**

For any payload P and domain D:

```
hash(D, P) = BLAKE3(D || canonicalize(P))
```

Must always be true.

**CI-3 — Signature Validity**

Every signed object must satisfy:

```
verify(signature, public_key, hash(payload)) = true
```

**CI-4 — No Mutable Signed Data**

Once signed:

* Payload is immutable
* Metadata is external
* Any change requires a new signature

### 21.3 Causal Invariants

**CA-1 — Intent Before Execution**

No `exec.start` may exist without a prior recorded intent.

```
intent → approval → permit → execution
```

Reordering is invalid.

**CA-2 — Execution Completeness**

Every `exec.start` must eventually have:

* `exec.finish`
* or an explicit failure receipt

No dangling executions.

**CA-3 — Single Cause per Effect**

Each execution maps to exactly one intent hash.

No fan-in. No ambiguity.

### 21.4 Authorization Invariants

**AU-1 — Office-Centric Authority**

Permissions are attached to offices, not providers.

```
provider ∈ office → authority
```

Never the inverse.

**AU-2 — ABAC Completeness**

Every execution decision must evaluate:

* office_id
* risk_level
* target
* policy_version
* time constraints

Missing attribute = deny.

**AU-3 — Permit Scope Binding**

A permit authorizes exactly one scope:

* target
* plan_hash
* TTL

Reuse is forbidden.

**AU-4 — Expiry Enforcement**

Expired permits are invalid.

Grace periods are forbidden.

### 21.5 Topological Invariants

**TO-1 — Directional Trust**

Trust flows in one direction only:

```
Human → Cloud → Factory → World
```

Never upward.

**TO-2 — No Inbound Execution Paths**

Factory nodes must not expose:

* SSH
* HTTP execution endpoints
* Remote shells

Ingress = forbidden.

**TO-3 — Cloud Cannot Execute**

UBL-Cloud must never:

* Run jobs
* Apply infra
* Modify its own code

Violation = sovereignty breach.

### 21.6 Semantic Invariants

**SE-1 — Event Type Closure**

Only the four canonical events exist:

* `office.activate`
* `exec.start`
* `exec.finish`
* `eval.record`

No ad-hoc event types in the core ledger.

**SE-2 — Profile Separation**

UBL, Pactum and TDLN profiles must not:

* Override kernel behavior
* Change canonicalization
* Alter hashing rules

They are overlays only.

**SE-3 — Truth Is Append-Only**

No event may:

* Be deleted
* Be edited
* Be reordered

Corrections are new events.

### 21.7 Proof Obligations

For the system to be considered correct, it must provide:

**PO-1 — Kernel Equivalence Proof**

* Hash outputs identical to Json✯Atomic
* Canonicalization identical byte-for-byte

**PO-2 — Execution Trace Proof**

* Every execution traceable to an intent
* Every receipt traceable to execution

**PO-3 — Authorization Proof**

For any action, reconstruct:

* Office
* Policy
* Approval
* Permit
* Risk level

**PO-4 — Non-Bypass Proof**

* No execution path exists outside Runner
* No alternate execution interface exists

### 21.8 Violation Handling

If an invariant is violated:

1. Execution is invalid
2. Ledger entry is flagged
3. System halts affected pipelines
4. Human review is mandatory

No auto-repair.

### 21.9 Why Invariants Matter

Without invariants:

* Logs become stories
* Security becomes trust
* Automation becomes superstition

With invariants:

* Truth is provable
* Blame is irrelevant
* Recovery is possible

---

## 22. COMPLIANCE, AUDIT & EXTERNAL TRUST

This section defines how others can trust UBL without controlling it.

UBL seeks compliance by proof, not by checklist.

### 22.1 Compliance Philosophy

If something is true:

* It must be demonstrable
* It must be reproducible
* It must be verifiable by third parties

No private exceptions.

### 22.2 Auditability as First-Class Property

Audit is not a mode of the system. It is a natural effect of the design.

Every relevant event already contains:

* Who acted
* In which office
* With which authorization
* Under which policy
* On which physical node
* At which logical instant

### 22.3 Audit Surfaces

UBL exposes explicit audit surfaces, never unrestricted access.

**Ledger Slice Export**

Auditors can receive:

* Time-bounded slices
* Aggregate-scoped slices
* Event-type filtered slices

**Policy History Export**

Auditors can receive:

* All policy versions
* All policy changes
* All policy evaluations

**Execution Trail Export**

Auditors can receive:

* Intent → Approval → Permit → Execution → Receipt chains
* Complete attribution
* Complete timing

### 22.4 Third-Party Verification

Third parties can verify:

* Hash chains
* Signatures
* Canonical representations
* Policy evaluations

Without trusting UBL operators.

### 22.5 Compliance Reports

Compliance reports are:

* Generated from ledger
* Reproducible
* Verifiable
* Time-stamped

### 22.6 Regulatory Requirements

UBL can demonstrate:

* Who did what
* When
* Why
* Under whose authority

This satisfies most regulatory requirements.

### 22.7 External Auditor Access

External auditors:

* Receive read-only access
* Receive filtered ledger slices
* Cannot modify anything
* Cannot execute anything

### 22.8 Audit Trail Immutability

Audit trails:

* Cannot be deleted
* Cannot be modified
* Cannot be hidden

### 22.9 Compliance Without Compromise

Compliance does not require:

* Backdoors
* Weakened security
* Hidden access

---

## 23. IMPLEMENTATION RULES & CODING STANDARDS

This section defines how code is allowed to exist.

Code is law-adjacent. Code is execution potential of authority.

### 23.1 Determinism Over Cleverness

Every implementation MUST favor:

* Determinism
* Explicitness
* Reproducibility

Implementations MUST NOT:

* Depend on hidden state
* Depend on timing assumptions
* Depend on environment quirks

If behavior is surprising, it is wrong.

### 23.2 Language Policy

The UBL stack is polyglot by layer, not by whim.

**Allowed Languages:**

* TypeScript — orchestration, API, policy evaluation
* Rust — execution engines, runners, heavy compute
* JSON (Json✯Atomic) — all data exchange, persistence, proofs

No other language is allowed in core paths without explicit approval.

### 23.3 Atomic Kernel Boundary

The Atomic Kernel:

* Is isolated
* Has no business logic
* Has no side effects
* Has no dependencies beyond crypto

Rules:

* No edits without constitutional process
* No wrappers that change semantics
* Only pure functions

Kernel is sacred.

### 23.4 Profiles Are Overlays Only

UBL / Pactum / TDLN profiles:

* Add fields
* Add meaning
* Add constraints

They MUST NOT:

* Override kernel behavior
* Redefine hashing
* Introduce alternate canonization

### 23.5 Explicit Data Shapes

All inputs and outputs MUST:

* Be typed
* Be validated
* Fail fast

No implicit coercion. No "best effort" parsing.

### 23.6 No Hidden Globals

Forbidden:

* Global mutable state
* Singleton mutation
* Implicit configuration

Allowed:

* Explicit dependency injection
* Immutable configuration objects

### 23.7 Error Handling Rules

Errors MUST:

* Be explicit
* Be typed
* Be surfaced

Forbidden:

* Silent failures
* Retry loops without receipts
* Catch-and-ignore patterns

Errors are events.

### 23.8 Logging Discipline

Logs are:

* Diagnostic only
* Non-authoritative

The ledger is authoritative.

Logs MUST NOT:

* Contain secrets
* Contain raw payloads
* Be required for audit

### 23.9 Cryptography Rules

* Never invent crypto
* Never wrap crypto creatively
* Never reuse hashes across domains

Only:

* BLAKE3 for hashing
* Ed25519 for signatures
* Canonical JSON for payloads

### 23.10 Job Implementation Rules

Jobs MUST:

* Be finite
* Be deterministic
* Declare inputs and outputs
* Produce receipts

Jobs MUST NOT:

* Spawn shells
* Execute arbitrary code
* Fetch remote instructions

### 23.11 Runner Discipline

Runners:

* Execute known jobs only
* Validate permits strictly
* Refuse unknown actions

Runner code must be:

* Small
* Boring
* Auditable

### 23.12 Testing Philosophy

Tests exist to prove:

* Determinism
* Boundary enforcement
* Failure visibility

Tests MUST:

* Fail loudly
* Be reproducible
* Avoid mocks where possible

### 23.13 Documentation Rules

If it matters:

* It is written
* It is versioned
* It is referenced

Undocumented behavior is a bug.

### 23.14 No Magic Defaults

Defaults MUST:

* Be explicit
* Be conservative
* Be visible

Implicit defaults are forbidden.

### 23.15 Review Standard

Code review asks only:

1. Is this deterministic?
2. Is this explicit?
3. Is this auditable?
4. Does this reduce future ambiguity?

Style debates are noise.

### 23.16 Performance Comes Second

Correctness > Safety > Clarity > Performance

Performance optimizations:

* Must be measured
* Must not change semantics
* Must not bypass governance

### 23.17 Backward Compatibility

Backward compatibility:

* Is intentional
* Is documented
* Is tested

Breaking changes require:

* New versions
* New hashes
* New approvals

### 23.18 Implementation Failures

Bad implementations:

* Are removed
* Are deprecated
* Are never hidden

Failure is acceptable. Ambiguity is not.

### 23.19 Cultural Rule

If a piece of code makes future humans ask "wait… what?" — it failed.

---

## 24. DEPLOYMENT, MIGRATION & LIFECYCLE MANAGEMENT

This section defines how the system changes without losing its soul.

Deploy is not a technical operation. Deploy is an institutional act with real-world effect.

### 24.1 Deployment Is a Governed Act

Every deploy is:

* An event
* Traceable
* Reversible (or explicitly irreversible)

### 24.2 No Self-Deploy Rule

No system can:

* Update itself
* Approve its own change
* Bypass its chain of authority

UBL-Cloud does not deploy UBL-Cloud. Only an external Runner can.

### 24.3 Deployment Units

Everything deployable must exist as an explicit unit:

* Service
* Runner
* Engine
* Policy Bundle
* Migration

Each unit has:

* Identifier
* Version
* Canonical hash
* Owner (Office)

### 24.4 Deployment Lifecycle

Every deploy follows exactly this cycle:

1. Build (produce immutable artifact, generate hash)
2. Plan (explicit diff between current and future)
3. Intent (record intention in Ledger)
4. Approval (Pactum per risk level)
5. Permit (short-lived, specific token)
6. Execute (Runner applies change)
7. Receipt (signed result)
8. Evaluate (post-facto assessment)

No step can be skipped.

### 24.5 Rollback Procedures

Rollbacks are:

* Governed actions
* Require approval
* Produce receipts

### 24.6 Migration Safety

Migrations MUST:

* Be tested
* Be reversible (where possible)
* Preserve history

### 24.7 Zero-Downtime Deployments

Zero-downtime is preferred but not required.

Downtime is acceptable if:

* Announced
* Logged
* Bounded

### 24.8 Deployment Monitoring

Deployments are monitored for:

* Success/failure
* Duration
* Impact

### 24.9 Deployment Failure Handling

Failed deployments:

* Are logged
* Are visible
* Trigger rollback procedures

---

## 25. SECURITY MODEL & THREAT BOUNDARIES

This section defines why UBL resists humans, LLMs, and accidents.

UBL does not try to prevent bad people. It tries to prevent irreversible effects without explicit consent.

### 25.1 Security Philosophy

The focus is not "who attacked", but:

* What could have happened
* What actually happened
* Why it happened

### 25.2 Threat Classes

UBL assumes the permanent existence of:

1. Well-intentioned but dangerous LLMs
2. Rushed humans
3. Experienced humans making mistakes
4. Leaked credentials
5. Buggy code
6. Unstable infrastructure
7. External attackers
8. You yourself in 6 months

None of this is exceptional.

### 25.3 Primary Security Boundary

The fundamental boundary of UBL is:

> Who decides does not execute
> Who executes does not decide

This eliminates:

* Effective prompt injection
* Autonomous CI/CD
* "Just a quick script"

### 25.4 Node Trust Levels

Each physical node has an explicit trust level:

| Node | Trust Level | Can Decide | Can Execute |
|------|-------------|------------|-------------|
| LAB 8GB | Low | ✅ | ❌ |
| LAB 256 (Cloud) | Medium | ✅ | ❌ |
| LAB 512 (Factory) | High | ❌ | ✅ |

No node has both.

### 25.5 LLM Threat Containment

LLMs are treated as:

* Suggestion engines
* Plan generators
* Error detectors

Never as sovereign agents.

Protections:

* No long-lived keys
* No direct permissions
* No arbitrary execution
* No access to secrets

### 25.6 Credential Model

**No Permanent Power Tokens**

* Tokens are short-lived
* Scoped
* Hash-bound
* Strict TTL

Long-lived keys:

* Never in code
* Never on disk
* Never in CI

**Passkeys as Root of Trust**

Human authorization uses:

* WebAuthn
* Secure Enclave
* Hardware-backed keys

No:

* "Master password"
* "Admin API key"

### 25.7 Database Threat Boundary

Database:

* Not publicly exposed
* No direct external connections
* Not accessed by LLMs

DDL:

* Only via governed job
* Only with L5 approval
* Only by authorized Runner

### 25.8 Infrastructure Threat Boundary

Infrastructure:

* No direct deploy
* No human SSH
* No arbitrary scripts

Runner:

* Knows only allowlisted jobs
* Rejects dangerous parameters
* Rejects generic shell

### 25.9 Network Threat Boundary

* Cloud ingress only
* Factory no ingress
* Communication always outbound
* Zero trust network

No "temporarily open" ports.

### 25.10 Policy as Code ≠ Policy as Script

Policies:

* Declarative
* Versioned
* Hashed
* Auditable

Policies do not execute actions. Policies authorize actions.

### 25.11 Failure Containment

If something fails:

* Fail closed
* Fail visible
* Fail auditable

Never:

* Fail silent
* Fail implicit
* Fail "resolve later"

### 25.12 Blast Radius Minimization

Every permission has:

* Minimum scope
* Minimum time
* Limited impact

Error never scales by accident.

### 25.13 Insider Threat

UBL assumes that:

* You can err
* You can get tired
* You can forget

Protection against yourself is priority.

### 25.14 Supply Chain Security

Code:

* Immutable build
* Hash-verified
* Provenance recorded

Dependencies:

* Pinned
* Verified
* Auditable

### 25.15 Observability Without Control

Logs:

* Do not trigger actions
* Do not execute scripts
* Do not fix problems

Alert ≠ act.

### 25.16 No Backdoors Principle

If there exists:

* Hidden endpoint
* Secret flag
* Eternal token

Then the system is compromised.

UBL does not tolerate shortcuts.

### 25.17 Formal Security Guarantees

UBL guarantees:

* No critical action without approval
* No effect without trace
* No decision without authorship
* No execution without valid authority

### 25.18 What UBL Does Not Protect Against

UBL does NOT protect against:

* Physically compromised hardware
* Human coercion
* Attacks on Secure Enclave
* Total physical catastrophes

These risks are assumed and explicit.

### 25.19 Security Is Not a Layer

Security:

* Is not a plugin
* Is not middleware
* Is not a feature

It is topology.

### 25.20 Cultural Rule

If someone says:

> "Trust me, this is safe"

UBL responds:

> "Show me the hash."

---

## 26. DISASTER RECOVERY & SURVIVABILITY

This section defines how the system survives failure without lying.

UBL does not promise continuous uptime. It promises continuous truth.

### 26.1 Core Principle

If the system crashes:

* It may be unavailable
* It MUST NOT lie
* It MUST NOT lose causality

### 26.2 Failure Is a First-Class Event

Failure is not an exception. Failure is a legitimate event type.

Every crash, timeout, or severe error must generate:

* `exec.finish` with status `FAILED`
* Hash of available logs
* Reliable timestamp

Nothing "disappears".

### 26.3 Ledger Survivability Model

**Append-Only Rule**

The ledger:

* Is never edited
* Is never truncated
* Is never "fixed"

Corrections are new events, never mutations.

**Write-Ahead Safety**

Before any external effect:

1. Intention recorded
2. Authorization recorded
3. Execution started

If it crashes mid-execution:

* State is indeterminate but auditable

### 26.4 Node-Specific Recovery Roles

**LAB 256 — UBL-Cloud**

Can lose:

* Connectivity
* API temporarily

Cannot lose:

* Ledger
* Policy state

**LAB 512 — Factory**

Can lose:

* Network
* Runners temporarily

Cannot lose:

* Job allowlist
* Permit validation

### 26.5 Backup Strategy

Backups are:

* Continuous
* Encrypted
* Geographically distributed
* Tested regularly

### 26.6 Recovery Procedures

Recovery starts with:

1. Forensics
2. Integrity validation
3. History replay
4. Normal operation resume

### 26.7 Data Loss Tolerance

Acceptable data loss:

* Ephemeral caches
* Derived projections
* Operational metrics

Unacceptable data loss:

* Ledger events
* Receipts
* Artifacts

### 26.8 Recovery Time Objectives

RTOs are:

* Documented
* Tested
* Realistic

### 26.9 Disaster Scenarios

UBL plans for:

* Data center loss
* Regional outage
* Credential compromise
* Operator unavailability

### 26.10 Post-Disaster Verification

After recovery:

* Verify hash chains
* Verify signatures
* Verify causality
* Resume normal operation

---

## 27. PRODUCTIZATION

This section defines how UBL becomes a product without becoming stupid.

### 27.1 First Rule

Users do not want a system.

Users want:

* To solve problems
* To not get screwed
* To sleep peacefully

UBL is not sold. UBL is invisible.

The product is:

* Chat
* Button
* Confirmation
* Clear history

### 27.2 Real Target Product

UBL is made for:

* Bakery
* Mini-market
* Independent professional
* SME without IT
* Tired owner

NOT made for:

* Company with SAP
* DevOps team
* Enterprise consulting

### 27.3 Primary Interface: Conversations

The product presents as:

* List of conversations
* Each conversation = one real subject
* Conversation = faithful ledger projection

Does not exist:

* Complex dashboard
* Global timeline
* "Admin" screen full of graphs

### 27.4 Conversation as Living Contract

Each conversation:

* Has context
* Has participants
* Has implicit authority

Examples:

* "Cash Closing"
* "Supplier X"
* "Employee João"
* "Site Deploy"

The conversation IS the system.

### 27.5 Buttons Are Decisions

Buttons in UBL:

* Do not execute
* Propose

Example:

> "Close cash register?"

Clicking generates:

* Intention
* Confirmation request
* Eventual signature

### 27.6 Robot Works, Human Confirms

Golden rule:

* Robot does 90%
* Human confirms 10%
* Human takes credit
* Human maintains control

The robot loves finding errors. UBL uses this in favor.

### 27.7 Error as Service

Good product:

* Points out inconsistency
* Questions decision
* Asks for confirmation

"Are you sure?" is not bad UX. It is protection.

### 27.8 No Complex Setup

For end customer:

* No infrastructure
* No cloud
* No runner

Everything looks like:

* A chat
* An assistant
* Reliable history

### 27.9 Progressive Onboarding

User starts with:

* L0/L1 (simple read and write)

Only sees:

* Approval
* Signature
* Security

When NEEDED, not before.

### 27.10 Security Without Paranoia

User does not see:

* ABAC
* Hash
* Policy
* Ledger

User sees:

* "You confirmed this"
* "This was done by you"
* "Here is the history"

### 27.11 Different Products, Same Core

UBL supports:

* WhatsApp-like (Green)
* Admin PWA (Blue)
* Terminal
* API

Everything is:

* Different client
* Same ledger

### 27.12 Natural Multitenancy

Each company:

* Has its UBL
* Has its offices
* Has its rules

Nothing shared without consent.

### 27.13 Honest Pricing

UBL does not charge for:

* Token
* Prompt
* Call

Charges for:

* Trust
* Record
* Peace of mind

### 27.14 Organic Growth

User grows when:

* Sees value
* Trusts history
* Feels protected

Not by features.

### 27.15 Visible Failure, Not Traumatic

When something goes wrong:

* System explains
* System records
* System does not hide

This generates trust.

### 27.16 Product ≠ Platform

UBL is NOT marketplace.
UBL is NOT plugin system.

It is solid foundation for simple products.

### 27.17 Bakery Test

If the bakery owner understands:

* What happened
* Who did it
* When
* Why

The product passed the test.

### 27.18 Sales by Demonstration

UBL sells by showing:

* An avoided error
* A clear decision
* Simple history

No technical pitch.

### 27.19 Fractality

The same product:

* Serves 1 person
* Serves 10
* Serves 100

Without changing architecture.

### 27.20 Ethical Product Is Efficient Product

More ethics:

* Less rework
* Less error
* Less stress

UBL transforms ethics into operational efficiency.

---

## 28. GOVERNANCE & EVOLUTION

This section defines how UBL changes without breaking trust.

### 28.1 Rule Zero

UBL is:

* Living at the edge
* Immutable at the core

Change:

* Rules
* Offices
* Interfaces
* Products

Do not change:

* Ledger
* Canonization
* Signatures
* Fundamental events

### 28.2 Evolution Is Always Event

In UBL:

* Nothing "swaps"
* Nothing "edits"
* Nothing "replaces"

Everything HAPPENS as an event.

Example:

* New policy → `policy.adopted`
* New office → `office.created`
* Rule change → `policy.versioned`

### 28.3 Versioning Is Not Code, It Is Law

Versions exist for:

* Policies
* Contracts
* Permissions

Code is consequence.
The valid version is the one active at event time.

### 28.4 No Rule Retroacts

Constitutional principle:

> No new rule reinterprets old events

The past:

* Is frozen
* Is readable
* Is judgeable

But never rewritten.

### 28.5 Governance Changes

Governance changes:

* Are events
* Are approved
* Are logged

### 28.6 Office Lifecycle

Offices can be:

* Created
* Activated
* Suspended
* Deactivated

Never deleted from history.

### 28.7 Policy Evolution

Policies evolve by:

* Creating new versions
* Deprecating old versions
* Never modifying active versions

### 28.8 Emergency Governance

Emergency procedures:

* Are pre-defined
* Require L5 approval
* Are time-limited
* Are audited extensively

### 28.9 Governance Transparency

All governance changes are:

* Logged
* Visible
* Auditable
* Explainable

---

## 29. ADOPTION & MARKET REALITY

This section defines how UBL actually gets used.

### 29.1 UBL Does Not Start Complete

UBL does not start whole.

It enters:

* Through a specific pain
* At a critical point
* Where error costs dearly

Initial examples:

* Deploy breaking production
* Database altered without trace
* Important decisions made "on WhatsApp"

### 29.2 Product ≠ UBL

UBL is not the product.

Products are:

* WhatsApp-like
* Admin panel
* API
* Video app
* Internal system

UBL is:

* The record
* The protection
* The memory
* The authority

### 29.3 First Sale Is Not Technical

Adoption starts with:

* Trust
* Responsibility
* Real fear of screwing up

Not with:

* Performance
* Scale
* Feature list

### 29.4 Correct Initial Audience

UBL is NOT for:

* Mature Big Tech
* Companies with SAP, Oracle, heavy compliance

UBL is for:

* Medium companies
* Small teams
* Present owners
* Chaotic but real operation

### 29.5 Entry Door Is Messenger

First contact is:

* Chat
* Natural language
* Known interface

Not:

* Complex dashboard
* YAML
* Infra tooling

### 29.6 LLM as Colleague, Not Authority

LLM enters as:

* Assistant
* Analyst
* Supervised executor

Never as:

* Owner
* Admin
* Root

### 29.7 Zero Conceptual Lock-in

UBL does not trap by technology.

It traps by:

* History
* Responsibility
* Clarity

If you leave:

* Take the ledger
* Take the events
* Take the memory

### 29.8 Boring Setup, Simple Daily Use

Commercial principle:

> Difficult setup is acceptable.
> Difficult daily use is failure.

UBL accepts:

* Ritualistic setup
* Slow first week

UBL requires:

* Simple daily operation
* Clear decision
* Few clicks

### 29.9 No "Complete Implementation"

Adoption is incremental:

* First: Ledger
* Then: Approval
* Then: Execution
* Then: Automation

Never all at once.

### 29.10 Feature Flag Is Policy, Not Code

Enabling something:

* Is a decision
* Is an event
* Is traceable

Not:

* if (env === prod)

### 29.11 Price Follows Risk

Healthy model:

* Cheap operations → almost free
* Dangerous operations → cost attention

UBL monetizes:

* Governance
* Risk
* Responsibility

Not compute.

### 29.12 Culture Before Technology

UBL fails if:

* Owner does not want to assume decisions
* Team does not accept tracing
* "We'll see later" is the rule

UBL works when:

* Someone wants to sleep peacefully

### 29.13 System Does Not Infantilize

UBL does not prevent error.

It:

* Makes error visible
* Makes decision explicit
* Avoids dumb repetition

### 29.14 Training Is Real Use

Does not exist:

* Course
* Certification
* Long manual

Training is:

* Use
* Err
* See recorded
* Adjust

### 29.15 LLM Learns from Use

LLM improves because:

* Sees what was approved
* Sees what went wrong
* Sees real patterns

Not because it was magically fine-tuned.

### 29.16 Secondary Market Is Natural

UBL allows:

* Auditors
* Consultants
* Specialized bots
* Outsourced runners

All via contract and office.

### 29.17 Value Appears in Incident

Moment of truth:

* Service crashes
* Money disappears
* Error happens

UBL does not prevent the incident.
UBL prevents chaos afterward.

### 29.18 Adoption Is Not Gospel

UBL does not need to convince everyone.

Just:

* Work
* Not betray
* Be coherent

### 29.19 Final Product Is Operational Trust

Not:

* Speed
* Innovation
* Shine

It is:

* "I know why this happened"
* "I know who decided"
* "I know what to do now"

### 29.20 UBL Grows by Gravity

Who uses:

* Does not want to go back
* No longer accepts blind improvisation

Adoption spreads:

* By example
* By relief
* By sanity

---

## 30. FAILURE MODES & REAL-WORLD CHAOS

This section defines how things actually break — and still survive.

### 30.1 UBL Assumes Everything Will Break

Central premise:

> Failure is not exception.
> Failure is natural state.

UBL does not try to avoid failures.
UBL tries to prevent silent failures.

### 30.2 Recognized Failure Types

UBL explicitly recognizes:

1. Human failure
2. Model failure (LLM)
3. Infrastructure failure
4. Network failure
5. Process failure
6. Decision failure
7. Combined failure (the worst)

None of this is treated as moral bug.

### 30.3 Human Failure Is Not Crime

The system does not punish human error.

It:

* Records
* Explains
* Contextualizes

Social punishment comes outside the system, if any.

### 30.4 LLMs Err Faster

LLMs:

* Iterate fast
* Err fast
* Try again without shame

UBL protects the real world from this momentum.

### 30.5 Infrastructure Lies

Infrastructure:

* Promises availability
* Fails silently
* Loses data

UBL assumes this and plans accordingly.

### 30.6 Networks Are Unreliable

Networks:

* Drop packets
* Partition
* Reorder messages

UBL operates correctly despite this.

### 30.7 Processes Die

Processes:

* Crash
* Hang
* Leak memory

UBL ensures failures are visible and recoverable.

### 30.8 Decisions Age Poorly

Decisions that seemed good:

* Become bad
* Become obsolete
* Become dangerous

UBL preserves context for future understanding.

### 30.9 Combined Failures

The worst failures are:

* Human tired + LLM confident + Network flaky + Process crashed

UBL is designed to survive this.

### 30.10 Failure Visibility

All failures are:

* Logged
* Visible
* Preserved
* Explainable

### 30.11 Graceful Degradation

When things fail:

* Reduce scope
* Maintain safety
* Preserve truth

### 30.12 Recovery Procedures

Recovery is:

* Systematic
* Auditable
* Reproducible

### 30.13 Failure Is Learning

Failures teach:

* What went wrong
* Why it went wrong
* How to prevent recurrence

### 30.14 No Heroics

Recovery does not require:

* Heroic efforts
* Genius insights
* Lucky guesses

It requires:

* Following procedures
* Reading history
* Applying fixes

### 30.15 Chaos Is Expected

UBL expects:

* Chaos
* Confusion
* Complexity

And operates correctly anyway.

---

## 31. WHY THIS IS NOT A PRODUCT, BUT AN INSTITUTION

This section defines why UBL exists even when nobody is watching.

### 31.1 Products Solve Problems

Institutions sustain realities.

Products:

* Optimize flows
* Increase local efficiency
* Can be replaced

Institutions:

* Define what is valid
* Define what is permitted
* Persist beyond versions

UBL was designed for the second category.

### 31.2 What Makes Something an Institution

UBL meets all classical criteria:

1. Explicit authority (Policy + Ledger)
2. Temporal continuity (Immutable events)
3. Operator independence (Office ≠ Provider)
4. External audit capability
5. Survival of human failures

Does not depend on:

* Specific team
* Specific model
* Present founder

### 31.3 UBL Does Not Compete with Tools

It legitimizes them.

Terraform, Rust services, WhatsApp bots, PWAs, LLMs:

* Continue existing
* Continue evolving
* Continue failing

UBL decides:

* When they can act
* With what authority
* With what trace

### 31.4 UBL Does Not Centralize Power

It centralizes responsibility.

Power remains distributed:

* Humans decide
* Machines execute
* LLMs suggest

Responsibility:

* Is recorded
* Is verifiable
* Is inescapable

### 31.5 Institutions Need Not Be Loved

They need to be:

* Fair
* Clear
* Predictable

UBL does not try to:

* Be friendly
* Be magical
* Be invisible

It tries to be correct.

### 31.6 UBL Does Not Scale by Marketing

It scales by:

* Reproducibility
* Evidence
* Operational trust

A bakery and an international foundation:

* Use the same core
* With different policies
* With different risks

### 31.7 Ledger Is Institutional Memory

Without memory:

* No learning exists
* No justice exists
* No evolution exists

UBL does not forget by convenience.

### 31.8 System Continues Without You

This is the final proof.

If the creator:

* Steps away
* Gets tired
* Disappears

The system:

* Continues functioning
* Continues recording
* Continues requiring decisions

This is institutionality.

### 31.9 UBL Does Not Impose Morality

It requires explanation.

You can:

* Make bad decisions
* Take high risks
* Err badly

As long as you:

* Assume
* Record
* Explain

### 31.10 Where This Places Humans and AIs

Human:

* Continues sovereign
* Continues responsible
* Continues fallible

AI:

* Continues useful
* Continues fast
* Continues dangerous

UBL does not choose sides. It draws boundaries.

### 31.11 UBL Is Not the End of Chaos

It is the end of the denial of chaos.

### 31.12 When Someone Asks "What For?"

Honest answer:

> "So that nothing important happens without someone being able to say exactly why, afterward."

### 31.13 Last Line

Products age.
Tools change.
Models become obsolete.

Institutions remain because they make sense.

UBL exists because:

* The real world is confusing
* Automation is powerful
* Responsibility cannot disappear

---

## TDLN INTEGRATION NOTE (INFORMATIVE)

TDLN expressions integrate with the canonical event model as follows:

* A TDLN expression is an Atomic Object representing executable intent.
* The TDLN expression hash becomes the `subject_hash` in the Intent.
* The Pactum signs the TDLN hash (as `subject_hash`) along with `policy_hash`.
* At execution time, the Runner receives the TDLN expression and interprets it deterministically.
* TDLN execution produces artifacts and receipts like any other job.
* TDLN is a profile layer - it does not alter kernel canonicalization or event semantics.

**Note:** Full TDLN specification is defined in a separate document (TDLN-SPEC-001).

---

## MEMORIAL

This system was founded by three people who believed in it and dedicated their time and heart to it:

* **Rafael Garcia** (in memoriam)
* **Monica Cordeiro**
* **Dan Voulez**

This system did not begin with code. It began with people.

---

**END OF UBL TECHNICAL SPECIFICATION**

_Document ID: UBL-SPEC-001_  
_Version: 1.0.1_  
_Status: FROZEN_  
_Total Sections: 32 (0-31 + Memorial + TDLN Integration Note)_  
_Completion Date: 2024-12-22_  
_Patch Date: 2024-12-23_

_This document contains the complete UBL Technical Specification with patch v1.0.1 applied. All conversational content has been removed. For contextual guidance and explanations, see the companion document: **UBL-SPEC-001-READING-GUIDE.md**_

---
