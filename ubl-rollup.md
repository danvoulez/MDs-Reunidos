# UBL Messenger — ROLLUP (what's in the current working copy)

- DS PRO + DS INTEGRATED (tokens, components, Toaster on layout, composer/sidebar/bubbles classes)
- OBS + TESTS (logger, metrics + /api/metrics, /observability, /health, Vitest + Playwright)
- HARDENED + TRACING (CSP/HSTS headers, SW via register-sw.js, manifest.json, Web Vitals + fetch tracing, SSE retry)
- MAX FILES (domain types/validators, API adapters, hooks, admin pages, labs, icons, locales, schemas, fixtures, extra tests, docs)
- CLEAN (pruned labs + 42 icons; kept minimal 8 icons; strict tsconfig, eslint, prettier; bundle budget + CSP check)
- CORE (Passkey flow /login + /api/auth/* stubs, SSE→WS fallback client, chunked gzip uploads, /intent page, IndexedDB message cache, QA throughput)

Notes:
- CLEAN removed some "labs" and large icon set intentionally; everything else stayed.
- CORE and later were applied on top of the same working copy.
