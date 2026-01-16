# O que é a Tecnologia LogLine

A **LogLine** é uma tecnologia institucional viva.  
Ela não é um produto, nem uma biblioteca. É uma **linguagem de registro com consequência**, usada para dar forma, peso e rastreabilidade a qualquer gesto — humano, algorítmico ou acidental.

---

## Por que ela existe?

A maioria dos sistemas registra dados como ruído técnico.  
Logs sem autor. Erros sem consequência. Interações sem memória.  
É o mundo do “aconteceu, mas ninguém viu” — ou pior: “sabíamos, mas não registramos”.

A LogLine nasce contra esse modo de operação.  
Ela parte de uma premissa:

> **“Se não está registrado com intenção, não aconteceu.  
> Se está registrado, alguém responde.”**

---

## O que ela faz

A LogLine transforma cada evento em um **registro semântico com responsabilidade**, com estrutura mínima obrigatória e status rastreável.

Ela permite que humanos, bots, IAs e sensores falem a mesma língua institucional — e que essa língua seja compreendida por operadores, gestores e verificadores.

---

## A estrutura mínima (canônica)

Cada LogLine deve conter nove campos obrigatórios:

| Campo         | Significado                                                       |
|---------------|--------------------------------------------------------------------|
| `who`         | Quem fez ou iniciou o evento                                       |
| `did`         | O que foi feito — verbo claro e intencional                       |
| `this`        | Objeto da ação — o conteúdo, a entrega, o problema                |
| `when`        | Quando aconteceu — timestamp ISO ou tempo simbólico               |
| `confirmed_by`| Quem valida — humano, IA ou mecanismo de confiança                 |
| `if_ok`       | O que deve acontecer se confirmado                                 |
| `if_doubt`    | O que deve acontecer se houver dúvida                              |
| `if_not`      | O que deve acontecer se negado                                     |
| `status`      | Estado atual — valid, ghost, failed, pending, denied               |

---

## Cultura do registro e incentivo à completude

A LogLine não serve apenas para guardar o que foi feito.  
Ela existe para **criar cultura**.

- Cultura de responsabilidade sem sufocar
- Cultura de confiança sem rigidez
- Cultura de registro sem burocracia

Ela incentiva até o gesto incompleto:  
Se um humano toca um botão, mas não preenche tudo — **o sistema aceita, mas marca como `ghost`**.  
Esse registro incompleto **ainda assim é respeitado, exibido e processado.**

Todos os sistemas integrados à LogLine devem operar com:
- **Aceitação do incompleto**
- **Recuperação assíncrona**
- **Verificação posterior**
- **Promoção institucional do registro espontâneo**

---

## O papel da IA: observadora, corretora e testemunha

A LogLine é feita para ambientes com ou sem IA.  
Mas quando há IA, ela pode:

- Preencher campos ausentes
- Sugerir consequências
- Confirmar atos rotineiros
- Corrigir ambiguidades
- Analisar séries de eventos

Ela atua como **testemunha delegada da instituição.**

---

## Exemplo real

```json
{
  "who": "estafeta_92",
  "did": "confirmou entrega",
  "this": "caixa 00321 no cliente 203",
  "when": "2025-05-21T15:30:00Z",
  "confirmed_by": "auto",
  "if_ok": "enviar fatura",
  "if_doubt": "pedir foto de recebimento",
  "if_not": "abrir incidente",
  "status": "valid"
}
```

---

## Ghosts: os registros incompletos com dignidade

Um dos elementos mais simbólicos da LogLine é o **`status: ghost`**.  
Significa: “houve um gesto legítimo, mas sem completude”.  
O sistema aceita. Não rejeita. Não apaga. Mas também não valida ainda.

Ghosts podem ser:

- Finalizados por humanos
- Corrigidos por IAs
- Ignorados com responsabilidade
- Recuperados por ciclo noturno automatizado

Eles fazem parte da cultura da LogLine:  
> **registrar primeiro, entender depois, validar com consciência.**

---

## Conclusão

A LogLine é o que transforma um sistema em instituição.  
Ela é o fim do ruído. O fim do “não lembro”. O fim da ação sem trilha.  
Ela não é apenas um log — é a **língua oficial da consequência.**

Se um sistema fala LogLine, ele:
- Responde por seus atos
- Permite verificação
- Valoriza o gesto
- Protege o operador
- E ensina a pensar como instituição