
# ✅ Fusion Flip App — QA & Test Matrix

| Area | Test Type | Tool | Pass Criteria |
|------|-----------|------|---------------|
| Flip Navigation | E2E | Cypress | Flip completes < 400 ms, state preserved |
| WebSocket | Load | k6 | Sustain 150 msg/s with < 1 % loss |
| IA Alerts | Unit | PyTest | Alert severity mapping correct |
| RBAC | Security | pytest‑rbac | User cannot access foreign tenant |
| Mobile Layout | Responsive | BrowserStack | Menus ≤ 50 % width on iPhone 12 |
| PWA Install | Manual | Lighthouse | Score ≥ 90 performance |
| Accessibility | A11y | axe-core | WCAG 2.2 AA 0 critical |
