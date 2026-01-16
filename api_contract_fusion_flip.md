
# 🛠️ Fusion Flip App — REST & WebSocket API Contract (v1 Draft)

## Auth Service
```http
POST /v1/auth/login
{ "username": "...", "password": "..." } → 200 { "access_token": "jwt", "expires_in": 3600 }
```

### Error Codes
| Code | Meaning |
|------|---------|
| 401 | invalid_credentials |
| 429 | throttled |

## Semantic Gateway
```http
POST /v1/semantic/infer
{ "text": "...", "session_id": "...", "tenant_id": "..." }
→ 200 { "intent": "...", "entities": {}, "suggestions": [...] }
```

## WebSocket Channels
| Channel | Payload |
|---------|---------|
| `/ws/tenant/{id}/operator` | downlink: `{type:"msg",data:...}` |
| `/ws/tenant/{id}/alert` | downlink: `{type:"alert",severity:"P1",text:"..."}` |

*(Full OpenAPI YAML in appendix)*
