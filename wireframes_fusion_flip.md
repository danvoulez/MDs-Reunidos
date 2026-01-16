
# 🖼️ Fusion Flip App — Wireframe Descriptions (Text + Mermaid)

## Side A (IA) – Default State
```mermaid
flowchart LR
  subgraph DrawerLeft[Menu L (50%)]
    A1[Avatar+Nome]<--click-->Profile
    A2[Banking]
    A3[Vendas]
    A4[Entregas]
  end
  subgraph ChatA[Tela Chat IA]
    C1(Default blank)
  end
  subgraph DrawerRight[Menu R (50%)]
    R1[Alert: P1]
    R2[Recommend: follow‑up]
  end
  ChatA -- slideIn/out --> DrawerLeft
  ChatA -- slideIn/out --> DrawerRight
```

## Flip Interaction
```mermaid
sequenceDiagram
  participant User
  participant FE as Frontend
  User->>FE: click FlipButton
  FE->>FE: add CSS class .flip
  FE-->>User: 3D rotate 400ms
  FE->>FE: swap Z‑index, set activeSide=B
```

*(Further wireframes omitted for brevity)*
