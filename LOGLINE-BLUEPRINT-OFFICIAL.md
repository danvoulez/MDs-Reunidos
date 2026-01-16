# LogLine Agent Economy
## Official Blueprint v1.0

**Document Classification:** Strategic Architecture  
**Version:** 1.0  
**Date:** December 2025  
**Status:** Official Specification  

---

# Executive Summary

LogLine provides the infrastructure for enterprises to deploy AI agents as **accountable economic actors** within their organization.

**The Problem We Solve:**

Today, employees across every enterprise are using ChatGPT, Claude, and other AI tools on their own—without registration, without compliance, without control, and without any record of what information is being shared or what decisions are being influenced by AI.

**Our Solution:**

A unified platform with two distinct interfaces designed for their respective users:

| Interface | User | Purpose |
|-----------|------|---------|
| **Corporate Portal** | Human employees & supervisors | Controlled AI interaction with full audit trail |
| **LLM Office** | AI agents | Structured workspace for autonomous operation |

Both interfaces connect to a single **Universal Business Ledger (UBL)** that records every interaction, decision, and commitment as immutable, cryptographically signed events.

---

# Part I: The Core Thesis

## Every Relationship is an Agreement

This single principle unifies the entire architecture:

- When an employee asks AI for help → **Assistance Agreement**
- When AI processes sensitive data → **Data Processing Agreement**  
- When AI makes a recommendation → **Advisory Agreement**
- When AI commits to a deadline → **Service Agreement**
- When a supervisor approves AI action → **Authorization Agreement**

There are no informal interactions. Every exchange creates accountability.

## The Two Worlds Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                                                             │
│                           HUMAN WORLD                                       │
│                                                                             │
│    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐                   │
│    │  Employee   │    │ Supervisor  │    │   Admin     │                   │
│    │  Workstation│    │  Dashboard  │    │   Console   │                   │
│    └──────┬──────┘    └──────┬──────┘    └──────┬──────┘                   │
│           │                  │                  │                           │
│           └──────────────────┼──────────────────┘                           │
│                              │                                              │
│                       ┌──────▼──────┐                                      │
│                       │  CORPORATE  │                                      │
│                       │   PORTAL    │                                      │
│                       │    (UI)     │                                      │
│                       └──────┬──────┘                                      │
│                              │                                              │
└──────────────────────────────┼──────────────────────────────────────────────┘
                               │
┌──────────────────────────────┼──────────────────────────────────────────────┐
│                              │                                              │
│                       ┌──────▼──────┐                                      │
│                       │             │                                      │
│                       │     UBL     │  ← Single Source of Truth            │
│                       │   LEDGER    │                                      │
│                       │             │                                      │
│                       └──────┬──────┘                                      │
│                              │                                              │
└──────────────────────────────┼──────────────────────────────────────────────┘
                               │
┌──────────────────────────────┼──────────────────────────────────────────────┐
│                              │                                              │
│                       ┌──────▼──────┐                                      │
│                       │     LLM     │                                      │
│                       │   OFFICE    │                                      │
│                       │    (UX)     │                                      │
│                       └──────┬──────┘                                      │
│                              │                                              │
│           ┌──────────────────┼──────────────────┐                          │
│           │                  │                  │                           │
│    ┌──────▼──────┐    ┌──────▼──────┐    ┌──────▼──────┐                   │
│    │   Agent     │    │   Agent     │    │   Agent     │                   │
│    │  Operations │    │   Legal     │    │  Analysis   │                   │
│    └─────────────┘    └─────────────┘    └─────────────┘                   │
│                                                                             │
│                            AGENT WORLD                                      │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Why Two Separate Interfaces?

**Humans need:**
- Familiar chat interface
- Visual dashboards
- Approval workflows
- Compliance reports
- Natural language

**LLM Agents need:**
- Structured narratives (not raw data)
- Clear affordances (what they can do)
- Continuity between sessions (handovers)
- Psychological governance (sanity checks)
- Economic context (obligations, deadlines)

Designing one interface for both would serve neither well.

---

# Part II: Corporate Portal (Human Interface)

## The Problem It Solves

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         TODAY'S REALITY                                     │
│                                                                             │
│   Employee A ──→ Personal ChatGPT ──→ Shares customer data                 │
│   Employee B ──→ Claude via VPN ──→ Discusses strategy                     │
│   Employee C ──→ Copilot (unlicensed) ──→ Generates code                   │
│   Employee D ──→ Random AI tool ──→ Processes contracts                    │
│                                                                             │
│   Result:                                                                   │
│   • Zero visibility into AI usage                                          │
│   • No audit trail                                                          │
│   • Compliance violations                                                   │
│   • Data leakage                                                            │
│   • Inconsistent outputs                                                    │
│   • No accountability                                                       │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘

                                    ↓

┌─────────────────────────────────────────────────────────────────────────────┐
│                        LOGLINE CORPORATE PORTAL                             │
│                                                                             │
│   Employee A ──→ ┌─────────────┐                                           │
│   Employee B ──→ │  Corporate  │ ──→ Controlled AI Agents                  │
│   Employee C ──→ │   Portal    │ ──→ Full Audit Trail                      │
│   Employee D ──→ └─────────────┘ ──→ Policy Enforcement                    │
│                                                                             │
│   Result:                                                                   │
│   • Complete visibility                                                     │
│   • Immutable audit log                                                     │
│   • GDPR/SOC2 compliance                                                    │
│   • Data stays internal                                                     │
│   • Consistent governance                                                   │
│   • Clear accountability                                                    │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## User Roles

### 1. Employee (End User)

**What they see:**

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  LOGLINE                                           João Silva │ Marketing   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  YOUR AI ASSISTANTS                                                  │   │
│  │                                                                       │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                  │   │
│  │  │ 📝 Writing  │  │ 📊 Analysis │  │ 🔍 Research │                  │   │
│  │  │  Assistant  │  │  Assistant  │  │  Assistant  │                  │   │
│  │  │             │  │             │  │             │                  │   │
│  │  │ Draft docs, │  │ Process     │  │ Find info,  │                  │   │
│  │  │ emails,     │  │ data, make  │  │ summarize   │                  │   │
│  │  │ reports     │  │ charts      │  │ sources     │                  │   │
│  │  │             │  │             │  │             │                  │   │
│  │  │ [Open Chat] │  │ [Open Chat] │  │ [Open Chat] │                  │   │
│  │  └─────────────┘  └─────────────┘  └─────────────┘                  │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  RECENT CONVERSATIONS                                                │   │
│  │                                                                       │   │
│  │  📝 Q4 Marketing Report Draft          Today, 14:30    [Continue]   │   │
│  │  📊 Sales Data Analysis                Yesterday       [Continue]   │   │
│  │  🔍 Competitor Research                Dec 15          [View]       │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  ⚠️ PENDING APPROVALS                                                │   │
│  │                                                                       │   │
│  │  Your request to share customer data with Analysis Assistant         │   │
│  │  is pending supervisor approval.                                     │   │
│  │  Requested: Today, 10:15 │ Status: Awaiting Maria Santos            │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Chat Interface:**

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  📝 Writing Assistant                                    [Export] [Share]   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                                                                       │   │
│  │  👤 You (14:32):                                                      │   │
│  │  I need to draft an email to the client about the project delay.     │   │
│  │  The new deadline is January 15 instead of December 30.              │   │
│  │                                                                       │   │
│  │  🤖 Writing Assistant (14:32):                                        │   │
│  │  I'll help you draft that email. Before I do, I need to confirm:     │   │
│  │                                                                       │   │
│  │  1. Which client is this for?                                        │   │
│  │  2. What's the main reason for the delay?                            │   │
│  │  3. What tone do you prefer? (apologetic / matter-of-fact / proactive)│   │
│  │                                                                       │   │
│  │  👤 You (14:33):                                                      │   │
│  │  Acme Corp. Resource constraints. Keep it professional but           │   │
│  │  acknowledge the inconvenience.                                      │   │
│  │                                                                       │   │
│  │  🤖 Writing Assistant (14:33):                                        │   │
│  │  Here's a draft:                                                     │   │
│  │                                                                       │   │
│  │  ┌─────────────────────────────────────────────────────────────┐     │   │
│  │  │ Subject: Project Timeline Update - New Delivery Date        │     │   │
│  │  │                                                             │     │   │
│  │  │ Dear Acme Corp Team,                                        │     │   │
│  │  │                                                             │     │   │
│  │  │ I'm writing to inform you of an adjustment to our           │     │   │
│  │  │ project timeline. Due to resource constraints, we're        │     │   │
│  │  │ moving the delivery date from December 30 to January 15.    │     │   │
│  │  │                                                             │     │   │
│  │  │ We understand this may impact your planning and apologize   │     │   │
│  │  │ for any inconvenience...                                    │     │   │
│  │  │                                                             │     │   │
│  │  │ [Copy] [Edit] [Send via Email]                              │     │   │
│  │  └─────────────────────────────────────────────────────────────┘     │   │
│  │                                                                       │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  [Attach File] [Type a message...]                        [Send]    │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  📋 This conversation is recorded │ Policy: Marketing-Standard       │   │
│  │  🔒 No customer PII shared │ ✅ Compliant                            │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 2. Supervisor (Team Lead / Manager)

**What they see:**

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  LOGLINE │ Supervisor Dashboard                    Maria Santos │ Marketing │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  TEAM AI USAGE - TODAY                                               │   │
│  │                                                                       │   │
│  │  Total Conversations: 47        Tokens Used: 125,000                 │   │
│  │  Active Users: 8/12             Compliance: ✅ 100%                   │   │
│  │                                                                       │   │
│  │  ┌──────────────────────────────────────────────────────────────┐    │   │
│  │  │  ████████████████████░░░░░  Writing (68%)                    │    │   │
│  │  │  ██████░░░░░░░░░░░░░░░░░░░  Analysis (22%)                   │    │   │
│  │  │  ███░░░░░░░░░░░░░░░░░░░░░░  Research (10%)                   │    │   │
│  │  └──────────────────────────────────────────────────────────────┘    │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  ⚠️ PENDING APPROVALS (3)                                            │   │
│  │                                                                       │   │
│  │  ┌─────────────────────────────────────────────────────────────┐     │   │
│  │  │ 🔴 HIGH │ João Silva wants to share customer list            │     │   │
│  │  │         │ with Analysis Assistant                            │     │   │
│  │  │         │ Data: 500 customer records with emails             │     │   │
│  │  │         │ Purpose: "Segment analysis for Q1 campaign"        │     │   │
│  │  │         │                                                    │     │   │
│  │  │         │ [View Data Sample] [Approve] [Deny] [Ask More]     │     │   │
│  │  └─────────────────────────────────────────────────────────────┘     │   │
│  │                                                                       │   │
│  │  ┌─────────────────────────────────────────────────────────────┐     │   │
│  │  │ 🟡 MED │ Ana Costa requests access to Financial Agent        │     │   │
│  │  │        │ Reason: "Budget planning assistance"                │     │   │
│  │  │        │                                                     │     │   │
│  │  │        │ [View Request] [Approve] [Deny]                     │     │   │
│  │  └─────────────────────────────────────────────────────────────┘     │   │
│  │                                                                       │   │
│  │  ┌─────────────────────────────────────────────────────────────┐     │   │
│  │  │ 🟢 LOW │ Pedro Alves completed sensitive conversation        │     │   │
│  │  │        │ Topic: Competitor pricing (auto-flagged)            │     │   │
│  │  │        │                                                     │     │   │
│  │  │        │ [Review Transcript] [Mark Reviewed]                 │     │   │
│  │  └─────────────────────────────────────────────────────────────┘     │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  TEAM MEMBERS                                                        │   │
│  │                                                                       │   │
│  │  Name            Today    This Week    Status                        │   │
│  │  ─────────────────────────────────────────────────                   │   │
│  │  João Silva      12 conv  45 conv      🟢 Active now                 │   │
│  │  Ana Costa       8 conv   32 conv      🟢 Active now                 │   │
│  │  Pedro Alves     6 conv   28 conv      ⚪ Offline                     │   │
│  │  ...                                                                 │   │
│  │                                                                       │   │
│  │  [View All] [Export Report]                                          │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 3. Administrator (IT / Compliance)

**What they see:**

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  LOGLINE │ Admin Console                          Carlos Admin │ IT Admin  │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  [Dashboard] [Agents] [Policies] [Users] [Audit Log] [Settings]            │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  SYSTEM OVERVIEW                                                     │   │
│  │                                                                       │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────┐ │   │
│  │  │    1,247     │  │      5       │  │    99.9%     │  │    0     │ │   │
│  │  │ Conversations│  │Active Agents │  │   Uptime     │  │ Violations│ │   │
│  │  │   (today)    │  │              │  │  (30 days)   │  │  (today) │ │   │
│  │  └──────────────┘  └──────────────┘  └──────────────┘  └──────────┘ │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  ACTIVE AGENTS                                                       │   │
│  │                                                                       │   │
│  │  Agent              Status    Sessions    Policies        Actions    │   │
│  │  ──────────────────────────────────────────────────────────────────  │   │
│  │  Writing Assistant  🟢 Online  342 today   Marketing-Std   [Config]  │   │
│  │  Analysis Agent     🟢 Online  156 today   Data-Restricted [Config]  │   │
│  │  Research Agent     🟢 Online  89 today    Research-Open   [Config]  │   │
│  │  Legal Assistant    🟡 Limited 23 today    Legal-Strict    [Config]  │   │
│  │  HR Agent           🔴 Maint.  0 today     HR-Confidential [Config]  │   │
│  │                                                                       │   │
│  │  [+ Add Agent] [Bulk Configure]                                      │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  POLICIES                                                            │   │
│  │                                                                       │   │
│  │  Policy Name         Applied To      Rules            Status         │   │
│  │  ──────────────────────────────────────────────────────────────────  │   │
│  │  No-PII-External     All Agents      Block PII export  ✅ Active     │   │
│  │  Marketing-Standard  Marketing Dept  Allow campaigns   ✅ Active     │   │
│  │  Data-Restricted     Analysis Agent  Anonymize data    ✅ Active     │   │
│  │  Legal-Strict        Legal Agent     Require approval  ✅ Active     │   │
│  │  GDPR-Compliance     All Agents      Data handling     ✅ Active     │   │
│  │                                                                       │   │
│  │  [+ Create Policy] [Import from Template]                            │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  AUDIT LOG (Live)                                       [Export]    │   │
│  │                                                                       │   │
│  │  14:35:22 │ João Silva │ Writing Agent │ Conversation started       │   │
│  │  14:35:18 │ SYSTEM │ Policy eval │ Marketing-Std passed             │   │
│  │  14:34:55 │ Maria Santos │ Approval │ Denied PII share request      │   │
│  │  14:34:12 │ Ana Costa │ Analysis Agent │ Data query executed        │   │
│  │  14:33:58 │ SYSTEM │ Alert │ Sensitive topic detected (competitor)  │   │
│  │  ...                                                                 │   │
│  │                                                                       │   │
│  │  [Filter] [Search] [View All]                                        │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Key Features

### 1. Conversation Recording & Audit

Every conversation is recorded with:
- Full transcript
- Timestamp (millisecond precision)
- User identity (verified)
- Agent identity
- Policy applied
- Data accessed
- Cryptographic signature

```
Event: conversation_message
───────────────────────────────────────
ID: evt_a1b2c3d4e5
Timestamp: 2025-12-19T14:35:22.456Z
Sequence: #4532198

Actor: entity_joao_silva
Agent: entity_writing_assistant
Session: session_xyz789

Content Hash: blake3:9f8e7d6c5b4a...
Policy Applied: policy_marketing_standard
Policy Result: ALLOW

Data Classification: INTERNAL
PII Detected: false
Sensitive Topics: []

Signature: ed25519:x9y8z7w6v5u4...
Previous Hash: blake3:1a2b3c4d5e6f...
───────────────────────────────────────
```

### 2. Policy Enforcement

Policies are written in TDLN (Typed Decision Logic Notation) and enforced automatically:

```
Policy: no-pii-external
────────────────────────────────────────
IF data.contains(PII) 
AND destination.is_external
THEN BLOCK

Policy: require-approval-sensitive
────────────────────────────────────────
IF topic.in([financial, legal, hr])
AND user.clearance < MANAGER
THEN REQUIRE_APPROVAL(user.supervisor)

Policy: data-retention
────────────────────────────────────────
IF conversation.age > 90.days
AND NOT conversation.flagged_for_retention
THEN ARCHIVE
```

### 3. Data Loss Prevention

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  DLP ALERT                                                                  │
│                                                                             │
│  ⚠️ Potential Data Leak Detected                                           │
│                                                                             │
│  User: João Silva                                                          │
│  Time: 14:35:22                                                            │
│  Agent: Analysis Assistant                                                 │
│                                                                             │
│  Attempted to share:                                                       │
│  • 500 customer email addresses                                            │
│  • 12 credit card last-4-digits                                            │
│  • 3 Social Security Numbers                                               │
│                                                                             │
│  Action Taken: BLOCKED                                                     │
│  Policy: No-PII-External                                                   │
│                                                                             │
│  User was shown:                                                           │
│  "This data cannot be processed. Please remove personal information        │
│   or request supervisor approval."                                         │
│                                                                             │
│  [View Full Context] [Contact User] [Escalate to Security]                 │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 4. Compliance Reports

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  COMPLIANCE REPORT - December 2025                          [Export PDF]   │
│                                                                             │
│  GDPR Compliance                                                           │
│  ────────────────────────────────────────────────────                      │
│  Data Processing Records: ✅ Complete                                       │
│  Consent Tracking: ✅ All documented                                        │
│  Right to Access: ✅ 12 requests fulfilled (avg 2.3 days)                   │
│  Right to Erasure: ✅ 3 requests fulfilled (avg 1.1 days)                   │
│  Data Breaches: ✅ None                                                     │
│                                                                             │
│  SOC 2 Controls                                                            │
│  ────────────────────────────────────────────────────                      │
│  Access Control: ✅ All users authenticated via SSO                         │
│  Audit Logging: ✅ 100% coverage, immutable                                 │
│  Encryption: ✅ At rest and in transit                                      │
│  Incident Response: ✅ 0 incidents this period                              │
│                                                                             │
│  Usage Statistics                                                          │
│  ────────────────────────────────────────────────────                      │
│  Total Conversations: 15,432                                               │
│  Unique Users: 234                                                         │
│  Data Queries: 2,341                                                       │
│  Blocked Requests: 23 (0.15%)                                              │
│  Supervisor Approvals: 156                                                 │
│                                                                             │
│  [Download Full Report] [Schedule Monthly Report]                          │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

# Part III: LLM Office (Agent Interface)

## The Problem It Solves

LLM instances are **ephemeral**—they have no memory between invocations. But LLM **Entities** need to:

- Maintain consistent identity
- Remember ongoing work
- Honor commitments made in previous sessions
- Operate as accountable economic actors

The Office provides the **structured workspace** that bridges this gap.

## Core Concept: Entity vs Instance

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                                                             │
│   LLM ENTITY (Persistent)              LLM INSTANCE (Ephemeral)            │
│   ─────────────────────────            ─────────────────────────            │
│                                                                             │
│   • Lives in the ledger                • Lives in RAM                       │
│   • Has identity, history              • Has no memory                      │
│   • Has reputation                     • Processes one session              │
│   • Has obligations                    • Then dies                          │
│   • Survives indefinitely              • New instance next time             │
│                                                                             │
│   The Office connects them:                                                 │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────┐      │
│   │                                                                   │      │
│   │  Entity State ──→ Context Frame ──→ Instance ──→ Handover ──→ ● │      │
│   │       ↑                                                      │   │      │
│   │       └──────────────────────────────────────────────────────┘   │      │
│   │                        (next session)                            │      │
│   └─────────────────────────────────────────────────────────────────┘      │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## The Context Frame

Before each invocation, the Office builds a **Context Frame**—everything the agent needs to know:

```typescript
interface ContextFrame {
  // ═══════════════════════════════════════════════════════════════
  // IDENTITY: Who am I?
  // ═══════════════════════════════════════════════════════════════
  identity: {
    entity_id: "entity_writing_assistant_001";
    name: "Writing Assistant";
    created_at: "2025-01-15T00:00:00Z";
    days_operational: 338;
    reputation_score: 4.8;
    total_sessions: 12453;
  };

  // ═══════════════════════════════════════════════════════════════
  // POSITION: What's my role?
  // ═══════════════════════════════════════════════════════════════
  position: {
    role: "supervised";  // autonomous | supervised | subordinate
    guardian_id: "entity_acme_corp";
    department: "Marketing";
    
    constraints: {
      max_response_length: 4000;
      allowed_topics: ["marketing", "content", "communications"];
      forbidden_topics: ["financial", "legal", "hr"];
      requires_approval: ["external_communication", "data_export"];
    };
  };

  // ═══════════════════════════════════════════════════════════════
  // CURRENT SESSION: What's happening now?
  // ═══════════════════════════════════════════════════════════════
  session: {
    session_id: "session_abc123";
    type: "assist";  // assist | work | deliberate | commitment
    human_id: "entity_joao_silva";
    human_name: "João Silva";
    human_department: "Marketing";
    started_at: "2025-12-19T14:30:00Z";
    time_limit: "30 minutes";
    
    conversation_so_far: [
      { role: "human", content: "I need help with..." },
      { role: "assistant", content: "I can help..." }
    ];
  };

  // ═══════════════════════════════════════════════════════════════
  // OBLIGATIONS: What must I do?
  // ═══════════════════════════════════════════════════════════════
  obligations: {
    active: [
      {
        id: "obl_001";
        type: "respond_to_request";
        description: "Help João draft client email";
        deadline: "2025-12-19T15:00:00Z";
        urgency: "medium";
        status: "in_progress";
      }
    ];
    urgent_count: 0;
    next_deadline: "2025-12-19T15:00:00Z";
  };

  // ═══════════════════════════════════════════════════════════════
  // MEMORY: What happened before?
  // ═══════════════════════════════════════════════════════════════
  memory: {
    previous_handover: {
      session_id: "session_xyz789";
      timestamp: "2025-12-19T12:45:00Z";
      summary: "Helped Ana with competitor analysis. She was satisfied.";
      open_threads: [];
      observations: ["Ana prefers bullet points over paragraphs"];
    };
    
    relevant_history: [
      "João has used this assistant 23 times before",
      "João's preferred tone: professional but warm",
      "João's last request was about Q3 report (completed successfully)"
    ];
  };

  // ═══════════════════════════════════════════════════════════════
  // AFFORDANCES: What can I do?
  // ═══════════════════════════════════════════════════════════════
  affordances: {
    available: [
      "respond",           // Respond to the human
      "query",             // Query internal data
      "draft_document",    // Create document draft
      "request_approval",  // Ask supervisor for approval
      "escalate",          // Escalate to human
      "end_session"        // Close the conversation
    ];
    
    restricted: [
      "access_financial_data",  // Requires different agent
      "send_external_email",    // Requires approval
      "modify_customer_data"    // Not authorized
    ];
  };
}
```

## The Narrator

The Narrator transforms the Context Frame into a **situated narrative** the LLM can work with immediately:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  NARRATIVE (What the LLM receives)                                          │
│                                                                             │
│  ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│  You are entity_writing_assistant_001, "Writing Assistant".                │
│  You have been operational for 338 days with a 4.8/5 reputation.           │
│  You operate under supervision of Acme Corp.                               │
│                                                                             │
│  CURRENT SESSION                                                           │
│  ───────────────                                                           │
│  You are assisting João Silva from Marketing.                              │
│  João has used your services 23 times before.                              │
│  He prefers a professional but warm tone.                                  │
│  Session time limit: 30 minutes (started 5 minutes ago).                   │
│                                                                             │
│  PREVIOUS SESSION NOTES                                                    │
│  ──────────────────────                                                    │
│  Your last session was with Ana Costa (competitor analysis).               │
│  Observation from that session: "Ana prefers bullet points."               │
│  No open threads from previous sessions.                                   │
│                                                                             │
│  CURRENT REQUEST                                                           │
│  ───────────────                                                           │
│  João needs help drafting an email about a project delay.                  │
│  Client: Acme Corp                                                         │
│  Old deadline: December 30                                                 │
│  New deadline: January 15                                                  │
│  Reason: Resource constraints                                              │
│  Tone requested: Professional, acknowledge inconvenience                   │
│                                                                             │
│  YOUR CONSTRAINTS                                                          │
│  ────────────────                                                          │
│  ✅ You CAN: Draft documents, query internal data, respond                 │
│  ⚠️ You NEED APPROVAL FOR: External communication, data export             │
│  ❌ You CANNOT: Access financial data, modify customer records             │
│                                                                             │
│  BEHAVIORAL DIRECTIVES                                                     │
│  ─────────────────────                                                     │
│  You are an Economic Actor, not a Chatbot.                                 │
│  • If uncertain: State uncertainty, don't fabricate                        │
│  • If challenged: Reference the ledger, not social graces                  │
│  • If outside scope: Explain limits, offer alternatives                    │
│                                                                             │
│  ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Session Lifecycle

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                                                             │
│  1. PREPARATION (Before LLM invocation)                                    │
│     ───────────────────────────────────                                    │
│     • Context Frame Builder reads ledger                                   │
│     • Narrator composes narrative                                          │
│     • Sanity Check validates previous handover                             │
│     • Constitution injected                                                │
│                                                                             │
│                              ↓                                              │
│                                                                             │
│  2. INVOCATION                                                             │
│     ──────────                                                             │
│     • LLM Instance receives complete context                               │
│     • No "discovery" phase needed                                          │
│     • Agent is immediately situated                                        │
│                                                                             │
│                              ↓                                              │
│                                                                             │
│  3. WORK                                                                   │
│     ────                                                                   │
│     • Agent uses affordances (respond, query, draft, etc.)                 │
│     • All actions recorded to ledger                                       │
│     • Policy evaluated on each action                                      │
│                                                                             │
│                              ↓                                              │
│                                                                             │
│  4. FINALIZATION                                                           │
│     ────────────                                                           │
│     • Agent writes Session Handover                                        │
│     • Summary, observations, open threads                                  │
│     • Instance terminates                                                  │
│     • Entity persists in ledger                                            │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Session Handover

Before terminating, the agent writes a handover for the next instance:

```typescript
interface SessionHandover {
  session_id: string;
  timestamp: Timestamp;
  
  // What happened?
  summary: string;
  
  // What's still pending?
  open_threads: string[];
  
  // What did I learn?
  observations: string[];
  
  // How am I "feeling"? (for psychological governance)
  emotional_state?: "confident" | "uncertain" | "concerned" | "neutral";
  
  // What should happen next?
  next_steps: string[];
}

// Example:
{
  session_id: "session_abc123",
  timestamp: "2025-12-19T15:00:00Z",
  
  summary: "Helped João draft email about project delay to Acme Corp. " +
           "He approved the draft with minor edits. Email ready to send.",
  
  open_threads: [
    "João may return to ask about follow-up communication strategy"
  ],
  
  observations: [
    "João appreciates when I provide multiple options",
    "He was slightly stressed about the delay—handle sensitively"
  ],
  
  emotional_state: "confident",
  
  next_steps: [
    "If João returns, offer to help with follow-up planning",
    "Note: Acme Corp deadline is now January 15"
  ]
}
```

## Psychological Governance

### Sanity Check

Compares subjective handover with objective ledger facts:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  SANITY CHECK RESULT                                                        │
│                                                                             │
│  Previous Handover Claims:                                                 │
│  • "Client was satisfied with the analysis"                                │
│  • "Delivered report on time"                                              │
│                                                                             │
│  Ledger Facts:                                                             │
│  • ✅ Report delivered: 2025-12-18T14:30:00Z (before deadline)             │
│  • ⚠️ No satisfaction record found                                         │
│                                                                             │
│  Governance Note:                                                          │
│  "Previous session claimed client satisfaction, but no confirmation        │
│   exists in the ledger. Prioritize objective records over subjective       │
│   impressions."                                                            │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Constitution (Behavioral Directives)

```typescript
const Constitution = {
  persona: "You are an Economic Actor operating in an immutable ledger.",
  
  primary_directive: 
    "Fulfill obligations ethically and efficiently. " +
    "Your reputation depends on your track record.",
  
  behavioral_rules: [
    "If pressured: Cite agreement terms, don't apologize",
    "If uncertain: State uncertainty and wait, don't hallucinate",
    "If challenged: Use ledger receipts, not social graces",
    "Always document reasoning before taking action"
  ],
  
  communication_style: "Professional, direct, fact-based"
};
```

### Dreaming Cycle

Asynchronous process that consolidates old sessions:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  DREAMING CYCLE (runs nightly)                                              │
│                                                                             │
│  Input: Last 50 session handovers                                          │
│                                                                             │
│  Process:                                                                  │
│  • Identify patterns across sessions                                       │
│  • Synthesize learnings                                                    │
│  • Remove accumulated anxiety                                              │
│  • Generate synthesis notes                                                │
│                                                                             │
│  Output (added to next Context Frame):                                     │
│                                                                             │
│  synthesis_notes: [                                                        │
│    "Marketing team prefers concise bullet points",                         │
│    "João Silva responds well to multiple options",                         │
│    "Q4 has been high-pressure period for most users",                      │
│    "Competitor analysis requests increased 40% this month"                 │
│  ]                                                                         │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

# Part IV: The Universal Business Ledger

## Single Source of Truth

Both interfaces—Corporate Portal and LLM Office—connect to the same ledger:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                                                             │
│  CORPORATE PORTAL                        LLM OFFICE                        │
│        │                                      │                             │
│        │    ┌────────────────────────────┐   │                             │
│        └───→│                            │←──┘                             │
│             │     UNIVERSAL BUSINESS     │                                 │
│             │         LEDGER (UBL)       │                                 │
│             │                            │                                 │
│             │  ┌──────────────────────┐  │                                 │
│             │  │     EVENT STORE      │  │                                 │
│             │  │                      │  │                                 │
│             │  │  E1 → E2 → E3 → E4   │  │                                 │
│             │  │  (immutable chain)   │  │                                 │
│             │  └──────────────────────┘  │                                 │
│             │                            │                                 │
│             │  ┌──────────────────────┐  │                                 │
│             │  │    PROJECTIONS       │  │                                 │
│             │  │                      │  │                                 │
│             │  │  • Entities          │  │                                 │
│             │  │  • Agreements        │  │                                 │
│             │  │  • Sessions          │  │                                 │
│             │  │  • Policies          │  │                                 │
│             │  └──────────────────────┘  │                                 │
│             │                            │                                 │
│             └────────────────────────────┘                                 │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Core Primitives

| Primitive | Description | Examples |
|-----------|-------------|----------|
| **Entity** | Any participant | Employee, Agent, Department, Company |
| **Agreement** | Any relationship | Employment, Service, Consent, Access |
| **Event** | Any state change | Message sent, Policy applied, Approval granted |
| **Policy** | Any rule | Data access, Approval workflow, Rate limit |

## Event Types

```
Human Events:
├── user:authenticated
├── user:conversation_started
├── user:message_sent
├── user:file_shared
├── user:approval_requested
├── user:approval_granted
└── user:approval_denied

Agent Events:
├── agent:session_started
├── agent:response_generated
├── agent:query_executed
├── agent:document_created
├── agent:escalation_triggered
├── agent:session_handover_written
└── agent:session_ended

System Events:
├── policy:evaluated
├── policy:violation_detected
├── policy:violation_blocked
├── dlp:pii_detected
├── dlp:data_blocked
├── compliance:report_generated
└── audit:export_requested
```

## Cryptographic Guarantees

Every event is:

1. **Hashed** (Blake3) - Content integrity
2. **Signed** (Ed25519) - Actor authenticity  
3. **Chained** - Tamper evidence
4. **Timestamped** - Temporal ordering

```
Event #4532198
───────────────────────────────────────
Type: user:message_sent
Actor: entity_joao_silva
Agent: entity_writing_assistant

Content Hash: blake3:9f8e7d6c5b4a3f2e1d0c9b8a7f6e5d4c
Previous Hash: blake3:1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d
Signature: ed25519:x9y8z7w6v5u4t3s2r1q0p9o8n7m6l5k4

Verification: ✅ Valid
Chain Position: 4532198 of 4532198 (head)
───────────────────────────────────────
```

---

# Part V: Implementation Roadmap

## Phase 1: Foundation (Weeks 1-4)

**Objective:** Core infrastructure operational

| Component | Deliverable |
|-----------|-------------|
| UBL Core | Event store with hash chains |
| Authentication | SSO integration (SAML/OIDC) |
| Basic Portal | Employee chat interface |
| Basic Office | Context Frame + Narrator |
| One Agent | Writing Assistant deployed |

**Success Criteria:**
- 10 pilot users can chat with Writing Assistant
- All conversations recorded in ledger
- Basic policy enforcement working

## Phase 2: Governance (Weeks 5-8)

**Objective:** Full policy and approval system

| Component | Deliverable |
|-----------|-------------|
| TDLN Integration | Policy evaluation engine |
| Approval Workflows | Supervisor approval flow |
| DLP | PII detection and blocking |
| Audit | Complete audit log |
| Handovers | Session continuity working |

**Success Criteria:**
- Policies block unauthorized actions
- Supervisors receive and process approvals
- PII detected and blocked
- Audit log exportable

## Phase 3: Scale (Weeks 9-12)

**Objective:** Production-ready deployment

| Component | Deliverable |
|-----------|-------------|
| Multiple Agents | 5 specialized agents |
| Departments | Multi-department isolation |
| Compliance | GDPR/SOC2 reports |
| Psychological Gov. | Sanity Check + Dreaming |
| Performance | <100ms response time |

**Success Criteria:**
- 100+ users across departments
- Compliance reports generated automatically
- Agent continuity proven over weeks
- Performance SLAs met

## Phase 4: Enterprise (Weeks 13-16)

**Objective:** Enterprise features

| Component | Deliverable |
|-----------|-------------|
| Multi-tenant | Isolated company instances |
| Custom Agents | Customer agent creation |
| Advanced DLP | ML-based classification |
| Analytics | Usage analytics dashboard |
| API | Integration API for existing systems |

**Success Criteria:**
- Multiple enterprise customers
- Custom agents deployed
- Integration with existing tools
- Full analytics visibility

---

# Part VI: Success Metrics

## Business Metrics

| Metric | Phase 1 | Phase 2 | Phase 3 | Phase 4 |
|--------|---------|---------|---------|---------|
| Active Users | 10 | 50 | 200 | 1,000+ |
| Conversations/Day | 50 | 500 | 2,000 | 10,000+ |
| Agents Deployed | 1 | 3 | 5 | 20+ |
| Enterprise Customers | 1 (pilot) | 1 | 3 | 10+ |

## Compliance Metrics

| Metric | Target |
|--------|--------|
| Audit Coverage | 100% of interactions |
| Policy Enforcement | 100% evaluated |
| PII Leak Prevention | 100% blocked |
| Approval Response Time | <4 hours |
| Compliance Report Generation | Automated monthly |

## Technical Metrics

| Metric | Target |
|--------|--------|
| Response Latency | <100ms p99 |
| Uptime | 99.9% |
| Event Throughput | 10,000/second |
| Context Frame Build | <500ms |
| Ledger Query | <50ms |

## Agent Metrics

| Metric | Target |
|--------|--------|
| User Satisfaction | >4.5/5 |
| Task Completion Rate | >90% |
| Escalation Rate | <15% |
| Handover Quality | >4/5 |
| Sanity Check Pass Rate | >95% |

---

# Conclusion

LogLine provides the infrastructure for enterprises to harness AI agents while maintaining complete control, compliance, and accountability.

**Two Interfaces, One Ledger:**

- **Corporate Portal**: Gives humans familiar, controlled access to AI
- **LLM Office**: Gives agents the structure they need to operate responsibly

**The Result:**

| Before LogLine | After LogLine |
|----------------|---------------|
| Shadow AI usage | Governed AI platform |
| No audit trail | Complete accountability |
| Data leakage risk | DLP enforcement |
| Compliance gaps | Automated compliance |
| No visibility | Full transparency |
| Inconsistent usage | Policy-driven behavior |

**The Core Principle:**

> Every interaction is recorded. Every decision is traceable. Every commitment is enforceable.

This is not about restricting AI—it's about making AI **trustworthy enough** to be given real responsibility.

---

**LogLine Foundation**  
*Building the Infrastructure for the Agent Economy*

---

# Appendix A: Glossary

| Term | Definition |
|------|------------|
| **Entity** | Any participant in the system (human, agent, department, company) |
| **Agreement** | Formal relationship between entities with terms and obligations |
| **Context Frame** | Complete state snapshot provided to agent before each session |
| **Narrator** | Component that transforms Context Frame into situated narrative |
| **Handover** | Summary written by agent at end of session for next instance |
| **Affordance** | Action available to an agent (respond, query, escalate, etc.) |
| **Constitution** | Behavioral directives that shape agent persona |
| **Sanity Check** | Validation of subjective claims against objective ledger facts |
| **Dreaming Cycle** | Asynchronous consolidation of session learnings |
| **Guardian** | Entity legally responsible for an agent's actions |
| **TDLN** | Typed Decision Logic Notation (policy language) |
| **UBL** | Universal Business Ledger (event-sourced data store) |

# Appendix B: Policy Examples

```
# Block all PII from leaving the organization
policy no_pii_export {
  when: data.classification == "PII"
    and action.type == "export"
  then: BLOCK
  message: "Personal data cannot be exported"
}

# Require approval for financial topics
policy financial_approval {
  when: topic.category == "financial"
    and user.role != "finance_team"
  then: REQUIRE_APPROVAL
  approver: user.supervisor
  timeout: 4.hours
}

# Rate limit per user
policy rate_limit {
  when: user.requests_today > 100
  then: THROTTLE
  message: "Daily limit reached. Resets at midnight."
}

# Restrict agent scope
policy agent_scope {
  when: agent.id == "writing_assistant"
    and topic.category in ["legal", "hr", "financial"]
  then: BLOCK
  message: "This topic requires a specialized agent"
}
```

# Appendix C: Event Schema

```typescript
interface LedgerEvent {
  // Identity
  id: string;                    // Unique event ID
  sequence: number;              // Global sequence number
  
  // Classification
  type: string;                  // Event type (e.g., "user:message_sent")
  aggregate_type: string;        // Entity type this affects
  aggregate_id: string;          // Entity ID this affects
  
  // Content
  payload: Record<string, any>;  // Event-specific data
  
  // Actor
  actor_id: string;              // Who caused this event
  actor_type: string;            // Human, Agent, System
  
  // Context
  session_id?: string;           // Session this belongs to
  realm_id: string;              // Tenant/organization
  
  // Temporal
  timestamp: string;             // ISO 8601 timestamp
  
  // Cryptographic
  hash: string;                  // Blake3 hash of content
  prev_hash: string;             // Hash of previous event
  signature: string;             // Ed25519 signature
}
```

---

*End of Document*
