# L'assenza prevista delle sorgenti e le code dell'inverter

> **Stato: verifica.** Il codice è fatto (fasi P0-P10, 18-12-2026, più le decisioni 4, 8 e 17 del 18-12 nelle fasi
> D3, D4 e D10 del ramo `feat/link-remoto`); resta il collaudo, poi la chiusura P11. Piano nato il 17-12-2026 dal seme del
> 10-11-2026 (in fondo a questo file, testo originale), dopo la sessione di plan del 17-12-2026: tre analisi e tre
> critiche in `tmp/tre-semi/analisi.json`, voce «assenze».
> Dove l'analisi e la critica sono diverse, vale la critica. Le decisioni sono del maintainer, date il 17-12-2026.
> Ramo `feat/assenza-prevista`, annidato su `feat/avvisi-dipendenze` (regola «un ramo alla volta»).

## Stato delle fasi (18-12-2026)

| Fase | Cosa | Stato | Commit |
|---|---|---|---|
| P0 | ramo, piano, seme della discovery di Home Assistant | fatta il 18-12-2026 | `747e4309`, `e962867c`, revisione `2995e10b` |
| P1 | il modello: `expected_absence` e la fascia giornaliera pura | fatta il 18-12-2026 (con P6) | `19c9f952` |
| P2 | supervisore e stato: «a riposo», il tag `<sorgente>.expected_absence` | fatta il 18-12-2026 (con la tolleranza infinita a riposo di P3a) | `29ca85b6` |
| P3a | plugin Modbus: il silenzio a riposo | fatta il 18-12-2026 (con P3b) | `c4b728b9` |
| P3b | riconnessione: il predicato `quiet` | fatta il 18-12-2026 (con P3a) | `c4b728b9` |
| P4 | motore allarmi: l'inibizione fa rientrare e azzera i ritardi | fatta il 18-12-2026 (con P5; prova `v_p37` nel validatore) | `eaa96f1d` |
| P5 | pubblicazione MQTT: un valore Incerto esce col suo valore | fatta il 18-12-2026 (con P4) | `eaa96f1d` |
| P6 | validatore del progetto, schema e tipi | fatta il 18-12-2026 con P1 (la prova in P8) | `19c9f952` |
| P7 | IDE: la sezione «Assenza prevista» e lo stato «A riposo» | fatta il 18-12-2026 | `2f8a5f0b` |
| P8 | prova nel `sws-validator`, banco, documenti | fatta il 18-12-2026 | `450198a3` |
| P9 | code dell'inverter: lo storico dal catalogo e i documenti | fatta il 18-12-2026 | `e8660647` |
| P10 | il certificato client OPC UA | fatta il 18-12-2026 (revisione: lock per cartella) | `23d48a40` |
| D3 | decisione 4 del 18-12: il messaggio «soppresso per progetto» | fatta il 18-12-2026 (ramo `feat/link-remoto`) | `da8846d9` |
| D4 | decisione 8 del 18-12: lo shelving secondo ISA-18.2 | fatta il 18-12-2026 (ramo `feat/link-remoto`) | `7deb366a` |
| D10 | decisioni 17, 18 e 20 del 18-12: lo shelving da Supervisor; 18 e 20 confermano D4 e D3 | fatta il 18-12-2026 (ramo `feat/link-remoto`) | `e88dcab0` |
| P11 | chiusura | **in parte**: controlli completi e STATUS fatti (Z1); restano lo squash in `main`, il collaudo, l'archivio e la proposta per CasaDomotica | `86958358` (Z1), poi lo squash di `feat/assenza-prevista` |

Il collaudo, in `docs/COLLAUDI_IN_SOSPESO.md`, con la dev.53: AP-1…AP-7 (assenza prevista; AP-7 al banco, solo col
maintainer), P4-1…P4-3 e P5-1 (inibizione e MQTT), D3-1 («soppresso per progetto»), D4-1…D4-7 (shelving), INV-1…INV-3
(code dell'inverter) e OC-1…OC-3 (certificato OPC UA). P4-3, D4-5 e INV-2 guardano CasaDomotica **solo in lettura**.
Il piano va in `docs/archive/` solo dopo questo collaudo.

P4 e P5 (18-12-2026): la pagina `v_p37` del validatore è «Pending checks ▸ Alarm inhibition». La pagina di P8 prende
il primo numero libero, `v_p38`. Un valore mai ricevuto (Incerto con timestamp 0) esce `null` su MQTT, come lo storico
lo salta. Trovato e corretto in P4: `off_delay_s` faceva scattare un allarme normale al primo valore falso.

Decisione 4 del 18-12-2026, fase D3 (ramo `feat/link-remoto`): quando l'inibizione fa rientrare un allarme attivo,
parte un messaggio «soppresso per progetto» a chi ha ricevuto «attivo». I canali sono quelli della riga «scatto»,
i destinatari quelli dell'allarme. Codice in `sws-web/src/notifications.rs`.

Decisione 8 del 18-12-2026, fase D4 (ramo `feat/link-remoto`): lo shelving segue ISA-18.2. Alla messa in silenzio
l'allarme torna normale senza conferma e senza notifica, e la riga di storico si chiude come `shelved`. Il motore lo
valuta ancora (`shelved_condition`). Alla fine, manuale o per scadenza, si valuta da zero con le regole della fine
dell'inibizione: se la condizione è vera è uno scatto nuovo. Codice in `sws-core/src/alarm.rs` (`shelve_state`,
`eval_shelved`, `end_shelves`); colonna `shelved` nello storico SQLite; manuale 07, «Shelving».

P1 e P6 (18-12-2026), fatte insieme. Il campo sta su `ModbusTcpConfig` e `ModbusRtuConfig`; il supervisore lo legge
solo da `SourceDef::expected_absence()`, che per gli altri protocolli dà `None`. `ExpectedAbsence::holds(valore,
minuto)` è la regola pura per P2: il tag vale solo se è un bool Good, la fascia vale sui minuti del giorno, e basta uno
dei due. Il nome del tag si compone in `tag_expected_absence` (Rust) e `expectedAbsenceTag` (TS,
`config/sorgenti/expectedAbsence.ts`). La lettura di «HH:MM» è `daily_window::parse_hhmm`: la usa anche `leggi_ora`
della finestra dell'aggiornamento, e da qui `7:5` è un orario sbagliato anche lì. Restano due letture di «HH:MM» fuori
da questo piano: `sws-historian/src/ritenzione.rs` (`leggi_ora`) e `sws-web/src/telefono.rs` (`minuti`). Tutti i
rilievi del validatore sono avvisi; la revisione ne ha aggiunto uno: una fascia che lascia fuori un solo minuto al
giorno (`00:00`-`23:59`). Lo schema per l'assistente IA ha i campi, e `GET /api/schema/source` li dà nella
chiave nuova `expected_absence`.

P2 (18-12-2026). Il flag di riposo è `StatoSorgenti::set_resting_sources`/`is_resting`; `istantanea()` resta lo stato
vero (da lì `disponibile`), e `snapshot_for_ide()` dà `expected_absence` a `GET /api/sources/stato`. `disponibile` è
falso con il bus Ok se nessun dispositivo risponde e almeno uno è `NonRisponde`; un dispositivo `MaiConnesso` non conta,
e le sorgenti con un tag per dispositivo (MQTT) non cambiano. Il controllo «spariti/scritti» ora guarda anche il valore
e la qualità. Una sorgente spenta col blocco scrive `expected_absence` falso. Da P3a è già fatta la tolleranza infinita a
riposo (`Tolerance::set_resting`, conteggi azzerati alla fine): restano a P3a il parametro `quiet`, `giro_unita` senza
WARN, il rallentamento staccato da `detto_muto` e `quieto` per le righe di connessione. La revisione di P2: una
sorgente spenta e senza blocco nello stesso salvataggio, mentre era a riposo, ora scrive `expected_absence` falso
(prima restava vero); il manuale 06 dice che a riposo i tag restano Incerti.

P3a e P3b (18-12-2026), fatte insieme. `leggi_giro` ha il parametro `quiet`; `giro_unita` lo prende da
`is_resting`. `Unita::set_resting` sostituisce la chiamata diretta a `Tolerance::set_resting` e vede la fine del riposo.
Il campo nuovo `marked_silent` è «muto segnato nello stato» (anche a riposo); `detto_muto` resta «detto nel registro»
(mai a riposo). Il rallentamento segue `marked_silent`: a riposo un muto si interroga **come fuori dal riposo** (il suo
intervallo, poi 60 s dopo 5 minuti), che è la lettura di «interroga come sempre» della decisione 1. Alla fine del
riposo si azzerano i giri muti, `muto_da`, i due flag e i silenzi di `Errori` (`forget_silences`); le risposte d'errore
dette restano dette. Le risposte d'errore (un'eccezione Modbus) restano WARN anche a riposo: il dispositivo ha
risposto. Da guardare al collaudo: un gateway che a dispositivo spento risponde con l'eccezione 0x0B («Gateway target
device failed to respond») scrive un WARN per blocco a ogni riposo. `quieto(stato, id, unita)` è la regola delle righe
di connessione, per TCP e RTU. In `riconnessione.rs`: `con_attesa_max_quiet` e la regola pura `da_dire_a_riposo`; il
riposo si guarda all'apertura della sessione e alla caduta. Un riposo cominciato e finito mentre una sessione resta
aperta non si vede: la caduta dopo segue la regola dell'ora (revisione di P3, 18-12-2026).

P7 (18-12-2026). I campi stanno in `card/AssenzaPrevistaCampi.tsx`, passati a `DisponibilitaSezione` come `assenza`
dalle due card Modbus. Il modo è un menu: «Mai», «Quando un tag lo dice», «In una fascia oraria». Il quarto modo
«Un tag oppure una fascia» compare solo per un blocco scritto a mano con tutti e due. Un modo scelto e non ancora
scritto resta nel file come testo vuoto (`tag: ""`, `from: ""`): il runtime lo ignora, il validatore lo dice. La card
ripete gli avvisi del validatore sulla fascia (`windowProblem`). Il simbolo «a riposo» è una luna disegnata in
`card/SimboloStato.tsx`, uguale nei due stili dell'IDE. `statoComplessivo` dà «a riposo» per un bus Ok con i
dispositivi a riposo (la chiavetta Solarman). «Aggiungi l'inibizione» passa da `inibizioneInAttesa` nello store, come
l'allarme preparato, e non tocca un allarme con un'altra inibizione. Restano per P8: la prova nel validatore (le voci
4 e 5 della pagina `v_p38`) e il manuale.

P8 (18-12-2026). La pagina `v_p38` sta nel gruppo «Communication», con 9 prove nel README del validatore. Le sorgenti
`absent` e `absent_always` hanno un registro ciascuna (`p38.value`, `p38.always_value`), e lo script `p38_sim` scrive
anche la qualità dei due (`tags.quality`): così le prove vedono Incerto a riposo e Bad fuori. `absent` ha
`reconnect_max_s: 2`: con l'attesa crescente fino a 30 s i tentativi cadrebbero quasi tutti dentro il riposo di 30 s.
`p38.always_true` è un tag calcolato con l'espressione `True`. La fascia si prova nell'IDE su una copia (prove 6 e 7):
una fascia fissa nel template dipende dall'ora della prova. Il banco: `bench.modules_expected` è falso anche nel passo
`setup` (senza, con il riavvio SSH valeva vero per un passo di 500 ms prima dell'attesa), e il comando manuale
«Riavvio SSH» rimette l'attesa. Un posto del banco senza indirizzo non è coperto dal riposo: lo dice il README del
banco. Manuale 06 e 07, HOWTO 31, voci AP-1…AP-7 nei collaudi.

P9 e P10 non dipendono dalle altre fasi. Si possono fare subito dopo P0: se P3 si blocca, un pezzo verde è già
finito.

## Le decisioni del maintainer (17-12-2026)

1. **Durante l'assenza prevista il runtime è silenzioso.** Interroga come sempre. Un silenzio non è un errore: nessun
   WARN nel registro. Il pallino della card è «A riposo», con un testo e un'icona diversi da «spento». I tag tengono
   l'**ultimo valore** con qualità **Incerto**. Se il dispositivo risponde, tutto è normale.
2. **«Solo quando…» è un tag bool OPPURE una fascia oraria giornaliera.** Niente alba e tramonto. Il banco usa un tag
   suo («moduli attesi»), scritto dal suo script: nel runtime non c'è un campo di margine. Per «sempre a riposo» il
   validatore usa un tag costante vero, non la fascia 00:00-23:59.
3. **`<sorgente>.disponibile` dice la verità.** Un tag nuovo, `<sorgente>.expected_absence`, è vero durante
   l'assenza. L'allarme preparato dall'IDE ha l'inibizione su quel tag. Per un allarme che c'è già, l'IDE mostra il
   pulsante «Aggiungi l'inibizione». Il tag nuovo passa dal meccanismo «spariti/scritti» del supervisore: deve
   sopravvivere al salvataggio del progetto.
4. **Motore allarmi, per ogni allarme con `inhibit_tag`.** Mentre vale l'inibizione, un allarme **attivo** torna
   normale (soppresso per progetto, come in ISA-18.2), e i ritardi `on_delay_s`/`off_delay_s` si azzerano. Alla fine
   dell'inibizione l'allarme si rivaluta da zero, solo con un valore Good. I test stanno in `sws-core`.
5. **Pubblicazione MQTT.** Un valore Incerto si pubblica col suo valore, come nello storico (decisione
   dell'11-12-2026). Solo Bad diventa `null`. Vale per tutte le pubblicazioni.
6. **Code dell'inverter.** Il **catalogo** decide quali gruppi vanno nello storico: per l'inverter i valori
   principali sì, la diagnostica no. La forma della chiave la sceglie questo piano (sotto, P9). La **discovery MQTT di
   Home Assistant non si fa ora**: va nel seme
   [discovery di Home Assistant](semi/2026-12-17-discovery-home-assistant.md). Il punto `0x022B` diventa una nota
   nella ricetta e nella `verifica` del catalogo, più una riga in `docs/COLLAUDI_IN_SOSPESO.md`.
7. **Certificato client OPC UA.** Solo i certificati **nuovi** hanno il soggetto CN «SWS Runtime», O «SWS», OU = id
   della sorgente, C «IT», senza ST, durata 5 anni. Quelli che esistono restano fino alla scadenza. Un certificato
   scaduto, o che scade entro 30 giorni, si rigenera da solo, con una riga INFO e la nuova impronta. I client
   temporanei usano lo stesso soggetto.
8. **CasaDomotica non si tocca.** Una proposta arriva dopo, e si applica solo col sì del maintainer.

## Le decisioni del maintainer (18-12-2026)

Domande nate durante lo sviluppo delle fasi P2-P4, con le risposte del maintainer del 18-12-2026
(`tmp/lavoro-notte/decisioni-18-12.md`, punti 4-8). I punti 5, 6 e 7 confermano il codice di oggi: nessuna modifica.

4. **Allarme che rientra per l'inibizione: un messaggio «soppresso».** Quando l'inibizione fa rientrare un allarme
   attivo, parte un messaggio «soppresso per progetto» (e-mail, Telegram) agli stessi destinatari, sui canali che
   hanno mandato «attivo». Un allarme mai annunciato non manda niente. Fatta nella fase D3 (`da8846d9`), voce D3-1.
5. **Ritmo a riposo: il rallentamento resta.** A riposo un dispositivo muto si interroga col suo intervallo, poi ogni
   60 s dopo 5 minuti, come fuori dal riposo (nota di P3a e P3b qui sopra). Il codice non cambia.
6. **Eccezione Modbus 0x0A o 0x0B a riposo: resta un WARN.** Il dispositivo, o il gateway, ha risposto: è una
   risposta d'errore, non un silenzio. Un gateway che a dispositivo spento risponde 0x0B scrive un WARN per blocco a
   ogni riposo, e lo si accetta. Il codice non cambia.
7. **Un tag «Solo quando…» non bool resta un avviso** del validatore, non un errore. Un tag non bool, o non Good, non
   mette a riposo (`ExpectedAbsence::holds`). Il codice non cambia.
8. **Shelving secondo ISA-18.2, subito.** Un allarme messo in silenzio esce dall'elenco degli attivi e non suona, ma
   il motore lo valuta ancora. Se la condizione rientra durante il silenzio, l'allarme torna normale. Alla fine del
   silenzio (manuale o per scadenza) mostra il suo stato vero: un allarme ancora attivo è uno scatto nuovo, che chiede
   la conferma. Fatta nella fase D4 (`7deb366a`): test in `sws-core`, elenchi web e LVGL, manuale 07, validatore
   `v_p37` prove 9-15, voci D4-1…D4-6.

Domande nate dalla revisione delle fasi D3 e D4, con le risposte del maintainer del pomeriggio del 18-12-2026
(`tmp/lavoro-notte/decisioni-18-12.md`, punti 17, 18 e 20). Il punto 17 cambia il codice (fase D10); i punti 18 e 20
confermano il codice di D4 e di D3.

17. **Lo shelving chiede il ruolo Supervisor**, come dicono i capitoli 09 (tabella dei ruoli) e 13 del manuale. Il
    codice lo dava a Operator: si allinea il **codice** al manuale. `POST` e `DELETE /api/alarms/:id/shelve` stanno
    sotto `require_supervisor` sulla porta del viewer e su quella di gestione; `GET /api/alarms/shelved` resta
    Operator. L'alarm viewer web mostra 🔇 e la campanella mostra 🔧 e «Riattiva» solo a Supervisor e Admin
    (`canShelveAlarms`). Un Operator vede gli allarmi in silenzio, ma non li mette e non li toglie. Dallo schermo
    remoto lo Sviluppatore dell'azienda è Operator e riceve 403; l'Amministratore è Admin. Il pannello LVGL non ha
    comandi di shelving. Fatta nella fase D10 (ramo `feat/link-remoto`): test Rust
    `the_shelve_needs_a_supervisor_on_both_ports` e `from_the_remote_screen_only_the_company_admin_shelves`, vitest
    `alarmViewerShelveRole` e `alarmBellPanel`, validatore `v_p37` prova 16, voce D4-7.
18. **Un allarme rientrato e non confermato, messo in silenzio, diventa normale** e non chiede più la conferma. È la
    scelta di D4, confermata. Il codice non cambia.
20. **Il messaggio «soppresso» va solo per email e Telegram.** Niente SMS e niente chiamata alla catena dei
    reperibili, come al rientro: la catena avvisa solo un allarme attivo e non confermato, quindi si ferma. È il
    codice di D3, confermato. Il manuale 07 («Notifica di soppressione») lo dice.

## Le scelte di questo piano (dalla sessione di plan)

- L'assenza prevista vale per la **sorgente intera**, non per un dispositivo solo: l'inverter e ogni modulo del banco
  hanno una sorgente ciascuno. Il tipo sta in `sws-core`: una versione per dispositivo si aggiunge dopo senza cambiare
  il formato.
- Il campo c'è solo su **Modbus TCP e Modbus RTU**, dove il caso esiste. La parte del supervisore (stato e tag) è
  generica: un altro protocollo costa un campo e il silenzio del suo plugin.
- Le chiavi nuove sono in inglese (`docs/regole/lingua.md`): `expected_absence`, `tag`, `when`, `from`, `to`, e il
  tag `<sorgente>.expected_absence`. `disponibile` resta com'è: un nome esistente non si traduce di passaggio.
- La condizione è **tag OPPURE fascia**. Se il blocco ha tutti e due, la sorgente è a riposo quando vale uno dei due
  (OR). Un tag con qualità non Good, o che non c'è, non mette a riposo: meglio un avviso in più che un guasto taciuto.
- Il tag `<sorgente>.expected_absence` esiste solo per le sorgenti con il blocco `expected_absence`. I progetti di oggi
  non vedono tag nuovi.
- **La fascia**: ora locale del pannello, «HH:MM», `from` compreso e `to` escluso. Può passare la mezzanotte.
  `from` == `to` vuol dire «mai». Per «sempre» si usa un tag costante vero.
- **Una sorgente spenta** (`enabled: false`) vince sul riposo. **La messa in servizio** (`InMessaInServizio`) vince sul
  riposo.
- I viewer web e LVGL non cambiano: il valore tenuto mostra il pallino giallo che c'è già. Lo stato «a riposo» si
  lega con una spia sul tag `expected_absence`. Non nasce una quarta qualità.
- L'interruttore «Attiva» resta nella testata della card (campo `enabled`). L'assenza prevista va nella sezione
  DISPONIBILITÀ: sono due campi diversi, quindi la regola «una sezione per dato» vale. Non si fa un selettore a tre
  stati.
- Lo schedulatore non si costruisce. Il suo seme riceve una riga: «riusa la fascia giornaliera di `sws-core`».
- `0x022B` non si cambia senza un documento Sofar: la ricerca del 17-12-2026 non ne ha trovato uno.
- «La chiavetta chiude la connessione» è coperta dal codice (`tolerance_rounds`, la caduta contata come un giro).
  Il collaudo resta la voce 7 già aperta in `docs/COLLAUDI_IN_SOSPESO.md`: la critica ha visto che in CasaDomotica il
  campo non è provato.
- OPC UA: solo il client. Il server SWS non ha un certificato (endpoint «none»). `application_uri` resta
  `urn:sws-runtime`. Il numero di serie fisso 42 di async-opcua resta com'è.
- Prima di toccare `giro_unita` si rileggono `prestito.rs` e `messa_in_servizio.rs` (17-12-2026).

## Le fasi

### P0 — Ramo e piano (fatta il 18-12-2026)

Il ramo `feat/assenza-prevista`, annidato su `feat/avvisi-dipendenze`. Il seme passa in `docs/plans/` con `git mv` e
diventa questo piano. I due indici cambiano riga, i rimandi sono riscritti. Nasce il seme della discovery di Home
Assistant. Un commit di soli documenti.

### P1 — Il modello: `expected_absence` e la fascia giornaliera

- In `sws-core/src/project.rs`, la struct `ExpectedAbsence { tag: Option<String>, when: bool (default true), from:
  Option<String>, to: Option<String> }`. Il campo `expected_absence: Option<ExpectedAbsence>` va su `ModbusTcpConfig`
  e su `ModbusRtuConfig`, saltato in YAML quando manca: i progetti di oggi non cambiano.
- Un modulo nuovo `sws-core/src/daily_window.rs`, **puro**: `sws-core` non dipende da `chrono` (`chrono` è solo in
  `sws-web/Cargo.toml`). La fascia lavora sui minuti del giorno: `DailyWindow::contains(minuto_del_giorno)`.
- Il parse di «HH:MM» c'è già: `leggi_ora` in `sws-web/src/aggiornamento_finestra.rs:116`. Non si copia. La parte
  pura (testo → minuti) passa in `daily_window.rs`, e `leggi_ora` la chiama.
- Test (`cargo test -p sws-core`): la fascia a cavallo della mezzanotte, `from` == `to`, i limiti esatti, gli orari
  sbagliati (`25:00`, `7:5`, testo vuoto), il round-trip YAML senza il campo (identico a prima) e con il campo. I test
  di `aggiornamento_finestra.rs` restano verdi.

### P2 — Supervisore e stato: «a riposo»

- Ogni 2 s, nel ciclo di `disponibilita_loop` (`sws-web/src/source_supervisor.rs:134`), il supervisore valuta
  l'assenza di ogni sorgente avviata. Per l'ora usa `chrono::Local`, come `aggiornamento_finestra.rs`.
- Il flag di riposo sta **fuori** da `StatoSorgente`: `registra()` lo azzererebbe a ogni riavvio della sorgente. Un
  insieme a parte in `StatoSorgenti` (`set_resting(id, bool)`, `is_resting(id)`), letto dai plugin.
- Il tag `<sorgente>.expected_absence` (bool, Good) passa dal **meccanismo `spariti`/`scritti`** di
  `disponibilita_loop` (righe 136-156): un tag che il supervisore scrive e nessuno dichiara sparisce a ogni salvataggio,
  e il ciclo lo riscrive solo grazie a quel controllo (difetto trovato con T07). Test: un salvataggio che ricostruisce
  l'archivio dei tag, poi il tag torna.
- `istantanea()` mostra `Collegamento::ExpectedAbsence` al posto di `NonRisponde`/`MaiConnesso` per il bus e i
  dispositivi di una sorgente a riposo. **Attenzione**: `disponibilita_da_scrivere` oggi legge `istantanea()`. Il
  calcolo di `disponibile` usa lo stato vero (prima di questa sostituzione), oppure conta `ExpectedAbsence` come «non
  risponde». Altrimenti a riposo `disponibile` resta vero. Il campo `errore` dice «assenza prevista», per gli IDE di
  prima (lo stesso schema di `InMessaInServizio`).
- `disponibile` dice la verità: oggi è `bus.stato == Ok` (`source_supervisor.rs:708`). **Test in più, chiesto dalla
  critica**: un gateway vivo (la chiavetta, un gateway RTU su TCP) con i dispositivi muti. Ogni riconnessione rimette
  il bus a Ok (`sws-plugin-modbus/src/lib.rs:1380`), e la sessione ricade dopo i giri muti (`lib.rs:1210`): oggi
  `disponibile` oscilla vero/falso. A riposo l'oscillazione dura tutta la notte, e arriva anche alla disponibilità
  pubblicata su MQTT. La correzione più piccola: `disponibile` è falso anche col bus Ok, se tutti i dispositivi sono
  `NonRisponde`. La correzione funziona a riposo solo se il plugin segna ancora il dispositivo `NonRisponde` nello
  stato (vedi P3a). Se la correzione cambia altri casi, la fase si ferma e lo annota qui.
- Test (`cargo test -p sws-web`): una sorgente a riposo che non risponde scrive `expected_absence` = vero e
  `disponibile` = falso, ognuno una volta sola; l'istantanea dà `expected_absence`; una sorgente a riposo che risponde
  resta Ok; `enabled: false` vince sul riposo; l'oscillazione col gateway vivo.

### P3a — Plugin Modbus: il silenzio a riposo

La critica ha trovato quattro errori nell'analisi. Le regole giuste:

- **Un parametro `quiet` in `leggi_giro`** (`lib.rs:455`). A riposo tace i WARN del blocco muto (`lib.rs:494`) e della
  mappatura muta (`lib.rs:571`), e le INFO «risponde di nuovo» (`lib.rs:507`, `:586`). Oggi li comanda
  `Errori::silenzio`, non `detto_muto`.
- **`giro_unita`** (`lib.rs:929`) a riposo non scrive WARN e non mette `detto_muto`. **Segna ancora** il dispositivo
  `NonRisponde` nello stato delle sorgenti, una volta, dopo `GIRI_PER_DIRLO` giri muti: lo stato non è una riga del
  registro. `istantanea()` lo mostra come `ExpectedAbsence` (P2), e `disponibile` ne ha bisogno per dire la verità con
  un gateway vivo (la chiavetta Solarman). Senza lo stato, a riposo `disponibile` resterebbe vero tutta la notte.
- **Il rallentamento si stacca da `detto_muto`.** Oggi `intervallo_adesso` (`lib.rs:908`) rallenta a 60 s dopo 5 min
  solo se `detto_muto` è vero. Senza la modifica, un muto a riposo si interroga a ritmo pieno tutta la notte, e su una
  linea RTU rallenta gli altri. Il rallentamento guarda `muto_da` più il flag di riposo.
- **Le righe di connessione.** `quieto` (`lib.rs:1363`, `:1586`) oggi è «tutte le unità `assente()`», e `assente()` è
  `detto_muto`. Diventa `assente() || a_riposo`. Senza la modifica, una sessione che cade per il trasporto (il banco a
  teleruttore aperto, 127.0.0.1:1 nel validatore) scrive due INFO a ogni riconnessione: 16 sorgenti × una riga ogni
  2 s.
- **La tolleranza è infinita a riposo**: `Tolerance::missed` dà sempre Uncertain, e l'ultimo valore resta.
- **Alla fine del riposo** i contatori ripartono da zero. Se il dispositivo tace ancora, la tolleranza normale e
  `GIRI_PER_DIRLO` lo dicono una volta: è l'anomalia vera, l'inverter che non si sveglia.
- Test (`cargo test -p sws-plugin-modbus`, dispositivo `Finto`, tempo virtuale): un muto a riposo tiene il valore
  Incerto per 100 giri, mai Bad, senza WARN (lo stato `NonRisponde` sì, una volta); un tag mai letto (pannello
  acceso di notte) resta senza valore e non diventa Bad; finito il riposo, Bad dopo `tolerance_rounds` giri; un
  dispositivo che risponde a riposo dà Good; nessun WARN da `leggi_giro` a riposo; nessuna INFO di connessione a riposo
  con un trasporto che cade (TCP rifiutato); il rallentamento a riposo. **I test di tolleranza, prestito e messa in
  servizio restano verdi.**

### P3b — Riconnessione: il predicato `quiet`

- In `sws-core/src/riconnessione.rs`, una variante di `con_attesa_max` con un predicato `quiet`. A riposo la caduta
  va in DEBUG e non tocca `ultima`.
- **Alla fine del riposo `ultima` torna `None`.** La critica: `ultima` tiene la caduta detta *prima* del riposo; con lo
  stesso motivo ed entro 1 h `da_dire` (righe 34-52) torna `None`, e la riga si tace. Con `ultima` azzerata, la prima
  caduta dopo il riposo si scrive anche entro 1 h.
- Test puro su `da_dire` e sul predicato: a riposo nessuna riga e `ultima` non cambia; dopo il riposo una riga
  «sessione caduta» anche entro 1 h.

### P4 — Motore allarmi: l'inibizione fa rientrare

Va prima del validatore e prima della ricetta dell'allarme «produzione nulla di giorno». Oggi `eval_one`
(`sws-core/src/alarm.rs:1212`) esce subito se l'allarme è inibito (righe 1236-1248), prima di ogni cambio di stato e
prima dei timer. Due difetti, trovati dalla critica:

- un allarme attivo prima dell'inibizione resta attivo tutta l'inibizione (d'inverno il tramonto, alle 16:40 circa,
  viene prima di una fascia che comincia alle 17:00);
- un `on_delay_s` cominciato prima dell'inibizione scatta subito alla fine: la strada «inhibit» rivaluta con
  `last_value` in cache e non ne guarda la qualità (righe 1008-1030). La ricetta «produzione nulla di giorno» (ritardo
  di 30 min) scatterebbe ogni mattina.

La regola nuova, per **ogni** allarme con `inhibit_tag`:

- mentre vale l'inibizione, un allarme attivo torna `Normal` (soppresso per progetto, ISA-18.2): l'evento aperto si
  chiude, e un allarme soppresso non chiede più il riconoscimento. La fase controlla come lo shelving tratta gli stessi
  casi, e usa la stessa strada;
- i timer `on_delay`/`off_delay` si azzerano;
- alla fine dell'inibizione l'allarme si rivaluta da zero, e solo con un valore Good. La cache `last_value` ricorda
  anche la qualità; un valore non Good non fa scattare niente.

Test in `sws-core`: (1) un allarme attivo che viene inibito torna normale; (2) un `on_delay` cominciato prima
dell'inibizione non scatta subito dopo; (3) la cache con il tag primario Incerto non fa scattare; (4) i test di oggi
dell'inibizione restano verdi. Documento: `docs/manual/07_alarms.md` (la sezione «Un allarme quando una sorgente non
risponde» e i parametri). CHANGELOG e NOVITA: il comportamento cambia per tutti gli allarmi con inibizione. Una riga in
`docs/COLLAUDI_IN_SOSPESO.md`: il maintainer ricontrolla gli allarmi con inibizione di CasaDomotica (questa sessione non
la legge).

### P5 — Pubblicazione MQTT: Incerto col suo valore

- `sws-plugin-mqtt/src/pubblica.rs`: oggi tutto ciò che non è Good esce come `null` (righe 100-103 per il JSON, riga
  110 per il valore singolo, dove esce un testo vuoto). Dopo: Good e Incerto escono col valore, solo Bad esce `null`
  (il testo vuoto nel valore singolo). La disponibilità (riga 126) non cambia.
- Test (`cargo test -p sws-plugin-mqtt`): un JSON con una foglia Incerta, una Bad, una Good; un valore singolo
  Incerto.
- Manuale MQTT e CHANGELOG/NOVITA: Home Assistant di notte vede i contatori con l'ultimo valore, non «sconosciuto».

### P6 — Validatore del progetto, schema e tipi

- `sws-web/src/validate.rs`: il tag di `expected_absence` deve esistere ed essere **bool** (in `mappature_tag`, come
  `host_tag`; il controllo del tipo è nuovo). `from` e `to` devono essere «HH:MM» e stare in coppia. Un blocco senza
  tag e senza fascia dà un avviso. Un tag della stessa sorgente dà un avviso: è circolare (con il valore tenuto il
  riposo non finisce mai). Un allarme su `<sorgente>.disponibile` di una sorgente con assenza prevista e senza
  `inhibit_tag` dà un avviso.
- TS: i tipi in `sws-editor/src/types/index.ts`. Il tag della condizione **non** entra in `sourceTagIds` di
  `tagCatalog.ts` (righe 85-111): la sorgente lo legge, non lo possiede, e il pannello λ avviserebbe «lo scrive una
  sorgente». Entra invece in `riferimentiDelProgetto` di `tag/riconciliaTag.ts` (oggi la funzione prende i riferimenti
  delle sorgenti solo da `sourceTagIds`) e nell'inferenza del tipo bool dello stesso file. Senza il primo punto la
  riconciliazione non vede il tag: un tag nuovo non nasce al salvataggio, e il validatore dà errore.
- Il tag `<sorgente>.expected_absence` invece è della sorgente, come `disponibile`: `eTagImplicito`
  (`components/TagInput.tsx:57`) lo riconosce, così il selettore non offre di crearlo.
- Lo schema si rigenera con `scripts/gen_synoptic_schema.py`.
- Test: `cargo test -p sws-web` (un caso per avviso), vitest di `riconciliaTag` (un tag della condizione non
  dichiarato nasce bool al salvataggio) e di `eTagImplicito`, `./scripts/check_static.sh`.

### P7 — IDE: la sezione e lo stato

- Nella sezione DISPONIBILITÀ delle card Modbus TCP e RTU (`config/sorgenti/card/DisponibilitaSezione.tsx`), un blocco
  «Assenza prevista»: il tag bool (il selettore chiede prima il nome se il tag è nuovo, come `host_tag`), «a riposo
  quando il tag è» vero/falso, «dalle» e «alle».
- `statoSorgenti.ts`: il colore «riposo». Grigio come «spento» (`COLORI_STATO.spento`), quindi **testo e icona
  diversi**: «A riposo (assenza prevista)» e un'icona di luna. Un caso in `PastigliaStato`.
- `disponibilita.ts`: `allarmeDisponibilita` prepara l'allarme con `inhibit_tag: <sorgente>.expected_absence` quando la
  sorgente ha l'assenza, e dichiara il tag in attesa. Per un allarme che c'è già e non ha l'inibizione, il pulsante
  «Aggiungi l'inibizione» la mette nella bozza degli Allarmi, senza scrivere da fuori.
- I testi in `it.json` e `en.json`. Le regole di `docs/regole/editor-ui.md`.
- Test: vitest di `coloreStato('expected_absence')`, di `allarmeDisponibilita` con e senza assenza, del render della
  sezione; `pnpm build`.

### P8 — Prova nel `sws-validator`, banco, documenti

- **Validatore**: la pagina `v_p38` «Communication ▸ Expected absence» (il primo numero libero: `v_p37` è
  dell'inibizione, fase P4), con la sua sezione nel README (dove, oggetti, azione, «Correct if»).
  - La sorgente `absent`: Modbus TCP verso 127.0.0.1 porta 1 (nessun server, il bus cade subito), un registro verso
    `p38.value`, `expected_absence: {tag: p38.rest}`. Lo script `p38_sim` alterna `p38.rest` ogni 30 s.
  - La sorgente `absent_always`: `expected_absence: {tag: p38.always_true}`, un tag costante vero (decisione 2). Non la
    fascia 00:00-23:59, che lascia un minuto scoperto ogni notte.
  - La fascia si prova con i test puri di P1, e nell'IDE con un orario sbagliato (`25:00`).
  - I tag `absent.expected_absence` e `absent.disponibile` si dichiarano nel `project.yaml` del validatore.
  - L'allarme su `absent.disponibile` ha `inhibit_tag: absent.expected_absence` e **nessun** `on_delay_s`. L'allarme
    preparato dall'IDE ha `on_delay_s: 60` (`disponibilita.ts:62`): con un riposo ogni 30 s il ritardo ripartirebbe
    sempre da zero, e la prova (2) non vedrebbe mai l'allarme.
  - Le prove, con la regola di P4: (1) `p38.rest` vero: spia «expected absence» accesa, «disponibile» spenta, l'allarme
    su `absent.disponibile` torna normale anche se era attivo; (2) `p38.rest` falso: dopo 2-4 s l'allarme è attivo;
    (3) registro: a riposo nessuna riga WARN della sorgente `absent`, a ogni fine riposo una riga «sessione caduta»;
    per `absent_always` nessun WARN; (4) IDE, card di `absent`: pallino «A riposo» con la luna a riposo, rosso fuori;
    (5) IDE, su una copia: la fascia `25:00` dà l'avviso del validatore.
- **Banco** (`docs/progetti/power-cycle-bench/`): `bench_tick.py` scrive un tag bool «moduli attesi» (vero dopo il
  tempo di avvio dei moduli). `build.py` mette sulle 16 sorgenti `mbNN` `expected_absence: {tag: <moduli attesi>, when:
  false}`. Poi si rigenera il progetto e si aggiorna il README del banco. Il progetto non va nel cloud né sul PLX800
  senza il maintainer.
- **Documenti**: una sezione del manuale `docs/manual/06_protocols.md` (spegnere, tolleranza, assenza prevista);
  HOWTO 31: «l'inverter di notte», le stagioni (una fascia fissa finisce prima del risveglio d'inverno, o copre un
  guasto vero d'estate) e la ricetta dell'allarme «produzione nulla di giorno» (soglia, `on_delay_s` 1800, inibizione
  su `expected_absence`). CHANGELOG `[Unreleased]` e NOVITA.yaml (it e en).

### P9 — Code dell'inverter

**P9a — Lo storico dal catalogo.** Il catalogo non ha un oggetto gruppo: il gruppo è la stringa `gruppo` su ogni
registro, e `gruppiDi` (`sws-editor/src/config/sorgenti/daCatalogo.ts:71`) ricava i gruppi, come fa con
`predefinito`. Le scelte:

- **La chiave**: `history: true` sul **registro**, come `predefinito`. In inglese, perché è una chiave nuova
  (`docs/regole/lingua.md`). Un gruppo va nello storico se i suoi registri hanno `history: true`.
  `scripts/check_catalogo.sh` controlla due cose: `history` è un bool, e i registri di uno stesso gruppo hanno tutti lo
  stesso valore. Così il gruppo resta l'unità della scelta.
- **Chi la scrive per l'inverter**: `_hyd_es.json` si genera dalla ricetta con `scripts/inverter/da_solarman.py`, quindi
  un cambio a mano nel JSON si perde. La ricetta `scripts/inverter/ricette/sofar_hyd_es.yaml` dichiara i gruppi con lo
  storico (per esempio `history_groups: [main]`), e `da_solarman.py` scrive `history: true` sui loro registri. Poi si
  rigenera il catalogo.
- **Dove arriva lo storico**: sull'**istanza**, mai sul tipo. I tipi si riusano (`riusaTipo`): un valore sul tipo
  cambierebbe anche le altre istanze. Il tag resta `history: false`, e `member_history` riceve `true` per ogni foglia
  dei gruppi con lo storico (una foglia a `true` registra anche con `history` spento, `types/index.ts:1345`). Con
  `riassocia` (un tag che c'è già) si aggiungono solo le foglie nuove: le scelte già fatte dall'utente non cambiano.
  Prima del codice, la fase verifica nel runtime che `member_history` a `true` con la radice spenta registri davvero.
- `daCatalogo.ts`, i tipi TS del catalogo, `check_catalogo.sh` e `da_solarman.py` cambiano insieme. Test: vitest di
  `daCatalogo` (storico per gruppo, tipo riusato, `riassocia`), `check_catalogo.sh`.
- Prova: una sezione README del validatore «IDE ▸ Dal catalogo: storico per gruppo», su una copia: da un inverter del
  catalogo, le foglie di `main` hanno lo storico, quelle di `diagnostics` no.

**Fatto il 18-12-2026 (P9a).** Le scelte sopra, con quattro dettagli:

- Il runtime registra davvero una foglia a `true` con la radice spenta: `build_routes` e `registra_foglia` in
  `sws-historian/src/registry.rs`, test `with_the_root_off_only_the_leaves_on_in_the_map`. Il runtime serve il
  catalogo come JSON libero (`sws-web/src/catalogo.rs`): `history` arriva all'IDE senza cambi in Rust.
- `da_solarman.py` scrive `history: true` dopo `gruppo` (o `predefinito`) su ogni registro dei gruppi di
  `history_groups`, anche su quelli di `aggiunti`. Un gruppo che nessun punto ha ferma la conversione. La definizione
  solarman al commit `485f0f01208d` rigenera il file uguale a prima, a parte le 37 righe `history`.
- Al Save (`importToSave`) una riga tolta con la ✕ toglie anche la sua voce di `member_history`: il tipo perde il
  membro, e il validatore direbbe «voce orfana».
- Con «Riprendi …» e la radice accesa non si aggiunge niente: le foglie registrano già. Si aggiungono solo voci
  `true`, mai `false`.

**P9b — Solo documenti.**

- **I segni di giorno**: il maintainer non ha ancora guardato. Una riga in `docs/COLLAUDI_IN_SOSPESO.md` con cosa
  guardare: `grid_power` negativo in immissione, `battery_power` positivo in carica.
- **`0x022B`** (`inverter_alert_message`, indirizzo 555): una nota nella ricetta e nella `verifica` del catalogo
  («vale 128, che la mappa non ha; forse è a bit, come `faults_1..5`; non si cambia senza un documento Sofar»), più una
  riga in `docs/COLLAUDI_IN_SOSPESO.md`: «quando vale 128, confrontarlo con `faults_1..5` e con l'app Solarman».
  Fatto il 18-12-2026: la nota è un commento nella ricetta, non una `nota` del punto. Una `nota` cambia la
  descrizione del membro, e un progetto che ha già la diagnostica avrebbe un tipo `_v1` al prossimo «Dal catalogo».
- **La chiavetta che chiude la connessione**: coperta dal codice, collaudo 7 aperto.
- La discovery di Home Assistant: nel suo seme (decisione 6).

### P10 — Il certificato client OPC UA

- Oggi `build_client_builder` (`sws-plugin-opcua/src/lib.rs:165`) usa `create_sample_keypair(true)`: async-opcua
  mette `IE`/`Dublin` e una durata di **365 giorni**, e nessuno rinnova il certificato. Il primo, del T05, scade circa
  il 03-11-2027.
- Prima di `ClientBuilder::client()`, se `<pki>/own/cert.der` manca, SWS genera la coppia di chiavi con un `X509Data`
  suo: CN «SWS Runtime», O «SWS», OU = id della sorgente, C «IT», senza ST, SAN con `urn:sws-runtime` più i nomi
  dell'host, durata 5 anni. `create_sample_keypair(true)` resta come riserva.
- Un certificato che esiste resta. Se è scaduto, o scade entro 30 giorni, si rigenera: una riga INFO con la nuova
  impronta. Il controllo si fa all'avvio della sorgente **e a ogni nuova sessione**: un pannello acceso per più di un
  anno senza salvataggi non lo vedrebbe.
- I client temporanei (history, browse, euromap: `lib.rs:791`, `:976`, `:1252`) usano lo stesso soggetto, con OU =
  `cfg.id`. Oggi async-opcua mette nel CN l'`application_name` (`x509.rs:236`), e i client temporanei hanno «SWS
  Runtime (history)», «(browse)», «(euromap)». Il CN del certificato resta «SWS Runtime» anche per loro.
- Test (`cargo test -p sws-plugin-opcua`, in una tempdir): il certificato nuovo ha C=IT e nessun «Dublin», durata 5
  anni; un secondo avvio non lo rigenera; un certificato scaduto si rigenera; uno che scade fra 10 giorni si
  rigenera, uno che scade fra 60 no; un client temporaneo ha lo stesso soggetto (CN «SWS Runtime»).
- Documenti: il manuale T05 (`docs/manual/T05_opcua.md`) dice il soggetto nuovo, e che un certificato rinnovato ha
  un'impronta nuova: un server rigido lo mette fra i rifiutati finché qualcuno non lo approva. Prova: una sezione README
  del validatore «Security ▸ OPC UA client certificate» (IDE, su una copia con una sorgente OPC UA client).

### P11 — Chiusura

Con la definition of done verde: questo piano in `docs/archive/` con la riga nel README; la riga tolta da
`docs/plans/README.md`; una riga nel seme dello [schedulatore](semi/2026-11-18-schedulatore.md); le voci in
`docs/COLLAUDI_IN_SOSPESO.md` (validatore `v_p37`/`v_p38`, banco col teleruttore, OPC UA col T05, gli allarmi inibiti di
CasaDomotica); STATUS.md. Dopo il collaudo, la proposta per CasaDomotica (fascia sulla sorgente Solarman, inibizione
sull'allarme di comunicazione, allarme «produzione nulla di giorno»), applicata solo col sì e con la copia
`project.yaml.prima-assenza-prevista-<data>`.

## I rischi

- `giro_unita` e la riconnessione Modbus sono codice toccato il 17-12-2026 (prestito della porta, messa in servizio,
  timeout delle scritture). Il rischio è una regressione: i test di tolleranza e prestito restano verdi prima di P6.
- La regola di P4 vale per **tutti** gli allarmi con inibizione, anche nei progetti che ci sono già. Va detta nel
  CHANGELOG e nella NOVITA.
- Un tag della stessa sorgente nella condizione è circolare: con il valore tenuto il riposo non finisce finché il
  dispositivo non risponde. Il validatore lo dice.
- Gli allarmi su tag Incerti restano fermi: un allarme attivo al tramonto (per esempio SOC basso) resta attivo tutta
  la notte (`alarm.rs:953`, voluto).
- Un IDE più vecchio vede lo stato nuovo arancione «risponde, con errori», con il motivo «assenza prevista».
- Un runtime più vecchio ignora `expected_absence` senza dirlo: `ModbusTcpConfig`/`ModbusRtuConfig` non hanno
  `deny_unknown_fields`. Con un IDE più nuovo del pannello, il deploy riesce ma il riposo non vale. Il manuale lo dice.
- La fascia dipende dal fuso del container (`Timezone=local` nel quadlet), come la finestra di aggiornamento.
- Un cambio di `expected_absence` cambia il JSON della sorgente: il deploy a caldo e il salvataggio la riavviano.
- L'inverter di CasaDomotica era acceso di notte (misura del 07-11-2026). Lì l'assenza prevista serve soprattutto come
  tag «è notte» per gli allarmi. Il collaudo vero del silenzio è il banco.
- OPC UA: un certificato nuovo o rinnovato ha un'impronta nuova. Un server rigido lo rifiuta finché qualcuno non lo
  approva: il registro e il manuale T05 lo dicono.
- Più fasi toccano gli stessi file (CHANGELOG, NOVITA.yaml, `docs/manual`, `docs/COLLAUDI_IN_SOSPESO.md`): un commit
  per fase, e ogni fase rilegge questi file prima di scriverli.

## Il seme del 10-11-2026 (testo originale)

> Nato il 10-11-2026 da `Appunti.txt` (punti del 02-11, 03-11 e 07-11-2026), quando il maintainer
> ha chiesto di trasformare gli appunti in semi e piani e di eliminare il file.

**Stato: seme — decisione.** Quando questo lavoro comincerà, il primo passo è una sessione di plan
approfondita e dedicata, per sviscerarne tutti i dettagli. Qui ci sono l'idea, le misure e le
code rimaste, non un progetto.

> **Aggiornamento del 21-11-2026.** Il punto 1 (`enabled`) e il livello 2 del punto 2 (`tolerance_rounds` su Modbus)
> sono fatti nel piano [lock, Salva come, sorgenti, sandbox](../archive/2026-11-21-lock-salva-come-sorgenti-sandbox.md), ramo
> `feat/source-enabled`. Restano il livello 3 (l'assenza prevista, «solo quando…»), le code dell'inverter e il
> certificato OPC UA.

### L'idea

Una sorgente (un protocollo configurato nel progetto) oggi è sempre accesa. Non si può fermare
senza cancellarla, e non si può dire che un dispositivo manca per natura in certe ore (l'inverter
fotovoltaico di notte). Sono due facce della stessa domanda: **una sorgente va interrogata
«sempre / mai / solo quando…»?** L'appunto sulle assenze previste lo diceva da sé: «è la stessa
domanda dell'appunto sulle sorgenti disattivabili ("sempre / mai / solo quando…"): da trattare
insieme, come seme».

In coda a questo seme stanno due residui che riguardano sorgenti precise: le cose brevi rimaste
dal piano dell'inverter Solarman e il soggetto del certificato client OPC UA. Non sono parte della
domanda, ma la sessione di plan che la affronterà toccherà gli stessi file.

### 1. Le sorgenti non si possono disattivare senza cancellarle

Visto il 07-11-2026 dal collaudo della rc.3 della 2.26.0.

**Cosa c'è nel codice** (misurato il 07-11-2026, riverificato il 10-11-2026):

- `SourceDef` in `sws-runtime/crates/sws-core/src/project.rs` (enum alla riga 508) non ha un campo
  `enabled` su nessuna variante: Modbus TCP, Modbus RTU, OPC UA client, OPC UA server, MQTT, Home
  Assistant, S7, EtherNet/IP, host. L'unico modo per fermarne una è toglierla, e con lei se ne va
  la sua configurazione.
- Gli script globali ce l'hanno già: `GlobalScriptDef.enabled` (stesso file, riga 1954),
  con `#[serde(default = "bool_true")]`, default `true`, e il commento «When false, the script is
  loaded but never scheduled». Anche il generatore ha il suo `enabled`
  (`default_generator_enabled`, riga 406). Quello è il modello da copiare: con
  `#[serde(default = "bool_true")]` i progetti esistenti non cambiano.

**Da decidere quando lo si fa:**

- cosa succede ai tag della sorgente spenta: qualità «non collegata» o stale, non valori vecchi
  mostrati come buoni;
- cosa dice il tag `<sorgente>.disponibile` di una sorgente spenta;
- se il validatore deve ancora controllare i tag di una sorgente spenta;
- l'interruttore nell'IDE: nell'elenco delle sorgenti, e uguale nel pannello proprietà.

Stima del 07-11-2026: «ramo piccolo-medio: runtime, IDE, validatore, NOVITA».

### 2. Dispositivi che mancano per natura (l'inverter di notte): livelli 2 e 3

Visto il 07-11-2026.

**Il livello 1 è fatto**, sul ramo `fix/registro-log` (rc.4, commit `eb4bad70`): un'assenza si dice
una volta, poi la sorgente si interroga ogni 60 s. In dettaglio (da `STATUS.md`, rc.4): un timeout
si dice al terzo giro muto, il ritorno si scrive con la durata, un dispositivo assente da 5 minuti
viene interrogato ogni 60 s, la stessa caduta di sessione (tutti i protocolli) si riscrive solo
dopo un'ora.

**Misurato sul TC620 il 07-11-2026 alle 17**: l'inverter ZCS non era spento; la chiavetta Solarman
perdeva una risposta ogni 30-90 s.

**Il difetto che resta**: ogni risposta persa porta ancora i tag a `Bad` per un giro. È
`marca_bad` in `leggi_giro`, in `sws-runtime/crates/sws-plugin-modbus/src/lib.rs` (il 10-11-2026:
`marca_bad` alla riga 274, `leggi_giro` alla riga 383, chiamate alle righe 450, 456, 464, 492, 505).
Il risultato è uno storico con buchi e riquadri che lampeggiano.

**Livello 2 — tolleranza per giri.** Un tag tiene l'ultimo valore per qualche giro, segnato come
non aggiornato, prima di diventare `Bad`. Per i contatori (energia del giorno, energia totale) un
«tieni l'ultimo valore» anche di notte, quando l'inverter è spento davvero. Gli allarmi si possono
già inibire con `<sorgente>.disponibile`.

**Livello 3 — l'assenza prevista.** Dichiarata nella sorgente: una fascia oraria, o una condizione
su un tag (per esempio potenza fotovoltaica a zero). Mentre vale: niente avvisi nel registro,
stato «a riposo» grigio, allarmi fermi.

### Le opzioni già visibili (per i punti 1 e 2 insieme)

Sono le strade viste il 10-11-2026 scrivendo il seme, non una scelta:

1. Un solo campo `enabled: bool` sulle sorgenti (come gli script globali). Risolve il punto 1,
   non il punto 2.
2. Un campo con tre valori — «sempre», «mai», «solo quando…» — dove «solo quando» porta una fascia
   oraria o una condizione su un tag. Copre il punto 1 (con «mai») e il livello 3 del punto 2 in
   una sezione sola del pannello proprietà (regola «una sezione per dato» di `CLAUDE.md`).
3. Il livello 2 (tolleranza per giri, «tieni l'ultimo valore») è indipendente dalle prime due: è
   un parametro della sorgente o del tag, e può venire prima o dopo.

### 3. Code dell'inverter Solarman

Cose brevi rimaste il 02-11-2026 alla chiusura del piano
[Inverter Solarman](../archive/2026-11-01-inverter-solarman.md), uscito nella 2.24.0. Il seme
gemello sugli inverter SunSpec è [2026-11-02-inverter-sunspec.md](abbandonati/2026-11-02-inverter-sunspec.md) (abbandonato il 17-12-2026).

- **I segni di giorno.** Il segno di `grid_power` in immissione e di `battery_power` in carica
  sono confermati solo di notte (prelievo dalla rete, batteria ferma). Da guardare di giorno nella
  pagina Energy di CasaDomotica. Se un verso è sbagliato, si corregge la scala nella ricetta
  `scripts/inverter/ricette/sofar_hyd_es.yaml` (il 10-11-2026: `grid_power` con `scala: -10` e la
  nota «l'immissione è da vedere di giorno»; `battery_power` con `scala: 10` e la nota «la carica è
  da verificare di giorno»).
- **L'allarme «produzione nulla di giorno»** vuole l'ora del giorno (o l'alba e il tramonto)
  dentro una condizione di allarme. Oggi non c'è. È la stessa esigenza del livello 3 del punto 2
  (una condizione che vale solo in certe ore).
- **La discovery MQTT di Home Assistant** (`homeassistant/sensor/.../config`) per la
  pubblicazione: oggi Home Assistant va configurato a mano sul topic `inverter/<id>/state`.
- **`inverter_alert_message` (registro `0x022B`)** vale 128 e la mappa lo tratta come
  enumerazione senza quel valore. Forse è a bit, come `faults_1..5`. Da verificare su un documento
  Sofar prima di cambiarlo. Il 10-11-2026 il registro sta in
  `catalogo/dispositivi/sofar/_hyd_es.json` (`indirizzo: 555`, gruppo `diagnostics`, con `testi.voci`
  da 0 in su); i `faults_1..5` sono dichiarati `modo: bit` nella ricetta.
- **«Dal catalogo» crea la variabile con lo storico spento.** Per un inverter i punti del gruppo
  `main` andrebbero storicizzati (in CasaDomotica è stato acceso a mano). Proposta da decidere: un
  campo «storico» per gruppo nel catalogo. Il 10-11-2026 il default è `history: false` in
  `sws-editor/src/config/sorgenti/daCatalogo.ts` (riga 277).
- **La chiavetta chiude la connessione.** Il 02-11-2026 alle 05:53 la chiavetta ha chiuso la
  connessione dopo tre minuti di timeout a raffica. Vale la pena guardare in CasaDomotica i
  contatori `<sorgente>.diagnostics.*` nei primi giorni (`timeouts`, `bad_replies`, `implausible`,
  pubblicati dal plugin Modbus). È lo stesso fenomeno misurato il 07-11 al punto 2.

### 4. Il soggetto del certificato client OPC UA

Visto il 03-11-2026 col tutorial T05 (`docs/manual/T05_opcua.md`).

Il certificato client OPC UA di SWS (`opcua-pki/<sorgente>/own/cert.der`) si presenta come
«C=IE, ST=Dublin, O=SWS Runtime». Sono i valori di esempio di async-opcua: `DEFAULT_COUNTRY` e
`DEFAULT_STATE` in `async-opcua-crypto`, file `x509.rs` (il 10-11-2026, versione 0.18.0, righe
37-38: `"IE"` e `"Dublin"`), usati da `create_sample_keypair(true)`. In SWS la chiamata è in
`build_client_builder`, `sws-runtime/crates/sws-plugin-opcua/src/lib.rs` (righe 165-176), con
`.application_name("SWS Runtime")`; la cartella `opcua-pki` è impostata per progetto da
`set_pki_root` in `sws-runtime/crates/sws-web/src/projects.rs`.

Per avere dati veri (paese, organizzazione, magari il nome del pannello) bisogna generare noi la
coppia di chiavi con un `X509Data` nostro e scriverla nella PKI prima di creare il client.

È solo estetica, ma è quello che legge chi deve fidarsi di SWS sul server.
