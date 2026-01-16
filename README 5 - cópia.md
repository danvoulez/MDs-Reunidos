# IDEIAS — Simple Good Baseline
Uma base **simples e boa** para modelar *Ideias* com:
- **Uma fonte de verdade** (Postgres)
- **Uma DSL mínima** (WHEN/THEN) só para IDEIAS
- **Um motor em Python** com avaliador **seguro** (sem `eval`)
- **LogLine básico** para auditoria
- **Testes** e critérios de aceite

## Como usar
1) Aplique `schema.sql` no Postgres.
2) Coloque suas regras em `examples/rules/ideas.mrl`.
3) Use `engine/rules.py` para carregar e executar regras sobre objetos de ideia.
4) Exporte logs com `logline_write()`.

## Filosofia
- Menos camadas, mais legibilidade.
- DSL serve só como *gatilho* para funções Python.
- Tudo que mudar estado gera LogLine.
