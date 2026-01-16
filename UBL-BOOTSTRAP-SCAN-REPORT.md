# UBL Repository Bootstrap Scan Report

**Generated**: 2024-12-23  
**Purpose**: Map existing code to UBL-SPEC-001-IMPL v1.0.1 requirements  
**Status**: Based on past conversation context (repo not directly accessible)

---

## 1. Repository Structure (Reconstructed)

Based on previous analysis, the UBL repository has this structure:

```
Universal-Business-Ledger/
├── package.json                    # TypeScript 5.3+, Node 18+
├── PHILOSOPHY.md                   # Foundational philosophy
├── ARCHITECTURE.md                 # System design
│
├── core/                           # ~29,000 lines
│   ├── index.ts                    # Main exports (1025 lines)
│   │
│   ├── shared/
│   │   └── types.ts                # EntityId, Timestamp, Hash, Duration (292 lines)
│   │
│   ├── schema/
│   │   ├── ledger.ts               # Event, Command, Party, Asset, Agreement, Role
│   │   └── workflow.ts             # Workflow definitions
│   │
│   ├── universal/
│   │   ├── primitives.ts           # Entity, Asset, Agreement, Role (559 lines)
│   │   ├── agreement-types.ts      # 10 built-in agreement types
│   │   └── agreement-hooks-processor.ts  # Hook handling
│   │
│   ├── store/
│   │   ├── postgres-event-store.ts # Event persistence (563 lines)
│   │   ├── postgres-schema.sql     # DB schema with triggers
│   │   └── workspace-projection.ts # Materialized views
│   │
│   ├── security/
│   │   └── authorization.ts        # ABAC implementation
│   │
│   ├── api/
│   │   ├── intent-api.ts           # Intent system (672 lines)
│   │   └── intent-handlers/
│   │       ├── workspace-intents.ts # Workspace operations (~770 lines)
│   │       ├── admin-intents.ts    # Admin operations (~430 lines)
│   │       └── agent-economy-intents.ts # Economy operations
│   │
│   ├── ops/                        # (LIKELY LOCATION FOR NEW PERMIT CODE)
│   │   └── types.ts                # Operational types (MAY EXIST)
│   │
│   └── sandbox/
│       └── git-adapters/           # Git operations (stub)
│
├── antenna/
│   ├── server.ts                   # HTTP/WS/SSE server (1032 lines)
│   └── admin.ts                    # Admin API (in-memory)
│
├── migrations/                     # DB migrations
├── tests/                          # Test files
├── docs/                           # Documentation
└── archived/                       # Old code (should be removed)
```

---

## 2. Existing Types/Interfaces to Reuse

### 2.1 From `core/shared/types.ts`
```typescript
// REUSE - These are canonical primitives
type EntityId = string;
type Timestamp = number;      // Unix seconds
type Hash = string;           // Hex-encoded
type Duration = number;       // Seconds
type Validity = { from: Timestamp; until?: Timestamp };
```

### 2.2 From `core/schema/ledger.ts`
```typescript
// REUSE - Event structure (needs extension for UBL-SPEC events)
interface Event {
  sequence_number: number;
  aggregate_type: string;
  aggregate_id: string;
  aggregate_version: number;
  event_type: string;
  payload: any;               // Should be AtomicObject
  timestamp: string;          // Should be number (Unix)
  actor: any;
  causation: any;
  realm_id: string;
  hash: string;               // SHA-256 (spec requires BLAKE3)
  previous_hash: string;
}
```

### 2.3 From `core/store/postgres-event-store.ts`
```typescript
// REUSE - Append-only patterns
// The store already enforces:
// - INSERT-only via triggers
// - Hash chain verification
// - Aggregate versioning
// - No UPDATE/DELETE

// BUT: Uses SHA-256, spec requires BLAKE3
// DECISION: Add BLAKE3 alongside, don't break existing
```

### 2.4 From Previous LogLine Work (Conversation History)
```typescript
// REUSE - Canonicalization from LogLineOS work
// File: lib/utils/canonical.ts (mentioned in past conversations)
function stableStringify(value: any): string;
function blake3Hex(input: string): string;
function atomicCanonicalPreimage(atomic: any): string;
```

---

## 3. Gap Analysis: What's Missing for UBL-SPEC-001-IMPL

### 3.1 CRITICAL GAPS

| Gap | Spec Requirement | Current State | Action |
|-----|------------------|---------------|--------|
| **BLAKE3 Hashing** | §4.3 | SHA-256 used | Add BLAKE3 module |
| **Domain Separation** | §4.4 | Not implemented | Add domain prefixes |
| **Four Canonical Events** | §5.4 | Custom event types | Add canonical event factory |
| **Office Model** | §6 | Roles exist but not Office concept | Add Office activation |
| **Pactum Structure** | §7.5 | Not implemented | Create Pactum module |
| **Permit Validation** | §1.4 IMPL | Not implemented | Create Permit validator |
| **Policy Pinning** | §13.4-A | Not implemented | Add policy_hash binding |
| **Runner** | §8 | Not implemented | Create Factory Runner |
| **Replay Protection** | §7.10 | Not implemented | Add permit registry |

### 3.2 PARTIAL IMPLEMENTATIONS

| Feature | Spec Requirement | Current State | Action |
|---------|------------------|---------------|--------|
| Event Store | Append-only | ✅ Implemented | Extend for BLAKE3 |
| Authorization | ABAC | ✅ Implemented | Align with Office model |
| Intent System | Intent handling | ✅ Implemented | Add policy_hash |
| Risk Levels | L0-L5 | Partial in code | Formalize classification |

### 3.3 EXISTING CODE TO LEVERAGE

| Component | Location | Reuse Strategy |
|-----------|----------|----------------|
| Event Store | `core/store/postgres-event-store.ts` | Extend, don't replace |
| Authorization | `core/security/authorization.ts` | Map to Office model |
| Intent Handlers | `core/api/intent-handlers/*` | Add risk/policy gates |
| Agreement Types | `core/universal/agreement-types.ts` | Reference for hooks |
| Types | `core/shared/types.ts` | Extend with new types |

---

## 4. Recommended File Locations for New Code

### 4.1 For TASK 1 (Factory Runner MVP)

```
factory/                            # NEW PACKAGE
├── runner/
│   ├── index.ts                   # Main export
│   ├── types.ts                   # CommandEnvelope, Receipt, etc.
│   ├── poller.ts                  # Pull-based command polling
│   ├── validator.ts               # Permit validation pipeline
│   ├── executor.ts                # Job execution
│   ├── allowlist.ts               # Job registry
│   └── README.md                  # Documentation
└── shared/
    └── permit-types.ts            # Shared permit interfaces
```

### 4.2 For Core Extensions

```
core/
├── ops/                           # Extend existing or create
│   ├── types.ts                   # Add: Permit, Pactum, Intent (UBL-SPEC)
│   ├── permit.ts                  # Permit creation/validation
│   ├── pactum.ts                  # Pactum creation/signing
│   └── policy.ts                  # Policy loading/pinning
│
├── crypto/                        # NEW
│   ├── canonicalize.ts            # Json✯Atomic canonicalization
│   ├── blake3.ts                  # BLAKE3 hashing with domains
│   └── signatures.ts              # Ed25519 signing
│
└── events/                        # NEW or extend schema/
    ├── canonical-events.ts        # Four canonical event types
    └── event-factory.ts           # Event construction
```

### 4.3 For Tests

```
tests/
├── runner/
│   ├── validator.test.ts          # Permit validation tests
│   ├── executor.test.ts           # Job execution tests
│   └── replay.test.ts             # Replay protection tests
│
├── crypto/
│   ├── canonicalize.test.ts       # Canonicalization tests
│   └── blake3.test.ts             # Hashing tests
│
└── integration/
    └── permit-flow.test.ts        # End-to-end permit flow
```

---

## 5. Risky Collisions to Avoid

### 5.1 Naming Conflicts

| Term | Existing Usage | Spec Usage | Resolution |
|------|----------------|------------|------------|
| `Event` | Generic event type | Four canonical types | Use `CanonicalEvent` or namespace |
| `Role` | Agreement-based role | Not in spec | Keep separate, different concept |
| `Permission` | ABAC permission | Office authority | Use `OfficeAuthority` |
| `hash` | SHA-256 field | BLAKE3 | Add `blake3_hash` field |

### 5.2 Schema Conflicts

```sql
-- EXISTING: events table uses SHA-256
-- SOLUTION: Add new column, don't replace
ALTER TABLE events ADD COLUMN blake3_hash TEXT;

-- EXISTING: No policy_hash column
-- SOLUTION: Add to relevant tables
ALTER TABLE intents ADD COLUMN policy_hash TEXT;
```

### 5.3 Deprecated/Archived Code

```
archived/                          # DELETE - causes confusion
__MACOSX/                          # DELETE - macOS cruft
node_modules/ (vendored)           # DELETE - use package manager
dist/                              # DELETE - rebuild
```

---

## 6. TASK 1 Patch Plan (Concrete)

### 6.1 Files to Create

1. **`core/crypto/canonicalize.ts`**
   - `stableStringify(value: any): string`
   - `canonicalize(obj: AtomicObject): Uint8Array`
   
2. **`core/crypto/blake3.ts`**
   - `hash(domain: string, data: Uint8Array): string`
   - `DOMAINS` enum with all prefixes

3. **`core/ops/permit-types.ts`** (or extend existing types.ts)
   - `Permit`, `Pactum`, `Intent` interfaces per IMPL Notes §2

4. **`factory/runner/types.ts`**
   - `CommandEnvelope`, `Receipt`, `FailureReason`

5. **`factory/runner/validator.ts`**
   - `validatePermit(cmd, permit, ctx): ValidationResult`
   - Pure function, no I/O

6. **`factory/runner/executor.ts`**
   - `execute(cmd, permit): Receipt`
   - Emits `exec.start` and `exec.finish`

7. **`factory/runner/poller.ts`**
   - `poll(cloudUrl): CommandEnvelope[]`
   - Pull-based, outbound only

8. **`factory/runner/allowlist.ts`**
   - `ALLOWED_JOBS: Map<string, JobHandler>`
   - Start with one safe job: `infra.noop`

9. **`factory/runner/index.ts`**
   - Main loop: poll → validate → execute → receipt

### 6.2 Files to Modify

1. **`package.json`**
   - Add `@noble/hashes` dependency (BLAKE3)
   - Add `factory:runner` script

2. **`core/shared/types.ts`** (minimal)
   - Add `PolicyHash`, `PermitHash` type aliases

3. **`core/store/postgres-schema.sql`** (optional)
   - Add `blake3_hash` column to events table

### 6.3 Files to NOT Touch (Yet)

- `core/store/postgres-event-store.ts` — Works, don't break it
- `antenna/server.ts` — Works, Runner is separate
- `core/api/intent-handlers/*` — TASK 5+ territory

---

## 7. Dependencies to Add

```json
{
  "dependencies": {
    "@noble/hashes": "^1.3.3"    // BLAKE3, Ed25519 (pure JS, audited)
  },
  "devDependencies": {
    // Existing vitest/jest should work
  }
}
```

**Why `@noble/hashes`**:
- Pure JavaScript (no native compilation)
- Audited cryptography
- Includes BLAKE3 and Ed25519
- Works in Node and browser
- No supply chain risk (single author, audited)

---

## 8. Validation Checklist for TASK 1 Completion

Before merging:

- [ ] `pnpm test` passes
- [ ] `pnpm factory:runner` starts without error
- [ ] Canonicalization is deterministic (same input → same hash)
- [ ] BLAKE3 uses correct domain prefixes
- [ ] Permit validation rejects invalid permits
- [ ] Replay protection blocks reused permits
- [ ] Unknown jobs are rejected
- [ ] Every execution produces `exec.finish`
- [ ] No secrets in logs
- [ ] No new `TODO` markers in source

---

## 9. Warnings

### 9.1 Don't Do This

- ❌ Don't replace SHA-256 entirely (breaks existing data)
- ❌ Don't modify existing event types
- ❌ Don't add npm dependencies without review
- ❌ Don't create new event types beyond the four canonical ones
- ❌ Don't auto-resolve conflicts in sync

### 9.2 Watch For

- ⚠️ Type collisions with existing `Event`, `Role`, `Permission`
- ⚠️ Timestamp format differences (ISO string vs Unix number)
- ⚠️ Hash format differences (SHA-256 vs BLAKE3)
- ⚠️ Existing tests that might break

---

## 10. Summary

**What exists and is reusable:**
- PostgreSQL event store with append-only enforcement
- ABAC authorization system
- Intent handling infrastructure
- Agreement types and hooks
- Basic canonicalization patterns

**What's missing:**
- BLAKE3 hashing with domain separation
- Four canonical event types
- Office/Provider model
- Pactum/Permit/Policy structures
- Runner (Factory) execution engine
- Replay protection

**Recommended approach:**
1. Create `core/crypto/` for hashing/canonicalization
2. Create `core/ops/` extensions for UBL-SPEC types
3. Create `factory/runner/` as new package
4. Add tests alongside each component
5. Don't break existing code — extend it

---

**This scan is based on conversation history context. Actual file paths and contents should be verified against the real repository before implementation.**
