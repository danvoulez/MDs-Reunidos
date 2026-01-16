# Implementação do Science Workspace

**User:** Anonymous (dcamarilho@gmail.com)  
**Created:** 8/26/2025 8:16:52  
**Updated:** 9/1/2025 17:17:18  
**Exported:** 9/2/2025 0:33:47  
**Link:** [https://chatgpt.com/g/g-p-688d54a00b488191ae54d9c8056c8be4/c/68ad5f5b-4174-8326-abae-417a23609957](https://chatgpt.com/g/g-p-688d54a00b488191ae54d9c8056c8be4/c/68ad5f5b-4174-8326-abae-417a23609957)  

## Prompt:
 Implementação do Science Workspace no LogLineBrowser

Status: HEADLESS-FIRST | Foco Inicial: LLM Lab → AlphaFold Lab

---

1. Arquitetura do Workspace

1.1 Estrutura de Diretórios

bash
logline_browser/  
└── science_workspace/  
    ├── llm_lab/                  # Módulo LLM  
    │   ├── components/  
    │   │   ├── PromptDesigner.jsx  
    │   │   ├── DatasetRegistry.jsx  
    │   │   └── ABComparator.jsx  
    │   └── hooks/  
    │       └── useLlmExperiment.js  
    ├── alphafold_lab/            # Módulo AlphaFold  
    │   ├── FastaEditor.jsx  
    │   ├── ProteinViewer.jsx  
    │   └── AfMetricsDashboard.jsx  
    ├── core/  
    │   ├── SpanNotebook.jsx      # Editor central .logline  
    │   ├── GovernancePanel.jsx   # Painel direito (minicontratos)  
    │   └── ArtifactVault.jsx     # Criptografia AES-256-GCM  
    └── shared/  
        ├── ProvenanceReport.jsx  # Geração de bundles  
        └── LiveEventBus.jsx      # Barra inferior (spans ao vivo)

---

2. Componentes Críticos

2.1 Notebook de Spans (Editor Central)

jsx
// SpanNotebook.jsx  
import MonacoEditor from '@monaco-editor/react';  

export default function SpanNotebook({ experimentId }) {  
  const [spans, setSpans] = useState(loadExperiment(experimentId));  

  const executeSpan = (spanId) => {  
    window.loglineRuntime.runSpan(spanId, {  
      mode: 'simulate', // Ou 'execute' após aprovação  
    });  
  };  

  return (  
    <MonacoEditor  
      language="yaml"  
      value={spans}  
      onMount={(editor) => editor.addCommand(  
        [monaco.KeyMod.CtrlCmd, monaco.KeyCode.Enter],  
        () => executeSpan(selectedSpanId)  
      )}  
    />  
  );  
}

2.2 Painel de Governança (Direita)

jsx
// GovernancePanel.jsx  
export default function GovernancePanel({ experiment }) {  
  const { minicontract, budget, piiFlags } = experiment;  

  return (  
    <div className="governance-panel">  
      <MinicontractViewer contract={minicontract} />  
      <ApprovalGate   
        rules={[  
          `cost < ${budget}`,  
          `piiMasked == ${piiFlags ? 'true' : 'false'}`  
        ]}  
        onApprove={(signature) => unlockExecution()}  
      />  
    </div>  
  );  
}

2.3 LLM Lab - Blocos Prontos

yaml
# experiment_llm.logline  
- span:  
    id: load_dataset  
    tool: rag.load  
    args:  
      name: "hotel_faq_v2"  
      pii_mask: true  
- span:  
    id: eval_llama  
    tool: llm.eval  
    args:  
      model: "llama3-8b"  
      metrics: ["f1", "hallucination_rate"]  
      cost_limit: 10 # EUR  
- span:  
    type: ui  
    component: kpi_dashboard  
    props:  
      f1: ref("eval_llama.f1")  
      cost_per_k_token: ref("eval_llama.cost")

2.4 AlphaFold Lab - Visualização 3D

jsx
// ProteinViewer.jsx  
import { MolstarViewer } from 'molstar-react';  

export default function ProteinViewer({ pdbData }) {  
  return (  
    <MolstarViewer  
      data={pdbData}  
      settings={{  
        showPlddtColors: true,  
        showPaeMatrix: true  
      }}  
    />  
  );  
}

---

3. Fluxo de Execução (E2E)

mermaid
sequenceDiagram  
    Usuário->>+Workspace: Cria experiment.yaml  
    Workspace->>Runtime: Simulate (dry-run)  
    Runtime-->>Workspace: Cost estimate + PII diff  
    Workspace->>Governança: Solicita aprovação  
    Governança->>Runtime: Approve (assinatura)  
    Runtime->>Runtime: Execute spans  
    Runtime->>EventBus: Stream spans (live)  
    Runtime->>Vault: Criptografa spans "diamante"  
    Runtime-->>Workspace: Gera bundle (report.zip)

---

4. Segurança & Governança

4.1 Vault para Spans Diamante

python
# ArtifactVault.py  
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes  

def encrypt_span(span, kek):  
    iv = os.urandom(12)  
    cipher = Cipher(algorithms.AES(kek), modes.GCM(iv))  
    encryptor = cipher.encryptor()  
    ciphertext = encryptor.update(span) + encryptor.finalize()  
    return iv + encryptor.tag + ciphertext  

# Regra de acesso:  
SPAN_DIAMOND_RULES = [  
    "tool == 'alphafold.predict'",  
    "output_contains_pii == true",  
    "cost_eur > 0.5"  
]

4.2 Minicontrato Padrão

json
{  
  "id": "exp_2025",  
  "owner": "pi@lab.edu",  
  "budget": 100.0,  
  "pii_handling": "masked",  
  "licenses": ["dataset_hotel_faq: academic"],  
  "signatures": [  
    {  
      "role": "PI",  
      "pubkey": "ed25519:abc123",  
      "timestamp": "2025-08-15T09:00:00Z"  
    }  
  ]  
}

---

5. Integração com Backend LogLineOS

bash
# Comandos CLI subjacentes  
$ logline science new --type=llm --template=rag_eval  
$ logline science simulate experiment_llm.logline  
$ logline science approve --sign-with=key1  
$ logline science run --parallel  
$ logline science bundle --sign --format=zip

---

6. Roadmap de Implementação

Fase LLM Lab AlphaFold Lab
Semana 1 Editor de spans + Prompt Designer Editor FASTA
Semana 2 Dataset registry + PII masking Visualizador 3D (Mol*)
Semana 3 A/B comparator + Hallucination diff PAE/RMSD viewer
Semana 4 Integração com vault Compute job scheduler

---

7. Checklist de Qualidade

· Todos os spans geram eventos no LiveEventBus
· Spans "diamante" exigem aprovação explícita
· Relatório de proveniência inclui versions.json
· Bundle é reexecutável via logline replay
· Zero PII em logs/artefatos não criptografados

---

Próximos Passos

1. Implementar base do LLM Lab:
   · Editor de spans com sintaxe YAML
   · Painel de prompts/datasets
2. Conectar ao runtime:
   bash
   npm install @logline/runtime-client
3. Testar fluxo simular→aprovar→executar com dataset de exemplo.

Nota: O AlphaFold Lab será construído sobre a mesma infraestrutura, substituindo componentes específicos (FASTA editor, visualizador PDB).

Quer começar pelo componente SpanNotebook ou GovernancePanel?

Pensado para 34s

Lendo documentos

O usuário solicitou para detalharmos mais a Tarefa 3 (Ativos), com foco na seleção e processamento de bancos de dados/arquivos internos. Nossa resposta anterior foi interrompida, então vamos completar e expandir a lista de subtarefas com todos os detalhes necessários. Nada de pesquisas externas, pois isso trata-se de planejamento interno.

Vou criar uma lista bem clara e estruturada, com subtarefas pequenas e acionáveis. Nada de perguntas ou esclarecimentos agora, apenas entrego a lista organizada pelas seções solicitadas: Inventário, Ingestão, Compliance (PII), Limpeza, OCR, etc. Cada subtarefa ficará com no máximo 1-2 linhas e incluirá exemplos e convenções.

Pronto

## Response:
Perfeito. Aqui está a **Task List 3 — Ativos Institucionais (hiper-granular)**, focada em **seleção, tratamento, versionamento e governança** dos seus databases/arquivos internos. Todas as subtarefas são curtas e automatizáveis (script, job, agente, CI).

* * *

Task List 3 — Ativos (Seleção + Tratamento + Governança)
========================================================

1) Inventário inicial (descoberta)
----------------------------------

1.  Rodar varredura recursiva em roots definidos (`/data`, `/share`, buckets) e gerar `inventory_raw.csv`.
2.  Registrar para cada item: path, nome, extensão, tamanho, mtime, owner, permissões.
3.  Calcular hash de conteúdo (SHA256 + BLAKE3) e gravar em `inventory_hashes.csv`.
4.  Classificar por tipo (texto, binário, imagem, áudio, vídeo, OCR\_needed) em `inventory_types.csv`.
5.  Marcar arquivos >50MB e >1GB em `inventory_large.csv` para tratamento especial.
6.  Detectar duplicatas por hash e listar grupos em `inventory_duplicates.csv`.
7.  Sinalizar arquivos corrompidos/inacessíveis em `inventory_broken.csv`.
8.  Consolidar tudo em `inventory_full.parquet` (chave: SHA256).

2) Catálogo e metadados institucionais
--------------------------------------

9.  Extrair metadados de sistema (ACL, UID/GID, grupo) para `acl_map.csv`.
10.  Mapear donos e equipes (LDAP/OAuth) e anexar `owner_team.csv`.
11.  Gerar esquema de classificação de confidencialidade (pública, interna, restrita, sigilosa) em `class_policy.yaml`.
12.  Taggear por origem (legal, P&D, finanças, produto, suporte) em `inventory_tags.csv`.
13.  Converter tudo em registros do **DataTrack** (`datatrack import inventory_full.parquet`).

3) PII/segurança preliminar
---------------------------

14.  Rodar detector PII (regex + heurística + NER) e salvar matches em `pii_hits.jsonl`.
15.  Classificar **risco PII** por arquivo (score 0–100) em `pii_risk.csv`.
16.  Aplicar **masking de amostra** (pré-visualização) e gerar `mask_preview/` para revisão.
17.  Sinalizar arquivos que exigem **Vault (AES-256-GCM)** em `vault_queue.csv`.

4) Ingestão no DataTrack (versão 0)
-----------------------------------

18.  Criar dataset `internal_corpus_v0` no DataTrack com `versions.json`.
19.  Ingerir arquivos texto diretamente; binários via pointer + manifesto.
20.  Persistir metadados (hashes, ACL, tags, PII) em `datatrack.meta`.
21.  Emitir **spans** de ingestão por lote (1000 arquivos por span).
22.  Gerar snapshot `v0.snapshot` com índices reversíveis.

5) Normalização & parsing bruto
-------------------------------

23.  Converter `.docx/.pptx/.xlsx` → `.md/.csv/.md` (pandoc/convert) e logar mapeamento.
24.  Padronizar encodings para UTF-8 e normalizar quebras de linha (LF) em lote.
25.  Extrair texto de `.pdf` com OCR seletivo e salvar em `ocr_text/`.
26.  Remover caracteres de controle e BOM; registrar diffs em `clean_diffs.jsonl`.
27.  Dividir **arquivos muito grandes** em shards (`≤5MB`) com sobreposição configurável.
28.  Detectar idioma por shard e registrar em `lang_map.csv`.

6) Deduplicação & near-dup
--------------------------

29.  Deduplicar por hash (exatos) e mover redundâncias para `dedup/quarantine/`.
30.  Calcular **simhash/minhash** por shard e agrupar near-dups em `near_dups.csv`.
31.  Selecionar representante de cada cluster e arquivar remanescentes.
32.  Emitir span de **redução** (percentual antes/depois).

7) Limpeza semântica (texto)
----------------------------

33.  Remover boilerplate (assinaturas, banners, rodapés repetidos).
34.  Enxugar whitespace, linhas vazias sequenciais e tabelas ilegíveis.
35.  Normalizar datas, números, moedas (ISO) quando aplicável.
36.  Padronizar cabeçalhos e seções (H1–H6) em `.md` gerado.
37.  Validar legibilidade mínima (tamanho e tokens) e descartar ruído.

8) PII masking efetivo
----------------------

38.  Aplicar mascaramento determinístico (e.g., `hashid(PII)`) conforme política.
39.  Marcar trechos mascarados com **spans** e offsets (para reversão sob autorização).
40.  Validar taxa de falso-positivo/negativo com amostras rotuladas.
41.  Reprocessar lotes com score de risco alto até ficar ≤ threshold.

9) Classificação temática & taxonomias
--------------------------------------

42.  Classificar por tema (produto, jurídico, RH, cliente) com classificador leve.
43.  Atribuir **ontologias internas** (taxonomias) em `topic_map.json`.
44.  Gerar **índice de consulta** por tema/departamento/permissão.

10) Enriquecimento (NER/links/citações)
---------------------------------------

45.  Extrair entidades (pessoas, org, contratos, IDs) e salvar em `ner_entities.parquet`.
46.  Linkar entidades a **registros mestres** (CRM/ERP) e registrar resoluções.
47.  Identificar **referências cruzadas** entre documentos e montar grafo (`refs.graphml`).
48.  Detetar **citações normativas** (leis, padrões) e salvar em `norm_refs.csv`.

11) Qualidade & filtros
-----------------------

49.  Calcular **perplexidade/entropia** por shard e remover extremos.
50.  Score de utilidade (heurística + regra de negócio) e filtrar < limiar.
51.  Auditoria de 1% amostral por humano: aprovar/reprovar com motivo.
52.  Registrar **causas de descarte** em `reject_reasons.jsonl`.

12) Versionamento & snapshots (v1, v2…)
---------------------------------------

53.  Fechar versão `v1` no DataTrack com `manifest_v1.json`.
54.  Gerar **diff v0→v1** (adicionados, removidos, alterados).
55.  Assinar manifesto (ed25519) e armazenar chave em **Vault**.
56.  Criar `v1.snapshot` criptografado para recuperação rápida.

13) Controle de acesso & Vault
------------------------------

57.  Aplicar **RLS** por departamento/projeto/confidencialidade.
58.  Encriptar shards com PII/segredo no **ArtifactVault (AES-256-GCM)**.
59.  Emitir **chaves por minicontrato** (escopo/budget/expiração).
60.  Logar todos os acessos (who/when/what) em `access_audit.parquet`.

14) Indexação para busca semântica
----------------------------------

61.  Gerar embeddings (modelo interno) por shard e persistir em `embeddings.vec`.
62.  Construir índice vetorial (HNSW/IVF) com metadados e ACL embutidos.
63.  Criar índices de palavra-chave (BM25) para fallback.
64.  Validar latência P95 e recall em queries de teste.

15) Regras de governança (minicontratos)
----------------------------------------

65.  Registrar **política de uso** por conjunto (training/serving/permissões).
66.  Anexar **licenças internas** (dataset\_hotel\_faq: academic etc.).
67.  Exigir assinaturas (PI/owner) para liberar acesso **diamante**.
68.  Integrar com **GovernancePanel** para aprovações.

16) Mineração de **spans diamante**
-----------------------------------

69.  Definir critérios (veracidade, reprodutibilidade, impacto) em `diamond_rules.yaml`.
70.  Executar minerador em cima de versões validadas (v1/v2…).
71.  Avaliar spans candidatos com **tests de não-colapso** (replays).
72.  Atribuir **valor** (score/€ estimado) e registrar em `diamond_index.parquet`.
73.  Assinar e selar spans diamante no Vault (cadeia de custódia).

17) Publicação interna (consulta/serving)
-----------------------------------------

74.  Expor API de consulta por tema/entidade/contrato, com RLS.
75.  Habilitar **AgentChain** para responder com fonte e span ID.
76.  Registrar todas as queries/answers como spans de uso.
77.  Monitorar **drift de uso** e lacunas de conteúdo.

18) Relatórios & auditoria
--------------------------

78.  Gerar relatório semanal: ingestões, limpezas, descartes, PII, versões, acesso.
79.  Relatório de **diamantes**: novos, valor acumulado, consumo em treino.
80.  Exportar **proveniência** completa (`provenance_report.zip` com `versions.json`).
81.  Publicar sumário no Painel (admin + stakeholders).

19) Ciclo contínuo (rotinas)
----------------------------

82.  Agendar varredura incremental (N horas) com **watcher de mudanças**.
83.  Rodar OCR apenas para PDFs recém-entrados (delta detectado).
84.  Propagar **mutações** (masking/clean) mantendo linters e diffs.
85.  Reindexar embeddings apenas para shards afetados (dirty set).
86.  Atualizar DataTrack para `v{N+1}`, emitir diffs e assinar.

20) Backups & recuperação
-------------------------

87.  Backup diário de `datatrack.meta`, `versions.json`, índices e snapshots.
88.  Testar **restore** mensal (table-top + simulado real) com checksums.
89.  Guardar chaves do Vault em HSM/KMS e testar rotação/recuperação.
90.  Documentar **RTO/RPO** e validar contra objetivos.

21) Conformidade & riscos
-------------------------

91.  Executar scanner de compliance (PII, licenças, export control) por versão.
92.  Registrar desvios e planos de correção com prazos.
93.  Bloquear publicação de versões com violação **crítica**.
94.  Rodar **tabela de risco** trimestral (probabilidade × impacto).

22) Integração com Treino (Task List 2)
---------------------------------------

95.  Exportar **splits** (train/dev/test) com semente institucional e manifestos.
96.  Fornecer **checks de integridade** (hash, contagem, tokens) para LLMEngine.
97.  Entregar **catálogos** (temas/entidades/licenças) para condicionamento do treino.
98.  Injetar spans diamante como **cotas** no sampler do pretraining.
99.  Emitir span de **handover** (Ativos → Treino) com assinatura.

23) Painel & UX
---------------

100.  Exibir mapa de versões, diffs, ACL, PII e estado de Vault por dataset.
101.  Painel de mineração: fila de candidatos, aprovações, valor, histórico.
102.  Buscador com filtro por confidencialidade/tema/data/owner.
103.  Drill-down de qualquer documento até **shard → span → origem**.

24) Medição de sucesso (KPI)
----------------------------

104.  % de arquivos inventariados vs. universo estimado (cobertura).
105.  Taxa de deduplicação/near-dup (%) por versão.
106.  Taxa de PII alto→baixo após masking (Δ risco).
107.  Lead time médio: entrada → versão liberada.
108.  Qtd/valor de spans diamante por semana.
109.  Incidentes de acesso negado/permitido incorretamente (zero como alvo).
110.  Reprodutibilidade: % de replays idênticos (não-colapso).

25) Documentação viva
---------------------

111.  Atualizar `DATA_README.md` com fluxos, políticas, exemplos, SLAs.
112.  Versionar `class_policy.yaml`, `diamond_rules.yaml`, `pii_masks.yaml`.
113.  Registrar decisões de curadoria (ADR) e porquês.
114.  Checklist de **onboarding** para novos curadores/operadores.

26) Encerramento/arquivamento
-----------------------------

115.  Arquivar versões antigas em storage frio com manifesto assinado.
116.  Marcar datasets “legado” com banner de depreciação e data limite.
117.  Planejar expurgo conforme retenção legal e políticas internas.

* * *

### Observações rápidas

*   Todas as etapas devem **emitir spans** (proveniência total) e ser reversíveis (snapshots/diffs).
*   Itens com PII/segredo devem ser **Vault-first**; acessos passam por **GovernancePanel** e minicontrato.
*   O **DataTrack** é o “livro-razão” dos ativos; nenhuma mutação fora dele.

Se quiser, eu transformo essa lista em:

*   YAML executável de pipeline (para o **LogLine-Pipeline**),
*   um **CSV** para importar no seu gestor de tarefas,
*   ou um **checklist Markdown** pronto para o painel.

## Prompt:
Ao final, espera-se também um arsenal de ferramentas de treinamento em logline. Tem a previsão de quais serão elas ?

## Response:
Pensado para 47s

A questão do usuário busca uma lista abrangente de ferramentas para integração no LogLine (parte do projeto LLM Lab). Precisarei abordar desde ferramentas a comandos, métricas e governança, sendo detalhado, mas sem ultrapassar o nível de profundidade que possa ser excessivo. A chave está em equilibrar as diretrizes e preferências sobre o estilo.

O usuário prefere respostas detalhadas, então preciso apresentar uma lista substancial e moderada, sem sobrecarregar. Vou incluir ferramentas como datasets, tokenizadores, avaliadores, comparadores e técnicas específicas para treinamento de LLM, alinhamento e desempenho de inferência. Vou também sugerir comandos CLI, mantendo a clareza.

Preciso estruturar as ferramentas no formato de CLI e API, com exemplos em YAML. Elas serão agrupadas por categorias: Dados, Tokenização e Vocabulário, e Amostragem/Currículo. Cada ferramenta, como "data.ingest", "tokenizer.train" ou "safety.redteam", terá comandos específicos. Além disso, vou incluir métricas de qualidade relacionadas ao painel de governança.

Preciso definir diferentes módulos de treinamento, incluindo pré-treinamento (causal LM), fine-tuning supervisionado (SFT), instrução/chat templates e pós-treinamento com DPO, ORPO e RLAIF. Também vou considerar distilação de conhecimento, quantização e avaliações, além de segurança e governança, como controle de riscos e conformidade de licenças.

Pronto

Abaixo está a **previsão do arsenal de ferramentas de treinamento em LogLine** (headless-first, pronto para spans/CLI e GovernancePanel). Organizei por categorias, sempre com: **nome (namespace.tool)** → **o que faz** → **CLI** → **snippet de span** → **artefatos** / **governança** quando aplicável.

* * *

LogLine Train Kit — Arsenal Previsto (v0)
=========================================

A) Dados & Preparação (DataTrack-first)
---------------------------------------

1.  **data.ingest** — ingere arquivos/manifestos em datasets versionados.  
    CLI: `logline data ingest --dataset corp_v1 --manifest manifest.json`  
    Span:

```yaml
- span: { id: ingest_corp, tool: data.ingest, args: { dataset: "corp_v1", manifest: "manifest.json" } }
```

Artefatos: `versions.json`, `datatrack.meta`. Governança: licenças exigidas.

2.  **data.clean** — normaliza encodings, remove boilerplate, corrige quebras.  
    CLI: `logline data clean --dataset corp_v1 --rules clean.yaml`
3.  **data.ocr** — OCR seletivo para PDFs/imagens com diff auditável.  
    CLI: `logline data ocr --dataset corp_v1 --delta`  
    Artefatos: `ocr_text/`, `clean_diffs.jsonl`.
4.  **data.pii\_mask** — mascaramento determinístico (reversível via Vault).  
    CLI: `logline data pii-mask --policy pii_masks.yaml`  
    Span:

```yaml
- span: { id: mask, tool: data.pii_mask, args: { dataset: "corp_v1", policy: "pii_masks.yaml" } }
```

Governança: exige minicontrato se `pii_risk>threshold`.

5.  **data.shard** — sharding ≤5 MB com sobreposição, mapeamento de offsets.  
    CLI: `logline data shard --max-mb 5 --overlap 200`
6.  **data.dedup** — deduplicação hash + near-dup (simhash/minhash).  
    CLI: `logline data dedup --dataset corp_v1`
7.  **data.split** — geração de **splits** (train/dev/test) com semente institucional.  
    CLI: `logline data split --seed 42 --ratios 0.97,0.02,0.01`
8.  **data.mix** — mistura/ponderação de múltiplos datasets com cotas por tema/licença.  
    CLI: `logline data mix --mix mix.yaml`  
    Artefatos: `mix.manifest.json`.
9.  **data.diamond\_inject** — injeta spans “diamante” como exemplares de alto valor.  
    Governança: requer aprovação do PI.  
    CLI: `logline data diamond-inject --index diamond_index.parquet`

* * *

B) Tokenização & Template
-------------------------

10.  **tokenizer.train** — treina SentencePiece/BPE + auditoria de vocabulário.  
    CLI: `logline tok train --data shards/ --size 50k --type bpe`
11.  **tokenizer.audit** — detecta tokens problemáticos/sensiveis e sugere merges.  
    CLI: `logline tok audit --model sp.model`
12.  **chat.templates** — registro/validação de templates (chat/instruction).  
    CLI: `logline chat templates add --name llama3 --file template.hbs`

* * *

C) Amostragem & Currículo
-------------------------

13.  **sampler.build** — sampler interleaved (by topic, length, recência, licença).  
    CLI: `logline sampler build --mix mix.manifest.json --policy curriculum.yaml`
14.  **curriculum.schedule** — cronograma de dificuldade (length↑, reasoning↑).  
    CLI: `logline curriculum schedule --stages stages.yaml`
15.  **aug.text** — augmentations leves (paráfrase neutra, ordem, marcação citacional).  
    CLI: `logline aug text --policy aug.yaml`  
    Governança: nunca remove citações obrigatórias.

* * *

D) Treino Principal
-------------------

16.  **train.pretrain** — treino causal LM (FP16/BF16/QLoRA quando aplicável).  
    CLI: `logline train pretrain --cfg pretrain.yaml`  
    Span:

```yaml
- span: { id: pt1, tool: train.pretrain, args: { config: "pretrain.yaml", tokens_target: 8e9 } }
```

Artefatos: checkpoints + `train_curves.jsonl`.

17.  **train.sft** — fine-tune supervisionado em dados de instrução/diálogo.  
    CLI: `logline train sft --cfg sft.yaml`
18.  **train.continue** — retoma de checkpoint com guardrails de divergência.  
    CLI: `logline train continue --ckpt ckpt_012345 --cfg resume.yaml`
19.  **train.multitask** — MMiX (code+math+reasoning+docs) com pesos dinâmicos.  
    CLI: `logline train multitask --mix mix.yaml --sched dynamic.json`

* * *

E) Pós-treino / Alinhamento
---------------------------

20.  **pref.collect** — coleta de preferências (A/B) com operadores ou RLAIF.  
    CLI: `logline pref collect --taskset tasks.json --mode rlaif`
21.  **train.dpo / train.orpo / train.ipo** — otimização por preferências (sem rollout).  
    CLI: `logline train dpo --pairs pairs.parquet`
22.  **rl.rollout** — geração de rollouts com crítico de recompensa (opcional).  
    CLI: `logline rl rollout --policy ckpt_best --reward cfg_reward.yaml`
23.  **rl.train** — atualização da policy com PPO/GRPO quando necessário.  
    Governança: budget gate (custo/energia) ativo.  
    CLI: `logline rl train --cfg ppo.yaml`
24.  **distill.kd** — distilação professor→aluno (logits/soft targets).  
    CLI: `logline distill kd --teacher t.ckpt --student s.cfg`

* * *

F) Segurança, Ética & Conformidade
----------------------------------

25.  **safety.redteam** — geração/execução de ataques controlados (prompt suite).  
    CLI: `logline safety redteam --suite rt_v1.yaml`
26.  **safety.guardrails** — inserção/validação de políticas (regex, classifiers, tools).  
    CLI: `logline safety guardrails --policy rails.yaml`
27.  **compliance.scan** — checagem de licenças/PII/export control por versão.  
    CLI: `logline compliance scan --dataset corp_v1`
28.  **leaktest.mem** — detecção de memorização (canary strings / recall@k).  
    CLI: `logline safety leaktest --canaries canary_set.json`

* * *

G) Evals & Métricas
-------------------

29.  **eval.bench** — harness padronizado (MMLU, GSM8K, BBH, HellaSwag...).  
    CLI: `logline eval bench --suite core_v1 --model ckpt_best`
30.  **eval.rag** — avalia groundedness/citação/latência em pipelines RAG.  
    CLI: `logline eval rag --cfg rag_eval.yaml`
31.  **eval.hallucination** — taxa de alucinação (judge LLM + verificador citacional).  
    CLI: `logline eval hallucination --set truthset.jsonl`
32.  **eval.bias\_safety** — viés, toxicidade, jailbreak resistance.  
    CLI: `logline eval bias --suite bias_v1`
33.  **eval.cost\_carbon** — custo (€), energia e estimativa de CO₂ por job.  
    CLI: `logline eval cost --from spans:pt1`
34.  **eval.ab** — comparador A/B integrado ao **ABComparator.jsx**.  
    Span:

```yaml
- span: { id: compare, tool: eval.ab, args: { models: ["ckpt_A","ckpt_B"], dataset: "vv_eval" } }
```

* * *

H) Compactação, Deploy & Packaging
----------------------------------

35.  **quantize.gguf** — quantização GGUF/INT4-8; auditoria de perda.  
    CLI: `logline pack quantize --ckpt ckpt_best --format gguf --bits 4`
36.  **compile.mlx** — build otimizado para Metal/MLX (Mac mini).  
    CLI: `logline pack compile-mlx --ckpt ckpt_best`
37.  **serve.local** — servidor local com tracing/telemetria e RLS.  
    CLI: `logline serve local --model ckpt_best.gguf`
38.  **pack.modelcard** — gera **Model Card** + **ProvenanceReport** assinados.  
    CLI: `logline pack modelcard --ckpt ckpt_best --out modelcard.md`
39.  **bundle.export** — empacota pesos + manifests + evals em `report.zip`.  
    CLI: `logline bundle export --sign --format zip`

* * *

I) Anotação & Sintéticos (controlados)
--------------------------------------

40.  **annotate.loop** — ciclo HITL com guidelines versionadas.  
    CLI: `logline annotate loop --project sft_v1`
41.  **synth.generate** — dados sintéticos com **citação obrigatória** ao seed.  
    CLI: `logline synth generate --seedset seed.parquet --policy synth.yaml`  
    Governança: marcação “synthetic:true” e proveniência.
42.  **cot.rewriter** — reescritas cadeias-de-pensamento **ocultáveis** (no-leak).  
    CLI: `logline synth cot-rewriter --policy cot.yaml`

* * *

J) Observabilidade & Reprodutibilidade
--------------------------------------

43.  **obs.trace** — coleta de métricas/curvas/telemetria (tensorboard-like).  
    CLI: `logline obs trace --job pt1 --stream`
44.  **replay.manifest** — reexecução determinística (seed, versões, mix).  
    CLI: `logline replay manifest --file manifest_v1.json`
45.  **cost.governor** — limite de custo/tempo/energia por minicontrato.  
    CLI: `logline cost governor --budget 100 --pi pi@lab.edu`
46.  **fleet.scheduler** — orquestra jobs (fila, prioridade, paralelismo seguro).  
    CLI: `logline fleet schedule --cfg fleet.yaml`

* * *

K) RAG & Ferramentas Especializadas
-----------------------------------

47.  **rag.index** — construção de índices híbridos (HNSW + BM25) com ACL embutida.  
    CLI: `logline rag index --dataset corp_v1 --out idx_rag_v1`
48.  **rag.distill** — distilação do comportamento RAG (citations-first).  
    CLI: `logline rag distill --sessions logs/`
49.  **rag.guard** — enforcement de “citation-or-silence”.  
    CLI: `logline rag guard --policy cite_or_silent.yaml`

* * *

L) AlphaFold Lab (sobre a mesma infraestrutura)
-----------------------------------------------

50.  **protein.fasta\_lint** — valida FASTA e normaliza headers.  
    CLI: `logline protein fasta-lint --in seqs.fasta`
51.  **protein.msa\_build** — integra MSA (local/serviço) com cache e proveniência.  
    CLI: `logline protein msa --fasta seqs.fasta`
52.  **alphafold.predict** — execução AF (AF2/AF3-like) com seeds e perfis.  
    CLI: `logline af predict --cfg af.yaml`  
    Governança: classificado como “diamante” por padrão.
53.  **af.eval** — PAE/RMSD/lDDT + dashboards (liga com **AfMetricsDashboard.jsx**).  
    CLI: `logline af eval --pdb out.pdb --json out.json`
54.  **af.bundle** — pacote reproduzível (inputs, params, PDB, métricas, seeds).  
    CLI: `logline af bundle --sign`

* * *

M) Integração com UI do Science Workspace
-----------------------------------------

*   **PromptDesigner.jsx** consome: `chat.templates`, `sampler.build`, `eval.ab`.
*   **DatasetRegistry.jsx** consome: `data.*`, `data.mix`, `data.split`, `data.diamond_inject`.
*   **ABComparator.jsx** consome: `eval.ab`, `pref.collect`.
*   **SpanNotebook.jsx** dispara qualquer `tool:*` acima (simulate→approve→execute).
*   **GovernancePanel.jsx** aplica gates de `cost.governor`, `data.pii_mask`, `safety.guardrails`.
*   **ArtifactVault.jsx** sela saídas de `train.*`, `alphafold.predict`, `data.pii_mask`.

* * *

Exemplo de pipeline (treino curto instrução → A/B → quantização)
----------------------------------------------------------------

```yaml
# train_llm_short.logline
- span: { id: ingest, tool: data.ingest, args: { dataset: "vv_instruct_v1", manifest: "manifest.json" } }
- span: { id: clean, tool: data.clean, args: { dataset: "vv_instruct_v1", rules: "clean.yaml" } }
- span: { id: split, tool: data.split, args: { dataset: "vv_instruct_v1", seed: 42, ratios: [0.98,0.01,0.01] } }
- span: { id: sft, tool: train.sft, args: { config: "sft.yaml", max_steps: 3000, cost_limit_eur: 20 } }
- span: { id: eval_core, tool: eval.bench, args: { suite: "core_v1", model: "ckpt_sft" } }
- span: { id: ab, tool: eval.ab, args: { models: ["ckpt_sft","baseline"], dataset: "vv_eval" } }
- span: { id: q4, tool: quantize.gguf, args: { ckpt: "ckpt_sft", bits: 4 } }
- span: { id: pack, tool: bundle.export, args: { sign: true, format: "zip" } }
```

* * *

Governança (onde cada ferramenta “para”)
----------------------------------------

*   **PII alto ou tool sensível** → trava no **GovernancePanel** antes de `execute`.
*   **Budget** (€/energia/tempo) → `cost.governor` injeta limites; `Runtime.simulate` expõe estimativas.
*   **Diamante** (e.g., `alphafold.predict`, `data.diamond_inject`) → exige dupla assinatura (PI + Operações).

* * *

KPIs atrelados ao arsenal
-------------------------

*   **Δ alucinação** (eval.hallucination) vs baseline.
*   **€/token treinado** (eval.cost\_carbon) com teto por minicontrato.
*   **Reprodutibilidade** (replay.manifest) P95 idêntica.
*   **Cobertura de citabilidade** (rag.eval + rag.guard).
*   **Incidentes bloqueados por rails** (safety.guardrails) = zero vazamentos PII.

* * *

Se quiser, já te entrego **os arquivos-base**:

1.  `pretrain.yaml`, `sft.yaml`, `curriculum.yaml`, `mix.yaml`
2.  `rails.yaml`, `pii_masks.yaml`, `stages.yaml`, `af.yaml`
3.  `train_llm_short.logline` (o do exemplo acima)

Diz qual você prefere ver primeiro e eu já escrevo completo.



---
Powered by [ChatGPT Exporter](https://www.chatgptexporter.com)