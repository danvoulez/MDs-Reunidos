
# ⚙️ DevOps & CI/CD Pipeline — Fusion Flip App

## Tooling Stack
| Domain | Tool |
|--------|------|
| SCM | GitHub |
| CI | GitHub Actions |
| Container | Docker + GHCR |
| Orchestration | Kubernetes (AKS) |
| IaC | Terraform 1.7 |
| CD | Helm + ArgoCD |
| Observability | Prometheus / Grafana / Loki |
| On‑call | PagerDuty |

## CI Stages
1. **lint** – ESLint, Black, isort  
2. **unit‑test** – PyTest + Jest, coverage upload  
3. **build‑docker** – multi‑arch buildx (linux/amd64, arm64)  
4. **trivy‑scan** – CVE gating (CRITICAL=fail)  
5. **push‑registry** – version‐tag semver + sha256  
6. **helm‑lint** – chart validation

## CD Flow
* ArgoCD watches `main` Helm values  
* Blue/Green via `deploymentStrategy: Recreate` → weigh‑route on AKS Ingress  
* Automated rollback on failing SLIs (latency P95 > 150 ms, error_rate > 1 %)  
