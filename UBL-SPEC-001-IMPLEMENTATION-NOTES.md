# UBL TECHNICAL SPECIFICATION - IMPLEMENTATION NOTES

**Document ID**: UBL-SPEC-001-IMPL  
**Version**: 1.0.1  
**Status**: NON-NORMATIVE  
**Companion to**: UBL-SPEC-001 v1.0.1 (FROZEN)  
**Purpose**: Map specification requirements to implementation

---

## About This Document

This document is **non-normative**. It provides implementation guidance derived from UBL-SPEC-001 but does not modify or extend the specification.

If this document contradicts UBL-SPEC-001, the specification governs.

---

## 1. Validation Checkpoints

This section maps each core invariant to the component responsible for enforcement.

### 1.1 Invariant Enforcement Matrix

| Invariant | Spec Section | Enforced By | Validation Point |
|-----------|--------------|-------------|------------------|
| Immutability | 3.1 | PostgreSQL | INSERT-only triggers, no UPDATE/DELETE |
| Append-Only | 3.2 | Ledger Service | Sequence validation on write |
| Canonical Representation | 3.3 | Atomic Kernel | Pre-hash canonicalization |
| Atomic Truth | 3.4 | All components | No derived state as source |
| Closed Event Set | 3.5 | Event Factory | Enum validation |
| Authority Attribution | 3.6 | Policy Engine | Office context required |
| Separation of Cognition/Execution | 3.7 | Architecture | Cloud ≠ Runner |
| Intent-Precedes-Execution | 3.8 | Runner | Intent hash required |
| Explicit Authorization | 3.9 | Permit Validator | Pactum verification |
| Fail-Closed | 3.10 | Runner | Default deny on ambiguity |
| Provider Replaceability | 3.11 | Ledger Schema | Office-centric attribution |
| Offline Validity | 3.12 | Sync Protocol | Local ledger integrity |
| Deterministic Verification | 3.13 | All validators | Pure functions only |
| Explicit Conflict | 3.14 | Sync Protocol | Conflict detection & logging |

### 1.2 Policy Pinning Enforcement (Section 13.4-A)

**Critical Path**: This is where policy drift attacks are blocked.

```
Intent Creation (Cloud)
├── Capture current policy_hash
├── Embed in Intent
└── Store Intent with policy_hash

Pactum Creation (Human via Blue Client)
├── Display policy_hash to signer
├── Include policy_hash in signature payload
└── Verify signer's Office has authority for risk_level

Permit Issuance (Cloud)
├── Load current active policy_hash
├── Compare: intent.policy_hash == pactum.policy_hash == active_policy_hash
├── If ANY mismatch → DENY with POLICY_DRIFT_REJECTED
└── Only if all match → Issue Permit

Permit Validation (Runner)
├── Verify permit signature
├── Verify permit.policy_hash == local_known_policy_hash
├── If mismatch → REJECT (policy may have changed during transit)
└── Only if match → Proceed to execution
```

**Implementation Note**: The Runner maintains a local copy of known policy hashes. If Cloud and Runner disagree on active policy, execution blocks. This is intentional — it forces explicit policy synchronization.

### 1.3 Pactum Validation Checklist

Before accepting a Pactum as valid:

- [ ] `subject_hash` is present and non-empty
- [ ] `policy_hash` is present (REQUIRED for L3+)
- [ ] `risk_level` is valid enum (L0-L5)
- [ ] `decision` is APPROVE or REJECT
- [ ] `expires_at` is future timestamp (UTC)
- [ ] `quorum` is positive integer
- [ ] `votes[]` has at least `quorum` entries
- [ ] Each vote signature is valid over canonical payload
- [ ] Each signer's Office has authority for declared `risk_level`
- [ ] No duplicate signers in `votes[]`

**Canonical Signature Payload**:
```
BLAKE3("ubl:pactum:" || canonicalize({
  subject_hash,
  policy_hash,
  risk_level,
  expires_at,
  quorum
}))
```

### 1.4 Permit Validation Checklist (Runner)

Before executing any job:

- [ ] Permit exists
- [ ] Permit signature valid
- [ ] Permit not expired (`expires_at` > now)
- [ ] Permit not already used (replay protection)
- [ ] `permit.job_type` in Runner's allowlist
- [ ] `permit.target` exactly matches command target
- [ ] `permit.policy_hash` matches Runner's known active policy
- [ ] `permit.risk_level` does not exceed Office ceiling
- [ ] `permit.office_id` is currently activated

**On ANY failure**: Reject execution, emit `exec.finish` with appropriate status, log rejection reason.

---

## 2. Data Structures

### 2.1 Canonical Event Envelope

All events share this structure:

```typescript
interface LedgerEntry {
  // Identity (derived, not assigned)
  entry_hash: string;        // BLAKE3("ubl:event:" || canonical(payload))
  
  // Chain integrity
  prev_hash: string;         // Previous entry in this aggregate
  sequence_id: number;       // Monotonic within aggregate
  
  // Temporal
  timestamp: number;         // Unix seconds, UTC
  
  // Scope
  aggregate_id: string;      // UUID, partition boundary
  
  // Content
  event_type: EventType;     // One of four canonical types
  payload: AtomicObject;     // Event-specific data
  
  // Profiles (optional overlays)
  profiles?: {
    ubl?: UBLProfile;
    pactum?: PactumProfile;
    tdln?: TDLNProfile;
  };
}

type EventType = 
  | 'office.activate'
  | 'exec.start'
  | 'exec.finish'
  | 'eval.record';
```

### 2.2 Event Payloads

#### office.activate

```typescript
interface OfficeActivatePayload {
  office_id: string;           // e.g., "office:deployer"
  provider_id: string;         // e.g., "provider:human:dan:macbook"
  activation_time: number;     // Unix timestamp
  auth_proof: AuthProof;       // Passkey signature, session token, etc.
  attestation_level?: 'A0' | 'A1' | 'A2' | 'A3';
  session_ttl: number;         // Seconds until deactivation
}

interface AuthProof {
  method: 'passkey' | 'session' | 'device';
  credential_id: string;
  signature: string;
  timestamp: number;
}
```

#### exec.start

```typescript
interface ExecStartPayload {
  intent_hash: string;         // Hash of the Intent being executed
  plan_hash: string;           // Hash of concrete execution plan (may be TDLN)
  permit_hash: string;         // Hash of the authorizing Permit
  office_activation_ref: string; // Reference to office.activate event
  policy_hash: string;         // Pinned policy version
  risk_level: RiskLevel;
  target: Target;
  job_type: string;
  parameters: AtomicObject;
}

type RiskLevel = 'L0' | 'L1' | 'L2' | 'L3' | 'L4' | 'L5';

interface Target {
  type: string;                // e.g., "service", "database", "file"
  identifier: string;          // Fully qualified, canonical
  scope?: string;              // Optional narrowing
}
```

#### exec.finish

```typescript
interface ExecFinishPayload {
  exec_start_ref: string;      // Reference to exec.start event
  outcome: ExecutionOutcome;
  exit_code: number;
  duration_ms: number;
  
  // Output references (by hash)
  stdout_hash?: string;
  stderr_hash?: string;
  artifacts?: ArtifactReference[];
  
  // Execution context
  runner_id: string;
  runner_attestation?: string;
  
  // Failure details (if applicable)
  failure_reason?: FailureReason;
}

type ExecutionOutcome = 
  | 'SUCCESS'
  | 'FAILURE'
  | 'TIMEOUT'
  | 'POLICY_DRIFT_REJECTED'
  | 'PERMIT_EXPIRED'
  | 'PERMIT_INVALID'
  | 'PERMIT_REPLAY'
  | 'TARGET_MISMATCH'
  | 'JOB_NOT_ALLOWED'
  | 'REFERENCE_UNRESOLVED';

interface ArtifactReference {
  uri: string;
  hash: string;
  size: number;
  mime_type: string;
}

interface FailureReason {
  code: string;
  message: string;
  details?: AtomicObject;
}
```

#### eval.record

```typescript
interface EvalRecordPayload {
  subject_ref: string;         // Reference to event being evaluated
  eval_type: EvalType;
  evaluator_office: string;
  evaluation: AtomicObject;    // Evaluation-specific data
  timestamp: number;
}

type EvalType =
  | 'QUALITY_ASSESSMENT'
  | 'TRUST_SCORE'
  | 'AUDIT_FINDING'
  | 'ARTIFACT_TOMBSTONED'
  | 'LEARNING_FEEDBACK'
  | 'COMPLIANCE_CHECK';
```

### 2.3 Intent Structure

Intents are not events — they are proposals awaiting approval.

```typescript
interface Intent {
  intent_id: string;           // UUID
  intent_hash: string;         // BLAKE3("ubl:intent:" || canonical(this))
  
  // What
  action_type: string;
  target: Target;
  parameters: AtomicObject;
  
  // Classification
  risk_level: RiskLevel;
  policy_hash: string;         // REQUIRED for L3+
  
  // Lifecycle
  status: IntentStatus;
  created_at: number;
  expires_at: number;
  
  // Attribution
  proposer_office: string;
  proposer_provider: string;
  
  // Plan (optional, may be TDLN)
  plan_hash?: string;
  plan_uri?: string;
}

type IntentStatus =
  | 'CREATED'
  | 'PENDING_APPROVAL'
  | 'APPROVED'
  | 'PERMITTED'
  | 'EXECUTING'
  | 'COMPLETED'
  | 'FAILED'
  | 'EXPIRED'
  | 'REJECTED'
  | 'POLICY_DRIFTED';
```

### 2.4 Pactum Structure

```typescript
interface Pactum {
  pactum_id: string;
  pactum_hash: string;         // BLAKE3("ubl:pactum:" || canonical(signed_payload))
  
  // Binding
  subject_hash: string;        // What is being approved (Intent hash)
  policy_hash: string;         // Under which policy
  risk_level: RiskLevel;
  
  // Temporal
  created_at: number;
  expires_at: number;
  
  // Decision
  decision: 'APPROVE' | 'REJECT';
  
  // Quorum
  quorum: number;
  votes: Vote[];
  
  // Status
  status: PactumStatus;
}

interface Vote {
  signer_office: string;
  signer_provider: string;
  signature: string;           // Over canonical signed_payload
  signed_at: number;
  credential_id: string;       // Passkey credential used
}

type PactumStatus =
  | 'COLLECTING'               // Awaiting quorum
  | 'APPROVED'                 // Quorum reached, decision = APPROVE
  | 'REJECTED'                 // Quorum reached, decision = REJECT
  | 'EXPIRED'                  // expires_at passed before quorum
  | 'INVALIDATED';             // Policy drifted
```

### 2.5 Permit Structure

```typescript
interface Permit {
  permit_id: string;           // UUID + nonce
  permit_hash: string;         // BLAKE3("ubl:permit:" || canonical(this))
  
  // What it authorizes
  intent_hash: string;
  pactum_hash: string;
  
  // Scope (exact)
  office_id: string;
  job_type: string;
  target: Target;
  risk_level: RiskLevel;
  policy_hash: string;
  
  // Temporal (tight)
  issued_at: number;
  expires_at: number;          // Typically seconds, not minutes
  
  // Anti-replay
  nonce: string;
  
  // Issuer
  issuer_signature: string;
}
```

### 2.6 Receipt Structure

```typescript
interface Receipt {
  receipt_id: string;
  receipt_hash: string;
  
  // Links
  permit_hash: string;
  exec_start_ref: string;
  exec_finish_ref: string;
  
  // Summary
  outcome: ExecutionOutcome;
  duration_ms: number;
  
  // Artifacts
  artifacts: ArtifactReference[];
  
  // Runner attestation
  runner_id: string;
  runner_signature: string;
  
  // Timestamp
  completed_at: number;
}
```

---

## 3. State Machine

### 3.1 Intent Lifecycle

```
                    ┌─────────────┐
                    │   CREATED   │
                    └──────┬──────┘
                           │
              ┌────────────┼────────────┐
              │            │            │
              ▼            ▼            ▼
        ┌─────────┐  ┌──────────┐  ┌─────────┐
        │ EXPIRED │  │ PENDING  │  │REJECTED │
        └─────────┘  │ APPROVAL │  └─────────┘
                     └────┬─────┘
                          │
             ┌────────────┼────────────┐
             │            │            │
             ▼            ▼            ▼
       ┌─────────┐  ┌──────────┐  ┌───────────┐
       │ EXPIRED │  │ APPROVED │  │  POLICY   │
       └─────────┘  └────┬─────┘  │  DRIFTED  │
                         │        └───────────┘
                         ▼
                   ┌──────────┐
                   │PERMITTED │
                   └────┬─────┘
                        │
           ┌────────────┼────────────┐
           │            │            │
           ▼            ▼            ▼
     ┌─────────┐  ┌──────────┐  ┌────────┐
     │ EXPIRED │  │EXECUTING │  │ FAILED │
     └─────────┘  └────┬─────┘  └────────┘
                       │
              ┌────────┼────────┐
              │                 │
              ▼                 ▼
        ┌───────────┐     ┌────────┐
        │ COMPLETED │     │ FAILED │
        └───────────┘     └────────┘
```

### 3.2 State Transitions

| From | To | Trigger | Component |
|------|-----|---------|-----------|
| CREATED | PENDING_APPROVAL | Submitted for approval | Cloud |
| CREATED | EXPIRED | `expires_at` passed | Cloud (background) |
| PENDING_APPROVAL | APPROVED | Quorum reached | Cloud |
| PENDING_APPROVAL | REJECTED | Explicit rejection | Cloud |
| PENDING_APPROVAL | EXPIRED | `expires_at` passed | Cloud (background) |
| APPROVED | PERMITTED | Permit issued | Cloud |
| APPROVED | POLICY_DRIFTED | Active policy changed | Cloud |
| PERMITTED | EXECUTING | Runner accepted | Runner |
| PERMITTED | EXPIRED | Permit `expires_at` passed | Runner |
| PERMITTED | FAILED | Permit validation failed | Runner |
| EXECUTING | COMPLETED | Execution succeeded | Runner |
| EXECUTING | FAILED | Execution failed | Runner |

### 3.3 Terminal States

These states are final — no transitions out:

- `COMPLETED` — Successfully executed
- `FAILED` — Execution failed
- `EXPIRED` — Time limit reached
- `REJECTED` — Explicitly rejected
- `POLICY_DRIFTED` — Policy changed, requires re-approval

### 3.4 Failure Substates

The `FAILED` state includes a `failure_reason` that specifies:

| Failure Code | Meaning |
|--------------|---------|
| `PERMIT_EXPIRED` | Permit TTL exceeded |
| `PERMIT_INVALID` | Signature verification failed |
| `PERMIT_REPLAY` | Permit already used |
| `POLICY_DRIFT` | Policy hash mismatch |
| `TARGET_MISMATCH` | Target doesn't match permit |
| `JOB_NOT_ALLOWED` | Job not in Runner allowlist |
| `REFERENCE_UNRESOLVED` | Cross-aggregate reference pending |
| `EXECUTION_ERROR` | Job execution failed |
| `TIMEOUT` | Job exceeded time limit |

---

## 4. Component Responsibilities

### 4.1 UBL-Cloud

**Role**: Orchestration, policy evaluation, approval collection.

**MUST**:
- Accept Intent submissions
- Validate Intent structure
- Capture and pin `policy_hash` at Intent creation
- Evaluate policy rules
- Collect Pactum signatures
- Verify quorum
- Issue Permits (with tight TTL)
- Track Intent lifecycle
- Emit ledger events
- Never execute jobs

**MUST NOT**:
- Execute any job
- Access Runner infrastructure
- Hold long-lived execution credentials
- Bypass policy evaluation
- Issue Permits without valid Pactum
- Grandfather approvals across policy versions

### 4.2 UBL-Runner (Factory)

**Role**: Permit validation, job execution, receipt generation.

**MUST**:
- Poll Cloud for commands (pull-based)
- Validate every Permit strictly
- Maintain used-permit registry (replay protection)
- Execute only allowlisted jobs
- Generate receipts for every execution
- Emit `exec.start` and `exec.finish` events
- Fail closed on any ambiguity
- Clear secrets after use

**MUST NOT**:
- Accept inbound connections
- Expose HTTP endpoints
- Execute arbitrary code
- Run jobs not in allowlist
- Reuse permits
- Self-approve
- Hold long-lived credentials

### 4.3 Policy Engine

**Role**: Evaluate authorization rules.

**MUST**:
- Load policy from versioned, hash-addressed store
- Evaluate ABAC rules deterministically
- Return explicit ALLOW or DENY
- Include policy_hash in all evaluations
- Log all decisions
- Be stateless (pure function of inputs)

**MUST NOT**:
- Execute actions
- Modify policy
- Cache decisions across requests
- Auto-escalate risk levels

### 4.4 Ledger Service

**Role**: Append events, maintain integrity.

**MUST**:
- Accept only INSERT operations
- Validate hash chains
- Enforce sequence monotonicity
- Reject duplicate entries
- Maintain aggregate boundaries
- Support point-in-time queries

**MUST NOT**:
- Allow UPDATE or DELETE
- Allow retroactive insertion
- Allow sequence gaps
- Allow cross-aggregate writes in single transaction

### 4.5 Sync Service

**Role**: Replicate ledger across nodes.

**MUST**:
- Detect conflicts explicitly
- Log all sync operations
- Maintain cursor per aggregate
- Handle offline → online transitions
- Preserve hash integrity across replicas

**MUST NOT**:
- Auto-resolve conflicts
- Silently drop events
- Modify events during sync

---

## 5. Test Obligations

Each invariant requires at least one test that would fail if violated.

### 5.1 Immutability Tests

```
TEST: "UPDATE on ledger table fails"
  Given: An existing ledger entry
  When: UPDATE statement executed
  Then: Database error, entry unchanged

TEST: "DELETE on ledger table fails"
  Given: An existing ledger entry
  When: DELETE statement executed
  Then: Database error, entry remains
```

### 5.2 Policy Pinning Tests

```
TEST: "Permit denied when policy changes"
  Given: Intent created with policy_hash = P1
  And: Pactum signed with policy_hash = P1
  And: Active policy changes to P2
  When: Permit issuance requested
  Then: DENIED with POLICY_DRIFT_REJECTED

TEST: "Permit issued when policy matches"
  Given: Intent created with policy_hash = P1
  And: Pactum signed with policy_hash = P1
  And: Active policy remains P1
  When: Permit issuance requested
  Then: Permit issued

TEST: "Runner rejects permit with stale policy"
  Given: Permit issued with policy_hash = P1
  And: Runner's known policy = P2
  When: Runner validates permit
  Then: REJECTED, exec.finish with POLICY_DRIFT
```

### 5.3 Expiration Tests

```
TEST: "Expired Pactum cannot issue permit"
  Given: Pactum with expires_at = T-1
  When: Permit issuance requested at T
  Then: DENIED

TEST: "Expired permit rejected by Runner"
  Given: Permit with expires_at = T-1
  When: Runner receives at T
  Then: REJECTED with PERMIT_EXPIRED

TEST: "No grace period on expiration"
  Given: Pactum expires at T
  When: Permit requested at T+1ms
  Then: DENIED
```

### 5.4 Quorum Tests

```
TEST: "Partial quorum at expiry = rejection"
  Given: Pactum requires quorum = 3
  And: votes[] has 2 entries
  And: expires_at passes
  When: Status evaluated
  Then: Status = EXPIRED (not PENDING)

TEST: "Late signature discarded"
  Given: Pactum with expires_at = T
  And: quorum = 2, votes = 1
  When: Second signature arrives at T+1
  Then: Signature discarded, Pactum remains EXPIRED
```

### 5.5 Replay Protection Tests

```
TEST: "Permit cannot be reused"
  Given: Permit P executed successfully
  When: Same Permit P submitted again
  Then: REJECTED with PERMIT_REPLAY

TEST: "Replay attempt logged"
  Given: Permit P already used
  When: Replay attempted
  Then: Security event logged with permit_hash
```

### 5.6 Cross-Aggregate Reference Tests

```
TEST: "Unresolved reference blocks execution"
  Given: Intent references event in Aggregate B
  And: Aggregate B not yet synced
  When: Permit validation
  Then: DENIED with REFERENCE_UNRESOLVED

TEST: "Resolved reference allows execution"
  Given: Intent references event in Aggregate B
  And: Aggregate B synced and validated
  When: Permit validation
  Then: Proceeds normally
```

### 5.7 Tombstone Tests

```
TEST: "Tombstoned artifact returns TOMBSTONED, not NOT_FOUND"
  Given: Artifact A existed, was tombstoned
  When: Fetch artifact A
  Then: Response status = TOMBSTONED
  And: Response includes tombstone metadata

TEST: "Tombstone creates eval.record"
  Given: Artifact A exists
  When: Artifact A is tombstoned
  Then: eval.record created with type ARTIFACT_TOMBSTONED
  And: eval.record includes original hash, purge reason
```

---

## 6. PostgreSQL Schema (Reference)

### 6.1 Core Tables

```sql
-- Ledger (append-only)
CREATE TABLE ledger_entries (
  entry_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  entry_hash TEXT NOT NULL UNIQUE,
  prev_hash TEXT NOT NULL,
  sequence_id BIGINT NOT NULL,
  aggregate_id UUID NOT NULL,
  event_type TEXT NOT NULL CHECK (event_type IN (
    'office.activate', 'exec.start', 'exec.finish', 'eval.record'
  )),
  payload JSONB NOT NULL,
  profiles JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  
  UNIQUE (aggregate_id, sequence_id)
);

-- Prevent UPDATE and DELETE
CREATE OR REPLACE FUNCTION prevent_ledger_mutation()
RETURNS TRIGGER AS $$
BEGIN
  RAISE EXCEPTION 'Ledger entries are immutable';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER no_update_ledger
  BEFORE UPDATE ON ledger_entries
  FOR EACH ROW EXECUTE FUNCTION prevent_ledger_mutation();

CREATE TRIGGER no_delete_ledger
  BEFORE DELETE ON ledger_entries
  FOR EACH ROW EXECUTE FUNCTION prevent_ledger_mutation();

-- Intents (mutable until terminal)
CREATE TABLE intents (
  intent_id UUID PRIMARY KEY,
  intent_hash TEXT NOT NULL UNIQUE,
  action_type TEXT NOT NULL,
  target JSONB NOT NULL,
  parameters JSONB NOT NULL,
  risk_level TEXT NOT NULL,
  policy_hash TEXT,  -- REQUIRED for L3+
  status TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL,
  proposer_office TEXT NOT NULL,
  proposer_provider TEXT NOT NULL,
  plan_hash TEXT,
  plan_uri TEXT
);

-- Pactums
CREATE TABLE pactums (
  pactum_id UUID PRIMARY KEY,
  pactum_hash TEXT NOT NULL UNIQUE,
  subject_hash TEXT NOT NULL,
  policy_hash TEXT NOT NULL,
  risk_level TEXT NOT NULL,
  decision TEXT NOT NULL CHECK (decision IN ('APPROVE', 'REJECT')),
  quorum INTEGER NOT NULL,
  status TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE pactum_votes (
  vote_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  pactum_id UUID NOT NULL REFERENCES pactums(pactum_id),
  signer_office TEXT NOT NULL,
  signer_provider TEXT NOT NULL,
  signature TEXT NOT NULL,
  signed_at TIMESTAMPTZ NOT NULL,
  credential_id TEXT NOT NULL,
  
  UNIQUE (pactum_id, signer_office)  -- One vote per office per pactum
);

-- Permits
CREATE TABLE permits (
  permit_id UUID PRIMARY KEY,
  permit_hash TEXT NOT NULL UNIQUE,
  intent_hash TEXT NOT NULL,
  pactum_hash TEXT NOT NULL,
  office_id TEXT NOT NULL,
  job_type TEXT NOT NULL,
  target JSONB NOT NULL,
  risk_level TEXT NOT NULL,
  policy_hash TEXT NOT NULL,
  issued_at TIMESTAMPTZ NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL,
  nonce TEXT NOT NULL UNIQUE,
  issuer_signature TEXT NOT NULL,
  used_at TIMESTAMPTZ  -- NULL until used
);

-- Policies (versioned)
CREATE TABLE policies (
  policy_id UUID PRIMARY KEY,
  policy_hash TEXT NOT NULL UNIQUE,
  version TEXT NOT NULL,
  rules JSONB NOT NULL,
  activated_at TIMESTAMPTZ,
  deactivated_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Active policy view
CREATE VIEW active_policy AS
SELECT * FROM policies
WHERE activated_at IS NOT NULL
  AND deactivated_at IS NULL
ORDER BY activated_at DESC
LIMIT 1;
```

### 6.2 Indexes

```sql
-- Ledger queries
CREATE INDEX idx_ledger_aggregate ON ledger_entries(aggregate_id, sequence_id);
CREATE INDEX idx_ledger_type ON ledger_entries(event_type);
CREATE INDEX idx_ledger_created ON ledger_entries(created_at);

-- Intent queries
CREATE INDEX idx_intent_status ON intents(status);
CREATE INDEX idx_intent_policy ON intents(policy_hash);
CREATE INDEX idx_intent_expires ON intents(expires_at) WHERE status NOT IN ('COMPLETED', 'FAILED', 'EXPIRED', 'REJECTED');

-- Pactum queries
CREATE INDEX idx_pactum_subject ON pactums(subject_hash);
CREATE INDEX idx_pactum_status ON pactums(status);
CREATE INDEX idx_pactum_expires ON pactums(expires_at) WHERE status = 'COLLECTING';

-- Permit queries
CREATE INDEX idx_permit_nonce ON permits(nonce);
CREATE INDEX idx_permit_unused ON permits(expires_at) WHERE used_at IS NULL;
```

---

## 7. Error Codes

### 7.1 Validation Errors (4xx equivalent)

| Code | Meaning |
|------|---------|
| `INVALID_INTENT_STRUCTURE` | Intent missing required fields |
| `INVALID_POLICY_HASH` | Policy hash malformed or empty |
| `INVALID_RISK_LEVEL` | Risk level not L0-L5 |
| `INVALID_PACTUM` | Pactum structure invalid |
| `INVALID_SIGNATURE` | Cryptographic signature invalid |
| `INSUFFICIENT_AUTHORITY` | Signer lacks authority for risk level |
| `DUPLICATE_SIGNER` | Same office signed twice |
| `QUORUM_NOT_MET` | Not enough valid signatures |

### 7.2 Policy Errors

| Code | Meaning |
|------|---------|
| `POLICY_MISSING` | No policy_hash for L3+ intent |
| `POLICY_DRIFT` | Policy changed since approval |
| `POLICY_UNKNOWN` | Referenced policy not found |
| `POLICY_INACTIVE` | Policy no longer active |

### 7.3 Temporal Errors

| Code | Meaning |
|------|---------|
| `INTENT_EXPIRED` | Intent expires_at passed |
| `PACTUM_EXPIRED` | Pactum expires_at passed |
| `PERMIT_EXPIRED` | Permit expires_at passed |
| `LATE_SIGNATURE` | Signature arrived after expiry |

### 7.4 Execution Errors

| Code | Meaning |
|------|---------|
| `PERMIT_REPLAY` | Permit already used |
| `TARGET_MISMATCH` | Target doesn't match permit |
| `JOB_NOT_ALLOWED` | Job not in Runner allowlist |
| `REFERENCE_UNRESOLVED` | Cross-aggregate reference pending |
| `EXECUTION_FAILED` | Job returned error |
| `EXECUTION_TIMEOUT` | Job exceeded time limit |

---

## 8. Security Checklist

Before deployment, verify:

### 8.1 Cryptographic

- [ ] BLAKE3 used for all hashing
- [ ] Ed25519 used for all signatures
- [ ] Domain separation applied to all hashes
- [ ] No custom crypto implementations
- [ ] Canonical serialization verified byte-identical

### 8.2 Authorization

- [ ] Policy Pinning enforced for L3+
- [ ] Permit TTL < 5 minutes
- [ ] Replay protection active
- [ ] No standing credentials
- [ ] No password-based admin access
- [ ] Passkey/WebAuthn required for L4+

### 8.3 Isolation

- [ ] Cloud cannot execute
- [ ] Runner accepts no inbound connections
- [ ] Runner has no shell access
- [ ] Secrets never written to disk
- [ ] Secrets cleared after use

### 8.4 Audit

- [ ] All decisions logged
- [ ] All failures logged
- [ ] Replay attempts logged
- [ ] Policy changes logged
- [ ] Ledger append-only enforced

---

## Appendix A: Canonicalization Reference

### A.1 Json✯Atomic Rules

1. Object keys sorted lexicographically (UTF-8 byte order)
2. No insignificant whitespace
3. Strings UTF-8 encoded
4. Numbers normalized (no leading zeros, minimal decimal)
5. Booleans: `true`, `false` (lowercase)
6. Null: `null` (lowercase)
7. Arrays preserve order exactly

### A.2 Hash Construction

```
hash = BLAKE3( domain_prefix || canonical_bytes )
```

Where:
- `domain_prefix` is UTF-8 string ending with `:`
- `canonical_bytes` is JSON serialized per A.1

### A.3 Domain Prefixes

| Domain | Purpose |
|--------|---------|
| `ubl:event:` | Ledger Events |
| `ubl:intent:` | Intents |
| `ubl:pactum:` | Approvals |
| `ubl:permit:` | Execution tokens |
| `ubl:policy:` | Policy bundles |
| `ubl:artifact:` | External artifacts |
| `ubl:receipt:` | Execution results |

---

## Appendix B: Quick Reference

### B.1 Risk Levels

| Level | Approval | Examples |
|-------|----------|----------|
| L0 | None | Read, query |
| L1 | None | Draft, note |
| L2 | Audit | Restart safe service |
| L3 | Async human | Webhook, email |
| L4 | Sync passkey | Deploy, provision |
| L5 | Passkey + quorum | DB migration, key rotation |

### B.2 Attestation Levels

| Level | Requirements |
|-------|--------------|
| A0 | None |
| A1 | Software signature |
| A2 | Hardware TPM/SE |
| A3 | Third-party audit |

### B.3 Terminal Intent States

- COMPLETED
- FAILED
- EXPIRED
- REJECTED
- POLICY_DRIFTED

---

**End of Implementation Notes**

---

_Document ID: UBL-SPEC-001-IMPL_  
_Version: 1.0.1_  
_Status: NON-NORMATIVE_  
_Created: 2024-12-23_
