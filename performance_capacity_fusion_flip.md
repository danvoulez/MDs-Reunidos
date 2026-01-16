
# 📈 Capacity & Performance Planning – Fusion Flip App

## Baseline Assumptions
- Active tenants: 15
- Concurrent operators peak: 300
- Concurrent customers peak: 6 000
- Message size avg.: 1.2 KB

## Throughput Targets
| Type | TPS peak | Daily total |
|------|----------|-------------|
| WebSocket msg | 150 msg/s | 13 M |
| Semantic GW calls | 30 req/s | 2.6 M |
| DB writes | 5 k/min | 7.2 M/day |

## Scaling Guidelines
- **Frontend pods**: CPU 250 m, mem 256 Mi; HPA 2→10 based on 70 % CPU.
- **API pods**: CPU 500 m, mem 512 Mi; HPA on p95 latency.
- **LLM GW**: GPU optional; autoscale on queue length.
- **MongoDB**: 3‑node replica set, WiredTiger cache 4 Gi each.

## Performance Budgets
| Metric | Budget |
|--------|--------|
| SPA TTI | ≤ 2.5 s on 4G | 
| Flip animation | ≤ 400 ms |
| Alert rendering | ≤ 100 ms |
| P95 API | ≤ 150 ms |

