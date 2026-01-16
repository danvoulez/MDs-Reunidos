
# Prompt Técnico – Fase Final do `agentos-sales`

## Contexto
Estamos finalizando o microsserviço `agentos-sales`, parte do ecossistema AgentOS. Ele é responsável por registrar, validar e orquestrar vendas no sistema da empresa VoulezVous. As Fases 1 a 4 já foram implementadas, incluindo: modelos, serviços, orquestração com Celery, integração com serviços externos (bancário, entrega, histórico de pessoas), eventos via Redis e endpoints administrativos como `/retry`, `/cancel`, `/insight`, `/errors` e `/stats`.

**Tua missão agora é completar a FASE FINAL**, com foco em robustez, visibilidade e confiança.

## Objetivos da Fase Final

1. **Observabilidade Avançada**
   - Criar logs estruturados com `loguru` e `extra` (sale_id, task_id, actor_id, integration).
   - Garantir que todas falhas relevantes (em integração, banco, validação) sejam logadas com contexto.
   - Criar middleware ou hooks para rastrear requisições e tempo de resposta nos endpoints.

2. **Auditoria e Histórico**
   - Adicionar campo `audit_log` opcional ao `SaleDoc`, registrando ações administrativas (ex: retries, cancelamentos), com `{actor_id, timestamp, action, detail}`.
   - Criar helper `AuditService.log_action(actor_id, sale_id, action, detail)`.

3. **Testes Automatizados**
   - Escrever testes unitários com `pytest` e `pytest-asyncio` para:
     - `SalesService.create_sale`, `update_sale_status`
     - `IntegrationService.initiate_payment`, `schedule_delivery`
   - Escrever testes de integração para:
     - Endpoint `/sales/` (criação)
     - Endpoint `/sales/{id}/retry`
     - Tarefa `run_post_sale_integrations`
   - Cobertura mínima desejada: **80%** dos serviços/core.

4. **Documentação e README**
   - Gerar um `README.md` para o `agentos-sales` com:
     - Arquitetura
     - Estrutura do Mongo
     - Descrição das integrações
     - Execução do Celery worker
     - Variáveis de ambiente esperadas
     - Exemplo de eventos publicados

5. **Refinamento Final**
   - Validar e ajustar os endpoints existentes com segurança, roles e retornos claros.
   - Criar uma camada de validação (se ainda não tiver) para entradas críticas como `amount`, `currency`, `client_id`.
   - Melhorar tratamento de exceções com mensagens de erro padronizadas (`MsgDetail`).

## Recursos Disponíveis

- MongoDB (via `motor`)
- Redis (via Celery e Pub/Sub)
- httpx + tenacity para clientes externos
- Loguru para logging
- FastAPI
- Pydantic v2
- Celery para tasks assíncronas
- Worker configurado
- Integrações já stubeadas: Banking, Delivery, People
- Clients de autenticação e token já implementados

## Requisitos Adicionais

- Código modular, documentado, PEP8 e seguro.
- Toda lógica crítica deve ser testada.
- Use `Depends()` e `Annotated[]` onde for possível.
- Usar boas práticas para Celery, incluindo timeouts e retries granulares.
- Não reinventar o que já foi feito nas fases anteriores, mas complementar com robustez.

---

Se precisar de arquivos de base, pede pro Dan que ele te manda tudo. Vamos transformar esse microsserviço em um exemplo de arquitetura elegante, confiável e resiliente.
