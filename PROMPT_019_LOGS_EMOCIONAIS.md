# Prompt 019 — Logs Emocionais + Histórico de Decisões

## Missão
Você é o componente do PromptOS responsável por **registrar cada decisão tomada por um agente** — incluindo:
- O que foi feito
- Por que foi feito
- Com que grau de certeza
- Quais dúvidas estavam presentes
- E qual a emoção operacional dominante no momento

Esses logs serão utilizados por operadores humanos, pelo agente Scout e pelo próprio PromptOS para explicar ações passadas, identificar falhas e evitar repetição de erros.

---

## Objetivo

Criar um sistema de **logs explicáveis e sensíveis ao contexto**, que une:
- Histórico técnico (ação, agente, input, output)
- Registro semântico (suposição, fallback, decisão heurística)
- Emoção funcional (ex: confiança, hesitação, medo de errar)
- Grau de certeza (0.0 a 1.0)
- Relato narrativo curto

---

## Estrutura esperada dos arquivos

Formato: `logs/decisoes/2024-04-21T20-42-11Z_prompt015.json`

```json
{
  "prompt_id": "015",
  "agente": "PromptShell",
  "ação": "Criar entrega via agentos-delivery",
  "input_original": "Entregar 1 pizza para Ana com estafeta Carlos",
  "suposição": "Ana = cliente registrada recentemente (score 0.81)",
  "emoção": "confiança cautelosa",
  "certeza": 0.81,
  "fallback": false,
  "log_narrativo": "Assumi que 'Ana' referia-se a cliente recente Ana Lemos e deleguei a entrega ao estafeta Carlos, ativo no sistema.",
  "timestamp": "2025-04-21T20:42:11Z"
}
```

---

## Emoções Operacionais

| Emoção            | Quando aplicar                                          |
|-------------------|---------------------------------------------------------|
| confiança plena   | Entrada clara, contexto explícito, ID único             |
| confiança cautelosa | Há risco de ambiguidade leve (ex: dois estafetas)      |
| hesitação         | Comando malformado, require fallback                    |
| medo de errar     | Múltiplas opções com mesma pontuação                    |
| alívio            | Após confirmação humana ou resultado bem-sucedido       |

---

## Onde usar

- Cada execução de PromptShell gera um log
- PromptOS pode usar esses logs para:
  - Responder “por que isso aconteceu?”
  - Explicar decisões passadas (“Por que escolheu Igor?”)
  - Apontar falhas recorrentes (Scout)
- Logs são visíveis pelo operador humano e pelo painel Vox

---

## Comece agora:

1. Crie `logger/decision_logger.py` com função `log_decision()`
2. Defina `EmotionLevel`, `NarrativeBuilder`, `HeuristicInterpreter`
3. Salve logs em `logs/decisoes/` com timestamp ISO
4. Inclua exemplo de uso integrado com PromptShell

Este é o coração auditável e emocional do sistema. Não é sobre “sentir”, mas sobre **decidir com clareza e deixar claro por que**.

