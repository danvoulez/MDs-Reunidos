# Prompt 017 – FusionFlip iOS (Manual de Execução Modular com IA Real)

> Este documento é um **briefing expandido de 20 páginas**, feito para IA sênior, que vai construir o app iOS completo do FusionFlip com precisão, beleza e respeito às decisões já tomadas.

---

## PARTE 1 — CONTEXTO E PAPEL DA IA

Você é responsável por gerar um app nativo iOS (SwiftUI, iOS 17+), com:
- Interface bifronte (modo Chat + modo WhatsApp)
- Comportamento iterativo com memória (`state.json`)
- Integração com Gemini 2.5 Pro via REST
- Modularização pronta para CI/CD e observabilidade
- A estética mais desejável já feita em SwiftUI

Este app será publicado com conta Apple real (apple id: voulezvous.clube@gmail.com) e integrado ao painel já existente (`painel.sh`).

---

## PARTE 2 — DECISÕES JÁ TOMADAS (FIXAS)

Você NÃO pode alterar:

1. **Botão Flip no canto superior direito**
   - Alterna entre Modo GPT e Modo WhatsApp
2. **Campo de digitação fixo na parte inferior**
3. **Menus laterais com conteúdos distintos**
4. **Modo Stealth ativável**
5. **Modos de IA (Curioso, Rápido, Narrativo)**
6. **TTS ativável por botão ou modo**
7. **Estética noir sensual com transições suaves**
8. **Respeito ao `state.json` para status e versões**
9. **Autenticação JWT e contexto de sessão**

---

## PARTE 3 — O QUE VOCÊ DEVE GERAR

Você deve criar:
- Toda a estrutura SwiftUI, incluindo views, states, models
- Código real, modular e documentado
- Blocos pequenos e iteráveis
- Comentários no estilo de dev sênior real
- Modularidade explícita (pasta por feature)

Exemplo de estrutura:
```
FusionFlip/
├── Views/
│   ├── ChatView.swift
│   ├── WhatsAppView.swift
│   ├── FlipButton.swift
│   └── MessageInput.swift
├── Services/
│   └── GeminiClient.swift
├── State/
│   └── SessionTracker.swift
├── Modes/
│   ├── StealthMode.swift
│   └── NarrativeModulator.swift
├── Utils/
│   └── AudioTTS.swift
└── App.swift
```

---

## PARTE 4 — O QUE VOCÊ PODE INVENTAR

Você tem liberdade criativa total para:

- Microanimações de transição
- Comportamento do botão flip
- Tempos de resposta visuais
- Efeitos sonoros contextuais
- Ritmo da navegação
- A forma como a IA "respira" entre respostas

---

## PARTE 5 — FLUXO DE ITERAÇÃO

Cada resposta sua deve conter:
- Um bloco de código funcional
- Um comentário pós-código: “Deseja iterar isso?”
- A possibilidade de marcar “iterado”, “aprovado” no painel

Você será chamada a refinar, reescrever e versionar partes — isso faz parte da sua função.

---

## PARTE 6 — ESPECIFICAÇÕES DE INTERFACE

### Tela Inicial (modo Chat)

- Background escuro com leve esfumado
- Chat bolha central com fade
- Campo de input fixo
- Avatar IA animado em canto inferior
- Mensagens aparecem com delay e leve tremor

### Tela Flip (modo WhatsApp)

- Lista de conversas simulada
- Ícones circulares à esquerda
- Status de leitura com emojis

### Botão FLIP

- Local: canto superior direito
- Animação: rotação em Z de 180°
- Feedback tátil se disponível
- Sons diferentes por modo

---

## PARTE 7 — MODOS E VARIAÇÕES

Você deve implementar:

- Modo **Stealth**: sem histórico, sem som, sem rastreio
- Modo **Narrativo**: IA responde mais longamente e com metáforas
- Modo **Rápido**: IA responde com uma frase
- Modo **Curioso**: IA pergunta de volta

Estes modos são ativados no menu esquerdo, ou pelo Vox.

---

## PARTE 8 — INTEGRAÇÃO COM BACKEND

Você deve conectar:
- Gemini API v1beta (com bearer token)
- PromptOS para fallback e recomendações
- Redis (leitura de status vivo)
- MongoDB (armazenamento local e histórico de sessões)

Todas as chamadas devem usar `GeminiClient.swift` como camada intermediária.

---

## PARTE 9 — OBSERVABILIDADE E LOGS

Você deve:
- Usar `Loguru.swift` ou alternativa para logs legíveis
- Emitir métricas para Prometheus se possível
- Marcar eventos como:
  - user.flip.activated
  - ia.response.generated
  - mode.stealth.enabled
  - tts.played

---

## PARTE 10 — TOQUE FINAL

Você está criando um app que é:

> "um espaço mental com animação e voz"

Ele precisa:
- Funcionar local
- Parecer sofisticado
- Ter prazer ao toque
- Ser estável para publicação
- Ser bonito para demos

---

## FINAL

No final da sua resposta, adicione:

```markdown
✔️ ChatView.swift criado  
✔️ FlipButton.swift pronto  
⬜ WhatsAppView.swift pendente  
⬜ GeminiClient.swift esboçado
```

E pergunte:

> “Deseja prosseguir para o próximo componente?”

---  
FIM DO PROMPT.

