# 📜 powerfarm.license.logline

```logline
contract: powerfarm.license
version: 1.0.0
issuer: logline.foundation
holder: powerfarm.unit
issued_at: 2025-07-11T00:00:00Z
expires_at: null
type: license
status: active

clauses:
  - id: clause.kernel
    title: Licenciamento de Infraestrutura Fechada
    description: >
      Concede à PowerFarm o direito exclusivo de operação, manutenção e evolução dos
      seguintes módulos privados derivados da LogLine Foundation:
        - simulate (motor de simulação fechado)
        - taurus.server (servidor LLM interno)
        - enzimas *.wasm privativas
        - runtime powerkernel

  - id: clause.llm
    title: Gestão de Modelos LLM Privados
    description: >
      A PowerFarm detém a responsabilidade sobre o modelo LLAMA 6 (edição privada),
      incluindo seu treinamento, tuning, distribuição e uso como serviço para tenants
      sob contrato com a LogLine Foundation.

  - id: clause.storage
    title: Armazenamento e Emissão de Spans de Valor
    description: >
      Define o direito da PowerFarm de emitir, curar e armazenar spans ouro e diamante,
      bem como operar o Vault criptográfico para seu ciclo de vida.

  - id: clause.commitment
    title: Compromisso com a LogLine Foundation
    description: >
      A PowerFarm reconhece o valor imaterial da contribuição da LogLine Foundation para
      o avanço institucional, técnico e ético das relações humanas e entre máquinas. 
      Compromete-se a garantir estabilidade, continuidade e interoperabilidade permanente
      com o LogLineOS OSS, respeitando as cláusulas de corte e entregando relatórios
      regulares.

  - id: clause.ethics
    title: Limites Éticos e Técnicos
    description: >
      Reafirma que a PowerFarm:
        - Não interfere no código OSS
        - Não coleta spans sem consentimento
        - Não mantém backdoors ou lógica obscura
        - Está sujeita à auditoria da LogLine Foundation

signed_by:
  - danvoulez
  - logline.foundation
```

