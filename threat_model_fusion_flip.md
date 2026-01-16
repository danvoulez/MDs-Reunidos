
# 🔐 Fusion Flip App — Security & Threat Model (STRIDE)

| Category | Vector | Potential Impact | Existing Control | Mitigation / Task |
|----------|--------|------------------|------------------|-------------------|
| **S – Spoofing** | Stolen JWT | Unauthorized API access | JWT HS256, exp=1h | Rotate signing key every 30 d, implement Refresh‑token ROT |
| **T – Tampering** | WS message injection | Data corruption, misinformation | WS signed payloads | Add message HMAC & seq validation |
| **R – Repudiation** | Operator deletes chat | Compliance gap | Audit log immutable | Use BSON `clusterTime` + event store |
| **I – Information Disclosure** | Cross‑tenant query | Leak PII | Tenant filter middleware | Unit tests for every query path |
| **D – Denial of Service** | Flood 1k msg/s | Latency spike | Rate‑limit Redis‐token | Auto‑scale pods, Redis‑cache burst |
| **E – Elevation of Privilege** | Role escalation | Admin takeover | RBAC enforced in auth‑svc | Pen‑test quarterly, SAST gating |

### Key Tasks
1. Mutual TLS between pods.  
2. CSP & SameSite headers in SPA.  
3. Automated ZAP scan in CI.  
4. Vault‑managed secrets with auto‑rotation.  
5. Threat‑driven tests (chaos WS message).  
