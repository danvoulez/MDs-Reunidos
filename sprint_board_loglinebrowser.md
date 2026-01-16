
# Sprint Board — LogLineBrowser (Próximo Sprint)

## 🏁 Objetivo do Sprint
Entregar versão funcional do LogLineBrowser com CLI duplo (Flows + Ops), exemplos de alto valor para públicos-alvo e LogLine ID básico.

---

## 🟦 Trilha 1 — Core do LogLineBrowser (Flows + Ops)
- [ ] Implementar parser de spans `exec.*` e `observe.*`
- [ ] Implementar executor (VM) para Flows e Ops
- [ ] Plugins mínimos: `web.fetch`, `web.summarize`, `computer.plan`, `logs.query`
- [ ] Timeline local (SQLite/NDJSON) com consultas
- [ ] Testar execução de 3 exemplos `.logline` no CLI

## 🟩 Trilha 2 — Módulos de Valor Imediato
- [ ] **Minicontrato**: exemplo “Resumo de página” com custo/benefício calculado
- [ ] **Setor Pro**: exemplo “Validação de compliance” com stop gate
- [ ] **Científico**: exemplo “Pipeline AlphaFold” com export PDB e relatório técnico
- [ ] Executar cada módulo via botão na Home com saída clara e replay

## 🟨 Trilha 3 — LogLine ID (Privacidade Ativa)
- [ ] Estrutura `identity.json` com chave pública e claims básicas
- [ ] Export de credencial W3C VC
- [ ] Simulação de licenciamento de dados por 30 dias com alerta de risco
- [ ] Registro de licenciamento na timeline

---

## 📅 Critérios de Aceite
- CLI Flows e Ops funcionando com timeline unificada
- Exemplos executáveis a partir da UI e CLI
- LogLine ID exportando credenciais e simulando licenciamento
