# La scheda Progetti: l'ordinamento salvato, e un ordinamento puro senza gruppi (seme, 12-12-2026)

> **Diventato il piano [quattro semi in una sessione](../plans/2026-12-13-quattro-semi-in-una-sessione.md)** il 13-12-2026,
> dopo la sessione di plan col maintainer (sessione B). Le decisioni stanno nel piano; questo file resta come referto.

Richiesta del maintainer, 12-12-2026, durante il collaudo della dev.47, in tre messaggi:
- «all'apertura della scheda progetti, l'ultimo ordinamento usato va salvato, di default deve essere ordinato con
  l'ultimo progetto usato come primo della lista»;
- «se faccio un ordinamento e non ho altri filtri abilitati l'ordinamento non deve distinguere la tecnologia WEB/LVGL e
  la risoluzione, deve essere un ordinamento puro»;
- «probabilmente ora che c'è il filtro e l'ordinamento non ha proprio senso dividere i progetti in gruppi».

**Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita e dedicata, per definire ogni
dettaglio.** Questo file è materiale di partenza, non un piano d'esecuzione.

## L'idea

1. La scheda Progetti si apre con l'ultimo ordinamento usato. La prima volta, senza niente di salvato, l'ultimo
   progetto usato sta in cima.
2. Un ordinamento è puro: un elenco solo, senza i blocchi per tecnologia (WEB/LVGL) e risoluzione. Il maintainer
   propende per togliere del tutto i gruppi, perché il filtro e l'ordinamento ci sono già.

## Cosa c'è oggi (misurato il 12-12-2026)

Tutto sta in `sws-editor/src/components/WelcomeScreen.tsx`, con due aspetti secondo la larghezza della finestra.

**Il primo aspetto è la finestra larga, da 1240 px in su** (`LARGHEZZA_COLONNE`, riga 182), con la tabella a colonne.
- Un clic sulla testata ordina (`sort`, riga 207). L'ordine lo fa `sortProjects` in
  `sws-editor/src/components/benvenuto/projectTable.ts:49`.
- Si ordina per nome, salvato, versione, motore, schermo, tag, sorgenti e dimensione. Manca una colonna «ultima
  apertura».
- **Il clic non si salva**: alla riapertura `sort` torna `null`, e vale il menu «Ordine» della finestra stretta, che
  qui non si vede.

**Il secondo aspetto è la finestra stretta**, col menu «Ordine»: nome, modifica, apertura.
- Il menu si salva nel browser (`localStorage`, chiave `sws.welcome.ordine`, righe 186 e 196-201).
- **Il default è `nome`**, non l'ultimo usato.

**I gruppi per tecnologia e risoluzione** (`raggruppa`, riga 104) sono una decisione del maintainer del 12-10-2026.
- La casella «Raggruppa» li accende (`raggruppaTech`, salvata in `sws.welcome.raggruppa`, spenta di default). Accesa
  una volta, resta accesa nel browser.
- Con i gruppi accesi l'ordinamento vale dentro ogni gruppo, e non sull'elenco intero.

**Due divisioni ci sono sempre**, anche senza gruppi:
- i progetti di altre aziende stanno in fondo. È una scelta del maintainer del 07-10-2026: la riga dice «da qui in giù
  non è tuo» a chi amministra la piattaforma (`senzaRaggruppare`, riga 126);
- dentro ogni blocco, un titolo per azienda, nell'ordine in cui le aziende compaiono (`perAzienda`, riga 157).

**«Ultimo usato» è `last_opened_ms`.** Viene dal registro dei progetti del server
(`sws-runtime/crates/sws-web/src/project_registry.rs`, `touch` a ogni apertura).
- Il registro è uno per istanza, non uno per utente. Nel cloud va in cima anche il progetto aperto da un altro utente.

## Le domande per la sessione di plan

- **Cosa si salva**: la chiave e la direzione della testata, il menu della finestra stretta, o un ordinamento solo
  per i due aspetti? Oggi sono due stati separati. Si salva nel browser, come oggi, o per utente sul server?
- **«Ultimo usato»**: per istanza, cioè il registro di oggi, o per utente? Una colonna «Aperto» nella tabella, per
  ordinare così anche col clic?
- **I gruppi**: si tolgono, con la casella «Raggruppa» e `raggruppa`, come propende il maintainer? Oppure un
  ordinamento li spegne finché è attivo? Che cosa conta come «altri filtri»: la ricerca, il filtro del motore, i
  filtri delle colonne?
- **Le aziende**: un ordinamento puro tiene lo stacco delle aziende altrui (scelta del 07-10-2026) e i titoli per
  azienda? Oppure i titoli per azienda diventano una colonna?
- **I test e il manuale**: i test di `raggruppa` e `senzaRaggruppare`, e la pagina della schermata di benvenuto nel
  manuale, se la descrive.
