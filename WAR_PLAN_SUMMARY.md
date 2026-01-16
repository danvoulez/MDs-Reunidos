# UBL WAR PLAN - EXECUTIVE SUMMARY
**Operation: Trust-First Surgical Cleanup**  
**Date: 2025-12-21**  
**Objective: Reduce to Core Trust Messenger (Oi → Ledger → Reply)**

---

## 🎯 MISSION

Transform UBL from a complex multi-feature system into a **minimal, bulletproof trust messenger** ready for soft opening.

**Core Principle:** If it's not required for trust, identity, ledger, or basic chat → HIBERNATE or DELETE.

---

## 📊 AUDIT RESULTS

### Repository Statistics
- **Total files:** 322 items
- **Trust-related matches:** 9,226 across 241 files
- **TODO/WIP markers:** 1,270 (mostly legitimate)
- **Dead code found:** 0 (clean codebase)

### File Distribution
```
KEEP:      ~120 files (37%)  - Core trust system
HIBERNATE: ~150 files (47%)  - Valuable but not critical
DELETE:    ~0 files (0%)     - Clean codebase
RENAME:    ~50 files (15%)   - Naming violations (deferred)
UNKNOWN:   ~2 files (1%)     - Requires review
```

---

## ✅ KEEP - The Crown Jewels (120 files)

**These are NON-NEGOTIABLE. If removed, UBL dies.**

### 1. Core Identity & Ledger
- `core/schema/ledger.ts` - Event schema, Party, Asset, Agreement, Role
- `core/store/event-store.ts` - Append-only ledger interface
- `core/store/postgres-event-store.ts` - PostgreSQL implementation
- `core/aggregates/` - State reconstruction from events

### 2. Security & Cryptography
- `core/security/signatures.ts` - Ed25519 digital signatures
- `core/security/hash-chain.ts` - Immutable chain verification
- `core/security/policies.ts` - Policy engine (L0-L5 risk matrix)
- `core/security/authentication.ts` - Identity verification
- `core/security/authorization.ts` - Permission checks

### 3. Policy & Enforcement
- `core/enforcement/invariants.ts` - System invariants
- `core/enforcement/anomaly-detection.ts` - Anomaly detection
- `core/enforcement/cartel-detection.ts` - Cartel detection

### 4. API & Realtime
- `core/api/` - Intent handling, realtime streams, HTTP server
- `antenna/` - API gateway, WebSocket, admin interface

### 5. Universal Primitives
- `core/universal/primitives.ts` - Entity, Agreement, Pactum
- `core/universal/agreement-types.ts` - Agreement schemas

### 6. Database & Persistence
- `core/db/` - Connection, migrations, validation
- `migrations/001_initial_schema.sql` - Initial schema

### 7. Configuration & Observability
- `core/config/` - Configuration management
- `core/observability/` - Logging, metrics, tracing
- `core/trajectory/` - Execution tracing

### 8. Agent Core (Minimal AI)
- `core/agent/` - Agent API, conversation handling
- `antenna/agent/` - Agent wiring

### 9. Essential Adapters
- `core/adapters/postgres.ts` - PostgreSQL adapter
- `sdk/postgres.ts` - PostgreSQL SDK

### 10. Testing Infrastructure
- `tests/helpers/` - Test utilities
- `tests/foundation/` - Core tests (event store, API, security)

**Validation Criteria:** Every KEEP file must satisfy at least one:
1. Required for identity (UBL ID)
2. Required for ledger append-only
3. Required for signature/verification
4. Required for policy enforcement (L0-L5)
5. Required for realtime (chat)
6. Required for minimal API (Oi → Reply)

---

## 💤 HIBERNATE - Archive for Later (150 files)

**These are valuable but increase cognitive complexity. Move to `/archived/` or feature-flag OFF.**

### Major Categories

#### 1. Simulation & Testing (30+ files)
- `core/simulation/` - Entire directory
- `scripts/run-simulation*.ts` - Simulation runners
- `tests/business/` - Most business logic tests

#### 2. Benchmarking & Achievements
- `core/benchmarking/` - Entire directory

#### 3. Advanced Economy (8 files)
- `core/economy/` - Circuit breaker, floating rates, macro bands, etc.
- **Exception:** Keep if needed for L4/L5 cost tracking

#### 4. Distributed Systems (4 files)
- `core/distributed/` - Sagas, cross-realm coordination
- `core/interop/` - Federated ledger, UIS protocol

#### 5. Advanced Governance (3 files)
- `core/governance/` - Monetary policy, quadratic funding, three-branch

#### 6. Consciousness & Perception (4 files)
- `core/consciousness/` - Consciousness continuity
- `core/cognition/` - Memory system
- `core/schema/consciousness.ts`, `core/schema/perception.ts`

#### 7. Workflows & Orchestration (8 files)
- `core/engine/` - Flow orchestrator, workflow engine
- `core/scheduling/` - Scheduler, locks, idempotency
- `workers/job-processor.ts`

#### 8. Sandbox & Execution (4+ files)
- `core/sandbox/` - Git adapters, runtimes, storage

#### 9. Search & Indexing (4 files)
- `core/search/` - Search engine, indexer

#### 10. Performance Optimization (7 files)
- `core/performance/` - Snapshots
- `core/store/` - Projection cache, event batcher, projections manager

#### 11. Non-Essential Adapters (15+ files)
- Anthropic, OpenAI, SendGrid, Slack, Stripe, Twilio
- GraphQL, gRPC, S3 adapters

#### 12. Advanced Operational (3 files)
- Data retention, export service, rate limiting

#### 13. Templates & Registries (2 files)
- `core/templates/` - Template registry

#### 14. Sessions (1 file)
- `core/sessions/session-manager.ts` - Review if needed

#### 15. Attachments (2 files)
- `core/attachments/` - Document handling

#### 16. Evolution & Versioning (2 files)
- `core/evolution/` - Version management

#### 17. Advanced Schema (2 files)
- `core/schema/agent-economy.ts`
- `core/schema/unilateral-obligations.ts`

#### 18. Advanced Documentation (15+ files)
- Economy docs, governance docs, whitepaper, etc.

#### 19. Setup Scripts (10+ files)
- Bootstrap scripts, daemon installers, warmup scripts

**Hibernation Strategy:**
1. Create `/archived/` directory
2. Move entire directories (preserve structure)
3. Add feature flags for code that stays but should be OFF
4. Document what was archived and why
5. Keep git history intact

**Reactivation Criteria:**
- Soft opening successful
- Trust messenger proven
- User demand demonstrated
- Resources available for maintenance

---

## 🗑️ DELETE - Dead Code (0 files)

**Analysis Result: CLEAN CODEBASE**

No obvious delete candidates found. The repository is well-maintained.

**Manual Review Needed:**
1. CLI duplicates: `db-reset.ts` vs `reset-db.ts`, `db-migrate.ts` vs `migrate.ts`
2. Fake implementations: `fake-llm-adapter.ts`, `fake-search-engine.ts`
3. Multiple bootstrap scripts: Consolidate to one canonical version
4. Scenario runners: v1 may be deletable if v2 exists

**Delete After HIBERNATE:**
- Empty directories
- Unused imports
- Tests for hibernated features
- Adapters for hibernated integrations

---

## 🏷️ RENAME - UBL Naming Convention (Deferred)

**Recommendation: DO NOT rename during initial cleanup.**

### Required Renames (When Ready)

#### SQL Tables
```sql
events          → ubl_events
entities        → ubl_entities
entries         → ubl_entries
streams         → ubl_streams
policy_rules    → ubl_policy_rules
roles           → ubl_roles
agreements      → ubl_agreements
parties         → ubl_parties
assets          → ubl_assets
wallets         → ubl_wallets
cost_events     → ubl_cost_events
```

#### Environment Variables
```
DATABASE_URL    → UBL_DATABASE_URL
API_PORT        → UBL_API_PORT
JWT_SECRET      → UBL_JWT_SECRET
```

**Impact:**
- ~50 table references to update
- ~200 query strings to update
- ~20 environment variables
- ~80 files affected
- 4-6 hours estimated
- MODERATE risk

**When to Rename:**
- After HIBERNATE complete
- After soft opening successful
- When preparing for public API release

---

## 🎖️ L0-L5 RISK MATRIX (Validated)

The policy engine in `core/security/policies.ts` implements the risk matrix:

| Risk | Action Type | Example | Pactum Required |
|------|-------------|---------|-----------------|
| **L0** | Read/chat | "Oi", read, scroll | Never |
| **L1** | Internal write | Draft, private note | Never |
| **L2** | Reversible | Schedule, move card | Optional |
| **L3** | External human | Email, webhook | Yes |
| **L4** | Infra/cost | Deploy, spend, quota | Always |
| **L5** | Sovereign | Keys, agents, policies | Always + guardian |

**Implementation Status:** ✅ COMPLETE

Policy engine evaluates ALL actions. Pactum appears only L3+.

---

## 📋 EXECUTION CHECKLIST

### Phase 1: Preparation (DONE)
- [x] Extract UBL-main 9.zip
- [x] Generate AUDIT_TREE.txt
- [x] Scan for trust-related code (9,226 matches)
- [x] Scan for dead code (none found)
- [x] Create KEEP.txt
- [x] Create HIBERNATE.txt
- [x] Create DELETE.txt
- [x] Create RENAME.txt
- [x] Create WAR_PLAN_SUMMARY.md

### Phase 2: Backup
- [ ] Create git branch: `ubl-war-pre-op`
- [ ] Tag current state: `v0.0.0-pre-war`
- [ ] Backup database (if exists)

### Phase 3: HIBERNATE Execution
- [ ] Create `/archived/` directory structure
- [ ] Move directories from HIBERNATE.txt to `/archived/`
- [ ] Update imports (remove references to hibernated code)
- [ ] Add feature flags for partially hibernated features
- [ ] Update documentation
- [ ] Test that KEEP files still work

### Phase 4: DELETE Execution (Minimal)
- [ ] Review manual candidates
- [ ] Delete confirmed dead code
- [ ] Run `ts-prune` to find unused exports
- [ ] Run `unimported` to find unused files

### Phase 5: Validation
- [ ] Run TypeScript compiler: `npm run build`
- [ ] Run core tests: `npm test tests/foundation/`
- [ ] Test API endpoints
- [ ] Test realtime WebSocket
- [ ] Test ledger append
- [ ] Test signature verification
- [ ] Test policy enforcement

### Phase 6: Documentation
- [ ] Update README.md
- [ ] Update ARCHITECTURE.md
- [ ] Create ARCHIVED.md (list of hibernated features)
- [ ] Update package.json dependencies (remove unused)

### Phase 7: Commit
- [ ] Commit changes: `git commit -m "UBL WAR: Reduce to core trust messenger"`
- [ ] Tag: `v0.1.0-trust-core`
- [ ] Push to remote

---

## 🎯 SUCCESS CRITERIA

The operation is successful when:

1. **Build passes:** `npm run build` completes without errors
2. **Core tests pass:** All foundation tests green
3. **API works:** Can send "Oi" and get response
4. **Ledger works:** Events append and verify
5. **Trust works:** Signatures validate, policies enforce
6. **Realtime works:** WebSocket connects and streams
7. **File count reduced:** From 322 to ~120 active files
8. **Cognitive load reduced:** Clear separation of core vs archived
9. **Documentation updated:** Clear what's active vs hibernated
10. **Git history preserved:** All changes tracked and reversible

---

## ⚠️ RISKS & MITIGATIONS

### Risk 1: Breaking Dependencies
**Mitigation:** TypeScript compiler will catch most issues. Test thoroughly.

### Risk 2: Lost Functionality
**Mitigation:** Everything goes to `/archived/`, nothing deleted permanently.

### Risk 3: Import Hell
**Mitigation:** Use IDE refactoring tools. Update imports systematically.

### Risk 4: Test Failures
**Mitigation:** Only run foundation tests. Business tests go to `/archived/`.

### Risk 5: Database Schema Issues
**Mitigation:** Don't rename tables yet. Defer to Phase 2.

---

## 📈 METRICS

### Before WAR
- Total files: 322
- Active features: ~50
- Cognitive complexity: HIGH
- Trust clarity: MEDIUM
- Soft opening ready: NO

### After WAR (Target)
- Total files: ~120 active + ~150 archived
- Active features: ~8 (core trust)
- Cognitive complexity: LOW
- Trust clarity: HIGH
- Soft opening ready: YES

---

## 🚀 NEXT STEPS

1. **Review this summary** with team/stakeholders
2. **Get approval** for HIBERNATE list
3. **Create backup branch** (`ubl-war-pre-op`)
4. **Execute HIBERNATE** (move to `/archived/`)
5. **Fix imports** and update references
6. **Test core functionality**
7. **Update documentation**
8. **Commit and tag** (`v0.1.0-trust-core`)

---

## 📞 DECISION POINTS

### Immediate Decisions Needed:
1. **Approve HIBERNATE list?** (150 files to archive)
2. **Keep economy features?** (For L4/L5 cost tracking)
3. **Keep sessions?** (For chat continuity)
4. **Keep attachments?** (For document handling)

### Deferred Decisions:
1. **Rename to ubl_* ?** (Recommend: defer to post-launch)
2. **Delete duplicates?** (Recommend: review after HIBERNATE)
3. **Consolidate bootstrap scripts?** (Recommend: low priority)

---

## 🎖️ PHILOSOPHY

> "Quem constrói confiança não parece esperto no começo.  
> Parece chato. Parece rígido. Parece obsessivo com detalhes 'bobos'.  
> E é exatamente por isso que funciona."

This operation embodies that philosophy. We're not building features. We're building **trust**.

---

**END OF WAR PLAN SUMMARY**

*Generated: 2025-12-21 02:37 UTC*  
*Status: READY FOR EXECUTION*  
*Approval Required: YES*
