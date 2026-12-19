# Collaudi in sospeso — da fare da casa, prima di rilasciare l'immagine

> **Per chi è**: il maintainer, davanti ai dispositivi di casa (TC620), prima di decidere che è
> ora di costruire e taggare l'immagine nuova.
>
> **Perché esiste**: la *definition of done* di `CLAUDE.md` chiede la conferma del maintainer che
> la funzione funzioni, e questa è l'unica delle cinque voci che nessuno script può dare. Le altre
> quattro — `cargo check`, `pnpm build`, `check_static.sh`, `cargo test` + `vitest` — sono verdi su
> `main` al 23-10-2026.
>
> **Come si usa**: si spunta quello che passa, si annota quello che non passa. Una voce che non
> passa non blocca le altre: sono indipendenti, e ognuna dice cosa vuol dire se fallisce.
> Il collaudo si fa con la skill **`/test-changes`** (dal 05-11-2026): propone le voci una alla
> volta e, a fine sessione, le spunta qui con la data.
>
> Quando l'elenco è vuoto (o quello che resta è dichiarato accettabile), si costruisce l'immagine
> e **solo allora** si tagga — regola «si tagga quando si costruisce», `CLAUDE.md`.

## Collaudo della 2.28.0-dev.53 a casa — sequenza semplificata (TY570 e TC620, dal 19-12-2026)

Richiesta di Mauro, 19-12-2026: «una sequenza di collaudo semplificata, ogni test copre in modo completo almeno una
funzionalità, non decine di test per una modifica sola». Il collaudo si fa a casa, con l'account cloud
`mauro@soligo.net`, sul **TY570** (prodotto di prova: il suo progetto si può cancellare) e sul **TC620** (CasaDomotica:
**i dati del progetto si conservano**). Ogni test chiude le voci fra parentesi quadre, che stanno più sotto in questo
file. Si fa con `/test-changes`, un test alla volta.

⚠ **TC620.** Prima dell'aggiornamento fai la prova «CasaDomotica, solo lettura» (H8). «Aggiorna ora» prende l'istantanea dei dati. «Torna alla …»
dopo l'aggiornamento cancella quello che il pannello ha scritto dopo: storico, valori persistenti, audit. Non
installare un altro progetto sul TC620. Non fare prove di scrittura sui tag di CasaDomotica.

**Le prove, per nome.** Ogni prova ha un nome e una sigla. Il nome dice cosa si prova; la sigla serve solo per
i rimandi (`STATUS.md`, i commit).

| Parte | Prova | Sigla |
|---|---|---|
| A, cloud | Sito pubblico · Account e spazio cloud | H1 · H2 |
| B, TY570 | Aggiornamento e progetto nuovo · Link remoto al sinottico · Allarmi: inibizione e shelving · Assenza prevista di una sorgente · Deploy a caldo e disegno dei dip | H3 · H4 · H5 · H6 · H7 |
| C, TC620 | CasaDomotica, solo lettura · Aggiornamento del TC620 | H8 · H9 |
| D, banco plx800 | Messa in servizio di un modulo | H10 |

### Parte A — il cloud, dal browser

**Sito pubblico (H1) — senza login.** [SI-1, SI-2, SI-3, SI-7, AV-3, AV-4, AV-6, LR-12 prima parte]
1. Apri https://sws.soligo.net/ in una finestra anonima, in italiano. Guarda il piè di pagina e l'avviso sotto i
   profili. Apri «Privacy» e «Condizioni d'uso».
2. Apri il link «componenti di terze parti». Cambia la lingua del browser in inglese e ricarica la home.
3. Apri https://sws.soligo.net/manuale/ con la scheda Rete degli strumenti del browser aperta.
4. Apri https://sws.soligo.net/accedi?registrati.

Atteso: il piè di pagina dice «Un progetto di Mauro Soligo (Soligonet) · Camposampiero (PD) · info@soligo.net ·
Privacy · Condizioni d'uso»; la scheda dice «SWS — SCADA Web Studio». I testi legali dicono «Versione del 18 dicembre
2026», le condizioni §5 dicono «1 GB». Il fascicolo ha gli accenti giusti. In inglese c'è «(in Italian; the Italian
text prevails)». Il manuale chiede file solo a `sws.soligo.net`, usa IBM Plex, disegna i diagrammi del capitolo 18, e
la console non ha errori. L'indirizzo diventa `/login?registrati` e si apre la registrazione.

**Account e spazio cloud (H2).** [LR-12 seconda parte, SI-4, SI-5, SI-6, AV-5, QS-1…QS-4]
⚠ Per i passi 3-5 usa un'azienda di prova, non l'azienda di CasaDomotica.
1. Fai il login su https://sws.soligo.net/login. Guarda la riga «Spazio: X di 1.0 GB» nell'elenco dei progetti.
2. Apri la chat. Apri il menu dell'account → «Licenze di terze parti». Apri «Chiudi l'account» senza confermare.
3. Nella console, metti il limite dell'azienda di prova sotto lo spazio che usa. Salva una pagina e carica
   un'immagine.
4. Nello stesso progetto, scrivi un tag e conferma un allarme.
5. Rimetti il limite a 1 GB. Salva di nuovo. Premi «Esci».

Atteso: sotto il login ci sono «Privacy · Condizioni d'uso». La chat si chiama «Assistente IA». «Licenze di terze
parti» apre il fascicolo. Il testo per chiudere l'account dice «scrivi a privacy@soligo.net». Al passo 3: «Lo spazio è
esaurito: X di Y» e l'avviso rosso. Al passo 4 tutto funziona. Al passo 5 il salvataggio passa, e «Esci» porta a
`/login`.

### Parte B — il TY570 con il validatore

**Aggiornamento e progetto nuovo (H3).** [AV-7]
1. Nell'IDE del cloud, apri il progetto del TY570. Configurazione → Istanza → Device → Connessione → «Aggiorna ora».
2. Crea un progetto dal template `sws-validator`. Aggiungi gli utenti `op_lan` (Operator, senza «Accesso remoto»),
   `op_remote` (Operator, con la spunta) e un Supervisor o Admin.
3. Fai il deploy sul TY570, con il riavvio.

Atteso: Device → Stato dice `2.28.0-dev.53`. Il TY570 mostra il validatore, sul web e sullo schermo LVGL. Claude legge
sul pannello (con il sì di Mauro) che `/usr/share/sws/licenza` ha `LICENSE`, `LICENSING.md` e `THIRD-PARTY-NOTICES.txt`.

**Link remoto al sinottico (H4).** [LR-1, LR-2, LR-3, LR-4, LR-5, LR-6, LR-7, LR-8, LR-9, LR-11]
⚠ Il telefono usa i dati mobili, non il WiFi di casa.
1. Nell'IDE del cloud, apri la pagina `v_p39`. Premi «Copia link». Inquadra il QR con il telefono.
2. Fai il login del cloud con la verifica in due passaggi. Premi «Pump», «Oven» e «Critical».
3. Sul telefono, in una finestra anonima, apri il link. «Entra con un utente del pannello»: prima `op_lan`, poi
   `op_remote`.
4. Togli la spunta a `op_remote` e fai il deploy a caldo.
5. Sul PC, apri lo stesso link con `#pagina=nessuna`, poi il vecchio formato `/apri/<pannello>#pagina=v_p39`.
6. Guarda `v_p39` sullo schermo del TY570 e dalla LAN, `https://<TY570>:7443/#pagina=v_p39`.

Atteso: il link è `https://sws.soligo.net/open/<pannello>#pagina=v_p39`. Dopo il login lo schermo si apre su
`https://hmi.sws.soligo.net/screen/<pannello>/`, sulla pagina «Remote link», come `cloud:<email>` col ruolo
dell'azienda. Da Amministratore «Oven» scrive. «Critical» chiede conferma e motivo, non la password. `op_lan` riceve
«Pannello non raggiungibile o credenziali errate.»; `op_remote` entra. Al passo 4 il telefono torna alla schermata di
accesso entro pochi secondi. `#pagina=nessuna` apre la pagina iniziale con un avviso. `/apri/` arriva su `/open/`.
Sullo schermo del TY570 e dalla LAN la pagina si apre senza login. L'audit del pannello ha gli accessi e i rifiuti.

**Allarmi: inibizione e shelving (H5) — Gli allarmi: inibizione, notifica «soppresso», shelving ISA-18.2.**
[P4-1, P4-2, D3-1, D4-1, D4-2, D4-3, D4-4, D4-6, D4-7]
⚠ Per le notifiche serve Telegram o un'e-mail nel progetto del validatore.
1. Pagina `v_p37`, come `op_lan`: guarda l'alarm viewer e la campanella.
2. Come Supervisor o Admin: fai scattare «Level high», aspetta la notifica, premi «Inhibit».
3. Fai scattare di nuovo «Level high». Premi 🔇 con la durata di 1 minuto. Aspetta 1 minuto con «Level» sopra 60.
4. Metti di nuovo in silenzio. Porta «Level» sotto 60. Premi «Riattiva».
5. Riavvia il runtime del TY570 (deploy con riavvio). Guarda lo storico.
6. Ripeti i passi 2 e 3 sullo schermo LVGL del TY570.

Atteso: `op_lan` non ha 🔇, 🔧 e «Riattiva», ma vede gli allarmi in silenzio e dà ACK. «Inhibit»: l'allarme esce
senza conferma, la riga è «Soppresso», arriva «⚪ SOPPRESSO PER PROGETTO» e non «🟢 RIENTRATO». 🔇: esce senza conferma,
riga «In silenzio», nessuna notifica; dopo 1 minuto torna da confermare, suona e manda «🔴 ALLARME ATTIVO». «Riattiva»
con la condizione rientrata non fa scattare niente. Dopo il riavvio la riga soppressa resta «Soppresso». Su LVGL le
righe sono «Soppr.» e «Silenz.».

**Assenza prevista di una sorgente (H6).** [AP-1…AP-6]
1. Nell'IDE, Comunicazione → Protocolli: guarda le card «absent» e «absent_always». Premi Save.
2. Pagina `v_p38`: accendi `p38.rest`. Premi Save nella scheda Protocolli. Spegni `p38.rest`.
3. In una copia, togli l'inibizione a `p38_comm`. Premi «Aggiungi l'inibizione» sulla card.

Atteso: con `p38.rest` acceso, entro 2 s il LED «absent.expected_absence» è acceso, `p38.value` è `Uncertain`, la
card ha la luna e `p38_comm` non scatta, anche dopo il Save. Il log tace. Spento `p38.rest`, l'allarme scatta entro
4 s, la qualità è `Bad`, il log ha **una** riga «sessione caduta». Al passo 3 il validatore avvisa e il pulsante mette
l'inibizione nella bozza.

**Deploy a caldo e disegno dei dip (H7) — Il deploy a caldo dall'IDE locale, e il disegno dei dip.** [HD-8, HD-9, MS-3b, AV-1, AV-2, INV-1]
1. Sul PC di casa avvia l'IDE locale della dev.53 (`./scripts/start_editor_develop.sh`) e collegalo al TY570 con un
   utente del progetto. Accendi «deploy al salvataggio».
2. Cambia un testo in una pagina. Save. Poi cambia la dimensione delle pagine. Save due volte.
3. Aggiungi un bus RTU e un Pixsys 2000.35.021 «Dal catalogo». Apri «Messa in servizio…». Scegli dip 1-0, dip 1-1,
   «attuali», poi il passo «dopo», nel tema chiaro e scuro. Confronta il disegno col manuale 2300.35.219 §7.1. Premi
   Annulla, e non fare il Save.
4. Aggiungi un inverter «Dal catalogo». Apri la pagina «6 Pending».

Atteso: al primo Save nessuna finestra, barra verde «Valgono adesso anche sul pannello», il testo nuovo sul TY570.
Con la dimensione cambiata nessuna finestra, barra gialla «Il pannello NON le ha ricevute: …» col pulsante «Deploy…».
Dip 1-0: leva 1 in alto, leva 2 in basso; dip 1-1: tutte e due in alto; «attuali» senza disegno; «dopo» tutte e due in
basso; «ON» in alto a sinistra, «Addr» e «Baud» in verticale sopra. Il gruppo `main` dell'inverter ha «· storico»,
`diagnostics` no. I display a 7 segmenti sono uguali a prima, «Segmenti 14» non ricade su Sans.

### Parte C — il TC620 di CasaDomotica

**CasaDomotica, solo lettura (H8) — cosa cambia per la casa.** [LR-10, D4-5, P4-3, INV-2]
1. Claude legge il progetto di CasaDomotica, con il sì di Mauro per la connessione. Claude fa l'elenco di: gli allarmi
   con `inhibit_tag`; gli allarmi che si mettono in silenzio, e il ruolo di chi lo fa; gli utenti che entrano da
   Internet.
2. Mauro decide, riga per riga. Niente si cambia senza il suo sì.

Atteso: un elenco breve, con una proposta per ogni riga. Dopo l'aggiornamento un utente che entra da Internet ha
bisogno di «Accesso remoto», e un Operator non mette più in silenzio.

**Aggiornamento del TC620 (H9) — con i dati conservati.**
⚠ Fai prima «CasaDomotica, solo lettura» (H8), e le modifiche che Mauro ha scelto.
1. Claude legge e annota, con il sì di Mauro: la versione, i progetti, le dimensioni dello storico e dei valori
   persistenti.
2. Nell'IDE del cloud, «Aggiorna ora» sul TC620.
3. Guarda le pagine di CasaDomotica sullo schermo e dal browser: Energy, allarmi, trend delle ultime 24 ore.

Atteso: Device → Stato dice `2.28.0-dev.53`. Claude rilegge: lo storico e i valori persistenti ci sono ancora, e lo
storico continua a crescere. I trend non hanno buchi oltre il tempo del riavvio. Gli allarmi in corso sono gli stessi
di prima. Il verso di `grid_power` e `battery_power` è giusto (con il sole).

### Parte D — al banco, in ufficio (plx800), quando arrivano i 3 dispositivi

**Messa in servizio di un modulo (H10) — completa.** [MS-3, MS-4, MS-5, MS-6, AP-7]
⚠ Ogni scrittura chiede il sì di Mauro. Il teleruttore resta chiuso; mai «Deploy con riavvio» sul plx800.
MS-4, MS-5 e MS-6 in quest'ordine, poi il banco rigenerato con l'assenza prevista dei moduli e un deploy a caldo.

**Fuori da questa sequenza:** SI-2b, QS-5 e QS-6 (un gateway di prova diverso dal cloud); OC-1…OC-3 e INV-3 (un
server OPC UA con la sicurezza, la chiavetta dell'inverter libera); le voci delle dev.52 e più vecchie, che restano qui
sotto.

---

## Dove si fa cosa

| serve | dove | note |
|---|---|---|
| un pannello Pixsys con schermo | **TC620** di casa (`tc620-a-p3-c6-07aff9.local`), dal PC `ufficio` | TC620 e WP630 sono la stessa famiglia: fanno girare sia il viewer web sia quello LVGL |
| un server OPC-UA di prova | il PC, `npx node-opcua-server-example` o Prosys | niente hardware |
| un simulatore Modbus | il PC, `pymodbus` | solo se si vuole ricontrollare la Fase 3 |
| nient'altro che l'IDE | il PC | la maggior parte delle voci «IDE» |
| un oggetto in pagina, da provare sul web e sul pannello | un progetto generato dal template `sws-validator` | il README del template dà le voci una per una, con il rimando alle righe di questo file |

---

## Collaudo del link remoto al sinottico — telefono, cloud, pannello e IDE, dev.53

Ramo `feat/link-remoto` (18-12-2026), fasi L1-L6 del piano
[link remoto al sinottico](plans/2026-12-17-link-remoto-al-sinottico.md). Da fuori la rete del pannello il viewer
chiede il login, e entra solo un utente con «Accesso remoto». Lo schermo remoto del cloud entra come `cloud:<email>`
col ruolo dell'azienda. Il link `/open/<pannello>#pagina=<id>` apre lo schermo su una pagina, dopo il login. Dalla
fase D8 i percorsi pubblici sono in inglese: `/open/` e `/screen/`; `/apri/` e `/schermo/` rimandano lì. Dalla fase
D9 il login del cloud è `/login`; `/accedi` rimanda lì.
Le prove sono nel validatore:
[Phone ▸ Remote link](../examples/templates/sws-validator/README.md#phone--remote-link-v_p39-phone-cloud-web-viewer-lvgl-and-audit-18-12-2026) (la pagina
`v_p39`), e i dettagli di ogni fase nelle sezioni «Security ▸» dello stesso README. Servono il pannello di prova
abbinato a un'azienda del cloud, il validatore sul pannello con gli utenti `op_lan` (senza «Accesso remoto») e
`op_remote` (con la spunta), un Amministratore e uno Sviluppatore dell'azienda, e un telefono con i dati mobili.

⚠ Non sul TC620 di CasaDomotica, e mai una porta di un impianto vero aperta su Internet per la prova.

- [ ] LR-1 Validatore `v_p39`, prove 1-2 (un PC della LAN, `https://<pannello>:7443/#pagina=v_p39`): la pagina
  «Remote link» si apre senza login; con `op_lan` dice «Signed in as: op_lan», «Role: Operator»; «Pump» scrive,
  «Oven» no.
- [ ] LR-2 Validatore `v_p39`, prova 3, e
  [Security ▸ Remote access to the panel](../examples/templates/sws-validator/README.md#security--remote-access-to-the-panel-ide-web-viewer-and-runtime-log-18-12-2026)
  (da fuori la rete del pannello, per esempio una VPN su un'altra sottorete): la schermata di accesso subito, senza
  «Annulla» e senza valori; `op_lan` rifiutato con «Questo utente non ha l'accesso remoto…» e
  `auth.login_remote_refused` nell'audit; `op_remote` entra. `curl` senza token, anche con `X-Forwarded-For:
  127.0.0.1`, risponde `401 login_richiesto`. Tolta la spunta a `op_remote`, il telefono torna alla schermata di
  accesso entro pochi secondi.
- [ ] LR-3 Validatore `v_p39`, prove 4-5 (telefono fuori casa): `sws.soligo.net/open/<pannello>#pagina=v_p39`, il
  login del cloud con la verifica in due passaggi, poi lo schermo su «Remote link» nella stessa scheda. Lo
  Sviluppatore è «cloud:<email>», «Role: Operator», e «Oven» apre il login senza scrivere; l'Amministratore è Admin e scrive «Oven».
  L'audit del pannello dice `cloud:<email>`.
- [ ] LR-4 Validatore `v_p39`, prova 6: «Critical» dallo schermo del cloud chiede la conferma e il motivo, non la
  password; con `op_remote` entrato nello schermo chiede la password e il motivo. Il motivo è nell'audit.
- [ ] LR-5 Validatore `v_p39`, prova 7, e
  [Security ▸ The link of the panel's screen](../examples/templates/sws-validator/README.md#security--the-link-of-the-panels-screen-phone-cloud-web-viewer-and-audit-18-12-2026),
  prove 5-6: «Entra con un utente del pannello» rifiuta `op_lan` con «Pannello non raggiungibile o credenziali errate.»
  (fase D7) e fa entrare `op_remote` sulla pagina del link; un comando funziona ancora dopo 1 minuto. La scheda
  «Altro» del telefono dice «Accesso come op_remote (Operator)» con «Esci». L'undicesima password sbagliata dà
  «Troppi tentativi falliti».
- [ ] LR-6 Stessa sezione, prove 3-4 e 7-9: `#pagina=` col nome scritto nel file apre la stessa pagina;
  `#pagina=nessuna` apre la pagina iniziale con l'avviso; «Schermo remoto» spento dalla console e pannello scollegato
  danno la pagina «Lo schermo non si apre» con il motivo; uno schermo a sessione scaduta torna a `/open/<pannello>`.
  Prove 11-12 (fase D7, decisione 13): senza login del cloud, `/open/non-esiste`, lo schermo spento e il pannello
  scollegato danno con `op_remote` lo stesso testo di una password sbagliata; dopo il login del cloud i testi chiari.
- [ ] LR-7 Validatore `v_p39`, prova 8, e
  [Security ▸ «Copia link» and the QR of the screen](../examples/templates/sws-validator/README.md#security--copia-link-and-the-qr-of-the-screen-ide-cloud-console-and-phone-18-12-2026):
  «Copia link» nell'IDE del cloud dà `https://<gateway>/open/<pannello>#pagina=v_p39` e il QR, che il telefono apre;
  il 🔗 della console dà il link senza pagina; l'IDE locale sul pannello dà `https://<pannello>:7443/#pagina=<id>`;
  su `localhost` la finestra avvisa che il telefono non lo apre. Prova 8 (fase D7): con `start_editor.sh` senza un
  pannello collegato la finestra dice che il viewer non risponde, senza QR e senza copiare; chiusa la finestra e
  collegato il pannello, un nuovo «Copia link» copia il link.
- [ ] LR-8 [Security ▸ The screen on an origin of its own](../examples/templates/sws-validator/README.md#security--the-screen-on-an-origin-of-its-own-cloud---gateway-schermo-host-18-12-2026),
  **solo dopo** la riga `SWS_GATEWAY_SCHERMO_HOST` del quadlet e il router `sws-hmi.yml` (`deploy/vps/STATO.md`; il
  record DNS `hmi.sws.soligo.net` c'è dal 18-12-2026): lo schermo si apre su `hmi.sws.soligo.net/screen/<pannello>/`,
  senza `sws.auth` nel suo `localStorage`; `/screen/<pannello>/` sul nome dell'IDE rimanda là; il nome dello schermo
  non serve l'IDE. Prima dell'accensione lo schermo resta sul nome dell'IDE.
- [ ] LR-9 Validatore `v_p39`, prova 9 (il pannello di prova): il kiosk e il viewer LVGL del pannello mostrano la
  pagina come prima, senza login: parlano col runtime su `127.0.0.1`.
- [ ] LR-10 CasaDomotica, **solo il maintainer, prima di aggiornare il TC620**: se Mauro apre CasaDomotica da
  Internet (port forwarding o VPN su un'altra sottorete), dopo l'aggiornamento serve un utente con «Accesso remoto».
  Dalla LAN di casa non cambia niente. Questa sessione non ha toccato CasaDomotica: la spunta si accende solo col sì
  del maintainer.
- [ ] LR-11 [Security ▸ The public paths in English](../examples/templates/sws-validator/README.md#security--the-public-paths-in-english-open-and-screen-cloud-phone-and-browser-18-12-2026)
  (fase D8, decisioni 14 e 15): Viewer apre `/screen/<pannello>/`, «Copia link» e il QR danno
  `/open/<pannello>#pagina=<id>`. Il vecchio `/apri/<pannello>#pagina=<id>` arriva a `/open/…` con il `#pagina=` e
  apre quella pagina; il vecchio `/schermo/<pannello>/` dà 308 verso `/screen/<pannello>/` (`Cache-Control: no-store`)
  e lo schermo aperto non chiede di nuovo il login; `/apri/<pannello>?x=1` dà 308 con la query. Con un pannello
  ancora sulla dev.52, se c'è: Viewer passa da `/screen/` a `/schermo/` e lo schermo funziona.
- [ ] LR-12 [Security ▸ The login page of the cloud at `/login`](../examples/templates/sws-validator/README.md#security--the-login-page-of-the-cloud-at-login-cloud-browser-and-e-mail-18-12-2026)
  (fase D9, decisione 16): «Accedi» della home apre `/login`; `/accedi` dà 308 verso `/login`
  (`Cache-Control: no-store`) e `/accedi?registrati` verso `/login?registrati`, che apre la registrazione; il
  vecchio QR `/#pair=…` arriva a `/login#pair=…`. «Chiudi progetto» ed «Esci» nel cloud portano a `/login`. L'e-mail
  «account attivo» porta il link `/login`.

---

## Collaudo del sito pubblico e del manuale — cloud e browser, dopo il gateway e il manuale della dev.53

Ramo `fix/sito-pagine` (18-12-2026), fasi S1, S2 e S4 del controllo legale del sito, con le decisioni del maintainer
del 17-12-2026. Non c'è una pagina nel validatore: sono le pagine del sito, non una funzione del progetto. Per il
manuale serve prima `scripts/manuale/pubblica.sh`; per il resto il gateway nuovo con `SWS_GATEWAY_TESTI_LEGALI=1`.

- [ ] SI-1 `https://sws.soligo.net/` in italiano: il piè di pagina dice «Un progetto di Mauro Soligo (Soligonet) ·
  Camposampiero (PD) · info@soligo.net · Privacy · Condizioni d'uso», e i due link aprono i testi. Il profilo
  Gratuito dice «Per provarlo nella tua attività di impresa o professionale». Sotto i profili c'è l'avviso «Il
  servizio cloud è in fase di sviluppo e test…» con il link alle condizioni. La sezione delle licenze ha i link a
  GitHub e a `LICENSING.md`.
- [ ] SI-2 La stessa home in inglese: accanto ai link legali c'è «(in Italian; the Italian text prevails)».
- [ ] SI-2b (fase D2, 18-12-2026) Un gateway di prova senza testi legali: senza `--gateway-testi-legali` e con la
  registrazione chiusa. La home `/` non ha i link Privacy e Condizioni d'uso, né nel piè di pagina né nell'avviso
  sotto i profili. Anche la nota inglese non c'è. Il resto del piè di pagina c'è («Un progetto di Mauro Soligo
  (Soligonet) · Camposampiero (PD) · info@soligo.net»). Sul cloud i testi sono accesi: i link ci sono, come in SI-1.
- [ ] SI-3 `/privacy` e `/condizioni` si aprono anche con la registrazione chiusa, e in testa dicono «Versione del
  18 dicembre 2026». Le condizioni, §5, dicono «3 progetti, 1 pannello e 1 GB di spazio». Sull'IDE locale
  (`./scripts/start_editor.sh`, `https://localhost:8460/privacy`) la risposta è 404.
- [ ] SI-4 La schermata di accesso del cloud: «Privacy · Condizioni d'uso» sotto il modulo della password e sotto la
  richiesta del PIN. La registrazione: la prima casella dice «dichiaro di agire per la mia attività di impresa o
  professionale e di essere maggiorenne». Sull'IDE locale i due link non ci sono.
- [ ] SI-5 La chat: il titolo è «Assistente IA», anche nella finestra staccata («SWS — Assistente IA»); la chat vuota
  dice «Le risposte vengono da un modello di IA e possono contenere errori.» In inglese: «AI assistant».
- [ ] SI-6 Account → chiudi l'account (senza confermare): il testo dice «scrivi a privacy@soligo.net».
- [ ] SI-7 Il manuale `https://sws.soligo.net/manuale/`, dopo la pubblicazione: negli strumenti del browser (Rete)
  tutte le richieste vanno a `sws.soligo.net`, niente Google Fonts e niente unpkg. Il carattere è IBM Plex. La
  console non ha errori della CSP. Il capitolo 18 disegna i diagrammi di Mermaid. Ogni pagina ha il piè di pagina
  con Privacy e Condizioni d'uso.

---

## Collaudo della quota di 1 GB — cloud, dopo l'aggiornamento del gateway

Ramo `fix/sito-pagine` (18-12-2026), fase S3 del controllo legale del sito. Ogni account registrato ha 1 GB; con lo
spazio pieno il gateway rifiuta le scritture che fanno crescere i file, mai lo storico. Non c'è una pagina nel
validatore: è un limite dell'account, non una funzione del progetto. Manuale, capitolo 9, «Lo spazio di un'azienda».
Prima dell'aggiornamento: `du -sb ~/sws-vps/progetti/u*` sul VPS; un'area sopra 1 GB → `SWS_GATEWAY_QUOTA_SPAZIO=0`.

- [ ] QS-1 un account registrato: l'elenco dei progetti mostra «Spazio: X di 1.0 GB»; console → Risorse mostra lo
  stesso numero per la sua azienda, con 1 GB di limite (anche per un account registrato prima della dev)
- [ ] QS-2 dalla console metti il limite dell'azienda di prova sotto lo spazio usato: l'elenco mostra l'avviso
  rosso; salvare una pagina, caricare un'immagine e duplicare un progetto danno «Lo spazio è esaurito: X di Y»
- [ ] QS-3 con lo spazio pieno: aprire le pagine, cancellare un'immagine, scrivere un tag e confermare un allarme
  funzionano; lo storico continua a crescere
- [ ] QS-4 cancella un'immagine grande fino a stare sotto il limite: il salvataggio successivo passa subito
- [ ] QS-5 un'azienda con 3 progetti su 3: «Duplica» dice «Hai già 3 progetti e il limite è 3»
- [ ] QS-6 il gateway con `SWS_GATEWAY_QUOTA_SPAZIO=0`: niente rifiuti, niente avviso nell'elenco, la riga «Spazio»
  resta; console → Risorse dice che la quota non è applicata

## Collaudo dell'assenza prevista delle sorgenti — web, pannello, IDE e banco, prossima dev

Ramo `feat/assenza-prevista` (18-12-2026), fase P8 del piano
[assenza prevista e code dell'inverter](plans/2026-12-17-assenza-prevista-e-code-inverter.md). Una sorgente Modbus con
`expected_absence` è a riposo quando vale la sua condizione (un tag bool oppure una fascia oraria): il registro tace, i
tag tengono l'ultimo valore Incerto, la card mostra la luna, `<sorgente>.expected_absence` è vero e `disponibile` dice
la verità. Le prove sono nel validatore:
[Communication ▸ Expected absence](../examples/templates/sws-validator/README.md#communication--expected-absence-v_p38-web-lvgl-ide-and-runtime-log-18-12-2026).
Prima delle prove, nell'IDE: Comunicazione → Protocolli, guarda le card «absent» e «absent_always» e premi Salva (Q58).

- [ ] AP-1 Validatore `v_p38`, prove 1-3 (web e LVGL): con `p38.rest` acceso il LED «absent.expected_absence» si
  accende entro 2 s, «disponibile» resta spento, la qualità di `p38.value` è `Uncertain` e l'allarme `p38_comm` non è
  attivo (se era attivo, esce senza conferma e la riga è «Soppresso»). Con `p38.rest` spento l'allarme scatta entro
  4 s e la qualità è `Bad`. La colonna di `absent_always` è sempre a riposo, qualità `Uncertain`.
- [ ] AP-2 Validatore `v_p38`, prova 4 (registro del runtime, 3 minuti): a riposo nessun WARN e nessuna INFO della
  sorgente `absent`, salvo al più una INFO «Modbus TCP: connessione» nei primi 2 s del riposo. A ogni fine riposo
  **una** riga «sessione caduta», anche se la stessa riga è venuta un minuto prima. `absent_always` non scrive
  niente, salvo al più una riga «Modbus TCP: connessione» e una «sessione caduta» nei primi 2 s dopo l'avvio del
  runtime.
- [ ] AP-3 Validatore `v_p38`, prova 5 (IDE): la card «absent» mostra la luna grigia e «a riposo (assenza prevista)»
  durante il riposo, il pallino rosso fuori. La card «absent_always» ha sempre la luna. Lo stesso nell'albero.
- [ ] AP-4 Validatore `v_p38`, prove 6-7 (IDE, su una copia): una fascia attorno all'ora del pannello tiene la luna;
  una fascia finita da un minuto la toglie entro 2 s. `25:00` dà l'avviso nella card e nel validatore; `00:00`-`23:59`
  dà l'avviso del minuto lasciato fuori.
- [ ] AP-5 Validatore `v_p38`, prove 8-9 (IDE, su una copia): tolta l'inibizione a `p38_comm`, il validatore avvisa e la
  card «absent» mostra «Aggiungi l'inibizione»; il pulsante la mette nella bozza degli Allarmi. «Crea l'allarme di
  disponibilità» sulla card «absent_always» prepara l'allarme con `on_delay_s: 60` e
  `inhibit_tag: absent_always.expected_absence`.
- [ ] AP-6 Validatore `v_p38`, un salvataggio durante il riposo: con `p38.rest` acceso, premi Salva nella scheda
  Protocolli. Entro 2 s il LED «absent.expected_absence» è di nuovo acceso, e `p38_comm` non scatta. È il controllo
  «spariti/scritti» del supervisore (decisione 3 del maintainer).
- [ ] AP-7 Banco PowerCycleBench sul PLX800, **solo con il maintainer** (il progetto non va nel cloud né sul PLX800
  senza di lui): rigenerato con `build.py`, le 16 sorgenti `mbNN` hanno `expected_absence: {tag:
  bench.modules_expected, when: false}`. A teleruttore aperto nessun WARN «non risponde» delle `mbNN` e la luna nelle
  card; dopo `Attesa dopo l'accensione` il controllo Modbus legge i contatori come prima; un modulo tolto dal
  teleruttore scrive **una** riga per ciclo, dopo 3 giri. Con il riavvio SSH, durante «Attesa Modbus muto» nessun WARN.
  Vedi [il README del banco](progetti/power-cycle-bench/README.md#lassenza-prevista-dei-moduli-dal-18-12-2026).

---

## Collaudo dell'inibizione degli allarmi e dell'Incerto su MQTT — web, pannello e broker, prossima dev

Ramo `feat/assenza-prevista` (18-12-2026), fasi P4 e P5 del piano
[assenza prevista e code dell'inverter](plans/2026-12-17-assenza-prevista-e-code-inverter.md). Un allarme con
`inhibit_tag` è soppresso per progetto (ISA-18.2): attivo, torna normale senza conferma, e la riga di storico è
«Soppresso». I ritardi ripartono da zero alla fine dell'inibizione, solo con un valore Good. Su MQTT un valore Incerto
esce col suo valore. Le prove sono nel validatore:
[Pending checks ▸ Alarm inhibition](../examples/templates/sws-validator/README.md#pending-checks--alarm-inhibition-v_p37-web-lvgl-and-runtime-log-18-12-2026).

- [ ] P4-1 Validatore `v_p37`, prove 1-6: l'allarme attivo esce dall'elenco alla pressione di «Inhibit», la riga è
  «Soppresso» sul web e «Soppr.» sul pannello, il ritardo di `p37_delayed` riparte da zero.
- [ ] P4-2 Validatore `v_p37`, prova 2: dopo un riavvio del runtime la riga soppressa resta «Soppresso», non
  «Interrotto».
- [ ] P5-1 Validatore, prova 7 (copia del progetto, broker locale): `level_u8` saturato esce `255`, non `null`.
- [ ] D3-1 Validatore `v_p37`, prova 8 (copia del progetto con Telegram o email): l'allarme attivo inibito manda
  «⚪ SOPPRESSO PER PROGETTO» (in inglese nel validatore) con la riga «Inibito da», nessun «🟢 RIENTRATO». Un allarme
  non attivo inibito non manda niente. Decisione 4 del 18-12-2026, ramo `feat/link-remoto`.
- [ ] D4-1 Validatore `v_p37`, prove 9-10, **con l'utente Admin** (dal 18-12-2026 lo shelving chiede Supervisor o
  Admin, decisione 17): 🔇 su «Level high» attivo lo toglie dall'elenco senza conferma, sul web e
  sul pannello LVGL. La riga è «In silenzio» sul web e «Silenz.» sul pannello. La campanella dice «Condizione ancora
  vera» o «Condizione rientrata» senza ricaricare. Nell'audit c'è `alarm.shelve`. Decisione 8 del 18-12-2026, ramo
  `feat/link-remoto`.
- [ ] D4-2 Validatore `v_p37`, prova 11: alla scadenza di 1 minuto, con «Level» ancora sopra 60, «Level high» torna da
  solo nell'elenco, da confermare, con una riga nuova. Prima alla scadenza non succedeva niente.
- [ ] D4-3 Validatore `v_p37`, prove 12-13: la condizione rientra in silenzio e «Riattiva» non fa scattare niente; il
  ritardo di `p37_delayed` riparte da zero a «Riattiva».
- [ ] D4-4 Validatore `v_p37`, prova 14 (copia del progetto con Telegram o email): la messa in silenzio non manda
  niente; «Riattiva» con la condizione vera manda un «🔴 ALLARME ATTIVO» nuovo.
- [ ] D4-6 Validatore `v_p37`, prova 15 (audio del browser acceso): «Tacita» (🔊) nella campanella ferma il suono di
  «Level high». Messa in silenzio e «Riattiva» con «Level» sopra 60: lo scatto nuovo suona di nuovo. Nella campanella
  un allarme in silenzio su un tag non buono dice «Condizione sconosciuta». Revisione della fase D4, 18-12-2026.
- [ ] D4-7 Validatore `v_p37`, prova 16: con l'utente Operator `op_lan` l'alarm viewer non ha 🔇, la campanella non
  ha 🔧 né «Riattiva», ma elenca «Level high» in silenzio con lo stato della condizione. ACK funziona. Dallo schermo
  remoto lo Sviluppatore dell'azienda non ha 🔇, l'Amministratore sì. Decisione 17 del 18-12-2026, fase D10, ramo
  `feat/link-remoto`.
- [ ] D4-5 CasaDomotica, **solo lettura**: il maintainer guarda se usa la messa in silenzio. Un allarme attivo messo in
  silenzio ora esce dall'elenco, e alla fine scatta di nuovo se la condizione è vera. Un riavvio toglie il silenzio,
  come prima. Il maintainer guarda anche il ruolo di chi la usa: dal 18-12-2026 (decisione 17) un utente Operator
  non vede più 🔇, 🔧 e «Riattiva»; serve Supervisor o Admin.
- [ ] P4-3 CasaDomotica, **solo lettura**: il maintainer guarda quali allarmi hanno `inhibit_tag`, e se la regola nuova
  (un allarme attivo rientra quando comincia l'inibizione) va bene per ognuno. Questa sessione non ha letto
  CasaDomotica. Se un allarme deve restare attivo durante l'inibizione, la proposta si fa con il sì del maintainer.

---

## Collaudo delle code dell'inverter — IDE e CasaDomotica in sola lettura, prossima dev

Ramo `feat/assenza-prevista` (18-12-2026), fase P9 del piano
[assenza prevista e code dell'inverter](plans/2026-12-17-assenza-prevista-e-code-inverter.md). Il catalogo dice quali
gruppi vanno nello storico (`"history": true` sui registri): per l'inverter `main` sì, `diagnostics` no. «Dal
catalogo» mette la scelta sulla variabile (`member_history`), mai sul tipo. Le prove sono nel validatore:
[IDE ▸ History from the catalogue](../examples/templates/sws-validator/README.md#ide--history-from-the-catalogue-ide-18-12-2026).

- [ ] INV-1 Validatore, prove 1-4 (IDE, su una copia): il gruppo `main` ha «· storico», `diagnostics` no. Le righe di
  `main` nascono con lo storico acceso. Una riga tolta prima del Salva non lascia una voce orfana. Il secondo inverter
  non cambia il primo.
- [ ] INV-2 I segni di giorno, CasaDomotica **in sola lettura**, pagina Energy, con il sole e la batteria in carica:
  `grid_power` è negativo quando la casa immette in rete, `battery_power` è positivo quando la batteria si carica. Se
  un verso è sbagliato, si cambia il segno della `scala` nella ricetta `scripts/inverter/ricette/sofar_hyd_es.yaml` e
  si rigenera il catalogo (HOWTO 31, «Un modello nuovo»). Poi `verifica` dei due file del modello passa a
  «verificata» per i segni.
- [ ] INV-3 `inverter_alert_message` (registro `0x022B`, gruppo `diagnostics`): quando vale 128, confrontalo con
  `faults_1..5` e con l'app Solarman nello stesso momento. Scrivi qui cosa dicono. Se il registro è a bit come
  `faults_1..5`, la ricetta passa a `modo: bit` solo con un documento Sofar. Attenzione: la chiavetta regge un client
  alla volta. Per leggerlo senza toccare CasaDomotica usa HOWTO 31, «Provare una mappa sul campo», con `--diagnostica`.

La chiavetta che chiude la connessione dopo una raffica di timeout (02-11-2026) è coperta dalla tolleranza dei giri e
dalla riconnessione: il collaudo resta la voce 7 della sezione «Le sorgenti» più sotto.

## Collaudo del certificato client OPC UA — IDE locale e registro del runtime, prossima dev

Ramo `feat/assenza-prevista` (18-12-2026), fase P10 del piano
[assenza prevista e code dell'inverter](plans/2026-12-17-assenza-prevista-e-code-inverter.md). Un certificato client
nuovo ha il soggetto CN «SWS Runtime», O «SWS», OU = id della sorgente, C «IT», senza ST, e dura 5 anni. Un certificato
che esiste resta fino alla scadenza. Uno scaduto, o che scade entro 30 giorni, si rigenera da solo con una riga INFO e
la nuova impronta. Le prove sono nel validatore:
[Security ▸ OPC UA client certificate](../examples/templates/sws-validator/README.md#security--opc-ua-client-certificate-ide-and-runtime-log-18-12-2026).

- [ ] OC-1 Validatore, prove 1-3 (una copia su un runtime locale, `openssl` sul PC): il certificato nuovo ha il
  soggetto di SWS e 5 anni; dopo un riavvio della sorgente l'impronta non cambia.
- [ ] OC-2 Validatore, prove 4-6: un certificato vecchio che scade fra 10 giorni si rinnova con la riga INFO; uno che
  scade fra 60 giorni resta; «Sfoglia server» funziona.
- [ ] OC-3 Col tutorial T05 del manuale (`docs/manual/T05_opcua.md`), con la sicurezza accesa sul server: dopo il
  rinnovo il server mette il certificato nuovo fra i rifiutati. Approvalo come dice il T05 e annota qui il passo.

---

## Collaudo del fascicolo degli avvisi — browser, prossima dev

Ramo `feat/avvisi-dipendenze` (17-12-2026), fase F2a del piano
[avvisi delle dipendenze](plans/2026-12-17-avvisi-delle-dipendenze.md). `THIRD-PARTY-NOTICES.txt` sta in
`sws-editor/public/` e arriva in `dist/`. Il file comincia con un BOM UTF-8 al posto di una rotta con il charset.
Il determinismo (due `--scrivi`, `cmp`) è verificato; resta da guardare il browser.

- [ ] AV-4 Dall'IDE locale, dal pannello e dalla home del cloud: `/THIRD-PARTY-NOTICES.txt` si apre come testo.
  Le prime righe in italiano hanno gli accenti giusti («è», «dà», «modificarlo»), senza caratteri strani. Cerca
  «async-opcua 0.18.0»: c'è «Licence: MPL-2.0» e il link `https://crates.io/crates/async-opcua/0.18.0`. Se gli
  accenti sono sbagliati: il browser ignora il BOM, e serve una rotta con `charset=utf-8` (fase F4).

Fasi F3 e F4 (17-12-2026): il fascicolo viaggia anche accanto a `LICENSE` nell'immagine, nel Tiny TY e nei pacchetti
di `build_deploy.sh`. L'IDE e la home page hanno i link. `build_dev.sh` e `build_rc.sh` lanciano `check_licenze.sh`
prima delle gambe. Le prove sono nel validatore:
[IDE ▸ Third-party licences](../examples/templates/sws-validator/README.md#ide--third-party-licences-ide-panel-and-cloud-17-12-2026).

- [ ] AV-5 IDE locale e cloud: il menu dell'account ha «Licenze di terze parti» sotto «Esci» e sopra la firma della
  build. La voce apre il fascicolo in una scheda nuova. Lo stesso nella console.
- [ ] AV-6 Home page del cloud, senza login: il link nella scheda «E i componenti di terze parti?» e quello nel piè di
  pagina aprono il fascicolo, in italiano e in inglese.
- [ ] AV-7 Pannello con l'immagine della dev: `podman exec sws-runtime ls /usr/share/sws/licenza` mostra `LICENSE`,
  `LICENSING.md` e `THIRD-PARTY-NOTICES.txt`.
- [ ] AV-8 Pacchetto Tiny TY della dev: `tar tzf` mostra `THIRD-PARTY-NOTICES.txt` nella radice, accanto a `LICENSE`.
- [ ] AV-9 La dev parte: il log `tmp/build-<versione>-licenze.log` finisce con «check_licenze: every licence
  allowed».

## Collaudo dei font con la loro licenza — browser, prossima dev

Ramo `feat/avvisi-dipendenze` (17-12-2026), fase F1 del piano
[avvisi delle dipendenze](plans/2026-12-17-avvisi-delle-dipendenze.md). Nel browser i DSEG sono ora i `.ttf`
originali del pannello, non più i woff2 ridotti: la licenza riserva il nome «DSEG». I testi OFL di IBM Plex e Noto
Emoji viaggiano con i font. Il controllo automatico (`check_font.sh`, `cmp` fra browser e pannello) è verde; resta da
guardare il disegno.

- [ ] AV-1 Progetto dal template `sws-validator`, pagina «6 Pending», nell'IDE e nel viewer web: i simboli «Display del
  valore (p6)» e «Schermo con foto (p6)» mostrano il valore a 7 segmenti come prima. Stessa altezza, stessa
  larghezza, nessun carattere al posto sbagliato. Se fallisce: il `.ttf` disegna diverso dal woff2 di prima; guardare
  le metriche in `sws-editor/public/fonts/font.css`.
- [ ] AV-2 Un testo con font «Segmenti 14» e uno con «Segmenti 7» in grassetto, nell'IDE: si vedono, senza ricadere
  su Sans. Le lettere accentate ricadono su Sans come prima. Se fallisce: il browser non carica il `.ttf` (scheda Rete,
  `fonts/DSEG*.ttf`, tipo `font/ttf`).
- [ ] AV-3 Dalla home del cloud e dal pannello: `/fonts/IBMPlexSans-OFL.txt`, `/fonts/NotoEmoji-OFL.txt` e
  `/assets/IBMPlexSans-OFL-<hash>.txt` (il nome esatto è in `dist/assets/`) si aprono e mostrano il testo della
  licenza. Se fallisce: l'immagine porta una `dist` vecchia.

## Collaudo della messa in servizio dei moduli Modbus — IDE e pannello, prossima dev

Ramo `feat/modbus-messa-in-servizio` (17-12-2026), annidato su `feat/catalogo-2000-35-021`,
[piano](plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md). Banco: plx800-a-p3-c6-084dcf, bus RTU su
`/dev/ttyCOM2` a 9600, Pixsys 2000.35.021 all'indirizzo 1 con i dip a 0-0. Uso: manuale
[T04 §5](manual/T04_modbus.md#5-un-modulo-dal-catalogo-configurazione-e-messa-in-servizio).

- **Prima di cominciare.** Sul pannello serve una dev costruita da questo ramo: «Applica ora» e la messa in servizio
  sono rotte nuove del runtime. Un pannello più vecchio risponde «versione senza questa funzione». L'IDE è quello del
  ramo, collegato al pannello, con un utente Admin.
- **Ogni scrittura chiede il suo sì al maintainer.** Il maintainer sta ai dip e all'alimentazione del modulo.
- Le voci vanno in ordine: MS-4, MS-5 e MS-6 cambiano l'indirizzo del modulo, e MS-6 lo riporta a 1.

- [x] MS-1 IDE, card del 2000.35.021 → «Configurazione del modulo»: all'apertura la sezione legge il modulo. Sotto i
  quattro parametri c'è «Nel modulo: 1, 10, 2, 50». Il segno ≠ c'è solo dove il progetto gestisce un valore diverso.
  «Rileggi» legge di nuovo. Il log del pannello non ha «port busy» — **confermato dal maintainer il 18-12-2026**
  (plx800 con la dev.52, IDE locale dev.52): «Nel modulo: 1, 10, 2, 50», «Rileggi» rilegge, nessun «port busy»
- [x] MS-2 «Applica ora»: `filtro_dc` da 10 a 20 nella bozza, senza Save → l'esito dice «Scritto: da 10 a 20», e la
  sezione rilegge «Nel modulo: 20». Le letture dal vivo del bus continuano. Un secondo «Applica ora» dice «Già uguale,
  non scritto». Poi `filtro_dc` di nuovo a 10, «Applica ora», Save. L'audit del pannello ha le righe `modbus.setup` con
  l'utente dell'IDE. Se fallisce: la rotta, il gemello remoto o la scrittura nella sessione del bus — **confermato dal
  maintainer il 18-12-2026**: 10→20 e 20→10 scritti nella sessione del bus (nessuna sessione caduta), due righe
  `modbus.setup` con `admin` nell'audit; due «Applica ora» sul valore uguale con `written: 0`. Il Save locale non va
  sul pannello: è l'anomalia 2 del collaudo, corretta nella fase D6 (voce HD-9)
- [x] MS-3 la card ha il pulsante «Messa in servizio…» nell'intestazione. La finestra offre tre modi: dip 1-0, dip 1-1,
  «Indirizzo e seriale attuali: indirizzo 1, 9600 8N1». I valori da scrivere sono in sola lettura. Annulla non scrive
  niente (il log del pannello non ha righe «commissioning»). 18-12-2026: la finestra si apre e va bene; Annulla senza
  scritture e i valori in sola lettura da confermare con MS-4 — **confermato dal maintainer il 19-12-2026** (TC620 con la dev.53, IDE locale dev.53, CasaDomotica): la finestra si apre, Annulla senza scritture
- [x] MS-3b il disegno dei dip (18-12-2026, fase D5). Nella finestra, accanto ai modi dip 1-0 e dip 1-1, c'è il banco
  dei dip: «ON» in alto a sinistra, due fessure numerate 1 e 2, «Addr» e «Baud» in verticale sopra. Dip 1-0: la leva
  del dip 1 è piena in alto (ON), quella del dip 2 in basso (OFF). Dip 1-1: tutte e due in alto. Il modo «attuali» non
  ha disegno. Il passo «prima» ripete il disegno del modo scelto, il passo «dopo» mostra i due dip in basso (0-0).
  **Confronta il disegno con la figura del manuale 2300.35.219 §7.1** (e con l'etichetta del modulo): il verso di ON, la
  posizione delle leve, i nomi. Il disegno è generico, non la figura del costruttore. Prova anche il tema chiaro e
  quello scuro. Se fallisce: `DipSwitch.tsx`, o le chiavi `dip`, `dip_dopo` e `dip_nomi` di `2000-35-021.json` — **confermato dal maintainer il 19-12-2026**, nessun problema
- [x] MS-4 messa in servizio «attuali» verso l'indirizzo 2: indirizzo del dispositivo a 2 nella bozza, senza Save →
  «Messa in servizio…», modo «attuali». La prova d'identità dice «`id_macchina` vale 7». «Scrivi e salva»: identità,
  `indirizzo_modbus` = 2, `baudrate` = 3, `parita` = 0, salvataggio = 49600, tutti «fatto». Il registro 40004
  (ritardo) non cambia. Spegni e riaccendi il modulo: la verifica dice «Il modulo risponde all'indirizzo 2», con
  l'avviso di salvare. Save e deploy: il pallino del dispositivo torna verde all'indirizzo 2. Da annotare: come
  risponde il modulo al salvataggio (risposta normale, oppure nessuna risposta e «salvataggio incerto»).
  18-12-2026: rimandata, Mauro la prova dal vivo con i 3 dispositivi nuovi del banco — **confermato dal maintainer il 19-12-2026** sul TC620 di casa (EnergyMeter 2300 su COM1, 24 V del TC620): da indirizzo 1 a **20**, cinque passi «fatto», il bus riparte, nessuna «sessione caduta»; 24,84 V, 0,867 A, `indirizzo_modbus` 20, foglie Good. Il modulo resta a 20
- [~] MS-5 messa in servizio con i dip 1-1 (38400) e il bus a 9600, quindi col prestito della porta: indirizzo del
  dispositivo a 3 nella bozza → modo dip 1-1, conferma «in setup c'è solo il modulo nuovo». Istruzione: spegni, dip a
  1-1, riaccendi, «Fatto». La prova d'identità dice che si fa all'inizio della scrittura. «Scrivi e salva»: tutti i passi
  «fatto». Il log del pannello ha «port lent to the commissioning» e poi «port given back», senza «sessione caduta».
  Durante il prestito (pochi secondi) il pallino del bus è azzurro, «in messa in servizio», e i tag del bus sono Incerti. Poi dip a 0-0
  e riaccensione: la verifica dice «Il modulo risponde all'indirizzo 3». Save e deploy: pallino verde all'indirizzo 3.
  Se fallisce: `prestito.rs` e la riapertura della porta in `run_rtu`. 18-12-2026: rimandata, Mauro la prova dal vivo
  con i 3 dispositivi nuovi del banco — **19-12-2026: non serve, il maintainer la salta**
- [~] MS-6 ritorno all'indirizzo 1: indirizzo del dispositivo a 1 nella bozza → modo «attuali» (indirizzo 3, 9600
  8N1), «Scrivi e salva», spegni e riaccendi, verifica all'indirizzo 1. Save e deploy. Alla fine il banco è come
  all'inizio: indirizzo 1, 9600, dip 0-0, pallino verde, letture dal vivo di tensione e corrente come in EM-1.
  18-12-2026: rimandata, Mauro la prova dal vivo con i 3 dispositivi nuovi del banco — **19-12-2026: non serve, il 2300 resta a 20 nell'impianto**

## Collaudo del 2000.35.021 dal catalogo — IDE e pannello, prossima dev

Ramo `feat/catalogo-2000-35-021` (17-12-2026), annidato su `feat/object-style`. Banco: plx800-a-p3-c6-084dcf, bus
RTU su `/dev/ttyCOM2` a 9600, modulo all'indirizzo 1 con i dip a 0-0.

- [x] EM-1 IDE, bus RTU → «Dal catalogo»: c'è il Pixsys 2000.35.021, con l'immagine e la descrizione della messa in servizio — **passato il 17-12-2026** (IDE di prova del ramo, pannello del banco con la dev.51): il dispositivo nasce a unit 1, le letture dal vivo danno 25,5 V, 0,45 A, 12,2 W, cos φ 1, 0 Hz (continua)
- [x] EM-2 dopo il Save e il deploy, sul pannello tensione, corrente (in A), potenze e energie hanno i valori del carico (circa 25 V, 0,5 A, 12 W) — **confermato dal maintainer il 18-12-2026** (plx800 con la dev.52, deploy a caldo dal cloud): 25,52 V, 0,456 A, 12,12 W, cos φ 1, 0,265 kWh, qualità Good; `rtu-COM2` su `/dev/ttyCOM2` a 9600, 31 mappature
- [x] EM-3 la scheda del dispositivo non propone indirizzo, baud e parità fra i parametri di configurazione — **passato il 17-12-2026**: propone solo ritardo, filtro DC, flag di misura e cicli AC; né indirizzo, baud, parità, né i rapporti TV e TA (f32). «Leggi dal modulo» (fase 1 del piano dei moduli Modbus) mostra «nel modulo: 1, 10, 2, 50», come le letture al banco

## Collaudo dello stile di progetto degli oggetti, fasi S1 e S2 — IDE e web, prossima dev

Ramo `feat/object-style` (17-12-2026), annidato su `feat/symbol-blend`,
[piano](plans/2026-10-30-stile-grafico-di-progetto.md). Su una **copia** di un progetto con dei led. Lo stile si
sceglie in Configurazione → Progetto → Stile, sezione «Oggetti».

- [ ] OS-1 IDE, senza `object_style`: il progetto si apre e i led sono verdi e grigi come prima
- [ ] OS-2 IDE: dopo un salvataggio, nel file della pagina i led non hanno più `on_color: '#22c55e'` e `off_color: '#374151'`; un led con un colore scelto lo tiene
- [ ] OS-3 IDE e viewer web, con `isa101`: su pagina scura il led acceso è chiaro e il led spento è scuro; su pagina chiara il contrario
- [ ] OS-4 con `isa101`: un led con `on_color` scelto a mano tiene il suo colore; un led dentro una cella di griglia segue lo stile
- [ ] OS-5 LVGL, con `isa101`: i led della pagina e della griglia hanno gli stessi colori del viewer web
- [ ] OS-6 IDE, scheda Stile: le due sezioni «Simboli» e «Oggetti»; scegliendo ISA-101 i due led dell'anteprima cambiano subito, su pagina scura e chiara
- [ ] OS-7 IDE, scheda Stile: un solo Save in alto a destra e la barra verde; dopo il Save `project.yaml` ha `object_style: { name: isa101 }`; tornando a Classic la chiave sparisce
- [ ] OS-8 IDE: con `object_style: { name: pippo }` scritto a mano, il validatore avvisa e le pagine si disegnano come classic
- [ ] OS-9 IDE, viewer web e LVGL, pagina chiara: table, data_log, recipe_panel, alarm_history, kpi_tile, alarm_bell, setpoint, lang_selector con un `bg_color`/`fill` chiaro hanno testi scuri e leggibili
- [ ] OS-10 come OS-9 per trend, bar_chart, pie_chart, energy_view, e le etichette di pipe e slider sulla pagina chiara
- [ ] OS-11 pagina scura, senza stile: gli stessi 14 tipi sono identici a prima (confronto con la dev precedente)
- [ ] OS-12 pagina scura, senza stile: il validatore e i gemelli `demo-items-*` sono identici a prima, sui due motori
- [ ] OS-13 pagina chiara, senza stile (classic): riquadri, grafici, tabelle, navbutton e page_navigator hanno fondi chiari e testi scuri; **CasaDomotica: contare prima le pagine chiare e chiedere il sì**
- [ ] OS-14 IDE e web, `isa101` / `home` / `industrial` su pagina scura e chiara: ogni tipo segue lo stile; un colore scelto a mano vince
- [ ] OS-15 LVGL, gli stessi tre stili: stessi colori, raggi e stili con nome del web; i figli di un faceplate seguono lo stile
- [ ] OS-16 IDE: il bottone ha raggio, bordo e spessore nel pannello; i dieci riquadri di N3 hanno il raggio; assenti = come prima
- [ ] OS-17 IDE: un tubo nuovo non ha `pipe_style` nel file; il flusso di un tubo senza colore è blu sui viewer come nell'editor
- [ ] OS-18 IDE, con `isa101`: un led senza colori mostra nel pannello `on_color` dello stile in corsivo con «stile»; un bottone in `home` mostra raggio 20; scrivere 20 toglie il campo
- [ ] OS-19 IDE: gauge, slider e tubo con uno stile di progetto; la tendina dice «(dallo stile)», le anteprime e il canvas sono uguali; scegliere classic/flat a mano e ricaricare
- [ ] OS-20 IDE: con uno stile attivo, un bottone e un led nuovi dalla palette seguono subito lo stile, e salvati non hanno `fill`, `on_color`, `off_color`
- [ ] OS-21 assistente IA in un progetto con `isa101`: gli oggetti nuovi non scrivono i colori governati
- [ ] OS-22 validatore, pagine `v_p35` e `v_p36` sui due motori, con i quattro stili: le prove del README «Pending checks ▸ Object style»
- [ ] OS-23 LVGL: una linea verso l'alto si vede intera; la torta è chiusa a ore 12; i messaggi dell'alarm_viewer si leggono
- [ ] OS-24 pagina chiara: l'orologio della testata della cornice ha il riquadro scuro e la data si legge, sul web e su LVGL, in tutti gli stili

---

## Collaudo della dissolvenza fra le foto del simbolo — web e IDE, prossima dev

Ramo `feat/symbol-blend` (16-12-2026), annidato su `feat/area-anchor`,
[piano](plans/2026-12-02-dissolvenza-fra-le-foto-del-simbolo.md). Il validatore, «Pending checks ▸ Symbol blend»
(`v_p34`), controlli 1-6 del suo README. DS-1, DS-2, DS-4, DS-5 e DS-6 si fanno senza pannello.

- [ ] DS-1 web, `v_p34`: A passa da notte ad alba a giorno senza salti; B salta a 40 e a 80
- [ ] DS-2 web, `v_p34`: col cursore di C, a 20 e a 60 le due foto sono metà e metà; a 40 solo l'alba; da 80 solo il giorno
- [ ] DS-3 LVGL, `v_p34`: i tre simboli cambiano a gradini, nessun errore nel log (giusto fino alla fase D4)
- [ ] DS-4 IDE, editor dei simboli: la casella «Dissolvenza fra le voci» e la nota sul pannello LVGL
- [ ] DS-5 IDE, scheda «Prova»: il cursore mescola le foto; l'elenco delle voci porta il cursore a metà intervallo
- [ ] DS-6 IDE: `blend` con una sola voce a intervallo dà l'errore al salvataggio

## Collaudo dell'aggancio all'area della cornice — IDE, prossima dev

Ramo `feat/area-anchor` (16-12-2026), [piano](plans/2026-11-11-oggetti-agganciati-all-area-della-cornice.md). Il
validatore, «Navigation and time ▸ Area anchor» (`v_p33`), controlli 1-7 del suo README. Su una **copia** del progetto.

- [ ] AA-1 IDE, cornice `cornice`: testata a 80 e piede a 100; compare il riquadro con l'area di prima e di adesso e
  il numero delle pagine; le pagine non cambiano
- [ ] AA-2 IDE: «Adatta N pagine»; in `v_p33` i cinque rettangoli sono dove dice il README; niente sta sotto le fasce
- [ ] AA-3 IDE: un Ctrl+Z riporta gli oggetti di tutte le pagine; la cornice tiene le altezze nuove
- [ ] AA-4 IDE: «Lascia le pagine come sono» chiude il riquadro e non sposta niente
- [ ] AA-5 IDE: la sezione «Aggancio all'area» scrive e toglie `area_anchor`; non compare su una pagina senza cornice
- [ ] AA-6 IDE: la calamita sul bordo del piede; un rettangolo lasciato nell'angolo in basso a destra prende
  «Bordo basso» e «Bordo destro»
- [ ] AA-7 web e LVGL: `v_p33` è uguale all'IDE sui due motori
- [ ] AA-8 CasaDomotica, solo da guardare: una pagina aperta nell'IDE non cambia; nessun riquadro senza toccare la cornice

## Collaudo del report a sezioni — IDE e pannello, prossima dev

Rami `feat/report-sections-r1`…`r5` (15-12-2026), [piano](archive/2026-12-15-report-a-sezioni.md). Il validatore,
«Reports ▸ Report with sections» (report `v_report_sections`), controlli 1-10 del suo README.

- [ ] RS-1 IDE: il form di `v_report_sections` mostra l'aspetto e 8 schede di sezione, con ▲ ▼ ×
- [ ] RS-2 IDE: «Anteprima PDF» mostra il PDF nel riquadro senza salvare; «Apri in una scheda» apre lo stesso PDF
- [ ] RS-3 PDF: titolo col colore d'accento, logo in alto a destra, riepilogo con le ore in «h» e una riga per giorno
- [ ] RS-4 PDF: il grafico a linee e quello a barre; in un solo giorno le etichette mostrano solo l'ora e restano nel riquadro
- [ ] RS-5 PDF: la sezione Energia ha i totali del periodo e la ripartizione, con «non attribuito» in fondo
- [ ] RS-6 IDE: «Passa alle sezioni» su un report semplice dà tre schede e toglie tag, passo e allarmi dal form
- [ ] RS-7 IDE: un tag senza storico in un report dà un avviso del validatore, col nome del tag
- [ ] RS-8 pannello: «Genera ora» salva PDF ed Excel; l'Excel ha un foglio per sezione
- [ ] RS-9 il PDF si apre in Chrome, in Evince e in Acrobat, e si stampa nitido
- [ ] RS-10 IDE del cloud con un pannello collegato: l'anteprima arriva dal pannello
- [ ] RS-11 un report di prima (senza sezioni) esce uguale a prima
- [ ] RS-12 PDF: nella tabella degli allarmi il messaggio è un testo, non una chiave `{{…}}` (controllo 11 del README)

## Collaudo dell'oggetto «Energia» sul pannello LVGL — prossima dev

Ramo `feat/energy-view-lvgl` (15-12-2026), [piano](plans/2026-12-15-energy-view-lvgl.md). Il validatore, «Energy ▸
The object «Energy»» (`v_p11`), controlli 9-13 del suo README.

- [ ] EL-1 LVGL, `o_p11_house`: testata, 6 riquadri, barre e ripartizione, con gli stessi numeri del web; niente flusso
- [ ] EL-2 LVGL: «Mese», ◀, ▶, «Anno», «Giorno» e «Oggi» rispondono a un tocco; sul periodo corrente ▶ e «Oggi» sono grigi
- [ ] EL-3 LVGL: il tocco su una barra fissa ora e kWh in alto a destra; il secondo tocco li toglie
- [ ] EL-4 LVGL: «Room ›» scende nel gruppo, «House» nella testata risale; sotto il gruppo resta solo «Consumption»
- [ ] EL-5 LVGL, `o_p11_room`: stretto, le barre stanno sopra la ripartizione
- [ ] EL-6 LVGL sul TC620 e sul WP630: la pagina resta fluida; i dati del periodo corrente si aggiornano entro 60 s
- [ ] EL-7 CasaDomotica: se una pagina del pannello LVGL ha `energy_view`, ora lo disegna (prima era vuota)

---

## Collaudo del trend a tutto schermo e del menù delle tracce — web e LVGL, prossima dev

Ramo `fix/trend-marker-and-series-menu` (15-12-2026), [piano](plans/2026-12-15-trend-marker-e-menu-tracce.md). Il
validatore, «Charts ▸ Trend series menu» (`v_p32`), controlli 1-7 del suo README.

- [ ] TM-1 web col dito, `o_p32_few`, ⤢: un tocco col dito che si muove lascia il marker M1 e la finestra dei valori
- [ ] TM-2 web col dito: un tocco sul marker lo toglie; con due marker la finestra va via e resta la tabella
- [ ] TM-3 web, `o_p32_many`: il pulsante «Tracce 13/13» al posto della legenda; l'elenco accende e spegne le tracce,
  «Tutte» e «Nessuna» funzionano, un tocco fuori lo chiude
- [ ] TM-4 web, ⤢ di `o_p32_many`: la barra non ha i pulsanti delle tracce; «⬇ CSV», «⬇ PNG» e ✕ si vedono
- [ ] TM-5 LVGL, `o_p32_many`: «Tracce 13/13» porta a tutto schermo con l'elenco aperto; le righe scorrono col dito;
  nessun testo del grafico traspare dall'elenco
- [ ] TM-6 LVGL, ⤢ di `o_p32_few`: il tocco col dito che si muove lascia M1 coi valori; il secondo marker dà le misure
- [ ] TM-7 CasaDomotica, pagina Energy: il trend con 13 tracce ha il pulsante «Tracce»; a tutto schermo il marker resta

---

## Collaudo del deploy a caldo — IDE e pannello, prossima dev

Ramo `feat/hot-deploy` (13-12-2026, sessione B), parte 5 del
[piano dei quattro semi](plans/2026-12-13-quattro-semi-in-una-sessione.md). Le prove sono anche nel validatore,
sezione «IDE ▸ Hot deploy» del suo [`README.md`](../examples/templates/sws-validator/README.md). Il pannello deve
avere la stessa dev: uno più vecchio risponde 404 e l'IDE lo dice.

- [ ] HD-1 IDE collegato a un pannello, pulsante Deploy: la finestra mostra il pannello, «Deploy a caldo» per primo
  con il riepilogo, e «Deploy con riavvio»; con niente di cambiato dice «Niente da riavviare»
- [ ] HD-2 un tag nuovo e una pagina cambiata, a caldo: il pannello mostra la pagina nuova senza schermata di attesa;
  nel registro del pannello nessun «starting … task» delle sorgenti; gli script tengono il loro `state`
- [ ] HD-3 la dimensione delle pagine cambiata: «Deploy a caldo» è spento e dice perché; «Deploy con riavvio» va
- [ ] HD-4 deploy al salvataggio: un Save fa un deploy a caldo; con un cambio che non va a caldo la barra del Deploy
  dice «Deploy a caldo non possibile: …» e il pannello resta com'era
- [ ] HD-5 PLX800 col teleruttore (lo fa il maintainer): con «Alla fermata: stato sicuro» un deploy con riavvio spegne
  le uscite; con «Tieni le uscite» un deploy a caldo che cambia la sorgente e un deploy con riavvio lasciano il
  teleruttore acceso; `systemctl --user stop` del runtime lo spegne
- [ ] HD-6 pannello web aperto durante un deploy a caldo: la pagina si aggiorna in meno di un secondo
- [ ] HD-7 la chiusura del progetto (Chiudi, o un deploy con riavvio) non perde gli ultimi campioni dello storico:
  il trend mostra i valori fino all'istante della chiusura
- [ ] HD-8 (anomalia 1 del collaudo della dev.52, 18-12-2026, fase D6) plx800 del banco col teleruttore chiuso
  (uscita 0), IDE **locale** collegato con un utente del progetto (`conferma: project-session` il 18-12): un Save con
  «deploy al salvataggio» acceso fa il deploy a caldo, senza finestre; `io.out0` resta true, i 24 V restano presenti.
  «Deploy con riavvio» dallo stesso IDE si ferma ancora prima di toccare niente, e la finestra dice che il deploy a
  caldo senza utenti si può fare. Validatore: «IDE ▸ Hot deploy», punto 6
- [ ] HD-9 (anomalia 2 dello stesso collaudo, fase D6) stesso banco: la barra verde sotto la testata dice «Valgono
  adesso anche sul pannello» solo dopo un deploy riuscito. Con un cambio che non va a caldo (copia del progetto, misura
  delle pagine), a ogni Save: nessuna finestra, barra gialla «Il pannello NON le ha ricevute: …» col pulsante
  «Deploy…», che apre la finestra del deploy. Validatore: «IDE ▸ Hot deploy», punto 7
- [x] HD-10 (voce nuova del collaudo della dev.52; nel resoconto del 18-12 si chiama «HD-1», ma il numero HD-1 era già
  preso) deploy a caldo dal cloud sul plx800 del banco con il teleruttore chiuso (uscita 0) — **confermato dal
  maintainer il 18-12-2026**: 566 letture ogni 0,5 s, `io.out0` sempre true, 24 V sempre presenti, ripartita solo
  `rtu-COM2`, 0 script ripartiti. Il deploy a caldo vale solo per lo stesso progetto (stesso nome)

---

## Collaudo del navigatore a riga singola — web e LVGL, prossima dev

Ramo `feat/nav-drill` (13-12-2026, sessione B), parte 4 del
[piano dei quattro semi](plans/2026-12-13-quattro-semi-in-una-sessione.md). Le prove sono anche nel validatore,
controlli 9-11 di «Navigation and time ▸ Navigators» del suo [`README.md`](../examples/templates/sws-validator/README.md).

- [ ] ND-1 `homeassistant-pro` sul web e su LVGL, il navigatore della cornice: su «Panoramica» (un gruppo, la pagina
  iniziale) le quattro sottopagine, nessuna accesa, e «‹ Indietro» verso l'ultima pagina in cima (`pro_p6`); su una
  sottopagina le sorelle, lei accesa, e «‹ Indietro» verso «Panoramica»; su `pro_p6` le due pagine in cima, lei
  accesa, senza «‹ Indietro»
- [ ] ND-2 il validatore, `v_p8`, prova F: una riga sola con «‹ Indietro», «Navigatori» acceso e «Ora del pannello»
- [ ] ND-3 LVGL: nel piede del validatore un tocco sul gruppo acceso apre la pagina del gruppo; il bottone della pagina
  corrente non fa niente
- [ ] ND-4 IDE: «Riga singola» è la prima sorgente e quella di un navigatore nuovo; niente «Righe»; «Testo di
  «indietro»» cambia il testo sui due motori
- [ ] ND-5 la lingua dei contenuti: «‹ Back» in inglese, «‹ Indietro» in italiano, sui due motori

---

## Collaudo delle unità a tendina — IDE locale e cloud, web e LVGL, prossima dev

Ramo `feat/unit-picker` (13-12-2026, sessione B), parte 3 del
[piano dei quattro semi](plans/2026-12-13-quattro-semi-in-una-sessione.md). Le prove sono anche nel validatore,
sezione «IDE ▸ Units of measure» del suo [`README.md`](../examples/templates/sws-validator/README.md).

- [ ] UM-1 un gauge legato a un tag con unità: il campo dice «dal tag: kW» in corsivo; la tendina ha la ricerca e i
  gruppi; «m3» trova «m³» e «m³/h»; un clic su «bar» scrive `unit: bar` in `project.yaml` (testo semplice)
- [ ] UM-2 un gauge con `unit: ""` nel file: il campo dice «Nessuna unità»; «dal tag» toglie la riga dal file e il
  gauge mostra di nuovo l'unità del tag, sul web e sul pannello
- [ ] UM-3 «Personalizzata…»: il campo di testo si apre; «colpi/min» con spazi prima e dopo si salva senza spazi; con
  una lingua in più il testo personalizzato si può tradurre come prima
- [ ] UM-4 gli altri posti: righe della tabella, ⚙ di una variabile (anche da un registro Modbus), membri di un tipo,
  ingressi di un simbolo, «+ nuovo tag» rapido: la stessa tendina, senza «dal tag»
- [ ] UM-5 il trend: il campo «Unità dell'asse» scrive `unit`; l'unità compare accanto al numero più alto dell'asse
  condiviso, sul web e sul pannello
- [ ] UM-6 il grafico a barre: «50 W» e «12 %» con lo spazio, sul web e sul pannello (pagine 17-22 del validatore)
- [ ] UM-7 le misure fra i marker di un trend in mA o in m³/h: «mAh» e «m³», mai «kmAh» o «km³»

---

## Collaudo dell'ordinamento salvato dei Progetti — IDE locale e cloud, prossima dev

Ramo `feat/project-sort` (13-12-2026, sessione B), parte 2 del
[piano dei quattro semi](plans/2026-12-13-quattro-semi-in-una-sessione.md).

- [ ] PS2-1 la prima apertura della pagina dei progetti: l'ultimo aperto in cima, colonna «Aperto» con ▾
- [ ] PS2-2 un clic su «Nome» ordina dalla A; un secondo clic dalla Z; un clic su «Dimensione» dal più grande
- [ ] PS2-3 ricaricata la pagina, ordinamento e filtro WEB/LVGL restano; in un altro browser con lo stesso account
  anche
- [ ] PS2-4 la finestra stretta (meno di 1240 px): «Ordina per» mostra lo stesso ordinamento della tabella
- [ ] PS2-5 nel cloud: aprire un progetto e tornare all'elenco, il progetto è in cima; un rinomina non lo sposta; un
  duplicato va in fondo
- [ ] PS2-6 un utente con due aziende vede la colonna «Azienda»; con un'azienda sola no; l'amministratore di
  piattaforma vede ancora la riga «Altre aziende»

---

## Collaudo del «⬇ CSV» fuori dall'asse — web e LVGL, prossima dev

Ramo `fix/trend-csv-button` (13-12-2026, sessione B), parte 1 del
[piano dei quattro semi](plans/2026-12-13-quattro-semi-in-una-sessione.md). Il validatore, «Charts ▸ Trend», controllo
16 del suo README.

- [ ] CSV-1 web, `v_p15`: il numero più alto dell'asse sta sotto «⬇ CSV» e ⤢, sui tre trend
- [ ] CSV-2 LVGL, `v_p15`: il numero più alto sta sotto ⤢; la legenda sta nella riga di ⤢, a sinistra
- [ ] CSV-3 CasaDomotica, pagina Energy: i trend hanno la fascia in alto e restano leggibili (il grafico è più basso
  del lato dei pulsanti)

---

## Collaudo della correzione «il cambio pagina LVGL chiede una pagina sola» — sul TC620, prossima dev

Ramo `fix/lvgl-page-by-id` (13-12-2026). Nato dal collaudo della dev.49 sul TC620 col validatore (39 pagine): 3-5 s
a ogni cambio pagina col viewer LVGL, perché il viewer scaricava le pagine una per una fino all'id giusto. Misura
prima della correzione: 39 pagine in fila 4,8 s, una pagina per id 0,17 s.

- [ ] PG-1 viewer LVGL, validatore: un tocco nel menù di Gauges e di Charts dà la pagina nuova in meno di 1 s
- [ ] PG-2 una finestra (popup) del validatore si apre come prima, col suo contenuto
- [ ] PG-3 CasaDomotica col viewer LVGL: il cambio pagina è veloce e le pagine sono quelle giuste

## Collaudo della correzione «pannello lento sui grafici» — sul TC620, pagina Energy di CasaDomotica

Piano `docs/plans/2026-12-12-pannello-lento-sui-grafici.md`, ramo `fix/pannello-lento-grafici` (12-12-2026). Prima
dell'aggiornamento, col popup del trend di 24 ore aperto e fermo, il thread principale del processo GPU stava al
100 %. Le misure le fa la sessione in sola lettura, come il 12-12.

Collaudo sulla 2.28.0-dev.47 del 12-12-2026: letture via ssh (i tempi di CPU dei thread da `/proc`, 2 misure di
10 s) e il viewer del pannello in Chrome sul PC.

- [x] L1 popup del trend di 24 ore aperto e fermo: il thread principale del processo GPU sotto il 50 % — confermato
  il 12-12-2026: 2,4 % (prima 100 %), renderer 4 %, la GPU a 200 MHz (prima 800)
- [x] L2 nel popup, il dito che legge da un lato all'altro: la linea e la finestra dei valori seguono il dito senza
  ritardo visibile — confermato dal maintainer il 12-12-2026: renderer 39-43 %, processo GPU 32-35 %
- [x] L3 la pagina Energy: il flusso nei tubi avanza a piccoli scatti, tutti i tubi insieme; il pannello risponde
  ai tocchi — confermato dal maintainer il 12-12-2026; nel viewer `steps(10)` e i tubi alla stessa fase. La pagina
  senza popup costa ancora il 40 % del renderer e il 28 % del processo GPU: sono i dati, 13-20 al secondo, fuori
  da questo piano
- [x] L4 chiuso il popup, lampeggi, rotazioni e flusso della pagina ripartono — confermato il 12-12-2026: nel
  viewer il flusso è `paused` con la vista estesa aperta e `running` dopo la chiusura; sul pannello il processo
  GPU passa dal 2,4 % al 28 %
- [x] L5 uno zoom nel popup, poi uno spostamento col dito: il grafico segue il dito, e al rilascio arrivano dati ed
  etichette nuovi — confermato dal maintainer il 12-12-2026, con un'anomalia (L5a)
- [ ] L5a durante lo spostamento resta fermo un pezzo di traccia ai bordi, soprattutto a destra: il web non taglia
  le tracce al riquadro del grafico (LVGL sì, `trend.rs:1311`). Correzione sul ramo `fix/trend-pan-margins`, esce
  nella dev.48 insieme alla fase B4. Nello stesso ramo: un tubo che si accende dopo una pausa scatta alla fase
  degli altri
- [ ] L6 dopo qualche giorno, la memoria del processo GPU (RAM e swap): se cresce ancora, un seme a parte. Il
  12-12-2026, con Chromium acceso da 7 giorni e 18 ore: 132 MB in RAM e 325 MB nello swap (il 12-12 sulla dev.44:
  215 + 237)

## Collaudo della fase B6 del grafico a barre — qualità per barra, colori, binario, ordinamento

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase B6, ramo `feat/bar-colors-quality` (12-12-2026). Le voci
sono nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Bar chart colours and
quality» (pagina `v_p22`, 7 controlli).

- [x] B6-1 `o_p22_quality`, sul web e sul pannello LVGL: «Server» (Bad), «Car» e «Fridge» (mai ricevuti) grigi e
  tratteggiati con «?», anche nella legenda (controllo 1)
  — confermato dal maintainer il 13-12-2026, validatore sul TC620: web e LVGL confrontati da Claude (test 14)
- [x] B6-2 «Write 150 W»: «Fridge» a 150 W, poi di nuovo «?» dopo circa 10 s; «House» e «Heat pump» mai grigi
  (controllo 2). Sul pannello vero, non in istantanea: lì il tempo è simulato
  — confermato dal maintainer il 13-12-2026: il web da Claude (istantanee a 2 s e 15 s), LVGL dal maintainer sul
  TC620 (test 14)
- [x] B6-3 `o_p22_stacked`: niente segmento per «Server», «?» sopra la colonna (controllo 3)
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 14)
- [x] B6-4 `o_p22_energy` e `o_p22_sorted`: «Grid» rosso sotto lo zero, binari, la più lunga in alto; l'ordine sulla
  lunghezza B, A, C, e un tocco su «A» non riordina (controlli 4-5)
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 14). L'ordine oggi usa il valore col segno:
  «Grid» a −1200 W va sotto «Battery» a 400 W. **Decisione del maintainer, 13-12-2026: si ordina sulla lunghezza
  vera, senza segno.** La correzione va nel ramo `fix/` delle barre dopo il collaudo, e si prova nella dev dopo
- [x] B6-5 `o_p22_auto` e IDE: la tavolozza chiara sullo sfondo chiaro; «Colori automatici» su un grafico scuro scrive
  la tavolozza scura; colore sotto lo zero, ordine, binario e qualità nel pannello (controlli 6-7)
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 e IDE del cloud controllato da Claude in Chrome
  (test 14). Nella riga della serie il campo «max» è stretto (10000 si legge «10(»): va nello stesso ramo `fix/`
- [x] B6-6 CasaDomotica nel cloud, pagina Energy: le barre senza dato diventano «?» (atteso: il cloud non raggiunge le
  sorgenti di casa). Sul pannello di casa le barre restano colorate
  — confermato dal maintainer il 13-12-2026, IDE del cloud e TC620 (test 4)

## Collaudo dei preset del gauge — forme, accento, font, il centro che segue gli angoli

Piano `docs/plans/2026-12-13-gauge-anteprime-e-preset.md`, ramo `feat/gauge-presets` (13-12-2026, sessione B). Le
voci sono nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Gauges ▸ Gauge presets»
(pagina `v_p31`, 7 controlli). Le 18 forme e i 7 accenti sono da rivedere qui: il maintainer dice quali tenere e come.

- [ ] GP1 Righe 1 e 2 di `v_p31`, web e LVGL: ogni gauge è la forma della sua etichetta (lancette affusolate, numeri
  del cruscotto, lancetta arancio, arco spesso e sottile, anelli, font mono e serif, quadrante scuro e bianco, ISA)
- [ ] GP2 Semicerchi, quarto di cerchio e tachimetro, web e LVGL: riempiono la casella, niente testo fuori o
  sovrapposto; il tachimetro ha il quadrante tondo con la scala in alto. E `o_p24_half` di «Gauge basics»
- [ ] GP3 Riga 3, web e LVGL: i 7 accenti, nessun arco giallo, arancio o rosso
- [ ] GP4 Riga 4, web e LVGL: tutti i testi di «Mono» monospaziati e di «Serif» con le grazie
- [ ] GP5 IDE: «Preset» e «Accento» sulla stessa riga in cima a «Stile»; la griglia di tre colonne; niente «Colore
  dell'arco» nel gruppo «Arco»; «Personalizzato» su `o_p31_mono`; niente «Accento» su strumenti e ISA
- [ ] GP6 IDE: su `o_p31_acc_blue` «Anello KPI» poi «Semicerchio»: l'accento resta blu; Ctrl+Z due volte, Ctrl+Y una
- [ ] GP7 IDE: «Accento» → «Viola», poi «Altro colore» `#123456` → «Personalizzato»; Ctrl+Z torna a «Viola»; le
  anteprime del menù su pagina scura e chiara

## Collaudo della fase 5 del gauge — lo stile ISA

Piano `docs/archive/2026-12-12-revisione-gauge.md`, fase 5, ramo `feat/gauge-style-isa` (13-12-2026). Le voci sono nel
[README di `sws-validator`](../examples/templates/sws-validator/README.md), «Gauges ▸ Gauge ISA» (pagine `v_p29` e
`v_p30`, 8 controlli).

- [x] GA5-1 `o_p29_normal`, web e LVGL: fondo scala grigio sottile, banda grigia più scura da 0 a 70, tacche grigie a
  70 e 90, setpoint ambra a 75; puntatore grigio a triangolo fuori dal fondo scala; «62» e «%» al centro senza
  riquadro; «Level» in basso; niente verde, giallo o rosso
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-2 I cinque stati di `v_p29`: in avviso puntatore giallo, bordo giallo attorno al valore e «!» sopra; in
  allarme puntatore rosso, riquadro pieno rosso col valore bianco; il valore non si sposta; «?» senza puntatore né
  riquadro; 120 col puntatore a 100, il riquadro rosso e il triangolo dopo l'estremità
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-3 I piccoli (70×85 e 100×100): valore, unità ed etichetta che non toccano banda e numeri; sopra 200 W
  puntatore giallo e riquadro
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-4 Quattro soglie: la banda solo da 30 a 70, quattro tacche grigie (10, 30, 70, 90)
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-5 Lo specchiato (flip_h): scala da destra a sinistra, testi diritti, puntatore rosso in basso a sinistra
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-6 Lo slider ISA accanto: grigio e piatto come «Normal 62»
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-7 `v_p30`: fondo scala e tacche grigio medio, banda grigio chiaro, testi e puntatore scuri; avviso e allarme
  come in `v_p29`
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)
- [x] GA5-8 IDE: «ISA-101» nello stile; la lancetta senza «+» con «Triangolo» in grigio; il quadrante dietro il «+»;
  niente «Colore dell'arco». E in `v_p25` i numeri di `o_p25_triangle` fuori dal puntatore
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 11)

## Collaudo della fase 4 del gauge — lo stile strumento

Piano `docs/archive/2026-12-12-revisione-gauge.md`, fase 4, ramo `feat/gauge-style-instrument` (13-12-2026). Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Gauges ▸ Gauge instrument» (pagine
`v_p28` e `v_p27`, 7 controlli).

- [x] GA4-1 `o_p28_normal`, web e LVGL: quadrante scuro con ghiera, numeri 0, 20 … 120 dentro le tacche, una tacca
  minore fra due numeri; bande gialla 70–90 e rossa 90–120; lancetta affusolata, perno senza foro; «Pressure» e
  «bar» sopra il perno, «62» nella finestrella, che non tocca lo 0 e il 120
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)
- [x] GA4-2 I cinque stati di `v_p28`: bordo grigio, giallo, rosso; il triangolo «!» nella finestrella, a sinistra del
  valore, che non si sposta; «?» senza lancetta; 140 con la lancetta a fine scala e il triangolo dopo l'estremità
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)
- [x] GA4-3 I due 100×100: senza tacche minori né numeri, valore ed etichetta che non si toccano; sopra 200 W il bordo
  giallo e il triangolo
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)
- [x] GA4-4 «0–250 W»: 0, 50 … 250 con quattro tacche minori, «Power» che non tocca 100 e 150; «0–100»: 0, 20 … 100
  con una tacca minore
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)
- [x] GA4-5 Lo specchiato (flip_h): scala da destra a sinistra, testi diritti, triangolo nella finestrella a destra del
  valore
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)
- [x] GA4-6 `v_p27`, riga «Instrument»: quadrante bianco, finestrella grigio chiaro, testi scuri, sul web e sul
  pannello
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)
- [x] GA4-7 IDE: «Strumento» nello stile; lancetta e quadrante senza «+»; niente «Colore dell'arco»; tacche minori 1 in
  grigio su 0–120, 4 su 0–250
  — verificato da Claude il 13-12-2026 (web dal viewer del TC620 e LVGL coi suoi dati, `tmp/test-changes/2026-12-13/`; IDE del cloud), su richiesta del maintainer (test 10)

## Collaudo della fase 3 del gauge — gli stili arco e anello

Piano `docs/archive/2026-12-12-revisione-gauge.md`, fase 3, ramo `feat/gauge-styles-arc-ring` (13-12-2026). Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Gauges ▸ Gauge styles» (pagine `v_p26`
e `v_p27`, 6 controlli).

- [x] GA3-1 Riga «Arc» di `v_p26`, web e LVGL: arco aperto in basso, spesso, senza lancetta; valore grande al centro;
  soglie e setpoint fuori dall'arco
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 9)
- [x] GA3-2 I cinque stati, web e LVGL: verde senza segno; giallo e rosso col triangolo «!»; «?» grigio senza arco;
  120 con l'arco pieno e il triangolo dopo l'estremità
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 9)
- [x] GA3-3 Riga «Ring» di `v_p26`: anello intero, estremi piatti, senza minimo e massimo; «Level» sotto l'anello senza
  toccarlo
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 9)
- [x] GA3-4 Le misure piccole: valore e «W» dentro il cerchio a 70 px; «7999» dentro l'arco 100×100; sopra 200 W il
  triangolo giallo anche a 70 px
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 9)
- [x] GA3-5 `v_p27`, pagina chiara: fondo scala grigio chiaro, testi scuri, sul web e sul pannello
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 9)
- [x] GA3-6 IDE: «Stile del gauge» in cima a «Stile»; «+ Lancetta» e «+ Quadrante» sull'arco; da classico ad arco su un
  gauge di `v_p25` gli angoli −135/135 spariscono dal file
  — confermato dal maintainer il 13-12-2026 il punto 1; il punto 2 lo copre `sws-editor/tests/gaugeStylesPanel.test.tsx` (test 9)
- [x] GA3-7 CasaDomotica nell'IDE dopo l'aggiornamento: i gauge restano classici e uguali a prima (nessun file
  cambia)
  — confermato dal maintainer il 13-12-2026, IDE del cloud (test 4)

## Collaudo della fase 2 del gauge — i parametri di disegno e il pannello per parti

Piano `docs/archive/2026-12-12-revisione-gauge.md`, fase 2, ramo `feat/gauge-drawing-params` (13-12-2026). Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Gauges ▸ Gauge drawing» (pagina `v_p25`,
6 controlli).

- [x] GA2-1 `o_p25_thick`, web e LVGL: arco piatto di 20 px; zona rossa pallida; soglia 70 e setpoint 40 attraverso l'arco
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 8)
- [x] GA2-2 `o_p25_tapered`, `o_p25_triangle`, `o_p25_bare`: lancetta affusolata; triangolo fuori dall'arco; solo l'arco
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 8)
- [x] GA2-3 `o_p25_moving` sul pannello LVGL (TC620): la lancetta scorre in 1,5 s, senza scatti; si misura `canvas.gauge`
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 8)
- [x] GA2-4 `o_p25_ticks` e `o_p25_dial`: 0, 50, 100… con le minori; quadrante con cornice intero anche sul pannello
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 8)
- [x] GA2-5 `o_p25_small`, `o_p25_crowd`, `o_p25_nolabels`: niente numeri sotto 120 px; numeri che non si toccano; senza numeri
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 8)
- [x] GA2-6 IDE, pannello di un gauge: quattro parti in «Stile»; i campi assenti in grigio; 10 nello spessore scrive «assente»
  — confermato dal maintainer il 13-12-2026, con il confronto web e LVGL di Claude (test 8)
- [x] GA2-7 I 100×100 di CasaDomotica sul pannello di casa: uguali a prima (nessuno usa i campi nuovi)
  — confermato dal maintainer il 13-12-2026, CasaDomotica sul TC620 col viewer web (test 2)

## Collaudo della fase 1 del gauge — una disposizione per i due motori

Piano `docs/archive/2026-12-12-revisione-gauge.md`, fase 1, ramo `feat/gauge-layout` (13-12-2026). Le voci sono nel
[README di `sws-validator`](../examples/templates/sws-validator/README.md), «Gauges ▸ Gauge basics» (pagina `v_p24`, 7
controlli).

- [x] GA1-1 `o_p24_default` e `o_p24_hz`, web e LVGL: stessa geometria; «50.3» con la lancetta poco a destra della cima
  — confermato dal maintainer il 13-12-2026, TC620 col viewer LVGL e browser del PC (test 7)
- [x] GA1-2 `o_p24_unknown`: «?» grigio, solo il fondo scala, niente lancetta
  — confermato dal maintainer il 13-12-2026, TC620 col viewer LVGL e browser del PC (test 7)
- [x] GA1-3 `o_p24_over` e `o_p24_under`: «130» con l'arco rosso pieno e il triangolo dopo la fine; «-20» col
  triangolo verde prima dell'inizio
  — confermato dal maintainer il 13-12-2026, TC620 col viewer LVGL e browser del PC (test 7)
- [x] GA1-4 `o_p24_full`: 5 tacche numerate, zone trasparenti, tacche delle soglie a 70 e 90, il segmento blu a 65
  — confermato dal maintainer il 13-12-2026, TC620 col viewer LVGL e browser del PC (test 7)
- [x] GA1-5 `o_p24_hidden` e `o_p24_flip`: niente valore né unità; 100 a sinistra, l'arco cresce da destra, testi diritti
  — confermato dal maintainer il 13-12-2026, TC620 col viewer LVGL e browser del PC (test 7)
- [x] GA1-6 `o_p24_colors`, `o_p24_small`, `o_p24_half`: sfondo e testi ambra; 100×100 senza decimali; mezzo cerchio
  — confermato dal maintainer il 13-12-2026, TC620 col viewer LVGL e browser del PC (test 7)
- [ ] GA1-7 `homeassistant-pro`, `pro3_rete_hz_g` sul pannello LVGL: la lancetta si muove sui decimali, non su 49/50/51
  — 13-12-2026: non provato, serve `homeassistant-pro` su un pannello LVGL
- [x] GA1-8 CasaDomotica sul pannello di casa, pagine Energy e Garage: i gauge uguali all'IDE; nel cloud «?» (atteso)
  — confermato dal maintainer il 13-12-2026: il web sul TC620 e l'IDE (test 2 e 4); la parte LVGL con CasaDomotica di
  nuovo sul TC620, i 12 gauge di Energy e i 6 di Garage uguali sui due motori nelle istantanee di Claude (test 15)

## Collaudo della fase G1 — la griglia del trend e i numeri tondi

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase G1, ramo `feat/trend-grid` (12-12-2026). Le voci sono nel
[README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Trend grid» (pagina `v_p23`, 5
controlli).

- [x] G1-1 `o_p23_default`, web e LVGL: numeri tondi con gli stessi decimali, linee sui numeri, nessuna linea dello zero
  — confermato dal maintainer il 13-12-2026, validatore sul TC620: web e LVGL confrontati da Claude (test 12)
- [x] G1-2 `o_p23_zero`: una linea sottile fra due numeri, una linea più chiara a 0
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 12)
- [x] G1-3 `o_p23_dashed` e `o_p23_dots`: tratteggio di 2 px; punti con la scala fissa 0..100 e quattro linee sottili
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 12)
- [x] G1-4 `o_p23_none` e `o_p23_own`: niente griglia ma numeri e zero; la colonna arancione della scala propria tonda
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 12). Sul web il «⬇ CSV» copre ancora il «100»:
  è la voce 2 della coda di B
- [x] G1-5 IDE: la sezione «Griglia» del trend; «Linea dello zero» scrive `zero_line: true`
  — confermato dal maintainer il 13-12-2026, IDE del cloud controllato da Claude in Chrome (test 12)
- [x] G1-6 CasaDomotica, pagine Energy e Garage: i trend hanno numeri tondi, le tracce stanno dentro il grafico
  — confermato dal maintainer il 13-12-2026, CasaDomotica sul TC620 col viewer web (test 3)

## Collaudo della misura nel riepilogo del progetto

Ramo `fix/page-size-summary` (12-12-2026). Nato dalla pagina-finestra «Energy dati» di CasaDomotica (1200×800).

- [x] PS-1 IDE, pagina «Energy dati», niente selezionato: in fondo al pannello «Pagine nuove: 1280×800 · …» e sotto
  «Questa pagina: 1200×800». Su una pagina da 1280×800 la seconda riga non c'è
  — confermato dal maintainer il 13-12-2026, IDE del cloud (test 4)

## Collaudo della fase B5 del grafico a barre — la legenda

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase B5, ramo `feat/bar-legend` (12-12-2026). Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Bar chart legend» (pagina
`v_p21`, 7 controlli).

- [x] B5-1 `o_p21_right`, `o_p21_top`, `o_p21_auto`: la legenda a destra con i valori allineati, sopra in tre colonne
  lette in giù, sotto in quattro colonne senza «…»; il grafico finisce prima della legenda (controlli 1-3)
  — confermato dal maintainer il 13-12-2026, validatore sul TC620: web e LVGL confrontati da Claude (test 13)
- [x] B5-2 `o_p21_right`, nel viewer web e sul pannello LVGL: un tocco su «Car» e su «House» nasconde le barre, le
  voci diventano grigie coi valori, l'asse si accorcia; un secondo tocco le rimette. Uno scorrimento che parte dal
  grafico fa ancora scorrere la pagina (controllo 4)
  — confermato dal maintainer il 13-12-2026: i tocchi nelle istantanee di Claude sui due motori, lo scorrimento dal
  maintainer sul TC620 (test 13)
- [x] B5-3 `o_p21_stacked`: un tocco su «Heat pump» toglie il segmento dal totale e l'asse lo segue (controllo 5)
  — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 13)
- [x] B5-4 `o_p21_horizontal`: i numeri dell'asse e i valori dopo la punta si fermano prima della legenda a destra
  (controllo 6) — confermato dal maintainer il 13-12-2026, validatore sul TC620 (test 13)
- [x] B5-5 IDE: posizione, ordine, colonne, «Valori nella legenda» nella sezione «Testo»; grigi con la legenda spenta;
  un clic sulla legenda nell'editor seleziona il grafico e non nasconde niente (controllo 7)
  — confermato dal maintainer il 13-12-2026, IDE del cloud controllato da Claude in Chrome (test 13)

## Collaudo della fase B4 del grafico a barre — nomi e valori ruotati

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase B4, ramo `feat/bar-label-angles` (12-12-2026). Le voci
sono nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Bar chart angles»
(pagina `v_p20`, 6 controlli).

- [ ] B4-1 `o_p20_names45` e `o_p20_names90`: i nomi a 45° e a 90° sotto le loro colonne, i lunghi con «…», nessun
  nome sul riquadro; su LVGL niente si ripete a destra del grafico a 90° (controlli 1-2)
- [ ] B4-2 `o_p20_values`: i valori dal basso in alto, sopra la barra bassa, dentro la punta della piena, sotto la
  negativa (controllo 3)
- [ ] B4-3 `o_p20_stacked` e `o_p20_horizontal`: i valori in verticale al centro dei segmenti, il segmento piccolo
  senza valore; l'orizzontale con i testi dritti (controlli 4-5)
- [ ] B4-4 IDE: «Angolo dei nomi» e «Valori in verticale» nella sezione «Testo», grigi in orizzontale, l'angolo grigio
  nell'impilata (controllo 6)
- [ ] B4-5 su un pannello LVGL, la pagina `v_p20` per un minuto: «Sweep» si muove senza scatti, e nei tempi del
  fotogramma `canvas.barre` resta basso (il ridisegno prende solo il rettangolo cambiato)

## Collaudo della fase B3 del grafico a barre — scala comune, asse tondo, griglia

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase B3, ramo `feat/bar-scale-grid` (12-12-2026). Le voci
sono nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Bar chart scale and
grid» (pagina `v_p19`, 7 controlli).

- [ ] B3-1 `o_p19_per_series` e `o_p19_shared`: per serie niente tacche né griglia; comune un asse da −10000 a
  10000 con la linea dello zero (controllo 1)
- [ ] B3-2 `o_p19_exact`: min 0 e max 130 esatti, numeri 0, 50, 100, la cima senza numero (controllo 2)
- [ ] B3-3 `o_p19_lines`, `o_p19_dashed`, `o_p19_dots`, `o_p19_none`: i quattro stili, le linee marcate ogni 2 e
  ogni 5, i colori dei numeri e della griglia, niente linea dello zero (controlli 3-6)
- [ ] B3-4 IDE: «Scala» per serie o comune, «auto» nelle tacche, il blocco «Griglia» grigio con la scala per serie
  (controllo 7)
- [ ] B3-5 i grafici con le tacche di prima (`v_p17`, la CPU di tc620 e plx800): uguali, salvo la linea dell'asse in
  basso, che ora si vede sopra la griglia

## Collaudo della fase B2 del grafico a barre — un testo non si taglia mai

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase B2, ramo `fix/bar-labels` (12-12-2026). Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Bar chart texts» (pagina
`v_p18`, 6 controlli), più `v_p17` e CasaDomotica.

- [ ] B2-1 `o_p18_names`: nomi con «…», «100%» sopra la barra piena, «-5%» sullo zero, il titolo «%» a sinistra dei
  numeri delle tacche (controllo 1)
- [ ] B2-2 `o_p18_font20` e `o_p18_narrow`: il valore dentro la punta col corpo 20, il titolo lungo con «…»;
  «1234.5 W» mai disegnato né accorciato, «12.5 W» sì (controlli 2 e 3)
- [ ] B2-3 `o_p18_horizontal` e `o_p18_legend`: la colonna dei nomi al più il 40 %, le tacche sotto il grafico, la
  legenda con «+3» (controlli 4 e 5)
- [ ] B2-4 IDE: le quattro soglie nel pannello, le caselle accese come il grafico, un grafico nuovo senza `min`/`max`
  (controllo 6)
- [ ] B2-5 `v_p17`: il grafico parte a 48 px (corpo 10) e 56 px (corpo 14), col titolo «%» nella sua fascia
- [ ] B2-6 CasaDomotica, pagina Energy (17 serie, legenda accesa, alta 277 px): la legenda ha 7 righe, 13 nomi e
  «+4», e le barre si alzano. Da guardare se va bene così fino a B5 (la legenda a destra, per colonne)

## Collaudo della fase B1 del grafico a barre — una disposizione per il web e il pannello LVGL

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase B1, ramo `feat/bar-layout` (12-12-2026). Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Bar chart» (pagina `v_p17`,
3 controlli), più i template coi grafici a barre.

- [ ] B1-1 `o_p17_font10` e `o_p17_font14`: stesse posizioni sul web e sul pannello entro 1 px; col corpo 14 le fasce
  crescono, le righe della legenda non si sovrappongono, il titolo «%» sta a metà (controllo 1)
- [ ] B1-2 l'impilato `o_p17_stacked` e l'orizzontale `o_p17_horizontal` come prima (controlli 2 e 3)
- [ ] B1-3 i gemelli `demo-items-web`/`-lvgl` («Grafici e tabelle», `o_bar`) e la CPU di `tc620-sistema` non
  cambiano; la CPU di `plx800-io` (corpo 13,5) nell'IDE scende di 3,5 px ed è uguale al pannello
- [ ] B1-4 CasaDomotica, pagina Energy: il grafico a barre resta com'era se ha il corpo 10 (la copia locale è del
  06-11 e non lo ha; quella vera è sul VPS)

## Collaudo delle fasi T1-T4 del trend (in corso) — la finestra dei valori resta, gli zoom, le unità, i marker, web e pannello LVGL

Piano `docs/plans/2026-12-10-grafici-trend-e-barre.md`, fase T1, ramo `feat/trend-pinned-reading`. Le voci sono nel
[README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Trend» (pagina `v_p15`, 8
controlli). Il web si prova col dito (TC620 o telefono) e col mouse; LVGL su un pannello.

**Collaudo dell'11-12-2026** sulla dev.42: TC620, viewer web col dito, CasaDomotica pagina Energy (i due trend da
24 h). Fermato dopo il test 2 (il maintainer doveva andare). Tre anomalie, corrette nel ramo
`fix/trend-touch-targets` (dev.43): **A1** pulsanti troppo piccoli per il dito, **A2** lo zoom col dito prendeva i
valori appena il dito si spostava di 8 px in verticale, **A3** il tocco sulla linea doveva stare entro 10 px. Si
riprende sulla dev.43 dal test 3 (T1-3), con le voci F-1..F-3 qui sotto.

- [x] T1-1 tocco: la finestra si ferma con la linea piena e resta; scorre coi dati (controllo 1) — confermato dal
  maintainer l'11-12-2026 (TC620, web col dito)
- [x] T1-2 tocco lontano la sposta, tocco sulla linea la chiude (controllo 2) — confermato dal maintainer
  l'11-12-2026, con l'anomalia A3 (il margine di 10 px era stretto per il dito)
- [ ] T1-3 trascinare legge con la linea tratteggiata, al rilascio la finestra resta (controllo 3)
- [ ] T1-4 tenere 0,5 s e trascinare zooma, la finestra fissa resta (controllo 4) — 11-12-2026: lo zoom col dito
  passa, con l'anomalia A2; da confermare che la finestra fissa resti durante lo zoom
- [ ] T1-5 mouse: il clic ferma, il passaggio non la sposta più, il trascinamento zooma (controllo 5)
- [ ] T1-6 la legenda nasconde e mostra senza toccare la finestra (controllo 6)
- [ ] T1-7 lo stesso sul trend piccolo da 1 h (controllo 7)
- [ ] T1-8 vista estesa: il tocco mette i marker M1 e M2, non la finestra dei valori (controllo 8; con T4 i
  cursori A/B non ci sono più)

**Fase T2** (ramo `feat/trend-view-stack`), stesso README, controlli 9-12:

- [ ] T2-1 due zoom e due ↶: il primo zoom, poi la diretta; ↶ e ⟲ spariscono (controllo 9) — 11-12-2026: ↶ torna
  allo zoom prima (confermato dal maintainer), con l'anomalia A1; da vedere il ritorno alla diretta
- [ ] T2-2 trascinare dentro uno zoom sposta il grafico e si ferma all'adesso; Shift+trascina col mouse zooma (controllo 10)
- [ ] T2-3 ◀ ◀, zoom, ⟲: si torna al presente, senza «-Nm» (controllo 11)
- [ ] T2-4 vista estesa: «1h» si aggiorna da solo, ◀ della barra, ⟲ torna a «1h» (controllo 12)
- [ ] T2-5 LVGL: lo spostamento è fluido sul pannello. Durante lo spostamento, nella vista delle misure del viewer, la
  voce `canvas.trend.pan` (sul WP630 e sul TC620)

**Le correzioni del collaudo** (ramo `fix/trend-touch-targets`, dev.43), stesso README, controlli 2, 4 e 13:

- [ ] F-1 (A1) i pulsanti ↶ ⟲ ⬇ CSV ⤢ ◀ ▶ sono quadrati di almeno 28 px, ⤢ è l'ultimo della fila e non copre «⬇ CSV»;
  il campo «Pulsanti (% del lato minore)» li ingrandisce (controllo 13), web e LVGL
- [ ] F-2 (A2) col dito un trascinamento quasi orizzontale fa lo zoom solo nel tempo; oltre un quarto dell'altezza del
  grafico prende anche i valori (controllo 4)
- [ ] F-3 (A3) col dito un tocco a circa 20 px dalla linea chiude la finestra; col mouse a 20 px la sposta (controllo 2)

**Fase T3** (ramo `feat/trend-measures-api`, 12-12-2026), stesso README, controlli 14 e 15:

- [ ] T3-1 la finestra dei valori scrive i decimali e l'unità del tag («Wave: 45.3 %», «Level: 21.40 m»); il trend a
  una traccia `o_p15_trend_one` scrive «21.40 m» in alto a destra; le tacche dell'asse Y restano senza unità
  (controllo 14), web e LVGL. Anche su CasaDomotica, pagina Energy, se i tag dei trend hanno l'unità
- [ ] T3-2 la rotta `/api/history/measures` risponde con le misure di `p15.wave` e `p15.level` (controllo 15), sul
  gateway e sul pannello

**Fase T4** (ramo `feat/trend-markers-web`, 12-12-2026): i marker di misura nella vista estesa del web. Le voci sono
nel [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Charts ▸ Trend markers» (pagina
`v_p16`, 7 controlli). Servono 12 minuti di storico, 32 per T4-5.

- [ ] T4-1 senza marker la riga sotto il grafico dice come metterli; il pulsante ✛ non c'è più (controllo 1)
- [ ] T4-2 due marker a 10 min: linee ambra con «M1»/«M2», intervallo ombreggiato, niente finestra dei valori; la
  tabella dà circa 200 Wh, 5m (50 %) e 2 commutazioni, 1.00 m³ e media 6.0 m³/h (controllo 2)
- [ ] T4-3 il terzo marker resta (massimo 3), il quarto toglie M1; la coppia sono gli ultimi due (controllo 3)
- [ ] T4-4 «da» e «a» cambiano la coppia; le misure vanno sempre dal prima al dopo; lo stesso marker due volte toglie la
  tabella (controllo 4)
- [ ] T4-5 tocco su un marker, «Pulisci marker», traccia nascosta; 30 min danno 600 Wh, 15m (50 %), 6 commutazioni,
  3.00 m³ (controlli 5 e 6)
- [ ] T4-6 IDE: «Marker di misura» → «Marker al massimo» nella sezione Scala; 9 tiene 6 marker (controllo 7, su una
  copia del template)

**Fase T5** (ramo `feat/trend-markers-lvgl`, 13-12-2026, sessione B): i marker di misura a schermo intero sul pannello
LVGL. Le voci sono nel README di `sws-validator`, «Charts ▸ Trend markers», controlli 8-11. Servono 12 minuti di
storico.

- [ ] T5-1 a schermo intero, senza marker: una riga d'aiuto in cima al grafico, grafico alto come prima; un tocco mette
  «M1» e fa comparire la fascia delle misure (controllo 8)
- [ ] T5-2 due marker a 10 min: «da», «a», «M2 → M1 · Δt 10m», «Calcolo le misure…», poi la tabella con gli stessi
  numeri del web (controllo 9)
- [ ] T5-3 «da» e «a» passano al marker dopo; lo stesso marker due volte; tocco su un marker; «Pulisci marker»
  (controllo 10)
- [ ] T5-4 tornando al riquadro i marker spariscono; nel riquadro il tocco ferma la finestra dei valori (controllo 11)
- [ ] T5-5 su un pannello stretto (WP630) la tabella toglie prima «Pendenza», poi i valori ai marker, poi min e max

---

## Collaudo della fase 2c (10-12-2026) — IDE 8460 e un telefono sul runtime locale 7443

Le voci sono quelle del blocco «Il collaudo, cosa guardare (fase 2c)» di `STATUS.md` del 10-12-2026. Il telefono si
prova col validatore: [README di `sws-validator`](../examples/templates/sws-validator/README.md), «Phone ▸ Operator on
a phone». Il collaudo ha trovato sei anomalie, tutte corrette nel ramo prima dello squash (elenco in `STATUS.md`).

- [x] C1 testata in quattro zone, menù senza doppioni, Deploy diviso, menù utente — confermato dal maintainer il 10-12-2026
- [x] C2 barra di stato, spegnimento da Vista e da Preferenze IDE — confermato dal maintainer il 10-12-2026 (la barra
  resta spenta dopo una ricarica; gli avvisi si aprono verso l'alto)
- [x] C3 disposizione «Concentrata» e proprietà sopra il foglio sotto 1280 px — confermato dal maintainer il 10-12-2026,
  dopo la correzione: albero e proprietà si aprono insieme
- [x] C4 Configurazione: due viste, «Salva N», barra verde fino a ✕, tabella dei tag — confermato dal maintainer il
  10-12-2026, con un controllo suo della GUI
- [x] C5 tema chiaro: bordo dei campi `#8592a6` — confermato dal maintainer il 10-12-2026, con un controllo suo della GUI
- [x] C6 segni ISA-18.2 nella campanella e nella fascia — confermato dal maintainer il 10-12-2026, con un controllo suo
  della GUI
- [x] C7 l'operatore sul telefono, punti 1-7 e 9 (Android, WiFi, viewer http://192.168.0.203:7443) — confermato dal
  maintainer il 10-12-2026, dopo le correzioni: «Ruota», il setpoint che si cambia più volte, il tocco (anche tenuto)
  su un comando disegnato che apre il suo foglio
- [ ] C7 punto 8, la connessione persa (runtime fermo 30 s): da provare con la dev
- [ ] C7 punti 10 (utente senza il ruolo) e 11 (pagina per telefono dall'IDE, su una copia): da provare con la dev
- [ ] C8 la pagina iniziale del cloud, a 1280 e 390 px: dopo la dev, sul gateway

## Collaudo della dev.41 (da fare) — demo del PLX800, nuovo progetto con più aziende, pagina adattata

Mergiati in `main` il 09-12-2026 senza il collaudo, per decisione del maintainer: il collaudo si fa sulla dev.41.

- [ ] **Template «PLX800 demo»** (`plx800-io`), dal cloud nell'azienda Pixsys, deploy sul PLX800 col monitor
  1920×1080: 9 pagine alla misura giusta, le cinque finestre di sistema a 1080×810, valori del modulo I/O e delle
  alimentazioni in V, pagina LogicLab con `sysTimer` e `sysHours` che avanzano.
- [ ] **Nuovo progetto con due aziende** (utente `edp@pixsys.net`): senza toccare il selettore «Company», la riga sotto
  nomina la prima azienda e «Create project» crea il progetto (prima: 404 «project not found»).
- [x] **Una pagina si apre adattata**: aprendo una pagina 1920×1080 nell'IDE si vede tutta; lo zoom scelto dopo resta
  fino al cambio di pagina.
  — confermato dal maintainer il 13-12-2026, IDE del cloud, progetto `test` (dev.49, test 17)
- [ ] **Il tag dalla scheda del dispositivo Modbus** (fase 4 dei valori live, ramo `feat/device-tag-properties`): le
  prove 6-9 della sezione «The tag of a row» del README del validatore. In breve: ⚙ su una riga con tag salvato cambia
  decimali e unità, la colonna «Valore» (verde, il tag) cambia subito e la vista Tags vede la stessa modifica; una riga
  nuova con scala 0-27648 → 0-100 mostra l'anteprima in corsivo (`50` con 13824), e al Save il tag nasce `i16`, non
  `f64`; una foglia cambia il membro del tipo; λ su una variabile del dispositivo dà l'avviso, anche nella vista Tags.
  Nel cloud con un pannello collegato (CasaDomotica, tc620-garage): la colonna mostra il tag letto dal pannello.
- [x] **Le azioni dei progetti sulla riga**: rinomina, duplica, archivia, cestino (✕ per un progetto esterno), senza
  «Apri →» e senza «⋯»; un clic sulla riga apre il progetto.
  — confermato dal maintainer il 13-12-2026, IDE del cloud (dev.49, test 17); la «✕» di un progetto esterno non
  provata: nell'elenco non ce n'era uno

Rami ancora da mergiare (09-12-2026), annidati: `feat/template-descriptions-i18n` → `feat/bench-http-probe` →
`feat/bench-ssh-exec`.

- [x] **Template nella lingua dell'IDE**: con l'IDE in inglese, «New project» mostra nome e descrizione dei template in
  inglese («PLX800 demo»); in italiano, in italiano («Demo PLX800»).
  — confermato dal maintainer il 13-12-2026, IDE del cloud: l'inglese da Claude, l'italiano dal maintainer (dev.49,
  test 16). Nella pagina dei progetti il selettore della lingua non c'è: sta solo nel menu utente dentro un progetto.
  Il maintainer, 13-12-2026: il selettore va anche lì; è la correzione 7 del ramo `fix/collaudo-dev49` (STATUS.md)
- [ ] **Sonda HTTP**: i 7 controlli di «Communication ▸ HTTP probe» nel README di `sws-validator` (pagina `v_p12`), sul
  web e sull'LVGL.
- [ ] **Comando SSH**: i 6 controlli di «Communication ▸ SSH command» nel README di `sws-validator` (pagina `v_p13`);
  il 5 su un dispositivo vero, con la password.
- [ ] **Modbus TCP, indirizzo da tag e attesa massima**: i 3 controlli di «Communication ▸ Modbus TCP address from a
  tag and reconnect wait» nel README di `sws-validator`, su una copia del progetto.

## dev.39 — Tiny TY: avvio e setup Pixsys (08-12-2026)

- [x] Riavvio senza toccare: il logo resta fino alle pagine, senza «il pannello si sta riavviando». (08-12-2026, ok)
- [x] Tocco all'accensione, login, attesa di un minuto: SWS **non** parte e non chiude il setup. (08-12-2026, ok)
- [x] Logout, senza toccare: SWS parte entro circa 45 s. (08-12-2026, ok; visto un glitch al passaggio)
- [x] Tocco all'accensione senza login, un tocco ogni 10 s per un minuto: SWS non parte. Poi lascia: parte. (09-12-2026, ok)
- [ ] (dev.40) Logout dal setup, senza toccare: il login resta fermo, poi compaiono le pagine, senza «il pannello si sta riavviando» e senza il login che riappare.

Le sezioni chiuse e le voci superate, non riproducibili o doppie stanno in
[`history/COLLAUDI-chiusi-2026-12.md`](history/COLLAUDI-chiusi-2026-12.md) (02-12-2026), parola per parola e con il motivo.

## Collaudo 2.28.0-dev.37 (da fare) — MQTT con TLS e base nuova

- [ ] Una sorgente MQTT con TLS si collega al broker (con CA, o con l'impronta). Se la usi in Sparkplug B, anche quella.
- [ ] Un pannello arm64 aggiornato alla dev.37 parte (base `2026.12.1`): pagina, script Python e Git rispondono.

## VPS — le porte di Traefik aperte da systemd (08-12-2026)

Piano [indirizzo vero dietro Traefik](archive/2026-10-18-indirizzo-vero-dietro-traefik.md).

- [x] Dopo un riavvio del VPS: `https://sws.soligo.net/health` risponde, e il registro di Traefik mostra indirizzi veri.
  Passa (08-12-2026, Claude): sito di nuovo su in 33 s, kernel 6.12.118, tunnel di tc620-garage riaperto in 29 s.
- [ ] IDE nel cloud, progetto CasaDomotica: «Find runtime» trova `tc620-garage`, e il deploy arriva.
- [ ] Al prossimo rinnovo del certificato (porta 80): nessun errore ACME nel registro di Traefik.

## Anomalie del giro di Claude (08-12-2026, IDE nel cloud, dev.35, progetto `collaudo-claude-1208` dal validatore)

**Riprovate nel cloud sulla dev.36 (08-12-2026, progetto `collaudo-claude-1208b`): A1, A2, A3 e A6 passano.**
- [x] **A1 (la più seria), corretta in locale l'08-12, da riprovare dopo la build**: al Salva l'IDE crea come variabili i totali `energy.*` che il modulo Energia scrive da sé;
  poi il validatore segnala «sta nei nomi `energy.`». Causa: `tag/riconciliaTag.ts` (`pianoCreazione`) non li esclude.
- [x] **A2**: la colonna «Variable (tag ID)» di Modbus taglia i nomi (voce della dev.29, sopra). Corretta e vista
  nell'IDE locale l'08-12; da rivedere nel cloud dopo la build.
- [x] **A3**: un progetto appena creato dal validatore si apriva già «non salvato: Pagine». Corretto nei template: 468
  oggetti in 18 template non avevano i valori che l'editor scrive al caricamento. Visto nell'IDE locale l'08-12, il
  progetto nuovo si apre pulito. Lo tiene `tests/templatesNormalised.test.ts`.
- [ ] **A4**: il Salva crea anche `p10.no_such_tag` e `p10.no_such_tag_2`, che nel validatore devono mancare: la prova
  dei calcolati si perde al primo Salva (è la regola del Salva: va cambiato il validatore).
- [ ] **A5 (testi)**: in interfaccia inglese restano testi italiani (titolo «SORGENTI DATI / PROTOCOLLI», le segnalazioni
  del validatore, «Quadrato» nei formati); un percorso di segnalazione mostra `pages[{{t0002}}]`; nomi automatici in
  italiano (`.disponibile`, tipo `…_identificazione_ingressi_uscite`).
- [x] **A6**: la barra verde «Salvato» resta visibile dopo il cambio di scheda. Corretta (test), da vedere nel cloud.

## Collaudo della prossima dev (da fare, IDE nel cloud e tc620-garage) — impostazioni del progetto, deploy e connessione, navigatore a più righe

Sei piani chiusi e archiviati il 06-12-2026: erano fatti, restava il collaudo. Sono in `main` senza una dev. Quelli già
elencati sotto (tag persistenti, ore in ora del pannello, calcolato con un ingresso inesistente) non si ripetono qui.

- [ ] **La pagina «Project settings»** ([piano](archive/2026-12-04-impostazioni-progetto-preferenze-account.md)): il
  bottone «Impostazioni progetto…» del pannello della pagina apre la scheda e lì si spunta lo schermo intero; un
  progetto nuovo vuoto apre la scheda col riquadro del primo avvio e «Fatto» porta all'editor; `#config/screen` porta
  alla pagina; un utente non Admin vede i campi spenti.
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** **in parte**: il bottone apre la scheda, c'è la casella dello schermo intero, `#config/screen` ci arriva. Restano il progetto vuoto al primo avvio e l'utente non Admin.
- [ ] **Le preferenze dell'IDE nell'account**: tema e disposizione cambiati in un progetto si ritrovano in un altro
  progetto e in un altro browser.
- [ ] **Il pannello nella finestra «Before the deploy»**: il deploy di un progetto con un altro nome verso il pannello
  mostra nome, indirizzo, nome host, versione e progetto attivo.
- [ ] **Deploy, utenti e connessione** ([piano](archive/2026-12-04-deploy-utenti-e-connessione.md)): un deploy con nome
  diverso, utenti e rotazione fa una sola finestra; un deploy che sostituisce gli utenti, con la password del
  «Connetti» che non vale più, non dà il 429 e mostra «riconnettiti»; un pannello abbinato al cloud senza utenti rifiuta
  il codice dalla rete locale; «Più tardi» sul pannello; il menu Device; il pannello di controllo dallo schermo remoto;
  un aggiornamento con la pagina aperta fino alla fine.
- [ ] **Il navigatore su più righe** ([piano](archive/2026-11-24-navigatore-su-piu-righe.md)): `nav_lines` da 1 a 4, sul
  web e su LVGL, anche in verticale (colonne); l'attiva resta dov'è; la sorgente «Livelli». Il campo «Righe» e l'ordine
  sono già nella voce della dev.27 (N3, V1-V4, S1, S2, O1-O3).
- [ ] **Le ore del pannello, la misura sul TC620** ([piano](archive/2026-12-01-datetime-in-ora-locale-nei-widget.md)):
  prima e dopo l'aggiornamento, l'ora di «Data e ora», di un trend e di una tabella contro l'orologio di PixsysOS (la
  misura «il viewer è in UTC?» non si è fatta); un `{value:datetime}` e un `{value:datetime_utc}` sulla stessa pagina.

## Collaudo 2.28.0-dev.31 (da fare, IDE nel cloud e tc620-garage) — l'oggetto «Energia»

La dev.31 (06-12-2026, `5c5212fd`, dal ramo `feat/energy-view`, annidato su `feat/energy-engine`). Dentro c'è anche la
correzione `768cc3e7` (niente contatore proposto fra dispositivi diversi). Immagini amd64 e arm64. **L'oggetto legge
`energy.db` del runtime del pannello: serve tc620-garage aggiornato alla dev.31.**

- [ ] **L'oggetto «Energia» nel viewer web**: testata, tessere, barre per giorno / mese / anno con il periodo prima,
  flusso con la direzione, ripartizione, discesa nell'albero e nei periodi. → `sws-validator`, «Energy ▸ The object
  «Energy»» (v_p11), prove 1-7.
- [ ] **L'oggetto nell'editor**: gli stessi dati del viewer, una sola lettura; la sezione Energia del pannello
  proprietà (nodo di partenza, periodo, tre caselle); niente «L» nella palette. → `sws-validator`, v_p11, prove 8-9.
- [ ] **I gemelli**: la pagina «Energia» di `demo-items-web` (oggetto e tre tessere) e di `demo-items-lvgl` (le tessere
  alle stesse coordinate), su un progetto nuovo da template.
- [ ] **«Usa <contatore>»** nella scheda Energia: compare solo per una potenza di un dispositivo con il contatore dello
  stesso dispositivo (`plug.tv.power` → `plug.tv.energy`), non fra dispositivi diversi.

## Collaudo 2.28.0-dev.30 (da fare, IDE nel cloud e tc620-garage) — chiave IA, catalogo in bozza, tag persistenti, Energia

La dev.30 (05-12-2026, `abbe037e`, dal ramo `feat/energy-engine`, in cima alla catena annidata). Gateway di sws.soligo.net
sulla dev.30; immagini amd64 e arm64. **Tag persistenti ed Energia lavorano nel runtime del pannello: serve tc620-garage
aggiornato alla dev.30.**

- [ ] **Chiave IA rinnovata a chat aperta**: con la chat dell'editor dei simboli aperta, cambiare la chiave OpenAI nel
  progetto; il messaggio successivo usa quella nuova (niente 401 della vecchia).
- [ ] **Catalogo in bozza**: «Dal catalogo» mette il dispositivo nella bozza con la scritta «non ancora salvato»; nessun
  tipo e nessuna variabile nuovi prima del Save; togliere tre righe e un gruppo; al Save il tipo non ha quei membri.
  Togliere il dispositivo prima del Save non lascia niente. → `sws-validator`, «Live values of a Modbus device», prova 5.
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** **in parte**: prima del Save la scheda lo dice e non nascono tipi né variabili; tolte tre righe, il tipo nasce senza quei membri. Restano il gruppo intero e il dispositivo tolto prima del Save.
- [ ] **Tag persistenti**: la casella «Persistente» nei dettagli ⚙; un tag scritto da uno script riparte dal suo valore
  dopo un riavvio del runtime. → `sws-validator`, v_p10 blocco B. Poi, col sì del maintainer, i 4 tag `dryer.*` di
  CasaDomotica.
- [ ] **Energia, fase 1**: Configurazione → Report → Energia; rete, produzione, accumulo, casa, albero degli
  utilizzatori; «Usa <contatore>»; i tag `energy.*` crescono ogni minuto sul pannello. → `sws-validator`, v_p10 blocco C.
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** **in parte**: la pagina Energia mostra rete, produzione, accumulo, casa e albero. Vedi l'anomalia A1. Restano «Usa <contatore>» e i totali sul pannello.

## Collaudo 2.28.0-dev.29 (da fare, IDE nel cloud e tc620-garage) — scheda Git, punti del tubo, valori Modbus dal vivo

La dev.29 (05-12-2026, `f6187226`, dal ramo `feat/device-live-values`, annidato su `feat/header-assistant`) porta anche il
lavoro della dev.28, che non è mai andata sul gateway. Gateway di sws.soligo.net sulla dev.29; immagini amd64 e arm64.

- [x] **Scheda Git, modifiche non committate**: con file cambiati la storia si apre già su «Uncommitted changes», con
  l'albero dei file e il diff del primo file; la riga dice «compared with the last commit» e il numero dei file. Un clic
  su un file di «Record a version» apre il suo diff.
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** passa, in un repository locale appena creato (31 file).
- [x] **«Togli il punto» su estremità e angoli**: sull'estremità di un tubo con più di 2 punti il punto prima diventa
  l'estremità (staccata dalla bocca); l'ultimo angolo di un tubo ortogonale se ne va davvero e il tubo si raccorda. →
  `sws-validator`, v_p2 prove 5, 6, 12, 18.
- [x] **Canc**: su un punto giallo scelto (giallo pieno) lo toglie; su un segmento scelto unisce i suoi due punti a metà
  strada; con un punto o un segmento scelto non cancella l'oggetto. → `sws-validator`, v_p2 prova 19.
  **«Togli il punto» e Canc confermati dal maintainer il 05-12-2026** (dev.29, IDE nel cloud): «mi sembra funzioni bene
  ora la cancellazione di un punto anche col tasto canc».
- [ ] **Colonna «Variable (tag ID)»**: nelle mappature Modbus è larga quanto il nome più lungo; nessun nome tagliato.
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** **NON passa**: col modello MCM280X dal catalogo 40 nomi su 40 sono tagliati (campo di 88 px, finestra di 1422 px). `TabellaRegistriModbus.tsx` dà la larghezza al `th`, e la tabella la stringe.
- [x] **Colonna «Value» dal vivo**: in CasaDomotica, `mcm260x_5ad_1` mostra i valori letti dalla seriale di
  tc620-garage ogni 2 s, anche per righe non ancora salvate; ✕ rosso col motivo dove il modulo risponde con un errore;
  «⏸ Stop reading» ferma le richieste. **Serve tc620-garage aggiornato alla dev.29** (arm64): prima la colonna dice «Not
  read: …» col pannello troppo vecchio. Il bus del pannello continua il suo giro (nessun «porta occupata» nel log). →
  `sws-validator`, sezione «Live values of a Modbus device» (con un simulatore, su una copia).
  **Claude, 08-12-2026 (dev.35, CasaDomotica collegata a tc620-garage, senza salvare):** passa. Valori dal modulo ogni
  2 s circa; riga nuova non salvata col registro 9999: ✕ con «Modbus function 3: Illegal data address»; «Stop reading»
  ferma le richieste (0 in 8 s). Il log del bus del pannello non è stato controllato a fondo.

## Collaudo 2.28.0-dev.27 (da fare, IDE nel cloud e pannello) — l'assistente in testata, il pulsante «Test funzioni», l'innesto che scivola

La dev.27 (05-12-2026, `b52da8c7`, dal ramo `feat/header-assistant`) porta tre commit sopra la dev.26. Gateway di
sws.soligo.net sulla dev.27; immagini amd64 e arm64.

- [ ] **Assistente IA nella testata**: da Admin, il pulsante «Assistente IA» sta nella testata, prima del menu utente, in
  ogni finestra (Configurazione, simboli, tag, editor). Apre la chat in una finestra a parte; con la finestra già aperta
  la porta davanti. Nella barra dell'editor dei sinottici non c'è più. Da Operator non c'è.
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** **in parte**: da Admin è nella testata in editor e Configurazione, non nella barra dell'editor. Restano l'apertura della finestra e l'Operator.
- [ ] **Pulsante 🧪 «Test funzioni» spento di default**: in CasaDomotica (una funzione, `tapparelle_tutte`) il pulsante
  non c'è più, nel viewer e nell'anteprima dell'IDE. Impostazioni progetto › «Schermo e accesso»: la casella lo
  riaccende, e spenta toglie `show_function_tester` dal `project.yaml`. → `sws-validator`, v_p6 blocco G (4 prove).
  **Claude, 08-12-2026 (IDE nel cloud, dev.35):** **in parte**: in un progetto dal validatore la casella è spenta; accesa scrive `show_function_tester: true`, spenta lo toglie. Restano viewer, anteprima e CasaDomotica.
- [ ] **L'innesto di una diramazione scivola lungo il tubo** (`bfab2aba`): trascinando il primo tratto di un ramo,
  l'innesto si sposta sul tubo principale e il tratto va con lui. → `sws-validator`, v_p4.
- [ ] **Da riprovare dalla dev.26**: T2 (il «+» tiene la selezione), T4 (bordo giallo dell'etichetta in mano), N1
  (prima riga in basso, `nav_lines_reversed`); da provare N3 (campo «Righe»), V1-V4, S1, S2, O1-O3 (vedi `STATUS.md`).

## Collaudo 2.28.0-dev.23 (da fare, WP630 o TC620) — le voci che il validatore copre

Dal 04-12-2026 queste voci hanno una pagina nel template `sws-validator` (ramo `feat/validator-dev23`). Il README del
template dà le prove una per una. Le altre voci della dev.23 restano nei piani e in `STATUS.md`: l'eco del tunnel,
deploy/utenti/connessione, CasaDomotica.

- [x] **Raccordo del ramo** (correzione della dev.22): il pezzo d'innesto sta sul ramo, appena fuori dal tubo
  principale, non sul suo asse; web e LVGL. → `sws-validator`, v_p4 (voci 1 e 5) e v_p7 (voce 6)
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud): nell'IDE; web e LVGL sul pannello restano da guardare.
- [x] **Estremità per lato**: «Automatica» su una bocca mette il raccordo dello stile, o una riduzione se tubo e bocca
  non hanno la stessa misura; `start_marker` e `end_marker` diversi; un tee con tre bocche; un capo libero con la
  flangia. → `sws-validator`, v_p7
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud): nell'IDE; web e LVGL sul pannello restano da guardare.
- [x] **Tendina «Estremità e raccordi»**: il disegno di ogni pezzo nella tendina, e del pezzo scelto nel campo. →
  `sws-validator`, v_p7 (voce 9)
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud).
- [ ] **Navigatore per livelli e su più righe**: il piede della cornice (`levels`, 2 righe); 3 righe con la riga vuota;
  `nav_fill` spento e centrato; `all` su 3 righe; verticale su 2 colonne; il campo «Righe» nell'IDE. →
  `sws-validator`, cornice e v_p8
  **04-12-2026 (dev.25, cloud)**: il piede a 2 righe e le cinque forme di v_p8 sono confermati dal maintainer.
  Richiesta: un parametro per l'ordine delle righe dei livelli (il menù principale sotto, il secondo livello sopra).
  Resta da provare il campo «Righe» nell'IDE.
- [ ] **Ore in ora del pannello**: `{value:datetime}` e `_utc`, l'orologio, la colonna «ora» della tabella, l'asse del
  trend; un browser in un altro fuso; l'orologio LVGL prima e dopo l'aggiornamento. → `sws-validator`, v_p9
- [ ] **Calcolato con un ingresso inesistente**: Bad col «?» su web e LVGL; l'avviso del validatore; il ⚠ nella scheda
  Tags; «Rinomina ovunque» su un tag letto con `tags.get`. → `sws-validator`, v_p10

## Collaudo rami B1-C3 (da fare, IDE locale e TC620) — tubi e foglie delle variabili strutturate

Rami annidati, non ancora in `main` (vedi `STATUS.md`). Si provano dall'ultimo, `feat/pipe-branch-faceplate`, che li contiene
tutti. Il template di prova è `demo-items-web` (o `-lvgl`), il tubo `o_pipe` e la diramazione `o_pipe_branch`.
Dal 02-12-2026 tutte le voci, una per una, sono anche nel template `sws-validator`: gruppi «Pipes» e «Tags» (fino al 04-12-2026 «Structured tags»).

- [ ] **B1** — un faceplate `fit` più grande dell'originale: tubi e linee hanno lo spessore scritto, web e LVGL. → `sws-validator`, v_p1
- [x] **B1** — «Spessore px» sta sotto «Stile», accanto al tratteggio, e non più sotto «Colori». → `sws-validator`, v_p1
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud).
- [ ] **B2** — un tubo `orthogonal`: le maniglie stanno sugli angoli visibili; un «+» al centro di un tratto aggiunge
  un punto; un tratto trascinato resta orizzontale o verticale; clic destro su un punto → «Togli il punto». → `sws-validator`, v_p2
  **04-12-2026 (dev.25, cloud): non passa** — dopo il «+» il tubo perde la selezione e va riselezionato («è
  fastidioso»). Corretto sul ramo `feat/project-settings-page`, da riprovare sulla prossima dev.
  Il resto della voce (maniglie sugli angoli, tratto orizzontale o verticale, «Togli il punto») è confermato dal
  maintainer il 04-12-2026.
  **04-12-2026, anomalia nuova**: il primo tratto di una diramazione non si spostava, e il «+» lo tagliava in pezzi
  fermi. Corretto sul ramo `feat/project-settings-page` (l'innesto scivola lungo il tubo), da riprovare sulla dev.27.
- [x] **B2** — un Annulla dopo ognuna delle tre operazioni torna indietro di un passo solo. → `sws-validator`, v_p2
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud).
- [ ] **B3** — `o_pipe` ha due etichette; la maniglia azzurra sposta un'etichetta lungo il tubo; colore e dimensione
  per etichetta; il valore del tag con unità e decimali; uguale su web e LVGL. → `sws-validator`, v_p3
  **04-12-2026 (dev.25, cloud)**: nell'IDE la maniglia, il colore e la dimensione per etichetta funzionano (maintainer).
  Richiesta: il pannello deve dire quale scheda è l'etichetta toccata; fatto sul ramo `feat/project-settings-page`
  (bordo giallo), da riprovare. Web e LVGL sul pannello restano da guardare.
- [x] **B4** — `o_pipe_branch` parte da `o_pipe` e lo segue quando `o_pipe` si sposta; il pezzo di innesto è quello
  dello stile; il magnete aggancia un capo trascinato su un altro tubo; due tubi che si agganciano in cerchio danno
  l'errore `tubo_in_ciclo`. → `sws-validator`, v_p4
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud).
- [x] **B4 punto 4** — pagina «Allarmi e composizione» dei `demo-items`: `o_fp_ramo` parte dal tubo dentro
  `o_fp_linea` (`fit` a 0,75), su web e LVGL. Spostato o ridimensionato `o_fp_linea`, il ramo resta attaccato. La
  calamita aggancia un capo al tubo del faceplate; il pannello proprietà mostra `o_fp_linea/tubo` e «lungo il tubo». → `sws-validator`, v_p4
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud).
- [x] **C1** — Variabili: l'interruttore nell'intestazione di «Valore live» passa da grezzo a formattato, anche per
  le foglie, e dopo un ricaricamento della pagina resta come era. → `sws-validator`, v_p5
  **Confermato dal maintainer il 04-12-2026** (dev.25, IDE nel cloud): «la vista raw/formatted nell'elenco tag è
  corretta».
- [ ] **C2** — `Slider_WP630` (copia): storico solo su `mcm280x_1.ingressi.ai1`, non su `mcm280x_1_2`; il trend la
  mostra. Una casella rimessa al valore del tipo perde il bordo blu. Il CSV esporta e reimporta la colonna. → `sws-validator`, v_p5
- [ ] **C3** — `pompa1.comando` aperto a Viewer, `pompa2.comando` no: lucchetto giusto su web e LVGL, e il server
  rifiuta la scrittura anonima di `pompa2.comando`. → `sws-validator`, v_p5
- [ ] **Compatibilità** — CasaDomotica nel cloud: il validatore non dà errori nuovi; i faceplate scalati («Energy»)
  e i tubi con `pipe_label` (se ce ne sono) — elenco in `STATUS.md`.

## Collaudo 2.28.0-dev.21 (da fare, IDE nel cloud) — l'assistente dei simboli: chiusura, «Prova», stati, ingressi delle parti

Fasi A2, A3 e A2b del piano `docs/archive/2026-12-01-assistente-pipe-e-foglie.md`: `75efbaac` e `4f25f058`, versione
`d49b39b8`. Gateway del cloud sulla dev.21. Si prova su una **copia** della «Televisore» o su un template, mai in
CasaDomotica.

- [ ] Nella scheda «Prova» della «Televisore», con la foto «acceso» scelta su `accesa`, il valore `potenza` si vede. → `sws-validator`, v_p6
- [ ] Dopo un disegno l'assistente chiude con una domanda e i suoi pulsanti, non con «Done: your turn.».
- [ ] La scheda della proposta mostra il simbolo spento e acceso (e a metà con una lancetta) prima di «Applica».
- [ ] Il manuale, capitolo 05, «Assistente IA» dell'editor dei simboli: corrisponde a quello che si vede.
- [ ] Editor dei simboli, un pezzo «spia»: «Segue l'ingresso» → `accesa`. Nella scheda «Prova» la spia si accende con
      la foto «acceso»; in pagina «Collegamenti ▸ Parti» non ha riga, e la riga di `accesa` dice «Muove anche: …». → `sws-validator`, v_p6
- [ ] La «Televisore» rifatta con l'assistente su una copia: le due spie seguono `accesa`, senza ingressi propri.
- [ ] Template `demo-items-web`, pagina «Base e comandi»: la spia verde del «Display del valore» si accende con la
      simulazione (`demo.sim.running`). → `sws-validator`, v_p6

## Collaudo 2.28.0-dev.20 (da fare, IDE nel cloud) — la chat in JSON e «chi risponde»

Fase A1 del piano `docs/archive/2026-12-01-assistente-pipe-e-foglie.md`. Non serve un pannello: basta l'IDE del cloud.

1. [ ] Apri la chat dell'assistente in un progetto. In testata, accanto al modello, c'è chi lo ha scelto (per
   CasaDomotica: «· dal progetto»). Il suggerimento al passaggio del mouse dice fornitore, chi sceglie e di chi è la
   chiave.
2. [ ] Fai una domanda che usa uno strumento (per esempio «quanti tag ha il progetto?»). Premi ⤓ «Esporta la chat
   (JSON)»: il browser scarica `sws-chat-project-<data>-<ora>.json` e compare la barra verde.
3. [ ] Apri il file: ci sono la versione 2.28.0-dev.20, il modello, i token, il prompt di sistema, la tua domanda, la
   chiamata allo strumento con argomenti e risultato. Non ci sono immagini in base64 e non ci sono chiavi.
4. [ ] Nell'editor dei simboli: la chat del simbolo ha lo stesso pulsante, e il file si chiama `sws-chat-symbol-…`.
5. [ ] Durante un turno (il modello sta rispondendo) il pulsante è spento.

## Collaudo 2.28.0-dev.17 (TC620 di casa, 30-11-2026) — gli allarmi in corso dopo il riavvio

Gateway di sws.soligo.net sulla dev.17 (`4dc7e2c8`). Sul TC620: «Fix a version…» → 2.28.0-dev.17 dall'IDE del cloud
(la sessione, con Chrome, il 30-11 alle 20:14 UTC; il maintainer ha fatto «Connect»). Piano:
`docs/archive/2026-11-30-allarmi-che-sopravvivono-al-riavvio.md`.

1. [x] L'aggiornamento stesso è il riavvio della prova: il runtime dev.17 è partito alle 20:15:17 UTC, il registro dice
   «alarm history: open rows resumed from the previous run» (3 righe), nessuna riga chiusa come interrotta, **nessun
   Telegram** dopo l'avvio. La riga di `sandokan_power_on` è ancora quella delle 04:36:24, aperta. — verificato dalla
   sessione sul registro e sullo storico del pannello; confermato dal maintainer il 30-11-2026: «0 messaggi».
2. [x] Un deploy di CasaDomotica dal cloud: nessun Critical del Sandokan (la memoria degli allarmi segue anche una
   rinomina della cartella). — deploy della sessione alle 20:25 UTC, su richiesta del maintainer («Prosegui col
   deploy»): la riga del Sandokan resta quella delle 04:36:24, aperta; nessun Telegram dopo il deploy. Le due righe
   Warning (piastra, tapparella SX) si sono chiuse come interrotte: la loro definizione cambiava (attesa 600 s), ed è
   il comportamento voluto. La rinomina non c'era (la cartella si chiamava già `CasaDomotica`): resta coperta dal test
   `the_state_follows_a_renamed_folder`.
3. [x] Un allarme che rientra dopo un riavvio: il rientro arriva su Telegram come prima. — non provabile sul TC620:
   CasaDomotica non notifica i rientri (tabella eventi di base, `rientro: niente`). Coperto dal test
   `the_return_of_a_resumed_alarm_is_notified` (`58e34620`), che fallisce senza la correzione; scelta del maintainer
   del 30-11-2026: «Un test, poi archivio».
4. [ ] Il deploy porta anche le modifiche di CasaDomotica del 30-11: la TV in sola lettura, lo script `zigbee_plugs`
   (potenza effettiva, accesa, kWh di oggi, reporting perso) e i 10 minuti di attesa sugli allarmi di disponibilità
   Zigbee. — deploy fatto, 207 tag e 13 allarmi, `zigbee_plugs` gira senza errori; da guardare dal maintainer: la
   pagina Energy (gauge della TV su `tv.effective_power`, simbolo acceso con `tv.on`) e domani i kWh di oggi.

## Al prossimo pannello nuovo o sul WP630 — i residui della rc.30 non provabili sul TC620 (dal 29-11-2026)

Piano archiviato [`2026-11-24-residui-rc30-e-bad-di-default.md`](archive/2026-11-24-residui-rc30-e-bad-di-default.md)
(codice in `main` dalla 2.27.0-dev.3). Il 29-11 sul TC620 e nel cloud sono passate o coperte dai test A3, A4, A5-A7,
A9, A10, A11 (riga dell'archivio). Restano queste, ognuna con la situazione che serve:

1. [x] **A1 — la rotazione in attesa**: un progetto con l'orientamento diverso da quello del pannello, deploy con «No»
       alla rotazione, poi un secondo deploy entro 10 minuti: non deve chiedere di nuovo la rotazione. Serve un pannello
       che si può riempire con un progetto di prova (WP630), non il TC620 di CasaDomotica. — confermato dal maintainer il
       30-11-2026 sul WP630 (`Slider_WP630`): il secondo deploy non chiede. Il pannello però non si è riavviato: anomalia 2
       della sezione dev.13 (dal 02-12-2026 in `docs/history/COLLAUDI-chiusi-2026-12.md`; la riprova è la voce 4 della dev.16).
2. [ ] **A2 — la pagina Utenti** (dal maintainer: serve una password): in un progetto di prova del cloud
       (`collaudo-2911-opcua3`), un utente nuovo, la Zone scritta un carattere alla volta con la virgola, e il Tab dopo
       il nome: la tabella non si spegne e il fuoco va al campo dopo.
3. [x] **A8 — la qualità viva nel trend**: un trend con un tag Bad, spostato indietro (◀) o in una finestra storica:
       la traccia resta segnata Bad; i cursori di misura saltano i campioni Bad. Serve un tag Bad in un trend, su un
       progetto di prova (non CasaDomotica).
4. [ ] **B1 (con A12) — l'Admin del dispositivo all'abbinamento dal cloud**: un pannello nuovo, abbinato dal cloud
       con utente e password scelti in «Abbina un pannello»: poi il deploy dalla rete locale con quell'Admin funziona.
5. [x] **B2 — il 428 durante un deploy partito da un salvataggio**: con «deploy al salvataggio» acceso, un salvataggio
       che porta un deploy da confermare (rotazione o utenti): l'IDE fa la stessa domanda del deploy a mano; «sì» lo
       rimanda con la conferma, «no» lo ferma e lo dice.
6. [ ] (facoltativa) **A5-A7 e A11 nell'interfaccia dell'editor dei simboli**: «Togli ritaglio» ridà colore,
       materiale e gruppo; un ritaglio di una forma con un effetto toglie l'effetto rimasto senza forme; Ruota e
       Specchia girano la foto con le forme; ciò che si crea non resta «nuovo» dopo un salvataggio. I test del modello
       sono verdi; il 29-11 la sessione non è riuscita a disegnare nell'editor dal browser. → `sws-validator`, v_p6
7. [x] **Il ricollaudo della rc.30, parte WP630** (B, C, D ed E confermate dal maintainer sul WP630 il 30-11-2026; nella E i pulsanti di rotazione restano spenti su una foto sola, con il testo d'aiuto, come voluto) (piano archiviato
       [`2026-11-23-correzioni-collaudo-rc30.md`](archive/2026-11-23-correzioni-collaudo-rc30.md)): B (un trend con un
       tag Bad: «Dato non valido» e linea interrotta, web e LVGL), C (niente barra «progetto cambiato» salvando dalla
       finestra dei simboli), D (un ingresso nuovo chiede il nome, gli effetti non si scambiano gli ingressi), E («Togli
       ritaglio» e poi selezionare la forma). La A (un calcolato da un ingresso Bad è Bad) è coperta da 12 test; il 29-11
       sul TC620 nessun calcolato leggeva un ingresso Bad.
8. [ ] **I test 7-12 del collaudo della rc.29 sul WP630**: deploy con un simbolo aggiornato senza ricaricare, benvenuto
       `{{user.name}}`, PIN e cambio password, ruolo minimo di una funzione, LDAP, libreria aziendale.

## Collaudo 2.28.0-dev.16 (da fare, WP630 e IDE nel cloud) — le correzioni del 30-11-2026

Dalla `2.28.0-dev.16` (`20adb5f9`, arm64 e amd64; gateway sulla dev.16). Sul WP630 con «Aggiorna ora», canale Sviluppo.

1. [x] **La scheda Git come un browser di file**: albero con la lettera a sinistra, differenze a destra (confermato dal
   maintainer nell'IDE 8460 il 30-11-2026, prima della dev).
2. [x] **Il filtro dei tag sulle foglie** (`mcm280x_1.ingressi.ai1`): confermato dal maintainer nell'IDE 8460 il
   30-11-2026.
3. [ ] **Le Novità prima di aggiornare**: il numero delle voci accanto alla versione; la sfumatura con «altre novità
   sotto» finché la fine non si vede. Dal WP630 (ha la dev.13: la dev.16 porta le voci di 3 versioni).
4. [ ] **Il riavvio dopo la rotazione** (PixsysOS 2.2.0): un deploy di un progetto con l'altro orientamento, «Conferma»;
   il pannello si riavvia da solo entro pochi secondi e lo schermo esce girato.
5. [ ] **La regola dei nomi nei simboli**: sotto il nome di un ingresso e di una bocca, e nella domanda «Nome del nuovo
   ingresso», la frase «Solo lettere minuscole, cifre e «-»». → `sws-validator`, v_p6

## Collaudo 2.28.0-dev.15 (da fare, IDE nel cloud) — la scheda Git per flusso di lavoro

Gateway di sws.soligo.net sulla dev.15 (`545ee85e`) dal 30-11-2026. Piano:
[la scheda Git per flusso](archive/2026-11-30-scheda-git-per-flusso.md). Le voci 1–5 su un progetto di prova con un
repository (anche senza remoto); la voce 6 su CasaDomotica.

1. [ ] La scheda in ordine: lo stato in una riga, «Registra una versione», «L'ultimo commit», Pubblica e Scarica,
       Storia, Tag; impostazioni del repository e zona di pericolo chiuse in fondo.
2. [ ] Nel messaggio Invio va a capo e non registra; Ctrl+Invio registra. Dopo il commit c'è una riga di riassunto
       («Commit … : N file nuovi, N cambiati, N tolti»), con i file in «I file del commit».
3. [ ] «Correggi il messaggio» apre il campo col messaggio di adesso; «Salva il messaggio» cambia solo il messaggio
       (stessi file nella Storia).
4. [ ] «Annulla il commit, tieni le modifiche»: il commit sparisce dalla Storia, i file restano fra quelli cambiati.
5. [ ] Dopo «Pubblica» la sezione «L'ultimo commit» non c'è più.
6. [ ] CasaDomotica, `389f49a` non pubblicato con 9 copie `.prima-*`: «Annulla il commit, tieni le modifiche», poi un
       commit nuovo. Il commit nuovo non contiene le copie, e le copie restano sul disco.

## Collaudo 2.28.0-dev.14 (da fare, IDE nel cloud) — l'assistente dei simboli che disegna

Gateway di sws.soligo.net sulla dev.14 (`d400a1d5`) dal 30-11-2026. Piano:
[le correzioni del collaudo della dev.13](archive/2026-11-30-correzioni-collaudo-dev13.md). Si prova rifacendo la
«Televisore» di CasaDomotica col prompt della TV, e con le voci della dev.13 qui sotto.

**30-11-2026, prima prova** (CasaDomotica, modello `kimi-k2.7-code`, prompt della TV nuovo): «il risultato è buono».
La chat è nelle schermate del maintainer; il simbolo è `prj:televisore` nel progetto. Visto:
- la bozza passa da `disegna_simbolo`; la prima volta non compila («il gruppo "spia" ha una fiamma o un bagliore ma sta
  nella parte "accesa"»), e l'assistente toglie il bagliore dalla scheda;
- alla fine la chat chiude ancora con **«Done: your turn.»**, senza domanda né pulsanti (voce 3: non passa);
- **il valore della potenza non si vede** quando si anima il simbolo nell'editor (non ancora provato sul pannello). Nel
  simbolo salvato la parte `potenza` (`value`, 7 segmenti rossi, `show_when: accesa eq 1`) c'è; le due lampade sono
  `lamp-schermo` e `lamp-spia`, cioè ingressi propri e non `accesa` come diceva la scheda. Da capire alla prossima
  sessione: anteprima, ingressi, ordine degli strati.

1. [ ] Con **un modello solo** per la chat e i simboli, l'editor dei simboli disegna la bozza con `disegna_simbolo`
       (la riga dello strumento lo dice), senza errori «operazione che questa versione non conosce».
2. [ ] Stile misto: lo schermo e la spia della bozza cadono sopra lo schermo e la spia della foto base.
4. [ ] Con due modelli diversi (la configurazione di CasaDomotica del 30-11) tutto come prima.

## Collaudo 2.28.0-dev.13 (in corso, IDE nel cloud) — il valore nei simboli e le anomalie della dev.12

Lavoro del 29-11-2026 notte, nella dev.13 (`7cdf2e5a`). Piano:
[il valore nei simboli](archive/2026-11-29-valore-nei-simboli.md).

Esito parziale del 30-11-2026, su CasaDomotica, simbolo nuovo «Televisore» in stile misto, modello
`claude-opus-5-5` per la chat e per i simboli: la scheda, le due foto base e la variante «accesa» sono arrivate.
- **Anomalia A**: dopo la variante la chat si ferma con «Done: your turn.»; non si capisce che aspetta una risposta.
- **Anomalia B**: la bozza rifiutata due volte («operazione 2: an operation this version of SWS doesn't know», «manca
  lo strato body»). Senza un modello dei simboli separato la chat aveva `bozza_simbolo` ma non `schema_simbolo`.
- Tutte e due corrette nella dev.14 (sezione qui sopra). Il maintainer ha poi messo Kimi per la chat e Opus per i
  simboli in CasaDomotica. Le voci 1–6 restano da provare sulla dev.14.

1. [ ] Anomalia A della dev.12: in una chat dei simboli lunga la scheda resta intera e «Conferma» si vede.
2. [ ] Anomalia B della dev.12: una richiesta rotta del modello non chiude il turno; la chat dice «argomenti
       illeggibili: il modello riprova» e il modello riprova.
3. [ ] Editor dei simboli: «Struttura ▸ Ingressi ▸ Aggiungi ▸ Valore» chiede il nome; nel riquadro si legge «--»;
       font, colore, allineamento, decimali, unità e «Visibile solo quando…» cambiano quello che si vede; nella scheda
       «Prova» il numero scritto compare. → `sws-validator`, v_p6
4. [ ] Template `demo-items-web` e `demo-items-lvgl`, pagina «Base e comandi»: il display scrive la pressione in rosso
       a sette segmenti, con un decimale, solo mentre `demo.sim.running` è vero; uguale sul web e su LVGL. → `sws-validator`, v_p6
5. [ ] Assistente dei simboli, col prompt della TV e la riga dei W: la scheda ha un valore sull'ingresso del consumo
       (con `show_when` sull'acceso), l'assistente non disegna cifre, e dopo «Applica» il valore sta sopra le foto.
6. [ ] CasaDomotica, solo col sì del maintainer e con la copia: la parte `value` nel simbolo «Televisione», legata a
       `plug.tv.power`, visibile con la TV accesa (pannello web e LVGL).

30-11-2026 sera, a casa: in CasaDomotica il simbolo «Televisore» ha tutte le parti collegate (`potenza` →
`tv.effective_power`, le lampade su `tv.on` e `tv.relay_on`) e sul pannello il consumo si vede (189 W). Il valore che
non si vede nell'anteprima dell'editor resta: punto 2 del residuo del
[piano dell'assistente dei simboli](archive/2026-11-23-assistente-dei-simboli.md).

## Collaudo 2.28.0-dev.12 (da fare, IDE nel cloud) — le foto del simbolo nella chat dell'assistente

Gateway di sws.soligo.net sulla dev.12 (`0fc748cc`). Si prova nell'editor dei simboli dell'IDE nel cloud, su un
progetto di prova (per esempio `collaudo-2911-demo2`), **non** su CasaDomotica. Serve il modello «Sfondi» nelle chiavi
IA. Piano: `docs/archive/2026-11-23-assistente-dei-simboli.md`, sessione 3.

1. [ ] L'editor dei simboli non ha più la sezione «Genera foto»; il pulsante dell'assistente apre la chat.
2. [ ] Chiedi un simbolo fotografico con un ingresso sì/no (per esempio una lampada): dopo la scheda, in chat arrivano
       **due** foto candidate con «Usa come base». Nessuna barra «il progetto è cambiato», anche con l'editor dei
       simboli in una finestra sua.
3. [ ] Prima di «Usa come base» l'assistente non fa varianti. Dopo, fa la variante «acceso»: stesso oggetto,
       inquadratura e misura della base.
4. [ ] «Applica»: il simbolo ha una parte segnale con l'id dell'ingresso; in anteprima l'ingresso a 0 mostra la foto
       spenta, a 1 quella accesa.
5. [ ] Un simbolo senza ingresso che cambia: la foto base è uno strato fisso, e non c'è parte segnale.
6. [ ] La candidata non scelta sta nella libreria delle immagini, fra quelle «non usate».

Esito parziale del 29-11-2026 sera, su CasaDomotica (TC620_Verticale), simbolo «Televisione», modello
`kimi-k2.7-code`. Il maintainer ha fatto il simbolo; gli esiti delle voci 2–6 non sono ancora stati detti.
- Voce 1: l'assistente si apre nell'editor dei simboli (visto nelle schermate).
- **Anomalia A**: la scheda del simbolo schiacciata a una riga nella chat lunga, «Conferma» invisibile. Corretta nel
  ramo `fix/collaudo-dev12` (`flexShrink: 0`).
- **Anomalia B**: alla domanda «plug.tv.power … vedo i dati a 0», il modello ha mandato a `valida` 84 KB col suo
  ragionamento dentro; JSON rotto alla colonna 68025, tutto il testo in rosso e turno chiuso. Corretta nello stesso
  ramo: l'errore torna al modello, che riprova. Il dato a 0 era vero: la TV era spenta (Home Assistant diceva 0 W).
- La richiesta che ne è nata: il valore di un tag scritto dentro il simbolo →
  [il piano del valore nei simboli](archive/2026-11-29-valore-nei-simboli.md).

## Collaudo del 29-11-2026 (TC620 di casa e cloud, `/chiudi-plan-aperti`) — i piani del 24-25-11 e le anomalie nuove

Il PLX800 non è raggiungibile: il maintainer, «puoi usare questo tc620», poi «sul tc620 possiamo fare prove […] con
qualche attenzione». Prima delle prove, copie complete di CasaDomotica (TC620_Verticale) del cloud e del pannello, anche
in `tmp/test-changes/2026-11-29/` su `ufficio`. Il progetto **non** ha git (lo ha l'originale `CasaDomotica`).

Gli esiti stanno nelle loro sezioni: cambio di canale voce 6 (sezione 2.27.0), correzioni della dev.3 voci 14-16
(sezione 2.27.0-dev.3), led e tabella col Bad (sezione dev.7, voce 2).

Le anomalie nuove:

1. [ ] **Il trend inventa una rampa da 0** quando lo storico comincia a metà della finestra: sul TC620, dopo il reset
       delle 08:52, «Potenze, ultime 24 ore» e «Batteria e inverter» della pagina Energy (e le mini tendenze delle KPI)
       partono da 0 al bordo sinistro (09:20 del giorno prima) e salgono dritte fino al primo campione vero. L'API
       `/api/history/<tag>?bucket_ms=600000&ancora=true` risponde bene (4 secchi, dalle 08:50): il punto a 0 lo mette il
       trend del web. Parente di A9 dei residui rc.30 («tag mai ricevuto: niente linea a 0»). **Causa e correzione** (ramo
       `fix/collaudo-2911`): nello storico c'era un campione con timestamp 0 («mai ricevuto»), e l'àncora lo ripeteva al
       bordo della finestra. Ora non si scrive e non si ripete. Da provare sulla dev.10. → `sws-validator`, v_p6
4. [ ] (nit) **In edit la tabella mostra il «?» del Bad anche senza «Anteprima effetti»**; il led lo mostra solo con
       l'anteprima (regola UI 1). Corretto nel ramo `fix/collaudo-2911`. → `sws-validator`, v_p6

## Collaudo 2.28.0-dev.9 (TC620 di casa, 28-11-2026) — lo spegnimento entro 8 s e lo storico su cambio

Piano [`2026-11-28-sigkill-allo-stop.md`](archive/2026-11-28-sigkill-allo-stop.md). Fatto **in autonomia dalla
sessione**, su richiesta del maintainer («riesci a fare tutto il test in autonomia?»): build, gateway, «Update now» e
«Fix a version…» dall'IDE del cloud con Chrome, letture sul pannello via ssh. Gateway sulla dev.9 (`f7580543`).

1. [x] L'aggiornamento dalla dev.8 alla dev.9 dall'IDE: esito «riuscito» alle 23:04:12; lo stop della dev.8, col
       database nuovo, uscito in 40 ms senza SIGKILL. — confermato il 28-11-2026.
2. [x] Lo stop del processo della dev.9 («Fix a version…» sulla dev.9): annuncio 3 ms, sorgenti 15 ms, coda dello
       storico 25 ms (46 campioni), «sorgenti chiuse, esco» 26 ms; nessun SIGKILL; fermo completo 33 s. Nessun falso
       esito; quadlet sull'immagine fissata senza `AutoUpdate`. — confermato il 28-11-2026.
3. [x] `/api/system` 0,13-0,16 s (prima circa 1 s). — confermato il 28-11-2026.
4. [x] Lo storico su cambio: in 14,5 minuti `host.serial_number` 3 righe, `host.swap` 51, `temperature.kitchen` 3; CPU,
       RAM, rete e temperature ancora ogni 2 s, finché il deploy non porta l'intervallo di 60 s. — confermato il
       28-11-2026.
5. [x] I dettagli della dev.8: «1 version.», «one or two minutes», la conferma del canale Sviluppo non rossa quando non
       installa niente; il ritorno a Sviluppo in attesa (`update_channel.json`). — confermato il 28-11-2026.
6. [ ] Le medie pesate sul tempo in un report e in un trend col valore fermo: da guardare nell'IDE alla prima occasione
       (i test automatici le coprono). → `sws-validator`, v_p6 (in parte)

Residui piccoli nel seme
[`2026-11-28-residui-dello-spegnimento-e-dello-storico.md`](archive/2026-11-28-residui-dello-spegnimento-e-dello-storico.md):
l'IDE che resta su «Update to ? started» a fine aggiornamento, «1 old images», il timestamp vicino al 1970
dell'inverter.

## Collaudo 2.28.0-dev.8 (TC620 di casa, 28-11-2026) — le correzioni del collaudo della dev.7

Piano [`2026-11-28-correzioni-collaudo-dev7.md`](archive/2026-11-28-correzioni-collaudo-dev7.md). Il TC620 è sulla
`2.28.0-dev.7-arm64` fissata, con il canale Sviluppo scelto e in attesa: la dev.8 è più alta, quindi «Update now» lo
riporta sul canale `dev-arm64`.

0. [x] L'aggiornamento dalla dev.7 alla dev.8: il pull scarica solo gli strati di SWS, non la base (voce 1 della
       dev.6 dal lato che conta: dalla 2.27.0 la base si scaricava comunque). — confermato dal maintainer il 28-11-2026: pull di 28 s (79 s dalla
       2.27.0), i primi due strati in comune con la dev.7, esito «riuscito». Il journal scrive «Copying blob» anche per
       i due della base, senza «skipped»: il tempo e gli strati dicono che non sono stati riscaricati.
1. [x] Luci: Mansarda e la lampada della stampante 3D (Bad) grigie con il «?»; la lampada del cancelletto (Uncertain)
       col pallino giallo. Clima: il termostato Studio grigio con il «?». — confermato dal maintainer il 28-11-2026 (viewer web, controllato col
       browser). Il pallino giallo non provabile: il cancelletto era tornato Good, e nessun tag Uncertain ricevuto.
2. [x] Clima: il «?» di Lavanderia ed Esterno nord vicino alle lettere del valore, non a metà riga. — confermato dal maintainer il 28-11-2026.
3. [ ] Il cambio di canale: la conferma comincia con «Il canale … ha la …: il pannello la installa adesso», oppure dice
       che non installa niente. — confermato dal maintainer il 28-11-2026 (Stabile e Sviluppo, «installs nothing now»; «installa adesso» non
       provabile dal TC620: la dev.8 è la più alta di tutti i canali, lo copre `updateChannel.test.tsx`).
4. [x] «Fix a version…» sulla versione che gira: nessun avviso «Aggiornamento non riuscito» sullo schermo. —
       confermato dal maintainer il 28-11-2026: `in_corso` chiuso senza evento nuovo, fermo di 53 s; poi il ritorno a Sviluppo in attesa, senza
       riavvio.
5. [x] Nell'IDE, la sezione «Quality indicator» c'è anche su un faceplate, con la casella del Bad. — confermato dal maintainer il 28-11-2026, con
       «Anteprima effetti» il faceplate grigio col «?».
6. [x] Poi le voci 2-4 della dev.7 qui sotto (led e tabella, la casella nell'IDE, dove mettere `none` in CasaDomotica).
       — 28-11-2026: voci 3 e 4 confermate; la voce 2 resta aperta qui sotto.

Emersi in questo collaudo (piano [`2026-11-28-sigkill-allo-stop.md`](archive/2026-11-28-sigkill-allo-stop.md)):
- [x] **il runtime non si ferma col SIGTERM**: corretto nella dev.9 (uscita in 26 ms, sezione qui sopra). «StopSignal SIGTERM failed to stop container sws-runtime in 10 seconds,
      resorting to SIGKILL», 3 volte su 3 il 28-11 (08:47, 18:45, 19:31). Il 28-07 lo stop durava 1,3 s;
- [x] (corretti nella dev.9) dettagli: «1 versions» e «1 images removed» al plurale; la conferma di «Fix a version» dice «about one minute»
      (misurati 53 s con l'immagine già presente, circa 2 min con un aggiornamento); la conferma del canale Sviluppo è
      rossa anche quando non installa niente.

## Collaudo 2.28.0-dev.7 (TC620 di casa e IDE del cloud) — il Bad visibile di default

Piano [`2026-11-24-residui-rc30-e-bad-di-default.md`](archive/2026-11-24-residui-rc30-e-bad-di-default.md), parte C.
Gateway sulla dev.7 (`325860b5`). Da un pannello sulla dev.6 l'arm64 scarica 38,8 MB. Si può fare insieme alla
dev.6: il TC620 passa direttamente alla dev.7.

1. [ ] Sul pannello (LVGL) e nel viewer web, un oggetto con un tag Bad: grigio, «?» nell'angolo in alto a sinistra,
       pallino rosso. Un tag Uncertain: solo il pallino giallo. **28-11-2026: non passa** sul TC620 (viewer web) — il «?»
       c'è solo sulle due scritte di Clima, lontano dalle lettere; i faceplate (Luci, termostato Studio) non mostrano
       niente e un valore Bad sembra buono. Corretto nella **2.28.0-dev.8** (voci 1-2 del collaudo dev.8 qui sopra). → `sws-validator`, v_p6
2. [x] Un led e una tabella con un tag Bad: niente rosso, il valore grigio e il «?». — 28-11-2026: non provabile su
       CasaDomotica (nessun led o tabella legge un tag Bad); da provare su una copia di `demo-items-web`. — **29-11-2026: passa** sul viewer web del TC620, con un led e una riga di tabella provvisori su `printer_lamp.state` (Bad) nella pagina «Energy dati»: led grigio col «?», riga col «?», niente rosso; poi tolti e la pagina rimessa dalla copia. LVGL non provato (il TC620 usa il motore web).
3. [x] Nell'IDE, la casella «Valore Bad: grigio e «?»» accesa di default; spenta scrive `bad_value_style: none` e il
       segno sparisce. In edit il segno si vede solo con «Anteprima effetti». — confermato dal maintainer il 28-11-2026 sulla dev.8.
4. [x] CasaDomotica (TC620_Verticale): dove compare il «?» davvero (per esempio Energy di sera, `host-info`). Il
       maintainer sceglie dove mettere `none`; si applica solo nel progetto sul cloud, con la copia di sicurezza. —
       28-11-2026: 5 oggetti col «?» (Clima: Lavanderia, Esterno nord, termostato Studio; Luci: Mansarda, stampante 3D).
       Il maintainer: «nessuno, lascia CasaDomotica com'è».

## Collaudo del ramo `feat/plant-id-e-rinomina-tag` sul PLX800 (27-11-2026) — il cambio di nome del progetto

PLX800 `user@plx800-a-p3-l2-a2-0891bc.local` reinstallato da un archivio costruito dal ramo (commit `c0f8633f`; il
pannello dice `2.28.0-dev.3`). IDE locale `start_editor_develop.sh` dallo stesso commit. Progetti di prova
`Prova_Impianto` e copie, mai CasaDomotica. Piano
[`2026-11-27-cambio-di-nome-del-progetto.md`](archive/2026-11-27-cambio-di-nome-del-progetto.md), sezione «Verifica».

Il pannello, abbinato al cloud dalla dev.0, non aveva un Admin del dispositivo: con un utente del progetto il deploy
dalla LAN si ferma (regola della 2.27). Per la prova è stato creato a mano `config/utenti_dispositivo.yaml` con
`admin-dispositivo`.

1. [x] Il primo deploy su un progetto senza identità (`PLX800_Verticale`): la domanda con 3 scelte, «Tieni gli utenti
       del pannello» → `users.yaml` identico a prima, storico e backup cancellati, registro corretto, la rotazione
       chiesta e fatta — confermato dal maintainer il 27-11-2026.
2. [x] «Salva come» → «Copia dello stesso impianto» → deploy: nessuna domanda sul nome, rinomina sul pannello, storico
       (dalle 11:32) e utenti conservati — confermato dal maintainer il 27-11-2026. Con «Sostituisci anche gli utenti»
       accesa e un progetto senza utenti compare la domanda «il progetto non ha utenti»: il caso è protetto.
3. [x] «Rinomina ovunque» `tag_history` → `tag_storia` e deploy: `tag_renames` sul pannello, applicata una volta
       (`tag_renames_applied`), i 5816 campioni dalle 11:32 sotto il nome nuovo — confermato dal maintainer il 27-11-2026.
4. [x] «Salva come» → «Progetto nuovo» → deploy: la domanda con 2 scelte («due impianti diversi»), «Cancella tutto» →
       storico e utenti cancellati, l'`admin` del progetto rifiutato — confermato dal maintainer il 27-11-2026.
5. [x] La copia fatta con «Cambia risoluzione» (1080×1920, senza `orientation`): il deploy chiede la rotazione, e il
       pannello torna verticale; poi 1920×1080, e torna orizzontale — confermato dal maintainer il 27-11-2026.
       «Annulla» sulla domanda della rotazione non è stato provato (la domanda c'è dalla rc.30).

Anomalie, corrette sullo stesso ramo prima dello squash (decisione del maintainer, 27-11-2026; commit «fix(deploy): le
anomalie del collaudo sul PLX800»). Da provare con la dev che le porta:
- [x] la rinomina del progetto sul pannello non entra nel registro delle azioni (`audit.jsonl`) — corretta: sul WP630
      con la dev.4 la riga 71 è `project.rename` da `-/tiny-ty` a `-/WP630_Vert_DemoFiera` — confermato dal maintainer il
      27-11-2026;
- [ ] il registro del deploy scrive «il dispositivo resterà senza account» anche quando il pannello ha l'Admin del
      dispositivo — 27-11-2026: non provabile sul WP630 (abbinato dal cloud prima della 2.27, senza Admin del
      dispositivo). Da provare su un pannello abbinato con il codice; il test `riferisci_piano_utenti` copre i due casi;
- [x] «Progetto nuovo» eredita `tag_renames` dall'originale — corretta: `Prova_Nuovo` nel cloud nasce senza
      `tag_renames`, con un `plant_id` nuovo e senza storico — confermato dal maintainer il 27-11-2026;
- [x] il generatore campiona ogni 100 ms senza allineamento all'orologio — corretta: l'onda triangolare 0–100 tocca 0 e
      100 — confermato dal maintainer il 27-11-2026 (visto nell'IDE del cloud sulla dev.4).

Note: «Cambia risoluzione» da orizzontale a verticale e ritorno rimpicciolisce il disegno due volte (fattore 0,563 a
ogni passo): è il comportamento atteso, non un'anomalia. Dopo il riavvio il mouse USB del PLX800 non si presenta al
kernel: non dipende da SWS. Il PLX800 resta fuori dal canale di sviluppo (installazione da archivio).

## Collaudo 2.28.0-dev.1 sul WP630 (26-11-2026) — il firewall dei dispositivi

Piano [`docs/archive/2026-11-26-firewall-dei-dispositivi.md`](archive/2026-11-26-firewall-dei-dispositivi.md). Pannello
`wp630-a-p3-07a077.local` su Pixsys OS 2.2.0 (firewalld 1.3.2), canale Sviluppo; gateway di sws.soligo.net sulla
`2.28.0-dev.1`. Letture via ssh dal portatile, azioni dall'IDE del cloud e dai pannelli di controllo.

1. [x] Al primo avvio della dev.1 il runtime apre 7443/tcp e 7444/tcp nella zona `public`, runtime e permanente, e
       scrive `sws_ports_opened` in `config/firewall.json`. Dalla LAN 7443 e 7444 rispondono 200. Confermato dal
       maintainer il 26-11-2026.
2. [x] IDE → Device → Firewall: «+ porta» 4840/tcp, conferma: la porta è nella configurazione permanente. Confermato dal
       maintainer il 26-11-2026.
3. [x] 7444 spenta senza conferma: riepilogo rosso; dalla LAN chiusa dalle 14:29:18 alle 14:30:17, poi torna da sola.
       Confermato dal maintainer il 26-11-2026.
4. [x] atvise, finder e cockpit spenti in una modifica sola e confermati: spariscono dalla configurazione, restano nella
       scheda come interruttori spenti; cockpit riacceso e confermato. Confermato dal maintainer il 26-11-2026.
5. [x] 4840 → 4841 con «Modifica», senza conferma: una barra con due righe; dopo 60 s torna 4840, la configurazione
       permanente non cambia mai. Confermato dal maintainer il 26-11-2026.
6. [x] Regola per sorgente `192.168.1.0/24` su 7444/tcp, accept: il testo composto dal modulo è in
       `--permanent --list-rich-rules`. Confermato dal maintainer il 26-11-2026.
7. [x] Pannello di controllo LVGL (codesys spento e confermato, attore `control-panel:screen`) e web (la regola del
       test 6 spenta e confermata, attore `control-panel:network 192.168.0.225`). Confermato dal maintainer il
       26-11-2026.
8. [ ] `install-container.sh --uninstall` toglie le porte di SWS: non provato sul WP630 (smonterebbe SWS); coperto da
       `tests/shell/firewall.sh`.
9. [ ] **Anomalia**: alla scadenza dei 60 s il registro delle azioni (`audit.jsonl`) non scrive niente; c'è solo il
       WARN nel log del runtime. Corretto in `main` (`baa98062`, `firewall.expired`): si collauda nella prossima dev.

## Collaudo 2.27.0 (release del 25-11-2026) — il canale degli aggiornamenti dall'IDE

La 2.27.0 sposta `latest-*`, `rc-*` e `dev-*`: tutti e tre i canali portano alla 2.27.0. Piano
[`docs/archive/2026-11-25-cambio-di-canale-dal-cloud.md`](archive/2026-11-25-cambio-di-canale-dal-cloud.md). La 2.27.0
contiene anche le correzioni della dev.4: le loro voci sono nel piano
[`docs/archive/2026-11-25-correzioni-collaudo-dev3.md`](archive/2026-11-25-correzioni-collaudo-dev3.md), sezione «Verifica».

1. [x] **TC620** (2.26.0-rc.29, canale di prova), dall'IDE del cloud: «Aggiorna ora» propone la 2.27.0, con le 7 voci di
       compatibilità in cima e le 15 Novità. Dopo il riavvio lo stato dice 2.27.0. Se fallisce: il tag `rc-arm64` non
       è stato spostato (`scripts/registro.py tags`).
       26-11-2026: il maintainer ha aggiornato il TC620 alla 2.27.0 la mattina. Confermato dal maintainer il
       27-11-2026: le 7 voci di compatibilità una volta sola e le 15 Novità; lo stato dice 2.27.0, canale di prova.
2. [x] **TC620** sulla 2.27.0: un deploy di CasaDomotica (TC620_Verticale) mostra le pagine Clima, Luci, Piano terra e
       Piano superiore coi faceplate `fit`. Se fallisce: il runtime non legge `fit`.
       Confermato dal maintainer il 27-11-2026: schermo verticale, i 30 faceplate `fit` in proporzione, storico
       visibile. Ci si è arrivati con tre rimedi a mano, col sì del maintainer: lo storico (1,6 GB) e `users.yaml`
       del progetto sostituito ripristinati nel progetto nuovo, e la riga `orientation: portrait` aggiunta alla copia
       verticale sul VPS. Le tre anomalie stanno nel piano
       [`2026-11-27-cambio-di-nome-del-progetto.md`](archive/2026-11-27-cambio-di-nome-del-progetto.md).
3. [x] **TC620**: il menu «Canale» nella riga di «Aggiornamento del runtime» → Sviluppo → conferma con l'avviso rosso.
       Il canale di sviluppo ha la stessa 2.27.0: il pannello non si riavvia, e la riga gialla dice che resta sulla
       2.27.0 finché Sviluppo non ha una versione più alta. Alla prima 2.28.0-dev.N, «Aggiorna ora» fa il cambio.
       Confermato dal maintainer il 26-11-2026 sul **WP630** e non sul TC620: dal canale di prova (2.27.0) a Sviluppo, con
       la 2.28.0-dev.1 già pubblicata; il pannello è passato da solo a `dev-arm64` e alla dev.1.
4. [ ] **PLX800** (2.27.0-dev.3, versione fissata): Canale → Stabile. La 2.27.0 è più alta: istantanea dei dati, poi il
       pannello riparte in circa un minuto sulla 2.27.0, e lo stato dice «canale stabile». Sul pannello
       `grep -E '^(Image|AutoUpdate)|SWS_IMAGE' ~/.config/containers/systemd/sws-runtime.container` mostra
       `latest-arm64` e `AutoUpdate=registry`. Se il pannello torna sulla dev.3 da solo: l'installer ha visto la 2.27.0
       non sana; il log è in `journalctl --user -u 'sws-quadlet-aggiorna-*'`. — 29-11-2026: **rimandata al collaudo della 2.28.0**: serve un canale stabile più alto della versione fissata, e oggi la stabile (2.27.0) è sotto la dev.
5. [ ] **PLX800** dopo la voce 4 (facoltativa, perde i dati scritti dopo il cambio): «Torna alla 2.27.0-dev.3» riporta
       l'immagine fissata `2.27.0-dev.3-arm64` nel quadlet, non `latest-arm64`. — 29-11-2026: **rimandata al collaudo della 2.28.0**: serve un canale stabile più alto della versione fissata, e oggi la stabile (2.27.0) è sotto la dev.
6. [x] Un pannello fissato con un canale in attesa: «Questa versione (fissata)» toglie la scelta, la riga gialla sparisce,
       il pannello non si riavvia. — **confermato il 29-11-2026** sul TC620 (dev.9 fissata, Sviluppo in attesa): `update_channel.json` tolto, riga `update.channel` → `none`, nessun riavvio; l'IDE dice «gets no updates».

## Collaudo 2.27.0-dev.3 sul PLX800 (25-11-2026)

PLX800 `user@plx800-a-p3-l2-a2-0891bc.local` reinstallato da ghcr con la `2.27.0-dev.3-arm64` (versione fissata), con
un monitor HDMI 1920×1080. Gateway del cloud sulla dev.3, IDE locale 8460 da `main` (codice uguale alla dev.3).
Progetti `PLX800`, poi `PLX800_Verticale` (rinominato nel cloud). Le voci passate:

1. [x] Dopo l'aggiornamento il servizio parte, il progetto si apre, sorgente e tunnel partono; le uscite comandano i
       loopback — confermato dal maintainer il 25-11-2026 (prima serviva l'alimentazione della sezione I/O, che è
       separata da quella del sistema).
2. [x] Le scritture dal viewer nel registro (rc.30, voce 7): una riga `tag.write` con `via: ws` per scrittura, le
       scritture entro 1 s raggruppate (`coalesced`) — confermato dal maintainer il 25-11-2026.
3. [x] La pagina Utenti salva da sé (rc.30, voce 4) — confermato dal maintainer il 25-11-2026 nell'IDE del cloud
       (progetto `tiny-ty`). Il segnale «Salvato» si vede poco: piano
       [Save nella testata](archive/2026-11-25-save-nella-testata.md).
4. [x] Il deploy dalla rete locale con un utente del progetto, su un pannello abbinato dal cloud prima della 2.27, si
       ferma prima di toccare il pannello (rc.30, voce 3) — confermato dal maintainer il 25-11-2026.
5. [x] All'avvio il log dice `user store empty` col percorso, non più «no-auth mode» (rc.30, voce 5) — letto il
       25-11-2026.
6. [x] La rotazione si chiede prima del deploy (rc.30, voce 1): «No» non riavvia; «Sì» riavvia una volta, in verticale
       e poi in orizzontale — confermato dal maintainer il 25-11-2026.
7. [x] Anomalia 6 della rc.30 (i PLC fermi dopo il riavvio da rotazione): **non riprodotta** su due riavvii (10:02 e
       11:29). `pixsys-launcher` esce con 0, `plc.target`, LogicLab, il bridge e atvise partono — 25-11-2026.

Le voci non provate:

10. [ ] Il tetto di 20 righe al secondo per socket nel registro: non si raggiunge a mano.
12. [ ] Il testo della conferma «senza utenti» (`cfg.deployNoUsersConfirm`, rc.30 voce 5): non è comparso.

Le anomalie (la patch, in `STATUS.md`):

14. [x] 25-11-2026: non passa — dopo «Eliminare solo il progetto, restando nel cloud» e un deploy, la pagina del
        monitor resta ferma (valori fermi, comandi che non partono, fascia «Dati in ritardo» che conta). Un riavvio del
        browser la sblocca. Correzione indicata dal maintainer: dopo «Elimina» si chiude il pannello di controllo e il
        browser riparte. — **29-11-2026: passa** sul TC620 di casa (il PLX800 non è raggiungibile): «Elimina solo il progetto» dallo schermo, poi il deploy dal cloud; la pagina dello schermo è ripartita da sola (il maintainer: «È ripartito»). Il reset toglie anche lo storico: la copia è su `ufficio`.
15. [x] 25-11-2026: non passa — rinominare nel cloud il progetto aperto dà un errore rosso e mostra il progetto vuoto:
        l'IDE rilegge dal prefisso `/p/-/<nome vecchio>/`. — **29-11-2026: non passa ancora.** L'errore rosso non c'è più e la rinomina riesce (disco e container a posto), ma l'IDE subito dopo mostra un progetto vuoto («Page 1»), «unsaved», con una falsa fascia di conflitto; anche dopo F5. Riaperto dall'elenco, il progetto è intero. Un salvataggio in quello stato scriverebbe il progetto vuoto.
16. [x] 25-11-2026: non passa — «Cambia risoluzione» mette `faceplate_scale` e il contenuto dei faceplate si stira sul
        riquadro: i testi si allargano o si schiacciano (sul PLX800 `fresh` 1,54 × 1,35). Le proporzioni degli oggetti
        vanno tenute. — **29-11-2026: passa** sul web (progetto di prova `collaudo-2911-demo` nel cloud, 1280×800 → 1920×1080): i testi dei faceplate non si deformano; `faceplate_zoom: 1.35` sui due faceplate senza scala, nessun `faceplate_scale`; il terzo, già `fit`, resta com'era. LVGL non provato.
17. [ ] 25-11-2026: da guardare — dopo il reset che tiene il cloud il log dice «in attesa di abbinamento» con un codice,
        ma il pannello è abbinato. Da verificare se quel codice permette un secondo abbinamento dalla rete locale.
18. [ ] 25-11-2026: da guardare — tre conferme di fila in un deploy (utenti, cancellazione, rotazione), la prima con un
        altro stile; due login falliti dal cloud dopo un deploy che sostituisce gli utenti, poi il 429.

Fuori da SWS: il monitor del PLX800 non gira l'immagine con la rotazione di PixsysOS (da segnalare a chi fa PixsysOS).

## Collaudo 2.26.0-rc.23 (22-11-2026) — i sedici rami del 20-22-11

Squash in `main` prima del collaudo (regola «rc prima del collaudo»), tag `2.26.0-rc.23`, immagini `3e9e1d6c-*` e
`rc-*`, gateway del VPS sulla rc.23. Il TC620 si aggiorna dall'IDE: Configurazione → Istanza → Device → Connessione →
«Aggiorna ora» (canale rc) — è anche la prova dell'aggiornamento. Le misure degli effetti: TC620 ora, TY570 da lunedì.

### L'editor dei simboli e la chiusura
1. [ ] Modifica un simbolo → «Chiudi»: Annulla (resta), «Esci senza salvare», «Salva e chiudi»; Esc → «Esci senza
       salvare»; con errori nel simbolo niente «Salva». → `sws-validator`, v_p6

### Il progetto e il suo pannello
2. [ ] IDE locale: progetto A → Connessione al TC620 → chiudi → apri B: scollegato; riapri A: «Ricollegarsi a …?» →
       Sì. Deploy di B sul pannello di A: la conferma «sostituisce progetti».

### L'IA sui campi
3. [ ] Un tag calcolato → λ → scintilla → «la RAM in MB con due decimali»: la domanda, poi espressione, unità,
       decimali → «Applica», Salva. Lo stesso col «Formato» di un testo legato a un tag.

### La sandbox degli script
5. [ ] Una costante in cima usata in un `def`; `f(*lista)` e `f(**diz)` sul pannello; un `print` prima di un errore
       arriva nel registro; un parametro chiamato `state` rifiutato al salvataggio.

### Le sorgenti
6. [ ] «Attiva» tolto su una sorgente → «spenta» in testata, tag Bad, `<id>.disponibile` falso; riattivata riparte.
7. [ ] Modbus con «Giri di tolleranza» 3 (CasaDomotica, Solarman): una risposta persa lascia l'ultimo valore,
       incerto; staccando il dispositivo, Bad dopo tre giri.

### «Salva come…» col repository
8. [ ] Su un progetto con repository: la domanda; «ramo nuovo» → scheda Git sul ramo, Push che lo pubblica;
       «repository nuovo» → nessun remoto; «nessuno» → niente scheda Git. Il ⧉ dell'elenco non chiede.

### Il lock del progetto
9. [ ] Due schede (o due browser) sullo stesso progetto: la seconda vede «aperto da … da N minuti» → sola lettura:
       barra in alto, Salva non salva → «Prendi il controllo» → la prima, entro 15 s, avvisa e passa in sola lettura.
10. [ ] Chiusa la scheda che lo tiene, dopo un minuto il progetto è libero; una ricarica della stessa scheda non è
        «un'altra scheda». Anche nel cloud, due browser su CasaDomotica.

### Le foto nei simboli (fase 3)
11. [x] Editor dei simboli → «Foto…» → una foto del progetto: sotto a tutto, alle proporzioni giuste; sposta,
        ridimensiona, opacità; dentro una parte rotore gira con lei (scheda Prova) — confermato dal maintainer il
        25-11-2026 sulla 2.27.0-dev.3, nel runtime web del PLX800 (simbolo `prj:pixsys`, opacità compresa).
12. [ ] Un segnale con due voci e una foto ciascuna: in Prova, in pagina legato a un tag, e sul TC620 la foto cambia
        col valore. → `sws-validator`, v_p6
14. [ ] «Importa SVG» con una foto dentro; «Esporta» → `.swsym` zip → importato altrove con le foto (`sym-…`).
15. [ ] Risorse → Immagini: «nel simbolo …» fra gli usi; rinominarla → il simbolo la segue; cancellarla → avviso. → `sws-validator`, v_p6

### La libreria aziendale (fase 7)
17. [ ] «In libreria» dall'editor → «Libreria aziendale» nella galleria → in un altro progetto un clic la copia (con le
        foto) e la mette in pagina.
18. [ ] Modificata e rimessa in libreria → aprendo l'altro progetto, la barra «versioni più nuove» → «Aggiorna»:
        l'oggetto cambia aspetto e resta legato al tag. Una variante di una pompa di SWS: «sostituirla?».
19. [ ] Nel cloud: un membro di un'altra azienda non la vede; due della stessa la condividono; ✕ la toglie, le
        copie restano.

### L'autenticazione a due fattori
20. [ ] Menu 👤 → «Autenticazione a due fattori» → Attiva → QR con l'app → codice → i dieci codici di recupero.
21. [ ] Esci e rientra: password, poi il codice; un codice di recupero vale una volta; «Sessione scaduta» e PIN per
        posta chiedono il codice anche loro.
22. [ ] Console → Aziende → «Richiedi l'autenticazione a due fattori»: un membro senza viene disconnesso e al login
        deve attivarla; non la può spegnere. Console → Persone → «Azzera» → rientra con la sola password.
23. [ ] Cinque codici sbagliati → «troppi tentativi»; nel registro `auth.second_factor_failed`, `auth.login_blocked`.

### LDAP
24. [ ] Configurazione → Utenti → «Collega un dominio…» → «Prova» (anche con un utente: il ruolo) → Salva; la
        password in `secrets.yaml`, non in `project.yaml`.
25. [ ] Sul pannello (viewer e LVGL) l'utente di dominio entra col ruolo e le zone del gruppo; password sbagliata no;
        un nome che è anche utente locale entra solo con la password locale; server spento: l'Admin locale entra,
        `auth.ldap_unreachable` nel registro. Per la prova in casa: OpenLDAP in `podman` come nel test
        `a_real_directory` (`STATUS.md`).

### Gli effetti (fase 8)
26. [ ] «Anima…» → «Effetti»: bagliore su una spia, bollicine in un serbatoio, fumo su un camino, fiamma in una
        caldaia; in Prova con «Anima» si muovono, spenti spariscono. → `sws-validator`, v_p6
27. [ ] In pagina legati a un tag booleano: nel browser con «Anteprima effetti» e nel viewer; sul TC620 dopo il deploy. → `sws-validator`, v_p6
28. [ ] Le misure sul TC620 (SSH chiedendo): `SWS_MISURA_SIMBOLI=1`, `SWS_TEMPI_LOG=1`, `VmRSS` con i quattro effetti
        accesi in una pagina; lunedì le stesse sul TY570.

---

## Gli sfondi alla misura della pagina e il pulsante «Assistente IA» (20-11-2026)

Dal piano [sfondi alla misura della pagina](archive/2026-11-20-sfondi-alla-misura-della-pagina.md), ramo
`feat/backgrounds-page-size`. Gli sfondi costano: le prove con il fornitore vero le fa il maintainer, sull'IDE 8462 e
sul progetto TY570 verticale.

1. [ ] **Il pulsante**: barra dell'editor, in fondo a destra, «Assistente IA» → la chat si apre in una finestra a
       parte; un secondo clic la porta davanti. Con un utente non Admin il pulsante non c'è.
2. [ ] **L'intervista**: in chat «fammi uno sfondo per la pagina Energia» → la scheda «Prima di cominciare» chiede la
       misura (esatta 600×930 o una volta e mezza 900×1395) e se servirà col progetto girato. Senza risposte non
       genera niente.
3. [ ] **La misura**: esatta, un verso → la miniatura dice «600×930 · verticale», e in pagina lo sfondo si vede per
       intero, senza le parti tagliate di prima.
4. [ ] **I due versi**: «sì» → sotto la base la gemella «La stessa, per il progetto girato», 1024×506 orizzontale, con
       la stessa scena; «Usa come base» approva tutte e due; una luce (sera) arriva per tutte e due.
5. [ ] **Il progetto girato**: Applica, Salva; poi Impostazioni progetto → Formato → Orientamento orizzontale → la
       pagina usa la gemella, e le foto della dissolvenza coprono l'area nuova. Tornando verticale si torna a prima.

## L'editor dei simboli, fase 2, sessione 1 (19-11-2026)

Dal piano [fase 2](archive/2026-11-19-editor-dei-simboli-fase-2.md), su `main` (`b99855ddf`), sui pannelli dalla rc.22.
IDE 8460. Già provati dal maintainer nell'IDE il 19-11, dopo due giri di correzioni: vista esplosa, calamita, strati
raggruppati, trascinamento con l'aggancio («ora funziona come mi aspettavo»). Restano soprattutto le bocche coi tubi.

1. [ ] **Bocche di una pompa**: «Modifica simbolo» su una pompa con un tubo agganciato: le bocche si vedono col nome di
       prima (`n-left`…), «Attacchi dei tubi» dice 1 tubo; salvando, il tubo resta agganciato. → `sws-validator`, v_p6
2. [ ] **Bocca nuova**: strumento «Bocca» su un simbolo nuovo, poi in pagina un tubo agganciato lì, sul web e sul TY570;
       spostare la bocca nell'editor sposta il capo del tubo. → `sws-validator`, v_p6
3. [ ] **Rinomina e cancella**: rinominare una bocca con un tubo chiede conferma e il tubo la segue; cancellarla dice che
       il tubo finirà al centro. → `sws-validator`, v_p6
4. [ ] **Misura**: cambiare la larghezza con «scala il disegno» acceso scala tutto, bocche comprese. → `sws-validator`, v_p6
5. [ ] **Strumenti**: zoom con la rotella, riquadro, Ctrl+A, copia/incolla fra due simboli, griglia con aggancio,
       calamita con le guide, ruota/specchia, allinea/distribuisci, cerchio, polilinea chiusa e aperta, contorno, nessun
       riempimento, opacità, tratteggio, `d` a mano. → `sws-validator`, v_p6
6. [ ] **Vista esplosa**: le forme di una pompa si allontanano; una si sceglie, si sposta, e uscendo è al suo posto
       (spostata della stessa quantità).
7. [ ] **Strato raggruppato**: ⧉ sullo strato della girante; nella vista esplosa le sue forme restano unite, un clic su
       una le sceglie tutte e si spostano insieme; dall'elenco degli strati se ne sceglie ancora una sola.
8. [ ] **Prova**: stato acceso/allarme, livello, girante che gira, leva, spia.
9. [ ] **«+ Nuovo simbolo»** in cima a Strumenti ▸ Simboli, senza aprire famiglie.

## Importa SVG e il file del simbolo (20-11-2026)

Dal piano [importa SVG e il file del simbolo](archive/2026-11-20-importa-svg-e-file-del-simbolo.md), ramo
`feat/symbol-import` (annidato sull'assistente IA). IDE di prova dal worktree. Le decisioni prese senza il maintainer
sono in fondo al piano: si confermano qui.

1. [x] **Importa SVG… in un simbolo nuovo**: «+ Nuovo simbolo», «Importa SVG…», un disegno vero (un'icona, un
       disegno fatto con Inkscape o Illustrator) → al posto del riquadro, con le proporzioni del disegno, forme scelte;
       la finestra dice cosa è stato lasciato fuori. Ctrl+Z torna al riquadro. — confermato dal maintainer il 20-11-2026 sull'IDE 8462.
2. [ ] **In un simbolo che ha già un disegno**: trascinare un `.svg` sul disegno → uno strato fermo nuovo in cima, le
       forme scelte si spostano e si scalano insieme; ogni forma si modifica da sola.
3. [ ] **Ctrl+V**: copiare il codice di un SVG da un editor di testo e incollarlo nell'editor → importato; Ctrl+C e
       Ctrl+V di forme dell'editor funzionano come prima.
4. [x] **Esporta / Importa un simbolo…**: «Esporta» scarica `<slug>.swsym`; in un altro progetto, Strumenti ▸ Simboli
       ▸ «Importa un simbolo…» lo apre come simbolo nuovo; «Salva», poi in pagina e sul pannello come gli altri. — confermato dal maintainer il 20-11-2026 sull'IDE 8462.
5. [ ] **Sul pannello**: un simbolo importato da SVG messo in una pagina e mandato al TY570 si vede come nell'IDE.
6. [x] **Invio nei campi dell'editor**: il nome di una bocca si conferma con Invio; nella scheda «IA» Ctrl+Invio
       manda la richiesta. Canc e Backspace in un campo non tolgono né forme né oggetti della pagina. — confermato dal maintainer il 20-11-2026 sull'IDE 8462 (con Ctrl+Z dopo «Duplica», che bloccava l'editor).
7. [x] **Le richieste nate al collaudo**: «Nuovo strato fisso» in «Sposta nello strato», ▲ ▼ sugli strati, cerchi e
       rettangoli scritti come tracciati riconosciuti all'import (l'SVG del sistema robotico) — confermato dal maintainer il 20-11-2026 sull'IDE 8462.

## La chat chiede prima di lavorare, e si legge meglio (20-11-2026)

Dal collaudo del 20-11-2026, ramo `feat/symbol-ai-interview` (in `main` dal 20-11). IDE 8462.

1. [ ] **L'intervista**: in chat una richiesta vaga («fammi una pagina per la pompa del pozzo») → la scheda «Prima di
       cominciare» con al più quattro domande e le risposte da cliccare; per un lavoro grande, i passi in cui lo
       spezzerebbe e «Come procedo?». «Rispondi» manda le risposte, e l'assistente riparte da lì.
2. [ ] **Una richiesta chiara parte subito**, senza domande.
3. [ ] **Il testo formattato**: titoli, grassetto, codice, elenchi e tabelle dell'assistente si vedono formattati, a
       sinistra con la barra; i messaggi della persona a destra, nella bolla del colore del marchio.

## La libreria immagini (19-11-2026)

Dal piano [libreria immagini](archive/2026-11-19-libreria-immagini.md), ramo `feat/image-library` (annidato sulle
animazioni). IDE 8462 dal worktree.

1. [x] **Carica e piazza**: Strumenti ▸ Immagine apre «Del progetto» con «+ Carica immagine…» per primo; una foto del
       telefono (4000 px, qualche MB) → la scheda propone l'ottimizzazione già spuntata, con la misura dopo; caricata è
       già scelta, «Inserisci» la mette al centro con le sue proporzioni. — confermato dal maintainer il 20-11-2026 sull'IDE 8462 (corretta lungo la strada: selezionare il nome trascinando fuori dalla scheda chiudeva la libreria).
2. [ ] **Nome già usato**: ricaricare lo stesso file → sostituisci ovunque / tieni tutte e due / annulla.
3. [x] **Scorciatoie**: un file trascinato sul canvas finisce dove cade; una schermata incollata con Ctrl+V finisce al
       centro; con oggetti copiati nell'editor (senza passare da un altro programma) Ctrl+V incolla gli oggetti. — confermato dal maintainer il 20-11-2026 sull'IDE 8462.
4. [ ] **Gestione**: rinomina (la pagina la mostra ancora), sostituisci, elimina con il conteggio, «non usata», il
       totale contro gli 8 MB; Configurazione ▸ Risorse ▸ «Apri la libreria immagini». → `sws-validator`, v_p6
5. [ ] **Proprietà**: miniatura, nome, «Cambia…»; sull'oggetto Immagine niente immagine di sfondo. → `sws-validator`, v_p6
6. [ ] **Pannello**: deploy con una foto ottimizzata che passa, e l'immagine sul WP630/TY570.

## Le animazioni dei simboli (19-11-2026)

Dal piano [animazioni dei simboli](archive/2026-11-19-animazioni-dei-simboli.md), ramo `feat/symbol-anim` (annidato sulle
due correzioni LVGL). IDE 8462 dal worktree; pannello con un pacchetto di prova o con la rc che le porta.

1. [x] **«Anima…»**: nell'editor dei simboli, su una pompa: la girante «gira mentre l'ingresso è vero»; un tondo
       diventa un segnale (verde a 1, rosso che lampeggia da 2 a 9, nascosto a 0); un rettangolo «si sposta» verso
       l'alto, con la sagoma tratteggiata trascinata dove deve arrivare. «Prova» con «Anima» li mostra tutti. — confermato dal maintainer il 20-11-2026 sull'IDE 8462.
2. [x] **In pagina**: «Collegamenti ▸ Parti» ha una riga per pezzo, con Tag | Valore fisso; legati al simulatore si
       muovono, a canvas fermo con «Anteprima effetti» spento movimento e colore si vedono, rotazione e lampeggio no. — confermato dal maintainer il 20-11-2026 sull'IDE 8462 (corretto lungo la strada: «Valore fisso» su un segnale non faceva niente).
3. [ ] **Rinomina**: rinominare nell'editor un pezzo collegato chiede conferma, e l'oggetto della pagina segue. → `sws-validator`, v_p6
4. [ ] **Pannello (WP630 o TY570)**: gli stessi pezzi, uguali al web; la riga `animations: … KB of … KB` nel log. → `sws-validator`, v_p6
5. [ ] **Misure sul TY570** (con SSH chiesto): i quattro scenari del piano, i numeri annotati nel piano, il budget
       fissato da quei numeri.

## La tastiera a 5 righe e il grigio sui simboli, sul pannello LVGL (19-11-2026)

Rami `fix/lvgl-stale-lib-layers` e, annidato, `fix/lvgl-keyboard-5-rows`; sui pannelli con la rc che li porta.

1. [x] **TY570 in verticale, accesso**: la tastiera ha «A-Z» nell'ultima riga; toccato, cinque righe da sette con le
       lettere in ordine; «ABC» maiuscole, «1#» simboli, «QWE» torna indietro. Si scrive utente e password. — confermato dal maintainer il 20-11-2026 sull'IDE 8462: «ora si vede bene».
2. [ ] **La scelta ricordata**: dopo un riavvio del viewer la tastiera si riapre a 5 righe. Anche sulle celle di una
       tabella e sul motivo di un comando critico. → `sws-validator`, v_p6 (in parte)
3. [ ] **Il grigio sui simboli**: una pompa `lib:` con `stale_after_s` e un tag che smette di aggiornarsi diventa
       grigia anche negli strati (prima restava a colori pieni); col lampeggio sfumato, respira. → `sws-validator`, v_p6

## Il QR della schermata d'abbinamento (19-11-2026)

Su `main` (`e068ebd23`), sui pannelli dalla rc.22. Segnalato dal maintainer sul WP630 reinstallato.

1. [ ] **WP630 senza abbinamento**: il QR è grande (circa 200 px), sopra la spiegazione e centrato; il codice sta su una
       riga sola. Lo stesso sul TY570 e nel pannello di controllo.

## La galleria dei simboli solo dello stesso tipo (19-11-2026)

Dal piano [galleria dei simboli](archive/2026-11-19-galleria-simboli-stesso-tipo.md), ramo `feat/symbol-gallery-kind`.

1. [ ] Selezionata una pompa, «Parametri → Simbolo» mostra solo le pompe; un serbatoio solo i serbatoi; un pulsante solo i
       pulsanti. → `sws-validator`, v_p6 (in parte)
2. [ ] «Modifica simbolo» su una pompa e salvataggio: la tessera di quella pompa mostra il disegno modificato col ✎.
3. [ ] «Salva come…» da una pompa: la copia compare in testa fra le pompe.
4. [ ] «+ Nuovo simbolo» con Categoria «Pompe» (dall'elenco): il simbolo nuovo compare fra le pompe; «Altro…» lascia
       scrivere una categoria propria.
5. [ ] Inserendo un simbolo nuovo dalla barra, il selettore mostra ancora tutta la libreria.

## Il setpoint sul pannello LVGL come sul web (19-11-2026)

Dal piano [setpoint LVGL come il web](archive/2026-11-19-setpoint-lvgl-come-il-web.md), ramo `fix/setpoint-lvgl`. Sul TY570,
pagina «Idrico - Parametri» di `DemoTY570_fiera`.

1. [ ] **La riga**: etichetta, «Attuale: … bar», il campo largo fino ai pulsanti, ✓ arancio attenuato e ⌨ grigio, come nel
       browser; «—» e campo vuoto quando il valore non c'è. → `sws-validator`, v_p6
2. [ ] **Il tastierino sopra tutto**: toccando il campo o il ⌨ la scheda sta sopra la colonna «COMANDI IMPIANTO» e il
       pulsante in basso a destra, e i tasti rispondono tutti, compresi ✓ e «Annulla». → `sws-validator`, v_p6
3. [ ] **min/max**: un valore fuori (per esempio 1 su «Pressione alta», min 3) mostra «Sotto il minimo (3)» e non scrive;
       un valore buono scrive e chiude la scheda. → `sws-validator`, v_p6
4. [ ] **La conferma**: un setpoint con «chiedi conferma» apre la finestra prima di scrivere; uno critico chiede la password. → `sws-validator`, v_p6
5. [ ] **Il colore del ✓**: cambiato nel pannello proprietà, cambia nella riga e nel tastierino, sul web e sul pannello. → `sws-validator`, v_p6
6. [ ] **Cambiando pagina** con la scheda aperta (da un altro pannello o dal cloud), la scheda si chiude.

## Il navigatore di pagine: i pulsanti in più (19-11-2026)

Dal piano [navigatore, pulsanti in più](archive/2026-11-19-navigatore-pulsanti-in-piu.md), ramo `feat/nav-links`. Si prova
sul progetto della fiera (`DemoTY570_fiera`), dopo averlo aggiornato come dice il piano.

1. [ ] **L'ingresso**: nella cornice, «Idro» in seconda posizione apre «Idrico - Sinottico»; se le pagine Idro hanno la
       cornice, «Idro» resta acceso su tutte e sei.
2. [ ] **L'uscita**: nelle pagine Idro il navigatore verticale mostra le sei pagine e in fondo «← Sistema», che riporta a
       Sistema; la pagina corrente è accesa, «← Sistema» no.
3. [ ] **Web e LVGL uguali**: la stessa pagina sul TY570 e nel browser, pulsanti negli stessi posti.
4. [ ] **Il pannello proprietà**: «+ Pulsante», cambio della pagina, etichetta tradotta (`{{token}}`), posizione, «×». → `sws-validator`, v_p6

## L'assistente: faceplate e sfondi (dal piano archiviato il 10-11-2026)

Dal piano [l'assistente disegna i simboli e compone il sinottico](archive/2026-11-03-assistente-genera-simboli-e-sinottici.md),
sezione «Code annotate il 10-11-2026». Nell'IDE (cloud o 8460), con una chiave vera.

1. [x] **Faceplate proposti** **Confermato dal maintainer il 10-11-2026** (rc.11). Nel cloud, Montagna, kimi-k3: pagina «Vallone — stazione di pompaggio» con `fp_pompa` e tre istanze.  (fatto il 06-11, `630a0f30`): in una chat, chiedere una pagina con tre macchine uguali. La
       proposta porta un faceplate e tre istanze, il diff li elenca, dopo «Salva» c'è `faceplates/<id>.yaml`.
2. [x] **Confermato dal maintainer l'11-11-2026** (rc.12, cloud, Montagna, pagina «Impianto di risalita»): istantanea della pagina nel cloud senza timeout, quattro sfondi generati, applicati e salvati, visibili prima e dopo il Salva, in `images/`, sfondo esattamente nell'area interna, nessun oggetto nelle fasce. Le anomalie nuove viste lì sono nella sezione «Collaudo 2.26.0-rc.12». **10-11-2026, in parte**: «Usa come base» reagisce, `genera_sfondo` e `varia_sfondo` vanno, foto e dissolvenza sul pannello dopo il deploy. Non passa: il banco perso alla riconnessione della chat, l'istantanea che nel cloud non c'è, lo sfondo invisibile nell'IDE prima e dopo il Salva, gli oggetti nelle fasce della cornice — corretti per la rc.12, da ricollaudare lì. **La conversazione intera con gli sfondi** (non passata il 05-11, corretta il 06-11): `genera_sfondo` → «Usa come
       base» → `varia_sfondo` → proposta → Applica → Salva → le foto in `images/`, in una chat sola. «Usa come base»
       reagisce al primo clic o dice che è in coda; nessuna istantanea in timeout.
3. [ ] **Il banco dei tubi** (F5): un giudizio da 1 a 5 sulle due pagine del 04-11 (`tmp/ai-misure/`, solo su
       theobroma). È l'ingresso del piano «secondo giro».
4. [ ] **Mistral sul banco dei tubi** (G4, 16-11-2026; finora provato solo con risposte finte). Con una chiave di
       console.mistral.ai in «Le mie chiavi IA» o nella scheda IA: «Prova la chiave» elenca i modelli; poi una
       conversazione vera sul banco, a mano nell'IDE o con `mistral.key` in una cartella:
       `SWS_AI_CHIAVI=<cartella> SWS_AI_FORNITORE=mistral ./scripts/banco_tubi.sh --vero`.
       Da guardare: arriva a una proposta validata, la domanda **dopo** la proposta non dà errore 400, un'istantanea
       torna e viene capita, costo e tetto si muovono. Annotare minuti, costo e voto da 1 a 5.
5. [ ] **Uno sfondo con FLUX.2 e la spesa del mese** (G5, serve una chiave di Black Forest Labs): in IA → Fornitori e
       chiavi si salva la chiave e «Prova la chiave» dice che funziona; in IA → Un modello per scopo gli Sfondi usano
       Black Forest Labs. In chat: una base, «Usa come base», una variante «sera». Le due foto arrivano e la variante
       ha la stessa scena. Poi IA → Spesa: nel mese in corso c'è la riga Sfondi · Black Forest Labs con due chiamate,
       e la riga dell'assistente. Se la variante fallisce, annotare il messaggio (vedi lo scostamento sul base64 nel
       piano «secondo giro», G5).

## L'assistente, secondo giro: la casa e l'SVG libero (16-11-2026)

Dal piano [l'assistente, secondo giro](archive/2026-11-10-assistente-secondo-giro.md), fasi G2 e G3. Nell'IDE (cloud o
8460) con una chiave vera, poi sul TC620.

1. [ ] **Una casa sulla sua pianta** (G2): in una chat, chiedere la pagina di una casa con luci e tapparelle.
       L'assistente disegna la pianta (`floor_plan`) e propone la pagina. Dopo Applica e Salva: la pianta è lo sfondo,
       luci e tapparelle stanno nella loro stanza, c'è `planimetrie/<id>.yaml`. La stessa pagina si vede uguale nel
       viewer web e su LVGL (muri, porte con l'arco, finestre).
2. [ ] **Un simbolo SVG libero agganciato a un tubo** (G3): chiedere una macchina che la libreria non ha e che una
       descrizione non sa fare (un ciclone, una tramoggia), collegata con un tubo a una pompa. La bozza compare in
       chat, la proposta porta un simbolo `custom:`. Dopo Applica e Salva il tubo finisce sulla bocca del simbolo, non
       al centro del riquadro: nell'editor, nel viewer web e su LVGL. Spostando il simbolo nell'editor il tubo lo segue.
3. [ ] **Le prove a pagamento di G2 e G3**, come quella di G1 (Opus 5.5 sul banco dei tubi: 1,26 $, 5,5 minuti, voto
       4 su 5). G2: `./scripts/bench_house.sh --real`. G3: sul banco dei tubi (`./scripts/banco_tubi.sh --vero`)
       chiedere anche una macchina che la libreria non ha. Annotare minuti, costo, voto da 1 a 5, e se il modello
       scrive entità o `\` negli attributi dell'SVG (oggi sono rifiutati).

## Lo stile sobrio, sessioni 2 e 3 (16-11-2026)

Dal piano [stile sobrio](archive/2026-11-14-stile-sobrio.md), archiviato prima della rc.20. Nell'IDE (8460 o cloud),
Configurazione → IDE → stile.

1. [ ] **Le icone a linea** nello stile sobrio: albero di Configurazione, colonna di sinistra, menu, barra degli
       strumenti, pannello delle proprietà, schede. Guardare allineamento e misura delle icone nelle righe e nei
       bottoni; nei bottoni pieni l'icona ha il colore del testo. Nessun agente ha visto l'IDE vero in questo stile.
2. [ ] **Il colorato resta com'era**: le stesse schermate nello stile colorato, con le emoji di sempre.
3. [ ] **Le altre finestre seguono**: con la chat staccata aperta, cambiare stile nella finestra principale. La chat
       cambia colori **e** icone.
4. [ ] **Il testo d'accento sul fondo di selezione** nel sobrio scuro coi colori predefiniti (contrasto 4,2:1, sotto il
       4,5 del testo normale): si legge bene o va scurito il fondo?
5. [ ] **I quattro bottoni pieni** nel sobrio: «Unisci celle», «Abbina» spento, «Cambia password» e «Crea» il primo
       amministratore mentre la richiesta è in corso. Il testo si legge.

## Le chiavi IA dell'account, complete (16-11-2026)

Dal piano [chiavi IA dell'account complete](archive/2026-11-16-chiavi-ia-account-complete.md). Nel cloud, dopo
l'immagine della rc.20 e il gateway aggiornato, con chiavi vere.

1. [ ] **Cinque fornitori** in 👤 → Le mie chiavi IA: Anthropic, Kimi, Mistral, OpenAI e Black Forest Labs.
2. [ ] **«Prova la chiave»** elenca i modelli (per Black Forest Labs dice il saldo dei crediti).
3. [ ] **«Modello preferito»** è un menù a tendina: «Predefinito del fornitore» in cima, poi i modelli in ordine
       alfabetico. Un modello scelto lì lo usa l'assistente di un progetto che non ne sceglie uno suo.
4. [ ] **Negli Scopi del progetto** (IA → Un modello per scopo) il modello è lo stesso menù a tendina, riempito dalla
       chiave del progetto o da quella dell'account.
5. [ ] **Uno sfondo con la chiave OpenAI dell'account**, in un progetto che non ha una chiave sua.

## CRA, sessione 3: accesso al pannello di controllo, credenziali di fabbrica, OpenPLC (18-11-2026)

Dalla [sessione 3](archive/2026-11-18-cra-3-accesso-pannello-di-controllo.md), ramo `fix/cra-3-control-panel-access`,
annidato sulla 2. Tutte dopo il rilascio delle tre sessioni.

1. [x] **Dal PC, su un pannello senza PIN del progetto** (per esempio il TY570): `curl -k -X POST
       https://<pannello>:7443/api/control-panel/session -H 'Content-Type: application/json' -d '{"pin":"<ultime 6
       cifre del MAC>"}'` risponde **401**; il viewer web aperto dal PC dice «Da qui serve il PIN del progetto».
       **Confermato dal maintainer l'11-12-2026** sul PLX800 senza PIN del progetto, dallo schermo remoto del cloud
       (`/schermo/…`): il PIN del MAC è rifiutato, e il log del pannello porta quattro «wrong PIN». Il testo
       dell'avviso non è stato guardato.
2. [ ] **Dallo schermo dello stesso pannello**: il gesto nell'angolo apre il pannello di controllo col PIN del MAC,
       come prima; WP630 (kiosk), TC620 (LVGL), TY570 (LVGL).
3. [ ] **Cinque PIN sbagliati dal PC**: il PC aspetta 60 s, lo schermo del pannello no. Nel registro di audit ci sono
       `control_panel.pin_wrong` e `control_panel.locked`, con l'indirizzo del PC.
4. [ ] **Dallo schermo remoto del cloud**, su un pannello con PIN del progetto: il pannello di controllo si apre col
       PIN del progetto e non con quello del MAC; nella sezione Dispositivo c'è solo «Eliminare solo il progetto,
       restando nel cloud», e una riga dice perché. Nell'audit la sessione porta `cloud:<utente>`.
5. [ ] **Un pannello appena installato, aperto dal PC**: la pagina non mostra il codice di abbinamento, dice di
       leggerlo sullo schermo e ha un campo per scriverlo; scritto lì, l'abbinamento riesce. Sullo schermo del pannello
       il codice c'è come prima, e l'installer lo stampa.
6. [ ] **Un operatore col cambio password obbligatorio, sul viewer LVGL** (TC620 o TY570): dopo l'accesso il pannello
       chiede la password nuova e la ripetizione; «Cambia» la cambia e poi si entra; «Più tardi» lascia entrare per
       questa sessione. Prima di cambiarla o rimandarla, un tocco su un comando non scrive niente.
7. [ ] **Lo stesso sul viewer web** del WP630: senza cambio, un tag non si scrive (prima si scriveva).
8. [ ] **Linux generico da tarball** (una macchina di prova con systemd): l'installer crea l'utente `sws`, il servizio
       gira come `sws`, stampa il codice di abbinamento; dal pannello di controllo il cambio d'ora e il riavvio
       funzionano (regola polkit). Un aggiornamento da un'installazione di prima spegne `SWS_ADMIN_PASSWORD=admin` e
       il runtime riapre i suoi progetti.
9. [ ] **Un progetto con `admin`/`admin`** (per esempio da un dispositivo Yocto dell'ufficio): al primo accesso SWS
       chiede di cambiare la password.
10. [ ] **OpenPLC installato da zero sul WP630**: l'installer dice che l'utente dell'Editor è creato; il pannello di
       controllo ha la sezione OpenPLC con versione v4.3.1, porte, utente `admin` e la password; l'Editor dal PC si
       collega con quelle.
11. [ ] **OpenPLC già installato prima** (WP630 dell'ufficio, che ha un utente): la sezione dice che la password non è
       nota qui, e niente è cambiato in OpenPLC.
12. [ ] **Nel cloud**: un progetto con uno script in un ciclo infinito usa al massimo un core (`podman stats`), e il
       gateway e gli altri progetti rispondono. `podman inspect <container> --format '{{.HostConfig.CpuQuota}}'` dà
       `100000`.
13. [ ] **Un `admin`/`admin` rimasto** (punto 9): «Più tardi» non lo lascia passare, e lo dice; sul viewer LVGL resta
       la pagina del cambio col motivo.
14. [ ] **Dallo stesso cloud, col tunnel generico** (`/dev/<pannello>/api/control-panel/reset` dall'IDE nel cloud,
       oppure con `curl` e un token): il reset completo è rifiutato, quello che tiene il cloud no.
15. [ ] **Il viewer LVGL col cambio password aperto, e il runtime riavviato nel frattempo**: «Cambia» o «Più tardi»
       riportano all'accesso, con la riga «La sessione è finita».
17. [ ] **Un dispositivo Yocto dell'ufficio, nativo** (`scripts/yocto/deploy.sh`): il runtime gira come `user`
       (`ps -o user= -C sws-runtime`), apre i progetti che c'erano, e dal pannello di controllo cambio d'ora, rete e
       riavvio funzionano; il viewer LVGL, come `user`, disegna e risponde al tocco.
18. [ ] **Nel cloud, dopo il drop-in del VPS**: `cpu.max` del ramo dei progetti dà `150000 100000`, e con due progetti
       in un ciclo infinito il gateway risponde.
16. [ ] **Un'installazione `--bridge`** (se ce n'è una di prova): l'installer avvisa; dallo schermo il PIN del
       dispositivo funziona o no? Annotare cosa succede, è il caso che non si è potuto misurare.

## CRA, sessione 2: isolamento nel cloud e sandbox delle espressioni (18-11-2026)

Dalla [sessione 2](archive/2026-11-18-cra-2-isolamento-cloud-e-sandbox.md), ramo `fix/cra-2-cloud-isolation-sandbox`.

1. [x] **Prima del rilascio**: le espressioni dei tag e gli script dei progetti del cloud passano le regole nuove.
       Misurato sul VPS il 18-11: 37 espressioni e 13 script e funzioni in 16 progetti, nessun problema.
2. [ ] **TY570, pagina degli 8 LED**: i LED contano ancora, e la CPU di `sws-runtime` resta vicina al 6 % del 17-11.
3. [ ] **Nel cloud, dopo il rilascio**: un progetto si apre e lavora come prima (i container si rifanno col gateway
       nuovo); `https://sws.soligo.net/api/control-panel` non dà più il JSON del pannello di controllo (dà la pagina
       dell'IDE, come ogni rotta che non c'è) e `POST /api/control-panel/session` risponde 405. Così è già sull'IDE
       8460 di theobroma, provato il 18-11.
4. [ ] **Nel cloud, dopo il rilascio**: il segreto che un container ha nell'ambiente non apre il container di un altro
       progetto.
5. [ ] **Un progetto con un'espressione vietata** (per esempio un `import`): il tag diventa «Bad» con l'ultimo valore,
       e il registro dice cosa non è ammesso **una volta sola**, non a ogni cambio. → `sws-validator`, v_p6
7. [ ] **Nel cloud, dopo il rilascio**: nella configurazione del gateway c'è il file `container_key` (*c'è dal 18-11,
       19:52*), e `podman ps
       --format '{{.Labels}}'` mostra l'etichetta `net.soligo.sws.key` sui container di progetto.
8. [ ] **Import di un progetto vero con molte immagini** (CasaDomotica): passa sotto i tetti degli zip (D11).
9. [ ] **Export di un progetto oltre gli 8 MB** (per esempio una copia di CasaDomotica con qualche immagine grande in
       più): il file si salva, e il menu dice che un import o un deploy lo rifiuterebbe; un deploy dello stesso progetto
       si ferma prima di partire, col motivo.
10. [ ] **Il modello «Avviso Telegram»** (Logica → Nuovo da modello): il messaggio dice da quanti minuti l'allarme è
       attivo, con un decimale (f-string, D8).

## CRA, sessione 1: testi veri e bozza della valutazione del rischio (17/18-11-2026)

Dalla [sessione 1](archive/2026-11-17-cra-1-testi-veri.md) delle sessioni CRA, ramo `docs/cra-1-true-statements`. Solo
documenti e commenti: qui si verifica che le frasi nuove siano vere sui dispositivi.

1. [ ] **WP630 o TC620 appena installato**: parte in HTTPS da sé, e `http://<pannello>:8080` non risponde.
2. [ ] **Un pannello installato dove manca `certutil`**: parte in chiaro.
3. [ ] **TY570 appena installato**: in chiaro, nessun avviso di versione nuova.
4. [ ] **Dopo «Eliminare progetto e abbinamento»**: in `config/` restano `tls.key`, `audit.jsonl` e, con un
       aggiornamento non confermato, `istantanea/` (lo dice il capitolo 17).
5. [ ] **Con OpenPLC installato**: la 1502 risponde da un altro PC della rete.
6. [ ] **Dal maintainer**: il nome dello CSIRT sull'elenco di ENISA; se il repository GitHub è pubblico; il recapito
       postale; la validazione delle decisioni D1-D5; ripubblicare il sito del manuale dopo il merge.

## L'IA a scelta del cliente (17-11-2026)

Dal piano [l'IA a scelta del cliente](archive/2026-11-17-ia-a-scelta-del-cliente.md), ramo `feat/ai-free-choice`.
**Il modello in casa si prova solo in ufficio**: la GPU è sul PC del maintainer, Ollama su
`http://192.168.0.225:11434/v1` (`qwen3.5:9b` con visione e strumenti, `qwen3:8b` senza visione e con contesto massimo
40k). theobroma lo raggiunge: basta l'IDE 8460.

**Voci 1-5 validate dal maintainer il 17-11-2026** («considera validato il giro IA locale»). Provate a mano la 1, la 2
e la 5: l'assistente ha creato i tag e la pagina degli 8 LED, che contano in binario. La 3 e la 4 le coprono i test
automatici (`tests_no_snapshot`, `local_http`), non sono state provate a mano. Dalla prova sono nate sei correzioni
(turno muto, panico del turno, errori che dicono dove, `schema_tag` col generatore, proposta vuota, annuncio senza
chiamata). Restano le voci del cloud, dopo il rilascio.

1. [x] **IDE 8460 → IA → Fornitori e chiavi → Modello in casa**: indirizzo, «Prova» elenca i due modelli, scelta di
       `qwen3.5:9b` con «vede le immagini», Salva.
2. [x] **Un turno vero dell'assistente** col modello in casa: la riga in alto mostra i token e non la spesa; la foto
       della pagina funziona (la casella è spuntata).
3. [x] **Senza la casella**: l'assistente non offre la foto della pagina.
4. [x] **Il contesto troppo piccolo**: con un modello caricato a 4k (per esempio Ollama senza
       `OLLAMA_CONTEXT_LENGTH`) la chat dice «contesto troppo piccolo» e la richiesta non parte.
5. [x] **Il listino**: sull'IDE 8460 compare `.run-editor/config/ai-prices.json` con origine models.dev, dopo il primo
       giro (5 minuti dall'avvio).
6. [ ] **Nel cloud, dopo il rilascio**: console → Prezzi IA (amministratore della piattaforma) mostra i prezzi e
       «Aggiorna ora»; una riga a mano arriva in un progetto aperto (la chat la usa al giro dopo).
7. [ ] **Nel cloud, la preferenza**: 👤 → Le mie chiavi IA, chiavi Anthropic e Mistral e preferenza Mistral per il
       testo. In un progetto senza scelta la chat usa Mistral e il menù IA lo dice; con una scelta nel progetto vince
       il progetto.
8. [ ] **Nel cloud, un indirizzo privato** (`http://192.168.x.x:11434/v1`) nel modello in casa è rifiutato con un
       messaggio in italiano.

## Dai piani archiviati il 16-11-2026

Le prove rimaste da dodici piani chiusi lo stesso giorno e spostati in `docs/archive/`. Ogni gruppo dice dove si fa.

**Il QR di abbinamento** (rc.17, [piano](archive/2026-11-13-qr-di-abbinamento.md)). Nel cloud, col telefono e un
pannello non abbinato (il TY570, o un pannello col progetto e l'abbinamento eliminati):
1. [ ] **QR dal telefono**: si inquadra il QR accanto al codice, si apre `sws.soligo.net/#pair=…`, login se serve, si
       conferma. Il pannello compare come `…/dev/<nome>`; poi «Connetti» da un progetto e deploy.
2. [ ] **«Abbina un pannello…» dal menu utente** (solo nel cloud): senza progetto aperto, col codice scritto a mano.
3. [ ] **Un utente con due aziende**: la finestra fa scegliere l'azienda. Con un'azienda sola la prende da sé.

**L'aggiornamento sui pannelli lenti** (quadlet 8, `2a461fdf`, rc.17, [piano](archive/2026-11-13-aggiornamento-timeout-avvio.md)).
Sul TC620, come utente `user`:
4. [ ] «Configurazione del servizio» → Aggiorna (quadlet 8). Poi `systemctl --user show sws-runtime -p TimeoutStartUSec`
       dice `10min`.
5. [ ] Togliere il drop-in messo a mano il 12-11: `rm ~/.config/systemd/user/sws-runtime.service.d/avvio-lento.conf`
       e `systemctl --user daemon-reload`. `TimeoutStartUSec` resta `10min`.

**CasaDomotica, punto 3** ([piano](archive/2026-11-10-casadomotica-col-maintainer.md)). Sul TC620, dopo il deploy:
6. [ ] Le pagine **«Luci»** e **«Clima»**: schede a interruttore, piastra in sola lettura con l'icona, termostato con il
       PV (il triangolino sulla traccia e «· PV» accanto al valore). Uguali al web.

**Il pannello di controllo sui TC/WP** ([piano](archive/2026-11-13-pannello-di-controllo.md), fase 4). Sul TC620 o sul WP630:
7. [ ] **Luce**: la slitta della sezione Schermo cambia la luce dal vivo (passa da `net.pixsys.Config1.Display.SetBrightness`).
       Annotare la scala di Pixsys: come si vedono il 5 % e il 100 %. La luce resta dopo un deploy; «come dice il
       progetto» la riporta indietro.
8. [ ] **«Calibra»**: avvia `touch-calibration.service` di Pixsys. Si guarda se prende lo schermo e se, alla fine, il
       viewer torna e il tocco è giusto.
9. [ ] **Touch resistivo** (TY750 o TY770, quando ce n'è uno): calibrazione a cinque croci nella sezione Schermo del
       pannello LVGL, prova «tocca qui», «Salva» e «Rifai». Senza un tocco per 30 s torna la calibrazione di prima.
       Senza la calibrazione di SWS il viewer usa `/usr/local/etc/pointercal` di Pixsys, e il log dice quale ha preso.

**Le verifiche di manutenzione** ([piano](archive/2026-11-10-manutenzione-e-verifiche-rimandate.md), §6-§8):
10. [ ] **Email e Telegram in `es`**: un progetto con un destinatario email e uno Telegram in `es`, un allarme di prova.
        Oggetto e intestazione arrivano in spagnolo.
11. [ ] **La chiave Google** della traduzione automatica: fornitore Google con la chiave, si ricarica la pagina dell'IDE,
        la chiave c'è ancora.
12. [ ] **La CI di GitHub**: pagina Actions del repository, le esecuzioni recenti. Se «Rust lint» è rosso, leggere il log
        e confrontare clippy del job (toolchain 1.94) con quello locale. Se è verde, dirlo in `STATUS.md`.
13. [ ] **Twilio dal vero**, appena l'account è a pagamento (quello di prova manda solo i messaggi predefiniti e
        risponde 572006). Serve un pannello collegato al cloud. Nell'ordine: «Invia SMS di prova» con Account SID e
        token; lo stesso con una chiave API «Standard», riscrivendo una volta il segreto; due reperibili di turno con
        2 minuti di attesa e Voce sullo scatto (squilla il primo, poi il secondo; il tasto 1 riconosce l'allarme, il
        registro dice «telefono: …» e la catena si ferma); il webhook SMS `https://<gateway>/telefono/<pannello>/sms`
        (la risposta «OK» riconosce l'allarme); senza reperibili di turno nessuno viene chiamato, e il log lo dice.

## Collaudo 2.26.0-rc.19 (15-11-2026) — il Tiny TY, la rotazione, le chiavi IA

Il lavoro del 15-11. Le voci confermate dal maintainer il giorno stesso sono in `STATUS.md`; qui quello che resta.

**Sul TY570** (pacchetto dell'rc.19, dal sito: `curl` dalla guida «Installa su dispositivo»):
1. [ ] **Diagnostica su chiavetta**: con una chiavetta FAT32/exFAT appena inserita il pannello aspetta il montaggio e scrive il file; con
       una NTFS dice «usa FAT32 o exFAT»; senza chiavetta dice che non c'è.
2. [ ] **Tastiera**: «?123» e «abc» non rimbalzano (server NTP a mano, Wi-Fi).
3. [ ] **Angoli**: un secondo di attesa prima che compaia l'anello e che inizi il conto.
4. [ ] **Progetto verticale**: Impostazioni progetto → Orientamento → Verticale, deploy, pannello girato di 90° in senso orario:
       pagine dritte, tocco giusto, angoli giusti, pannello di controllo con le schede in alto, immagine di avvio.
5. [ ] **Voce divisa**: gesto spento + pulsante acceso (e viceversa) in Impostazioni progetto → «Schermo e accesso»; e «Il dispositivo può avere un angolo che lo riavvia».
6. [ ] **Elimina progetto e abbinamento**: PIN sbagliato rifiutato, PIN giusto: il runtime riparte senza progetto e col codice di abbinamento.
7. [ ] **UPS** a corrente staccata, **chiavetta Wi-Fi dopo il riavvio**; un collegamento Wi-Fi senza IPv4 mostra l'IPv6 e la riga che lo dice.
**Sul TC620**:
8. [ ] **Rotazione**: progetto verticale → un riavvio e poi dritto; stesso progetto di nuovo → nessun riavvio; di nuovo orizzontale → un riavvio.
**Nel cloud (VPS)**:
9. [ ] **Chiavi IA**: un utente senza chiave di progetto aggiunge la sua in 👤 → Le mie chiavi IA e la chat dell'assistente parte; la toglie e dice «nessuna chiave»; un progetto con chiave sua usa quella
       (la riga «Questo progetto usa…» in Fornitori e chiavi); un secondo utente senza chiave non ne ha.
10. [ ] **Pagina di installazione**: «Installa su dispositivo» → «Tiny TY (pacchetto)» dà i passi, e `curl` + `sha256sum -c` dal sito funzionano.
11. [ ] **«Container»** non compare nel cloud, e il titolo di una scheda porta il nome del menù («Device ›», non «Instance ›»).

## Collaudo 2.26.0-rc.15 (12-11-2026) — la rc.14 è solo un tag, il suo contenuto è qui dentro

Costruita senza collaudo, su richiesta del maintainer («le rc possono permettere questa eccezione»): il collaudo
si fa su questa immagine, e le anomalie diventano la rc successiva. **Sul TC620** dalla rc.13, oppure con un
progetto LVGL. Le foto di confronto della sera sono in `tmp/parita-lvgl/` (solo `ufficio`).

1. [ ] **«Aggiorna ora» e progetto chiuso**: avviare l'aggiornamento dall'IDE nel cloud, chiudere subito il progetto,
       riaprirlo. Il pannello si aggiorna lo stesso, e la scheda dice «in corso» fino all'esito. Nella rc.13
       l'aggiornamento si perdeva. La prova vale dalla rc.14 alla versione dopo, perché la protezione gira sul
       pannello che si aggiorna.
2. [ ] **Testi liberi su LVGL**: un `text` senza riquadro poggia sulla sua `y` come sul web. Su un progetto LVGL
       esistente i testi liberi salgono di circa un corpo, e l'avviso compare fra le Novità prima di aggiornare. → `sws-validator`, v_p6
3. [ ] **Disegno LVGL**: celle colorate senza bordo bianco, valore della kpi chiaro, led spento grigio e non nero,
       gauge con l'arco grigio, campanella con icona e scritta centrate, freccia del selettore lingua, pannello
       ricette leggibile con «Applica» intero (`demo-items-lvgl`, `grid-playground`).
4. [ ] **Bottone con funzione su LVGL**: un bottone con `on_press_fn` la esegue (registro del runtime); una
       funzione che fallisce apre «Comando non eseguito». Questo avviso non si poteva fotografare.
5. [ ] **Finestra con parametri**: la «Finestra pompa» dei gemelli, aperta dal bottone, dice «Pompa P-101» e
       «Dettaglio di P-101», sul web e su LVGL.
6. [ ] **Mini tendenza ferma**: una kpi con valore fermo ha la linea a metà, sui due motori. → `sws-validator`, v_p6
7. [ ] **`zip` 9**: un backup del progetto esportato e reimportato, un report xlsx aperto, un deploy dal cloud di
       un progetto con logica PLC, una pagina di boot caricata.
8. [ ] **Nebulizzatore Sandokan**, se lo si usa: «Accendi» e «Spegni» comandano la presa.
9. [ ] **Comando critico su LVGL**: su un pannello con utenti, un bottone `critical` chiede la password (sbagliata:
       «Comando non eseguito: password errata»); con `require_reason` anche il motivo, che compare nell'audit; un
       momentaneo critico scrive l'impulso. Senza `require_confirm` niente domanda sì/no prima. → `sws-validator`, v_p6
10. [ ] **Disegno LVGL, secondo giro**: griglia con un bordo per cella, `radio` a cerchi, selettore lingua scuro, il
       logo SVG con le scritte, `faceplate_scale`, velo «Dati in ritardo» dentro una finestra aperta.
11. [ ] **Allarmi nella lingua dei contenuti**: «Allarmi» e «Nessun allarme attivo» cambiano col selettore della lingua.
12. [ ] **«Disabilita TLS»**: il pannello riparte davvero in chiaro e ci resta; «Genera certificato» lo riporta in HTTPS
       con la fiducia del browser.
13. [ ] **CasaDomotica (deploy dopo aver aggiornato il runtime)**: la pagina «Tapparelle e finestre» col riepilogo e le
       due finestre per piano, «Apri/Chiudi tutto» (salta le portafinestre aperte), il report settimanale, le regole IA.

## Collaudo 2.26.0-rc.12 (11-11-2026)

Sul WP630 dalla rc.11, dal cloud e via ssh, progetto Montagna. Le voci passate sono spuntate nelle loro sezioni
(«Aggiorna ora» 1 e 3, viewer leggero 2, 3 e 5 web, assistente 2). Le anomalie, da correggere insieme nella rc.13:

1. [ ] **L'assistente non conosce le finestre.** Chiesta una «pagina popup» coi dettagli della cabinovia, ha fatto una
       pagina normale con un `navbutton`, che compare nei pulsanti di navigazione della cornice. Il prodotto ha
       `finestra: {modale, titolo}` sulla pagina e il bottone `open_popup`, ma né `ai/prompt.rs` né `ai/tools.rs` li
       nominano, e `schema_oggetto` non li fa scoprire (il campo è della pagina).
2. [ ] **Viewer web: il pallino di qualità di un testo senza riquadro copre il testo** quando è allineato a destra o al
       centro. `QDot` sta sempre a `x - 10` (`SvgCanvas.tsx`, ramo del testo a una riga), e con `text_anchor: end` `x`
       è la fine del testo. Visto sui valori dei faceplate meteo e cabinovia. → `sws-validator`, v_p6
3. [ ] **L'assistente tratta il testo senza riquadro come un riquadro.** Scrive `x: 150, width: 134, text_anchor: end`
       (voleva il bordo destro a 284) e prende `y` per il bordo alto: senza `text_wrap` il web ignora `width` e `y` è la
       linea di base, quindi i valori finiscono a metà del faceplate e il titolo sopra la temperatura. Il prompt non
       spiega la geometria del testo (stesso tema del piano «parità LVGL», visto dal lato dell'assistente).
4. [ ] **La chat staccata resta su «No project open in the editor» dopo uscita, rientro e riapertura del progetto**,
       col compositore disabilitato, finché non si ricarica la sua finestra. L'editor manda `stato` solo in risposta al
       `ciao` della chat (`App.tsx`), non quando il progetto cambia. C'era già prima; si vede dalla rc.12 perché la chat
       ora sopravvive all'uscita. La conversazione vuota dopo l'uscita invece è voluta (regola di `aiStream.ts`).

## «Aggiorna ora» non parte due volte (10-11-2026)

Fatto a casa il 10-11 (`fix/aggiornamento-in-corso`, squash `80114595`), nella **2.26.0-rc.11**. Si vede per intero solo
da un pannello **già sulla rc.11** che sale alla versione dopo: fra il clic e `in_corso` c'è l'istantanea dei dati
(minuti con lo storico di CasaDomotica), e prima la card tornava «disponibile» con il pulsante attivo.

1. [x] **Confermato dal maintainer l'11-11-2026** sul WP630, rc.11 → rc.12 dal cloud, con Montagna (istantanea 2,8 MB): un solo avvio nel journal, un minuto di fermo, la card «in corso» anche cambiando scheda. Da un pannello sulla rc.11, «Aggiorna ora» verso la rc successiva, con CasaDomotica (storico grande). Durante la
       copia dei dati: cambia pagina e torna, ricarica il viewer, apri l'IDE nel cloud. Ovunque la card dice che
       l'aggiornamento è **in corso** e il pulsante resta spento; nessun secondo aggiornamento parte. Nell'IDE resta
       solo la riga dell'attesa, riletta ogni 15 s, finché il pannello non riparte.
2. [ ] 11-11-2026: non provata — nessun secondo `POST` è arrivato al pannello, quindi il 409 non si è visto; resta per il prossimo salto. Un secondo `POST` dell'aggiornamento mentre il primo è prenotato risponde **409** (si vede nel journal del pannello
       o con `curl`); dopo il riavvio lo stato torna normale e la conferma «Dopo l'aggiornamento» compare come sempre.

**Visto il 10-11-2026 sul WP630, dalla rc.10 alla rc.11 (dall'IDE nel cloud):** istantanea 1,1 MB alle 11:13:57, runtime
nuovo alle 11:14:56, «Aggiornamento completato» alle 11:16:56. Cambiando scheda e tornando, l'IDE diceva «aggiornamento in
corso» (bene); **durante il riavvio** diceva in rosso «Il dispositivo ha risposto 503 Service Unavailable: il pannello
«wp630-ufficio» non è collegato» e «Configurazione del servizio: non applicabile» — formalmente vero, ma allarma il
cliente (parole del maintainer). Corretto sul ramo `fix/collaudo-rc11`: per dieci minuti dal clic l'IDE dice «si sta
riavviando» in giallo e rilegge ogni 15 s; da collaudare al salto rc.11 → rc.12 (voce 3).

3. [x] **Confermato dal maintainer l'11-11-2026** (WP630, rc.11 → rc.12): scritta gialla «si sta riavviando», «Pannello non raggiungibile», niente righe rosse, esito al ritorno. Dal cloud, aggiornando un pannello sulla rc.11 alla rc.12: durante il riavvio, riaprendo Connessione, la sezione
       «Aggiornamento del runtime» dice in giallo «Il pannello si sta riavviando per l'aggiornamento…» e «Configurazione
       del servizio» dice «Pannello non raggiungibile»; niente righe rosse. Al ritorno del pannello compare l'esito.

## Il viewer leggero (09-11-2026)

Rami A e B del piano `docs/archive/2026-11-09-viewer-leggero.md` (§10): `fix/mini-tendenze-leggere` e, annidato sopra,
`fix/ridisegno-mirato`, con le correzioni delle revisioni del 09-11. Vanno nella 2.26.0-rc.10 insieme all'occhio sulle
password: le voci del pannello vogliono quell'immagine. Il WP630 si aggiorna dal viewer e tiene Montagna a 10 Hz come
prova di carico (il template ora è a 1 Hz).

**Montagna sul WP630, viewer web** (progetto ancora a 10 Hz)
1. [ ] 11-11-2026 (rc.12): i 30 minuti fatti, CPU piatta (voce 2); il login con «Marcia» e il confronto dei valori con l'IDE non riportati. 30 minuti sulla pagina iniziale di Montagna. Il login si apre subito. I valori sono freschi: si confrontano con
       l'IDE. Le mini tendenze scorrono anche a valore fermo.
2. [x] **Confermato l'11-11-2026** (rc.12, WP630, Montagna a 10 Hz, 11:16–11:46, un campione al minuto): renderer 4-5 %, processo GPU 1 %, runtime 12-13 % di un core, piatti dal primo all'ultimo minuto (il 10-11 renderer ~93 % e GPU ~100 %). Misure in `tmp/test-changes/2026-11-11/` su theobroma. CPU del renderer con `top` (prima si chiede l'accesso SSH). Resta piatta fra il minuto 5 e il minuto 30. La base
       era il 96%.
3. [x] **Confermato l'11-11-2026** (rc.12): zero «lagged» nei 35 minuti. Journal del runtime: non c'è «ws/tags subscriber lagged». Se c'è, si apre il passo facoltativo del §8 del piano.
4. [x] IDE 8460, Montagna in modifica: le kpi mostrano **Confermato dal maintainer il 10-11-2026** (rc.11).  mini tendenza e variazione.

**I segnali decisi il 09-11**
5. [ ] 11-11-2026 (rc.12, WP630): **passa sul viewer web**, confermato dal maintainer — fascia gialla col contatore e oggetti grigi a runtime fermo, spariti al ritorno; ricaricando a runtime fermo (renderer chiuso, «Reload» sulla pagina di Chromium) «The panel is restarting…» e la pagina torna da sola. Resta il viewer LVGL (il WP630 non lo ha): sul TC620. Dati in ritardo, **socket giù**: si ferma il runtime per 10 s (sul pannello serve SSH: chiederlo prima). Il socket
       si chiude. Dopo 5 s compaiono la fascia «Dati in ritardo di N s» e gli oggetti grigi, e il numero sale di 1 al
       secondo. Al riavvio del runtime spariscono. Sul viewer web e sul viewer LVGL. *Non* staccando la rete: il socket
       resta aperto per minuti, nessuno dei due motori ha un battito, e un socket vivo e muto vale come impianto fermo
       (il battito è nel seme `docs/plans/semi/2026-11-10-viewer-prestazioni-e-protocollo.md`).
       10-11-2026: non passa — durante lo stop il viewer ha mostrato "No active project"; corretto in
       `fix/viewer-runtime-fermo`, da ricollaudare sulla rc.12. Da guardare anche: al ritorno la fascia sparisce entro
       ~3 s dal riavvio (prima restava fino al giro del socket, fino a 16 s dopo); ricaricando la pagina (F5 o
       `systemctl --user stop sws-runtime` e poi aprire `https://127.0.0.1:7443`) col runtime fermo compare «Il
       pannello si sta riavviando, riprovo…» e la pagina arriva da sola. Sul LVGL: riavviando il viewer col runtime
       fermo compare la stessa frase, e il viewer riparte da sé quando il runtime risponde.
6. [ ] Dati in ritardo, **aspetto** sul LVGL: `--ritardo-di-prova 8`. La fascia sta in alto, sopra la card
       dell'aggiornamento e sotto la schermata d'accesso; gli oggetti sono grigi.
7. [ ] Dati in ritardo, **età vera**, sul banco (`tmp/viewer-leggero/banco`, solo su theobroma): con una SPA ricostruita
       dopo la revisione e la copia a 10 Hz a ×6, la fascia non compare mai (le tre corse del 09-11 col ramo A: mai
       comparsa). Il §10 chiede anche che compaia con la SPA di base: non si può fare così, perché `www-base` (rc.9) la
       fascia non ce l'ha.
8. [ ] Login lento, viewer web: dopo 10 s il pulsante dice «Il pannello risponde lentamente…»; a 60 s compare «Nessuna
       risposta, riprova» e il pulsante torna attivo. Si vede solo con un pannello lento. Sull'IDE lo stesso testo dice
       «Il server risponde lentamente…». Sul LVGL le stesse attese sono la voce 14.
9. [ ] «Aggiorna ora» dal viewer, web e LVGL, aggiornando il WP630 alla rc.11: dal tocco fino alla partenza si legge
       «Aggiornamento in avvio…», anche quando in mezzo chiede l'accesso. Con un aggiornamento già in corso il pulsante
       è spento. Sul LVGL, dopo l'accesso chiesto per aggiornare, la card non torna con «Aggiorna ora» attivo.
10. [ ] LVGL: Montagna sul viewer LVGL per 30 minuti. CPU del viewer **e del runtime** piatte (fino alla revisione la
        mini tendenza LVGL chiedeva l'ora intera ogni 2 s, e il costo cadeva sul runtime). Le mini tendenze scorrono a
        valore fermo e tengono i picchi; linea ed etichetta stanno nel riquadro (i margini ora sono di 2 px come sul
        web, e su uno schermo non li ha ancora guardati nessuno). → `sws-validator`, v_p6

**Ramo B, il ridisegno mirato e il filtro di pagina** (viewer web sul WP630; dove serve un faceplate o un tubo si usa
`demo-items-web`, perché CasaDomotica non ne ha)
11. [ ] Popup di un faceplate (bottone `open_faceplate`) e pagina-finestra con lo sfondo da variabile: i valori dentro
        al popup e alla finestra si muovono, e lo sfondo segue il suo tag. Anche dopo un cambio di pagina e ritorno, e
        dopo una riconnessione del socket (runtime riavviato: SSH da chiedere prima). → `sws-validator`, v_p6 (in parte)
12. [ ] Il tubo segue la pompa (`demo-items-web`, il tubo agganciato all'oggetto che si muove). Toggle con conferma,
        incremento e checkbox partono dal valore attuale e scrivono quello giusto. Il badge ⌛ dello stale compare quando
        il tag sta fermo oltre `stale_after_s`, e non compare finché il tag si rinfresca. → `sws-validator`, v_p6
13. [ ] IDE 8460 su CasaDomotica: il trascinamento è fluido, il pannello proprietà non è in ritardo, nessun valore resta
        fermo (in modifica i valori sono vivi). Su `demo-items-web`, trascinando un oggetto, griglie e faceplate non
        scattano.
14. [ ] LVGL, login lento: dopo «Accedi», entro 10 s la card dice che il pannello è lento; a 60 s compare «Nessuna
        risposta, riprova» e «Accedi» torna premibile. «Annulla» a metà attesa: una risposta arrivata dopo non fa
        entrare, e un toggle premuto subito dopo scrive subito, senza aspettare il login abbandonato. Si vede solo con un
        pannello lento, oppure congelando il runtime per qualche secondo (`kill -STOP`, poi `kill -CONT`; SSH da
        chiedere prima): un runtime fermo del tutto rifiuta la connessione, e quello non è il caso lento.

## L'occhio sulle password (09-11-2026)

> **Piano approvato dal maintainer il 10-11-2026**, dopo la prova sul WP630. Le voci qui sotto restano come controlli da fare
> quando capita (IDE, console, LVGL); non tengono aperto niente.

Piano `docs/archive/2026-11-09-occhio-sulle-password.md`, ramo `feat/occhio-password` annidato su `fix/ridisegno-mirato`,
con le correzioni delle due revisioni del 09-11. Va nella 2.26.0-rc.10 insieme al viewer leggero: le voci del pannello
vogliono quell'immagine. Regola unica su tutti gli ambienti: la password parte nascosta, l'occhio la mostra, un secondo
tocco la nasconde, chiusa la finestra riparte nascosta. L'icona è la stessa su web e LVGL: aperta quando la password è
nascosta («toccami per vederla»), barrata quando si legge.

**IDE 8460**
1. [x] Login: l'occhio a destra dentro il campo **Confermato dal maintainer il 10-11-2026** (rc.11). , parte nascosta, un clic mostra e uno nasconde, il fuoco resta nel campo
       e Invio entra ancora. Un login sbagliato lascia la password nascosta anche se era in chiaro.
2. [ ] Cambio password (tre campi) e Registrazione: occhi indipendenti, mostrarne uno non mostra gli altri; il testo si
       ferma prima dell'occhio.
3. [ ] Configurazione → Utenti: la password iniziale del nuovo utente in chiaro, poi «Crea»: il campo si svuota e torna
       nascosto, e la password del prossimo utente parte nascosta. La password per riga nel reset ha l'occhio anche sui
       campi bassi (sporge sopra e sotto, senza fondo).
4. [x] Configurazione → Istanza → Device → Connessione, e Dispositivi: l'occhio **Confermato dal maintainer il 10-11-2026** (rc.11).  c'è anche sui campi a larghezza fissa
       (150-160 px) e il campo non esce più largo dei vicini. Notifiche → Twilio: «Auth token» salvato e mascherato dal
       server ha l'occhio spento; scrivendo un token nuovo si accende.

**Viewer web sul pannello (TC620/WP630, touch e tastiera a schermo)**
5. [x] **Confermato dal maintainer il 10-11-2026 sul WP630 (rc.11)**, col login chiesto dal pulsante «Marcia» di Montagna: l'occhio mostra la password. Login per l'aggiornamento: l'occhio è da dito (40×40), il tocco mostra la password senza chiudere la tastiera a
       schermo, Invio dalla tastiera entra. Dopo l'invio la password torna nascosta.
6. [ ] Password di un comando critico su CasaDomotica (`chiedi({ password: true })`): la stessa cosa nella Finestra di
       avviso; la volta dopo riparte nascosta. → `sws-validator`, v_p6

**LVGL sul pannello**
7. [ ] Login LVGL: l'occhio a destra nel campo password, stessa icona e stesso grigio del web, un fondo scuro mentre il
       dito preme; il tocco mostra il testo in chiaro, un secondo lo nasconde; «Annulla» e un login riuscito la rimettono
       nascosta, alla prossima apertura parte nascosta. Aprire e chiudere il login dieci volte non fa crescere la
       memoria del viewer (dalla revisione i raster dell'occhio sono condivisi).
8. [x] Tastiera LVGL in modalità password: oggi nessuna schermata la apre con `password = true`, quindi l'occhio della
       tastiera dal pannello non si vede. **Deciso dal maintainer il 10-11-2026: si tiene, pronto** per il primo campo password
       LVGL (es. i comandi critici, piano della parità). Niente da collaudare.

## La serie L0 → F2 → F3 (05-11-2026) — la sandbox Python e la Finestra di avviso dappertutto

In `main` dal 06-11-2026 (2.26.0-rc.2). *(08-11: il piano della Finestra di avviso è archiviato; restano qui L0.1 e L0.3
sul pannello, F2.4–5 sul WP630 e il residuo della 15.)*
L0 cambia il runtime e F3 il viewer: le voci del pannello vogliono l'immagine nuova. Le voci IDE si provano sull'IDE
locale (8460) o sul VPS dopo il rilascio.

**L0 — la sandbox Python** (su un pannello, in un progetto di prova: `grid-playground` non ha più funzioni)
1. [ ] Uno script globale con `print('ciao')` e un `for i in range(3): tot += i`: gira senza `NameError`, e nel
       registro del runtime compare la riga `print` col nome dello script e il testo. **Passata sull'IDE 8460 il
       06-11-2026**; resta da provare sul pannello.
2. [x] Una funzione con un parametro col predefinito (`chi`, predefinito `operatore`) chiamata da un bottone senza
       argomenti: usa il predefinito. «Prova» della funzione mostra il testo dei `print`. **Passata il 07-11-2026 sul
       TC620** (rc.2, CasaDomotica): «ciao operatore» e «ciao Mauro», righe `print` nel registro del pannello. Il log
       non arrivava all'IDE del cloud: difetto del canale, corretto nella rc.3 (banco `r3-log`).
3. [ ] `min`, `max`, `sum`, `sorted`, `enumerate` in uno script: girano sul pannello. **Passata sull'IDE 8460 il
       06-11-2026** (`ciao 3 1 3 3 [1, 2] [(0, 'a'), (1, 'b')]` nel registro); resta da provare sul pannello.

**F2 — deploy ed editor** (IDE; il deploy vuole un pannello raggiungibile)
4. [ ] Deploy verso un pannello con un altro progetto: la conferma «cancella dal pannello…» è una finestra rossa con
       Annulla predefinito; Annulla non tocca niente, Conferma procede. Lo stesso da Connessione e da Dispositivi.
5. [ ] «Utenti e segreti» in testata: la conferma, e poi (progetto senza utenti) «Questo progetto non ha utenti».
6. [x] Eliminare una pagina, una cornice, un faceplate usato, una planimetria; separare un gruppo; «Ruolo minimo» sotto
       la soglia della variabile (la tendina torna com'era se si annulla). Confermato il 06-11-2026 sull'8460.
7. [x] Un testo tradotto usato in due punti, cambiato in uno: «Cambia solo qui» / «Cambia dappertutto»; **Esc o
       Annulla lascia il testo com'era** (prima cambiava dappertutto). Esc nel campo butta quello che si è scritto.
       **Non passata il 06-11-2026**: confermando il campo con Invio la domanda si apriva e si richiudeva da sola
       (il `keypress` dello stesso Invio premeva Annulla, il predefinito di `scegli`). Corretto in
       `FinestraAvviso.tsx` (il fuoco va al predefinito solo quando Invio si alza) e provato col browser
       sull'IDE di prova, anche dentro un faceplate. **Riprovata e passata il 06-11-2026 sera.**
8. [x] Storico: «Carica database» chiede prima e poi apre il selettore di file — **in Chrome e in Firefox**.
       Confermato il 06-11-2026 sull'8460.

**F3 — viewer, console, finestre** (viewer sul pannello, kiosk WebKit: WP630 o TC620)
9. [x] Un bottone con `require_confirm`: la finestra con Annulla/Conferma nella lingua dei contenuti; Annulla non scrive.
10. [x] Un comando `critical`: la password in una finestra (campo nascosto), sbagliata dà errore e non scrive; con
       `require_reason` il motivo vuoto tiene aperta la finestra. **07-11 (rc.2): «403 forbidden»** — premuto prima
       di fare l'accesso, e il viewer mandava la scrittura senza credenziali. Nella rc.3 dice di accedere (`r3-critico`). **Passata l'08-11-2026 sul TC620** (rc.4/rc.5).
11. [x] Un bottone momentaneo con `require_confirm`: non chiede più niente e si tiene premuto. **07-11 (rc.2) non
       passa sul touch del TC620**: la pressione lunga non mandava niente (solo eventi del mouse). Rc.3: eventi pointer
       (`r3-momentaneo`). **Passata l'08-11-2026 sul TC620** (`r4-momentaneo`).
12. [x] Un toggle con conferma: scrive l'inverso del valore **al momento della conferma**.
13. [x] Allarmi: «Conferma» con motivo obbligatorio, «Conferma tutti», «Metti a tacere». **07-11 (rc.2)**: la conferma
       col motivo passa; «Conferma tutti» e «Metti a tacere» non c'erano nella modalità elenco. Rc.3 (`r3-allarmi`). **Passata l'08-11-2026 sul TC620**.
14. [x] Uno slider con `require_confirm`: una domanda sola al rilascio, e il cursore resta dove l'ha lasciato.
15. [ ] IDE. **Già passati il 05-11-2026 sull'8460**: chiudere il progetto con modifiche non salvate (Salva e chiudi /
       Chiudi senza salvare / Annulla) e la console (abbandonare le modifiche in Aziende e Persone); **il 06-11**
       «Crea variabile», «Rinomina tag» (da Progetto → Variabili, «Tags» con l'IDE in inglese) e «Cambia risoluzione».
       Restano: il pull dal dispositivo nella finestra nuova, sessione scaduta, chiusura dell'account: stessa cornice,
       Esc, Tab che resta dentro.
16. [x] L'avviso di aggiornamento sul pannello (versione nuova, conferma dopo l'aggiornamento) con il login per Admin
       che gli si apre sopra: si scrive nel login. **Passata il 07-11-2026 sul TC620** (2.25.1 → rc.2 dal viewer). Dall'IDE
       del cloud falliva dopo 60 s (l'istantanea dei dati): corretto nella rc.3 (`r3-agg`). **Dall'IDE del cloud passata l'08-11-2026** (rc.4 → rc.5, `r5-agg`).

## La 2.25.1 (05-11-2026) — anomalie del collaudo 2.25.0, regole dei template, lucchetto

Sul WP630 (`pixsys@wp630-a-p3-07a077.local`, canale `rc-arm64`) e su `sws.soligo.net`. Le correzioni trovate
collaudando stanno sul ramo `fix/collaudo-2-25-1` e vanno nella **2.25.2**; le voci 4–8 sono state provate il 05-11
con la SPA del ramo copiata nel container del pannello (prova sola, sparisce col container), quindi vanno ricontrollate
sull'immagine 2.25.2.

1. [ ] **Chat e registro in una finestra, nel cloud** (C0): sulla 2.25.1 danno **HTTP 401** — il gateway serviva in
       chiaro solo la radice del progetto. Corretto sul ramo (`guscio_di`, prova `prove_finestre_staccate`): da
       ricontrollare sulla 2.25.2 sul VPS.
2. [x] **Le scelte di pagina mostrano il nome** e non `{{t0001}}` (C0) — confermato dal maintainer il 05-11-2026.
3. [x] **«Montagna» sul WP630 non rallenta** (C0) — «va molto meglio», 05-11-2026; misurato: a riposo Chromium sotto
       lo 0,5% di un core (prima ~1,2 core).
4. [x] **Lo slider del lago non cambia pagina** trascinandolo — confermato il 05-11 (SPA del ramo).
5. [x] **Niente riquadro semitrasparente al tocco** — confermato il 05-11 (SPA del ramo).
6. [x] **La foto non lampeggia** passando da giorno a notte — confermato il 05-11 (SPA del ramo).
7. [x] **Il pallino segue il dito** fino in fondo — confermato il 05-11 (SPA del ramo): prima si muoveva di pochi pixel
       e perdeva il dito.
8. [x] **La dissolvenza segue lo slider senza scatti** — «ora funziona benissimo tutto», 05-11 (SPA del ramo).
10. [ ] **Il lucchetto** (T1): `homeassistant-pro` senza accesso, pagina Sicurezza — «🔒 Operator» sul cancelletto,
        «🔒 Supervisor» sulla tapparella del garage, sul web e sul pannello; da Operator il primo sparisce. → `sws-validator`, v_p6
11. [x] **Niente allarmi falsi all'avvio** (T1) (il 05-11-2026 il maintainer accetta il test unitario al posto della prova a mano): `homeassistant-pro` non dà «Soggiorno troppo freddo: 0.0 °C».
12. [x] **I template con la cornice** (T1 e T2): titolo, ora e navigazione su ogni pagina, comandi senza accedere, il
        titolo tradotto cambiando lingua; `tc620-sistema` con data e ora. Confermato il 06-11-2026.
13. [x] (05-11-2026, IDE 8460) **Faceplate**: in `tc620-sistema` il faceplate di un'interfaccia propone `tc620.ethernet0`; `motor_basic` e
        `tank_level` mostrano «1450 rpm» e «62.5 %».
14. [ ] **L'assistente e i nomi tradotti** (T2): trova una pagina dal nome tradotto, e il riepilogo non mostra `{{t0069}}`.

---

## A-bis. La fiducia del browser del pannello (26-10-2026)

**Ha sostituito la proposta col certificato del dispositivo**, che era qui e non si collauda più:
quella strada è stata ritirata il 26-10, perché chi sviluppa PixsysOS ha detto che la chiave su
cui si reggeva è già un errore e potrebbe sparire. Il punto 4 di allora — «nel cloud la proposta
non compare mai» — è passato: oggi non compare da nessuna parte, perché non esiste più.

Serve un pannello Pixsys, **aggiornato all'immagine nuova** (l'installatore è cambiato, quindi
va rifatta anche la configurazione del servizio).

1. [ ] Dopo l'aggiornamento, sul pannello: `cat /data/user/sws/config/fiducia-browser` deve
       esistere, e `systemctl --user status sws-fiducia.path` deve essere attivo.
2. [ ] **Su un pannello che era in chiaro**: dopo il riavvio deve trovarsi in **HTTPS da solo**,
       e lo schermo deve mostrare il sinottico **senza** «La connessione non è privata».
3. [ ] Sicurezza → Certificati, colonna del pannello: la card dice che il browser si fida. Non
       deve esserci nessuna proposta da accettare né nessun comando da copiare.
4. [ ] **Il guardiano segue il cambio**: con il TLS acceso «Genera» non c'è (compare solo a TLS spento), quindi la
       prova si fa con **«Disabilita TLS»**, che di fatto rigenera il certificato (punto 5). Atteso: il pannello resta
       in HTTPS con un'impronta nuova, l'IDE chiede di dimenticare quella vecchia in Connessione,
       `fiducia-browser.sh <config> --verifica` elenca ancora «SWS pannello» e lo schermo resta senza avvisi. Se
       compare l'avviso e `--verifica` non elenca il certificato, il `PathChanged` di `sws-fiducia.path` si è perso fra
       cancellazione e ricreazione (meno di un secondo). *(Corretto il 05-11-2026.)*
5. [ ] **Rimuovi** il certificato: oggi il pannello **non** torna in chiaro — col marcatore `fiducia-browser` il
       runtime ne genera subito uno nuovo. Difetto noto (05-11-2026, nel piano `docs/archive/2026-11-10-manutenzione-e-verifiche-rimandate.md`): si riprova quando è corretto.
6. [ ] **Non misurato, da misurare qui**: dopo un cambio di certificato basta riavviare il solo
       kiosk, o serve tutto il pannello? Nella prova del 26-10 si era riavviato tutto.
7. [ ] Su un dispositivo **senza `certutil`** (o fingendolo): l'installatore deve dirlo, il
       pannello resta in chiaro, e la card deve spiegare perché invece di tacere.

**Da ripulire sui pannelli di prova**: il TC620 ha ancora la copia della chiave del dispositivo
fatta il 24-10. Va tolta — era un'eccezione a una strada che non esiste più.

## A-ter. Il configuratore dei moduli (25-10-2026) — l'MCM260X-5AD sul TC620

1. [ ] Il dispositivo 5AD del progetto di prova, card del dispositivo: la sezione «Configurazione del modulo» mostra i
       quattro tipi di sonda, l'unità, le due uscite e la compatibilità — **non** indirizzo, baud, parità.
2. [ ] Fissare AI1 = 12 (PTC1K), AI2-AI4 = 11 (NTC10K) come al collaudo del 04-10; salvare. Nel log del pannello:
       «setup del modulo — … da X a Y» solo per quelli diversi, poi «setup del modulo applicato».
3. [ ] Spegnere e riaccendere il pannello: al ricollegamento il log **non** riscrive niente (tutti uguali).
4. [ ] Cambiare a mano un parametro sul modulo (script Modbus o software Pixsys), riavviare il runtime: torna al
       valore del progetto. Gli AI leggono i valori giusti.

## A-sexies. Il tunnel: vivo, spento o perso (26-10-2026)

1. [ ] Console → Pannelli con il TC620 collegato: pallino verde. `sudo systemctl --user stop sws-runtime` sul
       pannello (o spegnerlo dal pulsante): il pallino diventa **giallo** con l'ora, e il log del gateway dice
       «spegnimento annunciato».
2. [ ] Staccare il cavo di rete del pannello (half-open): entro circa un minuto e mezzo il log del gateway dice
       «tunnel muto» e il pallino diventa grigio.
3. [ ] «Sposta azienda» su un pannello collegato: si ricollega da sé in pochi secondi.

## A-septies. Chi sta dall'altra parte: la disponibilità delle sorgenti (29-10-2026)

Piano `docs/archive/2026-10-28-chi-sta-dall-altra-parte.md`. Nasce dal Zigbee2MQTT di casa spento per trenta ore senza
che niente lo dicesse. **Si fa dopo che il cloud gira la versione che contiene la funzione**: un runtime più vecchio
ignora `disponibilita:` e la cancella al primo salvataggio, senza avvisare.

**Nell'IDE, subito** (basta l'8460 sul ramo, progetto `casa-locale`, che punta a un broker che non esiste):

1. [x] *(08-11-2026, dal vivo su CasaDomotica: vedi la nota sotto la 10.)* Configurazione → Protocolli → una card MQTT, **chiusa**: la testata dice «non risponde dalle HH:MM» col
       pallino rosso, e il motivo nel suggerimento. Aperta: la sezione **DISPONIBILITÀ** sta fra Autenticazione e
       Mappatura, con lo stato a destra del titolo e il pulsante «⚠ Crea l'allarme di disponibilità». Sotto la
       card non c'è più nessuna riga.
2. [x] (29-10-2026) Sezione **DISPONIBILITÀ** → «Chi dice se è vivo» → Zigbee2MQTT: si compilano topic, campo e valore. Salvare: in
       Variabili compare il tag `<sorgente>.disponibile`.
3. [x] (29-10-2026) «⚠ Crea l'allarme di disponibilità», dentro la sezione: la scheda Allarmi si apre con l'allarme in bozza
       (`bool_false`, 60 s, Warning, il nome della sorgente nel messaggio). Salvare. Tornando alla card, al posto
       del pulsante c'è «Vai all'allarme».
4. [ ] «Personalizzato…» con un topic e **senza** valore «vivo»: la validazione avvisa.

**Dal vivo, con CasaDomotica e il Zigbee2MQTT di casa:**

5. [ ] Su ogni sorgente `mqtt-*` che parla con Zigbee2MQTT: la preimpostazione Zigbee2MQTT. Lo stato dice
       «risponde».
6. [ ] Allarme di disponibilità creato dal pulsante, e Telegram acceso per il suo scatto nella tabella eventi.
7. [ ] **Fermare Zigbee2MQTT**: entro un minuto e qualche secondo arriva il messaggio Telegram; i tag della sorgente
       nel sinottico sono non aggiornati (stale); un allarme di soglia su uno di quei tag **non** scatta.
8. [ ] *(08-11-2026: provato col singolo dispositivo, non con Zigbee2MQTT fermo — riattaccata la presa le variabili sono
       tornate buone subito, perché Z2M ripubblica lo stato al ritorno; il caso «Z2M riavviato» resta.)* Riavviare Zigbee2MQTT: la disponibilità torna vera, ma i tag restano `Bad` finché ognuno non riceve un valore
       vero — premere un interruttore e vederlo tornare buono.
9. [ ] Con Zigbee2MQTT fermo, premere un pulsante del sinottico: il comando **parte lo stesso** (si vede nel log
       del runtime). È voluto: un falso «morto» non deve bloccare i comandi.

**Le altre sorgenti** (basta una):

10. [ ] Una sorgente Modbus o S7 verso un dispositivo vero: staccarlo → `<sorgente>.disponibile` falso e tag `Bad`;
        riattaccarlo → vero, e i tag tornano buoni alla prima lettura.

*(08-11-2026, col maintainer, TC620 con CasaDomotica dall'IDE nel cloud 2.26.0-rc.6 — la variante **per dispositivo**,
non prevista dalla lista: `mqtt-sandokan` con disponibilità «Personalizzato…» sul topic
`zigbee2mqtt/presa.sandokan/availability`, campo `state`, vivo `online`. In Zigbee2MQTT è stata abilitata la
disponibilità (era spenta; timeout attivo 2 min). Presa staccata: `offline` sul broker alle 18:49:56, la card dice
«not responding since 06:49 PM» col motivo letto dal topic, pallino rosso nell'albero, allarme di disponibilità
scattato, `sandokan.*` Bad. Riattaccata: `online` alle 18:55:05, tutto verde e Good. La 10 su Modbus/S7 resta.)*

*(09-11-2026, TC620 con la 2.26.0-rc.9 — la **sorgente unica** `mqtt-casa` con 29 dispositivi: staccata
`presa.Laboratorio`, pallino rosso solo su di lei, `plug_lab.*` Bad e il resto Good; l'allarme «non risponde da un
minuto» compare un minuto dopo l'offline e rientra riattaccandola. La sera dell'08-11, con la rc.8, l'allarme non
scattava: difetto del ritardo degli allarmi, corretto in `ce5c6b91`. Passato.)*

## A-undecies. Lo schermo del pannello dal cloud — validato

**Validato dal maintainer il 29-10-2026 sera**, sulla 2.23.7 («funziona perfettamente lo schermo remoto»); piano in
`docs/archive/2026-10-29-schermo-remoto.md`. Le sette voci di traccia sono tolte il 05-11-2026 (sono nella storia git).
L'unica che varrebbe ancora la pena di fare è di sicurezza: un utente di un'altra azienda, con l'indirizzo
`/schermo/<pannello>/` copiato, non entra (serve un secondo account in un'altra azienda).

## A-terdecies. L'impianto lo tocca il pannello, anche dal cloud (25-10-2026)

Piano `docs/archive/2026-10-25-impianto-dal-dispositivo.md`, uscito nella 2.21.0 e archiviato il 30-10-2026. La gamba
«nel cloud le sorgenti non partono» è già provata (28-10, dai thread del container); restano due minuti all'IDE.
Serve un progetto nel cloud con un **pannello collegato** (CasaDomotica e il TC620 del garage).

1. [ ] Dal cloud, una sorgente MQTT → **Sfoglia broker**: trova i topic, passando dal pannello (prima: 0 topic).
2. [ ] Nell'editor nel cloud i valori dei tag si muovono: arrivano dal pannello collegato, non da sorgenti
       avviate nel container.

## B. Lo schema `http`/`https` non è più scritto a mano

Quattro punti che prima non rileggevano il certificato. **Nessuno cambia il comportamento di un
pannello in chiaro**: se il TLS è spento, tutto deve funzionare esattamente come prima.

5. [ ] **Pannello in chiaro, com'è adesso**: installare/aggiornare e verificare che l'installer
       stampi `viewer : http://…:7443` e `IDE : http://…:7444`, che il browser parta, e che il
       codice di abbinamento compaia nel riquadro.
6. [ ] **Pannello con TLS acceso**: rilanciare `install-container.sh` e verificare che adesso
       stampi `https://`, che punti il browser su `https://127.0.0.1:7443` e che il codice di
       abbinamento lo legga lo stesso (prima due sonde su tre erano mute).
7. [x] **Pannello LVGL con TLS acceso e quadlet vecchio** (lo schermo LVGL col sinottico, collaudo del 06-11-2026): il viewer deve ripartire lo stesso. Nel
       log (`journalctl --user -u sws-lvgl-viewer`) deve comparire
       `[base-url] http://… non risponde, https://… sì: uso quello` e lo schermo deve mostrare il
       sinottico. Se resta nero, il ripiego di schema non ha funzionato.

---

## C. Il certificato: nome vero, e governo da remoto

8. [x] *(Misurato il 05-11-2026 sul WP630: `CN = wp630-a-p3-07a077, O = SWS`, SAN `localhost`, il nome, il nome
       `.local`, `127.0.0.1` e l'IP.)* **Rigenerare** il certificato sul pannello e guardarne il soggetto:
       `openssl s_client -connect <pannello>:7443 </dev/null 2>/dev/null | openssl x509 -noout -subject -ext subjectAltName`
       Deve dire `CN = <nome del pannello>` (non più `rcgen self signed cert`) e i SAN devono
       contenere `localhost`, `<nome>` e `<nome>.local` oltre agli IP.
9. [x] **La card «Certificato TLS» con un pannello connesso** (Configurazione → Istanza → Device):
       in testa deve dire «Dispositivo connesso — `<host:porta>`», non «Questa istanza», e deve
       mostrare le tre righe gialle (riavvio, impronta che cambia, schema che cambia).
       **Prima questa card governava il PC su cui gira l'IDE.** Confermato il 06-11-2026.
10. [ ] Premere «Genera certificato self-signed» **da lì**: deve agire sul **pannello**. Il PC
       dell'IDE non deve cambiare stato TLS.
11. [ ] Dopo il punto 10, riconnettersi: deve comparire l'errore «certificato cambiato» e il
       pulsante **«Dimentica certificato»** — e dopo averlo premuto la connessione deve riuscire.
       (Il «dimentica» non è e non deve essere automatico.)

## D. L'impronta mostrata al collegamento

12. [ ] **Primo collegamento** a un pannello mai visto (o dopo «dimentica»): sotto lo stato di
        Connessione deve comparire **Impronta del certificato** con il valore, e la riga gialla
        «Memorizzata adesso, al primo contatto…».
13. [ ] **Secondo collegamento** allo stesso pannello: la stessa impronta, ma la riga grigia «Già
        memorizzata da un collegamento precedente».
14. [ ] **Collegamento in `http://`**: **nessuna** riga dell'impronta. Se compare, è un difetto:
        non c'è nessuna identità da verificare.
15. [x] *(Misurato il 05-11-2026: l'impronta memorizzata dall'IDE 8460 per il WP630 è quella servita sulla 7443 e
        sulla 7444.)* Confrontare l'impronta con quella che il pannello dice di sé —
        `openssl x509 -in /data/user/sws/config/tls.crt -noout -fingerprint -sha256`. Devono
        coincidere. *(È la cosa che rende utile tutta la funzione: se non coincidono, il confronto
        che l'IDE propone è teatro.)*

---

## G. OPC-UA — strutture, dai due lati

Si può fare sul PC, senza pannello.

24. [ ] **Il nostro server**: un progetto con un tag **composito** (istanza di un tipo). Nel
        browse di un client terzo (UaExpert, o il nostro) la radice deve essere una **variabile**
        con un `DataType` struttura (dalla 4d, 23-10-2026: prima era una cartella), con un nodo
        figlio per foglia che ha l'identificatore del percorso (`motore1.velocita`). UaExpert deve
        mostrare il valore della radice coi suoi campi, non un `ExtensionObject` illeggibile.
25. [ ] I valori dei nodi figli devono **aggiornarsi** (il `TagDb` trasmette la radice: senza
        l'espansione in foglie resterebbero fermi per sempre).
26. [ ] Scrivere su un nodo figlio da un client terzo: deve arrivare sulla foglia giusta, con la
        scala applicata.
27. [ ] **Il nostro client** contro un server con strutture: scrivere su una foglia deve usare il
        **nodo figlio**. Se il server i figli non li espone, il rifiuto deve dire **perché**, non
        «non ancora supportata».
28. [ ] **Trust store**: aggiungere una sorgente OPC-UA nuova, collegarsi a un server mai visto.
        La tabella del trust store non deve più essere vuota, «Fidati» deve spostare davvero il
        certificato, «Elimina» non deve rispondere 404.
29. [ ] Una sorgente OPC-UA **vecchia** (che non dichiara la policy) deve continuare a collegarsi
        **come prima**. Se si stacca, la regola di compatibilità non ha funzionato ed è un difetto
        grave: sarebbe un aggiornamento che stacca impianti funzionanti.
30. [ ] **Il nostro client contro un server di terzi con strutture** (4d, passi 10-12, 25-10-2026):
        una sorgente OPC-UA con un tag composito mappato su un nodo struttura di un altro server
        (`node-opcua-server-example` ne ha). Le foglie del tag devono avere i valori del server,
        con qualità buona, e seguirne i cambi. Se restano `Bad`, nel log della sorgente c'è
        «albero dei tipi non costruito» col motivo — oppure il tipo è una union (non si legge, ed
        è dichiarato) o è annidato (fuori portata, dichiarato).

---

## G-ter. I tag compositi nell'editor (Fase 2 del piano dei tag, mai collaudata a schermo)

Si fa sul PC, nell'IDE.

31. [x] Configurazione → Variabili → **Tipi**: creare un tipo `Motore` con due membri, poi un tag
        istanza di `Motore`. Nell'albero il tag deve mostrare le foglie (`motore1.velocita`…).
        **Passa** (26-10-2026).
32. [x] Un oggetto del sinottico legato a una **foglia** (`motore1.velocita`): il completamento del
        percorso deve proporla, e il valore deve arrivare. **Passa** (26-10-2026).
33. [ ] **Rinominare** il tag radice: i riferimenti alle foglie nei sinottici devono seguire. → `sws-validator`, v_p6

    > **NON PASSA — 26-10-2026.** Rinominando `motore1` in `Pompa2` la variabile si è sdoppiata:
    > nell'elenco è comparso un tag piatto `motore1.velocita` di tipo `f64`, accanto a `Pompa2`.
    >
    > Misurato in `CasaDomotica` sul VPS, non dedotto. In `project.yaml` ci sono **tutti e due**:
    > `- id: Pompa2 … type_ref: motore` e `- id: 'motore1.velocita '`. In `synoptics/Home.yaml`
    > l'oggetto punta **ancora** a `'motore1.velocita '`, cioè **al nome vecchio**.
    >
    > I due meccanismi che servirebbero **esistono già** e funzionano: `rinomina()`
    > (`tag/rinominaTag.ts:205`) segue anche i percorsi delle foglie quando la radice è
    > composita, e `ePercorsoDiUnaRadice` (`tag/riconciliaTag.ts:148`) impedisce di creare un
    > tag piatto dentro una radice. Non sono stati eseguiti perché la rinomina non è passata di
    > lì: `TagsTab.tsx:142` offre la rinomina-ovunque (l'icona ✎, riga 607) **solo per gli id già
    > salvati su disco**, e scrivere direttamente nel campo del nome rinomina solo quella riga.
    > Poi, al salvataggio, la riconciliazione ha visto il sinottico citare `motore1.velocita `
    > senza più una radice `motore1`, e l'ha creato — facendo esattamente il suo mestiere.
    >
    > Quindi il difetto è nell'interfaccia, non nelle due funzioni: **il campo del nome è
    > modificabile e la modifica non trascina niente**, mentre la rinomina sicura sta dietro
    > un'icona. Da decidere come chiuderlo — vietare la scrittura diretta, o farla passare
    > sempre da `rinomina()`.
    >
    > **Secondo rilievo, minore ma suo**: il membro del tipo è stato accettato come `velocita `
    > **con uno spazio in coda**, e lo spazio è finito nel percorso della foglia. Un id così non
    > lo ridigita giusto nessuno. I nomi dei membri vanno ripuliti in ingresso.
    >
    > **Ripulito il 05-11-2026** dal maintainer. Era: la prova è stata fatta dentro `CasaDomotica`, il progetto di riferimento.
    > Vanno tolti il tipo `motore`, il tag `Pompa2`, il tag orfano `'motore1.velocita '` e
    > l'oggetto in `Home.yaml:79`.
34. [x] (07-11-2026, TC620, tapparelle di «Collaudo 2.26») Un faceplate con parametro `istanza(Motore)`: scegliendo l'istanza, i campi si legano da soli.

---

## G-bis. Sparkplug B — serve un nodo vero (o un simulatore)

Il difetto corretto il 23-10-2026 è provato da dodici test che si costruiscono i byte a mano dai
numeri della specifica, quindi la decodifica è verificata. **Quello che i test non possono dire è
se un impianto vero parla come la specifica dice.**

32. [ ] Puntare una sorgente Sparkplug B a un nodo vero, o a un simulatore (Ignition, o
        `tahu`/`pysparkplug`). I valori devono arrivare — prima **non arrivavano affatto**: una
        metrica intera faceva rifiutare l'intero payload.
33. [ ] Verificare che arrivino anche i dati che usano **solo l'alias**: NBIRTH col nome, poi
        NDATA col solo numero. È il modo normale di Sparkplug e prima lo scartavamo in silenzio.
34. [ ] Un intero **negativo** (Int16 o Int32) deve arrivare negativo, non come un numero enorme.
35. [ ] Una metrica dichiarata **nulla** deve lasciare il valore precedente e marcare il tag
        Uncertain, non scrivere uno zero.
36. [ ] Se la sorgente ha una metrica scrivibile: un comando (NCMD) deve essere **accettato** dal
        nodo. Prima il payload che spedivamo non era leggibile, e non portava il tipo dichiarato.

---

## H. Ruoli e registro

30. [x] **Superata dal codice il 25-10-2026** (`9d58dbf3`): il trust store non sta più nella card della sorgente, che
        manda a Sicurezza → Certificati (solo Admin). Per un Supervisore il link porta in silenzio alle Variabili.
31. [ ] Generare, caricare e togliere un certificato, e fidarsi/eliminare un certificato OPC-UA:
        ognuna delle operazioni deve lasciare una voce nel **registro di audit**, **con il nome**
        di chi l'ha fatta.

## Console: numeri delle aziende, scheda in tre parti, schermo stretto (11-12-2026)

Dal [piano](plans/2026-12-11-console-aziende-numeri-schede-cestino.md), fasi A e B, ramo `feat/company-delete-trash`.
Su `sws.soligo.net`, dopo la dev che le porta e l'aggiornamento del gateway.

1. [x] **«Companies», la tabella**: ogni riga mostra utenti, progetti, pannelli e spazio. Pixsys ha almeno 2 utenti e
       il progetto PowerCycleBench_Rev1. La colonna «Version» non c'è.
       — confermato dal maintainer il 13-12-2026, console del cloud, dev.49 (test 18)
2. [x] **La scheda**: tre parti (General, Limits, Mail). Cambia il nome in «General» e un limite in «Limits»: tutte e
       due le schede hanno il segno, il Save in alto a destra salva tutto, compare la barra verde.
       — confermato dal maintainer il 13-12-2026 (test 18): i segni da Claude su Pixsys, con Annulla; il Save e la barra
       verde dal maintainer su Katodo
3. [x] **La testata resta ferma**: nella scheda «Limits» il contenuto scorre, il nome e il Save no.
       — confermato dal maintainer il 13-12-2026 (test 18)
4. [x] **Finestra stretta** (sotto 900 px, o dal telefono): «Companies» e «People» mostrano l'elenco; un tocco apre la
       scheda a tutta larghezza; «← Companies» torna all'elenco.
       — confermato dal maintainer il 13-12-2026 (test 18). **Anomalia, fra circa 900 e 1150 px di finestra**: l'elenco
       e la scheda restano affiancati, la colonna «Azienda» si stringe a una lettera per riga e il Salva va a capo. La
       soglia guarda la finestra (`NARROW_WIDTH` in `console/ElencoEScheda.tsx`), non lo spazio del contenuto, che
       perde circa 240 px per la colonna della console e i margini. Nel ramo `fix/collaudo-dev49`

## Console: aziende e utenti nel cestino per 30 giorni (11-12-2026)

Dal [piano](plans/2026-12-11-console-aziende-numeri-schede-cestino.md), fasi C e D, ramo `feat/company-delete-trash`.
Su `sws.soligo.net`, dopo la dev che le porta e l'aggiornamento del gateway. Si prova su un'azienda di prova creata
apposta, con un progetto vuoto: mai su Pixsys o su un'azienda di un cliente.

**13-12-2026, collaudo della dev.49 (test 19): rimandato dal maintainer**, «queste operazioni le testerò meglio più
avanti». Si è visto solo che la scheda «Elimina» c'è su Pixsys e non su «Questa installazione».

1. [ ] **La scheda «Delete»**: c'è per l'amministratore di piattaforma, non c'è sull'azienda dell'installazione.
       Mostra utenti, progetti e pannelli; il pulsante resta spento finché il nome scritto non è quello giusto.
2. [ ] **Nel cestino**: dopo la conferma la tabella dice «cestino · 30 gg». Il progetto non si apre dall'elenco
       progetti; un membro dell'azienda non la vede più.
3. [ ] **Restore**: l'azienda torna com'era, con lo stesso stato; il progetto si apre di nuovo.
4. [ ] **Spostamento**: con un'altra azienda di prova, «Spostali prima in un'altra azienda» porta il progetto là e
       mette nel cestino l'azienda vuota. Con un progetto dello stesso nome nella destinazione, l'errore dice il nome e
       niente si sposta.
5. [ ] **Utente**: «Delete the user» su un utente di prova solo nella sua azienda: l'utente non accede, la sua azienda
       è nel cestino. «Restore» li riporta tutti e due.

