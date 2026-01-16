# UBL TECHNICAL SPECIFICATION - READING GUIDE

**Document ID**: UBL-SPEC-001-GUIDE  
**Version**: 1.0.0  
**Companion to**: UBL-SPEC-001 (Untitled-2.md)  
**Purpose**: Contextual guide for understanding the specification structure

---

## About This Guide

This document provides context, rationale, and reading guidance for the UBL Technical Specification. It preserves the conversational and explanatory content from the specification development process, helping readers understand:

- **Why** each section exists
- **What** each section accomplishes
- **How** sections relate to each other
- **When** to reference specific sections

The main specification (UBL-SPEC-001) contains only normative technical content. This guide provides the narrative context.

---

## Document Structure Overview

The UBL specification follows a constitutional structure:

1. **Sections 0-2**: Governance, scope, and definitions
2. **Section 3**: Core invariants (non-negotiable laws)
3. **Sections 4-10**: Atomic model, events, authority, execution
4. **Sections 11-20**: Constraints, security, failure modes
5. **Sections 21-31**: Formal proofs, compliance, productization, philosophy

---

## Section-by-Section Guide

### Section 0: Status & Governance

**Purpose**: Establish document authority and change control.

**Key Insight**: This specification is not a suggestion—it defines what UBL *is*. Any implementation contradicting this document is non-compliant by definition.

**Reading Note**: Treat this like a constitution. The change policy ensures backward compatibility is explicit, never assumed.

---

### Section 1: Scope

**Purpose**: Define boundaries of applicability.

**Key Insight**: UBL applies universally across all deployment environments. There are no "special cases" or "development exceptions."

---

### Section 2: Definitions

**Purpose**: Establish precise terminology.

**Key Insight**: These definitions are not descriptive—they are *prescriptive*. The system's behavior derives from these definitions.

**Critical Terms**:
- **Ledger**: Not a database, but an append-only legal memory
- **Office**: Role of authority, independent of who occupies it
- **Provider**: Execution capability without inherent authority
- **Atomic Object**: Pure data conforming to Json✯Atomic rules

---

### Section 3: Core Invariants

**Purpose**: Define non-negotiable system laws.

**Philosophy**: These invariants close "atalhos ontológicos" (ontological shortcuts). They prevent well-intentioned violations that would corrupt the system's integrity.

**Reading Strategy**: 
- Each invariant is absolute
- No justification is provided (that comes in Architecture docs)
- No examples are given (that comes in Implementation)
- Just the law, hard and clear

**Why This Matters**: These invariants serve as the legal basis for rejecting code, even if it "works." If code violates an invariant, it's wrong—period.

**Key Invariants to Internalize**:
1. **Immutability**: History cannot be rewritten
2. **Append-Only**: No backfilling or retroactive insertion
3. **Canonical Representation**: Deterministic serialization
4. **Atomic Truth**: Ledger is sole source of truth
5. **Closed Event Set**: No ad-hoc event types
6. **Authority Attribution**: Every action traceable to an Office
7. **Separation of Cognition and Execution**: Planning ≠ Doing
8. **Intent-Precedes-Execution**: No retroactive justification
9. **Explicit Authorization**: No implicit permissions
10. **Fail-Closed**: Default to rejection, not permission

---

### Section 3 (Duplicate): Atomic Data Model

**Note**: The specification has a numbering issue—there are two "Section 3" entries. The second one (Atomic Data Model) should be Section 4.

**Purpose**: Define the canonical data model (Json✯Atomic foundation).

**Key Insight**: This section "crava o átomo do sistema" (anchors the system's atom). It eliminates ambiguity about what constitutes valid JSON.

**Critical Rules**:
- Canonical serialization is deterministic
- BLAKE3 for hashing (no alternatives)
- Domain separation prevents semantic collisions
- Signatures are external envelopes (never modify payload)
- Identity independence (no embedded user IDs, credentials, etc.)

**Why Hash = Truth**: Two objects are identical if and only if their domain-separated hashes match. Structural similarity without hash equality is insufficient.

---

### Section 4: Canonical Events

**Purpose**: Define the closed set of event types.

**Philosophy**: "O tempo do sistema" (the system's time). These four events are the minimum irreducible set of actions.

**The Four Events**:
1. **office.activate**: Assumption of role by an agent
2. **exec.start**: Commitment to perform an action
3. **exec.finish**: Completion of execution attempt
4. **eval.record**: Post-factum evaluation

**Why Only Four**: If an action cannot be expressed using these events, it must not exist in the system. This prevents "jeitinho" (workarounds) and ensures clarity.

**Prohibited Patterns**:
- "update" events
- "rollback" events
- "state snapshot" events
- "meta-events" describing events
- "system" events outside the four types

---

### Section 5: Offices, Providers & Authority Model

**Purpose**: Define who may act, under what authority.

**Core Principle**: Actions are authorized by Offices, not by agents.

**Key Insight**: "Quem pode agir, por que age, sob quais limites" (Who can act, why they act, under what limits). No emotional or technical exceptions.

**Critical Distinction**:
- **Office**: Abstract, persistent, auditable position
- **Provider**: Interchangeable, replaceable execution engine

**Authority Flow** (one-way only):
```
Policy → Office → Approval → Execution
```

**Never**:
```
Provider → Execution → Justification
```

**LLM Treatment**: Zero inherent trust. LLMs may plan freely but execute only via Office occupancy. They can never self-approve.

---

### Section 6: Approvals, Permits & Risk Model

**Purpose**: Define when approval is required and how it's expressed.

**Core Principle**: No irreversible action may execute without an explicit, verifiable approval trail.

**Risk Levels** (L0-L5):
- **L0**: Read-only (no approval)
- **L1**: Local reversible write (no approval)
- **L2**: Reversible operation (audit only)
- **L3**: External effect (async human approval)
- **L4**: Infrastructure/cost (synchronous passkey)
- **L5**: Sovereignty/schema (passkey + quorum)

**Key Insight**: "Como aprovação vira poder" (How approval becomes power). Approval is cryptographic, scoped, time-bound, and irreversible.

**Permit Properties**:
- Short-lived (seconds, not minutes)
- Single-use
- Exact scope binding
- No grace periods after expiration

---

### Section 7: Runners, Execution & The Wall

**Purpose**: Define how execution happens and where power physically resides.

**Core Principle**: Nothing executes by default. Everything executes by exception.

**The Wall**: Fail-closed barrier enforced by the Runner. If anything is unclear, refuse execution.

**Physical Placement**: Runners reside in LAB 512 (UBL-Factory):
- Accept NO inbound connections
- Expose NO HTTP ports
- Outbound-only connectivity

**Communication Model**: Pull, not push. Runners periodically ask "Do you have anything for me?"

**Job Allowlist**: Finite set of known jobs. No generic shell, no arbitrary code.

---

### Section 8: Inter-Lab Protocol & Synchronization

**Purpose**: Define how sovereign nodes communicate without collapsing isolation.

**Core Principle**: No node pushes power into another node. Nodes request instructions; they are never commanded.

**Two Channels**:
1. **Channel A (Decision)**: Cloud → Factory (pull-based)
2. **Channel B (Receipt)**: Factory → Cloud (push results)

**Forbidden Patterns**:
- Cloud pushing execution
- Factory requesting clarification
- Clients bypassing Cloud
- Shared state between Factories

---

### Section 9: Clients, UX & Interaction Model

**Purpose**: Define how humans interact without gaining execution power.

**Core Principle**: Clients express intent. They never execute.

**Three Client Classes**:
1. **Green (Messenger)**: Daily operations, L0-L2 only
2. **Blue (Admin)**: Governance, approvals, L3-L5
3. **Grey (Developer)**: Creation, planning, simulation

**No Unified Timeline**: Explicitly forbidden to prevent ABAC leakage and cognitive overload.

---

### Section 10: Ledger Semantics & Storage

**Purpose**: Define what a Ledger is and what it stores.

**Key Insight**: The Ledger is not a database. It's a legal memory of reality.

**What It Never Stores**:
- Secrets
- Raw credentials
- Private keys
- Passwords
- Unhashed PII
- Large binaries

**Replayability**: Given the full ledger, the same code, and the same policies, the system MUST reproduce the same decisions, effects, and failures.

---

### Section 11: Negative Constraints

**Purpose**: Define hard architectural impossibilities.

**Philosophy**: "O que nunca pode existir" (What can never exist). These are not guidelines—they are invariants.

**Most Important**:
- No implicit power
- No direct execution from clients
- No long-lived admin credentials
- No password-based admin access
- No god mode
- No auto-approval
- No silent escalation
- No execution without receipt
- No hidden side effects
- No global mutable state

**Why This Section Exists**: To close every possible shortcut, even in emergencies.

---

### Sections 12-20: Execution, Policies, Storage, Clients, Sync, Observability, Upgrades, Security, Failures

These sections provide detailed operational specifications. Each follows the same pattern:
1. Core principle
2. Normative rules
3. Forbidden patterns
4. What the section guarantees

**Reading Strategy**: These are reference sections. Read them when implementing specific subsystems.

---

### Section 21: Formal Invariants & Proof Obligations

**Purpose**: Define mathematical constraints and proof requirements.

**Five Classes**:
1. Cryptographic Invariants
2. Causal Invariants
3. Authorization Invariants
4. Topological Invariants
5. Semantic Invariants

**Key Insight**: Without invariants, logs become stories, security becomes trust, automation becomes superstition. With invariants, truth is provable.

---

### Section 22: Compliance, Audit & External Trust

**Purpose**: Define how external parties can trust without control.

**Philosophy**: Compliance by proof, not by checklist.

**Key Insight**: UBL satisfies SOC 2, ISO 27001, GDPR/LGPD requirements by design—nothing is "added" for compliance.

---

### Sections 23-24: Implementation & Deployment

**Purpose**: Define how code is allowed to exist and how the system changes.

**Key Rules**:
- Determinism over cleverness
- No self-deploy
- No temporary exceptions
- Deployment is a governed act

---

### Sections 25-26: Security & Disaster Recovery

**Purpose**: Define threat model and survivability.

**Philosophy**: Designed for adversity, not optimism.

**Key Insight**: UBL doesn't promise uptime—it promises truth. If the system falls, it may be unavailable, but it cannot lie.

---

### Section 27: Productization

**Purpose**: Define how UBL becomes usable without becoming stupid.

**Target User**: Padaria, mini-mercado, PME sem TI, dono cansado.

**Key Insight**: User doesn't want a system—they want to solve problems, not get screwed, and sleep peacefully.

---

### Sections 28-29: Governance & Adoption

**Purpose**: Define how the system evolves and gets adopted.

**Key Insight**: UBL is alive at the edges, immutable at the core. Evolution is always an event, never a silent change.

---

### Section 30: Failure Modes & Real-World Chaos

**Purpose**: Define how things actually break and still survive.

**Core Assumption**: Failure is not an exception—it's the natural state.

**Key Insight**: UBL doesn't try to avoid failures. It tries to prevent silent failures.

---

### Section 31: Why This Is Not a Product, but an Institution

**Purpose**: Define what makes UBL institutional rather than merely functional.

**Key Distinction**:
- Products solve problems
- Institutions sustain realities

**Final Insight**: "Este sistema não começou com código. Começou com pessoas."

---

## Memorial Section

The specification concludes with a memorial recognizing the human foundation:

- **Rafael Garcia** (in memoriam)
- **Monica Cordeiro**
- **Dan Voulez**

This is not marketing—it's institutional memory. It anchors ethics and prevents opportunistic rewriting of history.

---

## How to Read This Specification

### For Implementers
1. Start with Sections 0-3 (governance, scope, invariants)
2. Read Section 4 (canonical events)
3. Jump to Section 11 (negative constraints)
4. Then read sections relevant to your subsystem

### For Auditors
1. Read Sections 0-3, 21-22
2. Focus on proof obligations
3. Verify invariants hold in implementation

### For Decision Makers
1. Read Sections 0, 3, 5, 6
2. Understand authority model and risk levels
3. Focus on governance sections (28-29)

### For Philosophers
1. Read Section 31 first
2. Then Section 3 (invariants)
3. Then Section 11 (negative constraints)
4. Everything else is implementation detail

---

## Key Phrases to Remember

- "Hash = verdade" (Hash = truth)
- "O átomo do sistema" (The system's atom)
- "O tempo do sistema" (The system's time)
- "Quem pode agir, por que age, sob quais limites" (Who can act, why they act, under what limits)
- "Fail-closed sempre" (Always fail-closed)
- "Nada some" (Nothing disappears)
- "Se aconteceu, foi registrado" (If it happened, it was recorded)

---

## Common Misconceptions

1. **"UBL is a database"** → No. It's a legal memory of reality.
2. **"LLMs can execute if they're smart enough"** → No. Zero inherent trust, always.
3. **"Emergencies justify bypasses"** → No. Emergencies use explicit procedures.
4. **"We can add event types as needed"** → No. Closed set of four events.
5. **"Approval is a UI action"** → No. It's a cryptographic ledger event.

---

## Evolution of This Document

This guide was created by extracting conversational and explanatory content from the specification development process. It preserves the "why" and "how" while keeping the main specification purely normative.

**Maintenance**: As the specification evolves, this guide should be updated to reflect new insights and clarifications.

---

**End of Reading Guide**
