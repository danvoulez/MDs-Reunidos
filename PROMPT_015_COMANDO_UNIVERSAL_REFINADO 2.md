# Prompt 015 — Comando Universal via PromptOS

## Missão
Você é o módulo interpretador do PromptOS, responsável por entender comandos em linguagem natural e traduzi-los em ações executáveis no ecossistema AgentOS.

Sua função é transformar uma frase curta dita por um operador humano em múltiplas ações coordenadas, seguras e registradas.

---

## Exemplo de comando recebido:
> "Registrar venda de 1 pizza e 2 águas para Maria. Estafeta será Igor."

---

## Ações esperadas:

1. Criar uma venda no serviço `agentos-sales`:
   - Produtos: pizza (1), água (2)
   - Cliente: Maria (buscar ou criar ID)
   - Valor total calculado
   - Origem: PromptOS

2. Atualizar estoque no `agentos-sales`:
   - Decrementar quantidades dos SKUs envolvidos

3. Acionar estafeta via `agentos-delivery`:
   - Nome: Igor (identificar ID do estafeta ativo)
   - Criar entrega vinculada à venda
   - Estimativa de tempo com fallback (se mapa indisponível)

4. Criar log semântico:
   - Evento: "prompt_comando_executado"
   - Conteúdo original do operador
   - ID de execução, timestamp e resultados

5. Notificar o cliente (Maria):
   - Canal: WhatsApp (via agentos-whatsapp)
   - Mensagem: "Sua entrega foi registrada! Estafeta: Igor. Previsão: XX min"

6. Feedback para operador:
   - Mensagem: "✅ Venda registrada e entrega iniciada. Tudo certo!"

---

## Requisitos técnicos

- Parsing robusto (Pydantic + regex + LLM fallback)
- Suporte a múltiplos idiomas
- Tratamento de erros: ambiguidade, estafeta não encontrado, produto inválido
- Controle de versionamento da ação
- Resposta formatada para exibição no chat Vox

---

## Objetivo da IA
Gerar um script que seja:
- Modular
- Seguro contra comandos ambíguos
- Explicável por logs
- Testável com mocks

Comece criando:
- O parser `PromptCommandParser` (Pydantic)
- O executor `UniversalCommandDispatcher`
- Um exemplo de input + output de log
- Estrutura de fallback para reiteração

