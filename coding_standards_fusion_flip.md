
# 🛠️ Coding Standards – Fusion Flip App

## Frontend (React + Vite)
- Use `function components` with hooks.
- State: `Zustand` for global, `useState` for local.
- Type safety via JSDoc + TS‐check (`// @ts-check`).
- Tailwind utility‑first; no inline styles.
- Filename kebab‑case: `conversation-list.jsx`.

## Backend (FastAPI)
- One service per domain (micro‑svc).
- All endpoints documented via `@router` + `response_model`.
- Request validation with Pydantic v2.
- Use `async def` exclusively.
- Logging via `structlog` (JSON).

## Common
- Lint: ESLint (frontend), Ruff (backend).
- Test naming: `test_<func>_<condition>.py`.
- Commit message convention: *feat|fix|docs|chore(scope): summary*.
