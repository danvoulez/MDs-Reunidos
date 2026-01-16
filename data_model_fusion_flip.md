
# 🗄️ Fusion Flip App — Canonical Data Model (MongoDB 6.x)

```jsonc
// conversation
{
  "_id": ObjectId,
  "tenant_id": ObjectId,
  "customer_msisdn": "+3519…",
  "title": "Pedido 1234",
  "created_at": "2025-04-28T15:01:00Z",
  "last_msg_at": "2025-04-28T15:03:12Z",
  "status": "OPEN" // OPEN | CLOSED
}
```
```jsonc
// message
{
  "_id": ObjectId,
  "conversation_id": ObjectId,
  "sender": "CUSTOMER" | "OPERATOR" | "AI",
  "body": "string/markdown",
  "attachments": [ { "url":"...", "type":"image/png" } ],
  "created_at": ISODate,
  "meta": { "intent":"create_order", "entities":{} }
}
```
```jsonc
// alert
{
  "_id": ObjectId,
  "tenant_id": ObjectId,
  "severity": "P1" | "P2" | "INFO",
  "scope": "GLOBAL" | "CONVERSATION",
  "reference_id": ObjectId, // e.g., conversation_id
  "text": "Entrega #123 atrasada",
  "created_at": ISODate,
  "resolved": false
}
```

Indexes:
```
messages: {conversation_id, created_at}
conversations: {tenant_id, last_msg_at}
alerts: {tenant_id, severity, created_at}
```
