# Esportare una chat dell'assistente IA in JSON (seme, 30-11-2026)

> **CONFLUITO il 01-12-2026** nel [piano unico](../plans/2026-12-01-assistente-pipe-e-foglie.md), fase A1.

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, per
> definire ogni dettaglio.

## L'idea

Il maintainer, 30-11-2026, durante il collaudo della dev.14 (il simbolo «Televisore» di CasaDomotica): «aggiungi un modo
semplice per esportare una chat IA come json per poterti condividere facilmente la sessione se serve».

Quel giorno la chat è arrivata alla sessione di sviluppo come **sette schermate**: domande, schede, foto, chiamate agli
strumenti, errori. Per capire un difetto servono anche le cose che le schermate tagliano: gli argomenti degli strumenti,
le risposte intere, il modello, i token, gli id delle foto.

## Cosa c'è oggi (da misurare quando si parte)

- La chat dell'assistente sta nel pannello «AI assistant» dell'IDE, anche dentro l'editor dei simboli (ambito
  «simbolo»), con i pulsanti di nuova chat e di chiusura in testata.
- Non c'è un pulsante per salvare la conversazione.

## Le domande per la sessione di plan

1. Dove sta il pulsante: nella testata del pannello della chat, accanto a «nuova chat».
2. Cosa contiene il file: i messaggi, le chiamate agli strumenti con argomenti e risultati, il modello, l'ambito, i
   token e il costo, la versione di SWS, l'ora. Le foto per riferimento (id e nome del file), non i byte.
3. Cosa resta fuori: chiavi, segreti del progetto, password nei risultati degli strumenti.
4. Il formato: un JSON con una versione, leggibile da una persona e da una sessione di sviluppo.
