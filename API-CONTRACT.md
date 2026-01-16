# API Contract (frontend expectations)
- `GET /api/threads` → Thread[]
- `GET /api/threads/:id` → Thread
- `GET /api/threads/:id/messages` → Message[]
- `POST /api/threads/:id/messages` → Message
Body mínimo: { author, text, attachments? }
