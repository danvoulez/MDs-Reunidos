# VV SISTEMA – MANUAL TÉCNICO DE LÓGICA E FUNCIONAMENTO DAS ESCALAS

**Versão:** 2025  
**Formato:** Markdown Estendido  
**Desenvolvido por:** VoulezVous.clube + NodeJS Copilot  
**Aplicação:** Produção controlada com supervisão humana  

---

## 00. Introdução Geral

O VV Sistema é um organismo digital voltado à gestão de turnos. Ele não foi criado para substituir o humano, mas para **organizar o caos das escalas com inteligência, delicadeza e memória de longo prazo**.

Baseado em um modelo LLM treinado com as regras e valores internos da organização, o sistema se propõe a:

- Sugerir escalas éticas e equilibradas  
- Antecipar conflitos e repetições viciadas  
- Reduzir custos sem sacrificar o bem-estar  
- Incentivar comportamentos saudáveis de equipe  
- Proteger a fluidez da operação, dia após dia

**Importante:** o sistema **assiste**.  
Quem **decide** é sempre você.

---

## 01. Estrutura de Turnos e Papéis

### Turnos padrão (diários):

- **00:00 - 08:00**  
- **08:00 - 16:00**  
- **16:00 - 23:59**

### Cada turno exige:

- 1 funcionário do tipo **Mesa**  
- 1 funcionário do tipo **Estafeta**

### Regras fixas:

- Um colaborador é sempre **Mesa ou Estafeta**, nunca ambos  
- A escala exibe ambos os grupos, com destaque visual separado  
- A rotação é incentivada entre horários, mas não entre papéis

---

## 02. O Papel do LLM Office

O LLM Office é o cérebro estratégico do sistema. Sua função não é mandar, mas **analisar, sugerir e justificar**.

### O que ele faz:

- Processa o histórico das últimas 2 a 4 semanas  
- Aplica regras definidas pela gestão  
- Considera variáveis humanas e operacionais  
- Gera sugestões de escala com base em ética, lógica e custo  
- Aponta repetições, erros, padrões viciados  
- Simula impactos econômicos de cada alocação  
- Gera a escala final, pronta para validação humana

Toda ação do LLM Office é auditável, explicável e opcional.  
**Ele propõe. O humano escolhe.**

---

## 03. Score Oculto

Cada funcionário carrega um índice invisível: um **score de comportamento** que evolui com o tempo e influencia alocações futuras.

Esse score **não é mostrado ao usuário**, mas afeta:

- Sugestões de turnos  
- Leilões silenciosos  
- Priorização automática

### Critérios positivos:

- Aceitação de turnos difíceis  
- Participação no rodízio  
- Flexibilidade com exceções  
- Colaboração ativa nas trocas

### Critérios negativos:

- Cancelamentos de última hora  
- Recusas sistemáticas de horários impopulares  
- Duplas fixas recorrentes  
- Pouca variação de horário  
- Ausências sem justificativa

O score atua como **bússola silenciosa da justiça interna**.

---

## 04. Regras de Rodízio e Equilíbrio

Para manter a saúde da operação, o sistema aplica regras que garantem equilíbrio e diversidade de experiências.

### Regras obrigatórias:

- Mínimo de 2 folgas semanais por colaborador  
- Evitar repetição da mesma dupla em turnos seguidos  
- Rotacionar blocos horários (manhã, tarde, madrugada)  
- Distribuir turnos “menos desejados” entre todos  
- Seguir o padrão ideal: **4-2-3-1**

### Objetivos:

- Compartilhar a carga  
- Estimular empatia entre colegas  
- Reduzir zonas de conforto  
- Aumentar a resiliência da equipe

Rodízio não é castigo. É proteção contra a dependência.

---

## 05. Variáveis Consideradas na Distribuição

Ao montar a escala, o sistema leva em conta:

- Indisponibilidades fixas  
- Preferências (favoritos / evitar)  
- Número de turnos recentes  
- Presença em turnos do mesmo tipo  
- Recusas e trocas feitas recentemente  
- Score individual atualizado  
- Histórico de pontualidade  
- Custo dinâmico do turno  
- Demanda por horário  
- Equilíbrio geral da equipe

Nenhuma decisão é feita isoladamente — **tudo é ponderado.**

---

## 06. Leilão de Turnos Conflitantes

Quando múltiplos colaboradores demonstram interesse por um mesmo turno, o sistema ativa um **leilão silencioso**:

### Como funciona:

- Analisa score, histórico e rotatividade  
- Calcula uma probabilidade ponderada  
- Escolhe com base em mérito, não sorte  
- Nunca revela quem disputou  
- Mostra apenas um **“nível de calor” visual**  
  (escala amarela a laranja)

O leilão existe para evitar favoritismos e conflitos abertos.  
**Disputa existe — mas ninguém vê.**

---

## 07. Custos e Painel Econômico

Cada turno possui um valor que pode variar conforme a demanda, urgência e contexto.

### Exemplo de faixa:

- Piso: €60  
- Teto: €90  

### Fatores que alteram o valor:

- Proximidade (urgência = valor maior)  
- Rejeições anteriores  
- Turnos com baixa visibilidade  
- Feriados, vésperas e finais de mês

### Painel Administrativo:

1. Configurar piso e teto  
2. Ajustar sensibilidade ao tempo  
3. Controlar reação à demanda

No **modo automático**, o sistema ajusta tudo sozinho — e envia alertas caso ocorra alguma anomalia.

---

## 08. Visualização da Escala

A escala é apresentada com foco em **clareza e agilidade**.

### Formato:

- Tabela semanal: segunda a domingo  
- Colunas: turnos (00h, 08h, 16h)  
- Linhas: Mesas e Estafetas  
- Destaques: cor verde no nome do usuário ativo  
- “Nível de calor” para turnos disputados  
- Modo responsivo (mobile/tablet)  
- Exportação: PDF, HTML, app ou frontend direto

Também é possível ativar o **efeito de escrita ao vivo**  
(em modo animação) para reuniões ou apresentações.

---

## 09. Simulações e Testes

O sistema já passou por cenários simulados com:

- 100 escalas reais  
- Feriados e datas críticas de Lisboa  
- Colaboradores com restrições diversas  
- Ausências planejadas e emergenciais  
- Situações de escassez crítica  
- Cálculo de custos e saturação

### Métricas avaliadas:

- Balanceamento por pessoa  
- Score médio da equipe  
- Turnos não preenchidos  
- Custo total semanal/mensal  
- Sugestões de contratação extra

Simulações estão disponíveis no painel administrativo para análise preditiva.

---

## 10. Assistente LLM: Regras de Comportamento

O LLM Office opera com lógica explicável e postura imparcial.

### Ele é capaz de:

- Sugerir alocações com base em dados  
- Apontar conflitos antes que aconteçam  
- Explicar cada sugestão, passo a passo  
- Mostrar alternativas justas  
- Gerar relatórios por turno, semana ou mês  
- Responder perguntas como:
  > “Por que essa pessoa ficou fora da escala?”

### Ele **não**:

- Impõe decisões  
- Premia sem base  
- Atua sem justificativa

O LLM é **conselheiro, não chefe**.

---

## 11. Sessão Estratégica: Decisões de Design

**Princípios que guiam o sistema:**

- **Score invisível** → promove ética sem competição  
- **Rodízio ativo** → evita favoritismo e dependência  
- **Custo dinâmico** → responde à realidade operacional  
- **Turnos ingratos** → viram mérito oculto, não castigo  
- **Leilão silencioso** → protege a harmonia da equipe  
- **Auditoria total** → tudo é justificável, a qualquer hora  
- **Supervisão humana** → a decisão final é sempre da equipe

Esse sistema nasceu para resolver — sem criar ruído.  
Ele protege, orienta e cuida da operação como um colega invisível.

---

## Fim do Documento

- **Versão:** 1.0 (base para testes em produção)  
- **Desenvolvimento:** VoulezVous.clube + NodeJS Copilot  
- **Formato:** multiuso (.md, .pdf, microsite, integração frontend)  
- **Licença:** uso interno  
