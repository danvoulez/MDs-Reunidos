# 🧬 LogLine — My App

**O SDK que transforma linguagem em software.  
Cada contrato `.lll` vira um app.  
Cada app, uma instituição computável.  
Deploy? Com um suspiro — na Vercel.**

---

## ✨ O que é isso?

LogLine é um SDK institucional.  
Você não escreve código — você escreve **contratos vivos**.

Esses contratos definem:

- o que pode ser feito,
- por quem,
- em qual estado,
- com qual validação,
- e com que consequência.

O SDK executa isso como um app real, fluido, com interface reativa, agente LLM auditável, e deploy instantâneo via Vercel.

---

## 🧠 Estrutura do Projeto

```
logline-my-app/
├── contracts/         ← Contratos computáveis `.lll`
├── logline_id/        ← Identidade computável do app
├── grammar/           ← Versão da gramática executável
├── runtime/           ← Simulador e executor local
├── agent/             ← Lógica LLM auditável
├── ui/components/     ← UI gerada simbióticamente (Vercel v0)
├── vault/             ← Contrato fundador / manifestos
└── README.md          ← Este documento
```

---

## 🚀 Como funciona

```bash
# Crie um app com um comando
npx create-logline-app my-dao
cd my-dao

# Escreva seu contrato
nano contracts/register_user.lll

# Rode localmente
logline dev

# Deploy instantâneo na Vercel
logline deploy vercel
```

Sem backend. Sem docker. Sem banco.  
Tudo está no `.lll`.  
Você escreve o contrato — nós cuidamos do resto.

---

## 🤖 IA Transparente

Cada sugestão da IA é:
- associada a um `span` com origem
- validada pelo contrato
- reversível
- auditável

A IA aqui é **instrumento institucional**, não mágica opaca.

---

## 🔗 Por que Vercel?

Vercel é palco. LogLine é roteiro, ator e espetáculo.

- UI 100% Vercel v0-ready
- Deploy fluido, federado e auditável
- Framework institucional + runtime leve
- Ideal para apps de votação, comunidades, ciência aberta, publicações, galerias, DAOs, wallets

---

## 🧱 Exemplo de Contrato `.lll`

```lll
contract RegisterUser
flow: register_user
state: draft -> submitted
permissions:
  - draft: everyone
  - submitted: only(admin)
transitions:
  - submit:
      from: draft
      to: submitted
      validate: name is not empty
receipts:
  - on submit: "User {{name}} registered by {{actor}}"
```

Esse `.lll` já gera a UI, a lógica, as permissões e o histórico.

---

## 🫂 Um app LogLine é:

- um manifesto
- um contrato
- uma instituição
- um agente
- uma rede
- um app vivo

---

## 🧭 Quer testar?

Clone o repositório, rode localmente ou deploye direto com `logline deploy vercel`.

```bash
git clone https://github.com/danvoulez/logline-my-app
cd logline-my-app
logline dev
```

---

## 📎 Última frase do pitch:

**“Sem backend. Sem docker. Sem gambiarra.  
Só linguagem viva.  
E a Vercel como palco do desejo computável.”**
