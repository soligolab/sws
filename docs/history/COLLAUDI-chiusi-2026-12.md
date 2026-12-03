# Collaudi chiusi o superati — dicembre 2026

Il 02-12-2026 il maintainer chiede di fare ordine in [`COLLAUDI_IN_SOSPESO.md`](../COLLAUDI_IN_SOSPESO.md): 1902
righe, 325 voci aperte. Questo file tiene, **parola per parola**, le sezioni e le voci che sono uscite di là. Niente è
cancellato. Ogni sezione o voce sta sotto il suo titolo d'origine, e una riga «Motivo» dice perché è uscita, con la
prova.

I motivi sono cinque:

1. **CHIUSA**: tutte le voci sono spuntate, o il titolo dice «chiusa» o «validata».
2. **SUPERATA**: una sezione più nuova prova la stessa cosa, o il codice ha tolto il comportamento.
3. **NON RIPRODUCIBILE**: la voce è legata a un passaggio che si fa una volta sola.
4. **REGOLA RITIRATA**: la voce esiste solo per la regola di CasaDomotica del 16-10-2026, ritirata il 25-11-2026.
5. **DUPLICATO**: la voce dice che è stata spostata, e la voce di destinazione c'è.

Per riportare indietro una voce:

1. Copia la voce nella sua sezione di `COLLAUDI_IN_SOSPESO.md` (se la sezione non c'è più, copia anche il titolo).
2. Togli la voce e la sua riga «Motivo» da questo file.

I link del testo spostato sono quelli del file d'origine, relativi a `docs/`: da qui si aprono con `../` davanti.

## Collaudo 2.28.0-dev.13 sul WP630 (30-11-2026)

Pannello `user@wp630-a-p3-07a077.local`, aggiornato da `2.28.0-dev.4` a `2.28.0-dev.13` dopo aver tolto il blocco
dalla console; gateway sulla `2.28.0-dev.15`. Progetto `Slider_WP630`. Letture via ssh, azioni dall'IDE del cloud.

1. [x] Il blocco tolto (`update.cap` con `max: null`) e l'aggiornamento: i due strati di `sws-base` già sul pannello,
       pull di 13 s — confermato dal maintainer il 30-11-2026.
2. [x] A1, A8 (con la parte B della rc.30: «(Dato non valido)» nella legenda, web e LVGL), B2, rc.30 C e D: vedi la
       sezione qui sotto — confermati dal maintainer il 30-11-2026.

Anomalie, per il ramo `fix/collaudo-dev13`:
- [ ] il riquadro delle Novità (`boot/AggiornamentoRuntime.tsx`, `maxHeight: 180`) scorre ma non lo fa vedere: il
      maintainer ha creduto che le voci finissero alla decima;
- [ ] con PixsysOS 2.2.0 `SetRotation` non riavvia più il pannello (il maintainer: «ora la rotazione non forza il
      riavvio e deve essere chiesto specificatamente»): dopo la rotazione SWS deve chiedere il riavvio (`dbus::reboot`);
- [ ] il filtro della scheda Tags non trova il percorso di una foglia (`mcm280x_1.ingressi.ai1`);
- [ ] il nome di un ingresso, di una parte o di una bocca del simbolo cambia «_» in «-» senza dirlo: una riga sotto il
      campo dice la regola. Accettare «_» è il seme
      [«_» nei nomi dei simboli](archive/2026-11-30-trattino-basso-nei-nomi-dei-simboli.md).

Seme nato dal collaudo: [lo storico di una sola foglia](archive/2026-11-30-storico-per-foglia-di-una-variabile-strutturata.md).

Motivo: CHIUSA per le voci 1-2, spuntate il 30-11-2026. SUPERATA per le 4 anomalie: la sezione «Collaudo 2.28.0-dev.16» le prova di nuovo (voce 3 le Novità, voce 4 il riavvio dopo la rotazione, voce 2 il filtro delle foglie, passata il 30-11-2026, voce 5 la regola dei nomi).

## Collaudo 2.28.0-dev.14 (da fare, IDE nel cloud) — l'assistente dei simboli che disegna

3. [ ] Dopo la variante «accesa» la chat chiude il turno con una domanda e i pulsanti per andare avanti, non solo con
       «Done: your turn.». 30-11-2026: non passa — alla fine della bozza la chat chiude ancora con «Done: your turn.».

Motivo: SUPERATA. La sezione «Collaudo 2.28.0-dev.21» prova di nuovo la stessa cosa: «Dopo un disegno l'assistente chiude con una domanda e i suoi pulsanti, non con «Done: your turn.»».

## Collaudo 2.28.0-dev.11 (TC620 di casa, 29-11-2026) — le correzioni del collaudo della dev.10

Gateway di sws.soligo.net sulla dev.11 (`0a382540`). Sul TC620: «Fissa una versione…» → 2.28.0-dev.11 dall'IDE del cloud (la sessione, il 29-11 alle
14:13): esito «riuscito», stop della dev.10 in 45 ms senza SIGKILL. Dentro `9b2f47db`.

1. [x] Dopo l'aggiornamento lo schermo torna **web**, non LVGL: nel log «display: commutazione — voluto web, esito web». — confermato dal maintainer il 29-11-2026: «display: commutazione — voluto web, esito web» alle 14:13:55, viewer LVGL spento.
2. [x] La domanda «Confermare l'aggiornamento?»: «Più tardi» chiude la finestra **senza** chiedere l'accesso (dalla
       dev.10, rimandata). — confermato dal maintainer il 29-11-2026: «si chiude senza chiedere l'accesso».
3. [x] Sul trend del web col dito (Energy): **trascinare legge i valori** (la riga segue il dito, la pagina non cambia);
       **mezzo secondo fermo e poi trascinare** seleziona lo zoom; un tocco breve sulla legenda nasconde la traccia. — confermato dal maintainer il 29-11-2026: «legge i valori e lo zoom funziona».
4. [x] Nell'IDE del cloud, un progetto aperto direttamente sulla scheda Comunicazione (per esempio
       `collaudo-2911-rinominato/#config/protocols/sim-opcua`): nessun «unsaved», nessuna fascia del conflitto, e
       pagine e faceplate al loro posto. Poi la rinomina da lì: il progetto intero. — passa il 29-11-2026, verificato dalla sessione: aperto su Protocols senza «unsaved» né conflitto; rinominato da lì in `collaudo-2911-opcua3`, intero (2 pagine, 3 faceplate, immagine di boot).
5. [x] Connessione → «Connect» con una password sbagliata, nell'IDE in inglese: «Credentials refused by …» in inglese. — passa il 29-11-2026 con la variante senza password (la sessione non scrive password): «Connect» senza utente dà «… has its own users: enter the user and the password…» in inglese, stesso meccanismo a codice. La variante con la password sbagliata resta al maintainer.

Motivo: CHIUSA. Le 5 voci sono spuntate il 29-11-2026.

## Collaudo 2.28.0-dev.10 (TC620 di casa, 29-11-2026) — la media pesata nella KPI e le correzioni del 29-11

Gateway di sws.soligo.net sulla dev.10 (`1e1075a2`). Sul TC620: «Fissa una versione…» → 2.28.0-dev.10 dall'IDE del cloud (la sessione, con Chrome, il
29-11 alle 11:06): esito «riuscito», stop della dev.9 in 9 ms senza SIGKILL, quadlet senza `AutoUpdate`; poi il
maintainer ha confermato («Conferma e pulisci»: 1 immagine tolta, 721 MB). Dentro: `6abe332c` (media pesata) e `724700d7` (correzioni).

1. [x] Sullo schermo del TC620, un trend (Energy, «Potenze, ultime 24 ore»): **trascinare col dito** seleziona lo zoom,
       la pagina **non** cambia, e la selezione resta anche se il trend si aggiorna nel frattempo; «⟲» toglie lo zoom. — **passa** sul web (il maintainer, 29-11-2026: «lo zoom col dito funziona e la pagina non cambia»). **Anomalia:** sul web col dito il trascinamento fa subito lo zoom, e non si leggono più i valori; su LVGL trascinare legge e mezzo secondo fermo fa lo zoom. Da allineare (ramo `fix/collaudo-dev10`).
2. [x] I trend di Energy **non** salgono più da 0 al bordo sinistro: la linea comincia dove comincia lo storico. — confermato dal maintainer il 29-11-2026.
3. [ ] La domanda «Confermare l'aggiornamento?» (arriva dopo il passaggio alla dev.10): «Più tardi» chiude la finestra
       **senza** chiedere l'accesso; «Conferma e pulisci» resta com'è. La domanda torna al prossimo avvio della pagina. — 29-11-2026: **rimandata**: il maintainer aveva già risposto («Conferma e pulisci») prima della prova. Alla prossima versione.
4. [x] Nell'IDE del cloud, una KPI con «Mostra la media della finestra»: sotto il valore «media 1 h: …», nell'editor e
       sul pannello. Il maintainer sceglie in quali KPI di CasaDomotica (proposte: carico, RAM usata, rete), con la copia
       di sicurezza prima. — **passa** sul viewer web del pannello il 29-11-2026, verificata dalla sessione: «media 1 h: 2.3» sotto «Carico 1 min», «3.2 kB/s» e «51.9 kB/s» sotto la rete. In CasaDomotica (TC620_Verticale) accesa su sette KPI (carico ×2, RAM usata, rete ×4), copie `*.prima-media-kpi-20261129`. Nell'editor del cloud media e variazione non compaiono: le statistiche le dà lo storico del container del cloud, vuoto (le sorgenti lì non girano).
5. [ ] Nel cloud, rinominare il progetto aperto stando su una scheda di configurazione (per esempio Comunicazione): dopo
       la rinomina il progetto è intero, senza «unsaved» (progetto di prova `collaudo-2911-demo2`). — 29-11-2026: **non passa**: la fascia del conflitto e «Not saved: Protocols» ci sono ancora, anche solo aprendo il progetto sulla scheda Protocols. La causa vera: l'IDE legge il progetto due volte al caricamento, e la seconda lettura dà a `project.sources` un array nuovo con lo stesso contenuto; la scheda aperta confrontava la bozza col valore nuovo. Corretto nel ramo `fix/collaudo-dev10` (il confronto con l'ultimo valore applicato).
6. [x] (LVGL, quando c'è un pannello LVGL) lo zoom del trend col dito non si perde a un ridisegno; «Più tardi» chiude
       senza accesso. — lo zoom **passa** sul TC620, che dopo l'aggiornamento era finito in LVGL (il maintainer: «la selezione resta e lo zoom funziona»). «Più tardi» non provato.
7. [ ] **Anomalia: dopo l'aggiornamento lo schermo è finito su LVGL**, con il progetto che chiede il web. Il log:
       «display: commutazione — voluto web, esito ripiego_lvgl: il browser non è attivo dopo l'avvio». `commuta()` aspetta
       2 s dopo `StartUnit`, che torna prima che il servizio sia partito; Chromium è partito 3 s dopo. Rimesso in web con un
       deploy (11:20, esito «web»). Da correggere nel ramo `fix/collaudo-dev10`.
8. [ ] (piccola) **«credenziali rifiutate da … l'utente «admin» non esiste o la password è sbagliata»** in italiano in
       un IDE in inglese (Connessione → Connect).

Motivo: CHIUSA per le voci 1, 2, 4 e 6, spuntate il 29-11-2026. SUPERATA per le voci 3, 5, 7 e 8: la sezione «Collaudo 2.28.0-dev.11» (sopra in questo file) le prova di nuovo e le passa il 29-11-2026. La voce 3 è la sua voce 2, la voce 5 è la sua voce 4, la voce 7 è la sua voce 1, la voce 8 è la sua voce 5.

## Collaudo del 29-11-2026 (TC620 di casa e cloud, `/chiudi-plan-aperti`) — i piani del 24-25-11 e le anomalie nuove

2. [ ] **La rinomina nel cloud mostra un progetto vuoto** (voce 15 della dev.3, sopra): subito dopo la rinomina l'IDE
       mostra «Page 1», «unsaved» e una falsa fascia di conflitto; resta così anche con F5; dall'elenco dei progetti è
       intero. **Causa e correzione** (ramo `fix/collaudo-2911`): la rinomina tiene la scheda aperta nell'indirizzo, e la
       scheda Protocols montata prima del progetto si diceva «non salvata»; lo store teneva allora la pagina vuota.
       Da provare sulla dev.10.

Motivo: SUPERATA. La voce 4 della sezione «Collaudo 2.28.0-dev.11» (in questo file) prova di nuovo la rinomina dalla scheda Comunicazione, e passa il 29-11-2026.

3. [ ] **«Più tardi» nella conferma dell'aggiornamento chiede l'accesso admin** («Applying the update needs a panel
       administrator») nel viewer web del pannello, e intanto il pulsante «Conferma e pulisci» diventa «Aggiornamento
       avviato…», che non è vero. Il maintainer: ««Più tardi» chiude solo la finestra». Corretto nel ramo
       `fix/collaudo-2911`, sul web e su LVGL. Da provare sulla dev.10.

Motivo: SUPERATA. La voce 2 della sezione «Collaudo 2.28.0-dev.11» (in questo file) la prova di nuovo, e passa il 29-11-2026: «si chiude senza chiedere l'accesso».

5. [ ] **A2 dei residui rc.30** (pagina Utenti: Zone un carattere alla volta con la virgola, Tab dopo il nome): da fare
       al maintainer, serve una password. Progetto di prova nel cloud: `collaudo-2911-opcua3` (ex `collaudo-2911-rinominato`).
       Spostata nella sezione «Al prossimo pannello nuovo o sul WP630».

Motivo: DUPLICATO. La voce dice «Spostata nella sezione «Al prossimo pannello nuovo o sul WP630»». Là è la voce 2 (A2), aperta.

6. [ ] **Il trend col dito** (dal maintainer, sullo schermo del TC620): trascinando col dito per lo zoom la pagina
       cambiava; e una selezione si perdeva quando il trend si ridisegnava, «c'è anche in LVGL». Col mouse funziona.
       Corretto nel ramo `fix/collaudo-2911` (web: eventi pointer con la cattura; LVGL: canvas non scorrevole). Da provare
       sulla dev.10, sul TC620 (web) e su un pannello LVGL.

Motivo: SUPERATA. Le voci 1 e 6 della sezione «Collaudo 2.28.0-dev.10» (web e LVGL) e la voce 3 della sezione «Collaudo 2.28.0-dev.11» la provano di nuovo, e passano il 29-11-2026. Le due sezioni sono in questo file.

## Collaudo 2.28.0-dev.6 (da fare, 28-11-2026, TC620 di casa) — l'immagine base, la versione a tendina

Piano [`2026-11-27-immagine-base-del-sistema.md`](archive/2026-11-27-immagine-base-del-sistema.md) e le voci 2-3 del
piano 2 qui sotto. Gateway di sws.soligo.net sulla dev.6 (`f17278e5`). Misurato su ghcr.io il 27-11: i primi due
strati della dev.6 sono quelli di `sws-base:2026.11.1` su arm64 e amd64; da un pannello sulla dev.5 l'arm64 scarica
38,8 MB su 200,2.

1. [x] L'aggiornamento del TC620 alla dev.6: il pull scarica solo gli strati di SWS. Da un pannello sulla 2.27.0 si
       scarica anche il sistema una volta (la 2.27.0 ha strati diversi, costruita su un'altra macchina); dalla
       dev.4 o dalla dev.5 no. — confermato dal maintainer il 28-11-2026: il TC620 dalla 2.27.0 alla dev.7 (canale Sviluppo), 10 strati su 11 in 79 s,
       come atteso da una 2.27.0.
2. [x] Il blocco di versione della console e «Fissa una versione…» dell'IDE: un menù a tendina, dalla più recente alla
       più vecchia, con «la più recente» e «quella che gira». — confermato dal maintainer il 28-11-2026 sul TC620.
3. [x] Le voci 2 e 3 del piano 2 qui sotto (togliere il blocco; «Fissa una versione…» e ritorno al canale). — confermato dal maintainer il 28-11-2026.

Motivo: CHIUSA. Le 3 voci sono spuntate il 28-11-2026.

## Collaudo della versione fissata e del blocco (27-11-2026, WP630) — piano 2 di `/chiudi-plan-aperti`

Piano [`2026-11-26-versione-fissata-e-blocco.md`](archive/2026-11-26-versione-fissata-e-blocco.md), codice dalla
dev.2. Pannello `wp630-a-p3-07a077.local` sulla dev.4, canale Sviluppo; gateway sulla dev.5; console e IDE del cloud.

1. [x] Il blocco alla dev.4 dalla console arriva al pannello (`update_cap.json` con `max`, `by`, `since_ms`; riga 79
       `update.cap` in `audit.jsonl`); l'IDE dice «Capped at 2.28.0-dev.4 by the platform administration» e non offre
       la dev.5, che è la testa del canale — confermato dal maintainer il 27-11-2026.
2. [x] Il blocco tolto dalla console: il pannello lo dimentica, la dev.5 torna disponibile. **Il WP630 resta bloccato
       alla dev.4** finché non si toglie il blocco (console → wp630-ufficio → «Version cap…» → «No cap»). — confermato dal maintainer il 28-11-2026 sul
       TC620: `update_cap.json` tolto, riga `update.cap` con `was`; l'IDE lo dice dopo una ricarica.
3. [x] «Fissa una versione…»: il pannello passa all'immagine fissata, senza `AutoUpdate`; poi si torna al canale. —
       confermato dal maintainer il 28-11-2026 sul TC620: `2.28.0-dev.7-arm64` senza `AutoUpdate`, riga `update.pin`; il ritorno a Sviluppo resta in
       attesa (`update_channel.json`), niente riavvio. Anomalia: un falso «Aggiornamento non riuscito», corretto nella
       dev.8.

Il maintainer farà i test 2 e 3 nel fine settimana sul TC620 di casa. Anomalia, già corretta sul ramo
`fix/scelta-versione` (squashato in `main` come `7eeab8cd`, nella **2.28.0-dev.6**):
- [x] l'elenco delle versioni del blocco è fatto di pulsanti senza un ordine visibile → menù a tendina dalla più recente
      alla più vecchia, anche per «Fissa una versione…». — confermato dal maintainer il 28-11-2026.

Motivo: CHIUSA. Le 3 voci e l'anomalia sono spuntate (27-11-2026 e 28-11-2026).

## Collaudo 2.28.0-dev.5 dal cloud (27-11-2026) — le anomalie della dev.4

Gateway di sws.soligo.net sulla dev.5, pannello `wp630-a-p3-07a077.local` ancora sulla dev.4 (le due correzioni sono
dell'IDE). Azioni dall'IDE del cloud, letture via ssh.

1. [x] Dopo un deploy senza utenti, «New deploy» lascia spenta «Replace users too», con il testo `declined` —
       confermato dal maintainer il 27-11-2026.
2. [x] Con la casella accesa, «It is the same plant» dice «The users come from the project» — confermato dal
       maintainer il 27-11-2026 (progetto `WP630_DemoTY570`, poi «Cancel»). La finestra si legge male: punto 3 del seme
       [conferme di un deploy](plans/semi/2026-11-25-deploy-conferme-e-login-dopo-gli-utenti.md).

Motivo: CHIUSA. Le 2 voci sono spuntate il 27-11-2026.

## Collaudo 2.28.0-dev.4 sul WP630 (27-11-2026) — il cambio di nome del progetto, le correzioni

Pannello `user@wp630-a-p3-07a077.local`, canale Sviluppo, aggiornato da `2.28.0-dev.3` a `2.28.0-dev.4` con «Aggiorna
ora»; gateway di sws.soligo.net sulla dev.4. Azioni dall'IDE del cloud, letture via ssh sul pannello e sul VPS. Le
voci delle 4 correzioni sono nella sezione qui sotto. Anomalie, per il ramo `fix/collaudo-dev4`:

- [x] (corretta nella dev.5, confermata il 27-11-2026) «New deploy» rimette la spunta su «Replace users too» anche dopo un deploy fatto senza utenti: `users-pending`
      ricorda solo gli utenti mandati, non il «no» della persona;
- [x] (corretta nella dev.5, confermata il 27-11-2026) «It is the same plant» dice «utenti conservati», e subito dopo, con «Replace users too» accesa, il deploy chiede di
      sostituire gli utenti: le due domande in sequenza si contraddicono.

Motivo: CHIUSA. Le 2 anomalie sono spuntate: corrette nella dev.5 e confermate il 27-11-2026.

## Collaudo 2.27.0-dev.3 sul PLX800 (25-11-2026)

8. [ ] Pagina Utenti: Zone scritto un carattere alla volta con la virgola, e il Tab dopo il nome (residuo A2): non
       confermati.

Motivo: SUPERATA. La voce 2 (A2) della sezione «Al prossimo pannello nuovo o sul WP630» prova la stessa cosa, ed è aperta là.

9. [ ] Il socket dei tag rifiuta le scritture sui tag calcolati (residuo A3): il progetto PLX800 non ha tag calcolati.
       Da provare su un progetto che li ha.

Motivo: SUPERATA. La sezione «Al prossimo pannello nuovo o sul WP630» dice che A3 è passata o coperta dai test il 29-11-2026. La correzione è nel commit `b80fbb98` («socket dei tag che rifiuta i tag calcolati»).

11. [ ] Un secondo deploy entro 10 minuti non chiede di nuovo la rotazione in attesa (residuo A1): con «Sì» il
        riavvio parte subito, quindi non resta una rotazione in attesa da osservare.

Motivo: SUPERATA. La voce 1 (A1) della sezione «Al prossimo pannello nuovo o sul WP630» la prova di nuovo, e passa il 30-11-2026 sul WP630.

13. [ ] L'abbinamento dal cloud crea l'Admin del dispositivo (residuo B1): il PLX800 era già abbinato.

Motivo: SUPERATA. La voce 4 (B1 con A12) della sezione «Al prossimo pannello nuovo o sul WP630» prova la stessa cosa, ed è aperta là.

## Collaudo 2.27.0-dev.0 sul PLX800 (23-11-2026) — la sorgente `plx800_io`

Ramo `feat/plx800-io` (squashato in `main` il 23-11-2026 sera, `ae62396f`), immagine costruita in locale e installata da
archivio sul PLX800 `pixsys@plx800-a-p3-l2-a2-0891bc.local` (PixsysOS 2.1.3, LogicLab acceso, nessuno schermo),
abbinato dal cloud. Gateway 2.26.0-rc.29, IDE locale 8460 dal ramo. Progetto `PLX800` dal template `plx800-io`.

1. [x] Installazione da archivio, abbinamento al cloud, primo deploy dal cloud — confermato dal maintainer il 23-11-2026
       (col riavvio da rotazione non annunciato: anomalia 1 della rc.30).
2. [x] Il progetto dal template si apre e la sorgente parte — confermato dal maintainer il 23-11-2026.
3. [x] Sorgente `host` sul PLX800: nome, modello, seriale, temperature (uguali a sysfs), `ethernet0`, disco, uptime —
       confermato dal maintainer il 23-11-2026.
4. [x] DIP, tensioni e temperatura della scheda vivi e Good — confermato dal maintainer il 23-11-2026.
5. [x] Con `writes: true` le uscite e i LED si comandano; gli ingressi in loopback seguono — confermato dal maintainer il
       23-11-2026.
6. [x] Stop del servizio: uscite a riposo, PoE e coil 15 intatti, RUN LED com'era; al riavvio il lock si riprende —
       confermato dal maintainer il 23-11-2026.
7. [x] Un altro scrittore tiene il lock: sorgente in sola lettura, card dell'IDE «lock occupato», OUT0 bloccato nel
       viewer; il lock si riprende 2,9 s dopo il rilascio — confermato dal maintainer il 23-11-2026.
8. [x] Fermando il bridge (`qmb800-shm-bridge.service`) i punti vanno Bad entro un secondo e la pagina diventa rossa;
       alla ripartenza tornano Good. Il 23-11 il ritorno durava 24 s; corretto (il segmento si ricerca ogni 500 ms e un
       segmento ricreato si riconosce dall'inode) — confermato dal maintainer il 25-11-2026 sulla 2.27.0-dev.3: Bad
       entro 0,35 s dallo stop, Good 0,33 s dopo lo start.

Motivo: CHIUSA. Le 8 voci sono spuntate (l'ultima il 25-11-2026).

## Collaudo 2.26.0-rc.29 sul WP630 (23-11-2026) — fermo al test 7/12

`user@wp630-a-p3-07a077.local`, progetto `tiny-ty`, IDE nel cloud. Test 1-6 superati; dal test 5 e dal 6 le anomalie
A-E, corrette nella rc.30 ([piano](archive/2026-11-23-correzioni-collaudo-rc30.md), registro del collaudo in
[allegati](plans/allegati/2026-11-23-collaudo-rc29-wp630-anomalie.md)). La registrazione voce per voce la fa la
sessione del WP630 col sì del maintainer.

1. [ ] (spostata il 29-11-2026 nella sezione «Al prossimo pannello nuovo o sul WP630», voce 7) Sulla rc.30: ricollaudo di A (tag calcolato Bad da un ingresso Bad), B (trend con «Dato non valido» e linea
       interrotta, web e LVGL), C (niente barra «progetto cambiato» salvando dalla finestra dei simboli), D (un ingresso
       nuovo chiede il nome, gli effetti non si scambiano gli ingressi), E («Togli ritaglio» e poi selezionare la forma).
2. [ ] (spostata il 29-11-2026, voce 8 della stessa sezione) Test 7-12: deploy con un simbolo aggiornato senza ricaricare, benvenuto `{{user.name}}`, PIN e cambio password,
       ruolo minimo di una funzione, LDAP, libreria aziendale.

Motivo: DUPLICATO. Le 2 voci dicono «spostata il 29-11-2026». Le tengono le voci 7 e 8 della sezione «Al prossimo pannello nuovo o sul WP630»: la voce 7 è passata il 30-11-2026, la voce 8 è aperta là.

## Collaudo 2.26.0-rc.23 (22-11-2026) — i sedici rami del 20-22-11

### NOVITA
4. [ ] Le voci della 2.26.0 nel pannello prima dell'aggiornamento (ora sono una quarantina, in rc senza limite):
       si leggono, nessuna doppia, nessuna sbagliata. La sintesi in 15 si fa insieme prima della 2.26.0.

Motivo: NON RIPRODUCIBILE. La 2.26.0 non è mai uscita (`CLAUDE.md`, «Dev, rc e release»): il suo blocco di `NOVITA.yaml` è passato alla 2.27.0. La sintesi in 15 voci è fatta: la voce 1 della sezione «Collaudo 2.27.0» conferma le 15 Novità il 27-11-2026.

### Le foto nei simboli (fase 3)

13. [ ] «Genera foto» nella scheda IA (modello per «Sfondi»): OpenAI trasparente, FLUX grigio; la foto è fra le
        immagini del progetto.

Motivo: SUPERATA. Il commit `6696cc83` (2.28.0-dev.12, 29-11-2026) toglie «Genera foto» (`AiPhoto.tsx`, `/api/symbols/ai/photo`): le foto del simbolo le fa la chat dell'assistente. La voce 1 della sezione «Collaudo 2.28.0-dev.12» prova che la sezione non c'è più.

16. [ ] Deploy verso un pannello ancora sulla rc.22: si ferma col messaggio, senza mandare niente.

Motivo: NON RIPRODUCIBILE. La voce chiede un pannello sulla rc.22. La 2.26 non è mai uscita (`CLAUDE.md`, «Dev, rc e release»), e i pannelli di prova sono sulla 2.28.0-dev.N (sezioni dev.13-dev.17).

## L'assistente IA nell'editor dei simboli (20-11-2026)

Dal piano [assistente IA dei simboli](archive/2026-11-19-assistente-ia-simboli.md), ramo `feat/symbol-ai` (annidato
sulla libreria immagini). IDE di prova dal worktree; lo scopo «Disegno dei simboli» su un modello che sappia
disegnare (vedi le misure nel piano: qwen3.5:9b locale non ci riesce quasi mai).

1. [x] **Disegna nuovo**: un simbolo nuovo, scheda «IA», una frase → la proposta accanto al disegno di adesso, con
       modello, tentativi e costo; «Accetta» la mette nell'editor, Ctrl+Z la toglie. — confermato dal maintainer il 20-11-2026 sull'IDE 8462 (con Opus; il 9b locale disegna male).
2. [ ] **Modifica questo**: una pompa della libreria aperta come variante, «aggiungi una targa sopra» → la proposta
       tiene le bocche; «Accetta», poi un ritocco che parte dalla proposta; «Scarta».
3. [ ] **Da una foto**: «Aggiungi una foto» di una macchina vera → il disegno nello stile della libreria. Con un
       modello che non vede le immagini, il messaggio che lo dice, senza attese.
4. [ ] **Errori**: senza nessun modello configurato, il rimando a Configurazione → IA; un disegno non valido dopo tre
       tentativi mostra gli errori.
5. [ ] **Il resto dell'editor non si blocca** mentre l'IA disegna; «Interrompi» ferma l'attesa.
6. [x] **L'intervista prima del disegno**: una richiesta vaga → le domande con le risposte da cliccare, poi la scheda
       da correggere e «Disegna» — confermato dal maintainer il 20-11-2026 sull'IDE 8462 (con Opus il simbolo è venuto giusto al primo colpo).

Motivo: CHIUSA per le voci 1 e 6, spuntate il 20-11-2026. SUPERATA per le voci 2-5: il commit `b80fbb98` (24-11-2026) toglie la scheda «IA» dell'editor dei simboli (`AiPanel.tsx`, «Disegno con l'IA»), con «Accetta», «Scarta» e «Interrompi». L'assistente dei simboli è ora la chat: le sue voci sono nelle sezioni dev.12, dev.13, dev.14 e dev.21.

## L'assistente, secondo giro: la casa e l'SVG libero (16-11-2026)

4. [ ] **CasaDomotica** (regola del progetto di riferimento): una pagina disegnata sulla sua pianta, un simbolo SVG
       libero agganciato a un tubo e, quando c'è la chiave di Black Forest Labs, uno sfondo fatto con FLUX.2.

Motivo: REGOLA RITIRATA. La voce nasce dalla «regola del progetto di riferimento», ritirata il 25-11-2026 (`CLAUDE.md`, «CasaDomotica, il progetto di riferimento»). Le funzioni restano da provare nelle voci 1-3.

## CRA, sessione 2: isolamento nel cloud e sandbox delle espressioni (18-11-2026)

6. [ ] **Il rilascio con il segreto nuovo** (D10, deciso dal maintainer il 18-11), con la procedura del piano della
       sessione 2, «Il rilascio»: **prima** il backup del database del TC620 di casa, poi il gateway col segreto nuovo,
       poi `tc620-garage`, `ty570-1ad-p1-06e990` e `wp630-ufficio` riabbinati e di nuovo raggiungibili dal cloud.
       *18-11 sera*: backup fatto (1,3 GB), gateway sulla rc.21 col segreto nuovo. Il TC620 si riabbina togliendo il
       token; WP630 e TY570 con un factory reset e un'installazione pulita (decisione del maintainer del 18-11).

Motivo: NON RIPRODUCIBILE. Il passaggio al segreto nuovo si fa una volta sola: il gateway ha il segreto nuovo dal 18-11-2026 (rc.21). Il TC620 e il WP630 sono di nuovo collegati al cloud: lo dicono le sezioni «Collaudo 2.28.0-dev.17» (TC620, 30-11-2026) e «Collaudo 2.28.0-dev.13 sul WP630» (30-11-2026).

## La 2.25.1 (05-11-2026) — anomalie del collaudo 2.25.0, regole dei template, lucchetto

9. [ ] **Aggiornamento dall'IDE**: prima di confermare compaiono le novità della versione, e il pannello si ricollega.

Motivo: SUPERATA. La voce 1 della sezione «Collaudo 2.27.0» la prova di nuovo, e passa il 27-11-2026: «Aggiorna ora» dall'IDE del cloud mostra le 15 Novità prima di confermare, e dopo il riavvio lo stato dice 2.27.0.

## Prestazioni: dove se ne va il tempo (26-10-2026) — chiusa

Le cinque voci passate: 2 e 4 il 27-10, 1, 3 e 5 l'08-11-2026 sul TC620 di casa con CasaDomotica dall'IDE nel cloud
(2.26.0-rc.6): colonna del pannello col runtime e le sorgenti, e la misura che si spegne circa un minuto dopo essere
passati all'editor (`curl …/api/prestazioni/richiesta` → `{"attiva":false}`). Il testo delle voci è nella storia git.

Motivo: CHIUSA. Il titolo dice «chiusa»: le 5 voci sono passate entro l'08-11-2026.

## A. La misura che blocca C4 — chiusa

Le quattro voci spuntate il 24-10-2026; il piano C4 è archiviato come fatto il 25-10
(`docs/archive/2026-10-23-c4-tls-di-default.md`). Sezione tolta il 05-11-2026: il testo è nella storia git.

Motivo: CHIUSA. Il titolo dice «chiusa»: le 4 voci sono spuntate il 24-10-2026.

## A-quater. I report programmati (26-10-2026)

1. [x] Dal cloud, con il TC620 collegato: Configurazione → Progetto → Report → «+ Nuovo report», periodo «turno», due o
       tre tag con lo storico acceso, salvare, e **fare il deploy**: il pannello genera con la definizione del suo
       progetto, e senza deploy risponde «nessun progetto aperto» o «report sconosciuto» (29-10-2026).
2. [x] «▶ Genera ora»: compaiono un PDF e un Excel; scaricarli (visto il 29-10-2026 su `tc620-garage`). Il PDF ha riepilogo, andamento e allarmi con i valori
       veri; l'Excel si apre e i numeri si sommano.
3. [x] Con un destinatario email e l'SMTP delle Notifiche configurato: la mail arriva con i due allegati — **confermato
       dal maintainer l'08-11-2026**: su CasaDomotica le mail dei report arrivano regolarmente.
4. [x] Lasciare il pannello acceso oltre l'ora del cron (es. `*/15 * * * *` per provare): i file nascono da soli; con
       «File da tenere» = 2 restano solo le ultime due generazioni. *(08-11: la generazione da sola è confermata dalle mail
       regolari di CasaDomotica; la rotazione dei file non è stata guardata a parte.)*

Motivo: CHIUSA. Le 4 voci sono spuntate (l'ultima l'08-11-2026).

## A-octies. Le card delle sorgenti, ridisegnate (29-10-2026)

Piano `docs/archive/2026-10-29-card-delle-sorgenti.md`. Nasce dal collaudo a schermo di A-septies: il pulsante
dell'allarme troppo nascosto, i titoli delle sezioni dello stesso colore delle etichette, il watchdog da solo su una
riga. Basta l'8460 sul ramo; un progetto con una sorgente per tipo aiuta.

1. [x] **Le nove testate uguali** (visto il 29-10-2026, spuntato il 05-11): tipo colorato · id · riepilogo · stato · azioni · ▲. Host e server OPC-UA senza
       stato (non hanno un altro capo).
2. [x] **L'ordine dei campi** (visto il 29-10-2026): in ogni card l'indirizzo (host, porta seriale, IP, endpoint, URL) viene per primo,
       l'ID sorgente per ultimo nella prima riga.
3. [x] **MQTT → AVANZATE** (visto il 29-10-2026) parte chiusa e dice cosa c'è dentro; aperta, keep-alive, QoS, clean session e
       **watchdog** stanno su una riga sola.
4. [x] **MQTT → MAPPATURA**: l'interruttore `[Topic | Sparkplug B]` nel titolo. Sparkplug B sostituisce la tabella
       dei topic e fa sparire DISPONIBILITÀ; tornare a Topic con delle metriche chiede conferma. Confermato il
       06-11-2026 sull'8460.
5. [x] **Il contrasto, nei due temi** (visto il 29-10-2026): i titoli di sezione si staccano dalle etichette; i campi hanno un fondo
       diverso dalla card; nel tema chiaro la card si stacca dal grigio della pagina (bordo e ombra).
6. [x] **OPC-UA client** (visto il 29-10-2026): la security policy e i certificati stanno in AVANZATE, chiusa, col riepilogo «Security
       policy: …»; utente e password si scelgono in AUTENTICAZIONE.

Motivo: CHIUSA. Le 6 voci sono spuntate (l'ultima il 06-11-2026).

## A-nonies. Un faceplate si disegna sul canvas (29-10-2026)

Piano `docs/archive/2026-10-27-faceplate-disegnato-sul-canvas.md`. Basta l'8460 sul ramo, con un progetto che usa un
faceplate (il dimostrativo ha `tank_level`).

1. [x] (05-11-2026, IDE 8460) Albero delle pagine: il ramo **🧩 Faceplate** con i tre predefiniti (◇). Configurazione non ha più la scheda
       Faceplates.
2. [x] (05-11-2026, IDE 8460) Aprire `tank_level`: il foglio ha la misura del faceplate, i testi `{label}` si leggono «label» (o il
       predefinito). Con una cornice predefinita nel progetto, sotto il faceplate **non** c'è la cornice.
3. [x] (05-11-2026, IDE 8460) Trascinare un figlio, poi aprire una pagina con un'istanza di `tank_level`: **l'istanza è già cambiata**, prima
       di salvare. Ctrl+Z la rimette.
4. [x] (05-11-2026, IDE 8460) Salvare: `tank_level` diventa ◆ (personalizzato). Nelle proprietà, «Ripristina il predefinito» lo riporta com'era
       e il ◇ torna.
5. [x] (05-11-2026, IDE 8460) «+ Nuovo faceplate», disegnarlo, aggiungere un parametro dalle proprietà, salvare e ricaricare la pagina del
       browser: c'è ancora. **Trascinarlo dal ramo su una pagina**: l'istanza nasce dove lo si lascia, col faceplate
       giusto e della sua misura. Il ＋ della riga fa lo stesso al centro della vista; su un faceplate aperto è spento.
       Fra gli strumenti, «Faceplate» non c'è più.
6. [x] (05-11-2026, IDE 8460) «{ } JSON»: cambiare il nome nella definizione e «Applica»; scrivere un JSON rotto: «Applica» resta spento. Con
       un oggetto `type: faceplate` dentro, lo dice e non applica.
7. [x] (05-11-2026, IDE 8460) Selezionare due oggetti su una pagina → «⧉ Crea faceplate dalla selezione»: il faceplate compare nel ramo, la
       selezione diventa un'istanza, un Ctrl+Z toglie tutti e due.
8. [ ] **CasaDomotica** (dopo il rilascio, regola del 16-10): ridisegnare `tank_level` dal canvas e vederlo sul WP630.

Motivo: CHIUSA per le voci 1-7, spuntate il 05-11-2026. REGOLA RITIRATA per la voce 8: esiste solo per la «regola del 16-10», ritirata il 25-11-2026 (`CLAUDE.md`, «CasaDomotica, il progetto di riferimento»).

## A-decies. La miniatura nell'elenco dei progetti (29-10-2026)

Ramo D del piano `docs/archive/2026-10-26-aprire-sws-soligo-net.md`.

1. [x] Aprire un progetto, cambiare qualcosa nella pagina iniziale, salvare, chiudere il progetto: la sua scheda
       mostra la miniatura, con la cornice, nelle due viste (griglia ed elenco) — **approvata a schermo il 29-10-2026**
       (homeassistant-pro); il telefono non è stato guardato.
2. [x] Salvare una modifica a un'altra pagina: la miniatura non si rifà (nella scheda Network non parte il `PUT`).
       Confermato il 06-11-2026.
3. [x] (05-11-2026) Nel cloud: la miniatura si vede nell'elenco servito dal gateway, e `anteprima.png` non compare in un commit Git
       del progetto.

Motivo: CHIUSA. Le 3 voci sono spuntate (l'ultima il 06-11-2026).

## A-duodecies. I corpi del testo e i testi che LVGL non disegnava (25-10-2026)

Piano `docs/archive/2026-10-25-corpi-e-parita-lvgl.md`, archiviato il 30-10-2026 con questo collaudo come unico
residuo. Serve un pannello in **modalità LVGL** (WP630, o TC620 commutato) col progetto `demo-items-lvgl`, che usa
tutti questi tipi. **Tutte e sei confermate a schermo il 06-11-2026.**

1. [x] Cambiare il corpo del valore e quello dell'unità (`unit_font_size`) su un gauge e su un kpi: sul pannello
       cambiano tutt'e due, e l'unità segue il valore (nel kpi accanto, nel gauge sotto).
2. [x] Sotto un **symbol** compare l'etichetta dello stato attivo; in una **sparkline** l'ultimo valore in alto a
       destra.
3. [x] **alarm_banner**: la pillola ISA (piena per l'attivo, col bordo per il rientrato) e il tasto ACK sulla riga.
4. [x] **Storico allarmi** e **registro dati**: la tabella scorre col dito fino all'ultima riga; titolo «STORICO
       ALLARMI». Il messaggio e lo stato stanno in due colonne, non in una sottoriga (dichiarato: resta del web).
5. [x] **alarm_bell**: la campana si vede (non un quadratino); **lang_selector**: codici in maiuscolo.
6. [x] **recipe_panel**: senza ricette dice che è vuoto; applicandone una, la riga d'esito.

Motivo: CHIUSA. Le 6 voci sono spuntate: «Tutte e sei confermate a schermo il 06-11-2026».

## E. Accesso dal pannello LVGL — chiusa

Chiusa il 26-10-2026 sulla 2.22.0, con la guardia `check_accesso_lvgl.sh`. Sezione tolta il 05-11-2026.

Motivo: CHIUSA. Il titolo dice «chiusa» (26-10-2026).

## F. OpenPLC sul pannello (opzionale)

Rifatto il 30-10-2026 dopo il primo collaudo sul WP630, che aveva trovato il quadlet rotto: ora è un
container persistente (HOWTO cap. 28). **Già visto da Claude sul WP630 via SSH**: installazione con
`--solo-openplc`, programma caricato dall'Editor (CLI), stop pulito in 6 s, programma ancora in RUN
dopo un riavvio vero. Il giro **da utente** è fatto il 30-10-2026: bottone dall'IDE, Editor da Windows senza tunnel, Modbus letto da
SWS (`soglia_alta` = 900). Il riavvio (24) l'ha fatto Claude via SSH, col programma ancora in RUN.

19. [x] Senza `--con-openplc` OpenPLC non c'è: nessun container, nessun quadlet (WP630, 30-10-2026).
20. [x] **Dall'IDE, pannello già installato**: Istanza → Connessione → «OpenPLC sul pannello» →
        Installa. Il riquadro passa da «in corso» ad «Acceso» senza che SWS si fermi.
20b. [x] **Dichiarata coperta il 05-11-2026** (20 e 20c passate, il flag ha un test). **Dall'IDE, installando SWS**: scheda Installazione, «Installa anche OpenPLC» spuntata. Alla
        fine il riquadro della Connessione dice «Acceso».
20c. [x] **Dalla guida del cloud** (WP630, 02-11-2026: aggiornato alla 2.24.0 col comando della guida, OpenPLC e programma tenuti): la casella aggiunge `--con-openplc` all'ultimo comando. Si prova
        dopo una release: lo script viene dall'immagine del registry.
21. [x] L'Editor di OpenPLC **dal PC Windows**, sulla stessa rete, si collega alla 8443 del pannello
        senza tunnel, crea l'utente e carica un programma. La logica sta in `<progetto>/openplc/`.
22. [x] (05-11-2026, IDE 8460) La logica viaggia col progetto: backup, export e deploy la portano; `git` la prende da sé.
22b. [x] **Dall'IDE** (03-11-2026; fatto lo stesso giorno sul WP630 2.24.1: zip di 39 file caricato, riscaricato
        uguale e arrivato col deploy, `program.st` identico; trovati e corretti la codifica dei nomi nel deploy e lo zip
        non compresso): Connessione → «Logica PLC del progetto» → «Scarica (zip)», aprirla
        con l'Editor di OpenPLC sul PC Windows, modificarla, comprimere la cartella e «Carica zip…»;
        poi deploy e, sul pannello, il programma nuovo in `<progetto>/openplc/`.
23. [x] Modbus di OpenPLC risponde su `127.0.0.1:1502` e una sorgente Modbus di SWS puntata lì legge
        (`soglia_alta` = 900 col programma del laboratorio). Da Claude via SSH: sì.
24. [x] Dopo un riavvio del pannello OpenPLC riparte da solo, **col programma**.

Motivo: CHIUSA. Le voci 19-24 (con 20b, 20c e 22b) sono tutte spuntate (l'ultima il 05-11-2026).

## F-bis. Il tubo che segue un oggetto mosso da una variabile — chiusa

Confermato dal maintainer su tutti e due i motori, LVGL compreso sul WP630
(`docs/archive/2026-10-21-tubo-che-segue-gli-oggetti.md`), con la guardia `check_tubo_segue_lvgl.sh`. Tolta il 05-11.

Motivo: CHIUSA. Il titolo dice «chiusa».

## Non è un collaudo, ma è dovuto

- **CasaDomotica.** La regola di `CLAUDE.md` del 16-10-2026 dice che quando una funzione visibile
  entra in `main` va messa anche nel progetto di riferimento. Di questo giro le candidate sono: una
  sorgente **OPC-UA con una struttura** (oggi CasaDomotica non ne ha), e il **TLS acceso** sul
  pannello di casa. OpenPLC in un impianto domestico probabilmente non ha un posto sensato — e se
  è così **vale la pena annotarlo**, perché è un indizio su chi sia il destinatario di quella
  funzione.
- **`NOVITA.yaml`.** Il blocco `Unreleased` porta sei voci. Vanno rilette prima del rilascio: una
  voce aggiunta **dopo** che l'immagine è stata costruita non è nella sua etichetta, quindi non è
  vera.

Motivo: REGOLA RITIRATA per il primo punto: chiede di mettere le funzioni nuove in CasaDomotica, con la regola del 16-10-2026 ritirata il 25-11-2026 (`CLAUDE.md`, «CasaDomotica, il progetto di riferimento»). NON RIPRODUCIBILE per il secondo punto: il blocco `Unreleased` con sei voci non c'è più in `NOVITA.yaml` (oggi i blocchi sono `2.28.0`, `2.27.0`…). La regola generale sta in `CLAUDE.md`, «Si tagga quando si costruisce».
