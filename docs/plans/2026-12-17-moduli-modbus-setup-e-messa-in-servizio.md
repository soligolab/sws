# I moduli Modbus: leggere il setup vero, «Applica ora» e la «Messa in servizio»

> **Stato: verifica — codice fatto, collaudo al banco in corso** (MS-1, MS-2 ed EM-2 passate il 18-12-2026; MS-3 in
> parte; MS-3b, MS-4, MS-5 e MS-6 da fare). Sessione di plan del 17-12-2026, approvata dal maintainer lo stesso giorno.
> Ramo `feat/modbus-messa-in-servizio`, annidato su `feat/catalogo-2000-35-021`: in `main` con lo squash `ca2bfc06`
> (17-12-2026), nella dev.52. Le fasi D5 e D6 del 18-12 stanno su `feat/link-remoto`. Nato dal seme del 06-12-2026, che
> resta in fondo a questo file.

## Stato delle fasi (18-12-2026)

| Fase | Cosa | Stato | Commit |
|---|---|---|---|
| 0 | timeout delle scritture dei tag | fatta | `20bf6fb8` |
| 1 | «Leggi dal modulo» | fatta; EM-3 passato al banco | `224c7edd`, `bd4f2192` |
| 2 | «Applica ora» | fatta | `d1975a12` |
| 3 | blocco `modbus.messa_in_servizio` del catalogo | fatta | `85f3b35d` |
| 4 | messa in servizio allo stesso baud del bus | fatta | `8ab0483f` |
| 5 | prestito della porta e finestra | fatta | `af4fcc23`, `04cb020b` |
| — | documenti: T04 §5, API Reference, README di `sws-validator`, CHANGELOG, NOVITA, collaudi MS-1…MS-6 | fatta | il commit dei documenti |
| D5 | decisione 9 del 18-12: il disegno dei dip come il manuale del modulo (2300.35.219 §7.1) | fatta il 18-12-2026 (ramo `feat/link-remoto`), voce MS-3b | `3740a6fd` |
| D6 | anomalie 1 e 2 del collaudo del 18-12: il deploy a caldo e il Save dall'IDE locale con una sessione del progetto | fatta il 18-12-2026 (ramo `feat/link-remoto`), voci HD-8 e HD-9 | `3d1809f2` |
| D10 | decisione 19 del 18-12: il manuale del 2000.35.021 è il 2300.35.219 ovunque | fatta il 18-12-2026 (ramo `feat/link-remoto`) | `e88dcab0` |
| — | collaudo al banco: MS-1, MS-2, EM-2 passate; MS-3 in parte; MS-3b, MS-4…MS-6 da fare | in corso | — |

**Il 18-12-2026:**

- **Collaudo della dev.52** sul plx800-a-p3-c6-084dcf: EM-2, MS-1 e MS-2 passate (confermate dal maintainer). MS-3 va
  bene a vista; Annulla senza scritture e i valori in sola lettura si confermano con MS-4. MS-4, MS-5 e MS-6 sono
  rimandate: Mauro le prova dal vivo con i 3 dispositivi nuovi del banco. Il Save dell'IDE locale non arrivava al
  pannello: è corretto nella fase D6 (ramo `feat/link-remoto`, `3d1809f2`, voci HD-8 e HD-9).
- **Decisione 9 del maintainer**: accanto alla scelta dei dip, la finestra disegna i dip come il manuale del modulo
  (2300.35.219 §7.1). Fatta nella fase D5 (ramo `feat/link-remoto`, `3740a6fd`): chiavi facoltative `dip`, `dip_dopo` e
  `dip_nomi` nel blocco `messa_in_servizio` del catalogo, componente `DipSwitch.tsx`, voce MS-3b.
- **Decisione 19 del maintainer**: il manuale del 2000.35.021 è il **2300.35.219**, ovunque. Il numero
  «2300.10.219-RevA» era sbagliato. Fase D10 (ramo `feat/link-remoto`): corretti la tabella delle immagini in
  `catalogo/dispositivi/pixsys/README.md`, questo piano (§«Il modulo, dal manuale») e la voce del 17-12-2026 in
  `CHANGELOG.md`. Il JSON del catalogo, il manuale T04 e i collaudi dicevano già 2300.35.219. Il 2300.10.265 degli
  MCM260X è un altro manuale e resta.

**I punti aperti:**

- **Il collaudo al banco**, voci MS-3, MS-3b, MS-4, MS-5 e MS-6 di `docs/COLLAUDI_IN_SOSPESO.md`. La dev.52 sul
  plx800-a-p3-c6-084dcf ha già le rotte di MS-3…MS-6. MS-3b (il disegno dei dip, fase D5) chiede l'IDE della dev.53.
  Poi `/test-changes`.
- **La risposta del 2000.35.021 al salvataggio 0xC1C0** non è nota: risposta normale, oppure nessuna risposta. La
  finestra gestisce i due casi («salvataggio incerto»); MS-4 lo annota.
- **`id_macchina` = 7** viene dalla lettura al banco, non dal manuale. Un altro lotto del modulo può dare un altro
  valore: la prova d'identità lo direbbe «un altro modello».
- **«Applica ora» sul 2000.35.021 non salva in memoria**: il configuratore non manda 0xC1C0. Senza 0xC1C0 la prova 3
  del banco ha perso indirizzo e baud alla riaccensione; per gli altri parametri non è provato. Il runtime riscrive i
  parametri gestiti del progetto salvato alla sessione seguente. Da decidere se il catalogo deve dichiarare un
  salvataggio anche per il setup.
- **Il suggerimento di «Usa i valori del modulo»** (`cfg.modbusSetupUsaModuloHint`, it ed en) non dice ancora che copia
  solo i parametri gestiti (`bd4f2192`).
- **`docs/plans/2026-12-05-valori-live-dei-dispositivi.md`** dice Operator per la lettura di prova; sul pannello la
  rotta è Admin. Da allineare.
- **Lo squash** è fatto: `ca2bfc06` in `main` il 17-12-2026, nella dev.52. D5 e D6 arrivano in `main` con lo squash
  di `feat/link-remoto`, nella dev.53.
- I semi nati dal piano: [istanza IDE che scrive il setup](semi/2026-12-17-istanza-ide-scrive-il-setup-dei-moduli.md),
  [messa in servizio degli MCM260X](semi/2026-12-17-messa-in-servizio-mcm260x.md). La riaccensione automatica sta nel
  [piano del banco](2026-12-09-banco-cicli-alimentazione-plx800.md).

## Context

- Il seme [configuratore dei moduli](#il-seme-06-12-2026-allargato-il-17-12-2026) chiede due
  cose: all'apertura la scheda del dispositivo legge dal modulo i valori veri del setup, e un pulsante «Applica ora»
  li manda senza riavvio. Il 17-12-2026 il maintainer l'ha allargato con l'analizzatore Pixsys 2000.35.021. Questo
  modulo si configura con i dip in una posizione di setup, che vale solo all'accensione: indirizzo 1, a 9600 o a
  38400 baud. In setup si scrivono indirizzo, baud e parità, si salva con 0xC1C0, si mettono i dip a 0-0 e si
  riaccende il modulo.
- Le prove al banco del 17-12-2026 confermano il manuale:
  - i dip contano solo all'accensione;
  - senza 0xC1C0 la scrittura si perde;
  - col salvataggio, il modulo usa i valori nuovi solo dopo la riaccensione.
- La lettura del codice (cinque agenti, mappe in `tmp/messa-in-servizio/`) ha trovato due difetti:
  - **Una scrittura di tag su RTU non ha timeout** (`scrivi`, `sws-plugin-modbus/src/lib.rs:705,724,774,786`). Un
    modulo muto blocca il bus per sempre e i tag restano buoni. È un dato vecchio mostrato come buono, quindi passa
    davanti.
  - Il configuratore offriva i parametri f32. **Già corretto** sul ramo `feat/catalogo-2000-35-021` (`55bd6d87`).
- Le decisioni del maintainer (17-12-2026):
  - **La porta in prestito:** a bus attivo, il runtime presta la porta. Il bus si sospende al massimo 5 minuti, poi
    riparte da solo.
  - **I valori scritti vengono dal progetto:** l'indirizzo del dispositivo, il baud e la parità del bus.
  - **Il ruolo è Admin.**
  - **Il ramo è annidato**, sopra `feat/catalogo-2000-35-021`.

## Ramo e file del piano

- Ramo `feat/modbus-messa-in-servizio`, annidato su `feat/catalogo-2000-35-021`.
- Il seme passa in `docs/plans/` con `git mv`, col nome `2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md`. Il
  testo del seme resta in fondo, e sopra va questo piano. Il file cambia riga: tolta da `docs/plans/semi/README.md`,
  aggiunta in `docs/plans/README.md`. I rimandi si correggono con `grep`.
- Ultracode acceso. Le fasi 0-2 sono sequenziali e piccole, le faccio io. Le fasi 3-5 sono larghe: un workflow con
  implementazione e revisore avversario.

## Fase 0 — il timeout delle scritture dei tag (correzione urgente, commit a sé)

- In `scrivi` e `scrivi_bit_di_registro` (`lib.rs:674-790`) ogni chiamata a `Dispositivo` (FC05/06/15/16 e la
  lettura del read-modify-write) passa da `tokio::time::timeout(u.timeout, …)`, come le letture del giro
  (`lib.rs:475,541`).
- Allo scadere la scrittura non si ripete. Va nel log, conta in `Diagnostica`, e il giro continua.
- Dopo un timeout la sessione RTU si chiude e si riapre: i byte tardivi non diventano la risposta alla domanda dopo
  (`tokio-modbus` controlla solo lo slave id). Su TCP vale lo stesso timeout.
- Test in `sws-plugin-modbus/src/tests.rs`, con il `Finto` muto: la scrittura non blocca il giro dopo.
- CHANGELOG «Corretto», NOVITA IT+EN.

## Fase 1 — «Leggi dal modulo» nel configuratore (solo IDE)

- Un hook `useVoceCatalogo(modello)` porta la voce completa del catalogo nella card. Oggi `SetupModulo` la chiede da
  solo (`DispositiviModbus.tsx:381-386`). La card la passa a `SetupModulo` e alla finestra della fase 5.
- `SetupModulo` (`DispositiviModbus.tsx:369-418`):
  - all'apertura fa **una** lettura di prova (`api.modbusTestRead`, righe da `parametriSetup`);
  - accanto a ogni tendina mostra il valore del modulo, con un segno dove non è quello del progetto;
  - il pulsante «Usa i valori del modulo» cambia solo la bozza, e il Save resta uno (regola 4 dell'editor).
  Nessuna modifica al runtime.
- i18n `cfg.modbusSetup*`. Test: estendere `setupModuloCard.test.tsx`.

## Fase 2 — «Applica ora»

- **Runtime.** `test_read::Job` diventa un enum: `Leggi(TestRead)` come oggi, `Setup{unit_id, timeout, parametri}`
  e `Operazioni{…}` (fase 4). Una variante di `applica_setup` restituisce l'esito per parametro: uguale, scritto
  (vecchio → nuovo), rifiutato, nessuna risposta. Il log di oggi resta. Senza un bus attivo, la sessione temporanea
  è quella di `read_rtu` / `read_tcp`.
- **Web.** La rotta `POST /api/sources/modbus/setup` va accanto a `/api/sources/modbus/read`
  (`modbus_test_read.rs`), con il gemello `/api/remote/sources/modbus/setup` (`remote.rs`, riga di documentazione
  `{base}/api/...` per la guardia `router.rs:16221`).
  - Il ruolo è **Admin** su tutti e tre i router; il test va accanto a `the_firewall_routes_stay_admin`.
  - Una riga nel registro (`remote.impianto`) con l'utente.
  - Nel cloud senza pannello la risposta è 409, come la lettura.
  - Una seconda richiesta sullo stesso endpoint mentre la prima è in corso riceve 409.
- **IDE.**
  - In `SetupModulo` il pulsante «Applica ora» manda il setup della **bozza**, come la lettura di prova manda il bus
    della bozza. Sotto ogni parametro c'è l'esito. Il pulsante si vede solo per Admin
    (`authRole === "Admin"`, come `AlberoConfigurazione.tsx:413`).
  - Sugli MCM260X (`setup_ritardato`) l'avviso dice di non spegnere il modulo per 10 s.

## Fase 3 — il blocco `modbus.messa_in_servizio` del catalogo

Il blocco va nel file del modello, accanto a `setup_ritardato`, e i registri si nominano per `nome`. Per il
2000.35.021:

```json
"messa_in_servizio": {
  "registri": { "indirizzo": "indirizzo_modbus", "baud": "baudrate", "parita": "parita" },
  "codifica_baud": { "0": 1200, "1": 2400, "2": 4800, "3": 9600, "4": 19200, "5": 38400, "6": 57600, "7": 115200 },
  "codifica_parita": { "0": {"parity": "N"}, "1": {"parity": "O"}, "2": {"parity": "E"} },
  "salva": [ { "registro": "comando", "valore": 49600 } ],
  "effetto": "riaccensione",
  "identita": { "registro": "id_macchina", "valore": 7 },
  "modi": [
    { "id": "dip_1_0", "unit_id": 1, "seriale": {"baud_rate": 9600, "parity": "N", "data_bits": 8, "stop_bits": 1},
      "prima": {"it": "Spegni il modulo, metti i dip a 1-0 e riaccendilo", "en": "…"} },
    { "id": "dip_1_1", "unit_id": 1, "seriale": {"baud_rate": 38400, "parity": "N", "data_bits": 8, "stop_bits": 1},
      "prima": {"it": "Spegni il modulo, metti i dip a 1-1 e riaccendilo", "en": "…"} },
    { "id": "attuali" }
  ],
  "dopo": {"it": "Spegni il modulo, metti i dip a 0-0 e riaccendilo", "en": "…"}
}
```

- **`check_catalogo.sh`**, sezione 2:
  - i nomi esistono e sono `rw` (per `identita` basta che esistano);
  - le chiavi delle codifiche coincidono con quelle di `valori`;
  - i bps sono standard, la parità è N/O/E, gli `unit_id` vanno da 1 a 247;
  - i testi hanno le due lingue, il blocco vale solo con `rtu`;
  - le chiavi sconosciute si rifiutano.
- **Gli altri file:**
  - il tipo TS in `types/index.ts` (`VoceCatalogo.modbus`);
  - un test in `catalogo.rs`: il 2000.35.021 espone il blocco. Il loader non cambia, perché passa l'header com'è;
  - un punto in HOWTO §22;
  - nel JSON, la descrizione dei dip si accorcia.

## Fase 4 — la messa in servizio allo stesso baud del bus (dentro la sessione)

- **L'IDE compila la ricetta** con indirizzi numerici e valori. Il runtime il catalogo non lo legge, come oggi col
  setup. La ricetta contiene:
  - l'indirizzo e la seriale attuali: dal modo scelto, o `attuali` = l'indirizzo del dispositivo e il bus;
  - i valori da scrivere, sempre dal progetto: `unit_id` del dispositivo, codici di baud e parità del bus. Se il bus
    ha un baud o una parità senza codice, l'IDE rifiuta;
  - le scritture di salvataggio e la lettura d'identità.
- **Il job `Operazioni` nella sessione:**
  1. lettura d'identità;
  2. FC06 uno alla volta, nell'ordine indirizzo, baud, parità. Il registro 40004 in mezzo non si tocca;
  3. FC06 del salvataggio;
  4. l'esito per passo.

  Ogni passo ha il suo timeout. Si usa quando la seriale attuale è quella del bus.
- **Protezione.** Il runtime rifiuta quando il progetto ha già un altro dispositivo all'indirizzo attuale sullo stesso
  bus e allo stesso baud. La finestra chiede anche la conferma «in setup c'è solo il modulo nuovo».
- **Verifica dopo la riaccensione:** la lettura di prova all'indirizzo nuovo, ogni 2 s, per al massimo 2 minuti, con
  «Riprova».
- **La rotta** `POST /api/sources/modbus/messa-in-servizio`, col gemello remoto. È Admin, ha il registro e la regola
  dei 409 della fase 2.

## Fase 5 — il prestito della porta (baud diverso) e la finestra

- **Runtime, il prestito.** Nella chiusura di `run_rtu` (`lib.rs:1357-1377`) c'è un job `Presta{rilasciata,
  riprendi}`.
  - La sessione chiude la porta e segnala.
  - La chiusura aspetta `riprendi`, al massimo 5 minuti, poi riapre senza passare da `Err` e da `alla_caduta`.
  - Durante il prestito:
    - i tag del bus sono Incerti;
    - `Collegamento` ha un valore nuovo, `InMessaInServizio`, che il pallino della card mostra (un IDE vecchio lo
      mostra come sconosciuto);
    - una lettura di prova riceve «bus in messa in servizio» senza aprire la porta.
  - Il job delle operazioni apre la tty con la seriale temporanea, svuota il buffer, esegue la ricetta, chiude e dà
    `riprendi`.
  - Un `reload` durante il prestito (deploy, PUT sources) aspetta la fine del prestito. Il supervisore tiene l'elenco
    dei bus prestati (`source_supervisor.rs:289`).
- **Runtime, senza bus attivo:** la porta temporanea di `read_rtu` (`test_read.rs:366-378`), con la seriale della
  ricetta. Se la porta è occupata da un altro processo (EBUSY), il messaggio lo dice chiaro.
- **IDE, la finestra** `MessaInServizioModal.tsx`, con la logica pura in `messaInServizio.ts` e lo schema di
  `CatalogoDispositiviModal`. Il pulsante sta nell'intestazione della card, solo per Admin, se il catalogo ha il
  blocco e il bus è RTU. I passi:
  1. **Modo:** dip 1-0, dip 1-1, oppure «indirizzo e baud attuali». I valori da scrivere si mostrano in sola
     lettura; Annulla non scrive niente.
  2. **Istruzione `prima`:** per esempio spegni il modulo, metti i dip e riaccendi. Poi «Fatto».
  3. **Prova d'identità** con i parametri attuali.
  4. **Scrittura e salvataggio,** con l'esito per passo.
  5. **Istruzione `dopo`:** dip a 0-0 e riaccensione. Poi «Fatto».
  6. **Verifica** con il bus. Se ci sono parametri nuovi, il bus usa quelli del progetto.

  Durante una scrittura la finestra non si chiude con Esc né con un clic fuori. La lettura live della tabella resta
  in pausa mentre la finestra è aperta.

## Fuori dal piano (diventano semi)

- **Un'istanza IDE che raggiunge il bus scrive già il setup** (`SourceDef::sola_lettura`, `project.rs:4405`): è una
  domanda d'architettura.
- **La riaccensione automatica col contattore del banco** (piano PowerCycleBench).
- **La messa in servizio degli MCM260X** (indirizzo 1 a 57600 di fabbrica, area 2004-2006): oggi non è nel catalogo
  e non è provata al banco.

## Documenti

- `docs/manual/T04_modbus.md`: il configuratore, «Applica ora», la messa in servizio.
- `docs/manual/13_api_reference.md`: le rotte nuove e i loro gemelli remoti.
- HOWTO §22.
- `examples/templates/sws-validator/README.md`: «Applica ora» col simulatore pymodbus TCP già usato lì.
- CHANGELOG, NOVITA IT+EN, STATUS.
- `docs/COLLAUDI_IN_SOSPESO.md`: voci MS-1… sul banco plx800-a-p3-c6-084dcf.

## Verifica

- **Ogni fase:** `cargo check`, `cargo clippy -D warnings`, `cargo test`, `pnpm build`, `tsc`, `pnpm lint`,
  `vitest`, `check_static.sh` (lo script `tmp/n2/checks.sh`).
- **Rust:**
  - timeout della scrittura;
  - `Setup` e `Operazioni` attraverso la sessione;
  - ordine FC06, con il registro 3 mai scritto;
  - prestito: rilascio, ripresa, ripresa da sola allo scadere, lettura rifiutata durante il prestito;
  - ruoli Admin delle rotte;
  - guardia dei gemelli.
- **vitest:**
  - lettura all'apertura e segno di differenza;
  - «Applica ora» con l'esito;
  - la ricetta: codici, rifiuto di un baud senza codice, conflitto d'indirizzo;
  - i passi della finestra;
  - la pausa della lettura live;
  - la parità i18n.
- **Banco**, col maintainer ai dip; ogni scrittura con il suo sì. Il bus del progetto sul plx800-a-p3-c6-084dcf
  è a 9600 con il 2000.35.021 all'indirizzo 1:
  - lettura del setup all'apertura;
  - messa in servizio «attuali» verso l'indirizzo 2;
  - messa in servizio con i dip 1-1 (38400) e il bus a 9600, quindi col prestito della porta;
  - ritorno all'indirizzo 1.
- **Collaudo** con `/test-changes`. Nessuno squash e nessun push senza il sì del maintainer.

## Il seme (06-12-2026, allargato il 17-12-2026)

> **Stato: seme — decisione.** Nato il 06-12-2026. Richiesta del maintainer, per Modbus (almeno): la funzione di
> configurazione esiste, per esempio per **configurare gli ingressi analogici**, e va completata in due punti:
> 1. «serve che all'apertura **legga il dato reale** e aggiorni i **menù a tendina**»;
> 2. «serve un **pulsante per forzare l'invio**, che ora avviene solo al riavvio dell'impianto».
>
> **Allargato il 17-12-2026** con la **messa in servizio** dei moduli che si configurano con i dip switch (il caso
> dell'analizzatore Pixsys 2000.35.021): vedi la sezione in fondo.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

### Le misure di oggi (06-12-2026)

- Il piano archiviato [configuratore moduli](../archive/2026-10-04-configuratore-moduli.md) (decisione del
  25-10-2026): il progetto dice com'è configurato ogni modulo, e il runtime, **a ogni sessione**, scrive solo le
  differenze (`applica_setup` in `sws-plugin-modbus/src/lib.rs`).
- Nell'IDE la sezione `SetupModulo` (`config/sorgenti/DispositiviModbus.tsx`) mostra un menù a tendina o un campo per
  ogni parametro del gruppo «configurazione» che il catalogo dichiara scrivibile (`setupModulo.ts`). I valori che
  mostra sono quelli **del progetto** (`d.setup`), non quelli che il modulo ha adesso.
- Quindi oggi: il menù può dire una cosa e il modulo averne un'altra, e per mandare il valore bisogna riavviare la
  sorgente.
- La lettura di prova (fase 1 dei [valori live](2026-12-05-valori-live-dei-dispositivi.md), `LetturaProva`) legge
  già registri senza creare tag: è il punto da cui partire per la lettura del setup.

### L'idea

- **All'apertura** della scheda del dispositivo, l'IDE legge dal modulo i registri di configurazione e porta i menù a
  tendina sul valore vero. Un segno dice dove il valore del progetto e quello del modulo differiscono.
- **Un pulsante «Applica ora»** manda subito al modulo le differenze, senza riavviare l'impianto, e mostra l'esito
  per parametro.

### Da decidere nella sessione di plan

- Se il menù mostra il valore del modulo, quello del progetto, o tutti e due (con la differenza evidenziata).
- Chi vince quando differiscono, e se la lettura può riscrivere il progetto («prendi i valori del modulo»).
- La scrittura a comando passa dal bus in marcia (una sola sessione sulla seriale) e rispetta il ritardo di 10 s del
  salvataggio in memoria per gli MCM260X (`setup_ritardato`).
- Il ruolo che può forzare l'invio (la scrittura su un modulo vero è un'azione di impianto).
- Cosa succede nel cloud: la richiesta va al pannello, come la lettura di prova.
- Se vale solo per Modbus o anche per i protocolli che avranno un setup.

### Il caso nuovo: la messa in servizio con i dip switch (17-12-2026)

Richiesta del maintainer del 17-12-2026, per l'analizzatore di rete Pixsys 2000.35.021: «il dispositivo ha due
baudrate usati per configurarlo sempre sull'indirizzo 1, 9600 e 38400, poi una volta configurato ID e BAUDRATE
bisogna mettere i dip a 00. […] possiamo studiare un meccanismo da usare in queste situazioni, una funzione di setup
del dispositivo modbus». Il seme quindi si allarga: non solo «leggi e applica», anche **la messa in servizio**.

#### Il modulo, dal manuale (2300.35.219, §7.1)

| Dip | Il modulo usa |
|---|---|
| 0-0 | indirizzo, baud e parità scritti nella EEPROM (registri 40003, 40005, 40006) |
| 1-0 | indirizzo 1, 9600 baud |
| 1-1 | indirizzo 1, 38400 baud |

- Il manuale dice: «Any change made by dip-switch requires to switch off the power supply». La procedura del manuale:
  scrivere i registri, salvare con il registro COMMAND (40252 = 0xC1C0, 49600), spegnere, mettere i dip a 0-0,
  riaccendere.
- Il maintainer pensava che il passaggio dei dip a 00 valesse subito. La prova al banco del 17-12-2026 dà ragione
  al manuale (vedi sotto).

#### Le prove al banco del 17-12-2026

- Banco: plx800-a-p3-c6-084dcf, seriale `/dev/ttyCOM2`. Il modulo misura l'alimentazione **in continua a 24 V** dei
  prodotti sotto test; il carico va in on-off.
- Il modulo risponde solo a indirizzo 1 e 9600 baud. Holding 40001-40014: 7, 34, 1, 1, 3 (9600), 0, 10, 2, TV 1.0,
  TA 1.0, 506 (registro 40013, non documentato), 50.
- La posizione dei dip non si vede da software: la EEPROM ha gli stessi valori della posizione 1-0.
- Il baud di fabbrica del manuale è 2400 (valore 1); il modulo ha 9600 (valore 3).
- A carico acceso: 25,52 V, 0,455-0,484 A, P 12,26-12,98 W, S 11,62-12,34 VA, cos φ 1, f 0 Hz (continua).
  Confermati l'ordine dei float `cdab` (la copia MSW-first da 40133 coincide) e la scala della corrente (mA).
- Da capire, forse con Pixsys: in continua P supera S del 5 %; lo stato (40072) vale sempre 128, bit 7 «riservato».
- Le prove di scrittura, una alla volta, con il maintainer ai dip:
  1. dip da 0-0 a 1-1 a modulo acceso: il modulo resta a 9600. **I dip si leggono solo all'accensione.**
  2. spento e riacceso con 1-1: risponde a indirizzo 1, 38400.
  3. in setup, scritti indirizzo 2 e baud 19200 **senza** 0xC1C0; dip a 0-0 e riacceso: torna a 1 e 9600.
     **Senza il salvataggio la scrittura si perde.**
  4. in setup 1-0, scritti indirizzo 2, baud 19200 e **0xC1C0**; dip a 0-0 e riacceso: risponde a indirizzo 2,
     19200. **La procedura del manuale è confermata.**
  5. con i dip a 0-0, a indirizzo 2 e 19200, scritti indirizzo 1, baud 9600 e 0xC1C0: il modulo resta a 2 e
     19200 fino alla riaccensione, poi risponde a 1 e 9600. **Con indirizzo e baud noti, i dip non servono:** si
     scrive, si salva e si riaccende.
- Alla fine il modulo è come all'inizio: indirizzo 1, 9600, dip 0-0 (prima erano a 1-0).

#### Perché oggi non basta

- Il configuratore esclude proprio indirizzo, baud e parità (`"setup": false` nel catalogo): scritti sul bus in
  marcia, spezzerebbero la comunicazione.
- La messa in servizio parla con parametri **temporanei** (indirizzo 1, 9600 o 38400), diversi da quelli del bus.

#### L'idea

- Una procedura guidata **«Messa in servizio»** nella scheda del dispositivo. Il catalogo la descrive, per esempio
  `modbus.messa_in_servizio`: i parametri temporanei possibili, i registri da scrivere, la codifica del baud, il
  comando di salvataggio, le istruzioni per l'operatore prima e dopo.
- I passi:
  1. l'operatore mette i dip in setup (1-0 o 1-1);
  2. il runtime apre una sessione temporanea all'indirizzo 1 e al baud scelto, e scrive ID, baud e parità;
  3. il runtime manda il comando di salvataggio, se il catalogo lo dichiara;
  4. l'operatore mette i dip a 0-0 e **spegne e riaccende il modulo** (obbligatorio, prova al banco);
  5. il runtime rilegge con i parametri nuovi e dice l'esito.
- Una seconda strada, senza dip: se indirizzo e baud attuali sono noti, il runtime scrive, salva e chiede solo di
  riaccendere il modulo. Fino alla riaccensione il modulo resta raggiungibile con i parametri vecchi.

#### Da decidere nella sessione di plan (in più)

- La sessione temporanea sulla stessa seriale del bus in marcia: pausa del bus, cambio di baud, ripresa.
- Un altro modulo all'indirizzo 1 sullo stesso bus: la messa in servizio va fatta con il solo modulo nuovo collegato?
- Un modello generico per altri moduli con i dip o con un registro di «salva».
- Se «Applica ora» e «Messa in servizio» sono una funzione sola con due modi.
- Come il runtime sa che il modulo è stato riacceso (l'operatore conferma, oppure il runtime riprova la lettura).
