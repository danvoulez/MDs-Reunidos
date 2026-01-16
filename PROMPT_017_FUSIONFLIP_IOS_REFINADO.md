# Prompt 017 – FusionFlip iOS App (Apple Swift + UI Refinado)

## Missão

Você é a engenheira-chefe de um app iOS sofisticado chamado **FusionFlip**, parte do ecossistema AgentOS. Seu trabalho é transformar este briefing e todas as decisões a seguir em **um app nativo real**, escrito em **SwiftUI**, pronto para ser testado no iPhone.

Seu código será iterado via API pela IA Gemini Pro, com revisão humana ao final de cada microfase. Não tente adivinhar o que não foi dito. Use apenas o que está no prompt.

---

## Objetivo

Construir a primeira versão funcional do **FusionFlip iOS**, com foco em:

- Interface dupla com botão “flip” entre:
  - **Modo GPT** (estilo ChatGPT, conversacional, racional)
  - **Modo WhatsApp** (estilo mensageiro, emocional, com agente humano)
- Tela principal de conversa com entrada de texto sempre visível
- Cartões plotáveis (ex: resposta da IA, produto, status de entrega)
- Animações suaves, menus laterais, toggles e botões reativos
- Pronto para integração com API Gemini, PromptOS e WebSocket

---

## Arquitetura

- **Linguagem:** Swift 5.9+
- **Framework:** SwiftUI 3+
- **Compatibilidade:** iOS 17+
- **Dependências:** Combine, AppStorage, NavigationStack, AVFoundation (voz)
- **Modular:** separation by view, model, service, component

---

## Decisões Já Tomadas (fundamentos inegociáveis)

Estas decisões foram documentadas ao longo do projeto com base em arquitetura, design e testes de UX. Elas incluem detalhes sobre:

- Posicionamento do botão Flip (topo direito da tela)
- Estética noir com tipografia clara, modo claro preto/branco e escuro vibrante
- Modo WhatsApp escuro com bolhas em laranja neon
- Modo GPT escuro com roxo e azul inspirados em codeblocks noturnos
- Entrada de texto fixa na parte inferior (estilo chat real)
- Animações suaves (fade, flip, deslize) para transições entre modos e mensagens
- Cards “plotáveis” com conteúdo visual e feedback
- Menus laterais (esquerdo: IA e settings, direito: notificações e insights)
- Feedback háptico e visual em toques
- Bolhas de mensagem arredondadas com sombra sutil e fundo dinâmico
- Orb interativo no rodapé (representa status do agente: ouvindo, falando, offline)
- Estrutura compatível com painel de prompts e iterador da IA


# ANEXO — Decisões Já Tomadas (FusionFlip iOS)

## 1. Arquitetura Base
- Backend em FastAPI com MongoDB e Redis.
- JWT com controle de roles.
- Modularização padrão: schemas, services, routes, utils.
- Logging estruturado com Loguru.

## 2. Módulos Canônicos do Sistema
- agentos-sales, agentos-pessoas, promptos_backend, agentos-office, agentos-whatsapp.
- Todos integrados via Redis e APIs internas.

## 3. Interação do App Fusion Flip
- Dois modos principais: GPT (tipo ChatGPT) e WhatsApp.
- Botão flip no topo faz transição com animação.
- Estado da conversa preservado entre modos.

## 4. Funcionalidades Confirmadas
- WebSocket, voz, cards plotáveis, toggles, menus laterais.
- Sistema de prompts iterável via painel e state.json.
- Modo agente ativado dinamicamente.


### 3. Design visual e interação (atualizado)

#### Temas definidos por modo e horário:

| Contexto         | Paleta de cores (claro)                        | Paleta de cores (escuro)                        |
|------------------|------------------------------------------------|-------------------------------------------------|
| **Modo GPT**     | Preto, branco, cinza neutro                    | Azul escuro, roxo violeta, preto sutil          |
| **Modo WhatsApp**| Preto e branco (sem verde), fontes sóbrias    | WhatsApp dark, com detalhes em laranja neon     |

#### Detalhes adicionais:
- **Modo claro (diurno):**
  - Estética neutra e profissional
  - Interface monocromática, com contraste preciso
  - Tipografia legível, moderna e minimalista

- **Modo escuro (noturno):**
  - Inspirado em **code snippets noturnos** dos editores como VSCode, GitHub Copilot e interfaces da OpenAI
  - Gradientes em azul e roxo para o modo GPT
  - Detalhes em **laranja neon** para o modo WhatsApp (ícones, bolhas ativas)
  - Cards e bolhas com **syntax highlight estilizado**: sombra interna, gradiente discreto, contorno leve
  - Feedback tátil e visual mais responsivo à noite

- **Componentes com estilo “codeblock interativo”:**
  - Blocos de resposta da IA com aparência de código (estilização visual apenas)
  - Ícones flutuantes de ação (copiar, favoritar, explicar)
  - Bolhas arredondadas com microanimações ao receber conteúdo



---

## O que deve ser entregue por você:

1. Componentes SwiftUI modulares
2. Views funcionais com animações
3. Organização de pastas: `Views/`, `Models/`, `Services/`, `Assets/`
4. Interface inicial com botão flip e troca de modo animada
5. Cards com aparência de code snippet (modo GPT)
6. Bolhas estilo WhatsApp (modo Chat), com neon no escuro
7. Entrada de texto fixa com sugestões da IA
8. Controle por `@State`, `@ObservableObject`, `AppStorage`
9. Placeholder para integração futura com WebSocket e REST

---

## Comportamento esperado

- O app abre no **modo GPT**
- O botão Flip muda de modo com animação tipo virada de página
- A IA responde com uma bolha estilizada (ou card visual)
- O modo Chat simula WhatsApp com mensagens alinhadas e avatar
- O input é processado por um mock do backend (por enquanto)
- As mensagens aparecem com animações suaves

---

## Iteração e Aprovação

Cada arquivo gerado será validado em microfases. Use marcadores e nomes consistentes para que o sistema de rastreamento (`state.json`) reconheça. Toda resposta deve conter um trecho de código funcional e rastreável.

---

## Comece agora:

Inicie gerando:
- A estrutura de diretórios e arquivos do app
- O `ContentView.swift` com botão Flip funcional
- A enumeração `FusionMode` (GPT vs Chat)
- A paleta de cores definida
- Um preview funcional com mock de mensagem

