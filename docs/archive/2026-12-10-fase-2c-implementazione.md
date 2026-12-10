# Fase 2c nel codice: editor, operatore sul telefono, pagina iniziale — piano

> Dal canvas della fase 2c (https://claude.ai/artifact/QAmbPtRqm7feJhpzDorW4o), approvato dal maintainer il 10-12-2026
> senza commenti: «procedi con l'implementazione di tutto fino alla fine». Piano padre:
> [aspetto grafico unificato](2026-12-06-aspetto-grafico-unificato.md), fase 2c. Sorgenti delle tavole:
> `sws/tmp/canvas-2c/project/` (`spec-editor`, `spec-op`, `note-codice`).

## Decisioni del maintainer (10-12-2026)

1. **Ramo**: `feat/fase-2c`, annidato su `feat/canvas-tokens` (la fase 2b, portata sopra `main` del 10-12). Le due
   rientrano in `main` dopo il collaudo.
2. **Palco del telefono solo da guardare**: sotto 600 px la pagina dell'integratore si guarda e si zooma, ma non comanda.
   I comandi passano dalla lista «In questa pagina» con «Tieni premuto» (1,5 s).
3. **Bordo dei campi nel tema chiaro**: `#8592a6` (3:1 sul bianco e su `#f8fafc`), solo per i campi.
4. **Fine lavoro**: push del ramo come `wip/<host>-<data>-fase-2c`; `main` non cambia.

## Area 1 — editor e Configurazione

1. Token delle aree dense in `ui/base.ts` (altezze 48/40/36/32/28/24, testo 13/12/11, titolo 20); token del bordo dei
   campi in `theme.ts`.
2. Barra di stato (`components/StatusBar.tsx`, 24 px): collegamento, pagina o scheda, cursore e selezione, avvisi del
   log, motore e schermo, ruolo, versione. Montata dall'editor e da Configurazione. Si spegne da ☰ › Vista e dalle
   preferenze dell'IDE (salvata nell'account).
3. Testata in quattro zone: ☰ col logo, nome del progetto col suo menù (`ProjectMenu.tsx`) e lo stato del salvataggio;
   gruppo del runtime; Viewer, Assistente, Deploy (unico primario); avatar. La pastiglia del log e la versione passano
   alla barra di stato. Sotto 1280 px Viewer e Assistente solo icona; a 800 px nel menù «⋯».
4. Menù senza voci doppie: ☰ vista, strumenti, dispositivo; progetto; runtime; utente con intestazione e scelte a
   segmenti.
5. Disposizioni: «Automatica» (sotto 1280 px il pannello proprietà sopra il foglio, pulsante «Proprietà») e
   «Concentrata» (albero e proprietà sopra il foglio, Esc chiude).
6. Configurazione: scelta «Pagine | Configurazione» in cima all'albero, punto ambra sulle schede con modifiche; testata
   fissa con briciole, titolo 20 px, aiuto dietro «?», Save col numero; barra verde che resta fino alla chiusura o alla
   modifica dopo; tabella dei tag con modifica in linea al clic e valore live con la qualità.

## Area 2 — operatore sul telefono

1. Segni ISA-18.2 degli allarmi (■ 1, ◆ 2, ● 3; pieno, bordato, tratteggiato), riconosci dalla riga, niente lampeggio
   sul telefono.
2. Collegamento: chip e banner, 3 s «Ricollego…», 10 s «Non collegato», tentativi a 2, 4, 8 s poi ogni 30 s, «Riprova
   ora»; al ritorno banner verde per 3 s.
3. Cornice dell'operatore sotto 600 px: testata 56 px, palco «Adatta»/«100 %», due dita e doppio tocco, sezioni
   Pagine · Allarmi · Trend · Altro.
4. «In questa pagina»: valori e comandi degli oggetti con un tag, con la qualità; comando con il foglio di conferma e
   «Tieni premuto».
5. Sezione Trend autonoma.
6. Pagina «per telefono»: un campo nuovo della pagina; sotto 600 px il viewer apre quella.

## Area 3 — pagina iniziale

`presentazione.html`: apertura in due colonne con il disegno «editor → pannello» in HTML e CSS, protocolli in Mono,
profili con lo stato sopra il pulsante, licenza e «Pronto a provarlo?» affiancati. Nessuno script inline.

## Chiusura

CHANGELOG, NOVITA (italiano e inglese), validatore (README e la pagina per telefono), manuale, voci di collaudo in
`STATUS.md`. Definition of done completa tranne la conferma del maintainer, che passa da `/test-changes`.

## Stato (10-12-2026, sera)

Aree 1, 2 e 3 fatte sul ramo `feat/fase-2c`: `e4ed332c`, `8de3e128`, `672a42e6`, `c31574ba`, `bb4b07f2` e il commit
dei documenti. Scostamenti: «Aggiorna runtime» resta «Aggiorna progetto» (lo stato non c'è nel codice); i tempi del
collegamento seguono la misura dei dati vecchi (5 e 10 s), i tentativi restano 1, 2, 4… 30 s; niente storico allarmi
e notifiche sul telefono; faceplate e griglie fuori da «In questa pagina»; la pagina per telefono si prova su una
copia del validatore (R1 e R6). Resta il collaudo, voci C1-C8 in `STATUS.md` e in `docs/COLLAUDI_IN_SOSPESO.md`.
