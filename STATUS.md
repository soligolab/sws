# SWS — Current Status

> Session-to-session memory. Leggi all'inizio di ogni sessione, aggiorna alla fine.
>
> Ambienti di test: vedi [docs/TEST_SETUPS.md](docs/TEST_SETUPS.md) (casa, dev server, dispositivi Yocto).
>
> **Pulizia 2026-07-27**: rimossi i task già chiusi e le sezioni di verifica ormai superate; le sessioni mergiate **e** verificate fino al 2026-07-09 sono compresse in «Storico». Il dettaglio integrale resta in `CHANGELOG.md` e nella history git.
>
> **Pulizia 2026-09-06**: le sessioni di luglio e agosto (2026-07-30 → 2026-08-23, comprese le ~76
> voci del blocco «Release 2.1.0») e le sezioni di settembre già superate sono spostate **integrali**
> in [`docs/history/STATUS-2026-07_08.md`](docs/history/STATUS-2026-07_08.md) — una riga ciascuna
> resta in «Storico». Qui vive solo ciò che serve a riprendere il lavoro.

## ▶ Riprendere da qui — la dev.53 è in `main`, costruita e pushata; il gateway del cloud gira la dev.53 (2026-12-19 mattina, `ut1-HP-EliteBook-850-G6`)

**Finalizzata.** `main` e il tag `2.28.0-dev.53` sono su origin (push chiesto da Mauro il 18-12 alle 22:10).

- **Squash in `main`**, nell'ordine e col controllo degli alberi, poi i rami eliminati: `fix/sito-legale` →
  `4bcf58df`, `feat/avvisi-dipendenze` → `1eb2fb59`, `feat/assenza-prevista` → `74029852`, `fix/sito-pagine` →
  `50697e5c`, `feat/link-remoto` → `76396e88`. Versione: `chore(dev): 2.28.0-dev.53` `0840ea6e`, col tag.
- **Immagini** (`build_dev.sh --tutte --push`, 53 min): `ghcr.io/soligolab/sws-runtime:0840ea6e-amd64` e
  `0840ea6e-arm64`, `dev-amd64` e `dev-arm64` spostati; il pacchetto Tiny TY in
  `dist/sws-2.28.0-dev.53-tiny-ty-armv7.tar.gz`.
- **Gateway del cloud sulla dev.53**, con i testi legali, la quota di 1 GB accesa (l'unica area personale, `u3`,
  occupa 165 KB) e lo schermo su `hmi.sws.soligo.net` (router `sws-hmi.yml`, certificato Let's Encrypt). Copie:
  quadlet `~/sws-vps/sws-gateway.container.prima-2.28dev53`, archivio `gateway-config/identita.db.prima-2.28dev53`.
  Dettagli e ripiego in [`deploy/vps/STATO.md`](deploy/vps/STATO.md).
- **Manuale ripubblicato** (28 pagine): niente da altri host, CSP con gli hash, «SCADA Web Studio».
- **Verifiche fatte**: `/health` 200; `/`, `/login`, `/privacy`, `/condizioni`, `/manuale/` 200;
  `/accedi?registrati` → 308 `/login?registrati`; `/apri/x` → 308 `/open/x`; `/screen/x/` → 307
  `https://hmi.sws.soligo.net/screen/x/`; `https://hmi.sws.soligo.net/` → 307 `https://sws.soligo.net/`. I tunnel
  di `plx800-a-p3-c6-084dcf-on-off` e `tc620-garage` si sono riaperti dopo il riavvio.
- **Il collaudo si fa a casa**, con l'account `mauro@soligo.net`, sul **TY570** (prodotto di prova: il progetto si può
  cancellare) e sul **TC620** (CasaDomotica: i dati si conservano). La sequenza semplificata, 10 test H1-H10 da una
  funzione intera ciascuno, è in testa a
  [`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md#collaudo-della-2280-dev53-a-casa--sequenza-semplificata-ty570-e-tc620-dal-19-12-2026):
  prima il cloud (H1-H2), poi il TY570 col validatore (H3-H7), poi CasaDomotica, H8 solo lettura e H9
  l'aggiornamento. Il banco plx800 (H10) aspetta i 3 dispositivi nuovi, in ufficio. Si fa con `/test-changes`.
- **`/finalizza-giornata` del 19-12-2026**: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo audit` (solo
  avvisi già ammessi), `cargo check`, `pnpm lint`, `pnpm type-check`, `pnpm build` e `check_static.sh` (62 guardie)
  verdi su `main`; push di `main`. Seme nuovo: [le prove vitest che scadono sotto carico](docs/plans/semi/2026-12-19-vitest-sotto-carico.md).
- **Prossimo passo, a casa (`ufficio`)**: `/riprendi`, poi `/test-changes` con la sequenza H1-H10. Per primo il cloud
  (H1-H2), poi il TY570 (H3-H7); il TC620 solo dopo H8.
- **Collaudo della messa in servizio del 19-12-2026 sul TC620 di casa (`ufficio`, dev.53): 3 passate, nessuna anomalia.**
  EnergyMeter 2300 su COM1 (misura i 24 V del TC620, resta nell'impianto), CasaDomotica col bus RTU e il dispositivo
  aggiunti dal maintainer. MS-3, MS-3b e MS-4 passate: da indirizzo 1 a **20**, cinque passi «fatto», 24,84 V.
  MS-5 e MS-6 non servono. Resta un seme: il [pallino grigio sulla radice di un
  istanza](docs/plans/semi/2026-12-19-pallino-radice-istanza-grigio.md), difetto estetico. Il collaudo dei tre moduli
  nuovi del banco plx800 (H10) lo fa il maintainer quando li ha.
- Restano da guardare due rami `wip/ut1-HP-EliteBook-850-G6-2026-12-16-*` (area-anchor, symbol-blend) del 16-12:
  il loro lavoro è in `main` dalla dev.52 (`6b769e1c`, `8270dd1e`); si possono eliminare col sì di Mauro.

## Le decisioni del 18-12 applicate su `feat/link-remoto` (fasi D1-D10), controlli completi e piani aggiornati (Z4, Z5), il collaudo della dev.52 registrato (2026-12-18 sera, `ut1-HP-EliteBook-850-G6`)

Lavoro senza supervisione, con le risposte del maintainer del 18-12-2026 (`tmp/lavoro-notte/decisioni-18-12.md`).
**Niente è pushato, niente è in `main`, nessuna dev è costruita.** I cinque rami annidati della sezione qui sotto sono
gli stessi; le fasi D1-D10, Z3, Z4 e Z5 stanno in cima a `feat/link-remoto`. Gli squash, la dev.53, il manuale e il gateway
li fa la sessione principale.

- **Collaudo 2.28.0-dev.52 del 18-12 sul plx800: 4 passate (EM-2, MS-1, MS-2, HD-1), 3 anomalie.** Pannello
  `plx800-a-p3-c6-084dcf` con la dev.52, IDE locale dev.52, gateway del cloud dev.51, progetto `PowerCycleBench_Rev1`.
  Resoconto: `tmp/test-changes/2026-12-18/esito.md`. In `docs/COLLAUDI_IN_SOSPESO.md` la voce «HD-1» del resoconto
  si chiama **HD-10**: il numero HD-1 era già preso da un'altra voce del deploy a caldo (ancora aperta).
  - EM-2: 25,52 V, 0,456 A, 12,12 W, cos φ 1, 0,265 kWh, qualità Good. MS-1: «Nel modulo: 1, 10, 2, 50», nessun
    «port busy». MS-2: 10→20 e 20→10 nella sessione del bus, due righe `modbus.setup` nell'audit. HD-10: deploy a caldo
    dal cloud col teleruttore chiuso, `io.out0` sempre true, ripartita solo `rtu-COM2`.
  - MS-3 resta aperta (la finestra va bene; Annulla e la sola lettura con MS-4). MS-4, MS-5 e MS-6 rimandate: Mauro le
    prova dal vivo con i 3 dispositivi nuovi del banco.
  - Anomalia 1, il deploy a caldo rifiutato con una sessione del progetto (`conferma: project-session`): corretta nella
    **fase D6** (`3d1809f2`), voce HD-8.
  - Anomalia 2, il Save dell'IDE locale con la barra verde e poi la finestra del rifiuto: corretta nella **fase D6**,
    voce HD-9.
  - Anomalia 3, un pannello abbinato prima della 2.27 senza l'Admin del dispositivo: **il piano**
    [Admin del dispositivo sui pannelli abbinati prima della 2.27](docs/plans/2026-12-18-admin-del-dispositivo-sui-pannelli-abbinati-prima-della-2-27.md).
  - La card della sorgente mostra lo stato del pannello anche con una configurazione diversa dalla bozza: **il seme**
    [stato della sorgente e configurazione distribuita](docs/plans/semi/2026-12-18-stato-della-sorgente-e-configurazione-distribuita.md).
  - Sul pannello la cartella inutile `/data/user/sws/projects/PowerCycleBench_Rev2` (solo `persistent_values.json`,
    copia di Rev1) è stata tolta il 18-12-2026 alle 12:18, col sì di Mauro. Resta solo `PowerCycleBench_Rev1`.
- **Le decisioni del maintainer del 18-12-2026** e dove stanno:
  1. Nome lungo «SCADA Web Studio», il corto resta «SWS»: fase D1 (`870c50c5`); `docs/legale/LEGGIMI.md` punto 25.
  2. `/privacy` e `/condizioni` con l'opzione dei testi legali **o** con la registrazione (com'è): LEGGIMI punto 26.
  3. Home su un gateway senza testi legali: niente link Privacy e Condizioni: fase D2 (`c64716dc`); LEGGIMI punto 27.
  4. Allarme che rientra per l'inibizione: messaggio «soppresso» a chi ha ricevuto «attivo»: fase D3 (`da8846d9`).
  5. A riposo il rallentamento resta (60 s dopo 5 minuti). 6. Eccezione Modbus 0x0A/0x0B a riposo: WARN. 7. Tag
     «Solo quando…» non bool: avviso. Nessuna modifica al codice. I punti 4-8 sono nel piano
     [assenza prevista](docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md), «Le decisioni del maintainer
     (18-12-2026)».
  8. Shelving secondo ISA-18.2 (nascosto ma valutato, alla fine uno scatto nuovo se ancora attivo): fase D4
     (`7deb366a`).
  9. Disegno dei dip nella messa in servizio: fase D5 (`3740a6fd`); piano dei
     [moduli Modbus](docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md).
  10. «Da fuori serve la spunta» anche sulla 7444 (L1). 11. Token del pannello senza la spunta più l'utente cloud
      firmato: entra come `cloud:<email>` (L2). 12. Comando critico dal cloud: conferma e motivo, niente password
      (L2). 13. `/apri` prima del login cloud: un solo messaggio generico: fase D7 (`66e404e8`). 14. Host
      `hmi.sws.soligo.net`. 15. Percorsi `/open/` e `/screen/`, coi rimandi 308: fase D8 (`f15c33e0`). I punti 10-15
      sono nella tabella del piano [link remoto](docs/plans/2026-12-17-link-remoto-al-sinottico.md).
  16. La pagina di accesso del cloud `/accedi` diventa `/login`, col rimando 308 permanente dal vecchio percorso
      (con la query, `no-store`): fase D9 (`4266f4b4`). Home, «Chiudi progetto», «Esci» e l'e-mail «account attivo»
      usano `/login`. Da collaudare con LR-12. La decisione è nella tabella del piano
      [link remoto](docs/plans/2026-12-17-link-remoto-al-sinottico.md), accanto alle 10-15.
  17. Lo shelving chiede il ruolo **Supervisor**, come dicono i capitoli 09 e 13 del manuale: si allinea il codice.
      `POST` e `DELETE /api/alarms/:id/shelve` sotto `require_supervisor` sulle porte 7443 e 7444; `GET
      /api/alarms/shelved` resta Operator. 🔇, 🔧 e «Riattiva» solo a Supervisor e Admin (`canShelveAlarms`). Dallo
      schermo remoto lo Sviluppatore dell'azienda è Operator (403), l'Amministratore è Admin. Fase D10 (`e88dcab0`).
  18. Un allarme rientrato e non confermato, messo in silenzio, diventa normale senza conferma: la scelta di D4,
      confermata. Nessuna modifica al codice.
  19. Il manuale del 2000.35.021 è il **2300.35.219** dappertutto, anche dove c'era «2300.10.219-RevA»: README delle
      immagini Pixsys, piano dei moduli Modbus, voce del 17-12. Fase D10 (`e88dcab0`).
  20. Il messaggio «soppresso» va solo per e-mail e Telegram, niente SMS e niente chiamata ai reperibili: il codice di
      D3, confermato; il manuale 07 lo dice. Nessuna modifica al codice.
  Le decisioni 17, 18 e 20 sono nel piano [assenza prevista](docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md),
  la 19 nel piano dei [moduli Modbus](docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md).
- **Z5 (questa fase)**: controlli completi sulla cima di `feat/link-remoto` (dopo D10), tutti verdi: `cargo fmt
  --check`, `cargo check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (2911
  prove), `tsc`, `pnpm lint`, `pnpm build`, `vitest` (422 file, 4491 prove), `check_static.sh` (62 guardie),
  `check_novita.sh`, `check_documenti.sh`. Nessuna correzione è stata necessaria. Nel primo giro di `vitest`, con
  `cargo test` in parallelo, una prova di `symbolGalleryKind.test.tsx` ha superato i 5 s (come `controlPanel` in Z4);
  da sola e nel secondo giro completo è verde. Log in `tmp/lavoro-notte/Z5-*.log`.
- **Z4**: controlli completi sulla cima di `feat/link-remoto` (dopo D9), tutti verdi: `cargo fmt
  --check`, `cargo check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (2909
  prove), `tsc`, `pnpm lint`, `pnpm build`, `vitest` (421 file, 4485 prove), `check_static.sh` (62 guardie),
  `check_novita.sh`, `check_documenti.sh`, `licenze_terze_parti.py --controlla` (498 componenti, fascicolo
  aggiornato). Nel primo giro di `vitest`, con `cargo test` in parallelo, una prova di `controlPanel.test.tsx` ha
  superato i 5 s; da sola e nel secondo giro completo è verde. Log in `tmp/lavoro-notte/Z4-*.log`. I piani aggiornati,
  senza archiviare niente (l'archivio aspetta il collaudo di Mauro):
  - [link remoto](docs/plans/2026-12-17-link-remoto-al-sinottico.md): stato «verifica», le fasi L0-L6 e D7-D9 con i
    commit, la decisione 16 accanto alle 10-15;
  - [assenza prevista](docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md): stato «verifica», i commit di
    P0-P10, D3 e D4; P11 in parte (Z1 `86958358`, poi lo squash di `feat/assenza-prevista`); le voci del collaudo;
  - [avvisi delle dipendenze](docs/plans/2026-12-17-avvisi-delle-dipendenze.md): il fascicolo controllato in Z2-Z4 e
    la licenza di Mermaid (S1);
  - [moduli Modbus](docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md): stato «verifica», lo squash
    `ca2bfc06` già in `main` (dev.52), le fasi D5 e D6, il collaudo del 18-12 (MS-1 e MS-2 passate, MS-3 in parte,
    MS-3b e MS-4…MS-6 da fare);
  - `docs/plans/README.md`: le quattro righe dicono «verifica», con le voci del collaudo che restano.
- **Z3**: collaudo del 18-12 registrato, decisioni scritte nei piani e in LEGGIMI, controlli completi
  sulla cima. Nessun lock e nessun file di `third-party/` è cambiato dopo Z2: il fascicolo `THIRD-PARTY-NOTICES.txt`
  non cambia (`check_licenze.sh` verde). Tutti i controlli verdi sulla cima: `cargo fmt --check`, `cargo check`,
  `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` (2906 prove), `tsc`, `pnpm lint`, `pnpm build`,
  `vitest` (421 file, 4484 prove), `check_static.sh` (62 guardie), `check_novita.sh`, `check_documenti.sh`. Log in
  `tmp/lavoro-notte/Z3-*.log`.
- **Il collaudo, cosa guardare** (dopo la dev.53, in aggiunta all'elenco della sezione qui sotto):
  - D2: SI-2b (home senza link legali su un gateway di prova senza testi legali);
  - D3: D3-1 («soppresso per progetto» via Telegram o e-mail, `v_p37` prova 8);
  - D4: D4-1…D4-6 (shelving ISA-18.2, `v_p37` prove 9-15; D4-5 su CasaDomotica **solo in lettura**);
  - D5: MS-3b (il disegno dei dip, da confrontare col manuale 2300.35.219 §7.1), poi MS-3…MS-6 al banco;
  - D6: HD-8 e HD-9 sul plx800 del banco, con l'IDE locale;
  - D7: LR-5 (il testo unico per `op_lan`), LR-6 (prove 11-12, il messaggio generico prima del login cloud) e LR-7
    (prova 8, «Copia link» senza viewer); D8: LR-11 (`/apri` e `/schermo` rimandano a `/open` e `/screen`) e LR-8 su
    `hmi.sws.soligo.net`; D9: LR-12 (`/accedi` dà 308 verso `/login`, anche `/accedi?registrati`, e l'e-mail
    «account attivo» porta `/login`).
  - D10: D4-7 (`v_p37` prova 16: `op_lan` senza 🔇, 🔧 e «Riattiva»; dallo schermo remoto lo Sviluppatore senza 🔇,
    l'Amministratore con 🔇); D4-1 ora si prova **con l'utente Admin**; D4-5 su CasaDomotica (**solo in lettura**)
    guarda anche il ruolo di chi usa la messa in silenzio; MS-3b si confronta col manuale 2300.35.219.
- **Prossimo passo**: gli squash dei cinque rami nell'ordine della sezione qui sotto, uno alla volta con il controllo
  degli alberi; poi la dev.53, il manuale, il gateway e `/test-changes`. Dopo il collaudo, i quattro piani in
  `docs/archive/` (l'assenza prevista con la sua P11 e la proposta per CasaDomotica, solo col sì di Mauro).

## ▶ Riprendere da qui — cinque rami annidati del 17 e 18-12, nessuno in `main`, da collaudare (2026-12-18, `ut1-HP-EliteBook-850-G6`)

Lavoro senza supervisione, con le risposte del maintainer del 17-12-2026. **Niente è pushato, niente è in `main`,
nessuna dev è costruita.** Gli squash, la dev.53, il manuale e il gateway li fa la sessione principale. L'arrivo
voluto è in `tmp/lavoro-notte/goal.md`.

- **Cinque rami annidati**, da `main` (`1e1ab0ce`). Si squashano in quest'ordine, uno alla volta, con il controllo
  degli alberi:
  1. **`fix/sito-legale`** (1 commit, `2468bf3b`): SunSpec fra le idee abbandonate, con le scelte della sessione di
     plan. Le fasi del sito non sono qui: sono su `fix/sito-pagine`.
  2. **`feat/avvisi-dipendenze`** (4 commit, `c7bccdac`…`86402922`): i font con la loro licenza e i DSEG originali
     nel browser (F1); il fascicolo `THIRD-PARTY-NOTICES.txt` con il BOM (F2a); la guardia `check_licenze.sh`
     (F2b); il fascicolo in ogni copia di SWS e i link dalla home, dal piè di pagina e dal menu dell'account (F3,
     F4). Piano [avvisi delle dipendenze](docs/plans/2026-12-17-avvisi-delle-dipendenze.md), stato «verifica».
  3. **`feat/assenza-prevista`** (12 commit, `747e4309`…`86958358`): il piano
     [assenza prevista e code dell'inverter](docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md), fasi
     P0-P10, e la fase Z1. Il modello e la fascia giornaliera (P1, P6); il supervisore, il tag
     `<sorgente>.expected_absence` e `disponibile` che dice la verità (P2); il Modbus che tace a riposo (P3a, P3b);
     l'inibizione che fa rientrare l'allarme (P4); su MQTT l'Incerto col suo valore (P5); la sezione nell'IDE con la
     luna (P7); `v_p37`, `v_p38`, banco e documenti (P8); lo storico dal catalogo per gruppo (P9); il certificato
     client OPC UA (P10). Z1: `rsa` e `num-bigint-dig` ottimizzati nel profilo `dev` (un test OPC UA cadeva per
     tempo). **P11 (chiusura) resta da fare** dopo il collaudo: piano in `docs/archive/`, proposta per CasaDomotica
     solo col sì.
  4. **`fix/sito-pagine`** (6 commit, `987559c8`…`40173a60`): il piano degli avvisi da seme a piano (A0); il
     manuale pubblico senza Google Fonts e senza unpkg (S1); chi offre il servizio, i link legali, l'avviso di
     sviluppo, la chat «Assistente IA» e l'opzione `--gateway-testi-legali` (S2); 1 GB di spazio vero per le aziende
     personali, con l'interruttore `--gateway-quota-spazio` (S3); condizioni e informativa del 18 dicembre (S4).
  5. **`feat/link-remoto`** (7 commit più Z2, `fc04f79a`…): il piano
     [link remoto al sinottico](docs/plans/2026-12-17-link-remoto-al-sinottico.md), fasi L0-L6. Da fuori la rete
     del pannello il login e la spunta «Accesso remoto» (L1); lo schermo remoto con l'utente cloud e il ruolo
     dell'azienda (L2); il link `/apri/<pannello>#pagina=<id>` (L3); «Copia link» e il QR (L4); lo schermo su
     un'origine sua, `--gateway-schermo-host`, spento finché non c'è il record DNS (L5); manuale, `v_p39` e
     collaudi (L6).
- **Z2 (questa fase)**, in cima a `feat/link-remoto`: il fascicolo rigenerato con
  `python3 -I scripts/licenze_terze_parti.py --scrivi` è uguale byte per byte a quello committato (nessun lock
  cambiato dopo Z1); `check_licenze.sh` verde, 498 componenti. Tutti i controlli verdi sulla cima: `cargo fmt
  --check`, `cargo check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`, `tsc`, `pnpm lint`,
  `pnpm build`, `vitest` (416 file, 4415 prove), `check_static.sh` (62 guardie), `check_novita.sh`,
  `check_documenti.sh`. Log in `tmp/lavoro-notte/Z2-*.log`. Nota: `symbolEditor.test.tsx` («a dropped shape
  stays…») ha superato i 5 s una volta, con `cargo test` in parallelo; da solo e nel secondo giro è verde.
- **Il collaudo, cosa guardare** (tutto in `docs/COLLAUDI_IN_SOSPESO.md`, dopo la dev.53):
  - sito e manuale: SI-1…SI-7 e SI-2b (dopo `scripts/manuale/pubblica.sh` e il gateway nuovo); quota di 1 GB: QS-1…QS-6;
  - avvisi delle dipendenze e font: AV-1…AV-9;
  - assenza prevista: AP-1…AP-7 (AP-7, il banco PowerCycleBench sul PLX800, solo col maintainer); inibizione e
    MQTT: P4-1…P4-3, P5-1; code dell'inverter: INV-1…INV-3 (CasaDomotica **in sola lettura**); certificato OPC UA:
    OC-1…OC-3;
  - link remoto: LR-1…LR-10 (LR-8 solo dopo il record DNS; LR-10 su CasaDomotica, solo il maintainer).
- **Le decisioni del maintainer del 17-12-2026**:
  - sito: piè di pagina «Un progetto di Mauro Soligo (Soligonet) · Camposampiero (PD) · info@soligo.net · Privacy ·
    Condizioni d'uso» (l'indirizzo completo resta nelle condizioni §2); gli stessi link sotto il login e sotto il
    PIN; profilo Gratuito «per la tua attività di impresa o professionale» e la prima casella «dichiaro di agire…
    e di essere maggiorenne»; 1 GB di spazio vero, con i rifiuti solo per le scritture nuove; l'avviso «servizio in
    sviluppo e test»; per chi legge in inglese «(in Italian; the Italian text prevails)»; la chat «Assistente IA»
    con l'avviso sugli errori; «scrivi a privacy@soligo.net»; un link `<a>` a github.com è permesso nella home;
  - avvisi: MPL-2.0 ammessa con il link al sorgente; fascicolo pubblico ovunque con il BOM; `LICENSING.md` non
    cambia; DSEG originali; OFL accanto a IBM Plex e Noto Emoji; il firmware Realtek come eccezione con nome;
  - assenza prevista: a riposo il runtime tace, i tag tengono l'ultimo valore Incerto; `disponibile` dice la
    verità; ogni allarme inibito rientra; su MQTT solo il Bad è `null`; **CasaDomotica non si tocca**;
  - link remoto: il piano approvato (decisioni 1-8): login da fuori, spunta «Accesso remoto» spenta per difetto,
    ruolo cloud dall'azienda, «da fuori» senza mai leggere `X-Forwarded-For`, sempre acceso, «Copia link» e QR.
- **Le scelte della sessione (default annunciati al maintainer)**:
  - **CSP del manuale**: `script-src 'self'` più gli hash sha256 degli script in linea di Material, mai
    `'unsafe-inline'`. La guardia `scripts/manuale/controlla_sito.py` è rossa se un aggiornamento di Material cambia
    uno script in linea: allora si aggiornano gli hash in `deploy/vps/manuale/nginx.conf`.
  - **Mermaid al build**: 11.17.2 dal registro npm, integrity sha512 controllata da `genera_sito.sh`, nessuna copia
    in git, nessuna dipendenza npm; licenza MIT in `third-party/manuale/mermaid.md`.
  - **Testi legali solo con l'opzione**: `/privacy` e `/condizioni` rispondono solo con `--gateway-testi-legali`
    (`SWS_GATEWAY_TESTI_LEGALI=1`, acceso nel quadlet del VPS) o con la registrazione accesa; un gateway di un
    cliente, un IDE locale e un pannello rispondono 404.
  - **1 GB anche alle aziende personali di prima**: lo schema 11 dà `max_byte` = 1 GiB una volta. Lo storico `*.db`
    del runtime conta nello spazio ma non si blocca mai. Prima di aggiornare il gateway: `du -sb` sul VPS; un'area
    sopra 1 GB → `SWS_GATEWAY_QUOTA_SPAZIO=0` (spenta, lo spazio si misura e si mostra ancora in console → Risorse).
  - **Nome lungo del prodotto**: «SCADA Web Studio», scelta di Mauro del 18-12 mattina. La fase D1 del workflow 3
    lo applica a `README.md`, `LICENSING.md`, `CLA.md`, `CONTRIBUTING.md`, al manuale, alla specifica,
    a `BRAND_SWS.md`, a `presentazione.html` e a `--help` del runtime. `docs/legale/LEGGIMI.md`: scelta 25, punto 17
    «da verificare» chiuso.
- **Dopo questi rami**: le decisioni del 18-12-2026 (`tmp/lavoro-notte/decisioni-18-12.md`, fra cui `hmi.sws.soligo.net`
  al posto di `schermo.sws.soligo.net` e i percorsi `/open/` e `/screen/`) le applica il workflow 3
  (`tmp/lavoro-notte/wf3-decisioni.js`), su `feat/link-remoto`, prima degli squash.

## ▶ Riprendere da qui — la dev.52: cinque rami in `main`, da collaudare (2026-12-17 sera, `ut1-HP-EliteBook-850-G6`)

- **Decisione del maintainer**: prima gli squash, poi la dev; il collaudo viene dopo, sul plx800-a-p3-c6-084dcf
  (banco dell'analizzatore), coi dati misurati dal sensore nel progetto del banco.
- **In `main`, squash in ordine** (alberi controllati, rami `feat/` eliminati): `6b769e1c` area-anchor, `8270dd1e`
  symbol-blend, `a90439cc` object-style, `73cfb0f0` catalogo 2000.35.021, `ca2bfc06` modbus (piano
  [moduli Modbus](docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md), fasi 0-7: timeout delle
  scritture, «Leggi dal modulo», «Applica ora», blocco `messa_in_servizio` del catalogo, messa in servizio con prestito
  della porta, finestra a passi, documenti). Nello stesso squash: doppia licenza nella pagina iniziale, contatti a
  info@soligo.net.
- **La `2.28.0-dev.52`** (`1828031b`) è costruita sul portatile (amd64 e arm64, 40 min) e pubblicata su ghcr.io
  (`dev-amd64`, `dev-arm64`). **Il tag è su origin, `main` no**: scelta del maintainer. Esce dalla regola «le dev solo
  da `ufficio`» del [lavoro in due sessioni](docs/plans/2026-12-13-lavoro-in-due-sessioni.md), su sua decisione.
- **Il collaudo, cosa guardare**: MS-1…MS-6 ed EM-2 sul plx800 (in ordine: MS-4…MS-6 cambiano l'indirizzo e MS-6 lo
  riporta a 1; MS-1, MS-2 ed EM-2 passate il 18-12-2026, vedi la sezione in cima); poi AA-1…AA-8, DS-1…DS-6, OS-1…OS-24. Tutto in `docs/COLLAUDI_IN_SOSPESO.md`.
- **Da decidere col maintainer** (punti aperti del piano Modbus): «Applica ora» sul 2000.35.021 non manda 0xC1C0, quindi
  il setup forse si perde allo spegnimento (il runtime lo riscrive al collegamento dopo); se il modulo risponde alla
  scrittura del salvataggio 49600 (MS-4 lo annota); l'IDE usa la seriale del progetto salvato, non quella che gira.
- **Restano da pushare**: `main` (12 commit avanti a origin). Il gateway del cloud è ancora sulla dev.51.
- **Il worktree `tmp/wt-prova`** (IDE di prova, spento) è ancora sul disco: si toglie col sì del maintainer.

## ▶ Riprendere da qui — lo stile di progetto: S1-S5 scritte, da collaudare (2026-12-17, `ut1-HP-EliteBook-850-G6`)

- **Tre rami annidati, nessuno in `main`**: `feat/area-anchor` → `feat/symbol-blend` → `feat/object-style`. Il
  17-12-2026 i primi due sono stati portati su `main` con un rebase (solo documenti in mezzo). Le copie `wip/…` su
  origin sono quelle di prima del rebase.
- **Lo [stile di progetto](docs/plans/2026-10-30-stile-grafico-di-progetto.md) è scritto tutto** sul ramo
  `feat/object-style`: S1 (il meccanismo, `objectStyles.json`, parità Rust/TS), S2 (la sezione «Oggetti» della
  scheda Stile), N2 (i testi dentro 14 tipi seguono il loro fondo), S3 (le tabelle dei quattro stili, N1 e N3), S4
  (pannello «dallo stile», tendine «(dallo stile)», assistente IA), S5 (pagine `v_p35` e `v_p36` del validatore,
  manuale, istantanee web e LVGL in `tmp/s45/snap/tavola.html`, quattro correzioni dei motori).
- **L'orologio prende il tono dal fondo sotto di lui** (`tone_from_surface`, decisione del maintainer): corregge la
  regressione di S3 sull'orologio della testata su pagina chiara.
- **Il collaudo, cosa guardare**: OS-1…OS-24 di `docs/COLLAUDI_IN_SOSPESO.md`. Prima vengono AA-1…AA-8 e DS-1…DS-6
  dei due rami sotto. **Niente è stato provato a mano nell'IDE.**
- **Da decidere col maintainer**: la voce di `NOVITA.yaml` in `compatibilita` sulle pagine chiare; con `classic` su
  pagina scura, un orologio sopra un pannello chiaro prende il riquadro `#e2e8f0` (prima di S1 non l'aveva); la
  domanda 8 (testo del bottone in `home`); i punti aperti scritti nel piano.
- **Attenzione, CasaDomotica**: all'apertura i campi uguali al default spariscono dai file al primo salvataggio; le
  pagine chiare cambiano aspetto con S3. Prima di toccarla si chiede il sì.
- **Il 2000.35.021** (analizzatore di rete Pixsys): il file del catalogo è pronto, va nel ramo
  `feat/catalogo-2000-35-021`, annidato. Le prove al banco del 17-12-2026 (plx800-a-p3-c6-084dcf, `/dev/ttyCOM2`)
  confermano l'ordine `cdab`, la scala della corrente e la procedura dei dip del manuale (salvare con 0xC1C0,
  riaccendere). Sono nel [seme del setup](docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md).
- **Prossimo passo**: la sessione di plan della «Messa in servizio» dei dispositivi Modbus, poi il collaudo dei tre
  rami e gli squash in ordine.
- **Seme nuovo**: [CANopen e risorse dell'utente](docs/plans/semi/2026-12-17-canopen-e-risorse-dell-utente.md).

## ▶ Riprendere da qui — due rami `wip/` da collaudare (2026-12-16, `ut1-HP-EliteBook-850-G6`)

- **Su origin ci sono due rami `wip/`, non mergiati in `main`.** Sono annidati: il secondo parte dal primo.
  1. `wip/ut1-HP-EliteBook-850-G6-2026-12-16-area-anchor` (= `feat/area-anchor`, `1c34400f`): l'aggancio degli oggetti
     all'area della cornice, fasi C1-C4. Collaudo AA-1…AA-8, pagina `v_p33` del validatore.
  2. `wip/ut1-HP-EliteBook-850-G6-2026-12-16-symbol-blend` (= `feat/symbol-blend`, `60f5cfd4`): la dissolvenza fra le
     foto del simbolo, fasi D1-D3, solo web. Collaudo DS-1…DS-6, pagina `v_p34` del validatore.
- **Per riprendere su un'altra macchina**: `git fetch origin`, poi
  `git checkout -b feat/symbol-blend origin/wip/ut1-HP-EliteBook-850-G6-2026-12-16-symbol-blend`. Quel ramo contiene
  anche tutto `feat/area-anchor`, e il suo `STATUS.md` ha il dettaglio dei due lavori.
- **Controlli sul ramo `feat/symbol-blend`, tutti verdi**: `cargo check`, `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo audit` (solo avvisi ammessi), `cargo test`, `pnpm build`, `pnpm lint`, `tsc`, `vitest` (4123 test),
  `check_static.sh` (59 guardie). **Niente è stato provato a mano** nell'IDE e nel viewer.
- **In `main` oggi sono entrati solo documenti**: le fasi 3 e 6 dell'aspetto grafico unificato chiuse, il piano
  ombrello in archivio, i tre piani nati dalle fasi 4 e 5 (stile di progetto, aggancio alla cornice, dissolvenza).
- **Prossimo passo**: il collaudo dei due rami con l'IDE locale (`./scripts/start_editor_develop.sh`, senza pannello:
  AA-1…AA-6, DS-1, DS-2, DS-4, DS-5, DS-6). Dopo la conferma: squash di `feat/area-anchor` in `main`, poi di
  `feat/symbol-blend`. Poi la tavola S0 dello [stile di progetto](docs/plans/2026-10-30-stile-grafico-di-progetto.md).
  Resta aperto anche il collaudo della dev.51.
- **Deciso dalla skill di chiusura**: i due rami sono pushati come `wip/…` e non mergiati, su scelta del maintainer.
  Sul portatile restano anche i rami locali `feat/area-anchor` e `feat/symbol-blend`.


## ▶ Riprendere da qui — il report a sezioni è chiuso e in `main`; tre collaudi aspettano una dev (2026-12-15, `ut1-HP-EliteBook-850-G6`)

- **Chiusura del 15-12-2026**: tutto in `main`, pushato su origin. Nessun ramo aperto, niente di non committato.
- **Fatto in questa sessione** (dal più vecchio): il trend a tutto schermo e il menù delle tracce; `energy_view` sul
  pannello LVGL (`24ecd9e5`); tre semi diventati piani (`ed993d48`); il report a sezioni, fasi R1-R5 (`09678594`,
  `b38b8d40`, `4570601c`, `19c554eb`, `a95dc834`); i messaggi degli allarmi nel report come testi (`ddce68fb`);
  `cargo fmt` su sei file (`6680cbb2`).
- **Il report a sezioni** è [archiviato](docs/archive/2026-12-15-report-a-sezioni.md). Il form è in Configurazione →
  Report; l'anteprima è `POST /api/reports/preview`; la prova è il report `v_report_sections` del validatore.
- **Cosa resta aperto**: solo i collaudi. RS-1…RS-12 (report), EL-1…EL-7 (Energia su LVGL), TM-1…TM-7 (trend), in
  `docs/COLLAUDI_IN_SOSPESO.md`. Vogliono una dev, che costruisce la sessione `ufficio`.
- **La dev.51 è costruita** (16-12-2026, sul portatile, su richiesta esplicita del maintainer: un'eccezione alla regola
  «le dev le costruisce `ufficio`»). Commit `e5be1266`, tag `2.28.0-dev.51`; amd64 e arm64 su ghcr.io (`dev-*`,
  `e5be1266-*`), 48 min. Niente Tiny TY. Il gateway del cloud **non** è ancora sulla dev.51.
- **Il collaudo della dev.51, cosa guardare** (16-12-2026, il maintainer: «una prova complessiva in pochi test»). Cinque
  prove al posto delle 26 voci; ogni prova spunta le voci di `docs/COLLAUDI_IN_SOSPESO.md` che copre. Prima: il TC620
  sulla dev.51 e il validatore sul pannello da almeno 15 minuti (storico e allarmi di `v_p14`).
  1. **Il report del validatore** — IDE collegato al pannello, Configurazione → Report, `v_report_sections`: il form,
     «Anteprima PDF», poi «Genera ora», scaricare PDF ed Excel, aprire il PDF in Evince o Acrobat → RS-1, 2, 3, 4, 5,
     8, 9, 10, 12.
  2. **Un report nuovo** — «+ Nuovo report», tag `p11.grid_w`, «Passa alle sezioni», salvare, gli avvisi del
     validatore, poi eliminarlo → RS-6, 7.
  3. **Il pannello LVGL** — TC620 col validatore, `v_p11` (Mese, ◀ ▶, Anno, Oggi, due tocchi su una barra, «Room ›» e
     «House», `o_p11_room`) e `v_p32` («Tracce 13/13», scorrere, ⤢, tocco col dito che si muove) → EL-1…6, TM-5, 6.
  4. **Il trend sul web, col dito** — telefono o Chrome col tocco emulato, `v_p32`: ⤢ e tocco che si muove, tocco sul
     marker, «Tracce 13/13» con «Nessuna», «Tutte» e un tocco fuori → TM-1…4.
  5. **CasaDomotica** — TC620 di nuovo con la casa: pagina Energy (trend a 13 tracce, «Tracce», marker a tutto
     schermo), «Genera ora» su `report_1` → TM-7, EL-7, RS-11.
- **Sessione di plan del 16-12-2026, aspetto grafico unificato** (solo documenti, niente codice): le fasi 3 e 6 sono
  chiuse (la 3 era già in `main` dalla fase 2c, la 6 è il report a sezioni). Le fasi 4 e 5 sono tre piani «pronto»:
  [stile di progetto](docs/plans/2026-10-30-stile-grafico-di-progetto.md) (uno stile con nome per tutti i 40 tipi;
  la prima fase S0 è una tavola da approvare), [aggancio alla cornice](docs/plans/2026-11-11-oggetti-agganciati-all-area-della-cornice.md)
  (lo riscrive l'editor), [dissolvenza](docs/plans/2026-12-02-dissolvenza-fra-le-foto-del-simbolo.md) (subito solo
  web). La libreria più ricca resta seme, con le misure di oggi. Il piano ombrello è in archivio.
- **Ramo aperto: `feat/area-anchor`** (16-12-2026), l'aggancio all'area della cornice, fasi C1-C4 fatte. **Non è in
  `main`**: aspetta la conferma del maintainer. Verdi: `cargo check`, `cargo test`, `pnpm build`, `vitest` (4101
  test), `check_static.sh` (59 guardie). Il riquadro «Adatta N pagine», la sezione «Aggancio all'area» e la calamita
  **non sono stati provati a mano nell'IDE**. Collaudo: AA-1…AA-8, pagina `v_p33` del validatore; AA-1…AA-6 si
  fanno con l'IDE locale (`./scripts/start_editor_develop.sh`), senza pannello.
- **Ramo aperto, annidato sul precedente: `feat/symbol-blend`** (16-12-2026), la dissolvenza fra le foto del simbolo,
  fasi D1-D3 fatte, solo web. Il maintainer: «annida il ramo della dissolvenza e vai avanti». **Non è in `main`**:
  rientra dopo `feat/area-anchor`, o insieme. Il campo `blend` della parte `signal`, il calcolo gemello
  (`signalBlend` / `signal_blend`, 13 casi nella fixture), il secondo strato in `SimboloLib.tsx`, la casella e il
  cursore nell'editor dei simboli, `varies_with.blend` per l'assistente, la pagina `v_p34` del validatore. Il
  pannello LVGL resta a gradini: la fase D4 aspetta un pannello. **Non provato a mano** nel viewer e nell'IDE.
  Collaudo: DS-1…DS-6. Dopo: la tavola S0 dello stile di progetto.
- **Prossimo passo**: il collaudo della dev.51 con `/test-changes`. Dopo, a scelta del maintainer: il piano
  [LVGL 9.3](docs/plans/2026-11-03-lvgl-9-3.md) (L0) o [l'IA sui campi](docs/plans/2026-11-20-ia-sui-campi-altri-campi.md) (A1).
- **Da decidere col maintainer**: rifare `report_1` di CasaDomotica con le sezioni (consumo dei tre contatori,
  massimi giornalieri dell'inverter, un grafico delle potenze). La CSP ha ora `frame-src 'self' blob:`, per il
  riquadro dell'anteprima: il maintainer può preferire solo «Apri in una scheda».
- **Cosa ha deciso la skill di chiusura da sola**: `cargo fmt --check` era rosso su sei file già in `main` (viewer
  LVGL, `sws-core`). Li ha formattati in un commit a parte (`6680cbb2`), sola formattazione. Gli altri controlli
  della CI erano verdi: clippy, `cargo audit` (24 avvisi ammessi), eslint, type-check.
- **Un test instabile**: `abbinaPannelloCloud.test.tsx` è caduto una volta su tre corse intere di `vitest`, per un
  `waitFor` scaduto sotto carico sul portatile. Da solo passa. Non è stato toccato.

## `energy_view` sul pannello LVGL e il trend a tutto schermo in `main`, da collaudare (2026-12-15, `ut1-HP-EliteBook-850-G6`)

- **Fatto, ramo `feat/energy-view-lvgl`** ([piano](docs/plans/2026-12-15-energy-view-lvgl.md), stato «verifica»):
  - il pannello LVGL disegna `energy_view`: testata, riquadri, barre impilate, ripartizione. Il flusso resta solo web;
  - il modello comune `sws_core::energy_view_model` col fixture `tests/fixtures/energy-view-model.json`;
  - il poller `client::spawn_energy_poller` (4 richieste a ogni cambio, ogni 60 s sul periodo corrente);
  - `sws-lvgl-viewer/src/energia.rs`: disegno e tocco, 9 test. Un tocco su una barra fissa il suo valore;
  - `WEB_ONLY` vuoto, `o_energy` nel gemello `demo-items-lvgl`, controlli 9-13 di `v_p11` nel validatore.
- **Verdi**: `cargo check`, `pnpm build`, `vitest` (4072 test), `cargo test`, `check_static.sh` (59 guardie). Quattro
  istantanee LVGL in `tmp/energy-lvgl/`. **Non fatto** il confronto affiancato col web.
- **Il collaudo, cosa guardare**: EL-1…EL-7 e TM-1…TM-7 di `docs/COLLAUDI_IN_SOSPESO.md`, sulla prossima dev. Da
  guardare bene EL-6 (fluidità sul TC620) e TM-5.
- **CasaDomotica, da proporre**: niente da cambiare in `project.yaml`. Una pagina con `energy_view` aperta sul viewer
  LVGL ora mostra l'oggetto (prima era vuota).
- **Prossimo passo**: una dev con i due rami, quando il maintainer la chiede; poi `/test-changes`.
- **Report a sezioni, piano chiuso** (15-12-2026, R5): il validatore ha il report `v_report_sections` e la sezione
  «Reports ▸ Report with sections» nel README; manuale, `NOVITA.yaml` e voci RS-1…RS-11 scritti. Il piano è in
  [archivio](docs/archive/2026-12-15-report-a-sezioni.md). Da proporre al maintainer: rifare `report_1` di
  CasaDomotica. I messaggi tradotti degli allarmi uscivano come chiave nel report: corretto lo stesso giorno.
- **Report a sezioni, R4 fatta** (15-12-2026): il form dell'IDE (sezioni, aspetto) e «Anteprima PDF» con la rotta
  `POST /api/reports/preview`. Istantanee in `tmp/report/ide/`. Resta R5: validatore, manuale, `NOVITA.yaml`, voci RS.
- **Report a sezioni, R1, R2 e R3 fatte** (15-12-2026): `sections` e `look` in `ReportDef`, undici misure del
  riepilogo, grafici vettoriali a linee e a barre, testo, colore d'accento, logo, A4 verticale, sezione energia. Il
  report senza `sections` è uguale byte per byte. Esempi in `tmp/report/dopo/` e, generati da un runtime vero, in
  `tmp/report/prova/`. Niente da collaudare sul pannello: l'IDE arriva con R4. Da fare al collaudo: aprire i PDF in
  Chrome, Evince e Acrobat. La prossima fase è R4 (il modulo dell'IDE con l'anteprima).
- **I tre semi sono diventati piani** (sessione di plan del 15-12-2026, tutti «pronto», nessun ramo aperto):
  [il report a sezioni](docs/archive/2026-12-15-report-a-sezioni.md) (R1-R5),
  [LVGL 9.3](docs/plans/2026-11-03-lvgl-9-3.md) (L0-L6, binding esistente da valutare, feature `lvgl9`),
  [l'IA sui campi, secondo giro](docs/plans/2026-11-20-ia-sui-campi-altri-campi.md) (A1-A4). Ogni piano ha le
  decisioni del maintainer e le scelte di default della sessione, da rileggere prima di partire. L'ordine fra i
  tre lo decide il maintainer.
- Restano aperti: tutto il collaudo della dev.50, e il ramo `fix/collaudo-dev49` della sessione A (sette correzioni).

## Il trend a tutto schermo e il menù delle tracce in `main` (2026-12-15, `ut1-HP-EliteBook-850-G6`)

- **L'origine**: il maintainer ha provato il trend sul viewer web di un dispositivo. A tutto schermo «il marker+pop-up
  sparisce appena tolgo il dito»; con 13 tracce (pagina Energy di CasaDomotica) si vedevano solo le prime della legenda.
- **Fatto, ramo `fix/trend-marker-and-series-menu`** ([piano](docs/plans/2026-12-15-trend-marker-e-menu-tracce.md),
  stato «verifica»):
  - a tutto schermo il rilascio dopo un dito che si muove mette il marker (macchina dei gesti comune, web e LVGL);
  - un marker solo mostra i valori; con due restano le misure;
  - la legenda che non sta nella riga diventa «Tracce n/m»: sul web apre un elenco (`canvas/TrendSeriesMenu.tsx`), su
    LVGL porta a tutto schermo con l'elenco disegnato nel canvas;
  - la vista estesa del web non ha più la riga doppia dei pulsanti delle tracce;
  - validatore: pagina `v_p32` «Charts ▸ Trend series menu», 13 tag `p32.s01`…`p32.s13`.
- **Verdi**: `cargo check`, `pnpm build`, `vitest` (4059 test), `cargo test`, `check_static.sh` (59 guardie). Tre
  istantanee LVGL in `tmp/trend-menu/`. **Non fatta** la prova in Chrome con l'emulazione del tocco.
- **Il collaudo, cosa guardare**: TM-1…TM-7 di `docs/COLLAUDI_IN_SOSPESO.md`, sulla prossima dev. Da guardare bene
  TM-5: su LVGL «Tracce» porta il trend a tutto schermo (scelta della sessione, scritta nel piano).
- **CasaDomotica, da proporre**: sulla pagina Energy la legenda del trend diventa il pulsante «Tracce». Niente da
  cambiare in `project.yaml`.
- **Dopo, in considerazione** (maintainer, 15-12-2026): i semi LVGL 9.3, report con grafici, l'IA sugli altri campi.
  Ognuno vuole la sua sessione di plan.
- Restano aperti: tutto il collaudo della dev.50, e il ramo `fix/collaudo-dev49` della sessione A (sette correzioni).

## ▶ Riprendere da qui — collaudo della dev.49: 15 test passati, CasaDomotica di nuovo sul TC620 (2026-12-13, `ufficio`, sessione A)

- **Collaudo 2.28.0-dev.49 del 13-12 sul TC620 e nel cloud: 15 test passati, 1 anomalia** (già corretta in `main`).
  - CasaDomotica prima del deploy: parte e risponde, GA1-8 web, GA2-7, G1-6, GA3-7, PS-1, B6-6.
  - Il validatore (`validatore-dev49`, deploy «Nuovo progetto» dall'IDE del cloud, viewer LVGL acceso): GA1…GA5,
    G1-1…G1-5, B5-1…B5-5, B6-1…B6-5. Web e LVGL confrontati da Claude con le istantanee coi dati del TC620
    (`tmp/test-changes/2026-12-13/confronto-*.png`); l'IDE controllato in Chrome.
  - **L'anomalia**: col viewer LVGL il cambio pagina durava 3-5 s. Corretta con `d45b92b8`; PG-1…PG-3 sulla prossima
    dev, col validatore di nuovo sul pannello.
  - Resta aperto GA1-7 (`homeassistant-pro` su un pannello LVGL).
- **CasaDomotica è di nuovo sul TC620** (15:24), dalla copia fatta col runtime fermo
  (`/data/user/sws/casadomotica-prima-validatore-2026-12-13.tar.gz`, `sha256` `07b024d0…abaf81`, la stessa anche in
  `tmp/test-changes/2026-12-13/`). Estratti `projects/CasaDomotica`, `.active-project`, `known_projects.json`,
  `last_logins.json`, `boot-image/`. All'avvio il runtime ha riportato lo schermo al web da solo; il viewer LVGL è
  fermo. Lo storico di casa ha un buco dalle 10:40 alle 15:24. Il validatore è in
  `/data/user/sws/validatore-dev49-2026-12-13`, fuori da `projects/`. La parte LVGL di GA1-8 passa (12 gauge di
  Energy e 6 di Garage uguali sui due motori).
- **Le voci vecchie della dev (seconda parte, test 16-18)**: i template nella lingua dell'IDE, le azioni dei progetti
  sulla riga, la pagina 1920×1080 adattata, la console «Aziende» (tabella, scheda in tre parti, testata ferma,
  finestra stretta) passano. **Il maintainer ha fermato il collaudo al test 19** («queste operazioni le testerò
  meglio più avanti»): restano il cestino della console, il nuovo progetto con due aziende (`edp@pixsys.net`), il tag
  dalla scheda Modbus (valori live fase 4), il trend T1-T4, la sonda HTTP, il comando SSH e l'indirizzo Modbus da
  tag. Il progetto `test`, aperto nel cloud per il test 17, è rimasto aperto.
- **Le correzioni del collaudo**, un ramo `fix/collaudo-dev49` di A (come `814cbdd1` per la 2.25.0):
  1. `bar_sort` ordina sulla **lunghezza vera, senza segno** (decisione del maintainer; oggi il valore col segno:
     «Grid» a −1200 W va sotto «Battery» a 400 W). `barLayout.ts`, `bar_layout.rs`, un caso nel fixture condiviso, il
     controllo 4 del README del validatore;
  2. su LVGL un numero di 4 cifre sopra una colonna stretta sparisce, sul web no (Energy di CasaDomotica: «1610» e
     «1450»): `colFits = tw <= slot - 2` con le misure dei due font. Lo stesso margine sui due motori;
  3. il campo «max» della serie nell'IDE è stretto (10000 si legge «10(»);
  4. **il falso «Stale page: force a reload»** nel menu dell'account, su ogni pagina appena caricata: `paginaVecchia`
     (`sws-editor/src/versione.ts`) confronta l'ora della build del bundle (05:56 UTC) con la data di
     `index-admin.html` sul disco, che nell'immagine è quella della copia nel container (06:14 UTC). La regola accetta
     60 s: l'avviso esce dopo ogni build di immagine, nel cloud e sui pannelli;
  5. **la console fra circa 900 e 1150 px di finestra**: la colonna «Azienda» a una lettera per riga, il Salva a capo.
     `NARROW_WIDTH` guarda la finestra e non lo spazio del contenuto (`console/ElencoEScheda.tsx`), anche per
     «Persone»;
  6. **la console, «Pannelli», non si aggiorna da sola**: il 13-12 il TY570 `ty570-1ad-p1-087a9b` si è ricollegato
     alle 16:32:50, e la pagina del maintainer, caricata prima, lo mostrava ancora grigio con le 07:41:49. Il pallino e
     l'ultima connessione si aggiornano solo ricaricando la pagina (`console/Pannelli.tsx`);
  7. **il selettore della lingua anche nella pagina dei progetti** (decisione del maintainer, 13-12-2026). Oggi la
     lingua si sceglie solo nel menu utente dentro un progetto (e nelle preferenze dell'IDE): dalla pagina dei
     progetti non si cambia, e i template seguono la lingua dell'IDE. La chiave è `sws.uiLang`, già sincronizzata
     con le preferenze dell'account.
- **Semi nuovi o cresciuti**: [lo `state_lamp` con «ON»/«OFF»](docs/plans/semi/2026-12-13-state-lamp-testo-on-off.md)
  (le luci di Garage: nessuna voce corrisponde, bianco sul web e scuro su LVGL); tre dettagli del gauge nel seme
  [parametri di disegno](docs/plans/semi/2026-12-12-parametri-di-disegno-degli-oggetti.md).
- **Nella prossima dev entra anche il lavoro di B**: i preset del gauge (`28302f32`, voci GP1…GP7). B segnala una
  compatibilità per CasaDomotica: un gauge con angoli diversi da quelli del suo stile ora riempie la casella, quindi i
  gauge a semicerchio della casa cambiano posto e misura. A li controlla sulla dev che li contiene e li propone al
  maintainer. Proposte per la casa ancora aperte: la legenda della pagina Energy, lo stile arco o ISA per i gauge della
  potenza.
- **Prossimo passo**: il ramo `fix/collaudo-dev49` con le sette correzioni; poi una dev che le porti, col lavoro di B
  e `d45b92b8`, e il collaudo di PG-1…PG-3 col validatore sul TC620.
- **Chiusura con `/finalizza-giornata`** (13-12-2026, sera): il maintainer riprende da un altro account. Nessun ramo
  aperto, niente di non committato, `main` in pari con origin. Verdi: `cargo check`, `cargo fmt --check`,
  `cargo clippy -- -D warnings`, `cargo audit` (solo avvisi: `serde_derive` 1.0.229 ritirato, 24 avvisi consentiti),
  `pnpm lint`, `pnpm type-check`, la build web (in `tmp/`, per non toccare le istanze in esecuzione),
  `check_static.sh` (59 guardie). Il progetto `test` resta aperto nel cloud: il maintainer non ha detto di chiuderlo.

## ▶ Riprendere da qui — dev.49 sul gateway; il lavoro passa a due sessioni (2026-12-13, `ufficio`, sessione A)

- **La dev.49** (`a24ccf9b`, tag `2.28.0-dev.49`, pushati): B5, B6, il riepilogo, G1 e il piano del gauge (fasi 1-5).
  Build `build_dev.sh --arm64 --push`, 38 min. **Il gateway del cloud è sulla dev.49** (`82853276`, ripiego la dev.48);
  sul VPS tolte 46 immagini vecchie. Il TC620 va aggiornato dal maintainer («Aggiorna ora»), poi il collaudo.
- **Il lavoro in due sessioni** ([piano](docs/plans/2026-12-13-lavoro-in-due-sessioni.md), approvato il 13-12-2026):
  - la **sessione A** (questa, `ufficio`) fa collaudi, piani, build delle dev, cloud e CasaDomotica;
  - la **sessione B** (un'altra macchina) fa T5, il «⬇ CSV» del trend spostato nel canvas, `energy_view` su LVGL e il
    codice del portale di sviluppo;
  - ogni sessione squasha e pusha `main` col protocollo del piano. L'eccezione a «Un ramo alla volta» è in `CLAUDE.md`.
- Indice dei piani pulito: i template tradotti in archivio; le righe di trend e barre, pannello lento, valori live e
  prima fascia aggiornate.
- **Prossimo passo di A**: il piano breve di `energy_view` su LVGL (prima che B ci arrivi), poi il collaudo della
  dev.49 con `/test-changes` sul TC620 e nel cloud.

### Prima, nella stessa sessione — gauge fase 5 in `main`: lo stile ISA; il piano del gauge è finito nel codice (2026-12-13, `ufficio`)

Stessa sessione, dopo la fase 4. Il maintainer: «Implementa G1 e gauge», con lo squash a ogni fase e il collaudo alla
fine su una dev sola. La sessione non era interattiva: le scelte della fase sono di default, scritte nel piano.

- **Gauge fase 5 in `main`** (ramo `feat/gauge-style-isa` eliminato; [piano del gauge](docs/archive/2026-12-12-revisione-gauge.md),
  fase 5 «Fatto il 13-12-2026»).
  - `gauge_style: isa` (ISA-101): fondo scala grigio di 2 px, la banda grigia del campo normale fra le soglie più
    vicine, tacche grigie alle soglie, puntatore a triangolo fuori dal fondo scala, valore al centro, etichetta in
    basso. Nello stato normale niente colore saturo; in avviso puntatore giallo e riquadro contornato, in allarme
    puntatore rosso e riquadro pieno col valore bianco; il «!» sopra il riquadro; il valore non si sposta.
  - **Scelte da rivedere al collaudo se non piacciono**: la banda fra le soglie più vicine (con quattro soglie è il
    vero campo normale); il setpoint resta ambra (viene da `colori-predefiniti.json`); il colore della banda e del
    riquadro non sono campi.
  - **Cambiato per tutti gli stili**: con il puntatore a triangolo i numeri della scala stanno fuori dal puntatore.
    Nei template lo usa solo `o_p25_triangle` del validatore; CasaDomotica non lo usa.
  - Validatore: `v_p29` «Gauge ISA» e `v_p30` «Gauge ISA, light page», 8 controlli. Istantanee in `tmp/gauge-shots/`
    (`confronto-v_p29.png`, `confronto-v_p30.png`: sopra il web, sotto LVGL), uguali.
  - Controlli: `cargo test` 2555, vitest 3991, `check_static.sh` 59/59, lint, type-check, clippy, fmt: verdi. La build
    web è andata in `tmp/gauge-dist` (`vite build`): `sws-editor/dist` serve l'IDE 8462 del maintainer. Manca la
    conferma del maintainer: voci GA1…GA5 in `docs/COLLAUDI_IN_SOSPESO.md`; dopo il collaudo il piano si archivia.
  - CasaDomotica: nessun adeguamento obbligatorio. Proposta (solo col sì del maintainer, con la copia di sicurezza):
    lo stile arco, o l'ISA, per i gauge delle potenze di Energy e Garage.
- **Prossimo passo**: la dev con B5, B6, il riepilogo, G1 e il gauge (chiedere prima al maintainer); il push di `main`
  (chiedere); poi la legenda di Energy in CasaDomotica (col sì del maintainer); poi T5.

### Prima, nella stessa sessione — gauge fase 4 in `main`: lo stile strumento (2026-12-13, `ufficio`)

Stessa sessione, dopo la fase 3. Il maintainer: «Implementa G1 e gauge», con lo squash a ogni fase e il collaudo alla
fine su una dev sola. La sessione non era interattiva: le scelte della fase sono di default, scritte nel piano.

- **Gauge fase 4 in `main`** (ramo `feat/gauge-style-instrument` eliminato; [piano del gauge](docs/archive/2026-12-12-revisione-gauge.md),
  fase 4 «Fatto il 13-12-2026»).
  - `gauge_style: instrument`, un manometro: quadrante con ghiera, bande gialla e rossa delle soglie nella scala (niente
    fondo scala né arco del valore), tacche e numeri dentro, lancetta affusolata, perno senza foro; etichetta e unità
    sopra il perno, il valore in una finestrella col bordo del colore della soglia e il triangolo «!» dentro.
  - Forme nuove della disposizione: l'arco `band` e il rettangolo `window` (`kind: "rect"`), anche su LVGL.
  - Le tacche minori seguono il passo (1 per 2·10ⁿ, 4 per gli altri). **Per tutti gli stili** con `gauge_ticks` la
    scala finisce su un numero (`gaugeAxis` / `gauge_axis`): 0–120 con 6 tacche dà 0, 20 … 120. Nessun caso vecchio
    del fixture cambia.
  - **Scelte diverse dalla tavola, da rivedere al collaudo se non piacciono**: l'etichetta dello strumento in alto
    (in basso, a 160 px, il valore scendeva a 6 px); il triangolo dentro la finestrella (fuori copriva il «120»); la
    finestrella sotto i numeri di fondo scala quando lì il valore viene più grande. L'etichetta si riduce e poi si
    accorcia con «…» finché non tocca i numeri.
  - Validatore: `v_p28` «Gauge instrument» e la riga «Instrument» in `v_p27`. Istantanee web e LVGL in
    `tmp/gauge-shots/` (`web-v_p28.png`, `lvgl-v_p28.png`, `compare-v_p28.png`, `compare-v_p27-instrument.png`),
    uguali.
  - Controlli: `cargo test` 2552, vitest 3972, `check_static.sh` 59/59, lint, type-check, clippy, fmt: verdi. Manca la
    conferma del maintainer: voci GA4-1…GA4-7 in `docs/COLLAUDI_IN_SOSPESO.md`.
  - CasaDomotica: nessun adeguamento obbligatorio, i suoi gauge restano classici e non usano `gauge_ticks`.
- **Prossimo passo**: fase 5 del gauge (lo stile ISA, ramo `feat/gauge-style-isa`). Alla fine la dev con B5, B6, il
  riepilogo, G1 e il gauge; poi la legenda di Energy in CasaDomotica (col sì del maintainer); poi T5.

### Prima, nella stessa sessione — gauge fase 3 in `main`: gli stili arco e anello (2026-12-13, `ufficio`)

Stessa sessione, dopo la fase 2. Il maintainer: «Implementa G1 e gauge», con lo squash a ogni fase e il collaudo alla
fine su una dev sola. La sessione non era interattiva: le scelte della fase sono di default, scritte nel piano.

- **Gauge fase 3 in `main`** (ramo `feat/gauge-styles-arc-ring` eliminato; [piano del gauge](docs/archive/2026-12-12-revisione-gauge.md),
  fase 3 «Fatto il 13-12-2026»).
  - Campo `gauge_style`: `classic` (assente), `arc`, `ring`. Geometria e default per stile (`gaugeStyle.ts` /
    `gauge_style.rs`); il valore grande al centro che si riduce fino a starci (mai sotto 6 px); il triangolo con «!»
    in avviso e in allarme; soglie e setpoint fuori dall'arco; colori «auto» dal tono della pagina (`DarkPage` sul web,
    `colori_predefiniti::dark_page` su LVGL).
  - **Le regole degli angoli −135/135 sono uscite da `predefiniti-campi.json`.** Al cambio di stile il pannello toglie i
    campi uguali al default dello stile di prima. Le parti che lo stile non usa stanno dietro un «+».
  - Scelte da rivedere al collaudo, se non piacciono: il valore al centro usa `font_size` (non un corpo proporzionale
    al raggio come nella tavola); l'anello senza minimo e massimo; unità ed etichetta col tono della pagina negli
    stili nuovi.
  - Validatore: `v_p26` «Gauge styles» e `v_p27` «Gauge styles, light page». Istantanee web e LVGL in
    `tmp/gauge-shots/` (`*-v_p26.png`, `*-v_p27.png`), uguali; `v_p25` non cambia.
  - Controlli: `cargo test` 2548, vitest 3947, `check_static.sh`, lint, type-check, clippy, fmt: verdi. Manca la
    conferma del maintainer: voci GA3-1…GA3-7 in `docs/COLLAUDI_IN_SOSPESO.md`.
  - CasaDomotica: nessun adeguamento obbligatorio, i suoi gauge restano classici. **Proposta** (solo col sì del
    maintainer e con la copia di sicurezza): lo stile arco per i gauge delle potenze di Energy e Garage.
- Dopo: la fase 4 (fatta, sopra).

### Prima, nella stessa sessione — gauge fase 2 in `main`: i parametri di disegno e il pannello per parti (2026-12-13, `ufficio`)

Stessa sessione, dopo la fase 1. Il maintainer: «Implementa G1 e gauge», con lo squash a ogni fase e il collaudo alla
fine su una dev sola.

- **Gauge fase 2 in `main`** (ramo `feat/gauge-drawing-params` eliminato; [piano del gauge](docs/archive/2026-12-12-revisione-gauge.md),
  fase 2 «Fatto il 13-12-2026»).
  - 18 campi nuovi per arco, lancetta, tacche e numeri, quadrante e testo; un campo assente prende il valore dello stile
    (`gaugeStyle.ts` / `gauge_style.rs`, per ora solo il classico = l'aspetto della fase 1). Fixture: 34 casi e `styles`.
  - Tacche tonde (`niceAxis`), minori, niente minori né numeri sotto 120 px, numeri che non si toccano e non toccano
    l'arco. La lancetta scorre con `transition_duration_ms`, sul web e su LVGL (un ridisegno ogni 33 ms al più).
  - Su LVGL il canvas ha un margine per le forme fuori dal riquadro: il quadrante non è più tagliato.
  - Pannello: le parti «Arco», «Lancetta», «Tacche e numeri», «Quadrante» nella sezione «Stile»; la sezione «Colori» del
    gauge non c'è più (i colori stanno nella loro parte).
  - Validatore: `v_p25` «Gauge drawing», sei controlli. Istantanee web e LVGL in `tmp/gauge-shots/` (`*-v_p25.png`),
    uguali; la pagina della fase 1 non cambia.
  - Controlli: `cargo test` 2545, vitest 3916, `check_static.sh` 59/59, lint, type-check, clippy, fmt: verdi. Manca la
    conferma del maintainer: voci GA2-1…GA2-7 in `docs/COLLAUDI_IN_SOSPESO.md`.
  - CasaDomotica: nessun adeguamento. I suoi gauge non usano `gauge_ticks` né i campi nuovi: non cambiano.
- Dopo: la fase 3 (fatta, sopra).

### Prima, nella stessa sessione — gauge fase 1 in `main`: una disposizione per i due motori (2026-12-13, `ufficio`)

Stessa sessione, dopo G1. Il maintainer: «Implementa G1 e gauge», con lo squash a ogni fase e il collaudo alla fine su
una dev sola.

- **Gauge fase 1 in `main`** (ramo `feat/gauge-layout` eliminato; [piano del gauge](docs/archive/2026-12-12-revisione-gauge.md),
  fase 1 «Fatto il 13-12-2026»).
  - Modulo comune `canvas/gauge/gaugeLayout.ts` + `sws-core/src/gauge_layout.rs`, fixture `tests/fixtures/gauge-layout.json`
    (19 casi). Web da `canvas/gauge/Gauge.tsx`; LVGL da `gauge.rs` (canvas tiny-skia), via `lv_meter` e `angoli_gauge`.
  - Difetti corretti: decimali veri, geometria del web su LVGL, `show_value`, tacche delle soglie, zone a 0,55, colore
    del testo, `bg_color`, setpoint come segmento, «?» per il valore che manca, triangolo di fuori scala, testi diritti
    con gli specchi. Manuale riscritto.
  - Validatore: il gruppo nuovo «Gauges» con `v_p24` «Gauge basics», sette controlli. Istantanee web e LVGL in
    `tmp/gauge-shots/`, uguali.
  - Controlli: `cargo test` 2538, vitest 3890, `check_static.sh` 59/59, lint, type-check, clippy, fmt: verdi. Manca la
    conferma del maintainer: voci GA1-1…GA1-8 in `docs/COLLAUDI_IN_SOSPESO.md`.
  - CasaDomotica: nessun adeguamento. Cambia da solo: sui pannelli LVGL i gauge prendono l'aspetto dell'IDE; nel cloud
    i gauge senza dato mostrano «?».
- **Prossimo passo**: fase 2 del gauge (parametri di disegno e pannello per parti, ramo `feat/gauge-drawing-params`);
  poi le fasi 3-5. Alla fine la dev con B5, B6, il riepilogo, G1 e il gauge; la legenda di Energy dopo quella dev.

### Prima, nella stessa sessione — G1 in `main`: la griglia del trend e i numeri tondi (2026-12-13, `ufficio`)

Stessa sessione, dopo B6. Il maintainer: «Implementa G1 e gauge», con lo squash a ogni fase e il collaudo alla fine su
una dev sola.

- **G1 in `main`** (ramo `feat/trend-grid` eliminato; piano [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md),
  G1 «Fatto il 12-12-2026»). Le scelte del maintainer: numeri dell'asse Y sempre tondi; asse del tempo a 4 divisioni;
  `zero_line` spenta se manca.
  - Modulo comune `canvas/trendGrid.ts` + `sws-core/src/trend_grid.rs`, fixture `tests/fixtures/trend-grid.json`.
  - Il trend legge `grid_style`, `grid_line_width`, `grid_major_every`, `zero_line`; sezione «Griglia» nel pannello.
  - Validatore: `v_p23` «Trend grid», cinque controlli. Istantanee web e LVGL in `tmp/g1-shots/`, uguali.
  - Controlli: `cargo test` 2532, vitest 3860, `check_static.sh` 59/59, lint, type-check, clippy, fmt: verdi. Manca la
    conferma del maintainer: voci G1-1…G1-6 in `docs/COLLAUDI_IN_SOSPESO.md`.
  - Il piano trend e barre resta vivo solo per T5 (marker su LVGL), che viene dopo il gauge.
- **Prossimo passo**: il piano del gauge, fase 1 (base comune e difetti, ramo `feat/gauge-layout`); poi le fasi 2-5.
  Alla fine la dev con B5, B6, il riepilogo, G1 e il gauge; la legenda di Energy dopo quella dev.

### Prima, nella stessa sessione — barre B6 in `main`: qualità, colori, binario, ordine (2026-12-12, `ufficio`)

Stessa sessione, dopo B5.

- **B6 in `main`** (`3c5532a8`, ramo `feat/bar-colors-quality` eliminato; piano
  [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md), B6 «Fatto il 12-12-2026»). Nessuna dev per ora
  (scelta del maintainer): B5 e B6 entrano nella prossima. Le tre scelte del maintainer: nell'impilata il segmento Bad esce e il totale diventa «?»;
  `bar_sort` ordina sulla lunghezza disegnata, le barre Bad in fondo; ordine e binario solo per le barre affiancate.
  - Qualità per barra: una barra Bad, mai ricevuta o vecchia (`stale_after_s`) è grigia tratteggiata alta quanto il
    binario, con «?» al posto del valore e nella legenda. `bad_value_style: none` la spegne.
  - `bar_series[i].negative_color`, `bar_track` (il binario al 15 %), `bar_sort` (`none`, `desc`, `asc`), il pulsante
    «Colori automatici» (tavolozza chiara o scura secondo lo sfondo).
  - Validatore: `v_p22` «Bar chart colours and quality», sette controlli. Istantanee web e LVGL in `tmp/b6-shots/`.
  - Controlli: `cargo check`, build dell'editor in `tmp/b6-dist`, `check_static.sh` 59/59, `cargo test` 2528, vitest
    3832, lint, type-check, clippy, fmt: verdi. Manca la conferma del maintainer: voci B6-1…B6-6 in
    `docs/COLLAUDI_IN_SOSPESO.md`.
  - Un limite noto, annotato nel piano: su uno sfondo chiaro i testi del grafico a barre hanno ancora i colori fissi
    del tema scuro.
- **Il «1280» della pagina «Energy dati» di CasaDomotica**: non è un difetto dei dati. La pagina-finestra è 1200×800
  e i due trend da 600 la riempiono. Il 1280×800 del riepilogo «Impostazioni progetto» è la misura predefinita delle
  pagine del progetto, non quella della pagina aperta. Il maintainer ha scelto di correggere il riepilogo: «Pagine
  nuove: 1280×800», e una riga «Questa pagina: …» quando la pagina aperta ha un'altra misura. **In `main`**
  (`6accc6b9`, ramo `fix/page-size-summary` eliminato); da provare sulla prossima dev (voce PS-1).
- **CasaDomotica, pagina Energy, grafico `bar_potenze`** (scelte del maintainer fra le proposte di fine B6):
  - i colori automatici su tutte e 17 le serie: la tavolozza scura (lo sfondo del grafico è `#1e293b`), ripetuta
    dopo 8. Prima c'erano 14 colori scelti dal maintainer e tre serie con lo stesso verde. Fatto nel cloud col
    progetto chiuso (nessun container da togliere), copia `synoptics/Energy.yaml.prima-colori-automatici-2026-12-12`;
  - la scala comune c'era già: l'aveva messa il maintainer;
  - **da fare dopo la prossima dev**: la legenda a destra, per colonne (`bar_legend_position: right`,
    `bar_legend_order: columns`). La dev.48 del cloud e del pannello non conosce i campi di B5: non li disegna, e il
    primo salvataggio dall'IDE li cancella.
- **Prossimo passo**: la dev con B5, B6 e il riepilogo; poi la legenda di Energy; poi G1; poi il gauge; poi T5
  (il maintainer, 12-12-2026: «T5 possiamo rimandarla dopo i gauge, lvgl non è urgente»).

### Prima, nella stessa sessione — barre B5 in `main`: la legenda

Stessa sessione, dopo B4, la dev.48 e il piano del gauge.

- **B5 in `main`** (`112adb33`, ramo `feat/bar-legend` eliminato; piano
  [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md), «Fatto il 12-12-2026»). Nessuna dev per ora
  (scelta del maintainer): B5 entra nella prossima, con B6.
  - `bar_legend_position` (sotto, sopra, a destra), `bar_legend_order` (per righe o per colonne), `bar_legend_columns`
    (0 = automatico, da 1 a 6), `bar_legend_values` (il valore accanto al nome). Campi assenti = l'aspetto di prima.
  - Un tocco su una voce nasconde e mostra la barra: nel viewer web e su LVGL (`LV_EVENT_SHORT_CLICKED`: la pagina
    scorre ancora), non nell'editor. Nell'impilata il segmento esce dal totale.
  - Una correzione nata dalla prova: nell'orizzontale con la legenda a destra, valori e numeri dell'asse si fermano
    alla legenda.
  - Validatore: `v_p21` «Bar chart legend», sette controlli. Fotografata col runtime di prova (8597/8598, fermato)
    prima e dopo i tocchi: web e LVGL in `tmp/b5-shots/`.
  - Controlli: `cargo check`, build dell'editor in `tmp/b5-dist`, `check_static.sh` 59/59, `cargo test` 2526, vitest
    3815, lint, type-check, clippy, fmt: verdi. Manca la conferma del maintainer: voci B5-1…B5-5 in
    `docs/COLLAUDI_IN_SOSPESO.md`.
- **`main` pushato** col sì del maintainer: `f6c662fb` (docs(vps)), `56e9920a` (il piano del gauge), B5.
- **Prossimo passo**: B6 (colori e qualità per barra), poi la dev con B5 e B6; poi T5, G1; poi il gauge.

### Prima, nella stessa sessione — barre B4 in `main`: nomi e valori ruotati; poi la presa del frigorifero in CasaDomotica

Stessa sessione, dopo il collaudo della dev.47 e la correzione L5a (`f1ec8dc4`, in `main`).

- **B4 fatta** (piano [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md), «Fatto il 12-12-2026»):
  - `bar_label_angle` (0, 45, 90°): i nomi sotto le colonne affiancate, con la fascia che cresce fino al 40 %
    dell'altezza e «…» ai bordi. `bar_values_vertical`: i valori a 90°, affiancate e impilate. Solo in verticale.
  - Le scelte del maintainer prima del codice: la fascia in alto fissa; per i valori una spunta, non un angolo.
  - LVGL: le etichette dei canvas sono `FLOATING` (un nome a 90° sul bordo allargava il canvas e l'immagine si
    ripeteva), e un cambio di valore ridisegna solo il rettangolo dei pixel cambiati.
  - Validatore: `v_p20` «Bar chart angles», sei controlli. Fotografata col runtime di prova (8597/8598, fermato):
    web e LVGL in `tmp/b4-shots/` danno gli stessi testi nello stesso posto.
  - Controlli: `cargo check`, build dell'editor in `tmp/b4-dist`, `check_static.sh` 59/59, `cargo test` 2524, vitest
    3802, lint, type-check, clippy, fmt: verdi. Manca la conferma del maintainer: voci B4-1…B4-5 in
    `docs/COLLAUDI_IN_SOSPESO.md`.
- **Dev.48** costruita e pubblicata (`96e6aba1`, tag `2.28.0-dev.48`, amd64 e arm64): porta B4 e la correzione L5a.
  `main` e il tag pushati col sì del maintainer. **Gateway sulla dev.48** (`deploy/vps/STATO.md`; ripiego la dev.47
  `1a2fd292`). Il TC620 si aggiorna con «Aggiorna ora» (lo fa il maintainer): lì si collaudano L5a e B4-1…B4-5.
- **Piano del gauge scritto** (12-12-2026, da `/revisione-oggetto gauge`):
  [`docs/archive/2026-12-12-revisione-gauge.md`](docs/archive/2026-12-12-revisione-gauge.md), con la tavola negli
  allegati. Cinque fasi: base comune TS + Rust e i difetti (LVGL su canvas, via `lv_meter`), i parametri di disegno
  col pannello per parti (richiesta del maintainer: «più controllo da ide dei parametri disegno»), gli stili arco e
  anello, strumento, ISA. Il seme per gli altri oggetti:
  [parametri di disegno](docs/plans/semi/2026-12-12-parametri-di-disegno-degli-oggetti.md).
- **CasaDomotica, la presa del frigorifero del garage** (richiesta del maintainer, voce N-004 di `novita-casa.md`):
  fatta nel cloud, in sola lettura. La presa `plug.garage_fridge` con la disponibilità, la voce «Frigorifero garage»
  nel modulo Energia, un gauge «Frigorifero» 0–300 W nella pagina Garage, fuori pagina a destra (lo posiziona il
  maintainer). Non nello script `zigbee_plugs`: il «reporting perso» scatterebbe nelle pause del compressore. Nessun
  allarme: l'allarme grave aspetta il piano con lo storico. Copie `*.prima-frigorifero-garage-2026-12-12`; container
  del progetto tolto e gateway riavviato. Il validatore si vede all'apertura del progetto nell'IDE.
- **Dopo**: B5, B6, T5, G1; il seme del navigatore a riga singola subito dopo il piano dei grafici.

### Prima, nella stessa sessione — il pannello lento sui grafici: correzione nella dev.47, da provare sul TC620


Stessa sessione, dopo B3. B4 aspetta la prova di questa correzione (regola «un'anomalia che rovina l'uso passa
davanti»).

- **B3 in `main`** (`65499e63`). **Dev.46** costruita e pubblicata (`38e69390`); gateway sulla dev.46 (`2027018b`).
- **Il TC620 lento** (sola lettura, dev.44): col popup del trend di 24 ore della pagina Energy aperto e fermo, il
  thread principale del processo GPU di Chromium stava al 100 %. Chromium acceso da 7,6 giorni, 237 MB del processo
  GPU nello swap.
- **Il banco locale** in `tmp/bench-trend/` (fuori da git): `bench.cjs` e `trace.cjs`, con una copia dello storico di
  CasaDomotica (copiata dal pannello col sì del maintainer; sta solo in `tmp/bench-trend/casa-db/` e nel progetto del
  banco, da cancellare quando non serve più). Due cause: il flusso dei tubi ridipingeva la pagina 60 volte al secondo,
  anche sotto il popup; ogni mossa sul trend ridisegnava tutte le tracce (circa 12 500 segmenti a mossa).
- **La correzione** (piano
  [`docs/plans/2026-12-12-pannello-lento-sui-grafici.md`](docs/plans/2026-12-12-pannello-lento-sui-grafici.md), con le
  misure prima e dopo): lo sfondo del trend in cache, il flusso a scatti (12 al secondo, fase allineata), le animazioni
  ferme sotto la vista espansa. In `main` (`39fa36da`, ramo eliminato). Controlli verdi: `check_static.sh` 59/59,
  `cargo test` 2522, vitest 3787 (una corsa con un rosso sotto carico, mentre girava `cargo test`; le due dopo verdi),
  lint, type-check.
- **Dev.47** costruita e pubblicata (`1a2fd292`, tag `2.28.0-dev.47`); `main` e il tag pushati col sì del maintainer.
  **Gateway sulla dev.47** col sì del maintainer (`deploy/vps/STATO.md`; ripiego dev.46 `38e69390`). Il commit
  `docs(vps)` della dev.47 non è ancora pushato.
- **Collaudo della dev.47 del 12-12 sul TC620: 5 passate, 1 anomalia, 1 aperta.**
  - L1-L5 passate. Col popup fermo il processo GPU sta al 2,4 % (prima 100 %); la lettura col dito segue il dito.
  - Anomalia L5a: durante lo spostamento resta fermo un pezzo di traccia ai bordi. Il web non taglia le tracce al
    riquadro, LVGL sì.
  - L6 (la memoria dopo qualche giorno) resta aperta.
  - Misure e voci in `docs/COLLAUDI_IN_SOSPESO.md`.
- **Prossimo passo** (scelta del maintainer): il ramo `fix/trend-pan-margins`. Contiene due correzioni:
  - le tracce tagliate al riquadro, come su LVGL;
  - un tubo che si accende dopo una pausa scatta alla fase degli altri.

  Squash dopo i controlli, poi B4. Le due correzioni escono insieme nella dev.48, senza una build a parte.
- **In coda**: nella vista espansa il pulsante «⬇ CSV» del canvas è grande e sta sopra il numero più alto dell'asse Y,
  con un altro «⬇ CSV» nella barra (nel piano, «Un'osservazione in coda»).

### Prima, nella stessa sessione — barre B3 sul ramo `feat/bar-scale-grid`: scala comune, asse tondo, griglia

Stessa sessione, dopo B2. Il maintainer ha scelto «squash e prosegui con B3»: B2 è in `main` (`b9ef6187`, ramo
`fix/bar-labels` eliminato). B3 è fatta e committata sul ramo `feat/bar-scale-grid`, non mergiata, senza dev. `main` ha
T3, T4, B1, B2, l'ordine del piano e un seme nuovo, **non pushati**.

- **B3 fatta** (piano [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md), «Fatto il 12-12-2026»):
  - `bar_scale: shared`: una scala tonda per tutte le barre (dal `min`/`max` dell'oggetto, esatti; poi dall'unione
    delle serie, una serie senza conta 0..100; poi dai valori). Numeri tondi in un modulo nuovo, scritto due volte
    (`canvas/niceTicks.ts`, `sws-core/src/nice_ticks.rs`, fixture `nice-ticks.json`): passo 1, 2, 2,5 o 5 × 10ⁿ;
  - senza `bar_ticks` le tacche vengono dalla lunghezza dell'asse (una ogni 40 px col corpo 10, da 3 a 11);
  - griglia: `grid_style`, `grid_line_width`, `grid_major_every`, `zero_line`; `axis_color` (numeri) e `grid_color`
    (griglia) ora letti dai due motori; le linee degli assi sopra la griglia;
  - pannello: «Scala» per serie o comune, «Colori», il blocco «Griglia» in «Stile» (grigio con la scala per serie).
- **Validatore**: sottopagina nuova `v_p19` «Bar chart scale and grid», sette controlli nel README. Fotografata col
  runtime di prova (porte 8597/8598, fermato): web e LVGL in `tmp/b3-shots/` danno gli stessi assi, numeri e stili.
- **Controlli**: `cargo check`, build dell'editor in `tmp/b3-dist`, `check_static.sh` 59/59, `cargo test` su tutto il
  workspace (2522), vitest 3781, lint, type-check, clippy, fmt: verdi. Manca la conferma del maintainer.
- **Il collaudo**: `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo della fase B3», voci B3-1..B3-5.
- **CasaDomotica, da dire al maintainer** (niente si tocca senza il suo sì): nessun adeguamento obbligatorio. La pagina
  Energy ha `axis_color`/`grid_color` ai valori predefiniti: resta uguale. Con `bar_scale: shared` le sue 17 serie
  avrebbero un asse da −10000 a 10000 (l'unione dei loro `min`/`max`); la proposta è per la fine di B6.
- **Prossimo passo**: il collaudo e lo squash di B3, poi B4 (gli angoli dei nomi e dei valori); la dev.46 (T3, T4,
  B1, B2, B3) e il push quando il maintainer lo dice.

### Prima, nella stessa sessione — barre B2: un testo non si taglia mai

B2 è in `main` (`b9ef6187`).

- **B1 in `main`** (`c1a684fa`): la geometria del grafico a barre in una funzione sola, scritta due volte
  (`sws-core/src/bar_layout.rs`, `canvas/barChart/barLayout.ts`); il web disegna con `BarChart.tsx`, il pannello con
  `barre.rs`. Col corpo 10 il disegno è identico a prima.
- **B2 fatta** (piano [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md), «Fatto il 12-12-2026»):
  - un testo del grafico ci sta, si accorcia con «…», o non si disegna; un numero non si accorcia mai. La larghezza
    dei testi entra come funzione: il browser misura col canvas (`canvas/textWidth.ts`), il pannello col font di LVGL;
    i 24 casi del fixture con la stima 0,6 × corpo;
  - valori oltre la punta, poi dentro la punta, poi niente; nomi con «…» alla colonna (in orizzontale la colonna al
    più il 40 %); il titolo Y nella sua fascia e accorciato; le tacche orizzontali sotto il grafico; la legenda al più
    il 35 % dell'altezza, poi «+k»;
  - pannello proprietà: caselle che dicono il vero, `warn_low`/`alarm_low`; un grafico nuovo senza `min`/`max`;
  - manuale riscritto (tre errori corretti).
- **Validatore**: sottopagina nuova `v_p18` «Bar chart texts», sei controlli nel README; `v_p17` aggiornata alla
  fascia del titolo. Fotografate col runtime di prova (porte 8597/8598, fermato): LVGL e web in `tmp/b2-shots/`. Un
  nome si accorcia a lettere diverse sui due motori, come atteso; «12.5 W» ci sta su tutti e due.
- **Controlli**: `cargo check`, build dell'editor in `tmp/b2-dist`, `check_static.sh` 59/59, `cargo test` (core 268,
  viewer 523, sws-web 1280), vitest 3749, lint, type-check, clippy, fmt: verdi. Manca la conferma del maintainer.
- **Il collaudo**: `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo della fase B2», voci B2-1..B2-6 (e B1-1..B1-4).
- **Prossimo passo**: squash di B2, poi B3 (scala comune, asse tondo, griglia: i primi campi nuovi); la dev.46 (T3,
  T4, B1, B2) e il push quando il maintainer lo dice.
- **CasaDomotica**: nessun adeguamento obbligatorio. Cambia l'aspetto senza toccare il file: la pagina Energy
  (17 serie, legenda accesa, alta 277 px) avrà la legenda di 7 righe, 13 nomi e «+4», al posto di 9 righe che
  schiacciavano le barre. B5 porterà la legenda a destra e per colonne. La copia vera è sul VPS, non letta.

## ▶ Riprendere da qui — trend T3 e T4 in `main`, senza dev e senza push: i marker di misura nella vista estesa del web (2026-12-12, `ufficio`)

Stessa sessione di notte, dopo lo squash di T3: il maintainer ha detto «Prosegui». A fine lavoro ha scelto di nuovo
«squash, niente build»: T4 è in `main` (`fa1927f2`, ramo `feat/trend-markers-web` eliminato). `main` ha T3 e T4
**non pushate**, senza tag e senza immagine.

- **T4 fatta** (piano [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md), «Fatto il 12-12-2026»):
  - nella vista estesa un tocco mette un marker (M1, M2, …), un tocco su un marker lo toglie, «Pulisci marker» li
    toglie tutti; via il modo ✛ e i cursori A/B;
  - campo `trend_max_markers` (2..6, default 2), sottosezione «Marker di misura» della sezione Scala;
  - sotto il grafico «da» e «a» e una tabella con le misure della rotta T3, una riga per traccia visibile;
  - le regole in `canvas/trendMarkers.ts` sul fixture `tests/fixtures/trend-markers.json`, pronte per il gemello Rust
    di T5;
  - le decisioni del maintainer: misure sempre dal prima al dopo, solo le tracce visibili, massimo da 2 a 6.
- **Validatore**: sottopagina nuova `v_p16` «Trend markers» nel gruppo «Charts», con `p16.power` (1200 W),
  `p16.pump` (on/off di 5 min, calcolato) e `p16.flow` (triangolo in m³/h); 7 controlli nel README. Il controllo 8 di
  `v_p15` rimanda lì.
- **Controlli**: `cargo check`, build dell'editor in `tmp/t4-dist` (non in `dist`, per l'IDE della 8462),
  `check_static.sh` 59/59, `cargo test` tutto verde (sws-web 1280), vitest 3721, lint, type-check, clippy
  `-D warnings`, fmt. Manca la conferma del maintainer.
- **Il collaudo**: `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo delle fasi T1-T4 del trend», voci T4-1..T4-6. Servono 12
  minuti di storico dopo il deploy del validatore (32 per T4-5).
- **Prossimo passo**: la dev.46 (con T3 e T4; amd64 e arm64, gateway) e il push di `main` e del tag, quando il
  maintainer lo dice; poi il collaudo T1-T4; poi T5 (marker su LVGL, gemello Rust di `trendMarkers.ts`).
- **CasaDomotica**: nessun adeguamento. Cambia solo un comportamento: nella vista estesa dei trend della pagina Energy
  un tocco mette un marker invece dei cursori A/B. Da proporre: `trend_max_markers` sui due trend da 24 h, se il
  maintainer vuole confrontare più di due istanti.

## ▶ Riprendere da qui — trend T3 in `main`, senza dev e senza push: misure sul server, unità nelle letture (2026-12-12, `ufficio`)

Sessione di notte da casa, dopo `/riprendi`: il maintainer non voleva collaudare («porta avanti lo sviluppo»). A fine
lavoro ha scelto «squash, niente build»: T3 è in `main` (`b38627c1`, ramo `feat/trend-measures-api` eliminato),
**non pushata**, senza tag e senza immagine. La dev si fa alla prossima sessione.

- **T3 fatta** (piano [trend e barre](docs/plans/2026-12-10-grafici-trend-e-barre.md)):
  - `GET /api/history/measures?tags=&from_ms=&to_ms=` con `sws_historian::measures_between`: valori ai due istanti,
    Δ, min, max, media e integrale pesati sul tempo, pendenza; per le tracce on/off tempo acceso e commutazioni;
  - i testi delle misure e delle letture in `sws-core/src/trend_measures.rs` e `canvas/trendMeasures.ts`, sullo stesso
    fixture `tests/fixtures/trend-measures.json`;
  - la finestra dei valori e il valore attuale (una traccia) con decimali e unità del tag, web e LVGL;
  - le decisioni del maintainer di stanotte: prefissi su tutte le unità, valore attuale con l'unità, Uncertain buono,
    il punto come separatore. Scostamenti nel piano (T3, «Fatto il 12-12-2026»).
- **Un test della console** (lavoro del portatile, nello stesso squash) non passava mai su `ufficio`: «a company in the trash»
  cliccava la scheda «Delete» prima che il dettaglio comparisse. Corretto il test, non il prodotto.
- **Controlli**: `cargo check`, `pnpm build`, `check_static.sh` 59/59, `cargo test` (sws-web 1280, viewer 519, core
  265), vitest 3695, lint, type-check, clippy `-D warnings`, fmt: tutti verdi. Manca la conferma del maintainer.
- **L'IDE di prova sulla 8462** (`.run-editor-2`, acceso dal 07-12) serve `sws-editor/dist`: il `pnpm build` di
  stanotte l'ha riscritta, quindi una pagina ricaricata lì prende la SPA con T3. È compatibile col suo server; la
  sessione non l'ha fermato né toccato.
- **Il collaudo** è `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo delle fasi T1-T3 del trend»: T1-3..8, T2-1..5, F-1..3
  e le voci nuove T3-1 (unità nelle letture, controllo 14 del validatore) e T3-2 (la rotta, controllo 15). Il TC620
  di casa è ancora sulla dev.42: serve «Aggiorna ora».
- **Prossimo passo**: la dev.46 (amd64 e arm64, gateway) con push di `main` e del tag, quando il maintainer lo dice;
  poi il collaudo; poi T4 (marker e misure sul web).
- **CasaDomotica**: nessun adeguamento obbligatorio. Da proporre: niente di nuovo da scrivere, le letture della pagina
  Energy prendono da sole l'unità dei tag (se i tag ce l'hanno).

## ▶ Riprendere da qui — console aziende in `main` con la dev.45 sul gateway; collaudo da fare (2026-12-11, `ut1-HP-EliteBook-850-G6`)

Chiusa con `/finalizza-giornata`: `main` è **su origin** (`1d3d7b9f` e il commit di questo riepilogo).

- **Console aziende**, piano [console aziende](docs/plans/2026-12-11-console-aziende-numeri-schede-cestino.md), quattro
  fasi, squash `1d3d7b9f` (ramo `feat/company-delete-trash` eliminato in locale; su origin resta il ramo, che si può
  cancellare):
  - A e B: utenti, progetti, pannelli e spazio nella tabella «Companies»; scheda in tre parti con il Save in testata;
    elenco prima della scheda sotto 900 px, anche in «People»;
  - C e D: azienda e utente nel cestino per 30 giorni, con ripristino e spostamento dei progetti e dei pannelli
    (schema 10 di `identita.db`, `sws-web/src/admin_trash.rs`, `console/Cestino.tsx`, HOWTO §37).
- **Dev.45** (`aa54db52`, tag su origin, immagini amd64 e arm64) costruita dal ramo; **il gateway di
  `sws.soligo.net` gira la dev.45** dalle 20:45. `identita.db` è alla revisione 10; la copia della revisione 9 è in
  `gateway-config/identita.db.prima-2.28dev45` sul VPS (`deploy/vps/STATO.md`).
- **Lo squash è entrato in `main` prima del collaudo**, su scelta del maintainer. Il piano resta «in corso» finché il
  collaudo non passa.
- **Prossimo passo**: collaudo con `/test-changes` delle voci «Console: numeri delle aziende…» (4) e «Console: aziende
  e utenti nel cestino…» (5) di `docs/COLLAUDI_IN_SOSPESO.md`, su aziende di prova create apposta, mai su Pixsys. Se
  passa, il piano va in `docs/archive/`.
- Il `cargo fmt` di `sws-core/src/tag.rs` è entrato con lo squash: la CI «Rust lint» di `main` torna verde.
- PowerCycleBench (blocco qui sotto): il maintainer crea l'utente Operatore e fa il deploy sul PLX800; il Modbus del
  dispositivo 192.168.1.98 ha la porta 502 chiusa.

## ▶ Riprendere da qui — banco cicli su PLX800, prima versione del progetto (2026-12-11, `ut1-HP-EliteBook-850-G6`)

- **`PowerCycleBench`** in [`docs/progetti/power-cycle-bench/`](docs/progetti/power-cycle-bench/README.md)
  (decisione del maintainer: «committalo in docs»): generatore `build.py`, script `bench_tick.py`, progetto in
  `project/`, dispositivi finti `fake_devices.py`. 16 posti, 19 sorgenti (`io`, `probe`, `ssh`, 16 Modbus con
  `host_tag`), 4 pagine 1920×1080 (Banco, Dispositivi, Impostazioni, Report), italiano e inglese.
- Provato sul PC con un runtime locale (sandbox RestrictedPython vera) e tre dispositivi finti: cicli completi,
  «fermati» e «continua» su un dispositivo guasto e su un contatore bloccato, pausa e stop, azzeramento in Modbus,
  import dello ZIP. Un difetto trovato e corretto nella prova: «Avvia» con l'alimentazione già accesa ora spegne prima.
- ZIP per il cloud: `sws/tmp/PowerCycleBench.zip` (si rifà con `build.py --zip`). Senza la password SSH.
- **Il PLX800 di prova ha la dev.22** (letto via SSH l'11-12): va portato alla dev.41 o dopo prima del deploy. Il
  maintainer lo stava aggiornando.
- Visti nella prova, del prodotto: la cella scrivibile della tabella è bianca col tema chiaro e mostra `0` per una
  stringa vuota (la fase 3 del piano, il «campo di testo»).
- **Prossimo passo**: import nel cloud, password SSH nella sorgente `ssh`, deploy sul PLX800, collaudo col
  teleruttore; poi i simboli con l'assistente IA.

## dev.43 con le correzioni del collaudo del trend; il collaudo riprende dal test 3 (2026-12-11, `ufficio`)

Chiusa con `/finalizza-giornata`: `main` e i tag `2.28.0-dev.41..43` sono **su origin** (push alle 08:00, poi questo
commit). Il maintainer riprende in ufficio.

- **Collaudo di T1+T2 sulla dev.42** (TC620, web col dito, CasaDomotica pagina Energy), fermato dopo il test 2 perché
  il maintainer doveva andare. Passate T1-1 e T1-2; T1-4 passa per lo zoom; il primo ↶ di T2-1 funziona. Tre
  anomalie (`docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo delle fasi T1-T3 del trend»):
  - **A1** i pulsanti del trend erano troppo piccoli per il dito (16-18 px);
  - **A2** lo zoom col dito prendeva i valori appena il dito si spostava di 8 px in verticale;
  - **A3** il tocco sulla linea della finestra fissa doveva stare entro 10 px.
- **La correzione** `17f80f7c` (ramo `fix/trend-touch-targets`, squashato ed eliminato), con le decisioni del
  maintainer:
  - A1: il lato dei pulsanti è `trend_button_pct` % del lato minore (default 10), fra 28 e 48 px. È un campo nuovo
    nella sezione Scala. Sul web ⤢ passa nella fila dei pulsanti (prima stava in SVG sopra «⬇ CSV»);
  - A2: col dito lo zoom prende i valori solo oltre un quarto dell'altezza del grafico; il mouse resta a 8 px;
  - A3: col dito il margine sulla linea è il lato dei pulsanti; il mouse resta a 10 px.
- **dev.43** (`5b7e1398`): amd64 (14 min), arm64 (16 min) e il pacchetto del Tiny TY (13 min), immagini su ghcr.
- **Gateway del cloud** sulla **dev.43** dalle 08:20, verificato `healthy` (`deploy/vps/STATO.md`, copia
  `prima-2.28dev43`). `/health` risponde 200 in chiaro sulla 8444.
- **Tiny TY del garage** (`ty570-1ad-p1-…`, raggiunto da `ufficio`) sulla **dev.43**, installato con `install.sh`
  sopra la dev.40. Progetti e configurazione restano; runtime e viewer attivi; nessun errore nel log. La chiave
  `root@debian` non è tornata.
- Verdi prima dello squash: `cargo check`, `cargo test` (runtime 1271, core 257, viewer 516), vitest (3666), lint,
  type-check, build della SPA, `cargo fmt --check`, `clippy -D warnings`, `cargo audit` (24 avvisi ammessi),
  `check_static` 59/59 dopo il push dei tag.
- **Prossimo passo**: il collaudo con `/test-changes` sulla dev.43, dal **test 3** (T1-3), più F-1..F-3 (i controlli
  2, 4 e 13 del validatore). In ufficio c'è il WP630: lì si provano anche le voci LVGL (T2-5, F-1 su LVGL). Il TC620
  di casa va aggiornato alla dev.43 con «Aggiorna ora». Poi T3 da `main` (`feat/trend-measures-api`).
- In coda (osservazione dell'11-12): il riquadro dei «Value» nell'editor dei simboli, nel blocco qui sotto.
- Cosa ha deciso la skill da sola: niente. Push di `main` e dei tag, gateway e TY sono scelte del maintainer al passo
  0.

## trend, fasi T1 e T2 in `main`, dev.41 e dev.42 (2026-12-11, `ufficio`)

Piano [`docs/plans/2026-12-10-grafici-trend-e-barre.md`](docs/plans/2026-12-10-grafici-trend-e-barre.md), 12 fasi
(`b0f1aa5a`). Fatte T1 e T2; la prossima è **T3** (le misure sul server, unità e decimali nelle letture).

- **T1** `690f8e27`: la macchina dei gesti condivisa (`canvas/trendGesture.ts`, `sws-core/src/trend_gesture.rs`,
  `tests/fixtures/trend-gestures.json`). Un tocco ferma la finestra dei valori e la lascia; un tocco lontano la sposta,
  uno sulla linea la chiude; il trascinamento legge e al rilascio la finestra resta; tenere 500 ms e trascinare zooma.
- **T2** `fa5db7d1`: la pila delle viste nello stesso modulo. ↶ torna allo zoom prima, ⟲ torna alla diretta e toglie
  anche ◀/▶; trascinare dentro uno zoom sposta il grafico, mai oltre l'adesso (Shift+trascina col mouse zooma). Nella
  vista estesa un preset come «1h» resta in diretta. Su LVGL lo spostamento sposta i pixel dello sfondo in cache.
- **Validatore**: gruppo nuovo «Charts» con la pagina `v_p15` «Trend»; 12 controlli nel README, «Charts ▸ Trend».
  Il README contava 6 gruppi e non conosceva «Phone»: ora 8 gruppi e 23 pagine.
- **dev.41** (`91675300`, T1) e **dev.42** (`5f9b195c`, T1+T2): immagini amd64 e arm64 su ghcr, tag mobili `dev-*`
  spostati. I tag git `2.28.0-dev.41` e `2.28.0-dev.42` sono su origin dall'11-12 (`/finalizza-giornata`).
- **Gateway del cloud**: sulla **dev.42** (`5f9b195c-amd64`) dall'11-12-2026, verificato `healthy`
  (`deploy/vps/STATO.md`, copia `prima-2.28dev42`). La dev.41 non ci è andata: il classificatore dei permessi ha
  fermato il primo cambio del quadlet («Destructive or Unwanted Actions»). Col sì del maintainer in sessione e tre
  passi separati il cambio è passato. Il container di CasaDomotica (chiuso dal maintainer) si ricrea all'apertura.
- Verdi prima di ogni squash: `cargo check`, `cargo test` (runtime 1271, core 256, viewer 513), vitest (3659),
  `pnpm build` in una cartella separata, lint, type-check, `clippy -D warnings`, `check_static` (58/59, la rossa è il
  tag non pushato).
- Difetto che c'era già: `cargo clippy --tests` su `sws-core` si ferma su `stili_tubo.rs:733` («type `Caso` is more
  private than `esegui`»). La CI non controlla il codice di test, quindi non la ferma.
- **Il collaudo**: `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo della fase T1 del trend» (T1-1..8 e T2-1..5), sulla
  dev.42, con il validatore (`v_p15`). Il web col dito (TC620 o telefono) e col mouse; LVGL su un pannello aggiornato
  con «Aggiorna ora».
- **Prossimo passo**: il collaudo con `/test-changes`, poi T3 da `main` (`feat/trend-measures-api`).
- **In coda, dopo il lavoro in corso** (osservazione del maintainer, 11-12-2026, sul simbolo «Asciugatrice» di
  CasaDomotica): nell'editor dei simboli il riquadro di un ingresso «Value» (`potenza`, `energia`) non si seleziona,
  non si sposta e non si ridimensiona col mouse. Si cambia solo coi numeri x, y, width, height del pannello. Il
  riquadro è una geometria della parte (`partDefaults`, `kind === "value"`, `symbols/editor/model.ts`), non una
  forma; il suo livello resta vuoto («Empty: new shapes go here»). Il canvas ha già i trascinamenti `anchor` (perno
  del rotore), `slide` (contorno tratteggiato) e `port` (`Drag`, `SymbolEditor.tsx:85`), ma nessuno per i riquadri.
  Idea: un contorno tratteggiato con le quattro maniglie, come `slide`, per `value` e per gli altri riquadri
  (`bubbles`, `smoke`, `flame`, `level`). Da chiedere prima: le maniglie solo con l'ingresso scelto, o sempre.

## fasi 2b e 2c in `main`, collaudate (2026-12-10, `ut1-HP-EliteBook-850-G6`)

- **Squash in `main`**, uno per ramo: `07cf21ed` fase 2b (token del canvas), `494c9b41` fase 2c (testata,
  Configurazione, operatore sul telefono, pagina iniziale). Alberi verificati, rami locali eliminati. **Pushato su
  `main`** da `/finalizza-giornata` del 10-12. Su origin restano i rami `wip/ufficio-2026-12-10-canvas-tokens`,
  `wip/ut1-HP-EliteBook-850-G6-20261210-fase-2c` e `wip/ut1-HP-EliteBook-850-G6-20261209-bench-ssh-exec`, tutti già in
  `main`: si tolgono con un push, solo col sì del maintainer.
- **Decisione di `/finalizza-giornata`**: `cargo audit` era rosso per cinque avvisi nuovi di `lettre` (RUSTSEC-2026-0665
  ..0669, del 09-12). Correzione compatibile `35c4d7e6`, `lettre` 0.11.26, solo `Cargo.lock`, da un ramo
  `fix/finalizza-2026-12-10` squashato ed eliminato. Dopo: `cargo audit` (24 avvisi ammessi), clippy, `cargo test`,
  `fmt`, lint, type-check, `pnpm build`, `check_static` verdi.
- **Collaudo della fase 2c del 10-12 su IDE 8460 e un telefono Android (runtime locale 7443): C1-C7 passati, sei
  anomalie, tutte corrette prima dello squash**:
  1. sul telefono la barra delle sezioni stava sotto la barra degli indirizzi (`100dvh`);
  2. il setpoint inviato non si cambiava più senza uscire dal foglio;
  3. le frecce del campo numerico erano troppo piccole («−» e «+» da 52×48);
  4. un tocco sul comando disegnato nella pagina non faceva niente (ora apre il suo foglio);
  5. un dito tenuto sul comando non apriva il foglio (contava solo un tocco sotto 500 ms);
  6. all'apertura del progetto la barra di stato diceva «No warnings»: gli avvisi del validatore non si leggevano.
  Due richieste del maintainer sono entrate nel collaudo: albero e proprietà aperti insieme in «Concentrata», e il
  telefono in orizzontale («Ruota», il pannello laterale).
- **Restano da provare con la dev** (in `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo della fase 2c»): C7 punto 8
  (connessione persa), punti 10 e 11, e C8 (la pagina iniziale del cloud).
- Da guardare del maintainer: un allarme su un tag che non esiste. L'IDE crea il tag da solo, quindi l'avviso non
  compare; il maintainer lo controlla alla prima occasione.
- Seme nuovo: [il PIN che non lascia traccia nel log](docs/plans/semi/2026-12-10-pin-inviato-o-saltato-nel-log.md).
  Il piano della 2c è in archivio.
- Verdi sul ramo prima dello squash: `cargo check`, `cargo test` (2471), vitest (3620), `pnpm build`, `lint`,
  `type-check`, `check_static` (59/59).
- **Prossimo passo**: la dev.41 (porta anche il banco, blocco qui sotto), poi `/test-changes` con le voci rimaste
  della fase 2c e quelle di «Collaudo della dev.41».

## Il banco è in `main`, pronta la dev.41 (2026-12-10, `ut1-HP-EliteBook-850-G6`)

- I tre rami del banco sono riportati sul `main` di `ufficio` (`599029b8`) e squashati in ordine, uno per ramo:
  `b0b4e6a0` template tradotti, `d57625b0` sonda HTTP con `host_tag` e qualità negli script, `f2ae85d9` comando SSH.
  Alberi verificati, rami locali eliminati (anche la copia `wip/…-bench-ssh-exec`). **Su origin resta il ramo
  `wip/ut1-HP-EliteBook-850-G6-20261209-bench-ssh-exec`**: si toglie con un push, solo col sì del maintainer.
- Conflitti risolti: `CHANGELOG.md` (le due sezioni tenute), `riconciliaTag.ts` (la riga Modbus di `main` e i rami
  `http_probe`/`host_tag` insieme), il README del validatore (le prove 6-9 della fase 4 prima del gruppo Communication),
  `docs/plans/README.md` (tolte le tre righe dei piani che `main` aveva già archiviato).
- Verdi su `main`: `cargo fmt --check`, `clippy -D warnings`, `cargo audit` (24 avvisi ammessi), `cargo test` (2471),
  vitest (3587), `pnpm build`, `lint`, `type-check`, `check_static` (59/59). Non pushato.
- **Prossimo passo**: la dev.41 (amd64, gateway e IDE), poi `/test-changes` con le voci di «Collaudo della dev.41» in
  `docs/COLLAUDI_IN_SOSPESO.md`: fase 4 dei valori live e banco fasi 1-2.
- **Fase 2c (Claude Design), stessa sessione**: canvas nuovo https://claude.ai/artifact/QAmbPtRqm7feJhpzDorW4o, fatto dal pacchetto del 10-12 (copiato da casa in `sws/tmp/pacchetto-claude-design/`). Quattro pagine: editor e Configurazione, operatore sul telefono, pagina iniziale, note file per file. Sorgenti in `sws/tmp/canvas-2c/`. Il canvas sta nell'account Claude di questa sessione; quello del 07-12 sta in un altro account. Da rivedere col maintainer; nessun codice scritto.
- Il ramo `wip/ufficio-2026-12-10-canvas-tokens` parte da `48679c9c`: al riporto su questo `main` i conflitti attesi
  sono in `CHANGELOG.md` e `NOVITA.yaml`.

## Dalla fase Design: il pacchetto nuovo per Claude Design (2026-12-10, `ufficio`)

- **Si riparte dalla fase Design** (richiesta del maintainer): fase 2c del piano
  [aspetto grafico unificato](docs/archive/2026-12-06-aspetto-grafico-unificato.md). Il maintainer ha Claude Design anche
  in un altro posto, che non vede il canvas del 07-12. Il pacchetto aggiornato è in `sws/tmp/pacchetto-claude-design/`
  (zip accanto, 5,7 MB; quello del 07-12 è in `pacchetto-claude-design-vecchio-0712`). Dentro:
  - `canvas-precedente/`: i 26 file del canvas del 07-12 (direzione A scelta, token, stati, sito, operatore `op-*`);
  - `schermate/`: l'IDE di oggi **col ramo dei token**, chiaro e scuro (le `11-viewer-mobile-*` restano del 07-12);
  - `sorgenti/` e i file di lingua aggiornati;
  - `LEGGIMI.md`: cosa è fatto, cosa è deciso, cosa è respinto (i neutri del canvas) e le tre aree da disegnare:
    testata dell'editor, barra di stato, menù e Configurazione; l'operatore sul telefono; la pagina iniziale.
  - Il prossimo passo: il maintainer porta il pacchetto a Claude Design; la sessione dopo parte dal risultato.
- **Ramo `feat/canvas-tokens`** (`5467f6e7`, da `main` `48679c9c`), pushato come
  **`wip/ufficio-2026-12-10-canvas-tokens`**, non mergiato: la fase 2b, i token del canvas nell'IDE, con le scelte del
  maintainer dopo il confronto sulla pagina vera (8466 ramo, 8468 `main`): font IBM Plex dal bundle, arancio
  `#c2500f` (il testo sopra diventa chiaro), 44 px e scala del testo 28/20/16/14/12 su progetti, accesso, console e
  presentazione; raggi 4/6/8; card senza ombra. **I neutri del canvas non entrano.** La presentazione è ora una entry di
  Vite (`sws-editor/presentazione.html`), solo per il font. CHANGELOG e NOVITA sono nel ramo.
  - Verdi sul ramo: type-check, lint, vitest (3578; aggiornato l'atteso di `soberButtons.test.tsx`: l'inchiostro del
    primario ora è chiaro), `pnpm build`, `check_static` (59/59).
  - Restano: le foto prima/dopo delle altre pagine (punto 8 della fase 2b) e la revisione del maintainer, poi lo squash.
    Mai risposto: i due ritocchi facoltativi «filtri delle colonne a 36 px» e «bordi visibili nel tema chiaro».
  - Per riprendere: `git checkout -b feat/canvas-tokens origin/wip/ufficio-2026-12-10-canvas-tokens`.
- File di lavoro in `sws/tmp/token-canvas/` (foto, script Playwright, copie dei progetti, credenziali di prova). Gli
  IDE di prova 8466 e 8468 sono fermati. L'ultimo `pnpm build` è su `main`: l'istanza 8462, che serve
  `sws-editor/dist`, ha di nuovo le pagine di `main`.
- **Il resto non cambia** (sezione sotto): il ramo del banco da chiudere su `main`, poi la dev.41 e il collaudo. (Fatto il 10-12: vedi sopra.)
- Scelte della skill di chiusura: nessuna oltre le risposte del passo 0. `main` pushato con tutti i controlli verdi.

## Il tag dalla scheda del dispositivo Modbus, le azioni dei progetti (2026-12-09, `ufficio`)

- **In `main` (`e10f9c7d`, squash del ramo `feat/device-tag-properties`, eliminato), non pushato, nessuna dev
  costruita** (scelta del maintainer: la dev.41 dopo, insieme al ramo del banco). La **fase 4** del piano
  [valori live dei dispositivi](docs/plans/2026-12-05-valori-live-dei-dispositivi.md), col piano breve approvato nella
  sezione «Fase 4, il piano breve».
  - Ogni riga delle mappature Modbus ha descrizione, storico, ⚙ e λ del suo tag: gli stessi pannelli della vista Tags
    (`tag/TagMetaPanel.tsx`, `tag/TagExpressionPanel.tsx`). Dove scrive la riga: `config/sorgenti/rowTag.ts`.
  - La colonna «Valore» è il tag, o un'anteprima in corsivo prima che il tag esista (`config/sorgenti/previewValue.ts`).
  - Le bozze di variabili e tipi stanno nello **store** (`tagsDraft`, `typesDraft`); il Save scrive allarmi, tipi,
    variabili, poi le altre sezioni (`sectionRank`).
  - Corretto `deduciTipo`: un nome non dichiarato in una riga Modbus nasceva `f64`, ora col tipo del ＋.
  - Richiesta di metà giornata: le azioni dei progetti sono pulsanti sulla riga, senza «Apri →» e senza «⋯».
- **Controlli verdi sul ramo**: `cargo check`, `cargo test` (36 suite), vitest (3578), `pnpm build`, `lint`,
  `type-check`, `check_static` (59/59), `check_novita`. Manca il collaudo del maintainer.
- **Prossimo passo**: chiudere il ramo del banco (`wip/ut1-HP-EliteBook-850-G6-20261209-bench-ssh-exec`, sezione
  sotto). Va riportato su questo `main`: i conflitti attesi sono in `CHANGELOG.md`, `NOVITA.yaml`, `STATUS.md` e
  `docs/COLLAUDI_IN_SOSPESO.md`. Poi la dev.41 (amd64, gateway e IDE) e il collaudo con `/test-changes`: le voci di
  «Collaudo della dev.41» in `docs/COLLAUDI_IN_SOSPESO.md` (per la fase 4, le prove 6-9 del README del validatore).
  Dopo il collaudo il piano dei valori live va in archivio.

## Banco PLX800 fasi 1-2, template tradotti, demo PLX800 (2026-12-09, `ut1-HP-EliteBook-850-G6`)

- **Pushati**: `main` (3 commit: `c74a11ca` demo PLX800 + LogicLab fase 3, `47db7c2e` nuovo progetto con più aziende
  e pagina adattata, `515a49ce` piano dei template tradotti) e il ramo **`wip/ut1-HP-EliteBook-850-G6-20261209-bench-ssh-exec`**,
  copia di `feat/bench-ssh-exec`. Quel ramo contiene i tre rami aperti, annidati e **non collaudati**:
  1. `feat/template-descriptions-i18n` (`d2bf88ab`): `label` e `description` dei template come mappa `{en, it}`,
     `GET /api/templates?lang=`, 18 template tradotti, guardia in `check_templates.sh`.
  2. `feat/bench-http-probe` (`f43d495e`, `e0927d16`): sorgente `http_probe`, `host_tag` e `reconnect_max_s` sul
     Modbus TCP, `tags.quality` e `tags.timestamp_ms` negli script; validatore, gruppo «Communication», pagina `v_p12`.
  3. `feat/bench-ssh-exec` (`ddf621e2`): sorgente `ssh_exec` (password via `SSH_ASKPASS_REQUIRE=force`, non
     `sshpass`, che non è nell'immagine base); validatore, pagina `v_p13`.
- Tutti i controlli verdi sul ramo in cima: `cargo fmt`, `clippy -D warnings`, `cargo audit`, `cargo test`, vitest
  (3557), `pnpm build`, `lint`, `type-check`, `check_static` (59/59). Provati anche su un runtime vero in locale.
- **Prossimo passo**: costruire la dev.41 (la decide il maintainer) e collaudare con `/test-changes` le voci di
  «Collaudo della dev.41» in `docs/COLLAUDI_IN_SOSPESO.md`; poi gli squash nell'ordine dei rami. Dopo: il progetto
  `PowerCycleBench` in `sws/tmp/` (piano `docs/plans/2026-12-09-banco-cicli-alimentazione-plx800.md`).
- Per riprendere su un'altra macchina: `git checkout -b feat/bench-ssh-exec origin/wip/ut1-HP-EliteBook-850-G6-20261209-bench-ssh-exec`;
  i due rami sotto si ricostruiscono da `d2bf88ab` e `e0927d16`.
- WP630: LogicLab senza chiave, plugin installato; resta così finché arriva una chiave.

## dev.40: Tiny TY, avvio e setup Pixsys (2026-12-09, `ufficio`)

- Pushati `main` (40 commit, dalla dev.32 alla dev.40) e i 9 tag `2.28.0-dev.32…40`.
- Il dispositivo nuovo non è un TC570 ma un **Tiny TY** (armv7, `ty570-1ad-p1-…`). Installata la dev.40 a mano
  con `install.sh`, abbinato, col demo del Tiny. Il gateway nel cloud è alla **dev.40** dal 09-12.
- **dev.39**: `sws-setup-watch.service` e `sws-start`. Con il tocco all'accensione Pixsys non lancia il programma
  esterno e SWS non partiva. Ora, con login fatto, SWS aspetta; senza login parte dopo 30 s senza tocchi. Il login lo
  legge da `tyx_panelcontrol.audit`. Il viewer LVGL aspetta il runtime nei primi 2 minuti, senza il messaggio
  «si sta riavviando».
- **dev.40**: `sws-start` avvia il runtime, aspetta che risponda, ferma il setup e solo allora avvia il viewer (prima
  si vedevano il messaggio e il login che riappariva).
- Collaudo del Tiny (`COLLAUDI_IN_SOSPESO.md`): le prime 4 prove sono ok. **Manca** la prova del passaggio con la
  dev.40: riavvio col tocco, login, logout, nessun tocco; devono comparire solo il login fermo e poi le pagine.
- Il 09-12 ho tolto dal Tiny la chiave `root@debian` dell'immagine Pixsys (copia `authorized_keys.prima-togli-root-debian-20261209`).
  Un aggiornamento da SD riscrive le partizioni e può rimetterla: controllare dopo ogni aggiornamento.
- Le caselle `privacy@` e `security@soligo.net` sono attive e verificate (09-12). Il backup di casa è in funzione; la
  chiavetta è rifatta completa e sotto chiave, con scadenza a 30 giorni dal 09-12.
- **Burocrazia chiusa il 09-12** (`c8603b92`): informativa del 9 dicembre (§6 seconda copia cifrata presso il
  titolare, §7 la chiave non sta nella copia), `VERSIONE_CONDIZIONI` `2026-12-09`, piano del backup di casa archiviato.
  **Il testo va online con la prossima dev** (incluso nel binario): se esce in un altro giorno, aggiornare la data in
  testa all'informativa e `VERSIONE_CONDIZIONI`. Copie manuali `backup-prima-di-*` sul VPS: il maintainer le ignora
  (solo suoi account). Progetti `collaudo-claude-1208` e `-1208b` nel cestino del cloud (30 giorni).
- Archiviati il 09-12 tre piani finiti: `dev36-registrazione-e-console`, `build-una-gamba-alla-volta` e
  `cra-vulnerabilita-2.28.0-dev.31` (V4-V6 nel seme `2026-12-09-dipendenze-v4-v6`).
- **Il ramo del banco PLX800 si finisce in ufficio** (decisione del maintainer, 09-12): resta su origin come
  `wip/ut1-HP-EliteBook-850-G6-20261209-bench-ssh-exec`, non in `main`. Allo squash l'unico conflitto è in
  `CHANGELOG.md` (voci aggiunte in cima dai due lati): si tengono tutte e due.
- **CasaDomotica** (cloud, con copie `*.prima-presa-proxmox-2026-12-08`): aggiunta la presa del server Proxmox
  (tag, script, 3 allarmi, righe in «Energy dati»). Va fatto il deploy sul TC620. Nella sorgente `mqtt-casa` c'è un
  dispositivo vuoto (`dispositivi[40]`), che dà 2 avvisi del validatore. Il contatore del rack garage è guasto.
- **Backup di casa**: prima copia riuscita il 09-12 (2204 file), ripristino provato. Risposte date all'assistente di
  casa sull'informativa: da decidere se preparare il testo nuovo (punto 6, seconda copia cifrata presso il titolare).
- Falle note: V1-V3 del piano CRA fatte; restano V4-V6 e le sessioni parcheggiate.

## dev.37 — falle note, MQTT, immagine base (2026-12-08, `ufficio`)

- **dev.37 (`9507f7bb`)** da `main`: Sparkplug B col TLS e verifica CA con la rustls 0.23, base `2026.12.1`, lista
  bianca del login. Link dal telefono: [seme](docs/plans/2026-12-17-link-remoto-al-sinottico.md), dal 18-12-2026 piano.

## Prima — l'indirizzo vero dietro Traefik, sul VPS (2026-12-08, `ufficio`)

- **Fatto sul VPS**: le porte 80 e 443 le apre systemd e le passa a Traefik. I limiti per indirizzo nel cloud ora
  agiscono. Verifiche nel [piano](docs/archive/2026-10-18-indirizzo-vero-dietro-traefik.md); ritorno indietro in
  `deploy/vps/STATO.md`.
- **Guasto e correzione** (11:41-15:26 UTC): i container del cloud non raggiungevano `https://sws.soligo.net`, quindi
  l'IDE nel cloud non trovava i pannelli. Corretto con un alias di rete e un secondo entrypoint (`deploy/vps/STATO.md`).
- **Fatto anche il codice** (`528ea66e`): la lista bianca del login guarda solo l'indirizzo della connessione; va nella
  prossima dev. VPS riavviato lo stesso giorno (kernel 6.12.118): tutto risale da solo. **Resta** il rinnovo del certificato
  (`docs/COLLAUDI_IN_SOSPESO.md`). Il progetto di prova `collaudo-claude-1208` ha un oggetto spostato di 1 passo.

## Prima — dev.36: registrazione, console e le correzioni del collaudo (2026-12-08, `ufficio`)

- **dev.36 (`18a0aa79`) su gateway e IDE** (solo amd64), da `main`; tag locale, nessun push. Verificato: gateway sulla
  dev.36 senza errori, tc620-garage ricollegato, A1, A2, A3 e A6 passano nel cloud. Limite di 12 mesi del journal
  applicato (senza il limite di spazio, che avrebbe cancellato metà delle righe).
- Nel cloud restano i progetti di prova `collaudo-claude-1208` e `collaudo-claude-1208b`: si possono buttare.
- Lo spazio personale nato con la dev.35 non ha il limite di pannelli: si imposta dalla console.
- **Backup a casa**: chiave di sola lettura installata; prima copia vera il 9-12, aspetto il resoconto.
- **Sicurezza, ordine deciso**: prima la dev.36; poi il piano per l'indirizzo vero dietro Traefik (prima il piano, poi
  l'intervento). Lo schermo remoto su un'origine sua è spiegato al maintainer, non ancora deciso. Il seme delle
  credenziali è chiuso.

## ▶ Riprendere da qui — la dev.36 è scritta, non costruita (2026-12-07, `ufficio`)

- **Ramo `feat/approval-before-access`** (non in `main`): approvazione prima dell'accesso, 1 pannello per chi si
  iscrive, Rifiuta, promemoria a 3 giorni, riquadro «In attesa», logo chiaro, aspetto di console e menù. Piano:
  `docs/archive/2026-12-07-dev36-registrazione-e-console.md`. `cargo test` 2443, vitest 3541; in `check_static` solo i tag
  non pubblicati.
- **Manca**: lo sguardo del maintainer dal vivo (gateway di prova su `http://localhost:8466/index-console.html`,
  credenziali in `tmp/console-di-prova-credenziali.txt`, da spegnere dopo), poi squash, build, gateway e limite del
  journal (`deploy/vps/sistema/90-sws-journal.conf`, sì già dato).
- **Del maintainer**: creare `privacy@` e `security@soligo.net`; dare il prompt del backup all'assistente di casa e
  riportare qui la chiave pubblica.
- Gli spazi personali nati con la dev.35 non hanno il limite di pannelli: si imposta dalla console.

## ▶ Riprendere da qui — dev.35 sul gateway e registrazione APERTA (2026-12-07, `ufficio`)

- **dev.35 (`752b4897`) su gateway e IDE**, solo amd64, senza push git. Dentro: pagina dei progetti nuova, profili
  d'uso, registrazione con approvazione, testi legali datati 7 dicembre 2026.
- **La registrazione è aperta** per utenti di prova. Consigliato richiuderla dopo le iscrizioni (`deploy/vps/STATO.md`).
- **Da provare**: un'iscrizione vera (codice per posta, e-mail di approvazione, 403 sull'abbinamento, approvazione
  dalla console).
- **Mancano ancora**: il backup esterno (kDrive, seme), il limite del journal a
  12 mesi dichiarato nell'informativa, la revisione legale.
- **Difetto visto**: nella scheda di accesso col tema chiaro la scritta «SWS» del logo quasi non si legge.
- **Poi**: marchi ClearHMI e hmify (`docs/plans/2026-12-07-clearhmi.md`).

## ▶ Riprendere da qui — dev.31 sul gateway: l'oggetto «Energia» per il web (2026-12-06, `ufficio`)

- **La catena dei rami annidati** cresce di uno: `… → feat/energy-engine → feat/energy-view` (dev.31 `5c5212fd`, più
  `b5949a15` con le voci di collaudo). Tutti su origin, niente in `main`.
- **Dentro la dev.31**: l'oggetto «Energia» (`energy_view`, fase 2 del modulo Energia, `25589c72`) con la rotta
  `/api/energy/summary`, la pagina nei gemelli `demo-items` e `v_p11` nel validatore; la correzione del contatore
  proposto (`768cc3e7`).
- **Gateway sulla dev.31**; amd64 e arm64 pubblicate. Per il collaudo serve tc620-garage aggiornato alla dev.31
  (l'«Aggiorna ora» lo fa il maintainer). Voci: `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo 2.28.0-dev.31».
- **La build in parallelo ha ucciso VS Code** (OOM alle 09:21, secondo caso dopo il 30-11). Il maintainer ha deciso:
  gambe una alla volta di default e un limite di memoria per i container. Piano
  `docs/archive/2026-12-06-build-una-gamba-alla-volta.md`, ramo `fix/build-ram` annidato su `feat/energy-view`.
- **Prossimo**: `fix/build-ram`; poi la configurazione energia di CasaDomotica e `persistent` sui 4 `dryer.*` (solo
  col sì del maintainer); la fase 4 dei valori live; il collaudo delle dev.27-31.

## ▶ Riprendere da qui — dev.30 sul gateway: catalogo in bozza, tag persistenti, modulo Energia fase 1 (2026-12-05, `ufficio`)

- **La catena dei rami annidati, tutti su origin, niente in `main`**: `feat/validator-dev23` → `feat/project-settings-page`
  → `feat/header-assistant` → `feat/tag-column-width` → `feat/modbus-test-read` → `feat/device-live-values` →
  `feat/catalog-draft` → `fix/ai-key-refresh` → `feat/catalog-import-draft` → `feat/persistent-tags` →
  `feat/energy-engine` (dev.30 `abbe037e`).
- **Gateway sulla dev.30**; amd64 e arm64 pubblicate. Per i tag persistenti e l'energia serve tc620-garage aggiornato
  (l'«Aggiorna ora» lo fa il maintainer).
- **Fatto oggi dopo la dev.29**: la chiave IA rinnovata a chat aperta (`0faac9a3`), il catalogo in bozza fino al Save
  (`cc22c774`), i tag persistenti (`0505d2e1`, piano `docs/archive/2026-12-05-tag-persistenti.md`), il modulo Energia
  fase 1 (`95a29751`, piano `docs/plans/2026-11-01-gestione-energia.md`). «Togli il punto» e Canc confermati.
- **Prossimo**: la fase 2 dell'Energia (l'oggetto «Energia» web: barre per periodo, ripartizione per utilizzatore); la
  configurazione energia di CasaDomotica (proposta nella chat del 05-12: rete, fotovoltaico e batteria dall'inverter coi
  contatori del giorno, casa da `load_power`, 9 utilizzatori, i due rack) e `persistent` sui 4 `dryer.*`, tutte e due
  solo col sì del maintainer; la fase 4 dei valori live (proprietà del tag in anteprima); il collaudo delle dev.27-30.

## ▶ Riprendere da qui — dev.29 dalla catena di rami annidati, gateway sulla dev.29; valori Modbus dal vivo, fasi 0-2 (2026-12-05, `ufficio`)

- **Sei rami aperti, annidati, non in `main`** (tutti su origin): `feat/validator-dev23` → `feat/project-settings-page`
  → `feat/header-assistant` (assistente in testata, pulsante 🧪, dev.27, scheda Git, punti del tubo e Canc, dev.28) →
  `feat/tag-column-width` (fase 0) → `feat/modbus-test-read` (fase 1) → `feat/device-live-values` (fase 2, dev.29
  `f6187226`, voci del collaudo `13fd5b00`).
- **Gateway di sws.soligo.net sulla dev.29**; immagini amd64 e arm64. La dev.28 (`4222848f`) è stata costruita (amd64)
  ma non è andata sul gateway: il suo lavoro è nella dev.29.
- **Piano vivo** [valori live dei dispositivi](docs/plans/2026-12-05-valori-live-dei-dispositivi.md): fatte le fasi 0-3
  per Modbus (colonna «Variabile» dinamica, lettura di prova nel runtime, colonna «Valore» ogni 2 s, catalogo in bozza
  fino al Save). Resta la fase 4 (le proprietà del tag nella scheda del dispositivo, con i pulsanti della vista Tags,
  in anteprima), dopo un piano breve. Gli altri protocolli sono nel seme
  [valori live, altri protocolli](docs/plans/semi/2026-12-06-valori-live-altri-protocolli.md); il setup dei moduli
  (leggere il valore vero, «Applica ora») nel seme
  [configuratore moduli](docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md).
- **Collaudo**: «Collaudo 2.28.0-dev.29» e «Collaudo 2.28.0-dev.27» in `docs/COLLAUDI_IN_SOSPESO.md` (sul ramo). Per la
  colonna «Value» su CasaDomotica serve tc620-garage aggiornato alla dev.29 (l'«Aggiorna ora» lo fa il maintainer).
- **Regola nuova** (memoria): in sviluppo si aggiornano solo gateway e IDE (amd64); arm64 e pannelli solo quando il
  lavoro li richiede, deciso caso per caso.
- **Prossimo passo**: il collaudo; poi lo squash della catena, dal ramo più interno verso `main`, e la cancellazione dei
  rami.

## ▶ Riprendere da qui — dev.27 dal ramo `feat/header-assistant`, gateway sulla dev.27; in coda Git e punti del tubo per la dev.28 (2026-12-05, `ufficio`)

- **Tre rami aperti, annidati, non in `main`**: `feat/validator-dev23` → `feat/project-settings-page` (preso da
  `origin/wip/ut1-HP-EliteBook-850-G6-2026-12-04-project-settings-page`, con `bfab2aba`) → `feat/header-assistant`
  (su origin). Sopra la dev.26: il pulsante «Assistente IA» nella testata (`1cc4174d`), il pulsante 🧪 «Test funzioni»
  spento di default con la casella `page_layout.show_function_tester` (`fd9debc7`, richiesta arrivata dalla sessione
  `sws-ce`), la dev.27 (`b52da8c7`), le voci del collaudo (`9e653685`).
- **dev.27**: amd64 e arm64 pubblicate; **gateway di sws.soligo.net sulla dev.27** (`deploy/vps/STATO.md`).
- **In coda per la dev.28** (scelte del maintainer del 05-12-2026):
  1. Scheda Git: con file non committati la storia apre da sola «Uncommitted changes», col visualizzatore dei file
     aperto come per un commit; i file di «Record a version» aprono il loro diff; la riga si capisce meglio (il numero
     dei file). Il maintainer non aveva visto la riga: «non si capisce proprio».
  2. «Remove the point»: deve togliere anche un'estremità (il punto prima diventa l'estremità; se era su una bocca il
     tubo si stacca) e l'ultimo angolo (il tubo si raccorda). Oggi `removeRoutedPoint` (`canvas/pathEditing.ts`) rifiuta
     le estremità, e su un tubo ortogonale un angolo del router torna uguale.
  3. Canc: su un segmento selezionato unisce i suoi due punti (a metà strada, il tubo resta uno); su un punto
     selezionato fa come «Remove the point».
- **Collaudo**: la sezione «Collaudo 2.28.0-dev.27» di `docs/COLLAUDI_IN_SOSPESO.md` (sul ramo), più le voci aperte
  della dev.26 (blocco qui sotto).

## ▶ Riprendere da qui — dev.24, .25 e .26 dai rami annidati, gateway sulla dev.26, collaudo in corso nell'IDE del cloud (2026-12-04, `ut1-HP-EliteBook-850-G6`)

- **Due rami aperti, annidati, non in `main`**:
  1. `feat/validator-dev23` (su origin, in pari): il validatore sulla dev.23 (`c846ad15`): cornice con un navigatore
     per livelli, gruppi Pipes / Tags / Navigation and time / Pending, pagine nuove v_p7 «Connections and fittings»,
     v_p8 «Navigators», v_p9 «Panel time», v_p10 «Computed with a missing input»; serbatoio di v_p2 a 72 × 144; la
     correzione di clippy (`ee732d3e`); i nomi tradotti nella finestra «Risoluzione» (`3ec0a668`, confermata).
  2. `feat/project-settings-page`, figlio del primo: piano
     [impostazioni progetto, preferenze, deploy](docs/archive/2026-12-04-impostazioni-progetto-preferenze-account.md)
     (pagina unica Progetto › Impostazioni progetto; preferenze dell'IDE nell'account, `identita.db`; il pannello
     nella finestra «Before the deploy»), più le correzioni del collaudo: il «+» tiene la selezione (`0f6e5786`),
     l'etichetta in mano col bordo giallo (`4f14a00d`), `nav_lines_reversed` (`22d18440`), l'innesto di una
     diramazione che scivola lungo il tubo (`bfab2aba`).
  **`bfab2aba` è su origin solo nel ramo `wip/ut1-HP-EliteBook-850-G6-2026-12-04-project-settings-page`**
  (`feat/project-settings-page` su origin si ferma alla dev.26, `89b89af5`). Per riprendere: `git checkout -b
  feat/project-settings-page origin/wip/ut1-HP-EliteBook-850-G6-2026-12-04-project-settings-page` se il ramo locale
  manca, o `git merge --ff-only` se c'è.
- **Dev e gateway**: dev.24 (`07d52c9c`), dev.25 (`5c18654d`), dev.26 (`89b89af5`), tutte con `SWS_BUILD_FUORI_RAMO=1`,
  amd64 e arm64. **Gateway di sws.soligo.net sulla dev.26** (`deploy/vps/STATO.md`). Lo scivolamento dell'innesto
  (`bfab2aba`) **non** è nella dev.26: va nella dev.27.
- **Collaudo del maintainer nell'IDE del cloud** (progetto `sws-validator_V2`, scalato a 1920×1080), voci di
  `docs/COLLAUDI_IN_SOSPESO.md`: confermate C1, B1 «Spessore px», B2 Annulla, il resto di B2, B4, B4 punto 4, raccordo
  del ramo, estremità per lato, tendina delle estremità (nell'IDE), navigatore (piede e v_p8). Da riprovare sulla
  dev.26: T2 (il «+»), T4 (bordo giallo), N1 (prima riga in basso). Da provare: N3 (campo «Rows»), V1-V4, S1, S2, O1-O3
  (pagina impostazioni, preferenze nell'account, pannello nel deploy). L'elenco breve dei codici è in questa sessione:
  T = tubi, N = navigatore, V = variabili, S = simboli, O = di oggi.
- **Prossimo passo**: finire il collaudo, poi dev.27 (con `bfab2aba`), poi squash dei due rami in `main` e
  cancellazione (prima `feat/project-settings-page` nel padre, poi il padre in `main`); i piani «da collaudare» si
  archiviano lì.
- **Decisioni di questa chiusura**: rami pushati come `wip/` invece che mergiati (scelta del maintainer al passo 0);
  controlli tutti verdi (check, fmt, clippy, audit con i soli avvisi ammessi, build, lint, type-check, 59 guardie).

## ▶ Riprendere da qui — 2.28.0-dev.23 costruita e sul gateway: tutto da collaudare (2026-12-04, `ufficio`)

- **`2.28.0-dev.23`** (`95bce436`, tag su origin), arm64 e amd64 in 23 min, sulla base `sws-base:2026.11.1`;
  **gateway di sws.soligo.net sulla dev.23** (`healthy`, copia `sws-gateway.container.prima-2.28dev23`). Dentro, cinque
  lavori mai collaudati:
  1. le correzioni della dev.22 (`86e858d9`): l'eco del battito del tunnel, il raccordo delle diramazioni, la tendina
     delle estremità;
  2. [le ore delle pagine in ora del pannello](docs/archive/2026-12-01-datetime-in-ora-locale-nei-widget.md)
     (`79f6bb6f`), con `Timezone=local` nel quadlet del viewer (quadlet 9);
  3. [il navigatore su più righe e per livelli](docs/archive/2026-11-24-navigatore-su-piu-righe.md) (`c5d6d701`);
  4. [i calcolati con ingressi inesistenti](docs/archive/2026-11-29-calcolati-con-ingressi-inesistenti.md) (`658dbc13`):
     Bad, avviso, ⚠ in Tags, rinomina di `tags.get`;
  5. [deploy, utenti e connessione](docs/archive/2026-12-04-deploy-utenti-e-connessione.md) (`4f4c2317`): una finestra
     per le domande del deploy, niente 429, menu Device con «Aggiornamento», pannello di controllo dallo schermo remoto.
- **Collaudo**: ogni piano ha la sua sezione «Com'è andata» con le voci da provare; restano anche le voci 2–12 della
  dev.22 sul WP630. I pannelli (TC620, WP630) vanno portati alla dev.23 («Aggiorna ora» dal canale di sviluppo).
- **Dopo il collaudo, per CasaDomotica** (solo col sì del maintainer e con la copia): i 39 nomi dei quattro calcolati
  `openings.*`; il navigatore della copia verticale su due righe o per livelli; le parti di prova (`Test-RC23`, 6
  simboli `stufa*`/`caldaia*`).
- **La skill `finalizza-giornata`** fa tutte le domande al passo 0, poi lavora fino in fondo; questa chiusura l'ha
  usata: nessun ramo, albero pulito, origin in pari, controlli della CI verdi (fmt, check, clippy, audit con i soli
  avvisi ammessi, build, lint, type-check, `check_static.sh`). Niente deciso da sola.
- **Semi**: accorpamenti possibili già visti, per le prossime sessioni di plan: «Storico e analisi», «Il cloud: chi
  entra», «Sorgenti».

## ▶ Riprendere da qui — le ore delle pagine in ora del pannello, in `main` senza dev (2026-12-03 sera, `ufficio`)

- **Piano [le ore delle pagine in ora del pannello](docs/archive/2026-12-01-datetime-in-ora-locale-nei-widget.md)
  fatto** (ramo `feat/panel-local-time`, squashato in `main`), **senza build**: scelta del maintainer («non fare build
  poi che andiamo avanti con i piani-semi»). Dentro: `{value:datetime}`/`date`/`time` in ora del pannello e i
  `_utc`; tutte le ore delle pagine del viewer web col fuso del pannello (`canvas/panelTime.ts`, `/api/system` con
  `panel_time_zone` e `panel_utc_offset_min`); `Timezone=local` nel quadlet del viewer LVGL (quadlet 9).
- **Nella prossima dev** (la 23) entrano anche le correzioni della dev.22 (`86e858d9`). Collaudo: sezione «Com'è
  andata» del piano, più le voci 2–12 della dev.22.
- **Sessione di plan sul navigatore su più righe**: il seme è diventato il piano
  [navigatore su più righe](docs/archive/2026-11-24-navigatore-su-piu-righe.md), **pronto**, quattro decisioni sulla
  proposta (`nav_lines` 1–4, riga per riga in colonna, l'attiva resta dov'è, colonne col verticale).
- **Navigatore su più righe e per livelli fatto** (ramo `feat/nav-lines`, squashato in `main`), **senza build**:
  `nav_lines` 1–4 e `nav_source: levels` (prima riga le principali, sotto le sottopagine della pagina accesa), una
  geometria sola per web e LVGL, i gemelli `demo-items` su due righe. CasaDomotica (copia verticale): la proposta dopo
  la dev, col sì del maintainer.
- **Sessione di plan sui calcolati con ingressi inesistenti** (04-12-2026): piano
  [calcolati con ingressi inesistenti](docs/archive/2026-11-29-calcolati-con-ingressi-inesistenti.md), **pronto**: Bad,
  avviso del validatore, icona nella scheda Tags; «Rinomina ovunque» e la ricerca degli usi non vedono `tags.get`.
  CasaDomotica: 4 calcolati con 39 ingressi inesistenti in tutte e due le copie del cloud.
- **Piano dei calcolati fatto** (ramo `fix/derived-missing-inputs`, squashato in `main`), **senza build**: Bad, avviso
  del validatore, ⚠ nella scheda Tags, «Rinomina ovunque» e ricerca degli usi con `tags.get`. Resta CasaDomotica (i 39
  nomi), dopo la dev e col sì del maintainer.
- **La skill `finalizza-giornata` riscritta** (04-12-2026): tutte le domande in un passo 0, poi nessuna; scelte sicure
  scritte; se origin è andato avanti, i commit su `finalizza/<host>-<data>`.
- **Piano unico [deploy, utenti e connessione](docs/archive/2026-12-04-deploy-utenti-e-connessione.md), pronto**: sei
  semi dei collaudi accorpati (archiviati), sette fasi, quattro decisioni sulla proposta. Il 429 dopo un deploy viene
  da `rinnova_sessione`, che a ogni 401 del canale dei tag riprova la password di prima.
- **Piano unico deploy, utenti e connessione fatto** (ramo `feat/deploy-users-connection`, squashato in `main`),
  **senza build**: niente 429 dopo un deploy, domande del deploy in una finestra, abbinamento locale rifiutato su un
  pannello del cloud, «Più tardi», menu Device (voce «Aggiornamento», rubrica in «Connessione»), pannello di controllo
  dallo schermo remoto, fine aggiornamento.
- **In `main` senza immagine**: correzioni della dev.22, ore in ora del pannello, navigatore su più righe, calcolati,
  deploy/utenti/connessione. **Prossimo**: la dev.23 per collaudare tutto, o altre sessioni di plan.

## ▶ Riprendere da qui — le correzioni della dev.22 in `main`, senza build; una sessione di plan su un seme (2026-12-03 sera, `ufficio`)

- **Il ramo `fix/tunnel-dead-detection` è in `main`** (squash `86e858d9`, diff identico al ramo), **senza dev**: scelta
  del maintainer («Squash senza build»). La dev.23 si costruisce quando ci sarà altro lavoro dentro. Dentro: l'eco del
  battito del tunnel, il raccordo delle diramazioni sul fianco del tubo, la tendina «Estremità e raccordi».
- **Il collaudo della dev.22 resta fermo al test 2/12** (blocco qui sotto): il maintainer non può collaudare adesso.
  Le tre correzioni si collaudano sulla dev.23.
- **Sessione di plan fatta**: il seme del datetime è diventato il piano
  [le ore delle pagine in ora del pannello](docs/archive/2026-12-01-datetime-in-ora-locale-nei-widget.md), **pronto**,
  quattro decisioni del maintainer sulla proposta. Misura nuova: il quadlet del viewer LVGL non ha `Timezone=local`,
  quindi le ore «del pannello» sul vetro sono probabilmente UTC (da verificare sul TC620, col sì per ssh).
- **Prossimo**: il ramo del piano, quando il maintainer lo vuole; oppure la dev.23 con le correzioni della dev.22.

## ▶ Riprendere da qui — collaudo della dev.22 sul WP630, fermo al test 2/12; tre correzioni sul ramo `fix/tunnel-dead-detection` (2026-12-03, `ut1-HP-EliteBook-850-G6`)

- **Collaudo** con `/test-changes` sul WP630 (`pixsys@192.168.1.116`, nel cloud `wp630-ufficio`), progetto dal template
  `sws-validator`, pannello e gateway sulla 2.28.0-dev.22. Il test 1 ha trovato le anomalie qui sotto. **Il prossimo
  è il test 2/12**: B1, lo spessore dei tubi nei faceplate ridimensionati (gruppo Pipes → «Stroke width», `fp_ref`,
  `fp_fit_small`, `fp_fit_large`, `fp_stretch` contro il righello `r_*`, web e LVGL). Poi B1 «Spessore px», B2 tubo
  ortogonale e annulla, B3 etichette, B4 diramazioni (anche da un faceplate), C1 «Valore live», C2 storico della
  foglia, C3 ruolo di scrittura della foglia, compatibilità con CasaDomotica. Niente è ancora registrato in
  `docs/COLLAUDI_IN_SOSPESO.md`.
- **Ramo aperto `fix/tunnel-dead-detection`** (da `main`, pushato su origin, **non collaudato**), le anomalie del
  collaudo, scelta del maintainer «correggi subito»:
  1. `78e41e2f` **tunnel**: il pannello non vedeva un tunnel morto. Dopo un cambio d'indirizzo (da .114 a .116) il
     gateway chiudeva la connessione e il pannello la credeva aperta per 15–30 minuti. Ora il gateway rimanda il byte
     del battito (l'eco) e il pannello chiude e riapre il tunnel dopo 95 s senza eco (solo dopo una prima eco: un
     gateway vecchio non lo fa scattare). Il runtime del WP630 è stato riavviato con il sì del maintainer;
  2. `34d7fe2f` **tubi**: il raccordo di una diramazione stava sull'asse del tubo principale; ora il capo del ramo
     arretra di mezza larghezza del tubo ospite (`rientri`, web e LVGL, caso nuovo in `stili-tubo.json`);
  3. `71b5dcb0` **estremità**: «Estremità e raccordi», tendina con il disegno di ogni pezzo (`ScegliEstremita`).
     Il maintainer non aveva trovato le estremità per lato: c'erano, ma con il nome «marker»;
  4. `515be1cf`, `b190f87f`: CHANGELOG e NOVITA.
  Controlli sul ramo: `cargo check`, `pnpm build`, 59 guardie, fmt, clippy, audit, lint, type-check verdi;
  `vitest` 3299 verdi.
- **Prossimi passi**: finire il collaudo della dev.22 sul ramo aperto (test 2–12), raccogliere altre anomalie sullo
  stesso ramo, poi la **dev.23** (gateway e pannello). Sulla dev.23 la prova del tunnel: bloccare per 2 minuti il
  traffico verso il gateway e misurare quanto ci mette il pannello a tornare nel cloud.
- **Non provabile sul WP630**: la casella «Scritture» di LogicLab (progetto `PLX800_Orizzontale` nel cloud).

## ▶ Riprendere da qui — 2.28.0-dev.22, una dev unica: LogicLab fase 2 e la catena B1-C3 in `main` (2026-12-03, `ut1-HP-EliteBook-850-G6`)

- **Scelta del maintainer** (03-12-2026): «una dev22 unica di tutto e riallinearci». In `main` due squash:
  1. `7d4c35b8` LogicLab fase 2, le scritture: confermata dal maintainer (banco di 21 prove, zero scritture fuori
     posto; scrittura da SWS verificata sul PLX800);
  2. `cf34c5a1` la catena B1-C3 (tubi, foglie, validatore): squashata **prima del collaudo**, che si fa ora sulla
     dev.22 con `/test-changes` (sezione «rami B1-C3» di `docs/COLLAUDI_IN_SOSPESO.md`).
- Rami eliminati in locale e su origin: `feat/logiclab-write` e gli otto della catena più `fix/pipes-collaudo-defects`.
  Nessun ramo aperto.
- **Compatibilità**: `pipe_label` → `pipe_labels` senza alias (voce in NOVITA). Nessun progetto nel cloud usa
  `pipe_label` (controllato il 03-12-2026 su `~/sws-vps/progetti`).
- **Il PLX800 ora è a 192.168.1.98** (`plx800-a-p3-l2-a2-0891bc.local`): a 192.168.1.70 risponde un altro
  dispositivo. Plugin con le scritture acceso; nel `project.yaml` del pannello `writes: true` e i punti
  `plc.bench_a`/`plc.bench_r` messi a mano (copia `project.yaml.prima-scritture-20261203`): un deploy dal cloud li
  toglie, finché nel cloud non si spunta «Scritture».
- **Prossimo passo**: il collaudo della dev.22 (catena B1-C3 nel validatore; la casella «Scritture» nel cloud).

## ▶ Riprendere da qui — i residui del validatore chiusi, poi LogicLab dall'altro PC (2026-12-03, `ut1-HP-EliteBook-850-G6`)

- **Sul ramo `fix/pipes-collaudo-defects`**, 4 commit nuovi. Con questi i difetti noti del README di `sws-validator`
  sono tutti corretti:
  1. `d1438d94` difetto 16: dopo l'import del CSV la scheda Tags chiede di nuovo i rilievi, e il badge △ si aggiorna
     senza ricaricare l'IDE;
  2. `075bdb42` difetto 18: sulle righe che vengono dal disco il campo id è di sola lettura, e il suggerimento rimanda
     a ✎ «Rinomina ovunque». Il controllo è sull'oggetto della riga, non sull'id: una riga nuova resta scrivibile;
  3. `2e3f4eb5` difetto 11: con un target LVGL il validatore dà un avviso per ogni tubo `bezier`, in una pagina e in
     un faceplate. La domanda 5 del README ha la risposta. Disegnare il bezier su LVGL resta un lavoro a parte;
  4. `070d5fc2`: la prop `scheda` nei due test nuovi. `pnpm type-check` era rosso, e vitest non lo vedeva.
- **Verifiche**: 59 guardie, `cargo check`, `cargo test` (nessun test fallito), `vitest` (3297), `pnpm build`,
  eslint, type-check, `cargo fmt --check`, clippy `-D warnings`, `cargo audit`. Clippy `--all-targets` resta rosso sui
  3 punti dei test del 02-12, fuori da questo lavoro.
- **La catena B1 → C3 resta aperta** (8 rami, decisione del maintainer del 02-12), pushata fino a
  `fix/pipes-collaudo-defects`. Il suo passo dopo è il collaudo con `/test-changes`, poi lo squash in `main` e una dev.
- **Prossimo passo, dall'altro PC (in ssh su questo portatile): LogicLab.** Il ramo `feat/logiclab-write` è su origin
  (ultimo commit `b8833b7f` del 01-12, «le scritture pronte sul ramo, il banco da finire coi download»). Prima di
  scrivere codice decidi come lo tieni insieme alla catena aperta, regola «un ramo alla volta»: chiudere prima la
  catena (collaudo e squash), oppure riprendere `feat/logiclab-write` come eccezione dichiarata. I due lavori non
  toccano gli stessi file, ma la regola chiede la tua decisione.
- `main` locale è indietro di 1 commit su origin (`8d170cbf`, docs): si allinea con `./scripts/session_start.sh`.

## ▶ Riprendere da qui — i difetti 13-15 del validatore, la memoria del portatile (2026-12-02 sera, `ut1-HP-EliteBook-850-G6`)

- **Sul ramo `fix/pipes-collaudo-defects`**, annidato su `feat/pipe-branch-faceplate`, 4 commit nuovi:
  1. `00b9cd64` e `0abdd684` (sessione del pomeriggio): difetti 1-5 (B1 web, faceplate scalati) e 6-10 (B2 IDE);
  2. `e5b616f0` difetti 13-14: le etichette dei tubi nei faceplate scalati crescono del fattore minore sui due motori;
     su LVGL l'etichetta di un tubo figlio prende unità e decimali dal tag (`child_tag_defaults`, solo per i viewer,
     fuori dallo schema dell'IA con `VIEWER_ONLY`);
  3. `056467f3` difetto 15: sul web la diramazione segue il tubo mosso da `motion_tag` (`ancoreInMoto` segue la
     catena). Le didascalie di v_p1 non citano più i difetti 1-3.
- **Lo stretch cambia anche sul web** (scelta della sessione, il maintainer non ha risposto): nello stretch le
  etichette crescono del fattore minore, come gli altri corpi. Prima cresceva solo il corpo preso dal tubo. La prova 11
  del validatore dà le misure. Se il maintainer non lo vuole, è una modifica piccola in `stretchChild` e `scala_figlio`.
- **La memoria del portatile**: `/tmp` è un tmpfs in RAM. Una `target/` di cargo di 5,5 GB, lasciata nello scratchpad
  dalla sessione del mattino, ha riempito lo swap: OOM su `rustc` alle 18:18, crash di VS Code alle 19:56. Il
  maintainer l'ha tolta e ha portato `/swapfile` da 2 a 8 GB. Una memoria locale lo ricorda alle sessioni.
- **Verifiche**: 59 guardie, `cargo test` (2392), `vitest` (3294), `pnpm build`, eslint, type-check, `cargo fmt`,
  clippy `-D warnings` sul codice di prodotto. `cargo audit` solo sulla copia locale del database (02-12): GitHub non
  rispondeva. **Clippy `--all-targets` è rosso** su 3 punti dei test, fuori da questo lavoro:
  `sws-plugin-mqtt/src/lib.rs:1122` e `:1139` (`assert_eq!` con un bool), `sws-web/src/projects.rs:4745` (riga vuota
  dopo un commento di documentazione). La CI usa `cargo clippy -- -D warnings`, che è verde.
- **Prossimo passo**, sullo stesso ramo, i residui: il badge △ dopo l'import del CSV (difetto 16), il campo id di un
  tag salvato (difetto 18), l'avviso del bezier su LVGL. Poi il collaudo della catena B1 → C3 (`/test-changes`), lo
  squash in `main`, una dev.

## ▶ Riprendere da qui — il validatore `sws-validator`, la pulizia dei collaudi, le prime correzioni (2026-12-02, `ut1-HP-EliteBook-850-G6`)

- **Il validatore di SWS** (`a2d4a8e3`, decisione del maintainer): `examples/templates/sws-validator`, il progetto di
  prova vivo, una pagina per ogni funzione. 9 pagine in un albero: «Pipes» (B1-B4), «Structured tags» (C1-C3),
  «Pending checks» (45 voci arretrate). Inglese, italiano seconda lingua. Regola in `CLAUDE.md` («Il validatore di
  SWS») e in `examples/templates/README.md`. La guardia lo conosce (`VALIDATORI`: niente R3 e R7, R2 con `en` e `it`).
- **La pulizia di `docs/COLLAUDI_IN_SOSPESO.md`** (`c4e06061`): 30 voci su 325 escono, con il testo e il motivo in
  `docs/history/COLLAUDI-chiusi-2026-12.md`; 55 voci portano « → `sws-validator`, v_pN». Le voci dubbie, tenute,
  aspettano il maintainer: sono nel rapporto della sessione (CasaDomotica dev.17, rc.15 e A-septies; voci già fatte
  senza spunta in dev.13, dev.12 e nell'editor dei simboli fase 2; A-terdecies contraddice il README del validatore).
- **I rami, tutti pushati, nessuno in `main`**: gli 8 della catena B1 → C3 e, annidato sull'ultimo
  (`feat/pipe-branch-faceplate`), `fix/pipes-collaudo-defects` con:
  1. `ca85da11` il gruppo resta acceso sulle sue sottopagine (navigatore `roots`), web e LVGL;
  2. `09b7f20a` un setpoint su un tag mai ricevuto mostra «—» e il campo vuoto, non 0, web e LVGL;
  3. `14e5191c` `cargo fmt` (la CI era rossa su 9 file).
- **Verifiche**: 59 guardie, `cargo test`, clippy `-D warnings`, `cargo audit`, `pnpm build`, eslint, type-check e
  `vitest` (3255) verdi. Un test di `vitest` è fallito una volta («navigation not implemented») e non si è ripetuto.
- **Prossimo passo**, sul ramo `fix/pipes-collaudo-defects`, i difetti noti del README del validatore in quest'ordine:
  1. B1 web nei faceplate scalati: punte, contorno 2.5D, flusso, spessore predefinito (difetti 1-5);
  2. B2 IDE: il «+» sui tubi ortogonali e diagonali, il tratto `dritto`, i denti (6-10);
  3. B3 LVGL: etichette nei faceplate scalati e unità del figlio (13-14);
  4. B4 web: la diramazione su un tubo mosso da `motion_tag` (15);
  5. residui: il badge △ dopo il CSV, il campo id di un tag salvato, l'avviso del bezier su LVGL.
  Poi le ~34 voci arretrate che il validatore può ancora prendere.

## ▶ Riprendere da qui — fasi B1-C3 del piano unico: codice finito su sette rami annidati, niente in `main` (2026-12-02, `ut1-HP-EliteBook-850-G6`)

- **Codice di tutte le fasi restanti** del [piano unico](docs/archive/2026-12-01-assistente-pipe-e-foglie.md), scelta del
  maintainer: «annidare i piani, ora non posso testare ma vorrei arrivare a finire tutto il codice».
- **La catena dei rami**, ognuno nato dal precedente, uno o due commit ciascuno. **Nessuno è in `main`.** Sono tutti
  pushati su origin:
  1. `fix/pipe-thickness` (B1, `887ecde9`);
  2. `feat/pipe-path-editing` (B2, `e2d12239`);
  3. `feat/pipe-labels` (B3, `7c976e97`);
  4. `feat/pipe-branches` (B4, `26c7290b`);
  5. `feat/tags-live-formatted` (C1, `da4053cd`);
  6. `feat/leaf-history` (C2, `ae6be549`);
  7. `feat/leaf-write-role` (C3, con CHANGELOG, NOVITA, STATUS e collaudi);
  8. `feat/pipe-branch-faceplate` (B4 punto 4).
- **Verifiche sull'ultimo ramo**: `cargo test`, `pnpm build`, `vitest` (3244) e le 59 guardie verdi.
- **Le decisioni prese dalla sessione** sono nel piano, una nota «Fatto» per fase. Le più visibili: in B3 le chiavi
  `pipe_label*` diventano `pipe_labels` senza alias (avviso di compatibilità in `NOVITA.yaml`); in B4 il flusso non
  passa al ramo; in C1 una foglia «grezza» non mostra l'unità; in C2 e C3 la scelta dell'istanza vince in tutti e due
  i versi.
- **B4 punto 4 fatto** dopo, su richiesta del maintainer («inizia il punto 4, il collaudo lo faccio tutto assieme
  dopo»): ramo `feat/pipe-branch-faceplate`, annidato su `feat/leaf-write-role`. Un capo su `<istanza>/<figlio>`,
  per esempio `o_fp_linea/tubo`. Il piano ha tutte le fasi fatte: dopo il collaudo si archivia.
- **CasaDomotica, da verificare nel cloud** (l'SSH a sws-vps è stato negato in sessione; la copia locale del 30-11
  non ha né faceplate scalati né `pipe_label`):
  1. B1: i faceplate scalati con tubi o linee (per esempio «Energy») cambiano spessore a schermo;
  2. B3: un tubo con `pipe_label` perde l'etichetta.
- **Proposte per CasaDomotica** (regola «Proposte», entrano solo quelle scelte): spegnere lo storico delle foglie che
  non servono (C2, sui 540 MB); i valori lungo i tubi dell'impianto (B3); il «formattato» nella scheda Variabili (C1,
  preferenza del browser, niente da cambiare nel progetto).
- **Ancora su origin**: `feat/logiclab-write`, di un'altra sessione, non toccato.
- **Prossimo passo**: il collaudo (`/test-changes`, sezione «rami B1-C3» di `docs/COLLAUDI_IN_SOSPESO.md`). Dopo il sì:
  squash in `main` degli otto rami (uno solo o uno per fase, lo decide il maintainer), una dev, il push.

## ▶ Riprendere da qui — il piano unico: assistente, pipe, foglie (2026-12-01 e 02, `ufficio`)

- **Solo documenti, nessun codice.** Il [piano unico](docs/archive/2026-12-01-assistente-pipe-e-foglie.md) raccoglie
  cinque semi interi (chat IA in JSON, pipe, storico per foglia, Live value, «_» nei nomi) e parti di due (modello IA,
  permessi per istanza), più il residuo dell'assistente dei simboli. I semi assorbiti sono in `docs/archive/`.
- **Dieci fasi, una dev per fase**: A1 chat in JSON e «chi risponde», A2 residuo dell'assistente, A3 chiusura di quel
  piano; B1 spessore del pipe in px veri, B2 punti e tratti, B3 valori sul tubo, B4 diramazioni; C1 Live value
  formattato, C2 storico per foglia, C3 ruolo per foglia. Le otto decisioni del maintainer sono nel piano.
- **Fase A1 fatta** (01-12-2026 sera): squash `84812b05`, `2.28.0-dev.20` (`a5d39bae`), gateway del cloud sulla
  dev.20. Il pulsante ⤓ «Esporta la chat (JSON)» e «modello · dal progetto» in testata. Collaudo in sospeso: 5 voci in
  `docs/COLLAUDI_IN_SOSPESO.md`, sezione dev.20. Solo amd64: nessuna immagine arm64.
- **Fasi A2 e A3** (02-12-2026 mattina, squash `75efbaac` in `main`, pushato, senza dev per scelta del maintainer): la domanda di
  chiusura dopo un disegno (`CLOSING_NUDGE`), il valore nella scheda «Prova» (`tryValues.ts`), gli stati della proposta
  (`SymbolStates.tsx`), il manuale, il seme «dissolvenza fra le foto», il piano dell'assistente in archivio. Il punto
  3 è la fase **A2b** (`feat/part-input`), scelta dal maintainer.
- **Fase A2b** (02-12-2026, squash `4f25f058`): una parte mobile segue un altro ingresso (`geo.input`), sui due
  motori, nel pannello proprietà, nell'editor dei simboli e nell'assistente. Esempio nei template gemelli.
- **`2.28.0-dev.21`** (`d49b39b8`, tag pushato), immagine amd64, gateway del cloud sulla dev.21 (verificato).
  Collaudo in sospeso: 7 voci, sezione dev.21 di `docs/COLLAUDI_IN_SOSPESO.md`; restano anche le 5 della dev.20.
- **Fase B1, solo analisi** (02-12-2026, nessun ramo aperto). LVGL **non** scala mai lo spessore dei figli di un
  faceplate (`scala_figlio` in `lvgl_render.rs` cambia posizioni, misure e font, non `stroke_width`). Il web lo scala in
  «fit» e con `faceplate_zoom`, perché lì il contenuto è una trasformazione SVG (`faceplateLayout.ts`); in «stretch» no.
  Quindi la correzione è solo nel web, e allinea il web a LVGL. Strada vista: il `child` del layout divide
  `stroke_width` per il fattore. Le estremità (flange, frecce) seguono da sé, perché derivano dallo spessore
  (`SvgCanvas.tsx`, `dTubo`). **Due domande per il maintainer, non ancora fatte** (la sessione si è chiusa prima):
  1. quali oggetti tengono i px veri: pipe, line e polyline (consigliato, come LVGL) o solo il pipe;
  2. un pipe senza spessore scritto prende il diametro della bocca del simbolo: segue il disegno scalato (consigliato,
     tubo e flangia combaciano) o vale anche lui come px veri.
  Poi l'elenco dei pipe di CasaDomotica che cambiano aspetto, con lo spessore da mettere (regola di `CLAUDE.md`).
- **Proposta per CasaDomotica (dev.21, da decidere)**: nella «Televisore» le spie `lamp-schermo` e `lamp-spia` possono
  seguire `accesa` («Segue l'ingresso»), al posto dei tag collegati a mano (`tv.on`, `tv.relay_on`). Solo col sì del
  maintainer e con la copia di sicurezza.
- **Prossimo passo**: le due risposte della B1 e il ramo `fix/pipe-thickness`; oppure prima il collaudo di dev.20 e
  dev.21 nell'IDE del cloud. In ufficio c'è anche il lavoro di LogicLab (`origin/feat/logiclab-write`, di un'altra
  sessione): un ramo alla volta, quindi va chiuso o annidato prima di aprire `fix/pipe-thickness`.
## ▶ Riprendere da qui — LogicLab fase 2, le scritture: codice pronto, banco da finire (2026-12-01 sera, `ut1-HP-EliteBook-850-G6`)

- **Ramo aperto `feat/logiclab-write`** (pushato, non mergiato). Piano: sezione «Fase 2 — le scritture» del
  [piano LogicLab](docs/plans/2026-11-23-logiclab-memoria-diretta.md), con le quattro decisioni del maintainer.
  - plugin: WRITE/WRITTEN solo con `write=1`, PLC in marcia, generazione giusta, dentro DATA e RETAIN (lette da
    PLC.sym.xml); uno stop cambia la generazione; `install.sh --writes` / `--no-writes`;
  - sorgente: `writes: true`, codifica dei tipi, solo variabili del programma, le foglie una alla volta;
  - IDE: la casella «Scritture»; banco `llexec-plugin/tools/llx_bench.py`.
- **Sul PLX800**: plugin con le scritture installato e acceso (`--writes`, riga `write=1;data=0x100000;dataret=0x1000`);
  SWS da archivio locale costruito dal ramo; nel programma `sws_test2` le variabili `benchW`, `benchA..C`, `benchR`
  (LogicLab toglie dai simboli le variabili che il codice non usa: per questo `benchR := benchW + benchA + …`).
- **Banco**: prima corsa di 213 s senza download, 10 103 scritture accettate, testimoni a 0: PASS. **Mancano i circa
  20 download** (freddo, caldo, stop/start, restart, variabili spostate con `pad1 : ARRAY[0..9] OF DINT` prima di
  `benchW`, progetto diverso). Il banco si lancia sul PLX800 come `user`:
  `systemd-run --user --unit=llx-bench --collect -p RuntimeMaxSec=7200 -p KillSignal=SIGINT sh -c "python3 -u /tmp/llx_bench.py > /tmp/bench.log 2>&1"`
  (copiare prima lo script in /tmp; un processo lanciato con ssh e `&` muore all'uscita da ssh).
- **Poi**: una scrittura da SWS (`writes: true` nella sorgente, un widget o l'API), squash e una dev.
- La chiave di `pixsys` sul PLX800 si perde: rifatta due volte oggi (`ssh-copy-id -i ~/.ssh/id_ed25519`).

## ▶ Riprendere da qui — LogicLab fase 2a in `main` (2.28.0-dev.19): tutti i tipi, la discovery, array_start e value_labels (2026-12-01, `ut1-HP-EliteBook-850-G6`)

- **Fase 1 in `main`** (squash `4eeb68ca`, dev.18) dopo la prova con 50 punti sul PLX800, con due correzioni (un
  indirizzo illeggibile non ferma gli altri punti; i blocchi di sistema che si spostano a ogni avvio non si leggono).
- **Fase 2a** (ramo `feat/logiclab-types`, squashato per la dev.19), le quattro sessioni del
  [piano LogicLab](docs/plans/2026-11-23-logiclab-memoria-diretta.md), con le decisioni del maintainer:
  1. la sorgente legge strutture, FB, enum, array a più dimensioni e con limiti ≠ 0, date (ora locale), L*, WSTRING;
     una struttura o un array interi diventano un tag strutturato;
  2. `array_start` e `value_labels` nel modello dei tag, nell'IDE e nei viewer (testi, tabelle, tubi);
  3. la discovery: «Sfoglia le variabili del PLC», «Collega»; anche da un PLC.sym.xml del PC;
  4. manuale (06, «LogicLab»), pagina «PLC LogicLab» nel template `plx800-io`.
  Confermata dal maintainer sul PLX800 e nell'IDE 8460. Dal collaudo: i nomi senza `main.`; un array grande si collega
  per parti (limiti 64 KB del nostro protocollo e 4096 foglie dell'IDE, scritti nel piano).
- **Plugin**: il canale resta aperto al cambio di progetto (LLExec manda SHUTDOWN e non richiama INIT_L0); log in
  `/run/sws-llx/plugin.log`. Installato sul PLX800 (`pixsys@192.168.1.70`, chiave `~/.ssh/id_ed25519`).
- **Semi nuovi**: [datetime in ora locale nei widget](docs/archive/2026-12-01-datetime-in-ora-locale-nei-widget.md),
  [OpenPLC a memoria diretta](docs/plans/semi/2026-12-01-openplc-memoria-diretta.md). Nel piano dell'assistente dei
  simboli: prima del ramo una sessione di plan con tre semi (nomi con «_», chat in JSON, modello IA visibile).
- **Dev.19 sul PLX800 e nel cloud, 01-12-2026 pomeriggio**: la tabella «Fase 2a» (tag `plc2a.*`, tipi `sws_inner`,
  `sws_outer`) aggiunta a `PLX800_Orizzontale` nel cloud (copia `PLX800_Orizzontale-prima-tabella-2a-20261201-153504.tgz`,
  script `tmp/demo-plx800/script/aggiungi_tabella_2a.py`); deploy del maintainer passato: 18 punti, 26 foglie Good, i
  punti di prova `plc50.*` tolti. Il deploy dal cloud ora porta la sorgente `logiclab` intera.
- **Prossimo passo**: la fase 2 di LogicLab
  (scritture) o il piano 5 (assistente dei simboli), a scelta del maintainer.

## ▶ Riprendere da qui — 2.28.0-dev.17 nel cloud e sul TC620: gli allarmi in corso sopravvivono al riavvio (2026-11-30 sera, `ufficio`)

- **Le notifiche «pompa SPENTA» del Sandokan** a ogni riavvio del TC620 (16 avvii in una settimana) e al deploy che
  rinomina la cartella: corrette in `0b366abb` (piano `docs/archive/2026-11-30-allarmi-che-sopravvivono-al-riavvio.md`).
  Dev.17 (`4dc7e2c8`) sul gateway del cloud e sul TC620; verificato sul pannello: righe riprese, nessun Telegram.
  Resta il collaudo (sezione dev.17 in testa a `docs/COLLAUDI_IN_SOSPESO.md`).
- **CasaDomotica, nel cloud e sul TC620** (deploy delle 20:25 e 20:34 UTC; copie `project.yaml.prima-presa-tv-20261130`,
  `…prima-prese-zigbee-…`, `…prima-attesa-zigbee-…`, `…prima-deploy-…`, `…prima-sandokan-off-20261130`): TV in sola
  lettura; lo script `zigbee_plugs` per TV, piastra e Sandokan (potenza effettiva, accesa, kWh di oggi, reporting perso
  con allarme Warning); 10 minuti di attesa sui 7 allarmi di disponibilità Zigbee. La dev.17 confermata sul TC620
  («Confirm and clean up»: tolta un'immagine vecchia, la dev.11 resta come ripiego). Il simbolo «Televisore» della
  pagina Energy ha tutte le parti collegate (deploy delle 20:47 UTC, copia `…prima-simbolo-tv-20261130`): `accesa` e
  `lamp-schermo` → `tv.on`, `lamp-spia` → `tv.relay_on` (tag nuovo, `plug.tv.state == 'ON'`: un testo «OFF» per una
  lampada vale vero), `potenza` → `tv.effective_power`.
- **Il ramo del silenzio dei dispositivi MQTT** è stato abbandonato: il topic `availability` di Zigbee2MQTT esiste
  (letto sul broker). Piano in archivio come superato; resta la sezione DISPOSITIVI del manuale (`b49b430d`).
- **Sandokan, allarme spento per la stagione** (scelta del maintainer, 30-11-2026): `sandokan_power_on` tolto da
  CasaDomotica; la definizione è in `project.yaml.prima-sandokan-off-20261130` sul VPS, da rimettere quando riparte il
  nebulizzatore. `sandokan.running` e lo script restano.
- **`/chiudi-plan-aperti`, piano 1 chiuso**: gli allarmi che sopravvivono al riavvio, archiviato (test del punto 5 in
  `58e34620`). I rimandi a `docs/plans/2026-11-30-allarmi-…` nei commenti di `sqlite.rs`, `notifications.rs` e
  `alarm.rs` vanno corretti in `docs/archive/` nel prossimo ramo di codice.
- **`/chiudi-plan-aperti`, piani 2-4 saltati** (PLX800, modulo I/O, LogicLab: li segue l'altra sessione, ramo
  `origin/feat/logiclab-read` aperto). **Piano 5, l'assistente dei simboli: da fare**, residuo di 5 punti scritto nel
  piano (sezione «Il residuo»), con le tre anomalie della prova della «Televisore» sulla dev.14.
- **Prossimo passo**: `/chiudi-plan-aperti` dal piano 5, sessione intera (scelta del maintainer): ramo
  `fix/symbol-assistant-closure` da `main`, i punti 1-3 per primi.
## ▶ Riprendere da qui — LogicLab fase 1 sul ramo `feat/logiclab-read`; la demo unica PLX800 nel cloud (2026-11-30, `ut1-HP-EliteBook-850-G6`)

- **Ramo `feat/logiclab-read`** (squashato in `main` il 01-12-2026): il plugin `llexec-plugin/sws_llx.c` (sola lettura, socket
  astratto `@sws-llx-0`, fino a 4 client, `process_vm_readv`), la sorgente `kind: logiclab` (crate
  `sws-plugin-logiclab`), `scripts/build_llx_plugin.sh` e `check_llx_plugin.sh`. Esiti nel
  [piano LogicLab](docs/plans/2026-11-23-logiclab-memoria-diretta.md): Good a 10 Hz, Uncertain a PLC fermo, simboli
  riletti al download, Bad e ricollegamento in 1,5 s se LLExec muore, nessun overtime in 120 s.
- **Fase 0 chiusa**: banco dei guasti (un plugin che non carica o va in crash ferma il PLC), sequenza delle notifiche,
  layout di TIME e STRING. Il crash «dopo il download a caldo» era il programma di prova (`arr[cnt MOD 10]` con `cnt`
  negativo): ritirato.
- **Il PLX800 (`pixsys@`/`user@192.168.1.70`, PixsysOS 2.2.0, LLExec 3.2.46)**:
  - SWS da archivio locale costruito dal ramo (`localhost/sws-runtime:2.28.0-dev.16-arm64`, commit `958d08c6`): **non è
    la dev.16 di ghcr**; abbinato al cloud come `plx800-a-p3-l2-a2-0891bc`;
  - il plugin è installato con `llexec-plugin/install/install.sh`: il drop-in `50-sws-llx.conf` lancia
    `llx-ensure.sh` prima di LLExec, che mette la riga fra i marcatori `sws-llx` solo se il `.so` c'è e carica, e la
    toglie dopo 3 avvii in 10 minuti. Provato il 30-11: `.so` tolto → riga tolta e PLC in marcia; `.so` rimesso → riga
    di nuovo e SWS ricollegato. `banco.sh` non serve più; `install.sh --remove` toglie tutto;
  - la sorgente `logiclab` è nel `project.yaml` del pannello **a mano** (copia `project.yaml.prima-logiclab-20261130`):
    il gateway sulla dev.16 la scarta a ogni deploy dal cloud.
- **La demo unica `PLX800_Orizzontale` nel cloud**: Modulo I/O con le tensioni in V, «Alimentazioni e temperatura»,
  «Sistema» (la SystemInfo di CasaDomotica, 5 finestre) e «LogicLab». Copie di sicurezza sul VPS
  `PLX800_Orizzontale-prima-demo-unica-20261130-152929.tgz` e `-prima-logiclab-*.tgz`. **Non premere Save nella scheda
  Protocolli** finché il gateway non conosce `logiclab`.
- **Collaudo della dev.16 sul WP630**: le Novità, la rotazione col riavvio e la regola dei nomi restano da provare
  (sezione in `docs/COLLAUDI_IN_SOSPESO.md`).
- **Fatti anche**: la scheda «PLC LogicLab» nella scheda Protocolli dell'IDE; la definition of done del ramo è verde
  (cargo test 2351, vitest 3163, 59 guardie, e i controlli della CI: fmt, clippy, audit, lint, type-check).
- **Il simbolo «Televisore»** (dev.14) e il consumo della TV che CasaDomotica non mostra più (`plug.tv.power`) si
  guardano a casa: nota in `docs/COLLAUDI_IN_SOSPESO.md`, sezione della dev.14. Prima la sorgente, poi il simbolo.
- **Seme nuovo**: [esportare una chat IA in JSON](docs/archive/2026-11-30-esportare-una-chat-ia-in-json.md).
- **01-12-2026, prova con 50 punti passata** (50 Good a 10 Hz, 6 rifiutati, nessun overtime in 120 s), con due
  correzioni della sorgente: un indirizzo illeggibile non ferma più gli altri punti; i blocchi di sistema che si
  spostano a ogni avvio di LLExec non si leggono (dettagli nel piano). Il PLX800 gira l'archivio locale
  `localhost/sws-runtime:2.28.0-dev.17-arm64` costruito dal ramo; il `project.yaml` del pannello ha 47 punti `plc50.*`
  di prova (copia `project.yaml.prima-50-20261201`).
- **01-12-2026: fase 1 confermata dal maintainer, squash in `main`, ramo `feat/logiclab-read` eliminato; dev.18.**
- **Prossimo passo**: la fase 2a, la lettura di tutti i tipi (strutture, array a più dimensioni, enum, date, WSTRING)
  col programma di prova del maintainer; prima una sessione di plan breve con le misure. Le domande per Axel stanno nel
  piano, da mandare.

## ▶ Riprendere da qui — collaudo della dev.13 sul WP630, 4 anomalie per `fix/collaudo-dev13` (2026-11-30, `elitebook`)

- **Collaudo 2.28.0-dev.13 del 30-11 sul WP630: 6 passate, 4 anomalie** (`docs/COLLAUDI_IN_SOSPESO.md`, sezione
  dev.13): il riquadro delle Novità che non mostra lo scorrimento; la rotazione che con PixsysOS 2.2.0 non riavvia; il
  filtro dei tag senza le foglie; «_» cambiato in «-» nei nomi dei simboli senza dirlo.
- Il WP630 non è più bloccato (blocco tolto dalla console) ed è sulla dev.13; progetto `Slider_WP630`, orizzontale.
- Semi nuovi: lo storico di una sola foglia; «_» nei nomi dei simboli.
- **Parte E della rc.30 sul WP630: passata** il 30-11 («Togli ritaglio» non ferma l'editor, l'ellisse torna col suo
  colore, la foto si sposta con la forma). Il ricollaudo della rc.30 è chiuso.
- **Ramo `fix/collaudo-3011`** (da `main`, non mergiato): la scheda Git come un browser di file (confermata dal
  maintainer nell'IDE 8460, progetto di prova `Prova_Git` in `.run-editor/projects`), più le 4 anomalie del WP630.
  Definition of done verde (cargo check, pnpm build, 59 guardie, cargo test 2347, vitest 3162).
- **14 piani in archivio** il 30-11 (`63513373`); restano 8 piani vivi.
- **`2.28.0-dev.16`** (`20adb5f9`, pushata col tag, arm64 e amd64, una gamba alla volta, 12 + 12 min); gateway del VPS
  sulla dev.16. Squash `f67fae03`, ramo `fix/collaudo-3011` eliminato.
- **Prossimo passo**: il collaudo della dev.16 sul WP630 (sezione in testa a `COLLAUDI_IN_SOSPESO.md`). Poi la fase 0
  del [piano LogicLab](docs/plans/2026-11-23-logiclab-memoria-diretta.md) sul PLX800: chieste al maintainer tre risposte
  (ssh a `pixsys@`, le domande per Axel, la toolchain aarch64).

## ▶ Riprendere da qui — 2.28.0-dev.15 nel cloud: la scheda Git per flusso; collaudi della dev.14 e dev.15 da fare (2026-11-30, `ufficio`)

- **`2.28.0-dev.15`** (`545ee85e`, pushata col tag, solo amd64, 9 min 51 s; gateway su `545ee85e-amd64`). Dentro
  `8dc8192b`: [la scheda Git per flusso](docs/archive/2026-11-30-scheda-git-per-flusso.md). «Correggi il messaggio» e
  «Annulla il commit, tieni le modifiche» finché l'ultimo commit non è pubblicato (`head_published`); Invio nel
  messaggio va a capo, Ctrl+Invio registra; una riga di riassunto al posto dell'uscita di git; impostazioni e Rollback
  chiusi in fondo; `*.prima-*` fuori da git (sì del maintainer).
- **Collaudo**: le sezioni dev.15 e dev.14 in testa a `docs/COLLAUDI_IN_SOSPESO.md`. La dev.14 non ha ancora un esito.
- **CasaDomotica**: `389f49a` non è pubblicato e contiene 9 copie `.prima-*`. Il consiglio al maintainer: «Annulla il
  commit, tieni le modifiche» e un commit nuovo, così le copie non entrano mai nella storia.
- **Chiusura della giornata** (`/finalizza-giornata`): definition of done e controlli della CI verdi; `cargo fmt` aveva
  5 blocchi del lavoro di oggi, formattati in `9df8c63f`. Il blocco del PC durante la build della dev.13 è un seme:
  [la build che esaurisce la RAM](docs/archive/2026-12-06-build-una-gamba-alla-volta.md). Fino alla decisione, le
  dev si costruiscono con `--solo`, una gamba alla volta.
- **Prossimo passo**: gli esiti dei collaudi della dev.14 (la «Televisore») e della dev.15 (la scheda Git). Poi la
  sessione 4 del [piano dell'assistente dei simboli](docs/archive/2026-11-23-assistente-dei-simboli.md).

## ▶ Prima — 2.28.0-dev.13 costruita, gateway aggiornato; collaudo da fare (2026-11-30, `ufficio`)

- **`2.28.0-dev.13`** (`7cdf2e5a`, le anomalie della dev.12 e il valore nei simboli): la build della notte si era
  fermata a metà; ripresa e finita (arm64 e amd64, 26 min), immagini su ghcr sulla base `sws-base:2026.11.1`; dalla
  dev.12 si scaricano 39,1 MB (arm64). **Gateway di sws.soligo.net sulla dev.13**, `healthy`.
- **`build_dev.sh` si fermava** per una modifica non committata in `.claude/settings.json` (due permessi di Claude in
  Chrome): committata col sì del maintainer (`e9964326`).
- **Collaudo**: la sezione «Collaudo della prossima dev» in testa a `docs/COLLAUDI_IN_SOSPESO.md` vale per la dev.13;
  restano anche gli esiti delle voci 2–6 della dev.12.
- **CasaDomotica**: da proporre la parte `value` nel simbolo «Televisione» (voce 6), solo col sì e con la copia.

## ▶ Prima — 2.28.0-dev.14 nel cloud; prossimo la scheda Git (2026-11-30, `ufficio`)

- **Il PC si è bloccato** alle 04:09 durante la build della dev.13: RAM esaurita, con le due gambe che compilano
  `sws_web` insieme (circa 5 GB ciascuna). Ripartita dopo il riavvio, riuscita. Da decidere: le gambe in sequenza
  quando la RAM libera è poca. La dev.14 è stata costruita con `--solo amd64`.
- **Collaudo della dev.13 su CasaDomotica** («Televisore», stile misto): due anomalie, corrette nella **dev.14**
  (`d400a1d5`, pushata col tag, gateway sulla dev.14). Piano
  [correzioni del collaudo della dev.13](docs/archive/2026-11-30-correzioni-collaudo-dev13.md). L'editor dei simboli
  disegna sempre con `disegna_simbolo`, la foto base va al modello che disegna, le fermate hanno una domanda.
- **CasaDomotica**: il maintainer ha messo Kimi per la chat e Opus per i simboli, e ha fatto il primo commit git
  dall'IDE. Il messaggio «Update to 2» è corretto con `--amend` in «Update to 2.28.0-dev.13» (`389f49a`, non
  pubblicato). Il commit contiene 9 copie `project.yaml.prima-*`.
- **Prossimo passo**: il collaudo della dev.14 (sezione in testa a `docs/COLLAUDI_IN_SOSPESO.md`). Poi
  `feat/git-tab`: la scheda Git per flusso di lavoro, con «Correggi il messaggio» e «Annulla il commit, tieni le
  modifiche» (decisione del maintainer del 30-11; piano da scrivere in `docs/archive/2026-11-30-scheda-git-per-flusso.md`).

## ▶ Prima — in `main` le anomalie della dev.12 e il valore nei simboli, senza dev (2026-11-29 notte, `ufficio`)

Il maintainer, prima di dormire: «sistema il problema trovato e implementa il plan del valore nei simboli». Fatto in
due rami, squashati in `main` uno dopo l'altro. **Niente push, niente build, niente gateway**: sono da chiedere.

- **`fix/collaudo-dev12`** (`297028f5`): la scheda del simbolo non si schiaccia più nella chat lunga (`flexShrink: 0`);
  gli argomenti illeggibili di uno strumento tornano al modello come errore, e il modello riprova, invece di chiudere
  il turno con 84 KB in rosso.
- **`feat/symbol-value-part`**: [il valore nei simboli](docs/archive/2026-11-29-valore-nei-simboli.md), tutto il
  piano. Parte `value` nel formato, testo comune ai due motori con casi condivisi, web e LVGL, editor dei simboli,
  `values` nella scheda dell'assistente, esempio nei gemelli `demo-items`. Le differenze dal piano sono nel piano,
  «Com'è andata».
- **Il collaudo della dev.12 è a metà**: il maintainer ha fatto il simbolo della TV, ma gli esiti delle voci 2–6 non
  li ha ancora detti (sezione dev.12 di `docs/COLLAUDI_IN_SOSPESO.md`).
- **Prossimo passo**: chiedere al maintainer «dev.13, push e gateway?»; poi il collaudo con la sezione «Collaudo della
  prossima dev» in testa a `docs/COLLAUDI_IN_SOSPESO.md`, e gli esiti delle voci 2–6 della dev.12.
- **CasaDomotica**: da proporre la parte `value` nel simbolo «Televisione» (voce 6), solo col sì e con la copia.
- In `main` non pushati: `82931d7b` (il piano), `297028f5` (le anomalie) e lo squash del valore.

## ▶ Riprendere da qui — 2.28.0-dev.12 costruita, gateway sulla dev.12; da collaudare nel cloud (2026-11-29, `ufficio`)

- **`2.28.0-dev.12`** (`0fc748cc`, pushata col tag, build 18 min 43 s, gateway su `0fc748cc-amd64`). Dentro `6696cc83`:
  la sessione 3 del [piano dell'assistente dei simboli](docs/archive/2026-11-23-assistente-dei-simboli.md), le foto del
  simbolo nella chat (`generate_symbol_photo`, `vary_symbol_photo`, le foto messe da `propose_symbol`); tolti «Genera
  foto» e le rotte `/api/symbols/ai` e `/api/symbols/ai/photo`. Nello stesso commit i rimandi del codice ai piani
  archiviati (dev.3, Bad, rc.30 e altri più vecchi) puntano a `docs/archive/`.
- **Cambiato durante il lavoro**: le foto si salvano in `images/` quando nascono, non con «Applica»; la candidata non
  scelta resta fra le immagini «non usate».
- **Prossimo passo**: il collaudo nell'editor dei simboli del cloud (sezione dev.12 in testa a
  `docs/COLLAUDI_IN_SOSPESO.md`). Poi la sessione 4 del piano (chiusura: T5, manuale, seme della dissolvenza).
- Non pushati prima di questo blocco, ora su origin con `main`: i commit di documenti `5551321b`…`edc2a5ee`.

## ▶ Riprendere da qui — dev.11 collaudata sul TC620, piano della dev.3 archiviato (2026-11-29, `ufficio`)

- **Collaudo 2.28.0-dev.11 del 29-11 sul TC620: 5 passate, 0 anomalie.** Lo schermo resta web dopo l'aggiornamento,
  «Più tardi» senza accesso, il dito sul trend web come su LVGL, la scheda Comunicazione senza falso conflitto e la
  rinomina nel cloud, le frasi di «Connetti» in inglese.
- **Archiviato** [le correzioni del collaudo della dev.3](docs/archive/2026-11-25-correzioni-collaudo-dev3.md). Sei
  commenti del codice rimandano ancora a `docs/plans/2026-11-25-correzioni-collaudo-dev3.md`
  (`streamPolicy.ts`, `faceplateLayout.ts`, `reloadWhenBack.ts` e tre test): si correggono nel prossimo ramo di codice.
- **Archiviato anche** [i residui rc.30 e il Bad di default](docs/archive/2026-11-24-residui-rc30-e-bad-di-default.md):
  A3, A4, A5-A7, A9, A10, A11 passate o coperte dai test; A1, A2, A8, B1, B2 nella sezione «Al prossimo pannello nuovo
  o sul WP630» di `docs/COLLAUDI_IN_SOSPESO.md`. Tre commenti del codice rimandano ancora al suo vecchio percorso
  (`effects.rs`, `badMark.ts`, `badMark.test.ts`): nel prossimo ramo di codice, con quelli della dev.3.
- **`/chiudi-plan-aperti` si ferma qui (29-11-2026, il maintainer: «possiamo chiudere qua per ora»).** I tre piani del
  PLX800 (template SystemInfo e LogicLab «pronti», cioè da fare; SWS e modulo I/O «in corso», che al maintainer
  sembrava funzionare nei test di questi giorni) aspettano il PLX800, che non c'è per alcuni giorni. Alla ripresa: il
  piano successivo non del PLX800 era [le correzioni della rc.30](docs/archive/2026-11-23-correzioni-collaudo-rc30.md):
  **archiviato** il 29-11 (fatto nella rc.30; ricollaudo A-E e test 7-12 della rc.29 nella sezione «Al prossimo pannello
  nuovo o sul WP630»). **Si riprende da** [l'assistente dei simboli](docs/archive/2026-11-23-assistente-dei-simboli.md).
  Restano 19 piani vivi.
- **CasaDomotica, da proporre al maintainer**: i quattro `openings.*` leggono 39 tag che non esistono più (i nomi di
  prima dell'inglese): i conteggi di finestre e tapparelle sono costanti e si presentano Good. Seme
  [calcolati con ingressi inesistenti](docs/archive/2026-11-29-calcolati-con-ingressi-inesistenti.md). Due test
  (`symbolEditorModel.test.ts`, `trendQuality.test.tsx`) rimandano al piano della rc.30 in `docs/plans/`: nel prossimo
  ramo di codice. Il pannello resta sulla dev.11 fissata, con la domanda di conferma ancora aperta.
- Nel cloud i progetti di prova `collaudo-2911-opcua3` (per la A2, ex `collaudo-2911-rinominato`) e `collaudo-2911-demo2`.

## ▶ Prima — 2.28.0-dev.11 costruita, gateway sulla dev.11 (2026-11-29, `ufficio`)

- **`2.28.0-dev.11`** (`0a382540`, pushata col tag, build 19 min 51 s, gateway su `0a382540-amd64`). Dentro `9b2f47db`:
  le anomalie del collaudo della dev.10 (lo schermo che ripiegava su LVGL, il dito sul trend web come su LVGL, il falso
  conflitto della scheda Protocols, le frasi di «Connetti» tradotte).
- **Prossimo passo**: «Fissa una versione…» → dev.11 sul TC620 e il collaudo (sezione dev.11 in testa a
  `docs/COLLAUDI_IN_SOSPESO.md`). Poi `/chiudi-plan-aperti` riprende: le correzioni della dev.3 si archiviano dopo la
  voce 4 della dev.11; poi i residui rc.30.
- `.claude/settings.json` ha due regole non committate (aprire ed elencare le schede di Chrome), approvate per errore
  dal maintainer: da decidere se committarle o toglierle.

## ▶ Riprendere da qui — 2.28.0-dev.10 costruita, gateway sulla dev.10; da collaudare sul TC620 (2026-11-29, `ufficio`)

- **`2.28.0-dev.10`** (`1e1075a2`, pushata col tag, build 20 min 43 s, gateway su `1e1075a2-amd64`, tutto `healthy`).
  Dentro: la media pesata nella KPI (`6abe332c`) e le correzioni del collaudo del 29-11 (`724700d7`): il trend col dito
  sul web (pointer con cattura) e su LVGL (canvas non scorrevole), il campione «mai ricevuto» fuori dallo storico (la
  rampa da 0), la scheda Protocols prima del progetto (il progetto vuoto dopo una rinomina), «Più tardi» senza accesso,
  il «?» della tabella in edit.
- **Collaudo 2.28.0-dev.10 del 29-11 sul TC620: 5 passate, 1 rimandata («Più tardi»), 1 non passata (la rinomina: la
  causa vera era la doppia lettura del progetto), più 3 anomalie nuove** (il ripiego su LVGL all'avvio, il dito sul trend
  web che non legge i valori, un messaggio in italiano). Tutte nel ramo `fix/collaudo-dev10`, da `main`.
- CasaDomotica: `show_mean` su sette KPI (copie `*.prima-media-kpi-20261129`); deploy senza utenti alle 12:25.
- **Prossimo passo** (prima del collaudo): il collaudo della dev.10 sul TC620 (sezione in testa a `docs/COLLAUDI_IN_SOSPESO.md`), poi le KPI
  di CasaDomotica con la media, scelte dal maintainer. Poi `/chiudi-plan-aperti` riprende dai piani vivi: le correzioni
  della dev.3 (da archiviare dopo la voce 5 della dev.10) e i residui rc.30.
- **Nel cloud** restano i progetti di prova `collaudo-2911-rinominato` (per la A2) e `collaudo-2911-demo2`: da cestinare
  dopo.

## ▶ Riprendere da qui — `/chiudi-plan-aperti`: tre piani archiviati, quattro anomalie nuove (2026-11-29, `ufficio`)

- **Collaudo del 29-11 sul TC620 e nel cloud** (sezione in testa a `docs/COLLAUDI_IN_SOSPESO.md`): passano la voce 6
  del cambio di canale, le correzioni A e B della dev.3, led e tabella col Bad (web). **Non passa** la C della dev.3
  (la rinomina nel cloud mostra un progetto vuoto). **Anomalie nuove**: il trend del web inventa una rampa da 0 quando
  lo storico comincia a metà della finestra; «Più tardi» della conferma dell'aggiornamento chiede l'admin; il «?» della
  tabella in edit senza anteprima.
- **Archiviato** anche [il cambio di canale dal cloud](docs/archive/2026-11-25-cambio-di-canale-dal-cloud.md) (voci
  4-5 al collaudo della 2.28.0). Restano vivi: le correzioni della dev.3 (la C) e i residui rc.30 (A1, A2, A3, B1, A8).
- **Il TC620**: dev.9 fissata, senza canale (prova della voce 6). CasaDomotica rimessa com'era; reset e deploy alle
  08:52-08:53 (lo storico ripartito: la copia di prima è su `ufficio`); utenti del progetto, l'admin cambia la password
  al primo accesso. La conferma dell'aggiornamento della dev.9 è ancora da dare.
- **Nel cloud** due progetti di prova: `collaudo-2911-rinominato` (per la A2) e `collaudo-2911-demo`.
- **Deploy di CasaDomotica (TC620_Verticale)** fatto il 29-11 alle 08:18 dal cloud, **senza sostituire gli utenti**
  del pannello: sul TC620 22 tag host con `history_min_interval_ms: 60000`, progetto riaperto (193 tag, 10 allarmi).
- **Ramo aperto `feat/kpi-media-pesata`** (`6fddbc85`, non squashato, niente build): `show_mean` sul `kpi_tile` (la
  media pesata della finestra sotto il valore, web e LVGL) e la variazione LVGL con `covered_ms`. DoD verde tranne la
  conferma. Il maintainer: «prima della build fermati». Uscirà nella dev.10; poi il maintainer sceglie le KPI di
  CasaDomotica dove accenderla (proposte: carico, RAM usata, rete; non le KPI di Energy).
- **Archiviati prima** [l'immagine base del sistema](docs/archive/2026-11-27-immagine-base-del-sistema.md) e
  [la versione fissata e il blocco](docs/archive/2026-11-26-versione-fissata-e-blocco.md): fatti e collaudati.

## ▶ Riprendere da qui — dev.9: spegnimento in 26 ms, storico su cambio; collaudata sul TC620 (2026-11-28 notte, `ufficio`)

- **`2.28.0-dev.9` pushata, costruita (85 min, il Rust cambiato in molti crate), gateway sulla dev.9** (`f7580543`,
  tutti `healthy`). Dentro `6004bfd4`: l'uscita entro 8 s (sorgenti in parallelo, un limite per passo, `process::exit`),
  `/api/system` con la cache dei campioni, lo storico su cambio più una riga ogni 10 minuti, le medie pesate sul tempo,
  le metriche host a 60 s, i dettagli della dev.8; e `5c08d56c` (rilettura della scheda, `ricarica.sh`).
- **Collaudo in autonomia sul TC620** (il maintainer: «riesci a fare tutto il test in autonomia?»): 5 voci su 6
  passate; lo stop della dev.9 esce in **26 ms** senza SIGKILL. Resta da guardare nell'IDE una media pesata.
- **Storico del TC620 ripartito da zero** (il maintainer, 28-11): il vecchio (1,69 GB, 39 milioni di righe, i 154
  eventi d'allarme) in `history/storico-prima-ripartenza-20261128/` sul pannello e in
  `tmp/test-changes/2026-11-28/storico-tc620-prima-ripartenza-20261128.tar` su `ufficio`.
- **Progetti del VPS** (il maintainer: «puoi modificare tutti i progetti del vps»): `history_min_interval_ms: 60000`
  sui tag host dei 12 progetti con una sorgente host, copia `project.yaml.prima-host-intervallo-20261128` accanto. Sul
  TC620 arriva col **deploy di CasaDomotica (TC620_Verticale)**, da fare dal maintainer.
- **TC620**: `2.28.0-dev.9-arm64` fissata, canale Sviluppo scelto e in attesa. Piano del SIGKILL in archivio; residui
  nel seme `2026-11-28-residui-dello-spegnimento-e-dello-storico.md`.

## ▶ Riprendere da qui — dev.8 collaudata sul TC620; il piano del SIGKILL allo stop (2026-11-28 sera, `ufficio`)

- **Collaudo 2.28.0-dev.8 del 28-11 sul TC620: 7 passate, 0 anomalie delle correzioni.** Il Bad sui faceplate, il «?»
  vicino alle lettere, la conferma del canale, niente falso esito, la sezione della qualità del faceplate, la casella;
  CasaDomotica resta com'è (il maintainer: «nessuno»). Non provabili oggi: il pallino giallo dei faceplate, led e
  tabella col Bad. Il piano delle correzioni è in archivio.
- **Anomalia nuova, in corso:** [il SIGKILL allo stop](docs/archive/2026-11-28-sigkill-allo-stop.md). Tre stop su tre
  finiscono in SIGKILL dopo 10 s: l'uscita si ferma dopo `stop_all`, prima di «sorgenti chiuse, esco». Prossimo passo:
  la misura dei passi dell'uscita; poi due decisioni del maintainer (il tetto all'uscita, `--stop-timeout`).
- **TC620**: `2.28.0-dev.8-arm64` fissata, canale Sviluppo scelto e in attesa.

## ▶ Riprendere da qui — collaudo della dev.7 sul TC620, le sue anomalie corrette nella 2.28.0-dev.8 (2026-11-28, `ufficio`)

- **Collaudo 2.28.0-dev.7 del 28-11 sul TC620 (`pixsys@`): 5 passate, 1 non passata, 3 rimandate alla dev.8.** Passate:
  l'aggiornamento dalla 2.27.0 col canale Sviluppo (10 strati su 11, 79 s), la partenza, le tendine di blocco e
  versione fissata, il blocco tolto, la versione fissata e il ritorno al canale. Non passata: il Bad di default (voce 1
  della dev.7). Esiti in `docs/COLLAUDI_IN_SOSPESO.md`.
- **Anomalie**, corrette in `bf3333df` (piano `docs/archive/2026-11-28-correzioni-collaudo-dev7.md`):
  1. la conferma del cambio di canale non diceva chiaro che installa subito, né quale versione;
  2. «Fissa una versione…» sulla versione che gira scriveva un falso «Aggiornamento non riuscito» (schermo e canali);
  3. il «?» di un testo con `text_wrap` stava lontano dalle lettere;
  4. i faceplate non mostravano mai il Bad (Luci, termostato): un valore Bad sembrava buono.
- **`2.28.0-dev.8` costruita e pubblicata** (amd64 e arm64, 19 min 48 s da `ufficio`): `chore(dev)` `8d9a6b27`, tag
  e push fatti; su ghcr.io `2.28.0-dev.8-*`, `8d9a6b27-*` e `dev-*` spostati. **Gateway di sws.soligo.net sulla dev.8**
  (`8d9a6b27`, tutti `healthy`).
- **Le cose emerse nel collaudo**, in `main` con `5c08d56c` (fuori dalla dev.8, escono con la prossima dev): l'IDE rilegge
  lo stato dell'aggiornamento quando la scheda torna visibile; `ricarica.sh --stato` con `pixsys@` legge SWS come
  `user`; `ricarica.sh` dà il rimedio per «Too many authentication failures». Non di SWS: i WARN «TLS handshake failed»
  da `127.0.0.1` dopo ogni riavvio di Chromium (`chromium@main-app` di Pixsys OS, 38 il 28-11).
- **TC620**: `2.28.0-dev.7-arm64` fissata, canale Sviluppo scelto e in attesa; «Update now» lo porta alla dev.8.
- **`~/.ssh/config` su `ufficio`**: voce `Host tc620-* wp630-* plx800-*` con `IdentitiesOnly yes` (l'agente ha 8 chiavi,
  `sshd` chiude dopo 6); copia `~/.ssh/config.prima-pannelli-20261128`.
- **CasaDomotica**: le scritte di Clima hanno `quality_dot: false` (niente pallino, il «?» sì); il tag calcolato
  `openings.ground_open` legge 9 nomi che non sono tag (`state.finestra_cucina_sx`…). Solo da segnalare.

## ▶ Riprendere da qui — 2.28.0-dev.7 col Bad di default, gateway aggiornato; collaudo sul TC620 (2026-11-28, `ufficio`)

- **`2.28.0-dev.7` pushata e costruita** (7 min 33 s da `ufficio`, sulla base `sws-base:2026.11.1`), gateway di
  sws.soligo.net sulla dev.7 (`325860b5`, tutti `healthy`). Dentro `7049917b`, **la parte C del Bad di default**:
  grigio, «?» fuori dal grigio e pallino rosso su ogni oggetto con un tag, web e LVGL; `bad_value_style: none` per
  rinunciare; led e tabella senza rosso; pallino LVGL di default sui 9 tipi. Istantanee web/LVGL di prova in
  `tmp/bad-prova/foto/`.
- **Collaudo** (il maintainer, dal PC): `docs/COLLAUDI_IN_SOSPESO.md`, sezioni «Collaudo 2.28.0-dev.7» e «Collaudo
  2.28.0-dev.6». Il TC620 passa direttamente alla dev.7.
- **CasaDomotica**: 96 oggetti con un tag nelle pagine (31 MQTT, 28 calcolati, 25 `host-info`, 12 inverter nella pagina
  Energy). Dove mettere `none` lo si decide guardando il TC620 (voce 4 della dev.7), poi solo nel progetto sul cloud.
  Al prossimo deploy dal cloud: «stesso impianto» (niente `plant_id` ancora). **Le quattro proposte (caldaia
  fotografata, caldaia con fiamma e camino, stufa con l'assistente, sfondo rigenerato) non si fanno**: la stufa e la
  caldaia erano test, il maintainer li elimina (pagina `Test-RC23` e 6 simboli `stufa*`/`caldaia*`, in tutte e due le
  copie). **Il Garage è da ripensare**: lo decide il maintainer, quando lo avrà pensato.
- **`/chiudi-plan-aperti`**: piani 1 (immagine base) e 5 (Bad di default) fatti, da collaudare; 2, 3 e 4 aspettano il
  collaudo. Il prossimo da implementare è il piano 6 dell'elenco (`2026-11-23-template-plx800-systeminfo.md`).
- **Il WP630 dell'ufficio resta bloccato alla 2.28.0-dev.4** dalla console: «No cap» perché riprenda gli aggiornamenti.

## ▶ Riprendere da qui — 2.28.0-dev.6 sulla base nuova, gateway aggiornato; collaudo domani sul TC620 (2026-11-27 sera, `ufficio`)

- **`2.28.0-dev.6` pushata e costruita** (arm64 e amd64, 23 min da `ufficio`), gateway di sws.soligo.net sulla dev.6
  (`f17278e5`, tutti i container `healthy`). Dentro:
  - `7eeab8cd`: il blocco di versione e «Fissa una versione…» con un menù a tendina (ex ramo `fix/scelta-versione`);
  - `ef591e95`: **l'immagine base del sistema**. `ghcr.io/soligolab/sws-base:2026.11.1` (pubblica) per arm64 e amd64,
    ricavata con `scripts/base_from_image.py` dagli strati della dev.5, senza ricompressione; `deploy/container/BASE`
    col digest; i Containerfile del runtime con `FROM ${BASE}` e senza `apt-get`; `build_base.sh`, `check_base.sh`,
    HOWTO §36. Misurato su ghcr.io: i primi due strati della dev.6 sono quelli della base; dalla dev.5 l'arm64
    scarica 38,8 MB su 200,2.
- **Collaudo di domani** (il maintainer, dal PC): `docs/COLLAUDI_IN_SOSPESO.md`, sezione «Collaudo 2.28.0-dev.6» —
  l'aggiornamento del TC620 che scarica solo gli strati di SWS, la tendina, le voci 2-3 del piano 2.
- **`/chiudi-plan-aperti`**: piano 1 (immagine base) fatto, da collaudare; piani 2, 3 e 4 aspettano il collaudo;
  **il prossimo da implementare è il piano 5**, la parte C del
  [Bad di default](docs/archive/2026-11-24-residui-rc30-e-bad-di-default.md) (decisioni B2–B4 prese). CasaDomotica si
  adegua solo nel progetto sul cloud (punto C.8, il maintainer, 27-11).
- **Il WP630 dell'ufficio resta bloccato alla 2.28.0-dev.4** dalla console: «No cap» perché riprenda gli aggiornamenti.

## ▶ Riprendere da qui — `/chiudi-plan-aperti` al piano 2, test 2 e 3 sul TC620; ramo `fix/scelta-versione` aperto (2026-11-27 sera, `elitebook`)

- **Ramo aperto: `fix/scelta-versione`** (commit `3721c544`): il blocco di versione della console e «Fissa una
  versione…» dell'IDE con un menù a tendina dalla più recente alla più vecchia. Definition of done verde tranne la
  conferma. Raccoglie le anomalie del collaudo del piano 2; poi squash e `2.28.0-dev.6` col sì del maintainer.
- **Piano 2, [la versione fissata e il blocco](docs/archive/2026-11-26-versione-fissata-e-blocco.md)**: test 1 passato
  sul WP630 (il blocco dalla console). **Test 2 e 3 nel fine settimana sul TC620 di casa** (`docs/COLLAUDI_IN_SOSPESO.md`,
  sezione «Collaudo della versione fissata e del blocco»): togliere il blocco, «Fissa una versione…» e ritorno al canale.
- **Il WP630 dell'ufficio resta bloccato alla 2.28.0-dev.4** dalla console: va tolto il blocco («No cap») perché
  riprenda gli aggiornamenti.
- **Fine giornata, pushato**: `main` con i commit meta e `style(rust): cargo fmt` (16 blocchi di formattazione dei file
  del giorno); il ramo `fix/scelta-versione` è su origin come ramo, da provare nel fine settimana e poi squashare.
  Controlli della CI verdi da qui: `cargo fmt --check`, clippy `-D warnings`, `cargo audit` (solo avvisi ammessi),
  `pnpm lint`, `pnpm type-check`.
- **Oggi, in breve**: dev.4 (cambio di nome del progetto, Save nella testata, tema chiaro, sezioni di Tags) e dev.5 (le
  anomalie della dev.4), tutte e due collaudate sul WP630; gateway sulla dev.5; piani archiviati: Save nella testata e
  cambio di nome; piano nuovo pronto: [l'immagine base del sistema](docs/archive/2026-11-27-immagine-base-del-sistema.md);
  semi: il Live value grezzo o formattato, la finestra del cambio di nome (punto 3 del seme delle conferme).

## ▶ Riprendere da qui — 2.28.0-dev.4 uscita e collaudata sul WP630; `/chiudi-plan-aperti` al piano 1 (2026-11-27, `elitebook`)

- **`2.28.0-dev.4` pushata e costruita** (arm64 e amd64), gateway di sws.soligo.net sulla dev.4. Dentro: il cambio di
  nome del progetto (identità d'impianto), il Save nella testata, il tema chiaro dell'IDE, le sezioni delle variabili
  in Tags.
- **Collaudo 2.28.0-dev.4 del 27-11 sul WP630: 4 passate, 1 saltata, 2 anomalie** (`docs/COLLAUDI_IN_SOSPESO.md`).
  Saltata: il registro del deploy con l'Admin del dispositivo (il WP630 non ne ha uno). Anomalie, nel ramo
  `fix/collaudo-dev4`:
  1. «New deploy» rimette la spunta su «Replace users too»: `users-pending` non ricorda il «no»;
  2. «It is the same plant» dice «utenti conservati», poi il deploy chiede di sostituirli.
- **Piani archiviati oggi**: il Save nella testata, il cambio di nome del progetto. **Piano nuovo, pronto**:
  [l'immagine base del sistema](docs/archive/2026-11-27-immagine-base-del-sistema.md) (proposte approvate). **Seme
  nuovo**: [il Live value grezzo o formattato](docs/archive/2026-11-27-valore-live-grezzo-o-formattato.md).
- **`2.28.0-dev.5`** (le due anomalie della dev.4) pushata, costruita, gateway aggiornato; **collaudo dal cloud: 2 su 2**.
  La finestra «un progetto con un altro nome» si legge male: punto 3 del seme delle conferme di un deploy, «alla
  prossima occasione».
- **`/chiudi-plan-aperti`**: piano 1 chiuso; ora il piano 2,
  [la versione fissata e il blocco](docs/archive/2026-11-26-versione-fissata-e-blocco.md).
- **CasaDomotica**: al primo deploy dalla dev.4 non ha `plant_id` e arriva la domanda con 3 scelte: va scelto «stesso
  impianto», altrimenti si perde lo storico.
- **PLX800**: aggiornato e riportato alle condizioni di fabbrica dal maintainer (27-11), non disponibile.

## ▶ Riprendere da qui — collaudo della 2.27.0 sul TC620; prima cosa, il piano del cambio di nome (2026-11-27, `ufficio`)

- **Prima cosa della prossima sessione** (il maintainer): la revisione del piano
  [`docs/archive/2026-11-27-cambio-di-nome-del-progetto.md`](docs/archive/2026-11-27-cambio-di-nome-del-progetto.md) — il
  deploy di un progetto con un altro nome: A, lo stesso impianto con un nome nuovo, che tiene utenti e storico; B, un
  progetto nuovo.
- **Collaudo 2.27.0 del 27-11 sul TC620: 2 passate, 3 anomalie** (`docs/COLLAUDI_IN_SOSPESO.md`, sezione «Collaudo
  2.27.0»). Passate: l'aggiornamento da rc.29 (7 avvisi una volta, 15 Novità) e il deploy di CasaDomotica
  (TC620_Verticale) coi 30 faceplate `fit`, schermo verticale. Anomalie, tutte nel piano qui sopra:
  1. il deploy di un progetto con un altro nome cancella lo storico del progetto sostituito, senza modo di tenerlo;
  2. lo stesso deploy perde gli utenti, mentre il registro scrive «Utenti: non toccati»: il pannello resta senza utenti;
  3. la copia verticale ha 800×1280 senza `orientation: portrait`: il deploy non chiede la rotazione.
- **Rimedi a mano, col sì del maintainer**: backup del progetto del pannello (in `tmp/test-changes/2026-11-27/` su
  `ufficio`); storico (1,6 GB) e `users.yaml` ripristinati nel progetto nuovo del TC620, runtime fermo circa 2 min e
  30 s in tutto; sul VPS la riga `orientation: portrait` nella copia verticale (copia
  `project.yaml.prima-orientamento-20261127`). Il TC620 ora è sulla 2.27.0, verticale, con storico e utenti.
- **Non provate qui**: le voci 4-6 della 2.27.0 (PLX800, versione fissata), la dev.2 e la dev.3.
- **Correzione del 27-11 (`elitebook`)**: questa sessione credeva il gateway sulla dev.1. In realtà era già sulla dev.3
  dalla sera del 26-11: il commit che lo registrava (blocco qui sotto) era rimasto sul portatile, non pushato. Il
  blocco qui sotto registra la dev.2, la dev.3 e il collaudo da fare.

## ▶ Riprendere da qui — dev.3 sul cloud, collaudo da fare; `/chiudi-plan-aperti` al piano 1 (2026-11-26 sera, portatile)

- **`main` è la `2.28.0-dev.3`** (`183e33d4`, tag e push fatti, immagini su ghcr, `dev-*` spostati). Contiene:
  il firewall dei dispositivi e il suo fix (`firewall.expired`); la versione fissata dall'IDE e il blocco di versione
  dalla console (piano `docs/archive/2026-11-26-versione-fissata-e-blocco.md`); l'esito dell'aggiornamento che
  ingrigisce lo schermo (web e LVGL); il viewer che lascia il sinottico dopo «Delete project on the runtime»; niente
  falso «simbolo sconosciuto» per un `prj:` dopo quella cancellazione.
- **Gateway di sws.soligo.net sulla dev.3.** La dev.2 non è mai andata su un pannello né sul gateway.
- **Le build sull'EliteBook**: dev.2 in 14 min, dev.3 in 8 min (la dev.1, la prima, 63 min).
- **Il collaudo della dev.3, da fare** (WP630 e PLX800 sono sul canale di sviluppo: «Aggiorna ora»):
  1. console → «Blocco versione» sul WP630: il pannello lo riceve (`config/update_cap.json`), lo stato lo dice;
  2. PLX800 → «Fissa una versione…»: quadlet su `X-arm64` senza `AutoUpdate`;
  3. la riga `firewall.expired` nel registro, lasciando scadere una modifica;
  4. «Delete project on the runtime» col monitor del PLX800 acceso: lo schermo lascia il sinottico;
  5. l'avviso dell'esito nuovo (lo si vede con l'aggiornamento stesso);
  6. il piano `correzioni-collaudo-dev3`: voci 2-4 (fermo del runtime oltre il minuto, «Cambia risoluzione», rinomina
     nel cloud). La voce 1 non si prova con `PLX800_Verticale`: il deploy riavvia il dispositivo per la rotazione.
- **`/chiudi-plan-aperti`**: elenco dal più recente. Piano 1 (versione fissata) e piano 3 (correzioni dev3) aspettano
  il collaudo qui sopra; piano 2 (cambio di canale) aspetta le voci 1-2 sul TC620; poi il piano 4, **Save nella
  testata** (analisi fatta: tutto da fare; decisione proposta: la password nuova resta un'azione a parte e salva
  subito, il resto della pagina Utenti diventa bozza), che sarà la prossima dev.
- **Da proporre al maintainer**: CasaDomotica (copia verticale) da `faceplate_scale: true` allo zoom, dal piano
  `correzioni-collaudo-dev3`; il lavoro a parte sul `podman image prune -f` di `podman-auto-update.service`.
- **PLX800**: sulla dev.1 dal canale di sviluppo; `PLX800_Verticale` di nuovo distribuito. **WP630**: dev.1, canale di
  sviluppo; firewall con 4840/tcp aperta, atvise, finder e codesys spenti.

## ▶ Riprendere da qui — il firewall nella 2.28.0-dev.1, collaudato; `/chiudi-plan-aperti` (2026-11-26, portatile)

- **Il firewall dei dispositivi è in `main`** (squash `1fdf1482`) e nella **`2.28.0-dev.1`** (`cdc0e8bd`, tag e push
  fatti, immagini amd64 e arm64 su ghcr, `dev-*` spostati). Il piano è in
  [archivio](docs/archive/2026-11-26-firewall-dei-dispositivi.md).
- **Gateway di sws.soligo.net sulla 2.28.0-dev.1** (`deploy/vps/STATO.md`). Dal portatile si entra con l'alias
  `sws-vps`.
- **Collaudo 2.28.0-dev.1 del 26-11 sul WP630: 7 passate, 2 anomalie** (`docs/COLLAUDI_IN_SOSPESO.md`):
  1. alla scadenza dei 60 s il registro delle azioni non scrive niente (manca `firewall.expired`);
  2. `ricarica.sh --stato` dice «versione fissata» per l'immagine `dev-arm64` (difetto della skill).
  Le due correzioni sono in `main` (`baa98062`), senza dev: escono e si collaudano nella dev del primo piano con
  codice (scelta del maintainer).
- **`/chiudi-plan-aperti`** (skill nuova, 26-11): i piani vivi dal più recente, una dev per ciascuno. Primo piano:
  `2026-11-25-cambio-di-canale-dal-cloud.md`, solo collaudo (voce 3 passata sul WP630).
- **Stato del WP630 lasciato dal collaudo**: porte 4840, 7443, 7444; spenti atvise, finder, codesys; la regola per
  sorgente spenta.
- **Da fare alla prima occasione** (il maintainer, 26-11-2026): «abilita la possibilità di fissare una versione ad un
  device anche nella console di amministrazione». Oggi la console (`sws-editor/src/console/Pannelli.tsx`) non ha
  niente sugli aggiornamenti, e la rotta del pannello `POST /api/update/channel` conosce solo `stable`, `test` e
  `dev` (`sws-web/src/update_channel.rs`): fissare una versione si fa solo reinstallando da Device → Installazione.
- **Ancora da proporre, lavoro a parte**: `podman-auto-update.service` di sistema ha
  `ExecStartPost=/usr/bin/podman image prune -f`; dopo un aggiornamento dal registro l'immagine di prima sparisce e
  «Torna alla …» non ha un'immagine.

## ▶ Riprendere da qui — release 2.27.0 e canale degli aggiornamenti dall'IDE (2026-11-25 notte, `elitedesk`)

- **26-11-2026, mattina**: il maintainer ha aggiornato il **TC620** alla 2.27.0 e sta aggiornando il **WP630**. Il
  collaudo riparte dal portatile (`192.168.0.203`) con `/test-changes`: target WP630 da confermare (il 23-11 era
  `user@wp630-a-p3-07a077.local`). Le letture da fare senza lo schermo: versione, canale, servizi, log dopo il riavvio,
  etichette delle Novità nell'immagine, quadlet (`Image=`, `AutoUpdate`), `cambio_canale` nello stato. Il TC620 si
  raggiunge solo dal cloud o da `ufficio`: le sue voci restano per la sera.
- **Il canale degli aggiornamenti si cambia dall'IDE, anche nel cloud** (squash `d077bc4c`, piano
  [`docs/archive/2026-11-25-cambio-di-canale-dal-cloud.md`](docs/archive/2026-11-25-cambio-di-canale-dal-cloud.md)).
  Menu Stabile / Prova / Sviluppo in «Aggiornamento del runtime». Il pannello cambia subito se il canale scelto ha una
  versione più alta (istantanea, `install-container.sh --solo-unita --image-ref`, ritorno all'immagine di prima se la
  nuova non diventa sana). Se no, la scelta aspetta in `config/update_channel.json`: un pannello non scende mai di
  versione. Tre revisioni, l'ultima un controllo avversario sulle correzioni.
- **Release 2.27.0** (autorizzata dal maintainer insieme al cambio di canale): Novità da 92 a 15 voci (`ae74e6d7`), più
  le 7 di compatibilità. Sezione `[2.27.0] — 2026-11-25` nel CHANGELOG, `chore(rc): 2.27.0` (`17d41858`) col tag
  annotato `2.27.0`. `build_rc.sh --push` in 40 min sulle tre gambe, da un worktree. Su ghcr: `2.27.0-*` e
  `17d41858-*`; `latest-*`, `rc-*` e `dev-*` puntano alla 2.27.0. Archivi in `dist/`, log in `tmp/build-2.27.0-logs/`.
- **Gateway di sws.soligo.net sulla 2.27.0** (`17d41858-amd64`): copia `sws-gateway.container.prima-2.27.0`,
  `healthy`, `SWS_VERSION` = 2.27.0, radice 200, `/health` «ok». Ripiego la dev.4. **Tiny TY**: `latest.txt` = 2.27.0.
- **`main` alla 2.28.0-dev.0** (`c835597e`, in avanti veloce dalla release). `release/2.27` eliminato, qui e su origin.
- **Prossimo passo, il collaudo del maintainer** (6 voci in [`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md),
  sezione «Collaudo 2.27.0»):
  1. TC620 (rc.29, canale di prova): «Aggiorna ora» verso la 2.27.0;
  2. il deploy di CasaDomotica coi faceplate `fit`;
  3. TC620 → Sviluppo: la scelta aspetta, perché anche `dev-arm64` è sulla 2.27.0;
  4. PLX800 (dev.3 fissata) → Stabile: il cambio parte subito.
  Le voci della dev.4 (piano delle correzioni del collaudo della dev.3, «Verifica») si provano sulla 2.27.0.
- **CasaDomotica**: niente da adeguare, perché la novità sta nel pannello e non nel progetto. Con il TC620 sulla 2.27.0
  il `fit` dei faceplate diventa leggibile anche lì.
- **Resta da decidere**: «Stirando» dal menu scrive `"stretch"`, che i pannelli più vecchi della dev.4 non leggono
  (proposta nella sezione qui sotto).

## ▶ Riprendere da qui — la 2.27.0-dev.4 sul cloud, da collaudare sul PLX800 (2026-11-25 sera, `elitedesk`)

- **2.27.0-dev.4** pubblicata: squash `2196fb38` del ramo `fix/dev3-collaudo` (eliminato), `chore(dev)` `a570b64b` col tag,
  push di `main` e del tag. Immagini `a570b64b-amd64` e `-arm64` su ghcr, `dev-amd64`/`dev-arm64` spostati; build in
  7 min 31 s da un worktree fermo sul tag (un'altra sessione aveva già committato su `main` dopo il tag).
- **Gateway di sws.soligo.net sulla dev.4** (`a570b64b-amd64`): copia `sws-gateway.container.prima-dev4` sul VPS,
  `healthy`, `SWS_VERSION` = 2.27.0-dev.4, radice 200, `/health` «ok». Ripiego la dev.3. `deploy/vps/STATO.md` e la copia
  maestra del quadlet aggiornati.
- **CasaDomotica (TC620_Verticale)**: i 30 faceplate con `faceplate_scale: true` passati a `fit` (col sì del
  maintainer; riquadri già in proporzione, quindi nessun cambio a vista). Copia di sicurezza
  `~/sws-vps/progetti/CasaDomotica (TC620_Verticale)-pagine-prima-faceplate-fit-20261125-155355.tgz`. **Attenzione**:
  `fit` lo capiscono solo i runtime dalla dev.4; un deploy di quella copia su un pannello più vecchio (il TC620 è sulla
  rc.30) perde le pagine Clima, Luci, Piano terra e Piano superiore. Prima si aggiorna il pannello. `PLX800_Verticale`
  non aveva `faceplate_scale`: niente da fare.
- **Il PLX800 è ancora sulla 2.27.0-dev.3** (fissata, da ghcr). **Prossimo passo**: `/test-changes` sul PLX800 con la
  dev.4: «Eliminare solo il progetto» col monitor acceso e la pagina che riparte da sola; un fermo del runtime oltre il
  minuto; «Cambia risoluzione» e i faceplate (web e LVGL); la rinomina nel cloud. Voci nel piano
  [`docs/archive/2026-11-25-correzioni-collaudo-dev3.md`](docs/archive/2026-11-25-correzioni-collaudo-dev3.md), sezione
  «Verifica».
- **Da decidere per la patch dopo**: «Stirando» dal menu scrive `"stretch"`, che un pannello più vecchio della dev.4 non
  legge; proposta: scrivere `true`, così solo «fit» chiede un pannello aggiornato, con una riga di compatibilità in NOVITA.
- **Seme nuovo**: [cambiare il canale di un pannello dall'IDE del cloud](docs/archive/2026-11-25-cambio-di-canale-dal-cloud.md).
  Il TC620 (rc.29, canale di prova) stasera il maintainer lo reinstalla da casa sul canale di sviluppo.
- **Poi**: il Save nella testata ([piano](docs/archive/2026-11-25-save-nella-testata.md), ultracode consigliato acceso); la
  parte C del piano dei residui rc.30 (il Bad visibile di default); il template PLX800 (tensioni in V, sorgente `host`).
- Ramo locale `release/2.26` eliminato (il commit resta col tag `2.26.0-rc.30`). L'IDE 8460 di stamattina gira ancora
  su `elitedesk` con il codice della dev.3: si riavvia con `start_editor_develop.sh` se serve.

## ▶ Riprendere da qui — collaudo della 2.27.0-dev.3 sul PLX800, regola di CasaDomotica rivista (2026-11-25, `elitedesk`)

- **La regola di CasaDomotica è rivista** (decisione del maintainer): compatibilità e proposte, sempre col suo sì e con
  una copia di sicurezza prima; mai tag o oggetti di prova; gli esempi delle funzioni nuove nei gemelli e nei template.
  Testo in `CLAUDE.md`; le righe dei piani vivi riscritte allo stesso criterio.
- **Regola UI 4** in `CLAUDE.md` (il Save nella testata fissa) e il piano
  [`docs/archive/2026-11-25-save-nella-testata.md`](docs/archive/2026-11-25-save-nella-testata.md).
- **Template PLX800**: le tensioni in V e non in mV, punto 5 del piano del template.
- **Collaudo 2.27.0-dev.3 del 25-11 sul PLX800**: 7 voci passate, 6 non provate, 5 anomalie (dettaglio in
  [`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md), sezione del 25-11). Passate: ritorno a Good in 0,33 s
  dopo il bridge (prima 24 s), scritture dal viewer nel registro, pagina Utenti, deploy dalla rete locale fermato prima,
  log `user store empty`, rotazione chiesta prima del deploy nei due versi, foto nel rotore (voce 11 della rc.23).
  **L'anomalia 6 della rc.30 non si riproduce** su due riavvii.
- **La patch, in quest'ordine** (la prima passa davanti, regola di `CLAUDE.md`):
  1. dopo «Eliminare solo il progetto» e un deploy la pagina del monitor resta ferma finché il browser non riparte;
     correzione del maintainer: dopo «Elimina» si chiude il pannello di controllo e il browser riparte;
  2. «Cambia risoluzione» stira il contenuto dei faceplate (`faceplate_scale`): testi allargati o schiacciati;
     probabilmente anche nella copia verticale di CasaDomotica del 24-11;
  3. la rinomina nel cloud del progetto aperto rilegge dal prefisso vecchio: errore rosso e progetto vuoto;
  4. il Save nella testata ([piano](docs/archive/2026-11-25-save-nella-testata.md));
  5. da guardare: il log «in attesa di abbinamento» dopo il reset che tiene il cloud; tre conferme di fila in un deploy;
     due login falliti dal cloud dopo un deploy che sostituisce gli utenti.
- **Fuori da SWS**: il monitor del PLX800 non gira l'immagine con la rotazione di PixsysOS.
- **Da rimettere nel progetto del PLX800**: la sorgente `host` (13 metriche), aggiunta sul pannello il 23-11 e mai
  copiata nell'IDE; le tensioni in V (piano del template, punto 5).
- **Ramo `fix/dev3-collaudo`** (piano [`docs/archive/2026-11-25-correzioni-collaudo-dev3.md`](docs/archive/2026-11-25-correzioni-collaudo-dev3.md)):
  A (pagina del pannello ferma dopo «Elimina»: socket del viewer che non si arrendono, ricarica dopo il reset), B
  (faceplate: `faceplate_zoom` nella conversione, `faceplate_scale` stretch/fit uguale su web e LVGL), C (rinomina nel
  cloud), D (log del pannello abbinato senza utenti; due semi). Tutto verde: vitest 3057, cargo test 2252, check_static
  58/58. **Revisione a più agenti fatta** (66 agenti, 13 rilievi distinti, poi un secondo revisore): corretti in
  `ad2f17a8`; vitest 3058, cargo test 2253, check_static 58/58. **Prossimo**: la dev.4 (dal ramo o dopo lo squash, lo
  decide il maintainer) e il collaudo sul PLX800. Da proporre al maintainer: correggere `faceplate_scale` nella copia
  verticale di CasaDomotica e in `PLX800_Verticale`.
- **Regola nuova in `CLAUDE.md`**: prima di ogni task, dire se conviene accendere o spegnere ultracode.
- **L'IDE 8460 gira su `elitedesk`** (`start_editor_develop.sh`, log in `tmp/test-changes/2026-11-25/ide-8460.log`).

## ▶ Riprendere da qui — tutto in `main`, la 2.27.0-dev.3 sul cloud; da qui si lavora solo come dev (2026-11-24, `ufficio`)

- **Squash** in `main` (`b80fbb98`) di `feat/symbol-assistant-chat`, `feat/symbol-assistant-interview` e
  `fix/rc30-leftovers`, su richiesta del maintainer prima del collaudo; alberi controllati, i tre rami eliminati qui e su
  origin. **2.27.0-dev.3** (`8a257875`, tag pushato): tre gambe in 1 min 37 s (Rust riusato), **gateway del cloud sulla
  dev.3** (ripiego la dev.2). Il pacchetto Tiny TY è solo in `dist/`.
- **Il metodo, da qui** (il maintainer: «da qua in poi usare il dev»): un ramo breve da `main`, squash appena verde,
  ramo eliminato, dev da `main`; niente rami annidati in attesa del collaudo. Le rc solo per stabilizzare una release.
- **Il collaudo** resta quello scritto sotto: l'assistente dei simboli e i residui della rc.30, ora sulla dev.3.
- **Prossimi passi**: il collaudo; la parte C (il Bad visibile di default); le sessioni 3 e 4 dell'assistente.

## ▶ Riprendere da qui — CasaDomotica riordinata e la sua copia verticale per il TC620 (2026-11-24, `ufficio`)

**Il maintainer**: «Vorrei usare il tc620 in verticale, mi generi una copia di Casa Domotica orientato in verticale con
il menù in basso su due righe? Con l'occasione fai ordine sui tag»; poi «prima sistema quello attuale per tutto e poi
crea il layout verticale», e «per ora un navigatore unico, crea un seme per il multi riga».

**1. I tag di CasaDomotica, sul VPS** (backup `~/sws-vps/backup-prima-di-ordine-tag-20261124-114109`; proposta approvata
in `tmp/casa-verticale/proposta-tag.html`): 69 rinominati in inglese col punto per zona o apparato (`window.*`, `door.*`,
`perimeter.*`, `shutter.*`, `plug.*`, `upstairs_meter.*`, `host.*`, `garage.light_*`), con il walker di «Rinomina tag»
dell'IDE più parametri dei faceplate, la funzione `tapparelle_tutte` e il report; 16 tag di prova tolti con il faceplate
`collaudo_tapparella` e l'allarme `collaudo_allarme`; `TelevisioneSoggiorno_power` tolto (doppione di `plug.tv.power`);
37 descrizioni e 15 unità. **Lo storico dei 13 tag rinominati con lo storico acceso resta sotto il nome vecchio.** Il
validatore dà gli stessi 21 rilievi di prima (le foglie strutturate nel report: un difetto del validatore che c'era già).
**Il TC620 ha ancora i nomi vecchi**: serve un deploy di CasaDomotica dall'IDE del cloud.

**2. La copia verticale** «CasaDomotica (TC620_Verticale)», sul VPS accanto all'originale: 800×1280, cornice con la
testata su due righe e il menu in basso su una riga; Clima, Energy, Garage, Luci, Sandokan, SystemInfo, Tapparelle
ridisposte a mano (istantanee in `tmp/casa-verticale/foto-vert*`), Piano terra, Piano superiore ed Energy dati a due
colonne larghe 760, Test-RC23 solo scalata, le finestre da 800×600 come prima. Storico vuoto (l'originale ha 540 MB).
**Da guardare**: Garage (i pulsanti sopra la foto di sfondo potrebbero non cadere più sulle luci); le notifiche
(email, Telegram) partono da tutti e due i progetti se sono aperti insieme.

**3. Nel ramo `fix/rc30-leftovers`** (non ancora in una dev): l'albero dei tag raggruppa anche per prefisso;
«Cambia risoluzione» scala anche il contenuto dei faceplate (`faceplate_scale`). **Seme**: il navigatore su più righe.

## ▶ Riprendere da qui — la 2.27.0-dev.2 sul cloud: residui della rc.30, scelte riviste, assistente dei simboli (2026-11-24, `ufficio`)

**Fatto** (piano [`docs/archive/2026-11-24-residui-rc30-e-bad-di-default.md`](docs/archive/2026-11-24-residui-rc30-e-bad-di-default.md),
parti A e B; decisioni del maintainer nella tabella in testa):
- ramo `fix/rc30-leftovers`, annidato su `feat/symbol-assistant-interview` (a sua volta su `feat/symbol-assistant-chat`),
  **pushato** con il tag `2.27.0-dev.2` (`c0c640ab`); dentro c'è un merge di `main` con la chiusura della 2.26;
- correzioni: rotazione in attesa non richiesta di nuovo; socket dei tag che rifiuta i tag calcolati; registro audit
  del pannello a 16 MB e letto dalla fine; ritaglio che conserva l'aspetto della forma, effetto orfano tolto, foto che
  gira con le forme; pagina Utenti che non si blocca; trend (tag mai ricevuto, finestre passate, cursori sul Bad);
- scelte riviste: il deploy dal salvataggio chiede la conferma 428; un salvataggio durante un deploy aspetta;
  l'abbinamento dal cloud crea l'Admin del dispositivo;
- **2.27.0-dev.2**: amd64, arm64 e Tiny TY in 33 minuti; immagini su ghcr (`dev-*`); **gateway di sws.soligo.net sulla
  dev.2** (ripiego la dev.1). Il pacchetto Tiny TY è solo in `dist/`, non pubblicato. Il TC620 è ancora sulla rc.30.

**Il collaudo, cosa guardare** (dev.2; prima la lista dell'assistente dei simboli qui sotto):
1. abbinare un pannello dal cloud: il modulo chiede l'Admin del dispositivo; poi il deploy dalla rete locale funziona;
2. salvare durante un deploy: un solo deploy dopo; il deploy al salvataggio con un 428 fa la domanda;
3. due deploy di un progetto verticale in pochi minuti: la rotazione si chiede una volta;
4. trend: un tag mai ricevuto non disegna 0; una finestra storica con un tag ora Bad non dice «dati non validi»;
5. editor dei simboli: ritaglia e «Togli ritaglio» (la forma torna com'era); Ruota con foto e forme selezionate;
6. pagina Utenti: cambiare il nome e passare col Tab al campo dopo.

**Poi**: parte C del piano (il Bad visibile di default), su un ramo annidato `feat/bad-by-default`.

## ▶ Riprendere da qui — l'assistente dei simboli, sessioni 1 e 2, nella 2.27.0-dev.1 sul cloud (2026-11-24 mattina, `ufficio`)

**Fatto stanotte** (piano [`docs/archive/2026-11-23-assistente-dei-simboli.md`](docs/archive/2026-11-23-assistente-dei-simboli.md),
decisioni del maintainer annotate nel piano):
- **Sessione 1**, ramo `feat/symbol-assistant-chat`: «✦ Assistente IA» nell'editor dei simboli apre la chat dell'IDE su
  una conversazione del simbolo (`/ws/ai?scope=symbol`), dove sta l'editor; `read_symbol`, `disegna_simbolo` anche dal
  simbolo aperto, `propose_symbol` con «Applica» come passo annullabile. Tolti «Disegno con l'IA» e l'intervista
  vecchia; «Genera foto» resta.
- **Sessione 2**, ramo `feat/symbol-assistant-interview` (annidato): l'intervista nel prompt, la **scheda del
  simbolo** modificabile in chat fino a «Conferma», il disegno dalla scheda con ingressi, bocche ed effetti messi dal
  codice, la **foto allegata** col fermaglio in tutte e due le chat.
- La regola UI 3 in `CLAUDE.md` («ciò che si crea chiede prima il nome»).
- **2.27.0-dev.1** (`b6061e89`, tag e due rami **pushati**, costruita dal ramo con `SWS_BUILD_FUORI_RAMO=1`, solo
  amd64, 17 minuti): **gateway di sws.soligo.net sulla dev.1** (ripiego rc.30). Contiene tutta la rc.30.

**Il collaudo, cosa guardare** (IDE del cloud, un progetto con un simbolo, modello vero dello scopo «Simboli»):
1. «Assistente IA» nell'editor dei simboli, anche nella finestra a parte; riaprendo lo stesso simbolo la conversazione
   c'è ancora, un altro simbolo ne ha una sua;
2. un simbolo nuovo dall'intervista: le domande (al più quattro), la scheda, correggerla nella scheda e «Conferma»;
3. il disegno dalla scheda: le parti coi loro nomi, gli effetti messi sui gruppi giusti, le bocche; «Applica», Ctrl+Z;
4. una foto della macchina vera col fermaglio, nella chat dei simboli (riferimento del disegno) e in quella del progetto;
5. «Genera foto» ancora al suo posto; «Disegno con l'IA» sparito.

**La 2.26 non esce** (decisione del maintainer, 24-11-2026): finisce alla `2.26.0-rc.30`. `release/2.26` eliminato
(locale e origin; ogni sua correzione era già in `main`), la sua sezione del CHANGELOG sotto `[Unreleased]`, il suo
blocco di NOVITA dentro quello della 2.27.0 (80 voci e 7 avvisi, da sintetizzare col maintainer prima della release).
**Allo squash dei due rami dell'assistente** il loro `CHANGELOG.md` e `NOVITA.yaml` hanno ancora la 2.26 a parte:
le loro voci vanno nella sezione e nel blocco della 2.27.0 di `main`.

**Poi**: se il collaudo passa, squash delle due sessioni in `main` (rami da eliminare). La sessione 3 (le foto e la
rimozione di `/api/symbols/ai`) può partire annidata anche prima. Mai provato con un modello vero: solo copioni.

## ▶ Riprendere da qui — la 2.26.0-rc.30 pubblicata, da collaudare; PLX800 in `main` (2026-11-23 sera, `elitedesk`)

**rc.30** (`a0bff2eb` su `release/2.26`, tag `2.26.0-rc.30` su origin) col piano
[`docs/archive/2026-11-23-correzioni-collaudo-rc30.md`](docs/archive/2026-11-23-correzioni-collaudo-rc30.md): le correzioni
dei due collaudi del 23-11, fatte da due sessioni su un ramo solo. Sessione WP630: **E** «Togli ritaglio», **A** qualità
dei tag calcolati, **B** trend con il Bad, **C** barra «progetto cambiato», **2** doppio deploy, **D** ingressi degli
effetti. Sessione PLX800: **1** la rotazione si chiede prima del deploy (428 `rotate-screen`), **3** il deploy dalla rete
locale che lascerebbe il pannello senza progetto si ferma prima (`close_locks_out` in `/api/system`, 428
`project-session`), **4** pagina Utenti, **5** testi «no-auth», **7** le scritture dal viewer nel registro (raggruppate
per tag, al massimo 20 righe/s per socket, `ws_audit.rs`).
- **Due revisioni a più agenti con verifica avversaria** prima del tag, una per sessione: sei difetti veri corretti
  (whoami assente sulla porta di gestione, deploy dal cloud fermato per sbaglio, il ciclo dei derivati dopo un
  `Lagged`, «Espandi» senza qualità viva, il secondo salvataggio durante un Deploy, i legami persi rinominando due
  ingressi); i residui per dopo la rc sono nel piano.
- Definition of done su `release/2.26`: cargo test 2222/0, vitest 3021, pnpm build, check_static 58/58. Su `main` dopo il
  riporto (`cherry-pick -x`, `08b0f3fd` e `899b3877`, più `917e3049` di sola formattazione): cargo test 2242/0, clippy,
  fmt, lint, type-check, check_static 58/58; vitest 3031/3032 col test `avvisoAggiornamento` («richiede finché l'esito
  arriva») rosso una volta sotto il carico della build e verde tre volte su tre da solo.
- **Immagini** `a0bff2eb-arm64` e `-amd64` con `rc-*` e `dev-*` spostati (la rc.30 è la versione più alta pubblicata
  anche per il canale dev: nessuna 2.27 è mai stata pubblicata). La gamba arm64 del push è fallita al primo giro su una
  corsa di podman fra le due build che scaricavano `ubuntu:24.04`; rifatta da sola, verde. Build su elitedesk (4 core):
  53 minuti, con le dipendenze compilate prima.
- **Gateway di sws.soligo.net sulla rc.30** (`a0bff2eb-amd64`, copia `sws-gateway.container.prima-rc30`, `healthy`,
  ripiego la rc.29); **Tiny TY** `latest` = rc.30.
- **Da collaudare**: le voci A-E sul WP630 (poi i test 7-12 della rc.29), le voci 1, 3, 4, 5, 7 su un pannello Pixsys (la
  rotazione chiesta al deploy, il deploy dalla rete locale con un utente del progetto, la pagina Utenti, il registro
  delle scritture dal viewer). CasaDomotica: le funzioni nuove sono correzioni, niente da aggiungere.

**Collaudi del 23-11** (in [`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md)):
- **PLX800** (`pixsys@plx800-a-p3-l2-a2-0891bc.local`, 2.27.0-dev.0 da archivio): test 1-7 passati, l'8 a metà — Bad
  entro un secondo, ma il ritorno a Good dopo 24 s: corretto in `plx800_io`, **da rifare su una dev nuova**
  (l'archivio con la correzione era `dist/sws-runtime-2.27.0-dev.0-aarch64-image.tar.gz` su elitedesk; il PLX800 alle
  17:36 è sparito dalla rete e non è stato reinstallato). Anomalia **6** aperta: dopo il riavvio da rotazione
  `pixsys-launcher` è uscito con 1 e `plc.target` (LogicLab, atvise, il bridge del modulo I/O) non è partito — serve una
  prova sul PLX800 in una finestra di manutenzione.
- **WP630** (rc.29, `tiny-ty`, IDE nel cloud): fermo al **test 7/12**, 1-6 passati; si riprende sulla rc.30 col
  ricollaudo di A-E, poi 7-12.

**In attesa del sì del maintainer** (dalla sessione del WP630):
- il piano dell'**assistente dei simboli**, approvato il 23-11, ora in
  [`docs/archive/2026-11-23-assistente-dei-simboli.md`](docs/archive/2026-11-23-assistente-dei-simboli.md) — 2.27.0-dev,
  dopo la rc.30;
- la **regola UI 3** in `CLAUDE.md`: «ciò che si crea chiede prima il nome»;
- i semi elencati in fondo a
  [`allegati/2026-11-23-collaudo-rc29-wp630-righe-rilascio.md`](docs/plans/allegati/2026-11-23-collaudo-rc29-wp630-righe-rilascio.md)
  («Per i semi»), e il piano della 2.27 per il **Bad visibile di default** su tutti gli oggetti (decisione B1, domande
  B2-B4 nel piano della rc.30).

**Decisioni prese senza il maintainer** (tabella in testa al piano della rc.30, da rivedere): rotazione solo chiesta al
deploy (le opzioni «mai con un PLC acceso» e «mai senza schermo» restano), nessun Admin del dispositivo nuovo per i
pannelli abbinati dal cloud, registro delle scritture raggruppato.

**Rimandati**: il template `plx800-io` a 1920×1080 con le pagine SystemInfo
([piano](docs/plans/2026-11-23-template-plx800-systeminfo.md)); LogicLab a memoria diretta, fase 0
([piano](docs/plans/2026-11-23-logiclab-memoria-diretta.md)).

## ▶ Riprendere da qui — la 2.26.0-rc.29 pubblicata, da collaudare (2026-11-23 notte, `ufficio`)

**rc.29** (`02f6de07`, da `release/2.26`, tag **locale**) col piano notturno
[`docs/archive/2026-11-22-rc29-collaudo-utente-editor-simboli.md`](docs/archive/2026-11-22-rc29-collaudo-utente-editor-simboli.md),
tutti i blocchi dentro: **A** le correzioni del collaudo della rc.28 (avvisi raggruppati, foto e disegno che riempiono
il riquadro + «Riempi il riquadro», foto oltre il riquadro tagliata, simboli dopo il deploy, ruolo minimo per funzione,
anteprime della libreria aziendale, cambio password dopo il PIN); **B** l'utente corrente (`{{user.name}}`,
`{{user.username}}`, `{{user.role}}`, `{{user.last_login}}` nei testi, `user` negli script, nome dall'LDAP); **C** gruppi,
effetti come proprietà, foto ritagliata su una forma; **D** la colonna destra che segue la selezione; **E** l'editor in
una finestra sua; più **una correzione trovata stanotte**: una fiamma con l'ingresso spento non si disegna (decisione del
maintainer, 23-11), e il compilatore rifiuta una fiamma o un bagliore dentro una parte. Tutto riportato in `main` con
`cherry-pick -x`. Build `build_rc.sh --push`: 36 minuti. **Gateway del VPS sulla rc.29** (`02f6de07-amd64`, copia
`sws-gateway.container.prima-rc29`, `healthy`, `SWS_VERSION` 2.26.0-rc.29), **Tiny TY** `latest` = rc.29.

**La sessione si era fermata** alle 23:14 del 22-11 (limite delle 5 ore, poi il riavvio del PC) col blocco E finito ma
non committato e una guardia rossa (`check_i18n_ui` su `ponteSimboli.ts`, due parametri in italiano). Ripresa dalla
trascrizione. La scelta del blocco E diversa dal piano — **la finestra salva i simboli da sé**, con la sessione e il
blocco dell'IDE, chiedendogli la versione prima e dicendogli cosa ha scritto dopo — è approvata dal maintainer (23-11).
Provata nel browser su un runtime di prova (8661): apertura staccata col titolo «Simbolo Stufa», salvataggio dalla
finestra e poi dall'IDE senza conflitti di versione, «Riporta nell'IDE», «Finestra a parte», «Chiudi» (istantanee in
`tmp/editor-simboli-finestra/`).

**CasaDomotica sul VPS** (backup in `~/sws-vps/backup-prima-di-rc29/`, script `tmp/rc29/casadomotica/applica.py`):
- **il benvenuto nella cornice** «Benvenuto {{user.name}} — ultimo accesso {{user.last_login}}», al posto dell'hostname
  rosso (scelta del maintainer: la pagina «Home» non esiste, `home_page_id` punta a una pagina cancellata);
- `tapparelle_tutte` col **ruolo minimo Viewer**;
- **la stufa** (`prj:stufa`) con la fiamma e il fumo come proprietà, la fiamma su `fiamma` che ora è un ingresso;
  messa nella pagina **Test-RC23** collegata a `heat_pump.switch`. Nota per la regola di CasaDomotica: in casa non c'è
  una stufa vera, c'è la pompa di calore — la fiamma qui è una dimostrazione su un dato vero, non un impianto.
- **Manca il deploy sul TC620**, che si fa dall'IDE del cloud (non c'è un modo da riga di comando).

**Il collaudo, cosa guardare** (per `/test-changes`, sulla rc.29):
1. l'aggiornamento del TC620: gli avvisi della 2.26.0 una volta sola, non uno per rc;
2. l'editor dei simboli: si apre in una finestra sua; salvando, la pagina aperta nell'IDE si aggiorna; «Riporta
   nell'IDE» / «Finestra a parte»; la colonna destra che segue la selezione; gruppi (Ctrl+G), effetti come proprietà
   (bagliore, fiamma, fumo, bollicine) visibili in «Prova»; foto ritagliata su una forma; «Riempi il riquadro»;
3. la stufa di CasaDomotica nella pagina Test-RC23: fiamma e fumo con la pompa di calore accesa, niente fiamma da spenta;
4. il benvenuto nella cornice, con un utente locale e da anonimo; il PIN e il cambio password senza la password attuale;
5. «Chiudi tutto» delle tapparelle da Viewer;
6. **test 10, l'LDAP** (`ldap.soligo.net`): la configurazione la mette il maintainer, è il test; il nome visualizzato
   arriva da `displayName`/`givenName`;
7. la libreria aziendale con le anteprime; i simboli che si aggiornano dopo un deploy.

**Push**: fatti col via del maintainer («Fai il push e aggiorna il pannello»): `release/2.26`, `main`, il tag
`2.26.0-rc.29`. **TC620 sulla rc.29** con `ricarica.sh --canale rc`: «Aggiorna ora» vuole l'accesso Admin al pannello,
quindi è stata una **reinstallazione** — nessuna istantanea dei dati, «Torna alla rc.28» non ha niente a cui tornare.
Servizio `active`, `/health` ok. Il deploy di CasaDomotica sul TC620 (benvenuto, stufa, ruolo) si fa dall'IDE del cloud.
Il piano notturno resta vivo («verifica») fino al collaudo, poi va in archivio.

**Chiusura (`/finalizza-giornata`, 23-11 mattina)**: i controlli della CI erano rossi su `main` da giorni, non per il
lavoro di stanotte soltanto — `cargo fmt` (31 file), clippy (7 errori), `cargo audit` (tokio e url). Corretti sul ramo
`chore/ci-lint`, entrati in `main` come due commit (`40e4fa59` solo formattazione, `df33352d` clippy e audit), ramo
eliminato. **Da fare prima della release 2.26.0**: riportare in `release/2.26` almeno gli aggiornamenti di tokio e url
(`df33352d`; la formattazione è facoltativa ma evita conflitti nei riporti successivi).

## Prima — la 2.26.0-rc.28 da collaudare (2026-11-22 sera, `ufficio`)

**rc.28** (`2976b407`, da `release/2.26`, tag e ramo **pushati**): le anomalie piccole del collaudo della rc.23 che
erano rimaste fuori dalla rc.27 (il maintainer: «se ci sono piccole attività di cui eri a conoscenza, prima di fare
la rc, non potevi implementarle?» — regola in memoria: una rc raccoglie le correzioni note). Modbus: la sessione che
cade conta come giro di tolleranza, i messaggi «incerti per N giri, poi Bad», la ripresa con la durata vera; il
registro più quieto (chiusure normali a debug, il relay una volta al minuto, i log del pannello nell'IDE che aspettano
il pannello che si aggiorna); il rifiuto del parametro `state` tradotto; l'IA nel cloud con dieci minuti e «non ha
finito in tempo». Build: 36 minuti. **Gateway del VPS e CasaDomotica sulla rc.28**, Tiny TY `latest` = rc.28.
Riportata in `main`.

**Il collaudo di stasera, sulla rc.28**: l'editor dei simboli con la stufa (tela, strato di destinazione, colonne);
Modbus sulla Solarman (alla caduta della sessione, ogni ~30 min, valori incerti e non Bad; il messaggio di ripresa);
i log durante un aggiornamento del pannello; il parametro `state` in una funzione; Kimi, se lo si riprova (il registro
dice il perché di un fallimento). **Resta fuori**: lo streaming del disegno con l'IA (lavoro vero), la causa del
«nessun testo» di Kimi (dal registro, al prossimo fallimento).

## Prima — la 2.26.0-rc.27 pubblicata; dev, rc e release in funzione (2026-11-22 pomeriggio, `ufficio`)

**Fatto oggi, nell'ordine**:
- **Piano dev, rc e release**, parti 0-2 ([piano](docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md)):
  `release/2.26` per le correzioni della 2.26.0, `main` a `2.27.0-dev.0`; la versione nel file `VERSION`, letta dal
  runtime da `SWS_VERSION`; `build_dev.sh` (profilo leggero: una dev che non tocca il Rust in 1 min, una modifica a
  `sws-web` in 1 min 20 s) e `build_rc.sh` (tre gambe in parallelo). Resta la parte 3, il portale di sviluppo.
- **rc.27** (`f863349f`, da `release/2.26`, tag **locale**): le correzioni dell'editor dei simboli (la tela che disegna
  sempre, un simbolo di sole foto valido, lo strato di destinazione, le colonne ridimensionabili, il perché di Kimi
  muto, il lanciatore Linux generico in bash). **38 minuti** per arm64, amd64 e Tiny TY in parallelo (la rc.25, in
  fila, ~75). Riportata in `main` (`65d3bd6b`). **Gateway del VPS e CasaDomotica sulla rc.27**, Tiny TY `latest` =
  rc.27. Da collaudare: l'editor dei simboli col caso della stufa (istantanee in `tmp/editor-simboli-rc27/`).
- **Disco di `ufficio`**: era al 99 % per `sws-runtime/target` (228 GB di copie vecchie): tolti `deps` vecchi e
  incremental, ~200 GB liberi.
- **Semi nuovi**: [chi risponde nell'IA e gli scopi nell'account](docs/plans/semi/2026-11-22-ia-scelta-visibile-e-scopi-account.md),
  [il modello di business](docs/plans/semi/2026-11-22-modello-di-business.md).

**Push**: fatti col via del maintainer (`main`, `release/2.26`, i tag rc.27 e rc.28).

**Kimi**: la correzione dice il perché, non lo risolve. Al prossimo disegno che fallisce, il registro del container
(`symbol drawing: no answer`, `AI answer without text`) dice `stop_reason` e i blocchi.

## Prima — la 2.26.0-rc.26 pubblicata; dev, rc e release (2026-11-22 mattina, `ufficio`)

**Fatto**: il ramo `feat/symbol-editor-panels` squashato in `main` (`7f7a60c9`, alberi controllati, ramo eliminato)
dopo l'«Ok» del maintainer alle istantanee; `chore(rc): 2.26.0-rc.26` (`c3180ab9`); **pushati** `main` e i tag
`2.26.0-rc.25` e `2.26.0-rc.26` («Fai il push»). Immagini `2.26.0-rc.26-*`, `c3180ab9-*`, `rc-*` su ghcr; **gateway del
VPS su `c3180ab9-amd64`**, ripiego la rc.25; **Tiny TY** `latest` = rc.26. La build: 60 minuti in tutto (08:19-09:19),
col pacchetto del Tiny TY lanciato in parallelo alle immagini (prima misura del parallelo, nel piano).

**Il cambio di prassi deciso oggi dal maintainer**: le rc servono solo a finalizzare una release (correzioni e
prestazioni); il lavoro nuovo esce come **dev** con un profilo Rust leggero. La **2.26.0 entra in stabilizzazione**:
correzioni su un ramo `release/2.26`, lavoro nuovo in `main` come 2.27.0-dev. Il piano che lo mette in pratica (build
dev e rc, versione letta da fuori del binario, portale di sviluppo `dev.sws.soligo.net`) è
[`docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md`](docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md),
approvato («Partiamo»): il seme della build veloce è diventato quel piano. **Parte 0 fatta** (`a8e6c3e3`): `release/2.26` (locale)
per le correzioni della 2.26.0 (rc.27…), `main` a `2.27.0-dev.0`; le regole nuove in `CLAUDE.md` e in HOWTO §19. Le
anomalie aperte del collaudo (Kimi, Modbus, log, 422) sono correzioni: si fanno su `fix/…` da `release/2.26`. «Dividere `sws-web`» è nel seme di
riorganizzazione del codice.

**Anomalie nuove dell'editor dei simboli (22-11-2026, il maintainer nell'IDE del cloud sulla rc.26)**: **corrette** sul
ramo `fix/symbol-editor-rc27` da `release/2.26` (istantanee in `tmp/editor-simboli-rc27/`), in attesa del via per la
rc.27. Per Kimi la correzione dice il perché, non lo risolve: la prossima volta il registro mostra `stop_reason`.
1. **«Genera foto» genera la foto ma la tela resta vuota.** La tela disegna solo l'ultimo SVG che compila
   (`SymbolEditor.tsx`, `compiled.svg`); il compilatore rifiuta un simbolo senza forme nel corpo (`simboli_prj.rs`,
   «manca lo strato body»); «Genera foto» mette la foto in uno strato fisso sotto il disegno. Nel simbolo nuovo
   «Stufa» il corpo è vuoto, nessuna compilazione è mai riuscita, e la tela resta vuota anche per rettangolo ed
   ellisse. **Decisione del maintainer**: la tela si disegna sempre, anche quando il simbolo non si può ancora salvare
   (l'errore resta in basso), **e** un simbolo fatto solo di foto è salvabile (il corpo serve solo se c'è da ricolorare).
2. **Non si riesce a mettere forme nel corpo**: dopo la foto lo strato aperto resta «Fisso 1» e le forme nuove
   (rettangolo #3, ellisse #4) finiscono lì; scegliere il corpo come strato di destinazione non riesce.
3. **Le colonne hanno larghezza fissa e tagliano i testi** (strati a 220 px dal 22-11: «Photo ai-photo-06b279d00…»,
   «Body (state c…»), e forse gli strumenti: vanno ridimensionabili come i pannelli dell'IDE.
4. Trovato per strada: `deploy/generic-linux/sws-runtime-launch.sh` è `sh` ma usa un array di bash (con dash non parte).
5. **Kimi non disegna ancora** (anomalia 8 del collaudo, forma nuova): nella scheda IA dell'editor dei simboli la
   richiesta riformulata parte, e la risposta è «The model did not answer: nessun testo nella risposta di kimi».

## Prima — la 2.26.0-rc.25 sul VPS, i menù dell'editor dei simboli da guardare (2026-11-22 notte, `ufficio`)

**Il collaudo della rc.23 col maintainer (21-11, sera)**, `/test-changes` sul TC620: test 1-4 passati (registro
dell'aggiornamento, lock, sorgenti e tolleranza, sandbox), il test 5 (foto) fermato dalle anomalie. Le anomalie sono
in `tmp/test-changes/2026-11-21/anomalie.md` (8 voci); il monitoraggio dell'inverter di 2 h 27 min nello stesso posto.
**Da registrare** in `docs/COLLAUDI_IN_SOSPESO.md` a fine collaudo (non ancora fatto).

**Corrette e pubblicate** (squash in `main`, alberi controllati, rami eliminati):
- **rc.24** (`32e372fb`, tag e `main` **pushati** col via del maintainer): maniglie degli angoli collegate al
  contrario, simbolo nuovo che chiede nome e misura e parte vuoto, «Genera foto» con `gpt-image-2` (anomalie 4-6).
- **rc.25** (`e4167f8f`, tag **locale**: il push aspetta il via, `check_release_coerente` resta rosso fino ad allora):
  il clic sul disegno vecchio dopo aver cancellato l'ultima forma faceva crollare l'IDE (pagina vuota); in più una
  rete di sicurezza attorno all'editor dei simboli. Immagini `2.26.0-rc.25-*`, `e4167f8f-*`, `rc-*` su ghcr;
  **gateway del VPS su `e4167f8f-amd64`** (la rc.24 non ci è mai passata), ripiego la rc.23; **Tiny TY** `latest` =
  rc.25.

**Aperto, da guardare al mattino**: ramo **`feat/symbol-editor-panels`** (`05e266cb`, non mergiato, niente build: è
lavoro d'interfaccia, si costruisce quando il risultato piace) — i pannelli dell'editor dei simboli nello stile
dell'IDE (anomalia 7): barre alla stessa altezza, sezioni richiudibili che ricordano lo stato, strati richiudibili.
Istantanee prima/dopo in `tmp/editor-simboli-menu/` (`prima-*.png`, `dopo-*.png`, script `vetrina.sh`).
Definition of done verde tranne la conferma del maintainer.

**Da fare dopo**: anomalia 8 (il disegno con l'IA si interrompe a 5 minuti con Kimi: streaming e messaggio di
scadenza), anomalie 2-3 di Modbus (la riconnessione come giro di tolleranza — **deciso dal maintainer** — e i testi
del registro), anomalia 1 (i log rumorosi durante l'aggiornamento); poi il resto del collaudo (test 5-14).

## ▶ Riprendere da qui — la 2.26.0-rc.23 pubblicata: i sedici rami in `main`, da collaudare (2026-11-22, `ufficio`)

**Fatto, su richiesta del maintainer («rc.23 vera», poi «fai pure il push»)**: i sedici rami squashati in `main` in
ordine (alberi controllati, rami eliminati), `chore(rc): 2.26.0-rc.23` (`3e9e1d6c`) col tag annotato, **pushati**
`main` e il tag. Immagini su ghcr: `2.26.0-rc.23-*`, `3e9e1d6c-*`, `rc-*` (arm64 e amd64), archivi in `dist/`.
**Gateway del VPS** su `3e9e1d6c-amd64`: healthy, `/health` ok, `check_gateway_immagine` verde; ripiego la rc.22
(`1d4d5e380`), tolta la `fe8c71338`. Il **TC620** lo aggiorna il maintainer dall'IDE («Aggiorna ora», canale rc).
Il collaudo: `docs/COLLAUDI_IN_SOSPESO.md`, sezione «Collaudo 2.26.0-rc.23» (28 voci), con `/test-changes`.
Per fare spazio alla build tolta la cache incrementale di cargo (`sws-runtime/target/debug/incremental`, 52 GB).

## Il lavoro dentro la rc.23 — sedici rami, il gruppo 2 tutto fatto (2026-11-22 notte, `ufficio`)

**Gruppo 2, sessione di plan fatta** (la sera del 21-11): quattro piani in `docs/plans/`, ordine deciso dal maintainer
**3 → 7 → P6 → 8** — [fase 3, le foto](docs/archive/2026-11-21-simboli-fase-3-foto.md),
[fase 7, la libreria aziendale](docs/archive/2026-11-21-simboli-fase-7-libreria-aziendale.md),
[P6, 2FA e LDAP](docs/archive/2026-11-21-p6-2fa-e-ldap.md), [fase 8, gli effetti](docs/archive/2026-11-21-simboli-fase-8-effetti.md).
9. `feat/symbol-photo` (annidato su `feat/project-lock`) — **le foto nei simboli**: un'operazione `image` nelle
   descrizioni `prj:` (foto di `images/`), sfondo o ritaglio dentro una parte viva, una foto per ogni voce di un
   segnale; web e pannello; «Foto…» nell'editor, «Genera foto» con l'IA, «Importa SVG» che tiene le foto, `.swsym`
   zip; il deploy si ferma verso un pannello che non le conosce.
10. `feat/symbol-library` — **la libreria aziendale dei simboli**: «In libreria» nell'editor, la famiglia «Libreria
    aziendale» nella galleria (un clic copia nel progetto), la barra «versioni più nuove» con «Aggiorna»; servita dal
    gateway nel cloud e dall'IDE in locale, solo ai membri dell'azienda.
11. `feat/2fa` — **l'autenticazione a due fattori degli account** IDE/cloud: TOTP con codici di recupero, finestra del
    codice per ogni strada d'accesso, menu 👤, obbligo per azienda o piattaforma dalla console, azzeramento.
12. `feat/ldap` — **gli utenti del pannello dal dominio** (LDAP / Active Directory): «Dominio (LDAP)» nella scheda
    Utenti, login del pannello col nome di dominio e il ruolo dal gruppo, utenti locali di riserva. Provato contro un
    OpenLDAP in `podman`.
13–16. `feat/symbol-fx-glow`, `-bubbles`, `-smoke`, `-flame` — **gli effetti dei simboli** (fase 8): bagliore delle
    forme di una parte, bollicine, fumo, fiamma, accesi dall'ingresso. Scelte del maintainer: animazioni native per
    motore (SMIL continuo nel browser, 16 fotogrammi sul pannello, formule condivise in `symbol_fx.rs`), il bagliore
    attorno alle forme. Le misure sul pannello: **TC620 di casa adesso, TY570 da lunedì 24-11** (il maintainer).
    Il gruppo 2 è finito: restano collaudo, squash in ordine e CasaDomotica.

**Il collaudo degli effetti, cosa guardare** (IDE su `feat/symbol-fx-flame`; pannello TC620, poi TY570):
- editor dei simboli → selezione → «Anima…» → famiglia «Effetti»: bagliore su una spia, bollicine in un serbatoio,
  fumo su un camino, fiamma in una caldaia; scheda Prova con «Anima»: si muovono, spenti spariscono;
- in pagina, legati a un tag booleano: nel browser con «Anteprima effetti» e nel viewer; sul pannello dopo il deploy;
- le misure sul pannello (SSH, chiedendo): `SWS_MISURA_SIMBOLI=1` per il tempo di preparazione,
  `SWS_TEMPI_LOG=1` e `VmRSS` con i quattro effetti accesi in una pagina; il budget `SWS_ANIM_BUDGET_KB` se servono
  meno fotogrammi; lo stesso lunedì sul TY570 — sono i primi numeri per il seme delle funzioni per prodotto.

**Il collaudo della 2FA, cosa guardare** (IDE locale su `feat/2fa`, poi nel cloud; un'app di autenticazione vera):
- menu 👤 → «Autenticazione a due fattori» → Attiva → QR con l'app → codice → i dieci codici di recupero;
- esci e rientra: password, poi la finestra del codice; un codice di recupero funziona una volta sola; la finestra
  «Sessione scaduta» e il PIN per posta chiedono il codice anche loro;
- console → Aziende → «Richiedi l'autenticazione a due fattori» → un membro senza viene disconnesso, e al login deve
  attivarla (QR, codice, codici) prima di entrare; non la può spegnere dal profilo;
- console → Persone → «Azzera» per chi ha perso il telefono → rientra con la sola password;
- cinque codici sbagliati → «troppi tentativi»; nel registro `auth.second_factor_failed` e `auth.login_blocked`.

**Il collaudo di LDAP, cosa guardare** (serve un server vero raggiungibile dal pannello; per una prova in casa
`podman run --rm -p 127.0.0.1:13389:389 -e LDAP_DOMAIN=example.org -e LDAP_ADMIN_PASSWORD=adminpw
docker.io/osixia/openldap:1.5.0` più un utente e un gruppo, come nel test `a_real_directory`):
- Configurazione → Utenti → «Collega un dominio…» → server, account di servizio, base, un gruppo → «Prova» (anche con
  un utente: dice il ruolo) → Salva; `secrets.yaml` ha la password, `project.yaml` no;
- deploy sul pannello → login dal viewer e dal pannello LVGL con l'utente di dominio: entra col ruolo del gruppo e
  con le sue zone; con la password sbagliata no; un nome che è anche utente locale entra solo con la password locale;
- server spento: l'Admin locale entra, nel registro `auth.ldap_unreachable`;
- da verificare alla prossima rc: la build per ARM/Yocto con `ldap3` (Rust puro, rustls con ring).

**Il collaudo della fase 7, cosa guardare** (IDE locale su `feat/symbol-library`, poi nel cloud con due utenti):
- editor dei simboli → «In libreria» → la famiglia «Libreria aziendale» lo mostra; in un altro progetto un clic lo
  copia (con le foto) e lo mette in pagina;
- modificarlo e rimetterlo in libreria dal primo progetto → aprendo il secondo, la barra «versioni più nuove di 1
  simbolo» → «Aggiorna»: l'oggetto in pagina cambia aspetto e resta legato al suo tag;
- una variante di una pompa di SWS in libreria → in un progetto che ne ha già un'altra, la domanda «sostituirla?»;
- nel cloud: un membro di un'altra azienda non vede la libreria; due membri della stessa la condividono;
- ✕ su un elemento: lo toglie dalla libreria, le copie nei progetti restano.

**Il collaudo della fase 3, cosa guardare** (IDE da `start_editor_develop.sh` su `feat/symbol-photo`; TC620 di casa):
- editor dei simboli, simbolo nuovo → «Foto…» → una foto del progetto: va sotto a tutto, alle proporzioni giuste;
  spostarla, ridimensionarla, opacità 0,5; con una forma selezionata dentro una parte rotore, «Foto…» la mette nella
  parte → nella scheda Prova gira con lei;
- una parte «colore» (segnale) con due voci e una foto ciascuna (per esempio valvola aperta / chiusa): in Prova la foto
  cambia col valore; in pagina, legata a un tag, idem; sul TC620 dopo il deploy, idem;
- «Genera foto» nella scheda IA (serve un modello per «Sfondi»): con OpenAI sfondo trasparente, con FLUX grigio; la foto
  compare fra le immagini del progetto;
- «Importa SVG» di un file con un `<image href="data:…">` dentro: la foto arriva; «Esporta» di un simbolo con foto →
  `.swsym` zip → importato in un altro progetto: le foto ci sono, con nomi `sym-…`;
- Risorse → Immagini: una foto usata da un simbolo dice «nel simbolo «…»»; rinominarla → il simbolo la segue;
  cancellarla → il validatore avvisa;
- deploy verso un pannello con la rc.22 (che non conosce le foto): il deploy si ferma col messaggio, senza mandare
  niente. Sul TC620 aggiornato, la misura di memoria con `SWS_MISURA_SIMBOLI=1` (SSH solo chiedendo).

**Niente è in `main`.** Otto rami, uno sull'altro, **non pushati**: i quattro del 20-11 qui sotto, poi i quattro del
«gruppo 1» (i difetti che possono far perdere lavoro), scelti dal maintainer la sera del 21-11 con una sessione di
plan breve ([piano](docs/archive/2026-11-21-lock-salva-come-sorgenti-sandbox.md)). Si squashano in ordine dopo il
collaudo. Il gruppo 1, dal basso:
5. `fix/sandbox-small` — negli script le costanti di primo livello si vedono nei `def`, `f(*a, **k)` va sul
   pannello, il `print` di un giro fallito arriva nel registro, un parametro non può coprire `state`/`tags`/`_…`;
6. `feat/source-enabled` — «Attiva» su ogni sorgente (spenta: tag Bad, `.disponibile` falso); «Giri di tolleranza»
   su Modbus TCP e RTU (una risposta persa lascia l'ultimo valore, incerto);
7. `feat/save-as-git` — «Salva come…» su un repository chiede: ramo nuovo, repository nuovo o nessuno;
8. `feat/project-lock` — **il lock del progetto**: una scheda alla volta scrive; la seconda vede chi e da quando e
   sceglie sola lettura / «Prendi il controllo» / Annulla; battito ogni 15 s, libero dopo un minuto; il server
   risponde 423 alle scritture di una scheda senza lock.

Poi il **gruppo 2** (deciso dal maintainer: «partiamo dal gruppo 1, poi una volta fatto passiamo al 2»): vedi sopra.

I quattro del 20-11, dal basso:
1. `fix/symbol-editor-close-dialog` — chiudere l'editor dei simboli con modifiche non salvate: Annulla | Esci senza
   salvare | Salva e chiudi (con errori nel simbolo, niente «Salva»);
2. `chore/novita-no-limit-in-rc` — **regola nuova**: finché la versione è una `-rc` nessun limite di voci in
   `NOVITA.yaml`, la sintesi si fa insieme prima della release ufficiale (`check_novita.sh` torna rossa lì). Recuperate
   dodici voci tolte o mai scritte: il blocco 2.26.0 è a 30 voci;
3. `feat/device-per-project` — ogni progetto ricorda il suo pannello (`last_device` in `project.yaml`, senza password);
   aprire o chiudere un progetto chiude il collegamento (IDE locale); all'apertura «Ricollegarsi a …?»;
4. `feat/ai-fields` — la scintilla IA accanto all'espressione λ dei tag e al «Formato» degli oggetti, scopo nuovo
   «IA sui campi». Condizioni d'allarme, animazioni e codice Python in un seme.

Piani: [dispositivo per progetto](docs/archive/2026-11-20-dispositivo-ricordato-per-progetto.md) e
[IA sui campi](docs/archive/2026-11-20-ia-sui-campi.md), decisi col maintainer la sera del 20-11. Definition of done
verde su ogni ramo tranne la conferma del maintainer.

**Il collaudo, cosa guardare** (IDE da `start_editor_develop.sh` sul ramo in cima, `feat/ai-fields`; TC620 di casa):
- editor dei simboli: modifica, «Chiudi» → Annulla (resta); «Salva e chiudi»; Esc → «Esci senza salvare»;
- progetto A → Connessione al TC620 → chiudi → apri B: scollegato, scheda Connessione vuota (o col pannello di B) →
  riapri A: «Ricollegarsi a …?» → Sì. Deploy di B sul pannello di A: la conferma «sostituisce progetti»;
- IA sui campi: un tag calcolato, λ → scintilla → «la RAM in MB con due decimali»: la domanda kB/KiB, poi espressione,
  unità, decimali come prima → dopo, «Applica», Salva. Lo stesso col campo «Formato» di un testo legato a un tag. Con
  Ollama in Configurazione → IA → «IA sui campi»;
- rileggere le dodici voci recuperate di `NOVITA.yaml` 2.26.0;
- **gruppo 1** (stesso IDE, ramo in cima `feat/project-lock`):
  - lock: due schede (o due browser) sullo stesso progetto → la seconda vede «aperto da … da N minuti» → sola
    lettura: barra in alto, Salva non salva → «Prendi il controllo» → la prima scheda, entro 15 s, avvisa e passa in
    sola lettura. Chiudere la scheda che lo tiene: dopo un minuto il progetto è libero. Una ricarica della stessa
    scheda non si vede come «un'altra scheda». Anche nel cloud, due browser su CasaDomotica;
  - «Salva come…» su un progetto con repository: la domanda; «ramo nuovo» → scheda Git sul ramo, Push che lo
    pubblica; «repository nuovo» → nessun remoto; «nessuno» → niente scheda Git;
  - sorgenti: «Attiva» tolto su una sorgente → «spenta» in testata, tag Bad, `<id>.disponibile` falso; riattivata
    riparte. Modbus con «Giri di tolleranza» 3: staccando il dispositivo i tag restano col valore, incerti, per tre
    giri, poi Bad;
  - script: una costante in cima usata in un `def`; `f(*lista)`; un `print` prima di un errore nel registro; un
    parametro chiamato `state` rifiutato al salvataggio.

**Rimandato, col maintainer**: il bug «Later» al cambio password (seme
`docs/archive/2026-11-15-cambio-password-later-errore.md`). Nell'IDE il codice non lo spiega (con la vecchia
password vuota l'invio è disabilitato, «Più tardi» non legge i campi): va riprodotto sul TC620 con un utente che deve
cambiare la password, cioè toccando gli utenti del pannello — non fatto di notte senza di lui.

**Dopo il merge**: CasaDomotica (regola di `CLAUDE.md`): un tag con l'espressione scritta con la scintilla; il
`last_device` arriva da solo al primo collegamento; «Giri di tolleranza» 3 sulla sorgente Solarman dell'inverter. Il
lock e «Salva come…» non hanno un posto nell'impianto: sono funzioni dell'IDE. Fase 3: un simbolo con foto in una
pagina (la caldaia fotografata, con la fiamma come foto per stato). Effetti: la fiamma nella caldaia legata al
bruciatore acceso, il fumo sul camino, il bagliore sulla spia della pompa di calore.

## Sessione precedente — la rc.22 costruita e nel cloud; elitedesk pronta come seconda macchina di lavoro (2026-11-20 sera, theobroma)

Il maintainer: «facciamo una nuova RC di tutto», poi «sì» a registrare il collaudo, archiviare i piani, le due
correzioni piccole e la rc.22.
- **elitedesk** (`ut1@192.168.0.202`), la macchina parallela a theobroma sulla stessa rete: più disco, processore
  libero dalla build Yocto. Clonata da GitHub in `~/sws`, con la sola chiave `id_ed25519_soligonet_sws` (GitHub e
  VPS; `85a4e507a` la riga in `docs/TEST_SETUPS.md`, `865eed64f` la chiave nel README del VPS). `tmp/` copiata dal
  maintainer (28 158 file, come qui). Verificata per intero: `cargo check`, `pnpm build`, `check_static` 58/58,
  `cargo test` 2102 passati, `vitest` 2838 passati. **Al primo avvio lì, `./scripts/session_start.sh`**: il clone è
  di prima di questi ultimi commit. Non ancora provato un `git push` da elitedesk con quella chiave.
- **Su `main`** (nessun ramo aperto):
  - `d6645b0c5` il collaudo del 20-11 registrato (8 su 8); `1db1ca3e7` **dodici piani archiviati** (i rami del 19-20-11,
    galleria, setpoint, navigatore, CRA 1-3); `533027045` **CRA e manuale parcheggiati**: «prima di questi è il caso
    di completare le funzioni» (stato nuovo «parcheggiato» nell'indice dei piani);
  - `5d363c43a` gli **sfondi alla misura della pagina** (intervista, gemella per il progetto girato) e **«Assistente
    IA» nella barra**; `666402fbc` la **selezione sul bordo vero** e lo **schermo LVGL che non scorre** (la riga grigia
    in fondo alla pagina del TY570: l'orologio della cornice usciva di 2 px). Squash come differenza dal ramo, ognuno
    uguale al suo ramo più i commit di documenti di `main`; rami eliminati;
  - `1d4d5e380` `chore(rc): 2.26.0-rc.22`, col **tag annotato** `2.26.0-rc.22`. NOVITA 2.26.0 piena a 15: tre voci
    nuove (editor dei simboli, libreria immagini, assistente), alcune di prima unite e accorciate: **da rivedere al
    collaudo**;
  - `5bdff8ebb` due semi: la **3D viva nel viewer web** per i dispositivi grossi, e l'elenco di cosa manca all'editor
    di planimetrie (nel seme del 12-11);
  - `824a8bad5` il gateway sull'immagine nuova.
- **Immagini** arm64 e amd64 su ghcr: `2.26.0-rc.22-*`, `1d4d5e380-*`, `rc-*` (digest controllati), archivi in
  `/home/ut1/sws-build-rc16/dist/`. Costruite dal worktree pulito `sws-build-rc16` sul commit della rc.
- **Gateway del VPS** su `1d4d5e380-amd64`: healthy, `/health` ok, `check_gateway_immagine` verde; ripiego la rc.21.
- **Pacchetto del Tiny TY** pubblicato: `latest.txt` = rc.22, sha256 `8c3d0813…` uguale a quello costruito (33 MB).
- **IDE 8460** ricompilato da `main`. Gli IDE 8462 e 8464 girano dal worktree `sws-nav-links` (staccato), col codice
  degli sfondi ma senza le due correzioni.
- Il riepilogo finale di `build_containers_all.sh` dice «Nessun archivio della  in dist/»: la variabile della
  versione è vuota in quel passo, gli archivi ci sono. Solo estetico.
- **Prossimo**: il collaudo della rc.22 (sul pannello: animazioni, tastiera, setpoint, riga grigia sparita; nel cloud:
  sfondi con l'intervista, la chat che chiede, l'editor dei simboli), poi CasaDomotica con le funzioni nuove.
  Annotato: «Salva e chiudi / Esci senza salvare / Annulla» alla chiusura dell'editor dei simboli. Le funzioni prima
  di CRA e manuale.

## Sessione precedente — i nove rami annidati in `main` (2026-11-20, theobroma)

Su richiesta del maintainer («intanto fai lo squash di tutto su main») la catena è in `main`, un commit per ramo, in
ordine: `88a8eea6e` grigio e fade sugli strati dei simboli (LVGL) → `656897b8d` tastiera a 5 righe → `ad07364ae`
animazioni dei simboli 2a-2d → `1555c4117` libreria immagini → `dcc2f0cad` assistente IA nell'editor dei simboli →
`7b8e7acc0` importa SVG e file `.swsym` → `f91f492be` schema JSON per il modello locale → `aaae3d8cf` anomalie del
collaudo del 20-11 (valore fisso, libreria che si chiudeva, «Nuovo strato fisso», ▲▼ sugli strati, cerchi
nell'import) → `00f6c4cb1` l'intervista prima di lavorare (scheda IA e chat) e la chat formattata.
- Applicati come differenza dal genitore: per ognuno `git diff <ramo> <squash>` mostra solo i 12 file meta che `main`
  aveva già. Unico conflitto: una riga di `docs/plans/README.md`, tenute entrambe. I nove rami eliminati; nessuno era
  su origin. Il worktree `/home/ut1/sws-nav-links` è staccato su `77757d919` (lo usano ancora gli IDE 8462 e 8464).
- `check_static` 58/58 su `main`; il codice è lo stesso della punta della catena (vitest 2831, cargo test 2092,
  clippy, fmt, tsc, build verdi lì). IDE 8460 ricostruito da `main`.
- **Collaudo del 20-11 sull'IDE 8462: 8 test su 8 passati, nessuna anomalia aperta** (registrato in
  `COLLAUDI_IN_SOSPESO.md`): «Anima…», «Collegamenti ▸ Parti», la libreria immagini (caricare, trascinare,
  incollare), importa SVG, esporta e reimporta il simbolo, Invio nei campi, la scheda IA con l'intervista (con
  Opus); la tastiera a 5 righe sul TY570. Corretti lungo la strada: «Valore fisso» su un segnale, la libreria che si
  chiudeva selezionando il nome, Ctrl+Z dopo «Duplica»; aggiunti «Nuovo strato fisso», ▲ ▼ sugli strati, cerchi e
  rettangoli all'import. Restano aperte le prove sul pannello e l'intervista della chat.
- **Prossimo**: la rc.22 (`NOVITA.yaml` it/en, build, tag quando si costruisce). Annotato per dopo: «Salva e chiudi /
  Esci senza salvare / Annulla» alla chiusura dell'editor dei simboli. Poi CasaDomotica con le funzioni nuove.
- **Piano nuovo, in corso**: [sfondi alla misura della pagina](docs/archive/2026-11-20-sfondi-alla-misura-della-pagina.md)
  — gli sfondi generati sono sempre 1536×1024, e su una pagina verticale se ne vede circa il 40 %. Con l'intervista
  nella chat e il pulsante «Assistente IA» nella barra, sul ramo `feat/backgrounds-page-size`.

## Sessione precedente — importa SVG, file del simbolo e schema JSON per il modello locale fatti sul ramo; sette rami annidati da collaudare (2026-11-20, theobroma)

- **Settimo ramo, `feat/symbol-ai-schema`** (`101fef69f`, annidato su `feat/symbol-import`): il modello locale dei
  simboli risponde dentro uno schema JSON (`response_format: json_schema`), e Ollama non gli lascia scrivere JSON che
  non si legge. Con qwen3.5:9b le risposte leggibili passano da 0 su 8 a 8 su 8; dalla scheda IA i simboli validi da
  2 su 9 a 5 su 14. I disegni restano poveri: serve un modello più grande. Misure nel piano dell'assistente IA. Gli
  IDE 8462 e 8464 girano su questo ramo. Definition of done verde (cargo test 2088, clippy, fmt, check_static 58/58).
- **Seme nuovo dal maintainer**: [il dispositivo ricordato per progetto](docs/archive/2026-11-20-dispositivo-ricordato-per-progetto.md)
  — cambiando progetto nell'IDE locale il collegamento resta sul pannello di prima (rischio di deploy sbagliato).
  Chiesto come seme; per la regola del 09-11 è del tipo che passa davanti, decide il maintainer quando.

- **Il maintainer, partendo**: «fin che non torno puoi proseguire annidando il resto dello sviluppo?». Fatta la
  sessione 3 della fase 2 dell'editor dei simboli, sul ramo **`feat/symbol-import`** (`72f9662ce`), annidato su
  `feat/symbol-ai`. Piano: `docs/archive/2026-11-20-importa-svg-e-file-del-simbolo.md`, con in fondo **le sei decisioni
  prese senza il maintainer, da rivedere** (file JSON e non zip, mai variante, strato fermo o corpo, Ctrl+V,
  `evenodd` solo avviso, proporzioni dell'SVG).
  - «Importa SVG…» (anche trascinando il file o con Ctrl+V del codice): ogni forma diventa un'operazione del simbolo,
    coi suoi colori. Provato su 30 SVG veri (20 della libreria, 10 icone di sistema con sfumature, classi CSS,
    `<use>`): tutti compilati dal runtime, uguali a vista. Le tavole di confronto sono in `sws/tmp/svg-import/`
    (`grid.html`).
  - «Esporta» scarica `<slug>.swsym`; Strumenti ▸ Simboli ▸ «Importa un simbolo…» apre un `.swsym` o un `.svg` come
    simbolo nuovo. Provati nell'IDE 8464: import, Ctrl+V, esportazione e ritorno, copia/incolla con i tasti veri.
  - Corretto lungo la strada: Ctrl+Z dopo «Duplica» o un import bloccava l'editor. E, in un commit a parte
    (`bcbc2df29`), Invio nel nome di una bocca ora conferma: i campi dell'editor ricevono i tasti, la radice
    dell'editor li ferma prima della pagina. Nella scheda «IA» torna Ctrl+Invio.
  - Definition of done verde sul ramo: vitest 2820, cargo test, check_static 58/58, eslint, tsc, build.
- **Sette rami annidati nel worktree `/home/ut1/sws-nav-links`** (il settimo sopra), uno dentro l'altro, in quest'ordine:
  `fix/lvgl-stale-lib-layers` (`a73c76257`) → `fix/lvgl-keyboard-5-rows` (`83f5c0c8b`) → `feat/symbol-anim`
  (`e0efb9f4c`) → `feat/image-library` (`925e343f3`) → `feat/symbol-ai` (`924d04a39`) → **`feat/symbol-import`**
  (`72f9662ce`, poi `bcbc2df29`). Gli IDE 8462 e 8464 servono già l'editor di quest'ultimo (solo l'editor è cambiato).

### L'assistente IA nell'editor dei simboli (ramo `feat/symbol-ai`)

- **L'assistente IA nell'editor dei simboli** (piano `docs/archive/2026-11-19-assistente-ia-simboli.md`, fase 6 del piano
  di fondo anticipata): la scheda «IA» con «Modifica questo», «Disegna nuovo», «Aggiungi una foto»; la proposta accanto
  al disegno, «Accetta» (Ctrl+Z la toglie), «Scarta», il ritocco che parte dalla proposta; la rotta
  `POST /api/symbols/ai`; il cuore di `disegna_simbolo` comune alla chat (`ai/symbol_draw.rs`). Definition of done
  verde sul ramo (cargo test, vitest 2795, check_static 58/58, clippy, eslint, tsc, build).
- **Le prove col modello locale `qwen3.5:9b`**: il flusso va, i disegni quasi mai (2 proposte valide su 9, e brutte).
  Il 9b ragionando non rispondeva affatto: ora le domande secche ai modelli locali chiedono di non ragionare
  (`reasoning_effort: "none"`), e questo aggiusta anche la traduzione con un modello locale. Per disegnare davvero serve
  un modello più grande (27–32b in locale) o uno in cloud. Le misure stanno nel piano.
- **IDE di prova 8462 (del maintainer) e 8464 riavviati dal ramo `feat/symbol-ai`**: contengono anche la libreria
  immagini e le animazioni. Sull'8464 lo scopo «Disegno dei simboli» è sul modello locale; sull'8462 va impostato
  (Configurazione → IA → Fornitori e chiavi, modello locale `http://192.168.0.225:11434/v1`; poi Un modello per scopo).
- **Collaudo**: le sezioni «Importa SVG e il file del simbolo», «L'assistente IA nell'editor dei simboli», «La
  libreria immagini», «Le animazioni dei simboli» e «La tastiera a 5 righe e il grigio sui simboli» in
  `docs/COLLAUDI_IN_SOSPESO.md`. Le misure sul TY570 delle animazioni chiedono SSH.
- **Dopo il collaudo**: squash dei sette rami su `main`, in ordine; poi la rc.22. CasaDomotica: un pezzo animato, un
  simbolo importato da SVG e uno disegnato dall'IA (con un modello che sappia disegnare). Della fase 2 non resta
  niente: le fasi dopo (3 le foto, che decidono il formato `sym:`; 7 la libreria personale, con le domande sul cloud)
  vogliono prima una sessione di plan col maintainer.

## le animazioni dei simboli finite sul ramo (2a–2d); da collaudare, e le misure sul TY570 (2026-11-19 notte, theobroma)

- **Tre rami annidati nel worktree `/home/ut1/sws-nav-links`** (uno dentro l'altro):
  - `fix/lvgl-stale-lib-layers` (`a73c76257`): il grigio dei dati vecchi e il lampeggio sfumato sugli strati dei simboli
    del pannello;
  - `fix/lvgl-keyboard-5-rows` (`83f5c0c8b`): la tastiera a 5 righe. **Installata sul TY570**
    (`ty570-1ad-p1-06e990.local`, pacchetto di prova `tmp/wt-ty/dist/sws-2.26.0-rc.21-prova-tastiera-tiny-ty-armv7.tar.gz`,
    il pannello dice `2.26.0-rc.21 (83f5c0c8b)`): il maintainer non l'ha ancora provata;
  - `feat/symbol-anim`: le animazioni dei simboli, piano `docs/archive/2026-11-19-animazioni-dei-simboli.md`, **tutte e
    quattro le sessioni**: 2a formato e valutatore condiviso (`2ae3c17fa`), 2b web e «Collegamenti» con Tag | Valore
    fisso (`1818a63ec`), 2c pannello LVGL con l'opacità composta, il budget di pagina e la guardia
    `check_pezzi_lvgl.sh` (`e817a1eb4`), 2d editor con «Anima…», i parametri, la maniglia del movimento, «Prova» con
    «Anima» e l'avviso sui pezzi collegati (`e0efb9f4c`).
- **IDE di prova 8462 (del maintainer) e 8464 riavviati dal ramo** delle animazioni, con il runtime nuovo.
- **Collaudo**: le sezioni «Le animazioni dei simboli» e «La tastiera a 5 righe e il grigio sui simboli» in
  `docs/COLLAUDI_IN_SOSPESO.md`. Le **misure sul TY570** (quattro scenari del piano, SSH da chiedere) fissano il
  budget delle animazioni (ora 6 MB). CasaDomotica col primo pezzo animato al merge, col maintainer.
- **Dopo il collaudo**: squash dei tre rami su `main` (in ordine), poi la rc.22 per il WP630 e la fiera; poi la
  sessione 3 della fase 2 (importa SVG, esporta/importa il simbolo).
- **Da vedere un'altra volta**: sul TY570 in verticale il viewer ha mostrato la pagina molto in ritardo («forse era solo
  un ritardo di avvio»).

## Su `main` anche la sessione 1 della fase 2 dell'editor e il QR d'abbinamento; ora il plan della sessione 2 (2026-11-19, theobroma)

- **Squash su `main`, non pushati** (`main` avanti di 8 su origin):
  - `8b7bb6a30` l'editor dei simboli fase 1 (il ramo `feat/symbol-def` del maintainer);
  - `442261d72` i «Pulsanti in più» del navigatore (ingresso e uscita dei sotto-menù, per la demo della fiera);
  - `563e9a911` il setpoint LVGL come il web (scheda del tastierino sopra la pagina, conferma e min/max, `confirm_fill`);
  - `b13802d96` la galleria dei simboli solo dello stesso tipo; `e588e1e81` il piano della fase 2 dell'editor;
  - `e068ebd23` il QR della schermata d'abbinamento grande e sopra il testo, il codice su una riga (WP630 reinstallato);
  - `b99855ddf` **la sessione 1 della fase 2** dell'editor: bocche dei tubi esplicite (`explicit_ports`, strumento
    «Bocca», tubi agganciati, avvisi, validatore con le varianti), strumenti (zoom, riquadro, copia/incolla, griglia con
    aggancio dell'angolo, calamita anche sui punti, ruota/specchia, allinea, cerchio, polilinea, contorno, opacità,
    tratteggio, `d` a mano), strati nascosti/bloccati/**raggruppati**, vista esplosa che non taglia, scheda «Prova»,
    «+ Nuovo simbolo» in cima. Il maintainer l'ha provata nell'IDE durante la giornata: due giri di correzioni (vista
    esplosa tagliata e calamita; il salto all'indietro al rilascio), poi «ora funziona come mi aspettavo, prosegui».
- **Nessun ramo aperto.** Il ramo `feat/symbol-def` c'è ancora su origin (da togliere al push, col sì del maintainer).
  Il worktree `/home/ut1/sws-nav-links` è staccato su quel commit; gli IDE di prova **8462** (del maintainer) e **8464**
  (il mio, `prova@example.com`) girano da lì sulla copia della fiera in `tmp/fiera-prova/`; l'IDE **8460** è ricompilato
  da `main`.
- **Collaudi** ancora da fare sul pannello, con la rc.22: le sezioni del 19-11 in `docs/COLLAUDI_IN_SOSPESO.md` (le
  bocche coi tubi sul web e sul TY570, il navigatore, il setpoint LVGL, il QR sul WP630).
- **Prossimo**: la **sessione 2** della fase 2 (animazioni agganciate ai tag), che comincia con una sessione di plan
  approfondita; la rc.22 per il WP630 e la fiera. Da correggere: l'installatore del Tiny TY dice ancora che il PIN del
  MAC vale ovunque (dalla rc.21 vale solo dallo schermo).
- I pannelli: TC620 riabbinato dal maintainer il 18-11 sera? (da chiedere); TY570 sulla rc.21, token tolto il 19-11
  mattina, da abbinare dal cloud col codice; WP630 in reinstallazione da zero.

## ▶ Riprendere da qui — la rc.21 pubblicata e nel cloud: CRA sessioni 1-3 e l'IA a scelta del cliente (2026-11-18 sera, theobroma)

Il maintainer ha chiesto il rilascio delle tre sessioni CRA («procedi»), poi la chiusura della giornata
(`/finalizza-giornata`): `main` e il tag `2.26.0-rc.21` sono su origin. D5 è rispettata: il push è venuto dopo il
gateway corretto nel cloud. Il collaudo resta da fare.
- **Su `main`, pushati**:
  - `78ab8543a`, `ae47dd371`, `5bdaba816`: gli squash delle tre sessioni, ognuno con l'albero uguale al suo ramo (i
    conflitti erano solo dell'annidamento); rami eliminati. Nella sessione 3 c'è anche `lettre` 0.11.24: `cargo audit`
    era rosso per sei avvisi del 17-11;
  - `fe8c71338`, `chore(rc): 2.26.0-rc.21`, col tag annotato `2.26.0-rc.21`;
  - `d28c3080d`, `chore(vps)`: il gateway sull'immagine nuova.
- **Immagini** arm64 e amd64 su ghcr: `2.26.0-rc.21-*`, `fe8c71338-*`, `rc-*`. Pacchetto del Tiny TY pubblicato
  (`latest.txt` = rc.21, sha256 `aa6c7b40…` controllato scaricandolo). Manuale pubblico ripubblicato (capitoli 02, 09,
  10, 17, 18).
- **Gateway del VPS** su `fe8c71338-amd64`, col **segreto nuovo** (il vecchio in
  `gateway-config/segreto_gateway.vecchio-2026-11-18`) e `container_key`, e col **tetto di CPU** dei progetti
  (`user.slice`, 1,5 core). Copia di prima in `~/sws-vps/backup-prima-di-rc21-2026-11-18/`. Dettagli in
  `deploy/vps/STATO.md`. Immagini vecchie tolte, resta la rc.20 come ripiego.
- **Backup del database del TC620** fatto dal maintainer prima del gateway: `historian.db` di CasaDomotica, 1,3 GB, con
  `-wal` e `-shm`, in `~/backup-tc620-2026-11-18/` sul PC di casa.
- **`pubblica.sh` lasciava il manuale a 403** (i bind mount di `sws-manuale` tengono la cartella vecchia): ora riavvia
  il container e controlla tre pagine. Squash `50221c974` col sì del maintainer. Eliminato anche il ramo vecchio
  `fix/rc18-ritocchi`, in locale e su origin: nessun ramo di lavoro aperto.
- **IDE 8460** ricompilato sulla rc.21, brand Pixsys.
- **Il 19-11 mattina** il push di chiusura è stato rifiutato: `origin/main` aveva otto commit di documenti fatti a casa
  nella notte (i semi della riunione del 18-11, l'editor dei simboli, il collaudo da zero sul WP630; blocchi qui sotto).
  Unito con un **merge**, non un rebase: il tag `2.26.0-rc.21` era già salito e deve restare nella storia di `main`.
  Conflitti solo in `STATUS.md` e `docs/plans/README.md`, tenute tutte e due le parti; il piano del collaudo da zero
  rinumerato alla **rc.22** (scelta del maintainer).

**Da fare, nell'ordine**:
1. **TC620**: riabbinarlo (i comandi sono stati dati al maintainer: togliere `tunnel_nome` e `tunnel_token` da
   `/data/user/sws/config/abbinamento.json`, copia `.prima-riabbinamento-2026-11-18`, riavviare, «Abbina un
   pannello…» col codice). Poi aggiornarlo alla rc.21.
2. **WP630 e TY570**: decisione del maintainer del 18-11, si riabbinano con un **factory reset e un'installazione
   pulita** (il WP630 il 19-11, il TY570 quando torna). Per il WP630 è il piano del collaudo da zero, blocco qui sotto. Prova anche D16 e D18 da zero. Il file
   `segreto_gateway.vecchio-2026-11-18` sul VPS si cancella a riabbinamento finito.
3. **Collaudo** con `/test-changes`: le sezioni «CRA, sessione 1/2/3» e «L'IA a scelta del cliente» di
   `docs/COLLAUDI_IN_SOSPESO.md`.
4. Dopo il collaudo, l'archivio dei piani delle sessioni 2 e 3; poi la sessione 4 del CRA, quando la chiede il
   maintainer (`docs/plans/2026-11-17-cra-sessioni-e-decisioni.md`).

## ▶ Riprendere da qui — il collaudo da zero sul WP630, con l'editor dei simboli dentro (2026-11-19, ufficio → lavoro)

**Il prossimo passo è il piano [collaudo da zero sul WP630](docs/archive/2026-11-19-collaudo-da-zero-wp630.md)**, al
lavoro su `theobroma`: l'editor dei simboli dal ramo, poi squash e **rc.22** (la rc.21 è uscita il 18-11 sera, blocco sopra), factory reset del WP630, installazione,
abbinamento, deploy, IA nel cloud, il pannello come dispositivo. Il maintainer ha scelto il perimetro «tutto il
sospeso»; l'ordine e le esclusioni (il TC620, «Aggiorna ora», l'hardware che manca) sono nel piano.

**«Rust audit» della CI di `main` torna verde col merge del 19-11**: `lettre` 0.11.24 è arrivato su `main` con la
sessione 3 del CRA. Sul ramo c'è la stessa correzione (`c9690f53`), più un `cargo fmt` (`c60b2cf2`); provato con
`git merge-tree`, il ramo si unisce al `main` nuovo senza conflitti nel codice (solo CHANGELOG, STATUS e README).

**L'editor dei simboli, fase 1, è sul ramo `feat/symbol-def`** (pushato il 19-11 apposta per arrivare su `theobroma`,
non mergiato). Piano [l'editor dei simboli](docs/archive/2026-11-18-editor-dei-simboli.md), sessione di plan col
maintainer il 18-11 (decisioni 1-12: comportamento nel simbolo, varianti della libreria che la sostituiscono, «Salva
come…», foto ed SVG nelle fasi dopo). Definition of done verde tranne la conferma del maintainer: `cargo test`,
`pnpm build`, vitest, `check_static.sh` 57/57. Dettaglio nel CHANGELOG del ramo.

**Scelta di realizzazione da sapere**: invece del formato nuovo `sym:` del piano, la fase 1 **estende la descrizione dei
`prj:`** (campo `overrides`, colori `#rrggbb`): così web e LVGL disegnano subito le varianti con il codice che hanno,
parità compresa. Il formato `sym:` resta l'idea per foto e SVG importati (fasi 2-3) — da rivedere all'inizio della fase 2.

**Il collaudo dell'editor, cosa guardare** (IDE 8460 dal ramo, progetto di prova; il login lo fa il maintainer — la
notte del 19-11 la prova dal browser si è fermata lì):
- una pompa in pagina → «Modifica simbolo» → l'editor apre la variante; spostare/ridimensionare forme, cambiare colore,
  salvare: **tutte** le pompe del progetto cambiano, i tag collegati funzionano ancora; «Torna all'originale»;
- «Salva come…» da un oggetto: diventa il simbolo nuovo, le altre pompe restano;
- «+ Nuovo simbolo» in Strumenti ▸ Simboli ▸ progetto; Struttura → aggiungi ingresso «Rotazione», trascina il perno;
- dopo la rc.22, la stessa pagina sul WP630, web e LVGL: la variante si vede uguale.

**Primo giro del maintainer, 19-11 mattina su `ufficio`** (IDE 8460 dal ramo, progetto `~/sws_projects/test_20261119`):
- **passata**: la variante modificata e salvata aggiorna tutte e 3 le istanze in pagina;
- dal progetto risultano usati anche «Salva come…» (`centrifugal-pump-red`, `-green`) e «+ Nuovo simbolo» con un
  rotore (`new-symbol`): esiti non ancora detti dal maintainer, da chiedere;
- **anomalia, da correggere sul ramo**: «+ Nuovo simbolo» non si trova — sta in Strumenti ▸ Simboli ▸ «Del progetto»,
  ultima famiglia, chiusa di default. Proposto un pulsante più in vista (in testa al ramo Simboli o nella galleria del
  pannello proprietà, accanto a «Modifica simbolo»): da decidere col maintainer;
- **non un difetto dell'editor, ma da annotare**: «Anteprima effetti» non faceva girare `new-symbol` perché la rotazione
  è «da tag» su `rotazione`, tag senza sorgente (lo slider in modifica non scrive). Da riprovare con rotazione
  «Sempre». L'anteprima non dice perché un effetto non parte: possibile seme.

**Non fatto in fase 1, da sapere**: nessuna anteprima con valori simulati nell'editor (fase 4); un pannello con runtime
più vecchio ignora `overrides` e mostra il disegno originale (nessun avviso al deploy ancora); `NOVITA.yaml` senza voce
— il blocco 2.26.0 è pieno a 15, da decidere al merge quali due voci fondere. Il tracciato si sposta e si scala ma non
se ne modificano i nodi (fase 2).

## ▶ Gli appunti della riunione del 18-11-2026 (ufficio)

Quindici appunti del maintainer. **Sei sono finiti dentro semi che già c'erano** («non servono semi separati se esiste già
qualcosa di pertinente»): editor dei simboli → libreria dei simboli; report designer e riassunto IA → report con grafici;
debug degli script → sandbox degli script; creazione guidata utenti e regole password → permessi per istanza. **Nove semi
nuovi** `docs/plans/semi/2026-11-18-*.md`: analisi predittiva, esplora storico, ricette a fasi, schedulatore, viewer di trend,
protocollo Siemens cifrato, movimento su percorso con trigger, store and forward, SMTP nostro. Nessun codice.

## ▶ Il lavoro sul CRA, sessioni 1, 2 e 3 fatte e validate (2026-11-18, theobroma)

Il maintainer ha chiesto di procedere sulla parte CRA **una sessione alla volta**, con le decisioni prese in autonomia e
validate alla fine. Piano e registro delle decisioni: `docs/plans/2026-11-17-cra-sessioni-e-decisioni.md`. La misura del
17-11 è in `tmp/cra/` (non versionata, solo su theobroma).

- **Sessione 1 fatta**, ramo `docs/cra-1-true-statements`: frasi false corrette in `SECURITY.md`, README, manuale e
  commenti; `docs/sicurezza/LEGGIMI.md`, la bozza **interna** `docs/sicurezza/valutazione-rischio.md`, la guardia
  `check_security_docs.sh`.
- **Sessione 2 fatta**, ramo `fix/cra-2-cloud-isolation-sandbox`, **annidato** sul primo: ogni container del cloud ha
  un segreto suo, ricavato da una chiave nuova del gateway (D6, D10); il pannello di controllo solo sui dispositivi
  (D9); le espressioni dei tag nella sandbox, con un elenco fisso di funzioni e i controlli sui risultati enormi (D7);
  `safer_getattr` negli script (D8); tetti agli zip (D11). Due revisioni per sessione, tutte le correzioni fatte;
  il tetto di CPU dei container è rimandato alla sessione 3 (D12).
- **I due rami NON si pushano e non vanno su `main`** prima che il gateway nuovo sia nel cloud (D5): valutazione del
  rischio e piani descrivono la catena del cloud. Merge e rilascio insieme, poi le voci di collaudo delle due sessioni
  in `docs/COLLAUDI_IN_SOSPESO.md`.
- **D1-D12 validate dal maintainer il 18-11.** Le sue aggiunte, fatte lo stesso giorno: un esempio di f-string nel
  modello «Avviso Telegram» (D8); l'avviso quando un archivio fatto da SWS sfora i tetti (D11: export salvato con
  l'avviso, deploy fermato prima di partire); il segreto del gateway **si cambia al rilascio** e i tre pannelli del
  cloud si riabbinano (D10), con la procedura nel piano della sessione 2, «Il rilascio». Prima: il backup del database
  del TC620 di casa. Espressioni e script dei progetti del cloud misurati sul VPS: tutti a posto.
- **Sessione 3 fatta**, ramo `fix/cra-3-control-panel-access`, **annidato** sul secondo (piano
  `docs/archive/2026-11-18-cra-3-accesso-pannello-di-controllo.md`). Il maintainer ha rivisto le decisioni prima del
  codice: il PIN del MAC vale solo dallo schermo (D13); dallo schermo remoto il reset tiene il cloud (D14); il blocco
  dei PIN per origine, temporaneo, e nell'audit (D15); il codice di abbinamento solo a questa macchina (D16); il
  cambio password anche sul viewer, con la pagina nel viewer LVGL (D17); niente `admin`/`admin` nelle native (D18);
  l'utente dell'Editor di OpenPLC creato dall'installazione e mostrato nel pannello di controllo (D20). D19 e D21
  validate il 18-11: niente root da nessuna parte (Linux generico `sws`, Yocto `user`); nel cloud un core per
  progetto e 1,5 core per tutti i progetti insieme (drop-in del VPS da mettere al rilascio). Due revisioni (attacchi e regressioni), tutte
  le correzioni fatte: le più importanti sono una pagina di un altro sito nel browser del pannello trattata come rete,
  il tunnel come origine «cloud» per il reset, `admin`/`admin` che non si rimanda, gli installer nativi che uscivano
  prima del codice. Voci da provare: «CRA, sessione 3» in `docs/COLLAUDI_IN_SOSPESO.md`.
- **Rilasciate nella rc.21** il 18-11 sera: vedi il blocco qui sopra.
- **Per provare le espressioni con la sandbox su theobroma**: RestrictedPython non c'è nel Python di sistema; è in
  `tmp/pydeps`, e i test girano con `PYTHONPATH=/home/ut1/sws/tmp/pydeps cargo test -p sws-pyscript`.
## ▶ Riprendere da qui — l'IA a scelta del cliente, su `main` e validata col modello in casa (2026-11-17, theobroma)

Piano [l'IA a scelta del cliente](docs/archive/2026-11-17-ia-a-scelta-del-cliente.md), archiviato: su richiesta del
maintainer, «mistral è solo una opzione […] vorrei che il cliente avesse libertà di scelta su quale IA usare». Squash
merge su `main` e push il 17-11, ramo `feat/ai-free-choice` eliminato. Non è ancora in un'immagine.
- **un modello in casa** (fornitore `local`: Ollama, vLLM, LM Studio, llama.cpp), con la casella «vede le immagini» e
  il controllo del contesto prima di mandare; nel cloud solo indirizzi pubblici, e lì la spesa si conta come stima;
- **il fornitore preferito nell'account** (testo e immagini), che vale dove il progetto non ha scelto;
- **il listino dei prezzi** aggiornato ogni giorno da models.dev, modificabile solo dalla console della piattaforma
  (scheda Prezzi IA).

**Validato dal maintainer, in ufficio**, con Ollama sul suo PC (`http://192.168.0.225:11434/v1`, `qwen3.5:9b`):
l'assistente ha creato `OllamaTest` (generatore a rampa) con 8 tag dei bit e la pagina «Test» con 8 LED che contano in
binario. La prova ha fatto nascere sei correzioni (vedi CHANGELOG). La pagina è stata copiata a mano nel progetto
`tiny-ty` del cloud (copia di sicurezza `~/sws-vps/progetti/tiny-ty-prima-ollamatest-20261117-142254.tgz`) per
provarla sul TY570, che è abbinato al cloud. Il nuovo micro-seme
[prova comparata dei modelli](docs/plans/semi/2026-11-17-prova-comparata-dei-modelli.md) è per più avanti.

**Da fare, nell'ordine**:
1. ~~La CPU del TY570 all'87 %~~ **corretta lo stesso giorno** (piano archiviato
   `docs/archive/2026-11-17-tag-calcolati-cpu.md`): `sws-runtime` dal 65 % al 6 %. Sul TY570 gira un runtime rc.20 con
   la sola correzione, il binario di prima è `/opt/sws/bin/sws-runtime.prima-cpu-fix`; il viewer è ancora quello della
   rc.19. Alla prossima rc il pannello va aggiornato col pacchetto vero.
2. Le voci del cloud della sezione «L'IA a scelta del cliente» di `docs/COLLAUDI_IN_SOSPESO.md`, dopo il rilascio.
3. Visto una volta e non riprodotto: un `</think>` del ragionamento di qwen finito nel testo della chat.
4. Restano valide le voci del blocco qui sotto (collaudo della rc.20, TY570 e TC620 da aggiornare, chrony del TY).
5. Il ramo `fix/rc18-ritocchi`, già dentro `main`, aspetta il sì del maintainer per essere eliminato.

## ▶ Riprendere da qui — la rc.20 pubblicata: chiavi IA complete, stile sobrio, assistente secondo giro (2026-11-16 notte, theobroma)

**Rilascio 2.26.0-rc.20** (tag su `83ea9555`, pushato con `main`):
- immagini arm64 e amd64 su ghcr: `2.26.0-rc.20-*`, `83ea9555-*`, `rc-*`;
- gateway del VPS sull'immagine `83ea9555-amd64` (`52be7714`), sano; `check_gateway_immagine` verde;
- pacchetto del Tiny TY su `sws.soligo.net/download/tiny-ty/` (`latest.txt` = rc.20, sha256 `261147f4…` controllato
  scaricandolo). Su theobroma `~/.ssh/config` non ha l'host `sws-vps`: lanciato con
  `SWS_VPS_HOST=debian@37.187.181.142 ./scripts/publish_tiny_ty_package.sh`;
- manuale pubblico non ripubblicato: dalla rc.19 è cambiato solo il capitolo 13, che non è pubblico;
- vecchie immagini podman tolte (28 tag), storage a 9,4 GB.

**Cosa c'è dentro** (squash `cf5b371f`):
- **chiavi IA dell'account complete**: cinque fornitori (Anthropic, Kimi, Mistral, OpenAI, Black Forest Labs),
  «Prova la chiave», modello preferito in un menù a tendina alfabetico, anche negli Scopi del progetto;
- **stile sobrio, sessioni 2 e 3**: colori scritti a mano nel tema (guardia `check_colori_ide.sh`), icone a linea al
  posto delle emoji (`<Icona>`, 88 icone, 70 da Tabler);
- **assistente, secondo giro**: G2 la casa sulla sua pianta, G3 l'SVG libero con le bocche, G4 Mistral, G5 FLUX.2 e la
  scheda «Spesa». Provati solo con risposte finte;
- i quattro squash del TY570 del blocco qui sotto (tastiera, «Programma esterno», deploy degli utenti, reset che
  resta nel cloud).

G2–G5 e le sessioni 2-3 le hanno fatte agenti (Fable 5.2) in quattro rami paralleli, con due revisioni e le correzioni
per ramo; unite con `cherry-pick`. Tre difetti dell'unione, che git non vedeva, corretti (`scopi::FORNITORI` a cinque,
l'icona della scheda «Spesa», il fondo della pianta in chat). Informativa e condizioni d'uso nominano Mistral, OpenAI e
Black Forest Labs. Piani archiviati: stile sobrio, assistente secondo giro, chiavi IA dell'account.

**Da fare, nell'ordine**:
1. **Il collaudo**: `/test-changes` con le tre sezioni del 16-11 di `docs/COLLAUDI_IN_SOSPESO.md` (stile sobrio
   nell'IDE, chiavi dell'account nel cloud, prove dell'assistente) e quelle della rc.19. Nel cloud ora si provano anche
   le correzioni del deploy (utenti al primo deploy e solo quando cambiano).
2. **Una decisione**: Mistral predefinito nel cloud? (seme `docs/plans/semi/2026-11-16-assistente-residui-secondo-giro.md`).
3. Il TY570 e il TC620 non sono aggiornati alla rc.20.
4. Restano dal blocco qui sotto: l'orologio (`chronyd` di Pixsys) dopo che `sws-start` ferma `tyx_panelcontrol`; il
   ramo `fix/rc18-ritocchi` (locale e su origin, già in `main`) da eliminare con un sì.

## ▶ Riprendere da qui — TY570 con la SD nuova, deploy e pannello di controllo (2026-11-16, theobroma)

Quattro squash su `main` (`4d42673b`, `42201438`, `d2363acb`, `ac9928c7`), **collaudati dal maintainer sul TY570**,
non ancora in un'immagine né pushati:
- **LVGL**: un tocco, un tasto (la tastiera del Wi-Fi ripeteva i caratteri); niente righe `[Info]` di LVGL nel journal
  (`SWS_LVGL_LOG=info` per riaverle); Annulla/Collegati delle tastiere alla pressione, «Connessione a … in corso…».
- **Tiny TY**: `tyx_panelcontrol` resta e avvia SWS come «Programma esterno» (`/opt/sws/bin/sws-start`, che poi lo
  ferma); `install.sh` scrive il percorso in `startup.ini`. Note per Pixsys in `deploy/tiny-ty/ty570-1ad-p1.md` (16-17).
- **Deploy**: il primo verso un pannello senza utenti porta utenti e segreti da sé; dopo, «Sostituisci anche gli
  utenti» è accesa solo se sono cambiati (`users_sent`, `GET /api/remote/users-pending`).
- **Pannello di controllo**: «Eliminare solo il progetto, restando nel cloud» (`keep_cloud`); scheda ridisegnata.

**Da fare**: le correzioni del deploy si provano solo dal cloud, che è ancora sulla rc.19 → serve l'immagine (rc.20) e
il gateway aggiornato (chiedere). Misure CPU/RAM del TY570 in `tmp/misure-ty/` (solo theobroma). L'orologio con il
`chronyd` di Pixsys dopo che `sws-start` ferma `tyx_panelcontrol` è da guardare. Il ramo `fix/rc18-ritocchi` (locale e
su origin) è già dentro `main` (`c62c7279`): eliminarlo, con un sì. Il worktree `tmp/wt-ty` serve alle build del TY.

## ▶ Riprendere da qui — rc.19: il Tiny TY, la rotazione, le chiavi IA nell'account (2026-11-15)

Giornata sul TY570 (casa) con il maintainer che provava un test alla volta. Tutto in `main` con un commit solo, rc.19.

**Cosa c'è, per chi apre l'IDE o il pannello:**
- **Pannello di controllo** (web e LVGL): angoli che riavviano o aprono il pannello (quattro angoli, tempo e lato
  regolabili, anello rosso o verde, riquadro d'anteprima, un secondo di attesa prima di contare), «Capovolto di 180°», Informazioni
  (SWS, progetto con data e spazio, sistema, stato) e diagnostica su chiavetta o scaricabile, server NTP a mano con tastiera,
  deriva dell'orologio, elimina progetto e abbinamento (con il PIN di nuovo), disposizione per schermi stretti, un collegamento
  Wi-Fi senza IPv4 mostra l'IPv6. Le sezioni più alte dello schermo scorrono.
- **Rotazione**: orientamento orizzontale/verticale del progetto (Impostazioni progetto), il viewer LVGL gira disegno, tocco, angoli e
  immagine di avvio; sui TC/WP la rotazione di PixsysOS (1 = 90° orari, riavvia il pannello una volta).
- **Progetto**: il pannello si apre dal gesto e dal pulsante (due caselle, il vecchio `enabled` resta il master); l'angolo che
  riavvia si può vietare; «Container» non si disegna nel cloud.
- **Chiavi IA nell'account** (cloud): menu 👤 → «Le mie chiavi IA»; vale dove il progetto non ha la sua. Cifrate in `identita.db`,
  chiave-madre `chiave_segreti` fuori dal backup. HOWTO 32.
- **Pacchetto del Tiny TY dal sito**: `sws.soligo.net/download/tiny-ty/latest.tar.gz`, con la guida «Installa su dispositivo» che
  apre con la scelta del dispositivo. `scripts/publish_tiny_ty_package.sh` lo pubblica a ogni rc.

**Confermato dal maintainer sul TY570 il 15-11-2026:** luce, immagine di avvio (anche capovolta), angoli (tutti e quattro), Ora
automatica/manuale, deriva, server NTP, 180° con gesti che seguono il disegno, Schermo e Informazioni che scorrono, Informazioni
giuste, Wi-Fi con la chiavetta RTL8188EUS (rete solo WPA2) e HVAC fluido.

**Da collaudare sulla rc.19 (domani, «il debug lo completo domani»)**: diagnostica su chiavetta con la build nuova (aspetta il
montaggio; una chiavetta NTFS non si legge, il kernel non ha NTFS), il tasto «abc» della tastiera (non rimbalza più), l'attesa di un
secondo degli angoli, progetto verticale sul TY570, la casella gesto/pulsante e il divieto dell'angolo (serve un IDE con
l'rc.19), «Elimina progetto e abbinamento», UPS a corrente staccata, le chiavi IA nel cloud con una chiave vera, la rotazione sul
TC620, e la pagina di installazione del Tiny TY. Il Wi-Fi di casa non inoltra il DHCP dei client Wi-Fi al cavo (provato con
`tcpdump`): è da sistemare sul router, non in SWS.

**Rilascio rc.19 (16-11)**: tag `2.26.0-rc.19` su `c5ffa346`; immagini arm64/amd64 su ghcr; gateway del VPS sull'immagine
`c5ffa346-amd64`; pacchetto Tiny TY su `sws.soligo.net/download/tiny-ty/`. **Il TC620 non è ancora aggiornato** alla rc.19.

**Resta (seme `docs/plans/semi/2026-11-15-tiny-ty-funzioni-rimaste.md`)**: IP statico sul Wi-Fi, sezione Servizi, beep e luce sui
TC/WP, backup su chiavetta (PixsysOS ≥ 2.2.0). CasaDomotica: i pulsanti e le sezioni nuove del pannello di controllo (con il
maintainer, regola di `CLAUDE.md`). Bug piccolo annotato: «Later» al cambio password (seme `cambio-password-later-errore`).

## ▶ Riprendere da qui — rc.18: pannello di controllo, Device → Schermo e accesso, stile sobrio (2026-11-14)

Su richiesta del maintainer («fai lo squash merge di tutto su main e rilascia la rc di tutto») la catena annidata è
in `main`, un commit per ramo, e i rami locali sono eliminati:
- `c62c7279` fix(rc18) — ritocchi della rc.18 e il Tiny TY a casa (ex `fix/rc18-ritocchi`, ancora su origin: da
  eliminare quando lo dice il maintainer);
- `a5d97979` pannello di controllo, fasi 1-3; `c74e189a` fase 4 (Wi-Fi, hotspot, luce, calibrazione);
  `ca028383` fasi 5 e 6 (PIN del progetto, installatori, Device → «Schermo e accesso»);
- `00f7d451` stile sobrio, sessione 1 (quattro colori scelti dalla persona).
I rami annidati sono stati applicati come differenza dal genitore: per ognuno, `git diff <ramo> main` mostrava solo
gli otto file meta che `main` aveva già (il controllo «alberi uguali» non poteva passare per quelli).

NOVITA 2.26.0 (blocco pieno a 15): «Conferme e avvisi» e «Il cambio password al primo accesso» sono diventate una
voce sola (via la frase «il deploy avvisa prima se porta utenti che dovranno cambiarla»); la voce del pannello di
destra ha perso «da sola su un progetto nuovo o da Progetto → Impostazioni» per far posto allo stile sobrio; nuova
la voce del pannello di controllo. **Da rivedere al collaudo.**

**Il collaudo, cosa guardare** (per `/test-changes`), sulla rc.18:
- **Tiny TY (TY570)**: le voci rimaste della rc.17 qui sotto (rete al riavvio, setup Pixsys), poi il pannello di
  controllo: gesto di 5 s nell'angolo, finestra all'avvio, PIN `06e990`, Rete DHCP/statico con ritorno dopo 60 s, Ora,
  Dispositivo, riavvio. Con la chiavetta Wi-Fi: `lsusb` e driver, scansione, collegamento, ritorno dopo 60 s,
  hotspot col telefono e QR. Luce dal pannello sopra quella del progetto, e la riga in «Schermo e accesso».
- **TC620/WP630**: pannello di controllo web e LVGL; luce via `net.pixsys.Config1.Display` (scala in percento
  supposta, mai misurata); «Calibra» avvia `touch-calibration.service`.
- **IDE**: Configurazione → Istanza → Device → «Schermo e accesso» (tutto schermo, fps, luce, riposo, beep, PIN del
  progetto: col PIN impostato quello del MAC non apre più); la finestra «Impostazioni progetto» senza quei campi;
  Configurazione → IDE → Stile «Sobrio» coi quattro colori, scuro e chiaro, nelle due disposizioni, e chat e log
  staccati che seguono lo stile.
- **Non collaudabile ora**: la calibrazione dei resistivi (manca un TY750/770).

Prossimo lavoro: stile sobrio, sessioni 2 (colori scritti a mano, guardia) e 3 (icone al posto delle emoji);
pannello di controllo dal cloud (da decidere col maintainer); CasaDomotica col pulsante «Impostazioni dispositivo».

## ▶ Riprendere da qui — il TY570 a casa: rete al riavvio e setup Pixsys corretti, pacchetto installato (2026-11-13 notte, ufficio)

**Il TY570 è a casa**, `ty570-1ad-p1-06e990.local` = 192.168.1.242 (reservation su Technitium chiesta all'altra
sessione), raggiungibile da `ufficio` con `ssh -o IdentitiesOnly=yes -i ~/.ssh/id_ed25519_sws pixsys@…` (chiave
autorizzata il 13-11; senza `IdentitiesOnly` l'agent offre sette chiavi e il TY chiude). Stessa chiave anche sul TC620.

Due commit nuovi su `fix/rc18-ritocchi`, dopo la serata in cui il TY570 è rimasto senza rete:
- `e73e48bd` **IPv4 a ogni riavvio**: `/data/if_configure.sh` di Pixsys riaccende `eth0` prima di NetworkManager, che
  la adottava senza DHCP. `prepara-dispositivo.sh` scrive `conf.d/50-sws-eth0.conf` con `keep-configuration=no`;
  quattro riavvii su quattro con IPv4. Punto 10 di `deploy/tiny-ty/ty570-1ad-p1.md`.
- `ff8e567b` **il setup Pixsys non viene coperto**: il viewer parte dopo `rc-local.service` e aspetta che
  `tyx_panelcontrol gui` (`/tmp/runsetup`) si chiuda. Punto 11 — attenzione: entrare nel setup **cancella il
  programma PLC** (è `rc.local` di Pixsys).

Pacchetto ricostruito qui (`dist/sws-2.26.0-rc.17-tiny-ty-armv7.tar.gz`, binari di `c66a0236`) e **installato sul
TY570** alle 21:59: runtime e viewer attivi.

**Da provare (il maintainer stasera non poteva)**:
- tocco entro 2 s all'accensione → il setup Pixsys resta a schermo; chiuso il setup, torna SWS;
- le tre voci della rc.18 qui sotto (cache degli sfondi HVAC, finestre di SystemInfo, accesso in italiano).

Piccolo, da sistemare: `install.sh` avvisa «tyx_panelcontrol è acceso e tiene lo schermo» anche quando gira senza
`gui`, dove il viewer funziona lo stesso — l'avviso è vecchio.

Nuovo seme su `main` (`cca2e636`, **non pushato**): il pannello di controllo del sistema operativo dentro SWS,
abilitato di default e disattivabile dal progetto (`docs/plans/semi/2026-11-13-pannello-di-controllo-del-sistema.md`).

## ▶ Riprendere da qui — ramo `fix/rc18-ritocchi` pushato, da provare sul TY570 (2026-11-13 sera, theobroma)

**Il ramo aperto è `fix/rc18-ritocchi`** (da `main` = `763fc383`), pushato su origin a fine giornata per scelta del
maintainer, **non mergiato**: manca la prova sul TY570, che stasera non rispondeva (né il nome `.local` né
`192.168.1.96`; probabilmente spento). Questo blocco vive sul ramo: su `main` lo stato è quello del blocco sotto.
- `eedd8958` cache degli sfondi LVGL: gli ultimi due restano decodificati, la seconda visita a HVAC non costa più 1,6 s;
- `e78f2a4e` seme `docs/plans/semi/2026-11-13-sfondi-pesanti-e-precarico.md` (avvisare sugli sfondi pesanti, scegliere
  quanti precaricarne — decisione del maintainer: «lascia così per ora»);
- `15ea7b9c` le quattro correzioni chieste per la rc.18: accesso LVGL che va a capo, bordo e ✕ delle finestre LVGL,
  Prestazioni sui fotogrammi del progetto, preset dei Tiny TY;
- chiusura: `quinn-udp` 0.5.15 → 0.5.16 (RUSTSEC-2026-0538, per il job «Rust audit»), CHANGELOG, questo blocco.

Tutto verde qui: `cargo check`, fmt, clippy, audit, `pnpm build`/lint/type-check, 56 guardie statiche; nel ramo anche
428 test del viewer e vitest (2448). `NOVITA.yaml` non toccato: il blocco 2.26.0 ha già 15 voci, e queste sono
correzioni di cose non ancora rilasciate.

**Il pacchetto è pronto**: `/home/ut1/sws-build-tiny/dist/sws-2.26.0-rc.17-tiny-ty-armv7.tar.gz` (commit `15ea7b9c`).
Installazione: `scp` sul TY, estrarre, `sudo ./sws-2.26.0-rc.17-tiny-ty-armv7/install.sh`.

**Prossimo passo:** riacceso il TY570, installare il pacchetto e far provare al maintainer:
- la seconda visita alla pagina HVAC immediata (nel log del viewer la riga `[sfondo] … from cache`);
- le finestre di SystemInfo: bordo intero, ✕ centrata, titolo che non copre il contenuto;
- l'accesso in italiano senza sovrapposizione con «Utente:».

Se va: squash su `main` (controllo degli alberi, `git branch -D`, ramo eliminato anche su origin), poi la **rc.18**
(quattro file di versione, tag, build arm64 e amd64 con `--push` nel worktree `~/sws-build-rc16`, gateway del VPS sul
nuovo sha, `deploy/vps/STATO.md`). Dopo la rc.18: LVGL a 32 bit sul WP630 (percorso SDL) da misurare.

Restano aperti, senza ramo: l'archivio della UI per un assistente IA (chiesto, non iniziato); l'importatore Movicon
(sessione di plan a parte; gli archivi `tmp/KTD*.zip` sono del cliente: mai nel repo, nei documenti solo numeri);
un pannello sconosciuto in attesa nella console del cloud.

## ▶ Riprendere da qui — rc.17: la catena mergiata, il QR di abbinamento, il Tiny TY installato (2026-11-13, theobroma)

**La catena è in `main`**, cinque squash (`f3512bca` Tiny TY armv7, `2a461fdf` quadlet 8, `a1995e01` G1, `a62cf672`
Tiny TY systemd, `92743c06` QR di abbinamento) e `chore(rc): 2.26.0-rc.17` (`a0c11846`), col tag. I cinque rami
eliminati, in locale e su origin. Merge e rc chiesti dal maintainer prima del collaudo: il collaudo chiude la
*definition of done* dopo, e le sue anomalie sono la patch successiva.

**Il QR di abbinamento** (piano `docs/archive/2026-11-13-qr-di-abbinamento.md`, nato oggi da due semi): il pannello in
attesa mostra accanto al codice un QR con `https://sws.soligo.net/#pair=<codice>` (LVGL `lv_qrcode`, web
`qrcode-generator`); dal telefono si apre l'IDE, login se serve, e si conferma l'azienda — ogni membro abbina a una sua
azienda, senza progetto; la stessa finestra dal menu col proprio nome. `SWS_CLOUD_URL` nella configurazione del
runtime. Sulla rc.16 del VPS il link apriva l'IDE senza effetto: serve la rc.17 sul gateway.

**Il TY570 in ufficio** (`pixsys@ty570-1ad-p1-06e990.local`, era `192.168.1.96`): `prepara-dispositivo.sh --applica`
(nome mDNS, avahi, chiavi SSH: la home di `pixsys` era di root), pacchetto installato con systemd (utente `sws`, servizi
attivi, RestrictedPython), tunnel d'attesa aperto verso il cloud, QR a schermo. PSS: runtime 26,8 MB, viewer 14,4 MB.
`tyx_panelcontrol` fermato a mano (torna al riavvio). Le questioni per lo sviluppatore del TY in
`deploy/tiny-ty/ty570-1ad-p1.md` (nove punti; il più pesante: un aggiornamento da SD cancella SWS e le chiavi).
Codice nuovo del Tiny TY in inglese (indicazione del maintainer).

**Dopo la rc.17, sempre il 13-11 (in `main`, non pushato, niente immagine):** il cestino dei progetti (confermato
sull'IDE 8460); il collaudo del TY570 (seriale da `/etc/device.info`, cicalino, riposo, luce oscurata, lingue rilette
al deploy, impostazioni del pannello orizzontali e più grandi); **LVGL a 32 bit con DRM a due buffer** (confermato sul
TY570: niente bande, viewer +0,7 MB, CPU a pagina ferma dimezzata). Il progetto di prova è `https://sws.soligo.net/p/-/tiny-ty`
(pagine Sistema, HVAC, SystemInfo con 5 finestre): si tiene aggiornato lì, è la base di test del Tiny TY.

**Da correggere al prossimo giro** (maintainer, 13-11, sul TY570; c'erano già a 16 bit, istantanee in
`sws/tmp/lvgl-32bit/popup-16-32.png`):
- LVGL, accesso in italiano: «Per questo comando serve…» va a capo e si sovrappone a «Utente:»;
- LVGL, finestre (popup): manca il bordo a destra e in basso; la X in alto a destra è un cerchio con una mezzaluna
  grigia, come se la X non fosse centrata nel pulsante; il titolo della finestra copre la prima riga del contenuto.

**Prossimi passi:** rc.18 (porta nel cloud il menu del pannello e la luce oscurata, e LVGL a 32 bit sul WP630 da
misurare), poi i due difetti qui sopra.

**Il collaudo, cosa guardare** (per `/test-changes`), sulla rc.17:
- dal telefono: QR del TY570 → login → conferma → pannello in `…/dev/ty570-1ad-p1-06e990`; «Abbina un pannello…» dal
  menu; un utente con due aziende sceglie;
- TY570: test 5-9 del collaudo di oggi (abbinamento e deploy, il touch su una pagina più piccola dello schermo — dubbio
  C, `touch_indev.rs` scala sulla pagina senza il margine del centraggio —, tetti del cgroup, PSS dopo un'ora, riavvio);
  luce e cicalino; IDE: cambiare i fotogrammi non cancella la luce;
- TC620 (da casa): aggiornare alla rc.17, poi «Configurazione del servizio» → quadlet 8 → `TimeoutStartUSec` = `10min`,
  poi togliere il drop-in `avvio-lento.conf`;
- G1: il giudizio da 1 a 5 sulle pagine del banco dei tubi.

## ▶ Riprendere da qui — quattro rami in catena da collaudare; il codice in inglese (2026-11-13, ufficio = casa)

**Quattro rami annidati, pushati, non mergiati** (scelta del maintainer a fine giornata). Si collaudano e si mergiano
**in quest'ordine**, uno squash ciascuno, ogni ramo dopo il suo genitore:
1. `feat/tiny-ty-armv7` (`beb752bd`, da `main` rc.16) — Tiny TY passi 1-2, `pannello.fps`, ridisegni LVGL (sezione
   del 12-11 qui sotto);
2. `fix/aggiornamento-timeout-avvio` (`ffce3735`) — **perché il TC620 tornava indietro**: 48-63 s di podman per
   preparare un'immagine nuova + 30 s del primo controllo di salute > 90 s di `TimeoutStartSec`. Quadlet **8** con
   `TimeoutStartSec=600`. Il TC620 è sulla **rc.16** grazie a un drop-in messo a mano
   (`~/.config/systemd/user/sws-runtime.service.d/avvio-lento.conf`), da togliere dopo la «Configurazione del
   servizio» col quadlet 8. Piano `docs/archive/2026-11-13-aggiornamento-timeout-avvio.md`;
3. `feat/assistente-g1` (`1ea53e73`) — G1, il banco fisso dei tubi d'acciaio: fixture, copione finto, test Rust,
   e2e, `scripts/banco_tubi.sh [--vero]`; la chat che lasciava «scrivo» acceso su uno strumento rimandato. Due prove
   con kimi-k3 (la buona: 0,95 $, 10 min), materiale in `sws/tmp/banco-tubi/2026-11-12-232548-vero/`;
4. `feat/tiny-ty-systemd` (punta di tutto) — Tiny TY passo 3: `scripts/pacchetto_tiny_ty.sh` e `deploy/tiny-ty/`
   (utente `sws`, unit che cedono al PLC, viewer DRM sempre acceso, RestrictedPython senza pip, regola udev);
   luce, riposo e beep al tocco dal progetto (`schermo.rs`, «Luce e cicalino del pannello» nell'IDE); il campo
   fps che cancellava il resto di `pannello` (`salvaPannello`); `deploy/tiny-ty/prepara-dispositivo.sh` (nome mDNS
   come i TC, permessi SSH: diagnosi senza argomenti, `--applica` per correggere). Il pacchetto è stato installato
   in un Ubuntu 22.04 armhf sotto qemu: runtime come `sws`, `/health`, sandbox; non ancora sul dispositivo.

Sulla punta, verdi: `cargo check`, `cargo test`, `pnpm build`, vitest (248 file), le 56 guardie, fmt, clippy, audit,
lint, type-check. **Manca la conferma del maintainer.** Niente rc costruita.

**Il collaudo, cosa guardare** (per `/test-changes`):
- TC620: aggiornare a una rc che contiene il ramo 2 (il drop-in tiene ancora il timeout lungo), poi «Configurazione
  del servizio» → quadlet 8 → `systemctl --user show sws-runtime -p TimeoutStartUSec` dice `10min`; solo allora
  togliere il drop-in. Il quadlet 8 si prova davvero all'aggiornamento successivo, senza drop-in;
- G1: il **giudizio da 1 a 5** sulla pagina della seconda prova (e su quelle del 04-11); una prova con
  `claude-opus-5-5` quando c'è la chiave;
- **TY570, in ufficio** (chiedere l'indirizzo prima di entrare): `sudo ./prepara-dispositivo.sh` (diagnosi: perché
  `ssh-copy-id` fallisce, da dove si legge il modello, avahi c'è?); poi il pacchetto e `install.sh`; i sei punti
  «Da provare sul TY570» e quelli di luce e cicalino nel piano `docs/archive/2026-10-30-sws-lvgl-sul-tiny-ty.md`;
- IDE: Impostazioni progetto → «Luce e cicalino del pannello»; cambiare i fotogrammi non deve cancellare la luce.

**Il codice in inglese** (su `main`, solo documenti): regola nuova in `CLAUDE.md`, «Il codice si scrive in inglese,
ovunque». Codice **nuovo** in inglese; un nome **esistente** solo con un commit dedicato `refactor(en): prima → dopo`,
un concetto alla volta e ovunque. Il glossario sta nel seme `docs/plans/semi/2026-11-13-codice-in-inglese.md`: deciso
`frame` = cornice (il fotogramma del viewer diventerà `redraw`, prima), il resto da decidere col maintainer
(«dispositivo» invece di «pannello» nei testi). Un primo rinomina sul ramo del Tiny è stato annullato apposta.
Il codice scritto oggi sul ramo è ancora in italiano: è nato prima della regola.

**Prossimo passo**: il collaudo della catena, oppure il glossario. Dal piano del Tiny restano anche: calibrazione dei
resistivi, risoluzioni 800×480 e 1024×600 nell'editor, la pagina Prestazioni che dice ancora «16 ms», il canale di
aggiornamento senza registry (sessione di plan).


## ▶ Riprendere da qui — rc.16 pubblicata; il Tiny TY gira SWS, ramo aperto da collaudare (2026-11-12 sera, theobroma)

**rc.16 su origin**: lo squash dei due rami della notte (`ff89d725`) e `chore(rc): 2.26.0-rc.16` (`671f67fd`), col tag.
Immagini arm64 e amd64 costruite nel worktree `/home/ut1/sws-build-rc16` e pubblicate, `rc-arm64` spostato; gateway
del VPS sulla rc.16 (dettaglio in `deploy/vps/STATO.md`). I due rami vecchi eliminati, in locale e su origin.

**TC620, stasera da casa**: la rc.15 era rientrata da sola alla rc.13 («la versione nuova non è partita bene»), senza
una causa nota. L'immagine sotto qemu con configurazione vuota parte. Ipotesi: disco pieno (istantanea di 877 MB) o
avvio oltre i 90 s. Se la rc.16 rientra anche lei: il journal (`journalctl --user -u sws-runtime`) e `df -h /data`.
C'è anche il difetto visto oggi: uscendo e rientrando nel progetto durante l'aggiornamento, «Aggiorna ora» si poteva
rilanciare.

**Ramo aperto `feat/tiny-ty-armv7`** (pushato, da `main` rc.16), piano `docs/archive/2026-10-30-sws-lvgl-sul-tiny-ty.md`,
passi 1-2. Sul Tiny TY (`pixsys@192.168.1.96`, password data dal maintainer, si usa solo con `sshpass -e`) runtime e
viewer girano da `/data/sws-prova`, avviati a mano con `sudo` (`tyx_panelcontrol` fermato); progetto di prova
`~/sws_projects/tiny-ty` (Host, gauge, kpi, trend; pagine Sistema e Test, cornice «Frame» con navigatore).
- Fatto: build armv7 (`scripts/build_armv7.sh`), touch a 32 bit, `pannello.fps` (predefinito 20, LVGL e web), copia
  DRM della sola zona cambiata, testi/colori/aghi riscritti solo se cambiano, trascinamento del trend da 59 a 8,3 ms
  a fotogramma, pagina di abbinamento centrata, sparkline senza pallini, **un deploy ridisegna la pagina col backend
  DRM** (`d8b8da93`, compilato in `dist/armv7/` ma non ancora sul dispositivo: era spento).
- Misure: viewer 0-6 % di CPU a pagina ferma, runtime ~35 MB + viewer ~18 MB di PSS.

**Domani, sul Tiny TY**:
1. copiare `dist/armv7/sws-lvgl-viewer` in `/data/sws-prova` e riavviarlo; provare deploy e cambio pagina (Sistema ↔
   Test) con Prestazioni aperta;
2. la pagina Prestazioni dice ancora «su 16 ms» e «60 al secondo»: va riscritta su `pannello.fps`;
3. luce e cicalino gestiti da SWS (beep al tocco, luminosità, oscura/spegne a riposo), impostati nel progetto;
4. passo 2 parte B (32 bit, due buffer DRM, niente conversione), senza impedire la rotazione;
5. definition of done del ramo (cargo test e vitest sulle ultime modifiche, `check_static`), collaudo, squash.

Semi nuovi di oggi: QR del codice di abbinamento, abbinare un pannello dall'account.


## ▶ Riprendere da qui — la rc.16 quasi tutta fatta, su due rami pushati e lasciati aperti (2026-11-12 sera, ufficio)

**Due rami annidati su origin, non mergiati** (scelta del maintainer a fine giornata):
- `feat/rc16-mai-ricevuto`, da `main` `0d99b0cd`, punta `591262ec`;
- `feat/manuale-sito`, figlio del primo, punta `d739ebbb`. **È la punta di tutto il lavoro della rc.16**: da qui si
  fa lo squash su `main`.

Definition of done e controlli della CI verdi sulla punta: fmt, clippy, audit, `cargo test`, `pnpm build`, lint,
type-check, vitest (247 file), le 56 guardie statiche. **Manca la conferma del maintainer**, che arriva col collaudo
della rc.16.

**Cosa c'è dentro** (dettaglio nel CHANGELOG, `[Unreleased]`):
- **«Mai ricevuto»**: la semina ha `ts` 0 e non entra nello storico. Sui due motori un testo mostra il ripiego, un
  `text_list` il predefinito, il led è grigio e lo slider attenuato con «—».
- **Segnaposto `{{sys:nome}}`**, usati da `motor_basic` («Velocità:», «Guasto:»).
- **Il file di una pagina tiene il suo nome.**
- **Il battito** su `/ws/tags`: tick ogni 2 s, i viewer riaprono dopo 5 s di silenzio.
- **«Commuta» su `ON`/`OFF`** scrive la stringa opposta, sui due motori. È un difetto trovato costruendo
  CasaDomotica: corretto nel prodotto, non aggirato (regola del maintainer del 12-11).
- **Finestre LVGL**: il testo prende il colore dallo sfondo.
- **Template** sistemati (HA demo/pro, `demo-slider`, nebulizzatore a un bottone).
- **Manuale pubblico M1–M2**, già online su `sws.soligo.net/manuale/` (container `sws-manuale` sul VPS).

**CasaDomotica sul VPS**, oltre al mattino: le pagine **«Luci»** e **«Clima»** (schede a interruttore, piastra in sola
lettura, termostato con PV), nell'albero delle pagine. Zero rilievi. Arrivano sul TC620 col deploy.

**Resta per la rc.16**:
1. **Assistente G1**: il banco `tubi-acciaio`, lo script finto (`SWS_AI_FAKE`) e l'e2e, il test vero `#[ignore]`.
   La prova col modello vero chiede una chiave.
2. **Faceplate «Inverter»**: va ricreato e salvato dal maintainer.
3. **Verifiche di manutenzione guidate.**
4. Le anomalie del collaudo della rc.15.

Poi squash di `feat/manuale-sito` su `main`, eliminazione dei due rami (controllo degli alberi), rc.16, build, VPS.

**Il collaudo della rc.15 è ancora da fare**: aggiornare il TC620, deployare CasaDomotica, poi le 13 voci in
`docs/COLLAUDI_IN_SOSPESO.md`.


## ▶ Riprendere da qui — la 2.26.0-rc.15 pubblicata e sul VPS; la rc.16 definita (2026-11-12 mattina, ufficio)

**`main` e il tag `2.26.0-rc.15` (`100b952c`) su origin**, immagini arm64 e amd64 pubblicate, `rc-arm64` spostato.
- **VPS**: gateway su `100b952c-amd64`, ripiego la rc.13.
- **TC620**: sulla rc.13, da aggiornare alla rc.15 **prima** del deploy di CasaDomotica.
- **La rc.14** è solo un tag, mai costruita. Il suo contenuto è nella rc.15, e il blocco Novità è lo stesso.
- Nessun ramo aperto.

**Collaudo**: `docs/COLLAUDI_IN_SOSPESO.md`, sezione «Collaudo 2.26.0-rc.15», 13 voci.

**CasaDomotica sul VPS** (col maintainer, piano «CasaDomotica col maintainer»): il report settimanale, le regole IA e la
pagina «Tapparelle e finestre» con le due finestre per piano. Arrivano sul TC620 col deploy.

**La rc.16, decisa il 12-11 col maintainer.**
- **Prodotto**:
  - «mai ricevuto» = nessun valore, sui due motori: un tag senza sorgente mostra il ripiego, «non collegata», grigio;
  - segnaposto di sistema nei faceplate `motor_basic`/`tank_level`;
  - il file di una pagina che tiene il suo nome;
  - il battito sul socket per la fascia «Dati in ritardo».
- **Template**: `homeassistant-demo` coi testi giusti, `homeassistant-pro` con gli entity d'esempio dichiarati,
  `demo-slider` senza il ruolo Viewer.
- **Piani**:
  - assistente G1 (il banco fisso dei tubi, da giudicare col maintainer);
  - manuale pubblico M1–M2 (il sito su `sws.soligo.net/manuale/`);
  - CasaDomotica: luci in piastra e termostato con PV.
- **Col maintainer**:
  - il faceplate «Inverter» dell'11-11 (da ricreare e salvare, poi la correzione);
  - le verifiche di manutenzione (email e Telegram in `es`, chiave Google, CI di GitHub);
  - le anomalie del collaudo della rc.15.
- **La 2.26.0 vera** dopo CasaDomotica e il manuale (decisione dell'11-11).

**Semi nuovi del 12-11**: planimetrie 3D complete, report con grafici e aspetto, chiavi IA nel profilo utente.

## ▶ Riprendere da qui — la 2.26.0-rc.14 costruita senza collaudo: «Aggiorna ora» staccato, parità LVGL, zip 9 (2026-11-11 sera, ufficio)

**Il collaudo di domattina** è in `docs/COLLAUDI_IN_SOSPESO.md`, sezione «Collaudo 2.26.0-rc.14». Per scelta del
maintainer la rc si costruisce prima del collaudo, e le anomalie faranno la rc.15. Nessun ramo aperto.

Fatto la sera dell'11-11, sul TC620 di casa:
- **La rc.13** pubblicata e sul VPS. Il TC620 era già sulla rc.12, e l'aggiornamento alla rc.13 ha mostrato il difetto
  nuovo: chiudendo il progetto durante la copia dei dati l'aggiornamento si perdeva. Corretto in `b4ea39be`, con la
  prenotazione e un task staccato dalla richiesta. Il secondo tentativo, restando collegato, ha portato il TC620 alla
  rc.13.
- **Parità LVGL** (`3b0f590e`): le sei decisioni del maintainer sono scritte nel piano. Fatto:
  - §1.1, il testo sulla linea di base;
  - parte di §1.2, il disegno di celle, kpi, led, gauge, campanella, selettore lingua e ricette;
  - §2.1, le funzioni dei bottoni;
  - §3.1, la mini tendenza a metà;
  - §4, le finestre tradotte prima dei parametri;
  - la scelta 3, i bottoni del nebulizzatore.

  Il banco di confronto è in `tmp/parita-lvgl/foto.sh`. Il resto del piano è scritto nella sua sezione «Fatto
  l'11-11-2026 sera».
- **`zip` 9.5.1** (`f87f52d7`): via quattro eccezioni da `audit.toml`. È il §1 del piano di manutenzione.
- **SQLite 3.54.1** (`rusqlite` 0.41) era già nella rc.11.

## ▶ Riprendere da qui — collaudo della rc.12, due rami aperti da collaudare (2026-11-11, theobroma)

**Due rami aperti, pushati su origin, NON mergiati** (scelta del maintainer a fine giornata): la catena si mergia in
ordine dopo il collaudo.
1. `fix/collaudo-rc12` (da `main` dopo `42f7ebd5`): le 4 anomalie del collaudo della rc.12 (`0d769d17`: assistente e
   finestre, assistente e geometria del testo, pallino di qualità, chat staccata dopo il rientro), script Python più
   leggeri (B1+B2 del seme sandbox: niente thread per giro, trace solo attorno all'exec, codice compilato tenuto da
   parte; 4,5 → 2,3 ms a giro su x86), poi dal collaudo sull'IDE 8460: chat «nessun progetto» dopo un'uscita
   (`2285d309`), 400 alla domanda dopo una proposta (`c563fa2f`), «scrivo · kB · tempo» e «Applica comunque»
   (`d00ad765`).
2. `feat/selezione-e-gruppi`, **annidato** sul primo: piano `docs/archive/2026-11-11-selezione-e-gruppi.md`. Riquadro di
   selezione «dentro per intero», bloccati esclusi; gruppi veri sul canvas (clic = gruppo, doppio clic entra, Esc
   esce), lucchetto per riga, Raggruppa/Separa nel pannello, copie con gruppi nuovi; l'assistente blocca le immagini a
   tutta area; la chat «sta pensando · m:ss» (`18da18b5`); Ctrl+G non apre la ricerca del browser (`642da262`);
   `cargo fmt` (`8ac3c9ba`), CHANGELOG.

Definition of done verde sulla punta del secondo ramo (cargo check, cargo test, pnpm build, vitest 2407, check_static
56/56, guardia Playwright della multiselezione) e i controlli della CI (fmt, clippy, audit, lint, type-check). Manca la
**conferma del maintainer**. IDE 8460 su `feat/selezione-e-gruppi`, Pixsys. Progetto di prova: `~/sws_projects/montagna`,
copia di Montagna dal WP630 con le immagini (si può cancellare dopo il collaudo).

**Già confermato oggi sull'IDE 8460**: chat staccata dopo uscita e rientro; pallino a destra dei valori allineati a
destra; l'assistente fa la finestra con `open_popup` e i testi con `text_wrap`; la riga «scrivo · kB».

**Prossimo passo** (`/test-changes` sull'IDE 8460, poi merge della catena):
- nel Viewer, «Dettagli» apre la finestra sopra «Impianto di risalita», «Chiudi ✕» la chiude;
- selezione e gruppi: i sei punti della «Verifica» nel piano (anche `docs/TESTING_GUIDE.md` 4.24-4.28);
- un faceplate fatto da una selezione con un titolo senza riquadro («Inverter»): riquadro tratteggiato grigio spostato e
  più largo della scritta, che non si stringe. Probabile causa: testo senza `text_wrap` (`y` = linea di base, `width`
  ignorata); da ricreare, **salvare**, e leggere il file prima di correggere `faceplateDaSelezione.ts`;
- dopo il merge: rc.13 e rimisura della CPU degli script sul WP630 con Montagna (era 12-13 % di un core per il runtime).
- `NOVITA.yaml` non toccato: il blocco 2.26.0 è a 15 voci; i gruppi meritano una voce, in un blocco successivo.

## ▶ Riprendere da qui — la 2.26.0-rc.12 pubblicata e sul VPS, con le correzioni del collaudo della rc.11 (2026-11-10 sera, theobroma)

**Nessun ramo aperto.** `main` e il tag `2.26.0-rc.12` (`847ccd3f`) su origin con questa chiusura. Immagini
`847ccd3f-arm64`/`-amd64`, `2.26.0-rc.12-*`, `rc-arm64`/`rc-amd64` pubblicate alle 22:15. **VPS**: gateway e Montagna su
`847ccd3f-amd64` (ripiego rc.11), `deploy/vps/STATO.md`. **IDE 8460** sulla rc.12, Pixsys. **Pannelli**: WP630 sulla rc.11
(spento la sera), TC620 sulla rc.9.

**Fatto il 10-11** (oltre alla rc.11 del mattino, sezione sotto):
- *Piani*: semi separati in `docs/plans/semi/`, `Appunti.txt` sciolto; archiviati i piani dell'occhio (approvato sul
  WP630), di sws.soligo.net (SMTP per azienda fatto: catena progetto → azienda → installazione), della logica (L2
  suggerimenti, L3 «Nuovo da modello») e dell'assistente (resto nel piano «assistente, secondo giro»).
- *Burocrazia*: testi legali verificati e presentabili (titolare Mauro Soligo, `docs/legale/LEGGIMI.md` con cosa manca:
  recapito, casella privacy@, datacenter OVH, journal, revisione legale); licenza doppia AGPL o commerciale dalla 2.26.0
  (`LICENSING.md`, `CLA.md`); copia giornaliera dei dati sul VPS, 30 giorni.
- *Collaudo della rc.11 sul WP630* (sotto): sei anomalie, tutte corrette nella rc.12 — banco della chat legato alla
  conversazione (e all'utente), foto della pagina col motore del progetto (browser per il web, viewer LVGL nell'immagine
  x86_64), sfondi visibili subito e dopo il Salva, oggetti fuori dalle fasce della cornice (fasce riservate e visibili in
  modifica), viewer e IDE che aspettano il runtime invece di «No active project», anteprima delle foto non più in
  negativo. In più: chat che si ricollega da sola dopo l'accesso, cron degli script nell'ora del pannello.
- *Semi nuovi*: backup per azienda, seconda copia su un server remoto, avvisi delle dipendenze; il fornitore di IA
  europeo è la fase G4 del piano «assistente, secondo giro».

**Prossimo passo**: collaudo della rc.12 (`/test-changes`). Dal WP630 (rc.11 → rc.12 con «Aggiorna ora»): il «non parte
due volte» e l'avviso giallo del riavvio nell'IDE del cloud (COLLAUDI, «Aggiorna ora» voci 1-3), «Dati in ritardo» col
runtime fermo (viewer leggero voce 5), poi l'assistente su Montagna: una pagina nuova con foto, fasce della cornice
rispettate, chat staccata che si ricollega. Il TC620 di casa dalla rc.9.

> **Collaudo 2.26.0-rc.12 dell'11-11 sul WP630 (rc.11 → rc.12 dal cloud, Montagna): 6 passate, 4 anomalie.** Passate:
> «Aggiorna ora» parte una volta e l'IDE dice «si sta riavviando» in giallo; il pannello riparte; «Dati in ritardo» col
> runtime fermo sul web, anche ricaricando; l'assistente con foto della pagina nel cloud, quattro sfondi nell'area
> interna, niente nelle fasce; la chat dopo l'uscita vuota come da regola; Montagna 30 minuti con renderer 4-5 %, GPU 1 %,
> runtime 12-13 % (ieri ~93 % e ~100 %), zero «lagged». Anomalie, per `fix/collaudo-rc12` e la rc.13: l'assistente non
> conosce le finestre (`finestra` + `open_popup`); il pallino di qualità sopra un testo allineato a destra; l'assistente
> che usa il testo senza riquadro come un riquadro; la chat staccata ferma su «No project open» dopo il rientro.
> Aperti: il 409 del secondo aggiornamento, il LVGL (TC620), login e valori a occhio al minuto 25. «Dopo l'aggiornamento»
> già confermato: niente ritorno alla rc.11. Dettagli in `docs/COLLAUDI_IN_SOSPESO.md`, «Collaudo 2.26.0-rc.12».

> **Collaudo 2.26.0-rc.11 del 10-11 sul WP630 (dal cloud e dal pannello, progetto Montagna): 5 passati, 1 non passato, 6
> anomalie.** Passati: login dal pannello con l'occhio (piano approvato), l'occhio nell'IDE, le kpi in modifica, la conferma
> dell'aggiornamento, l'assistente che compone una pagina con faceplate e sfondi. Non passato: «Dati in ritardo» col
> runtime fermo (il viewer mostra «No active project»). Anomalie, tutte in correzione per la rc.12: banco della chat perso
> alla riconnessione; la foto della pagina nel cloud (si rifà col motore del progetto: browser per il web, viewer LVGL
> nell'immagine x86); sfondi invisibili nell'IDE prima/dopo il Salva; oggetti dell'assistente nelle fasce della cornice;
> «No active project» a runtime fermo; anteprima di una foto in negativo (corretta, `ead792a0`). Da annotare: sul WP630
> con Montagna a 10 Hz il browser resta pesante (renderer ~93 %, processo GPU ~100 % di un core), il pannello risponde.

## ▶ Riprendere da qui — la 2.26.0-rc.11 pubblicata e sul VPS; i semi separati dai piani, `Appunti.txt` sciolto (2026-11-10, theobroma)

**Ramo aperto: `fix/collaudo-rc11`**, le anomalie del banco della rc.11, da squashare in un colpo solo per la rc.12 (come
deciso a casa per la rc.11). Dentro, la prima: durante il riavvio del pannello l'IDE diceva in rosso «503: il pannello non è
collegato», ora dice «si sta riavviando» per dieci minuti (`AggiornamentoRuntime.tsx`, `ConfigurazioneServizio.tsx`, test
`riavvioDopoAggiornamento.test.tsx`). `main` è su origin fino a `efaf1b54` (push delle 10:30): `80114595` lo squash di `fix/aggiornamento-in-corso` («Aggiorna ora» non parte due volte, fatto a casa la
mattina, DoD e controlli CI riverificati qui), `e5f58031` la **2.26.0-rc.11** (tag solo locale), `594aeab6` il riordino dei
piani, più il commit di chiusura. Al push va cancellato anche il ramo remoto `origin/fix/aggiornamento-in-corso`.

- **La rc.11.** Immagini `e5f58031-arm64`/`-amd64`, `2.26.0-rc.11-*` e i canali `rc-arm64`/`rc-amd64` pubblicate alle
  10:08. **VPS**: gateway e CasaDomotica su `e5f58031-amd64` dalle 10:10 (`healthy`, radice 200, tunnel di `tc620-garage` e
  `wp630-ufficio` riaperti da soli), ripiego `be8066eb-amd64` (rc.10), tolta la rc.9; dettagli in `deploy/vps/STATO.md`.
  **IDE 8460** ricompilato da `main` (rc.11) con `start_editor.sh --brand pixsys`, in ascolto dalle 10:18, brand Pixsys. `cargo audit` verde (rusqlite 0.41 da casa);
  `check_release_coerente` rosso solo finché il tag rc.11 non è su origin.
- **I pannelli.** Il **WP630** (ufficio) è passato **dalla rc.10 alla rc.11** alle 11:16 dal cloud, un minuto di fermo,
  verificato dal journal e dalle etichette dell'immagine (la prova 0 del banco, fatta dall'IDE invece che dal viewer);
  resta da dare «Conferma e pulisci». Il **TC620** di casa è sulla rc.9: per lui la prova 0 vale ancora, **con un clic
  solo** su «Aggiorna ora» (il doppio clic parte ancora nella rc.9 e nella rc.10; la correzione si vede per intero solo da
  un pannello già sulla rc.11 che sale alla successiva).
- **Il banco della rc.10 non è cominciato e vale per la rc.11** (che contiene tutto quello della rc.10 più «Aggiorna ora»):
  `python3 scripts/banco_collaudo/server.py`, porta 8471 (acceso su theobroma). Il target ssh va riconfermato dal
  maintainer; da qui si raggiunge il WP630, il TC620 solo dal viewer via gateway.
- **Il riordino dei piani** (richiesta del maintainer, 10-11): i **22 semi** in `docs/plans/semi/` con un README loro,
  `docs/plans/README.md` con i soli piani (8 di prima + 3 nuovi); **`Appunti.txt` sciolto** in sei semi e tre piani
  nuovi più quattro aggiunte a file esistenti, ed eliminato — non si ricrea, se non lo chiede lui (`CLAUDE.md`, «Plans»:
  i residui di un piano quasi finito vanno in un seme). Tredici agenti hanno scritto i file e un critico ha controllato
  punto per punto (tre imprecisioni di stile, corrette); 40 file con i rimandi riscritti, 15 link dell'archivio che
  erano già rotti ora puntano giusto. Le otto code del §13 del piano «viewer leggero» che non erano mai arrivate in
  Appunti stanno nel seme `semi/2026-11-10-viewer-prestazioni-e-protocollo.md`.
- **Prossimo passo**: il push (`main` e il tag `2.26.0-rc.11`), poi `/test-changes` dal viewer del TC620 o del WP630,
  dalla rc.9 alla rc.11.

## ▶ Riprendere da qui — SQLite in main, «Aggiorna ora» su un ramo aperto, banco rc.10 da cominciare (2026-11-10, ufficio)

**Ramo aperto, pushato: `fix/aggiornamento-in-corso`** (`0a0a6ccb`), per decisione del maintainer: è il ramo delle
correzioni del collaudo della rc.10. Le prossime anomalie del banco si aggiungono lì, poi uno squash solo e la rc.11.
Riprenderlo con `git checkout fix/aggiornamento-in-corso`.

- **In `main` e su origin**: `5539e708`, `rusqlite` da 0.32 a 0.41.1 (SQLite 3.54.1) per RUSTSEC-2026-0459. Il codice
  non cambia, e `cargo audit` è verde senza nuove eccezioni.
- **Sul ramo**: «Aggiorna ora» non parte due volte.
  - **Il difetto**, visto dal maintainer anche nelle rc precedenti. Durante la copia dei dati (minuti con
    CasaDomotica), cambiando pagina e tornando, la scheda diceva «disponibile» col pulsante, e un secondo clic
    partiva in parallelo.
  - **Nel runtime**: `aggiornamento::prenota` tiene il posto fino alla consegna a systemd e risponde 409 a chi arriva
    secondo; lo stato riporta `in_corso` anche durante la copia.
  - **Nell'IDE**: con `in_corso` resta solo la riga dell'attesa, riletta ogni 15 s.
  - **Verifiche**: test Rust e vitest nuovi, definition of done verde (manca la conferma del maintainer); CHANGELOG
    e NOVITA (voce «Registro…» allungata, il blocco è a 15) sul ramo.
  - **Quando si collauda**: si vede per intero solo da un pannello già sulla rc.11, che si aggiorna alla versione
    dopo.
- **Il banco della rc.10** non è cominciato: `python3 scripts/banco_collaudo/server.py`, porta 8471.
  - Si parte da r10-agg, il TC620 alla rc.10. **Un clic solo su «Aggiorna ora»**: il difetto c'è ancora nella rc.10.
  - Il target ssh va riconfermato dal maintainer.
- **Zigbee2MQTT**: soglia di offline per i dispositivi a rete portata al default di 10 minuti (maintainer, 10-11).
  Il promemoria qui sotto è fatto.
- **`Rele_Laghetto_Pompa` è un Sonoff BASICZBR3** (CC2530, radio debole), router come la presa della piastra
  (NEO NAS-WR01B) che gli sta accanto. L'LQI 17 viene probabilmente dal relè stesso: controllare la mappa di rete,
  ed eventualmente sostituirlo (es. ZBMINI R2).

## ▶ Riprendere da qui — la 2.26.0-rc.10: il viewer leggero e l'occhio sulle password, da collaudare sul TC620 (2026-11-09 sera, theobroma)

**`main` e il tag `2.26.0-rc.10` su origin** (push con `/finalizza-giornata`), nessun ramo aperto. Immagini
`be8066eb-arm64`/`-amd64` e `2.26.0-rc.10-*` pubblicate alle 20:40, `rc-arm64` spostato. **VPS** gateway e progetti su
`be8066eb-amd64` (ripiego `17ae0a1f-amd64`, rc.9), `check_gateway_immagine` verde, tunnel del TC620 riaperto. Il
**TC620** di casa è sulla rc.9: la prima prova del banco è aggiornarlo dal viewer. Il **WP630** dell'ufficio è spento, sulla
rc.9, col progetto Montagna a 10 Hz che fa da prova di carico.

**Da dove è nato (09-11, ufficio).** Il login per l'aggiornamento sul WP630 restava su «Logging in…» per minuti: non
era il login ma la pagina iniziale di Montagna, che dopo 10-20 minuti teneva il browser del pannello al 96% di un core
(mini tendenze con fino a 36.000 punti, pagina ridisegnata a ogni messaggio, due generatori a 10 Hz), con ogni richiesta
in ritardo di minuti e i valori a schermo vecchi di mezzo minuto senza avviso. Da qui la regola nuova di `CLAUDE.md`
«Un'anomalia che rovina l'uso passa davanti» e il piano [viewer leggero](docs/archive/2026-11-09-viewer-leggero.md).

**Fatto, in `main` con lo squash `791a3ed8`** (catena A → B → occhio, rami eliminati, definition of done verde:
`cargo test` 1675+, vitest 2302, 56 guardie):
- **Ramo A**: mini tendenze a secchielli (≤ 4 punti per colonna, la linea arriva ad «adesso» e scorre anche a valore
  fermo; kpi in edit con mini tendenza e variazione), i valori allo store una volta per fotogramma, Montagna a 1 Hz nel
  template, la fascia **«Dati in ritardo di N s»** oltre 5 s con gli oggetti grigi (web e LVGL, stesse regole), il login
  che dice **«Il pannello risponde lentamente…»** a 10 s e si ferma a 60 s, **«Aggiornamento in avvio…»** dal tocco alla
  partenza; LVGL: la sparkline non accumula poller né campioni e chiede lo storico una volta.
- **Ramo B**: le dipendenze di ogni oggetto in un posto solo, ogni oggetto si ridisegna solo quando cambia un suo tag,
  il filtro di pagina non si perde a riconnessione e login; LVGL: un login lento non trattiene le scritture.
- **L'occhio sulle password** ([piano](docs/archive/2026-11-09-occhio-sulle-password.md)): `CampoPassword` nei 36 campi
  di 22 file e nella Finestra di avviso, guardia `check_campi_password.sh`, la stessa icona su LVGL (tastiera e login).
- **Banco** (`tmp/viewer-leggero/`, solo theobroma; copia di Montagna a 10 Hz, CPU ×6, 15 min): prima dal 43% al 99%
  con 21.708 punti e risposte fino a 7,2 s; ora piatto fra 27% e 60% con ~500 punti e risposte entro ~20 ms; a velocità
  piena dal 23-26% al 6-8%. Il costo rimasto è la pittura del browser (animazione `sws-flow` dei tubi, valori a 10 Hz):
  **accettato dal maintainer per la rc.10**, da riprendere «quando sarà un problema vero, con un occhio a tutte le
  animazioni» (seme `docs/plans/semi/2026-11-10-viewer-prestazioni-e-protocollo.md`).

**Decisioni del maintainer del 09-11** (tutte nel piano §4): fascia + grigi oltre 5 s; avviso a 10 s e stop a 60 s; template
a 1 Hz e WP630 invariato; il bus del server non cambia; occhio ovunque, nascosto all'inizio, icona nel campo; tutto nella
rc.10. Scelte mie da confermare a schermo: nell'IDE il login lento dice «Il server risponde lentamente…»; dopo 10 s
l'avviso vince su «Aggiornamento in avvio…»; l'occhio sta nell'ordine del Tab (`tabIndex={-1}` se non piace).

**Il collaudo, cosa guardare**: il banco `python3 scripts/banco_collaudo/server.py` → `:8471`, 32 prove in 7 gruppi scritti
per casa: 0 aggiornamento del TC620 alla rc.10 dal viewer (prova anche il login nuovo); 1 viewer leggero sul TC620 (una
pagina «Collaudo» in CasaDomotica da arricchire con tubo, faceplate, toggle, comando critico; la fascia si prova fermando
il runtime 10 s, non staccando la rete); 2 LVGL; 3 IDE cloud e locale; 4 occhio sul pannello; 5 il resto dal cloud; 9 WP630
(aspetta l'ufficio). Le voci sono in `docs/COLLAUDI_IN_SOSPESO.md`, sezioni «Il viewer leggero» e «L'occhio sulle
password». Prima della 2.26.0 vera: gli esiti del banco, poi lo squash delle correzioni.

*(10-11: **risolto** in `5539e708`, `rusqlite` 0.41.1 / SQLite 3.54.1, `cargo audit` verde; entra nella rc.11.)* **La CI di GitHub sarà rossa sul job «Rust audit» a questo push**, e non per il lavoro di oggi: `cargo audit` ha preso
stasera l'avviso **RUSTSEC-2026-0459** (CVE-2026-119375 nello SQLite in C, gravità 6,8) su `libsqlite3-sys 0.30.1`, che
arriva da `rusqlite 0.32` (`sws-historian`, `sws-identita`, `sws-web`). Il rimedio è salire a `libsqlite3-sys ≥ 0.39`,
cioè `rusqlite 0.41` (nove versioni, bundled): non è un `cargo update`, è un ramo suo, da fare per primo a casa prima di
toccare altro codice. Non l'ho messo in `audit.toml`: lo SQLite lo usiamo davvero. Stamattina lo stesso comando era
verde: è il database degli avvisi che si è aggiornato in giornata. Il resto della CI (fmt, clippy, lint, type-check,
test) è verde in locale.

**Promemoria per casa** (già sopra): la soglia di offline di Zigbee2MQTT.

**Appunti nuovi del 09-11**: l'animazione dei tubi e tutte le animazioni; un battito sul socket per la fascia; «subscribe
vuoto = tutti» nel protocollo WS; il §7 del piano (iscrizione per oggetto) se le misure lo chiedono; `spark_fill` su
LVGL; la linea ferma in basso sul web e a metà su LVGL; il velo dentro le finestre LVGL.

## ▶ Riprendere da qui — dispositivi MQTT collaudati, piano archiviato (2026-11-09 mattina)

Il maintainer ha staccato e riattaccato `presa.Laboratorio` sul TC620 con la **rc.9**: l'allarme di disponibilità
compare un minuto dopo l'offline e rientra, «funziona tutto». Il piano
[mqtt-dispositivi](docs/archive/2026-11-08-mqtt-dispositivi.md) è archiviato, e la nota è in
`docs/COLLAUDI_IN_SOSPESO.md` (A-septies). Nessun ramo aperto.

**Prossimo**: il resto del banco, che è:
- gruppo 3: 1125-14, cl-temperature, ap-history;
- gruppo 9: WP630;
- L0.1 e L0.3 sul pannello;
- A-septies punto 8 (Zigbee2MQTT fermo) e punto 10 (Modbus/S7).

Poi la logica unificata L2–L3.

## ▶ Riprendere da qui — la 2.26.0-rc.9: dispositivi MQTT, allarmi con ritardo, e CasaDomotica con una sorgente MQTT sola (2026-11-08 sera, ufficio)

**`main` e il tag `2.26.0-rc.8` su origin**, immagini arm64 e amd64 pubblicate. Il tag `2.26.0-rc.7` è su origin
**senza immagine**: la build è stata fermata prima di pubblicare, perché provando la parte B è uscito il difetto delle
sottoscrizioni (sotto); la rc.8 porta lo stesso blocco Novità 2.26.0, quindi non si perde niente. VPS: gateway e
progetti su **`288b6e4e-amd64`** (rc.8), copia del quadlet accanto (`.prima-rc8-…`). Il TC620 è sulla rc.5 o rc.6.

Fatto in sessione ([piano](docs/archive/2026-11-08-mqtt-dispositivi.md)):
1. **Parte A** (`6b66e9d7`): disponibilità per dispositivo dentro una sorgente MQTT — `dispositivi` + `dispositivo`
   sulle righe, Bad solo sulle righe del dispositivo morto, tag `<sorgente>.<dispositivo>.disponibile`, sezione
   DISPOSITIVI e colonna nella card, «Raggruppa per dispositivo».
2. **Il difetto** (`8872a435`): una sorgente con più di ~30 righe restava «mai collegata» (una SUBSCRIBE per riga in
   una coda da 32 prima di leggere l'eventloop). Ora un topic una volta, coda dimensionata.
3. **Parte B applicata sul VPS** (generatore `tmp/casadomotica-mqtt/gen.py` + `applica.py`, copia
   `project.yaml.prima-mqtt-unica-20261108-202659`): una sorgente `mqtt-casa` con 29 dispositivi e 116 righe al posto
   di quattro; tipi `smart_plug` (plug_tv, plug_hob, plug_lab) e `shutter` (tre tapparelle); id già usati tenuti;
   7 allarmi di disponibilità (4 prese, 3 tapparelle). Provata su un runtime di prova col broker vero: 24 dispositivi
   rispondono, 5 offline davvero, zero rilievi. **Non ancora aperta nel cloud né mandata al pannello.**

**Fatto la sera stessa:** il bridge pubblica gli ingressi del MCM260 come `true`/`false` (true = aperta / contatto
aperto, descrizioni aggiornate) e non pubblica più `e_rev`; il TC620 è sulla **rc.8**, CasaDomotica col `mqtt-casa`
unico è deployato e «tutto funziona regolarmente» (maintainer, 08-11). Il contatore del rack del garage è rotto:
`garage_meter.*` restano senza valore finché non arriva il ricambio, e il progetto non va toccato.

**Collaudo dello stacco, sera dell'08-11, con `presa.Laboratorio`**: pallino rosso solo su di lei, `plug_lab.*` Bad, il
resto Good, `mqtt-casa.presa_laboratorio.disponibile` falso — **passato**. L'allarme di disponibilità invece **non è
scattato**: difetto vecchio del motore degli allarmi (un `on_delay_s` si ricontrollava solo a un valore nuovo, e il tag
di disponibilità si scrive solo ai cambi). Corretto in `ce5c6b91` (`AlarmDb::scadenze`, ogni secondo), verificato su
un runtime di prova, nella **rc.9** (`17ae0a1f`): VPS e progetti su `17ae0a1f-amd64` (ripiego `288b6e4e`), il TC620
aggiornato via ssh (`podman-auto-update`, su richiesta del maintainer) alle 23:42.

**Domani mattina**: staccare di nuovo `presa.Laboratorio` e vedere l'allarme «Il dispositivo «presa.Laboratorio» non
risponde da un minuto» comparire un minuto dopo l'offline, e rientrare riattaccandola. **Passato il 09-11**, piano
[mqtt-dispositivi](docs/archive/2026-11-08-mqtt-dispositivi.md) archiviato.

## ▶ Riprendere da qui — la 2.26.0-rc.6 pubblicata: le due correzioni del collaudo dell'08-11 (2026-11-08, ufficio)

**`main` e i tag `2.26.0-rc.3` … `rc.6` sono su origin** (push dell'08-11, `check_static` tutto verde). Nessun ramo
aperto. VPS: gateway **e** progetti su `fb36fa4f-amd64` (rc.6, guardia verde); ripiego la
rc.5 `9a7fcd98-amd64` (tolta la rc.4). `rc-arm64` è la rc.6. Il TC620 è sulla **rc.5** (r5-agg passata): la rc.6 la
porta «Aggiorna ora» (prova `r6-agg`).

**Il collaudo dell'08-11 mattina** (esiti in `tmp/collaudo/esiti-08-11-rc5.json`): **13 su 13 passate** — r5-agg,
il giro della rc.4 (log, deploy, momentaneo, critico, lucchetto, allarmi), n1–n6 (I1, I2, L1). Due difetti, corretti
nella **rc.6** (`5666cd59`):
1. **Ctrl+Z dopo «rinomina funzione»** riportava i bottoni ma non la funzione: ora la voce porta anche le funzioni
   (`HistoryEntry.functions`);
2. **Prestazioni 5**: la misura sul TC620 non si spegneva mai (`{"attiva":true}` per 100 s dopo il cambio di pagina).
   La Configurazione resta montata dietro l'editor (`Tenuta`) e la scheda nascosta leggeva ogni 2 s. Ora `useInVista`.

Piano [impostazione iniziale](docs/archive/2026-11-04-impostazione-iniziale-del-progetto.md) **archiviato** (I1–I2
collaudate). Logica unificata resta viva: n7–n8 da fare, poi L2–L3.

**Fatte in automatico l'08-11 pomeriggio** (Playwright su un runtime di prova rc.6, foto in `tmp/prova-rc6/foto/`):
r6-ctrlz, n7, n8, ap-regole passate; Prestazioni 5 verificata lato IDE (nascosta = zero letture). **L1 collaudata.**

**Il collaudo, cosa guardare**: banco, gruppo «0 · il giro della 2.26.0-rc.6» — r6-agg sul TC620 (tc-prest **passata**
l'08-11 alle 18:32: sezione Prestazioni chiusa; tc-sorgente passata alle 18:55 con la presa Sandokan); poi i gruppi 2 e 3 (report, sorgente staccata, assistente, ap-history).
Dopo il cambio d'immagine, l'IDE nel cloud va ricaricato (e il pannello ricollegato con «Connetti» se il pallino non è
verde).

## ▶ La 2.26.0-rc.5 pubblicata: I1, I2, L1 (2026-11-08, ufficio)

**`main` ha commit e tre tag che origin non ha** (`2.26.0-rc.3`, `rc.4`, `rc.5`): **il push aspetta il via del
maintainer**. Nessun ramo aperto. VPS: gateway **e** progetti su `9a7fcd98-amd64` (rc.5, `check_gateway_immagine`
verde, tunnel del TC620 aperto); `rc-arm64` è la rc.5. Tolte dal VPS le `57af9904`/`f4627806-amd64`; resta la rc.4 come
ripiego.

**Dentro la rc.5** (squash di tre rami annidati, alberi verificati, rami eliminati):
- `00c0e06c` **I1**: un progetto vuoto apre da solo «Imposta il progetto» (motore, pannello, sfondi, cornice); «Fatto»
  formatta «Pagina 1» e la pagina di boot; il pannello scelto si ricorda (`page_layout.dispositivo`); la cornice
  predefinita si sceglie solo lì; `framebuffer_device` tolto dal modello (il vecchio campo si accetta e si ignora);
- `adab8a65` **I2**: Configurazione → Progetto → Impostazioni, e una coda sola per ogni scrittura di `page_layout`;
- `29912c02` **L1**: la Logica in un ramo (funzioni, script, ricette), editor al centro con Controlla/Prova, la rinomina
  di una funzione segue i bottoni, il codice delle funzioni negli usi e nella rinomina dei tag, script scritti dal Salva
  solo se cambiati, avviso LVGL.

**Il TC620 non si aggiorna più da solo**: tolto il blocco `pilota` da `aggiornamento.yaml` (copia
`aggiornamento.yaml.prima-pilota-spento`). È sulla rc.4; la rc.5 la porta «Aggiorna ora» (prova `r5-agg`).

**Difetto noto, da correggere per primo**: dopo «rinomina funzione», Ctrl+Z riporta il nome vecchio sulle pagine ma non
sulla funzione (`renameFunction` usa `pushHistory`, che fotografa solo le pagine): i bottoni chiamano una funzione che non
c'è più. La correzione: la voce di cronologia porta anche le funzioni. Nel banco, n5 dice di non premere Ctrl+Z.

**Il collaudo, cosa guardare**: banco, gruppo «0 · il giro della 2.26.0-rc.5» (r5-agg, poi il giro della rc.4 mai fatto)
e gruppo «1 · Dal cloud · le novità della rc.5» (n1–n8, su un progetto usa e getta `prova-rc5`).

## ▶ Riprendere da qui — la 2.26.0-rc.4 pubblicata, il terzo giro sul TC620 (2026-11-07 sera, ufficio)

**`main` ha commit e due tag che origin non ha** (`2.26.0-rc.3`, `2.26.0-rc.4`): **il push aspetta il via del
maintainer**. Nessun ramo aperto. VPS: gateway **e** progetti su `288b305e-amd64` (rc.4); `rc-arm64` è la rc.4.

**Il giro della rc.3** (esiti in `tmp/collaudo/esiti-07-11-pomeriggio-rc3.json`): passano r3-log e r3-piutardi. Il resto
era falsato da **un mio errore sul VPS**: alla rc.3 avevo cambiato `Image=` nel quadlet ma non `--gateway-immagine`, e
l'IDE di CasaDomotica è rinato sulla **rc.2**. Ora la guardia `check_gateway_immagine.sh` lo impedisce. Corretti nella
**rc.4** (`eb4bad70`, ramo `fix/registro-log` mergiato ed eliminato):
1. **il log**: i messaggi a video (avvisi, conferme con la risposta, toast del viewer) vanno nel registro col target
   `schermo` (`POST /api/registro/schermo`); il registro riparte all'apertura di un progetto (riga `registro_riparte`,
   che svuota anche l'elenco dell'IDE); le righe arrivano a blocchi senza i doppioni delle riconnessioni; `-parola`
   esclude nelle caselle di filtro;
2. **le assenze**: la chiavetta Solarman perde una risposta ogni minuto o due — non era l'inverter spento. Un timeout
   ora si dice al terzo giro muto, il ritorno con la durata; assente da 5 min = interrogato ogni 60 s; la stessa caduta
   di sessione (tutti i protocolli) si riscrive solo dopo un'ora. **Livelli 2 e 3** (i tag Bad a ogni risposta persa,
   l'assenza prevista) nel seme che dal 17-12-2026 è il piano `docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md`, insieme alle sorgenti disattivabili;
3. **il deploy** chiede sempre prima di sostituire gli utenti di un pannello che ne ha (428 `utenti-sostituiti`);
4. **la pagina «Collaudo 2.26»** sul VPS: il momentaneo e le spie della luce 1 e 3 usavano true/false su tag
   zigbee2mqtt `string` (ON/OFF). Errore mio, il validatore lo segnalava. Corretta (copia `…prima-on-off-*`); arriva
   al TC620 col deploy di r4-deploy.

**Il collaudo, cosa guardare**: banco, gruppo «0 · il giro della 2.26.0-rc.4» — r4-agg (ricarica l'IDE nel cloud, poi
«Aggiorna ora»), r4-log, r4-deploy, r4-momentaneo, poi r3-critico, r3-lucchetto, r3-allarmi.

## ▶ Riprendere da qui — la 2.26.0-rc.3 pubblicata, il secondo giro sul TC620 (2026-11-07 pomeriggio, ufficio)

**`main` ha due commit e un tag che origin non ha** (`eb61de8f` le correzioni, `57af9904` la versione, tag
`2.26.0-rc.3`), più questo commit di documenti: **il push aspetta il via del maintainer**. Finché manca,
`check_release_coerente` dice «tag solo qui». Nessun ramo aperto.

**Il collaudo di stamattina** (banco, esiti in `tmp/collaudo/esiti-07-11-mattina-rc2.json`): sul TC620 aggiornato alla
rc.2 dal viewer passano F3.9, F3.12, F3.14, F3.16, L0.2 e G-ter 34. I difetti trovati, tutti corretti nella **rc.3**:
1. **i log del pannello non arrivavano all'IDE del cloud**: `/ws/remote/logs` senza il prefisso `/p/<azienda>/<progetto>`
   andava al gateway. Ora il prefisso c'è, la finestra staccata del log li riceve, e il registro dice lo stato del
   canale;
2. **«Aggiorna ora» dall'IDE dava «non raggiungibile» dopo 60 s**: il pannello risponde dopo l'istantanea dei dati
   (540 MB di storico). Ora 15 minuti, e l'IDE dice che sta copiando;
3. **il deploy ha portato un `admin` col cambio password obbligatorio** senza dirlo: ora un 428 `utenti-da-cambiare`;
   **il cambio si può rimandare** («Più tardi» per la sessione, «Non chiedere più» per l'Admin, nell'audit). Il CRA
   è un seme: [credenziali e CRA](docs/archive/2026-11-07-credenziali-cra.md). Il segno di `admin` in `users.yaml` di
   CasaDomotica nel cloud **non** è stato toccato;
4. **il momentaneo sul touch** (il TC620 disegna con Chromium in kiosk): solo eventi del mouse, la pressione lunga non
   mandava niente. Ora eventi pointer;
5. **l'elenco allarmi** senza «ACK tutti» e «metti a tacere»; **il comando critico senza accesso** dava «403» (il
   registro di audit del pannello lo conferma: scritture anonime alle 12:44 e 12:46, accesso alle 12:48);
6. il validatore segnalava come «senza tag» un bottone che chiama una funzione.

Non era un difetto: i bottoni del lucchetto scrivevano (linea 3 alle 12:53, linea 2 alle 12:54) ma la scheda mostrava
le luci, che dipendono dal generale. La pagina «Collaudo 2.26» sul VPS ha ora «Accedi» ed «Esci» e le spie di linea 2
e 3 (copia di prima: `Collaudo 2.26.yaml.prima-rc3-*`).

**Pubblicato**: immagini `2.26.0-rc.3` e `57af9904` arm64/amd64, `rc-arm64` spostato; il gateway del VPS gira
`57af9904-amd64` (quadlet di prima: `sws-gateway.container.prima-2.26.0-rc.3`), container di CasaDomotica ricreato.

**Il collaudo, cosa guardare**: il banco (porta 8471) apre col gruppo «0 · il giro della 2.26.0-rc.3»: `r3-agg`
(aggiornare dall'IDE, prima rifare «Connetti» con la password nuova di admin), `r3-log`, `r3-deploy` (deploy con la
casella degli utenti accesa → Annulla, poi senza), `r3-piutardi` (facoltativa: sostituisce gli utenti del pannello),
`r3-critico`, `r3-momentaneo`, `r3-lucchetto`, `r3-allarmi`; poi `tc-prest`, `tc-report`, `tc-sorgente`, il cloud e
l'ufficio come prima. **Il TC620 si aggiorna dall'IDE**: è la prova stessa.

Nuovo in Appunti: una PUT del viewer lascia scrivere chi ha il cambio password in sospeso (il socket no).

## ▶ Riprendere da qui — la 2.26.0-rc.2 pubblicata, domani il collaudo sul TC620 con CasaDomotica (2026-11-06 notte, ufficio)

**`main` = origin**, nessun ramo aperto. L0, F2 e F3 sono in `main` (`630a0f30`), insieme a:
- la correzione del collaudo F2.7 (una domanda aperta da Invio non si risponde da sola);
- gli sfondi dell'assistente: «Usa come base» in coda durante il turno; istantanea con attesa per inattività (30 s di
  silenzio, tetto 5 min) e viewer fermato a tempo scaduto; `SWS_AI_DEBUG=1`; `console.debug` `[chat]`;
- **l'assistente coi faceplate**: `leggi_faceplate`, `faceplates` nelle proposte, nel diff e nell'applicazione, e la
  regola generale del prompt «I gruppi di oggetti diventano faceplate» (`1e34abdf`).

**La release**:
- **`2.26.0-rc.2`** costruita e pubblicata (`f4627806`, arm64 + amd64, `rc-arm64` spostato);
- la `rc.1` è un tag mai costruito: la build è stata fermata per mettere dentro la regola dei faceplate;
- con una `-rc` le Novità stanno sotto la release a cui porta (`2.26.0`), non sotto «Unreleased»: lo vuole
  `check_novita`.

**Il VPS** gira la rc.2. Il quadlet di prima è `sws-gateway.container.prima-2.26.0-rc.2`; la copia maestra in
`deploy/vps/quadlet/` è aggiornata.

**CasaDomotica nel cloud** ha la pagina **«Collaudo 2.26»**: otto schede, gli allarmi e due istanze del faceplate
`collaudo_tapparella`. Aggiunti:
- il tipo `tapparella`;
- cinque variabili interne `collaudo.*`;
- l'allarme `collaudo_allarme`;
- la funzione `collaudo_saluta`.

Usa anche le luci del garage e le variabili demo del quadro; niente inverter. Il `project.yaml` di prima è accanto,
`project.yaml.prima-collaudo-2-26-*`. Validata con la rc.2 in un container usa e getta: solo i due avvisi falsi sui
bottoni-funzione, annotati in Appunti.

**Il collaudo, cosa guardare**:
- **il banco** (`python3 scripts/banco_collaudo/server.py` → `:8471`). Il gruppo **«TC620 di casa · CasaDomotica»** ha
  14 prove e comincia dall'aggiornamento alla rc.2 con «Aggiorna ora»: nel TC620 non sono entrato. Poi il gruppo cloud,
  con la pagina **Temperature** fatta dall'assistente (idea del maintainer: faceplate, sfondo, giorno/notte), e il
  gruppo «Solo ufficio» (certificati e deploy distruttivi, WP630);
- gli esiti di ieri sera sono in `tmp/collaudo/esiti-06-11-casa.json`, già lavorati;
- `esiti.json` è vuoto, pronto per domani.

**Dopo il collaudo**:
- se passa, la **2.26.0 vera**; poi si archivia il piano della Finestra di avviso;
- i difetti trovati diventano la rc.3.

## ▶ Riprendere da qui — L0, F2 e F3 sul ramo pushato, collaudo a metà col banco (2026-11-05 notte, theobroma)

**`main` = origin** (`afb40027`). **Tre rami annidati aperti**, uno dentro l'altro (regola «annidare»):
`fix/sandbox-python` (L0) → `feat/finestra-avviso-2` (F2) → `feat/finestra-avviso-3` (F3). Si mergia con **uno squash
solo del più interno** (`feat/finestra-avviso-3` contiene gli altri due), poi si eliminano tutti e tre.

- **L0, la sandbox Python**: `print`, `for`, `+=`, `a, b = …`, le comprensioni e `min`/`max`/`sum`/`list`/`dict`/
  `enumerate`/`any`/`all`/`sorted` sul pannello; i default dei parametri applicati dal runtime
  (`FunctionDef::argomenti`); un elenco solo dei nomi forniti (`NOMI_FORNITI`, rotta `GET /api/script/nomi`);
  `schema_python` e HOWTO §15. Revisione indipendente: il `print` di due script insieme si mescolava (scriveva in
  `sys.stdout` del processo) e `flush=True` falliva, corretti con un test che col codice vecchio fallisce.
- **F2**: deploy ed editor sulla Finestra di avviso; la catena del 428 in una funzione sola (`store/conferme428.ts`).
  Revisione indipendente: nessun difetto vero; due cose viste in `CampoTestoTradotto` (Esc salvava la bozza, il campo
  mostrava il testo vecchio durante la domanda) corrette in F3.
- **F3**: viewer (`guardedWrites` subito o con la Promise della risposta), console, le otto finestre fatte a mano sulla
  `Cornice`, guardia a zero e `no-alert` in ESLint. Le note su LVGL (password dei comandi critici, momentaneo critico)
  in `Appunti.txt`.
- I test di `sws-pyscript` con la sandbox vera si lanciano con un venv, e il percorso va **assoluto**:
  `PYTHONPATH=$PWD/tmp/venv-rp/lib/python3.11/site-packages cargo test -p sws-pyscript` dalla radice del repo (il venv è
  in `sws/tmp/`, si rifà con `python3 -m venv` + `pip install RestrictedPython`). Con quello relativo `cargo test`, che
  gira nella cartella del crate, non trova il venv e i test passano **senza** sandbox, senza dirlo (11-11-2026).

- **IDE 8460** ricompilato su `feat/finestra-avviso-3` (`2.25.2-12-g9af62644`, marchio Pixsys) e avviato **con la
  sandbox vera**: `PYTHONPATH=tmp/venv-rp/lib/python3.11/site-packages ./scripts/start_editor.sh`. Le voci L0 1–3 si
  possono provare anche lì, prima del pannello.
- La revisione di F3 ha trovato sette cose, corrette in `9af62644`: le due serie erano l'impulso del momentaneo
  critico (rilascio via socket che poteva arrivare prima della pressione) e la molla che non tornava a riposo se
  rilasciata durante la password.

**Il collaudo, cosa guardare**: le 16 voci della sezione «La serie L0 → F2 → F3» di
[`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md). L0 e F3 cambiano runtime e viewer: le voci del pannello
vogliono l'immagine nuova (la prossima versione, con le voci della 2.25.2 riportate in «Unreleased»).

**Il banco di collaudo** (chiesto dal maintainer per fare pulizia in fretta, «accettando piccoli rischi»): ora sta in
[`scripts/banco_collaudo/`](scripts/banco_collaudo/LEGGIMI.md) e viaggia con git. Si avvia con
`python3 scripts/banco_collaudo/server.py` → `http://<macchina>:8471`; gli esiti vanno in `esiti.json` accanto al server,
**fuori da git**: vanno letti e lavorati nella stessa sessione. Il giro del 05-11 in ufficio (40 voci su 71, gli esiti
grezzi in `tmp/collaudo/esiti-05-11-ufficio.json`, solo su theobroma) è già lavorato in `4c9d7460`:
- **archiviati** il [manuale rifatto](docs/archive/2026-10-19-manuale-rifatto.md) (T12–T14 e le schermate passano in M5
  del manuale pubblico) e **tre semi lasciati**: CasaDomotica versionata e separata (rimando in `CLAUDE.md` aggiornato),
  quando si libera una licenza, utenti nati sul dispositivo. Gli altri 19 semi giudicati **si tengono**;
- **spuntati** in COLLAUDI A-octies 1–3/5/6 e A-septies 2–3 (visti il 29-10), A-nonies 1–7, A-decies 3, F.20b (coperta),
  F.22, 2.25.1.11 (test unitario) e .13; G-ter ripulito; di F3.15 la chiusura con modifiche e la console;
- **Appunti**: l'IDE in inglese passa (resta una riga sulle lingue dei contenuti). **Gli sfondi non passano**: «Usa
  come base» risponde solo dopo vari clic e `istantanea_pagina` va in timeout (60 s) con cinque foto; il maintainer li
  riprova da casa, sul TC620.

**Restano 35 prove** in `scripts/banco_collaudo/prove.json`: 3 semi, 11 IDE (L0 1 e 3, F2 6–8, F3.15b, G-ter 34,
2.25.1.14, A-octies 4, A-decies 2, sfondi), 2 cloud (regole IA, `/api/history`), e 19 sul **WP630 dell'ufficio**
(senza deploy, con deploy, certificati). **Da casa** si fanno le prime tre parti: `/riprendi`, checkout di
`feat/finestra-avviso-3`, IDE con `./scripts/start_editor.sh` (per L0 serve RestrictedPython: vedi il LEGGIMI del banco),
poi il banco. I gruppi WP630 aspettano l'ufficio.

**Prossimo — rimandato dal maintainer il 05-11 sera («troppa roba, registra per dopo»)**: lo squash della catena in
`main` (un commit solo dal ramo più interno, `feat/finestra-avviso-3`), la build della **2.26.0** con le voci
«Unreleased» di `NOVITA.yaml` (tag alla costruzione), il VPS, il collaudo. **Su origin c'è solo
`feat/finestra-avviso-3`** (pushato il 05-11 notte con `/finalizza-giornata`): gli altri due rami sono suoi antenati e
restano solo su theobroma — si eliminano con lo squash. Nella serie restano M1, M2, I1, I2, L1–L3, M3–M5.

**Da chiarire**: il 05-11 sera il maintainer ha visto «più di 10K file cambiati da committare». Su theobroma git era
pulito (nessun repo annidato, reflog normale): non si sa ancora dove li vedesse (VS Code? la scheda Git di un progetto
nell'IDE?).

## Sessione precedente — 2.25.2 registrata senza immagine, tutto pushato (2026-11-05, theobroma)

**`main` = origin** (`c2db13ec`), tag `2.25.1` e `2.25.2` su origin. Nessun ramo di lavoro aperto.

- **2.25.1**: rilasciata stamattina (immagini, VPS alle 08:20). Collaudo in corso: esiti in
  [`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md), sezione «La 2.25.1» (7 voci confermate, 7 da fare:
  chat in finestra nel cloud, aggiornamento dall'IDE, lucchetto, allarmi all'avvio, cornici dei template, faceplate,
  assistente coi nomi tradotti).
- **2.25.2**: le correzioni del collaudo — slider sul pannello touch (non cambia pagina, tiene il dito: `touch-action`
  sul rettangolo SVG non fermava Chromium; niente riquadro al tocco), foto con l'opacità legata senza lampi né scatti
  (`<g>` stabile e `will-change: opacity`), chat e registro in finestra nel cloud senza 401 (`guscio_di`). **Per
  scelta del maintainer registrata senza immagine**: pannelli e VPS restano sulla 2.25.1, e le voci NOVITA della
  2.25.2 sono riportate in «Unreleased» per la prossima immagine. Il cambio di pagina col dito resta, fuori dagli
  slider (decisione del maintainer).
- **Sul WP630** gira una copia di prova della SPA della 2.25.2 dentro il container (`podman cp`): sparisce quando il
  container viene ricreato. Le regole di permesso per `ssh`/`scp` verso `pixsys@*.local` e `user@*.local` le ha
  scritte il maintainer in `.claude/settings.json`.
- **Disco di theobroma** pieno a metà giornata: liberati 147 GB dentro `~/sws` (cache incrementale, `target/debug`,
  archivi in `dist/`, cache della vecchia build QEMU, due cartelle di compilazione in `tmp/`). Tenuti `target/release`
  (lo usa la prova OpenPLC che gira da 15 giorni) e le cache delle immagini container.
- **Semi nuovi**: [build veloce e due portali](docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md); nello
  [stile sobrio](docs/archive/2026-11-14-stile-sobrio.md) la misura delle icone che non vale nelle barre dello stile VS
  Code. In `Appunti.txt`: la CI di GitHub rossa dal 05-10 al passo clippy.

**Pomeriggio (in `main`, non pushato: `4d918f75`, `b24193d7`)**, tutto collaudato dal maintainer:
- le barre dello stile VS Code seguono la «Dimensione icone» (il piano dello stile VS Code ha la sua sezione
  «Completamento»);
- il pannello destro senza selezione per gruppi (Pagina, Sfondo, Come finestra, Cornice, Faceplate) e le impostazioni del
  progetto nella finestra «Impostazioni progetto» (parte di I2, anticipata: nel piano dell'impostazione iniziale), con
  «Applica a tutte le pagine…» (nuovo, elenco da spuntare); 15 difetti trovati da una revisione indipendente e corretti
  prima del collaudo;
- la Finestra di avviso, primo passo di F1: il componente, `avviso`/`conferma`/`chiedi`/`scegli`/`modulo`, l'host in
  `avvia()`; le richieste aperte da un modulo gli stanno sopra.

- **F1 fatta e collaudata** (`eaef15c3`): le 40 chiamate di configurazione e boot nella Finestra di avviso, la guardia
  `check_finestra_avviso.sh` in STATICHE (65 chiamate restano, per F2 e F3).

`main` ha 4 commit che origin non ha (`4d918f75`, `b24193d7`, `96e361a7`, `eaef15c3`): il push va chiesto.

**Prossimo**, secondo la serie in `docs/plans/README.md`: **L0** (la sandbox Python: `print`, `for`, `+=`, i default dei
parametri), poi M1, M2, F2, F3, I1. Lo stile sobrio: sessione di plan, senza codice.

## Sessione precedente — 2.25.1 rilasciata, collaudo della mattina (2026-11-05, theobroma)

**Su richiesta del maintainer («fai il merge su main e rilascia l'immagine completa che poi collaudo») la catena è
mergiata prima del collaudo**: tre squash in ordine — C0 `814cbdd1`, T1 `16d7c390`, T2 `323d1c1c`, ognuno con
l'albero identico al ramo e il ramo eliminato — poi `chore(release): 2.25.1` (`02a5823b`) e il tag annotato `2.25.1`.
Nessun ramo di lavoro aperto. DoD sul `main` con la versione nuova: tutto verde (vitest 2043, cargo test, clippy,
fmt, lint, build), e delle guardie statiche l'unica rossa è «tag di versione che origin non ha: 2.25.1».

**Niente pushato.** `main` è avanti di cinque commit su origin (`43fb7dab` della documentazione del VPS e i quattro di
oggi) e il tag `2.25.1` è solo locale: `check_release_coerente.sh` resta rosso finché non si pusha. Il push va chiesto.

**Immagini**: `2.25.1-arm64`, `2.25.1-arm64-generic`, `2.25.1-amd64`, `02a5823b-*`, e spostati `latest-*` e `rc-*`.
Archivi in `dist/`. Costruite da un worktree sul tag con le **cache di compilazione spostate** (`mv`, non copiate:
27 GB, e il disco ha 9 GB liberi) dal checkout al worktree e poi riportate: 16 minuti il runtime aarch64, 5 il viewer,
16 l'x86_64, contro i ~50 della 2.25.0 partita da cache vuote. Il builder aarch64 si è ricostruito lo stesso (2,6 GB
di immagine orfana tolti dopo).

**VPS sulla 2.25.1 dalle 08:20** (`deploy/vps/STATO.md`): healthy, radice, `/health`, `/api/identita/stato` 200,
tunnel del `tc620-garage` riaperto. Il `wp630-ufficio` non si è ricollegato: in rete non risponde nemmeno al nome
(spento?). Ripiego la `2.25.0-amd64`, tolta la `2.24.1-amd64`. IDE 8460 rifatto su `main`, marchio Pixsys.

**Il collaudo, cosa guardare** (le tre sessioni sono nella stessa immagine):
- **C0**: nel cloud la chat e il registro aperti in una finestra a parte parlano col progetto; «Pagina iniziale» e le
  altre scelte di pagina mostrano il nome; «Montagna» sul WP630 non rallenta (rimisura: chiedere prima di entrare
  in SSH);
- **T1**: il lucchetto «🔒 <ruolo>» nell'angolo dei comandi che il ruolo non può usare, sul web e sul pannello (pagina
  Sicurezza di `homeassistant-pro`: «🔒 Operator» sul cancelletto, «🔒 Supervisor» sulla tapparella del garage);
  i sei template di T1 con la cornice; le variabili strutturate senza allarmi falsi all'avvio;
- **T2**: gli altri dieci template con la cornice e i faceplate (foto LVGL in `tmp/verifica-template/`), l'assistente
  IA che riconosce le pagine col nome tradotto, il selettore dell'istanza annidata in un faceplate.

**Build più veloce in sviluppo — domanda del maintainer, salvata come seme** insieme ai due portali (stabile e di
sviluppo): [`docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md`](docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md). La 2.25.1 ha preso 60 minuti: **19 per ricostruire il builder aarch64**, che non
serviva, 16 + 5 + 16 di cargo, 3 di immagini e push. Il builder si rifà perché il suo stadio `sysroot`
(`Containerfile.aarch64-cross.builder:45`) è un'immagine senza nome: la pulizia delle immagini podman la cancella
(`clean_disk_space.sh:111` e la memoria «immagini vecchie»), e fino al 28-10 il builder prendeva un minuto. Anche
il 05-11, dopo la build, l'ho cancellata io: la prossima build arm64 ripaga i 19 minuti. Le proposte, dalla più
piccola: nome allo stadio sysroot e toolchain Rust fissata; un worktree di build fisso con le sue cache; la SPA
copiata nel gateway senza immagine per i giri solo React; immagini `dev-<sha>-<arch>` di una sola architettura che
non spostano `latest`/`rc`; le due architetture in parallelo; un profilo cargo leggero solo per le immagini di
sviluppo. Trovato per strada: `build_containers_all.sh --no-rust` (documentato in HOWTO §5) pubblica l'arm64 con la
SPA **vecchia**, perché in `build_container.sh` la `pnpm build` sta dentro il blocco Rust.

**Dopo il collaudo**: le anomalie che trova diventano una 2.25.2; poi **F1**, la Finestra di avviso (prima riga della
serie in `docs/plans/README.md`). Residui in `docs/plans/Appunti.txt` (voci del 04-11, T1 e T2): testo libero
web/LVGL, difetti LVGL visti nelle foto, la finestra «Pompa» che mostra «{nome}», i comandi del nebulizzatore,
l'assistente che propone faceplate; il manuale T09–T11 e il capitolo 04 righe 465-466 sono nella lista di M5.

## Sessione precedente — menù IA, sfondi in due passi, template «Montagna»; catena mergiata (2026-11-04 pomeriggio, theobroma)

**Su `main`, squash-mergiati in ordine** su richiesta del maintainer («finito fai il merge con squash e pubblichi le
immagini»): `feat/assistente-sinottici` (l'assistente che disegna i simboli e compone il sinottico, F0–F4),
`fix/ci-verde` (la CI verde) e `feat/ia-un-modello-per-scopo`. I rami locali sono cancellati; **su origin restano
`feat/assistente-sinottici` e `fix/ci-verde`** e `main` non è pushato: il push non era fra le richieste.

**Cosa c'è di nuovo** (piano archiviato `docs/archive/2026-11-04-un-modello-per-ogni-scopo.md`):
- **menù IA** nel pannello laterale (✨; stile VS Code: icona viola in fondo): Assistente (chat accanto o in una
  finestra), Fornitori e chiavi (Anthropic, Kimi, OpenAI, «Prova la chiave»), Un modello per scopo (assistente, disegno
  dei simboli, traduzione, sfondi), Regole del progetto (`project.ai`). Via le voci della chat dal menu ☰;
- **sfondi in due passi** con gpt-image-2: `genera_sfondo` fa solo basi, la persona sceglie con «Usa come base» in
  chat, `varia_sfondo` cambia solo la luce. Le foto entrano in `images/` al Salva;
- **LVGL**: le foto negli oggetti `image` ora si vedono (prima segnaposto 500×500, anche nelle istantanee
  dell'assistente: era la causa vera delle «foto invisibili»);
- **template «Montagna — fotovoltaico e idroelettrico»**: le pagine composte da Opus 5.5 e da Kimi K3.1 Pro sulla stessa
  richiesta (confronto: Opus 1,62 $ e più pulito, si ferma a chiedere; Kimi ≈1,27 $, non si ferma mai — ora lo strumento
  lo impone), tre foto in dissolvenza sull'ora simulata, e la pagina *Lago* con le due foto della prova vera e un
  **cursore giorno/notte**, provato sul web e su LVGL (`tmp/verifica-lago/`, solo su theobroma);
- **difetti trovati provando**, tutti corretti: tabella lingue persa al Salva di una proposta, pagine col nome tradotto
  (404 dell'istantanea), viewer LVGL vecchio nelle istantanee, Kimi che non si ferma alle bozze; e i **19 rilievi
  della revisione** (`d5daa85b`).

**Semi nuovi**: `2026-11-04-stile-sobrio.md`, `2026-11-04-finestra-di-avviso.md`,
`2026-11-04-impostazione-iniziale-del-progetto.md`, `2026-11-04-logica-unificata.md`.

**Da fare col maintainer**: il collaudo sull'immagine; le regole del progetto in CasaDomotica (proposta in
`docs/plans/Appunti.txt`); il push di `main` e la pulizia dei due rami su origin.

## Sessione precedente — CI verde in locale, su due rami annidati (2026-11-04, ufficio)

**Si riparte da `fix/ci-verde`** (su origin), che sta sopra `feat/assistente-sinottici` e contiene tutto:
`./scripts/session_start.sh`, poi `git checkout fix/ci-verde`. Scelta del maintainer: **annidato**, quindi `main` resta
rosso in CI finché il ramo dell'assistente non viene mergiato (la CI gira solo su `main`). `main` su origin ha lo STATUS
del mattino (`f53b1b1a`), che indica ancora `feat/assistente-sinottici`: vale questo blocco.

**La mail della CI** (04-11-2026, tre job rossi da settimane) — corretto su `fix/ci-verde`:
- TS lint: due hook rinominati `use…` (`f81c1a01`);
- Rust lint: `cargo fmt` su tutto il workspace, commit solo di formattazione (`68267a0c`; `synoptic_schema.rs` è
  `#[rustfmt::skip]` perché generato), clippy `-D warnings` (`b463d53f`: correzioni meccaniche, `allow` motivati, un
  commento orfano e due rami identici in `fonte_autenticazione`);
- Rust audit: aggiornati rustls, quinn-proto, webpki-roots, ctutils, rustls-webpki 0.103 (`c1f50fd9`); ignorati col
  motivo zip 2.4 (mai `extract()`) e rustls-webpki 0.102 di rumqttc. La salita a zip 9 è negli Appunti;
- la skill `/finalizza-giornata` ora fa gli stessi controlli della CI prima del push (`852a4f72`, passo 3b).

**Il lavoro dell'assistente** è quello del blocco qui sotto (F0–F4 su `feat/assistente-sinottici`), con in più due
correzioni del 04-11: le istantanee del banco di prova ora disegnano i simboli (`b8ca799e`, il runtime di prova partiva
senza `--www`) e un attributo ripetuto in una descrizione è un errore invece di un SVG non valido (`e3368fcd`).

**Prossimo passo**: invariato — rifare il banco «tubi d'acciaio» quando il budget del progetto Moonshot è alzato (oggi
Kimi risponde 429), poi F5–F7 del piano. Per avere `main` verde in CI: il collaudo del maintainer e il merge della catena.

## Sessione precedente — l'assistente disegna i simboli e compone il sinottico, ramo a metà (2026-11-04, ufficio)

**Un ramo aperto, su origin: `feat/assistente-sinottici`** (scelta del maintainer: «push del ramo, niente merge»).
Dall'altra macchina: `./scripts/session_start.sh`, poi `git checkout feat/assistente-sinottici`. Il piano è
[`docs/archive/2026-11-03-assistente-genera-simboli-e-sinottici.md`](docs/archive/2026-11-03-assistente-genera-simboli-e-sinottici.md)
(la sezione «Avanzamento» in fondo dice fase per fase cosa c'è).

**Fatto** (definition of done verde su ogni commit, nessun collaudo del maintainer ancora):
- **F0** `6a702496`: tetto di spesa per conversazione (10 $, Preferenze o `SWS_AI_TETTO_USD`), spesa in chat, cache su
  tutta la conversazione, 64000 token per turno, resoconti `SWS_AI_MISURE`;
- **F1** `8c74764e`: la descrizione di un simbolo e il compilatore Rust `sws-core/src/simboli_prj.rs`, identico byte per
  byte a `genera.py` sui 195 simboli (fixture `tests/fixtures/simboli-descrizioni.json`);
- **F2** `3f67d3d2`: i simboli `prj:` nel progetto (`Project.simboli`), rotte `/api/project/simboli/…`, web, LVGL,
  validatore, avviso al deploy, `check_simboli_lvgl.sh --simboli`;
- **F3** `aef482bd`: strumenti `cerca_simboli`, `schema_simbolo`, `bozza_simbolo`, banco delle bozze, istantanea di una
  pagina non proposta e tavola delle bozze, prompt del sinottico intero;
- **F4** `0a48a5bb`: la chat mostra miniature e istantanee; tipi e simboli nel diff e nel Salva;
- correzioni trovate provando: simboli grandi tagliati a 500 px sul pannello LVGL (`e4842c02`), istantanee senza
  simboli perché il banco di prova partiva senza `--www` (`b8ca799e`), attributo ripetuto = SVG non valido
  (`e3368fcd`); default Anthropic `claude-opus-5-5`.

**Revisione col maintainer delle prime bozze** (decisioni, nel piano): 1) alzare la libreria → seme
`docs/plans/semi/2026-11-03-libreria-simboli-piu-ricca.md` (anche per simboli grandi mezzo schermo HD); 2) banco con
`kimi-k3.1-pro`; 3) vocabolario più largo (nel seme) **e** SVG libero (F7, ora richiesta); 4) dopo la tavola delle bozze
l'assistente si ferma e la persona dice quali rifare.

**Misure del banco «tubi d'acciaio»** (IDE di prova :8761, solo Kimi su questa macchina): `kimi-k3` 15 min, 1,01 $,
9 simboli, pagina da 37 oggetti; `kimi-k3.1-pro` 19 min, ≈2 $, 7 simboli + 3 di libreria, pagina da 56 oggetti. Le
pagine composte **non le ha ancora viste nessuno** (le istantanee erano vuote per il difetto `--www`, ora corretto).

**Blocco**: Kimi risponde 429 «exceeded the consumption budget» — il progetto Moonshot ha raggiunto il suo tetto di
consumo; il maintainer lo alza nella console Moonshot. Senza, niente prove vere.

**Prossimo passo**: rifare il banco (vedere la pagina vera in chat), poi F5 (copione dell'agente finto
`tests/ai/sinottico-tubi.json` + e2e), F6 (planimetria e banco casa), F7 (SVG libero).

**Solo su questa macchina (`ufficio`)**, in `tmp/ai-sinottici/`: `ide.sh` (IDE di prova :8761 con la chiave Kimi di
`.run-editor` copiata), `conversa.cjs` (guida una conversazione intera da un file di coda, con foto), `scatta.sh`
(foto LVGL di una pagina con simboli), le foto delle prove; i resoconti in `tmp/ai-misure/`.

## Sessione precedente — catena del manuale collaudata e mergiata, WP630 su 2.24.1 (2026-11-03 pomeriggio, theobroma)

**Si riparte da `main`, nessun ramo aperto** né qui né su origin: i quattro rami della catena sono stati collaudati sul
WP630, squash-mergiati in ordine e cancellati.

| Squash | Cosa |
|---|---|
| `cf6abae5` | il «＋» della tabella Modbus propone il tipo dall'area |
| `0d328c65` | `verifica_mappa` si ricollega dopo un guasto di trasporto |
| `4413126f` | la logica PLC del progetto si scarica e si ricarica dall'IDE |
| `54b812ae` | manuale T01–T11, template «OpenPLC — impianto di prova» e le correzioni trovate collaudando |

**Corretto oggi collaudando** (tutto dentro `54b812ae`, ognuno col suo test):
- deploy: i nomi di progetto con caratteri non ASCII («—») si codificano in UTF-8 — prima il DELETE dava 404;
- la logica PLC si scarica compressa (Deflated), non più 3× più grande di quella caricata;
- il deploy avvisa nel log quando le sorgenti di un progetto da template non partiranno sul pannello
  (`sorgenti_da_rivedere`: si confermano in Comunicazione con «Salva», poi si rifà il deploy);
- i messaggi di log rimandano a «Comunicazione», non al vecchio «Configurazione → Sorgenti»;
- **Tag**: la riga di una foglia (▸ su `pompa1`) dice chi la può scrivere («scrive: Operator (predef.)») e un clic apre
  Tipi sul membro, con le impostazioni avanzate aperte. Il ruolo di scrittura di un membro sta nel tipo, non nell'istanza.

**WP630** su **2.24.1** con OpenPLC v4 e discovery UDP 33333 (verificato da theobroma e dall'Editor su Windows).
Collaudi passati: discovery e deploy dall'Editor, 22b (logica nel progetto, `program.st` identico), «＋» su coil,
cambio password obbligatorio sul viewer. Sul WP630 la logica e le credenziali di OpenPLC stanno in `/data/user/openplc/`.

**Piani nuovi su `main`**:
- `docs/plans/2026-11-03-manuale-pubblico.md` — **piano d'esecuzione**, il prossimo lavoro naturale: manuale su
  `sws.soligo.net/manuale/`, crawler IA bloccati, letture contate in console, link nel login e menù Aiuto nell'IDE;
- `docs/archive/2026-11-03-assistente-genera-simboli-e-sinottici.md` — seme: l'assistente IA che disegna i simboli del
  progetto e compone una pagina;
- semi del ramo del manuale: LVGL 9.3 e runtime come eseguibile unico.

**In Appunti**: una finestra dedicata a OpenPLC nell'IDE (con le credenziali, oggi non si vedono né si azzerano);
il ruolo di scrittura per una sola istanza.

**Ancora aperto, senza risposta del maintainer:**
1. il lucchetto «serve Supervisor» sugli oggetti disabilitati dal ruolo (oggi solo opacità 0,45: il form «Parametri»
   del template sembra illeggibile) — subito o in Appunti?
2. il ▸ delle variabili strutturate in Tag poco visibile;
3. TC620 di casa da aggiornare alla 2.24.1 («Aggiorna ora»);
4. dal manuale: T12 cloud, T13 aggiornamento, T14 EtherNet/IP (OpenPLC v4 non lo ha), schermate in stile VS Code,
   i rilievi in `tmp/tutorial/RILIEVI.md` (solo su theobroma); mancano T12–T14 e l'indice della Parte II in `MAIN.md`.

**Nessuna immagine nuova**: tutto questo è in `[Unreleased]`. La prossima release porta le voci di `NOVITA.yaml`
scritte oggi (tag solo quando si costruisce).

## Sessione precedente — manuale Parte II (tutorial T01–T11) e template OpenPLC, su quattro rami annidati (2026-11-03 mattina)

**Quattro rami aperti, annidati in catena e tutti su origin** (scelta del maintainer: «push di tutti e quattro»).
Nessuno è mergiato, perché aspettano il collaudo. Dall'altra macchina: `./scripts/session_start.sh`, poi
`git checkout docs/manuale-tutorial` (contiene tutta la catena).

| Ramo | Cosa | Collaudo |
|---|---|---|
| `fix/quick-create-tipo-dall-area` | il «＋» della tabella Modbus propone il tipo dall'area (bool su coil/discrete/bit, il formato del filo, f64 solo con una scala) | crea un registro su un coil |
| `fix/verifica-mappa-si-ricollega` | `examples/verifica_mappa.rs` si ricollega dopo un guasto di trasporto e conta le riconnessioni | — |
| `feat/logica-plc-dall-ide` | Scarica/Carica della logica OpenPLC del progetto dall'IDE (`LogicaPlcDelProgetto`) | `COLLAUDI_IN_SOSPESO` 22b |
| `docs/manuale-tutorial` | `docs/manual/T01…T11`, eseguiti e fotografati contro il laboratorio `examples/laboratorio/`, il template `openplc-laboratorio` (`a7094c6c`) e le correzioni trovate strada facendo | sotto |

**Le correzioni sul ramo del manuale**, ognuna col suo test:
- OPC UA cifrato: l'endpoint si sceglie da GetEndpoints (`b9100349`);
- le variabili di disponibilità non si perdono più al salvataggio, e MQTT non ripubblica a ogni lettura (`c0650c7c`);
- clipPath unici nei simboli (`533d25e5`), e l'editor non ridisegna più di continuo (`7692f27a`);
- TagInput: Invio/Tab tengono il testo esatto; la cornice proposta si salva prima di diventare predefinita
  (`a5031799`);
- livello e decimali dal tag, il LED è un cerchio sul lato minore, la card S7/EnIP come le altre (`a46dd176`);
- il menu della condizione allarme legge `bool_true`/`bool_false` (`e9fa7d50`);
- **sicurezza**: un utente con cambio password obbligatorio non comanda dal pannello finché non la cambia
  (`416bd4f5`).

**Due semi nuovi su `docs/manuale-tutorial`**: LVGL 9.3 e il runtime come eseguibile unico per i TY.

**Definition of done**: tutto verde sull'ultimo commit (cargo check e test, pnpm build, vitest 2009, 52 guardie).
Manca la conferma del maintainer.

**Domande aperte, fatte al maintainer il 03-11 e ancora senza risposta:**
1. **T12, il cloud**: abbinare un runtime di prova al VPS di produzione, o scrivere il capitolo senza eseguirlo?
2. **T13, l'aggiornamento**: usare il TC620 di prova (serve l'SSH), o descriverlo senza eseguirlo?
3. **T14, EtherNet/IP**: OpenPLC v4 non lo ha. Toglierlo o sostituirlo (per esempio con script o variabili calcolate)?
4. **Schermate in stile VS Code**: rifare quelle del tutorial alla fine del tutorial, e quelle dei capitoli 01–18 in
   un ramo a parte?
5. **Rilievi aperti** (`tmp/tutorial/RILIEVI.md`, solo su questa macchina):
   - un'istanza prende `data_type: float`;
   - una variabile sconosciuta viene creata in automatico come f64;
   - il pannello chiede conferma prima del login;
   - le parti fisse del pannello sono in inglese («Change password», «Confirm the command?»).

**Mancano ancora**: T12–T14, l'indice della Parte II in `MAIN.md`, lo stato del piano
`docs/archive/2026-10-19-manuale-rifatto.md`.

**Per rieseguire i tutorial**, gli script Playwright sono in `tmp/tutorial/` (`passo.cjs`, `viewer.cjs`,
`pubblica.py`) e restano solo su questa macchina. Il laboratorio si rialza con `examples/laboratorio/laboratorio.sh
avvia && … carica`. A fine sessione sono stati fermati IDE di prova, pannello e container.

**Da prima, ancora da fare**: aggiornare WP630 e TC620 di casa alla 2.24.1 (vedi il blocco sotto).

## ▶ Riprendere da qui — rilasciata la 2.24.1 (2026-11-02 sera, theobroma)

**Si riparte da `main`, nessun ramo aperto** (né qui né su origin: tolti anche `fix/zip-compresso` e `fix/colore-fluido`).

- **Release 2.24.1** (`b4406b04`, tag annotato `2.24.1`, `main` e tag su origin). Immagini su ghcr: `2.24.1-arm64`
  (con `latest-arm64`, `rc-arm64`, `-generic`) e `2.24.1-amd64` (con `latest-amd64`, `rc-amd64`). Contiene i quattro
  squash del giorno: template «Slider — stili e modi», unità del tag fino agli oggetti (piano in archivio
  `2026-11-02-unita-dal-tag.md`), ricerca in testa alle colonne e trascinamento fluido, quaranta simboli della casa
  con parti vive in Collegamenti e le correzioni (deploy e libreria dei simboli, OpenPLC 33333/udp, Container, nomi di
  pagina tradotti, tubo), più il riabbinamento dal cloud (`97afc337`).
- **VPS** su `2.24.1-amd64` (ripiego `2.24.0-amd64`), immagini vecchie tolte. **theobroma**: tolte tutte le immagini di
  SWS tranne la 2.24.1 e i builder, e gli archivi in `dist/` fino alla 2.23.7 (resta `sws-runtime-2.24.1-aarch64`).
  IDE 8460 sulla 2.24.1.
- **Da fare**:
  1. **WP630**: era spento (17:30). Va aggiornato alla 2.24.1 e ripulito: `podman pull rc-arm64`, installer estratto
     dall'immagine, `./install-container.sh --pull ghcr.io/soligolab/sws-runtime:rc-arm64 --con-openplc` (ricrea
     OpenPLC con la 33333/udp: **il programma va ricaricato dall'Editor**), poi `podman rmi
     localhost/sws-runtime:2.23.7-arm64`. Il maintainer ha autorizzato l'SSH per questo.
  2. **TC620 di casa**: «Aggiorna ora» dal pannello o dal cloud (canale stabile), poi verificare che il deploy non
     dica più «senza libreria».
  3. CasaDomotica coi simboli nuovi, col maintainer.

## ▶ Riprendere da qui — rilasciata la 2.24.0, inverter Solarman e pagina Energy (2026-11-02)

**Si riparte da `main`, nessun ramo aperto.** Il maintainer ha visto la pagina Energy con i dati veri dell'inverter
ZCS di casa e ha chiesto la release e l'aggiornamento di CasaDomotica con lo storico acceso.

- **In `main`**: squash di `feat/inverter-solarman` (trasporti Solarman V5 e RTU su TCP, blocchi, plausibilità, testi,
  diagnostica, catalogo inverter, pubblicazione MQTT, `verifica_mappa`, simbolo `lib:building/house`, unità e decimali
  dalle foglie), poi `chore(release): 2.24.0`. Piano archiviato: `docs/archive/2026-11-01-inverter-solarman.md`;
  seguito nel seme `docs/plans/abbandonati/2026-11-02-inverter-sunspec.md` e in `docs/plans/Appunti.txt`.
- **CasaDomotica** (sul VPS): sorgente `inverter-zcs` (192.168.1.29:8899, Solarman, seriale 1786079474), variabile
  `inverter` con storico, pagine `energy` (sotto Home) ed `energy_dati` (finestra). Nel cloud la sorgente va in
  timeout come le altre di casa: legge **dal pannello di casa** dopo il deploy.
- **Un client alla volta sulla chiavetta**: l'integrazione solarman di Home Assistant è spenta (scelta del
  maintainer). Se HA deve vedere l'inverter, lo legge da SWS via MQTT (HOWTO 31).
- **Da guardare di giorno**: il segno di `grid_power` in immissione e di `battery_power` in carica (Appunti).
- **Immagini** `2.24.0-arm64` e `2.24.0-amd64` su ghcr (con `latest-*` e `rc-*`). **VPS**: gateway e CasaDomotica
  su `2.24.0-amd64` (`d59a4b0d`), copie di sicurezza in `~/sws-vps/backup-prima-di-2.24.0/` (quadlet, project.yaml,
  synoptics); l'inserimento è stato fatto con `~/sws-vps/lavori/energy-2026-11-02/inserisci.py`.
- **Prossimo passo, del maintainer, dal pannello di casa**: «Aggiorna ora» alla 2.24.0, deploy di CasaDomotica dal
  cloud, poi i tubi dalle bocche della casa ai carichi (`presa.televisione`…). Dopo: controllare a schermo la pagina
  Energy e i contatori `inverter-zcs.diagnostics.*` nei primi giorni.
- Lavoro di prova in `tmp/inverter/energy/` (generatore della pagina, anteprima — spenta —, istantanee).

## ▶ Riprendere da qui — rilasciata la 2.23.8 (2026-11-01)

**Si riparte da `main`, nessun ramo aperto.** Il maintainer ha approvato lo stile VS Code insieme al pannello
proprietà rivisto e ha chiesto la release stabile.

| Commit su `main` | Cosa |
|---|---|
| `7e7f4996` | lo slider senza tag è inerte, web e LVGL |
| `12ac91b9` | il bordo del pannello proprietà segue il mouse |
| `6ed92fa2` | l'IDE in stile VS Code (disposizione accanto alla Classica) |
| `6ff53ef4` | pannello proprietà per frequenza: tre rami, striscia fissa, Collegamenti, Parametri divisa, filtro |
| `b64edd82` | `chore(release): 2.23.8`, tag `2.23.8` |

- **Immagini**: `2.23.8-arm64` e `2.23.8-amd64` su ghcr, con `latest-*` e `rc-*` spostati (canale stabile e di prova).
- **VPS**: gateway e CasaDomotica su `2.23.8-amd64`; ripiego `8f204595-amd64`, quadlet di prima in
  `~/sws-vps/backup-prima-di-2.23.8/`.
- **NOVITA 2.23.8**: una voce nuova per l'IDE; due voci dello slider unite per restare entro le 15.
- **Piani archiviati**: `2026-10-31-ide-stile-vscode.md`, `2026-11-01-pannello-proprieta-per-frequenza.md`.
- **Da fare**: il pannello di prova (TC620) non è stato toccato: si aggiorna da Configurazione → Istanza → Device →
  «Aggiorna ora» (`latest-arm64`). Su origin restano i rami `fix/zip-compresso` e `fix/colore-fluido` da eliminare.

## ▶ Riprendere da qui — ZIP compresso, selettori colore, Ctrl+Z, campi numerici in `main` (2026-10-31, ufficio)

**Si riparte da `main`.** Nessun ramo aperto in locale. Quattro squash, tutti collaudati dal maintainer sul cloud:

| Commit su `main` | Cosa |
|---|---|
| `8d7a66bc` | l'importazione legge anche gli ZIP compressi (Deflate) |
| `3d190480` | i selettori colore (CampoColore e i 18 a mano, `SelettoreColore`) scrivono al massimo ogni 100 ms |
| `80a51a40` | Ctrl+Z annulla una modifica e non un tasto (unione a 1,5 s); la molla dello slider senza scatto |
| `8f2dbc11` | il «-» da tastiera nei 105 campi numerici (`CampoNumero`, guardia `check_campi_numerici.sh`) |

- **VPS**: gateway su `aa5317d8-amd64` (contenuto di `8f2dbc11`), copie di sicurezza in
  `~/sws-vps/backup-prima-di-76aecffb/` (identità, registro, quadlet). Le immagini vecchie (2.15.0…2.23.5) sono
  ancora lì: toglierle è stato negato dal classificatore, da fare dopo l'ok del maintainer.
- **Su origin** restano i rami `fix/zip-compresso` e `fix/colore-fluido` (pushati a metà giornata): vanno eliminati
  col prossimo push.
- Il TC620 è su `2.23.8-rc.1` e resta abbinato a `sws.soligo.net` (il «caricamento fallito» non era un errore).

### Da fare

1. **Fase 7 dello slider in CasaDomotica**: servono dal maintainer le luci dimmerabili, la posizione delle tapparelle,
   setpoint e temperatura del termostato. Lo slider di prova `mvw9aukjek0im` sulla Home non ha tag (vedi sotto).
2. **Slider senza tag**: oggi a runtime si lascia trascinare e ricade al minimo senza dire niente; proposto di
   mostrarlo inerte con un avviso.
3. **Pannello proprietà allargato a trascinamento**: ridisegna tutto l'editor a ogni pixel (da misurare se lento).
4. **SMTP per azienda**: oggi nessuno la userebbe (inviti assenti, posta dei progetti dal container); rimandata
   finché non c'è un uso concreto — tre domande nel messaggio del 31-10 (uso, precedenza, conservazione password).
5. La release vera **2.23.8**; `abbinaPannelloCloud.test.tsx` da tenere d'occhio.

## ▶ Riprendere da qui — lo slider fasi 1-6 e il resto del ramo C sono in `main` (2026-10-30 sera, ufficio)

**Si riparte da `main`.** Il maintainer ha provato il progetto `collaudo-slider` in locale (IDE 8460 e runtime
7443/7444) e ha approvato: «Funziona bene, approvo». Sette squash su `main`, controllo degli alberi, rami locali
eliminati. **Niente è pushato da questo squash**: su origin restano i sette rami remoti della catena e il tag
`2.23.8-rc.1` (che punta alla vecchia punta del ramo, contenuto identico a `bb1b4285`), da eliminare col prossimo push.

| Commit su `main` | Cosa |
|---|---|
| `cfcbeea7` | slider fase 1: difetti e parità web/LVGL |
| `0b2d1a10` | ramo C: inattività, chiusura dell'account, registrazioni mai confermate, registro 12 mesi, journal del VPS (da applicare) |
| `35a04872` | slider fase 2: disegno SVG, puntatore e tastiera, geometria gemella |
| `71f1621e` | slider fase 3: pillola, piastra con icone, ISA-101, opacità |
| `d54ef33a` | slider fase 4: tacche, aggancio, bande |
| `533e76a7` | slider fase 5: bipolare e PV |
| `bb1b4285` | slider fase 6: molla, attesa su LVGL, progetto di collaudo, versione 2.23.8-rc.1 |

- **Immagine**: `2.23.8-rc.1-arm64` pubblicata, `rc-arm64` spostato; il TC620 si è aggiornato da solo. Backup del TC620
  di prima: `/data/user/sws-backup/2026-10-30-prima-della-2.23.8-rc.1/` (progetto, storico, config, immagine 2.23.7
  ritaggata `prima-della-2.23.8-rc.1`). Nessuna immagine amd64: il gateway del VPS è ancora sulla 2.23.7.

### Da fare

1. **Push** di `main` ed eliminazione dei sette rami remoti (`/finalizza-giornata`).
2. ~~Il caricamento del progetto sul TC620 non è riuscito~~ — **non era un errore** (31-10): il TC620 è abbinato a
   `sws.soligo.net` e il maintainer non ha voluto staccarlo per caricarci il progetto dall'IDE locale.
3. **Importazione ZIP**: accettava solo archivi non compressi (`Stored`). Corretto il 31-10 sul ramo
   `fix/zip-compresso` (feature `deflate` di `zip` in `sws-web`, test `uno_zip_compresso_si_legge`), in attesa di
   collaudo.
4. Slider fase 7 (CasaDomotica, dal cloud col maintainer, serve l'immagine amd64 sul gateway); ramo C punto 4 (SMTP
   per azienda); la release vera 2.23.8.
5. `abbinaPannelloCloud.test.tsx`: rosso una volta su tre giri (tempo), da tenere d'occhio.

## ▶ Riprendere da qui — chiusura del 30-10-2026: la catena e OpenPLC in `main`, tutto pushato (theobroma)

**Si riparte da `main`.** Nessun ramo aperto, né qui né su origin (i sei rami remoti della catena eliminati col push).

- **La catena dei cinque rami annidati** è in `main` dopo il collaudo sul WP630 (dettagli nella sezione sotto):
  login LVGL, prova del socket, planimetrie rami 1-2, registrazione/PIN/«ricordami» con le correzioni del collaudo
  (sessione, immagini, cornice della planimetria, logo nel tema chiaro, installazione pulita).
- **OpenPLC sul pannello** (`1826e9ea`, piano in archivio
  [`2026-10-20-openplc-sul-dispositivo.md`](docs/archive/2026-10-20-openplc-sul-dispositivo.md)): container
  persistente (`--restart always`, `podman-restart.service`), porte sulla rete (8443, 1502, 10102, 14840),
  installabile dall'IDE (riquadro «OpenPLC sul pannello» nella Connessione, casella «Installa anche OpenPLC») e dalla
  guida del cloud. Collaudato dal maintainer: Editor da Windows senza tunnel, programma caricato, `soglia_alta` = 900
  letto da SWS via Modbus. Riavvio vero col programma in RUN, provato via SSH.
- **Piani**: in archivio sessione scaduta, planimetrie 3D, corpi LVGL, impianto dal dispositivo, OpenPLC. Nuovi: il
  piano della **revisione dello slider** (sette fasi, `fc17f237`) con due semi, e — da un'altra sessione sullo stesso
  checkout — **SWS solo LVGL sui Tiny TY** (`ef962d07`, da iniziare dopo il 04-11).
- **Appunti** nuovi: il tempo reale di OpenPLC senza root (drop-in di `user@1000`, finché PixsysOS non lo mette); la
  logica di OpenPLC nel progetto dall'IDE; il tipo del tag creato col ＋ nella tabella Modbus.
- Verifiche verdi su `main`: cargo test 1445, vitest 1853, pnpm build, check_static 51. IDE 8460 sul codice di `main`.
- WP630: runtime dall'archivio `dist/sws-runtime-2.23.7-openplc-aarch64-image.tar.gz` (non una release), OpenPLC
  installato col programma del laboratorio in RUN, `specchio-prova` con la sorgente Modbus `plc-…`.

### Da fare

1. Lunedì, all'accensione del WP630: OpenPLC deve essere tornato in RUN da solo (`soglia_alta` = 900).
2. Una **release** porta in un'immagine del registry tutto quanto: poi la guida del cloud con OpenPLC (COLLAUDI §F
   20c) e registrazione/PIN con la posta vera sul VPS.
3. **Resto del ramo C**, in un ramo suo: SMTP per azienda, inattività a 12 mesi, chiusura dell'account, rotazione
   del registro attività.
4. Da scegliere: revisione dello slider (fase 1), le due voci OpenPLC in Appunti, CasaDomotica con la planimetria.

## ▶ Riprendere da qui — la catena dei rami è tutta in `main` (2026-10-30 pomeriggio, theobroma)

- **Collaudo sul WP630** (archivio aarch64 della punta, deploy di `specchio-prova`): login e logout LVGL dai bottoni,
  checkbox protetta prima e dopo l'accesso, planimetria come sfondo raster — **tutto confermato dal maintainer**.
- **Installazione pulita sul WP630**: si fermava dopo aver cancellato tutto, perché `~/.config/systemd/user` non
  esisteva. Corretto in `install-container.sh` (`mkdir -p`), reinstallato via SSH. Dopo una reinstallazione l'IDE
  chiede di dimenticare il vecchio certificato: è atteso, e il campo del codice di abbinamento compare solo dopo.
- **Squash in `main`**, nell'ordine della catena, ognuno con il controllo degli alberi e il ramo eliminato:
  `2bb9d497` LVGL login, `d90b6a7d` socket, `4bc75907` planimetrie ramo 1, `ecb8c5b8` ramo 2, `c514f93b` ramo C
  con le correzioni del collaudo. Prima dello squash, sulla punta: cargo check, cargo test (1441), pnpm build,
  vitest (1848), check_static (51) tutti verdi. **Nessun ramo locale aperto.**
- Pushato la sera stessa, con `/finalizza-giornata`.

### Da fare

1. ~~Push di `main` ed eliminazione dei rami remoti~~ fatto la sera.
2. Registrazione e PIN con la posta vera sul VPS (gateway con `--gateway-registrazione`), dopo una release.
3. **Resto del ramo C**, in un ramo suo: SMTP per azienda, inattività a 12 mesi, chiusura dell'account, rotazione
   del registro attività.
4. CasaDomotica: la planimetria vera (Appunti, «Planimetrie, il ramo 3»), ora che le planimetrie sono in `main`.
5. Il worktree del cross-build nello scratchpad di questa sessione (~14 GB) si può cancellare.

## ▶ Riprendere da qui — release 2.23.7, lo schermo del pannello dal cloud (2026-10-29 sera, ufficio)

- **Schermo remoto su `main`** (`b4b0330b`, piano `docs/archive/2026-10-29-schermo-remoto.md`): dall'IDE su
  sws.soligo.net il tasto Viewer apre `/schermo/<pannello>/`, la pagina operatore del pannello attraverso il tunnel;
  console *Pannelli* → colonna *Schermo remoto* per spegnerlo e aprirlo. Ramo eliminato.
- **Release 2.23.7** (`9e299651`, tag annotato): immagini arm64 e amd64 pubblicate alle 20:49; `main` e tag su origin.
  Gateway del VPS sulla 2.23.7 (`a046760b`), verificato dal vivo; il container di CasaDomotica nel cloud è stato
  rifatto sulla nuova immagine. IDE 8460 sul binario 2.23.7 col marchio Pixsys.
- **Validato dal maintainer** la sera stessa, sulla 2.23.7: «funziona perfettamente lo schermo remoto». Piano in
  archivio.
- **Decisione aperta**: la pagina del pannello gira sull'origine `sws.soligo.net`, e un pannello manomesso potrebbe
  leggere il gettone cloud di chi apre il suo schermo. Era il seme `2026-10-29-schermo-su-un-origine-sua.md`,
  dal 18-12-2026 appendice B di `docs/plans/2026-12-17-link-remoto-al-sinottico.md`,
  da decidere prima di aprire lo schermo a clienti veri.
- **Annotato in `Appunti.txt`**: l'IDE non mostra più «nuova versione disponibile» (il controllo prende 404 dal
  ripiego della SPA), dal 28-10.
- **Prossimo passo suggerito**, dopo la 2.23.7 e da `docs/plans/Appunti.txt`: la disponibilità Zigbee2MQTT e
  l'avviso Telegram in CasaDomotica; il report per email e il cron; Twilio quando l'account sarà pagato. Proposte
  non ancora approvate: l'avviso «progetto cambiato» che scatta per errori passeggeri, il prefisso dell'errore del
  relay, e il 404 della barra «nuova versione» qui sopra.

## ▶ Riprendere da qui — card delle sorgenti, Sparkplug B, faceplate sul canvas, residui (2026-10-29, ufficio)

> **Tutto su `main` e pushato il 29-10-2026**, dopo il sì del maintainer a schermo («ora mi piace»): cinque squash,
> uno per ramo — `9c3a3f72` disponibilità, `678730dd` card, `34caf506` Sparkplug B, `6a509ac1` faceplate, `8d9e92be`
> residui — e i rami eliminati. Su origin resta il ramo remoto `feat/disponibilita-editor`, ormai dentro `main`:
> cancellabile, quando il maintainer lo dice. Il piano dei faceplate è in archivio. Si riparte da `main`.
>
> Gli hash della tabella qui sotto sono quelli dei rami, prima dello squash.

| Ramo | Commit | Cosa |
|---|---|---|
| `feat/card-sorgenti` | `26e7971c` `f97bc242` | le nove card di Protocolli ridisegnate (piano `2026-10-29-card-delle-sorgenti.md`): testata con lo stato, l'indirizzo prima e l'ID sorgente in fondo, titoli in pieno contrasto, DISPONIBILITÀ dentro la card, AVANZATE chiusa, Sparkplug B come modo della mappatura; campi e card con più contrasto |
| `fix/sparkplug-b` | `f7181ce7` | i testi di Sparkplug B approvati dal maintainer, e tre difetti del runtime: i comandi a `NCMD/<nodo>` o `DCMD/<nodo>/<disp>` di chi ha annunciato la metrica (andavano a `NCMD/<host_id>`), le morti solo per i tag di chi muore, lo STATE nel JSON della 3.0 |
| `feat/faceplate-sul-canvas` | `920b11ff` `38014da5` | piano `2026-10-27-faceplate-disegnato-sul-canvas.md`: il faceplate è una pagina `kind: "faceplate"`, ramo Faceplate nell'albero, parametri/usi/JSON/ripristino nelle proprietà, la scheda Faceplates della Configurazione via, `width`/`height` in `FaceplateDef`, `GET /api/faceplates?dettagli=1`, rilievo per un faceplate dentro un faceplate; poi (osservazioni del maintainer) si mette in pagina **trascinandolo dal ramo**, lo strumento Faceplate non c'è più, e la cornice non compare sotto un faceplate aperto |
| `fix/residui-dei-piani` | `bb21208c` | da `Appunti.txt`: la riga «Verrà creato…» del nuovo progetto, il log attenuato dello storico nel viewer LVGL, i commenti falsi su pre-auth e cartelle esterne; tolte dagli appunti cinque voci chiuse |

Verifiche sulla punta: `cargo check`, `cargo test`, `pnpm build`, `vitest` 1782, `check_static.sh` (contrasto
compreso) tutti verdi. L'IDE sulla **8460** gira col binario e il `dist` di `feat/faceplate-sul-canvas` (i residui non
cambiano il runtime).

### Da fare

0. **Fatto dopo**: la miniatura della pagina iniziale nell'elenco dei progetti (ramo D, approvata a schermo, squash
   `adc65fc9`); i piani della disponibilità e delle card in archivio; la **bozza di condizioni d'uso e informativa
   privacy** in `docs/legale/` — seconda versione: strumento in sviluppo, gratis, a scopo di test — da far rivedere a
   un professionista; la licenza è il seme `2026-10-29-licenza-del-software.md` (deciso il 10-11-2026, ora in `docs/archive/`). **Twilio**: due errori nuovi annotati
   nel piano SMS, da vedere dopo.
1. **Collaudi rimasti**: `docs/COLLAUDI_IN_SOSPESO.md` §A-septies (la disponibilità dal vivo), §A-octies (card),
   §A-nonies (faceplate) — il maintainer li ha visti nell'IDE, le caselle restano da spuntare.
2. **Release 2.23.7** con tutto questo (le Novità sono già nel blocco 2.23.7); poi il gateway del VPS.
3. **CasaDomotica**, dopo il rilascio: la disponibilità Zigbee2MQTT sulle sorgenti `mqtt-*` con l'allarme su Telegram
   (ramo 3 di «chi sta dall'altra parte»), e `tank_level` ridisegnato dal canvas, visto sul WP630.
4. **Ancora aperti**: ramo C di `aprire-sws-soligo-net` (servono i testi di condizioni e privacy dal maintainer), ramo
   D (due decisioni: dove vive la miniatura e quanto pesa). Negli appunti restano cose da decidere o da misurare, non
   codice breve: il test del socket con un token revocato (serve un `AppState` di prova, è quello il lavoro), LVGL
   ruolo minimo e login.

---

## ▶ Prima — chi sta dall'altra parte: la disponibilità delle sorgenti (2026-10-29)

> ⚠ **SI RIPARTE DAL RAMO `feat/disponibilita-editor`, NON da `main`.** È pushato e contiene anche
> `feat/disponibilita-sorgenti` (annidato). `main` ha solo il piano. Su un'altra macchina:
> `./scripts/session_start.sh`, poi `git checkout feat/disponibilita-editor`. Un lavoro nuovo si annida lì sopra.

**Da dove nasce.** Il 28-10 sera, a casa, i bottoni della pagina Garage sul TC620 non accendevano più le luci.
Diagnosi in sola lettura: SWS pubblicava i `TOGGLE`, ma **Zigbee2MQTT era spento** (`zigbee2mqtt/bridge/state` =
`{"state":"offline"}`, zero messaggi dal vivo, ultimo resoconto di salute il 27-10 alle 14:09), e nessuno lo sapeva.
Il maintainer ha chiesto che SWS lo dica, con un allarme collegabile alle notifiche → piano
[`2026-10-28-chi-sta-dall-altra-parte.md`](docs/archive/2026-10-28-chi-sta-dall-altra-parte.md), quattro decisioni prese.
**Zigbee2MQTT va riavviato a mano** dove gira (fuori da SWS): finché non lo è, le luci non rispondono.

| Ramo | Commit | Cosa |
|---|---|---|
| `feat/disponibilita-sorgenti` | `bc672519` | runtime: il tag `<sorgente>.disponibile` per tutte le sorgenti; MQTT con `disponibilita: { topic, json_path, vivo }`, tag a `Bad` e niente eco `Good` dei comandi quando l'altro capo è morto; S7/EtherNet-IP/OPC-UA/HA scrivono lo stato (`con_attesa_e_stato`). **Provato dal vivo** sul broker di casa, solo sottoscrizione |
| `feat/disponibilita-editor` | `d549fceb` | IDE: riga «Disponibilità» sotto ogni card di Protocolli con «Crea l'allarme di disponibilità» (dichiara il tag, prepara un allarme `bool_false` con 60 s nella bozza della scheda Allarmi via `allarmeInAttesa`); sezione MQTT con preset Zigbee2MQTT/Tasmota/Shelly/ESPHome; validazione del topic |

Verifiche: `cargo test` 1406, `vitest` 1756, `pnpm build`, guardie verdi. La **2.23.6** è stata costruita
dall'ufficio la notte del 28-29/10: immagini pubblicate, tag su origin, gateway del VPS sulla 2.23.6-amd64 — la
domanda che c'era qui («costruita o no?») è chiusa. Le Novità di questi rami sono nel blocco **2.23.7**, ed è giusto
così: la 2.23.6 non le contiene.

### Da fare

1. **Vedere i rami 1 e 2 a schermo**: serve una build del ramo (chiedere) portata sul VPS e sul TC620; poi in
   CasaDomotica (nel cloud) la disponibilità Zigbee2MQTT sulle sorgenti `mqtt-*` che parlano con Zigbee2MQTT e
   l'allarme con Telegram — è il **ramo 3** del piano, insieme al manuale (protocolli e allarmi) e ai collaudi.
2. Con la conferma: squash dei due rami su `main`, eliminarli (anche su origin), togliere il rimando in testa allo
   STATUS di `main`.
3. Resta dal 28-10: la misura del punto 5 dei trend (in `docs/plans/Appunti.txt`). Il 401 del relay verso
   `wp630-ufficio` **non resta**: corretto nella 2.23.5 e collaudato dal vivo spegnendo e riaccendendo il WP630 —
   «sessione rinnovata da sola, il canale è aperto».

## ▶ Prima — due semi sono diventati piani d'esecuzione (2026-10-28, sera)

**Sessione di solo plan, nessun codice.** `main` non ha rami aperti. Due semi trasformati in
piani d'esecuzione dettagliati, con le decisioni del maintainer prese in sessione:

- **[Faceplate disegnato sul canvas](docs/archive/2026-10-27-faceplate-disegnato-sul-canvas.md)** —
  strada B: il faceplate diventa una pagina `kind: "faceplate"` (sezione in LeftPanel come
  Cornici/Boot, la scheda Configurazione sparisce); misura dichiarata salvata in `FaceplateDef`;
  pulsante JSON con la definizione intera; niente faceplate dentro faceplate nell'editor.
  Tre rami: `feat/faceplate-pagina` (modello e trasporto), `feat/faceplate-editor` (UI),
  `feat/faceplate-rifiniture` (validatore, manuale, CasaDomotica sul WP630).
- **[Planimetrie](docs/archive/2026-10-25-planimetrie-3d.md)** — pianta 2D disegnata nell'IDE
  (muri/porte/finestre + aree e blocchi per l'industriale), resa 3D con three.js **solo
  nell'IDE** (chunk lazy), **generata una volta** in un PNG di `images/` usato come
  `sfondo_immagine`; gli oggetti del sinottico restano 2D sopra; web e LVGL consumano solo
  l'immagine. Tre rami: `feat/planimetrie-modello`, `feat/planimetrie-resa`,
  `feat/planimetrie-casadomotica`.

**Da dove si riparte**: `feat/faceplate-pagina` (o l'ordine che il maintainer preferisce). Le code
della giornata di ieri restano quelle elencate sotto (il 401 del relay verso `wp630-ufficio`, la
regressione degli switch sul TC620, la misura del punto 5 dei trend).

## Prima di questo, la stessa giornata — l'IDE dice cosa sta facendo (2026-10-28, pomeriggio)

`main` è su `95c9ed4c`, **non ancora pushato**, nessun ramo aperto.

**Chiuso e archiviato: [cosa sta succedendo nell'IDE](docs/archive/2026-10-28-cosa-sta-succedendo-nell-ide.md).**
Cinque punti, tutti dentro, collaudati dal maintainer sull'IDE 8460. Nascono da un'ora persa la
mattina: progetto del WP630 aperto nel cloud, IDE ancora collegato al TC620 di casa, «Sfoglia
broker» su un indirizzo dell'ufficio che risponde «0 topic». Era la risposta giusta a una domanda
che nessuno poteva vedere.

1. **Ogni scoperta dice chi la esegue** — «eseguito da tc620-garage» accanto al titolo, nei
   quattro modali che passano da `suImpianto` (MQTT, OPC-UA, Euromap, Home Assistant).
2. **Il pannello collegato si legge in barra**, accanto a Deploy, ed è cliccabile: porta alla sua
   scheda Connessione. Prima c'era il pallino verde, che dice «collegato» e non dice a chi.
3. **Pastiglia `≡ N` degli errori di log** accanto al fulmine; il clic apre il cassetto **sulla
   riga**. Due pastiglie e non una: il fulmine conta avvisi *di stato* col rimedio scritto
   accanto, questa conta *righe di log*. Si conta solo ciò che arriva dal vivo e si azzera
   guardando il log.
4. **Tre percorsi muti che ora parlano**: `browse()` MQTT, `browse_one_level()` OPC-UA (trovato
   muto mentre si sistemava il primo) e `inoltra_al_pannello`. Il punto resta aperto per
   costruzione: la tabella nel piano archiviato si allunga alla prossima diagnosi in cui si è
   dovuto indovinare.
5. **I trend non martellano più**: `periodoPolling()` non ricarica più spesso di quanto si muova
   un pixel del grafico (tetto a un minuto), e a scheda nascosta non si chiede niente.

### Le due cose che questa giornata lascia aperte

- **Il punto 5 non è stato misurato.** Il maintainer lo ha dato per buono. La verifica vera è
  riaprire la scheda Network sul progetto nel cloud e ricontare le richieste `/api/history`:
  partivano da ~17 al secondo da una scheda sola. Annotato in `docs/plans/Appunti.txt`.
- **Il 401 del relay verso `wp630-ufficio`** è fuori da quel piano e più urgente di tutto il
  resto: finché c'è, dal cloud quel pannello non si comanda. Non è un problema di visibilità, è
  una credenziale rifiutata, e va inseguito per conto suo. È anche la spiegazione dei WebSocket
  falliti visti in console, che avevamo attribuito a Traefik.
- **La regressione degli switch sul TC620** (luci del Garage che non comandano più) resta da
  diagnosticare da casa, con SSH. Primo passo: cercare `[ws/tags] write … failed` in console.

## Prima di questo, la stessa giornata — 2.23.4 pubblicata, le immagini confermate, un disco svuotato (2026-10-28, mattina)

**Giornata lunga: quattro release, 2.23.1 saltata.** `main` è su `f5eb4028`, i tag 2.23.2, 2.23.3 e
2.23.4 sono su origin, nessun ramo aperto. Il gateway del VPS gira sulla **2.23.4-amd64**.

### Confermato dal maintainer sul WP630, 28-10

**Le immagini si vedono, sulle pagine e sul boot.** Parole sue: «l'immagine PNG ora funziona
correttamente anche per il boot». Chiude tre cose insieme, che erano tre difetti diversi per lo
stesso sintomo:

- su **LVGL** lo sfondo di una pagina diventava una tinta unita, perché `fill: "none"` ripiegava
  sul colore predefinito del rettangolo (2.23.3). Dietro c'è la **metà raster della Q16**, accesa
  con la decisione del maintainer: `raster-images` di resvg, tutto Rust puro, nessun decoder C e
  nessun `lv_conf.h` toccato;
- nel **cloud** il PNG di boot perdeva l'immagine perché il `blob:` si rileggeva con un `fetch`, e
  **un `fetch` di un `blob:` il browser lo rifiuta** — la CSP non ha `blob:` in `connect-src`
  (2.23.4). Lo ha stampato la console del maintainer: senza quella riga non ci si arrivava;
- e le modifiche del piano, uscite nella 2.23.0 il 26-10.

Il piano [sfondo dell'immagine di boot](../archive/2026-10-26-sfondo-dell-immagine-di-boot.md) è in
archivio. La lezione che vale la pena ricordare: **cloud e pannello sbagliavano in due modi
diversi, e nessuno dei due si riproduceva in locale**, dove il PNG funzionava.

Confermato anche lo **slider verticale** su LVGL (2.23.2): `render_slider` non leggeva
`orientation` e disegnava sempre orizzontale.

### Niente in attesa di collaudo, da questa giornata

Tutto quello che è uscito fra la 2.23.2 e la 2.23.4 è stato provato su un pannello vero. Resta
in sospeso solo ciò che viene da prima — `docs/COLLAUDI_IN_SOSPESO.md`, dove il punto 4 (il tubo
che segue la pompa sul TC620, viewer web) è già confermato a voce ma non ancora segnato.

### Quello che si aggiusta da sé

Il container di un progetto lasciato aperto **adesso segue il gateway**: `Regia::riadotta` non
adotta più un container con un'immagine diversa, lo ferma e lo rimuove, e la prima apertura lo
ricrea. Era la ragione per cui due correzioni di ieri non arrivavano al maintainer — CasaDomotica
è rimasta sulla 2.22.0 attraverso quattro versioni del gateway, e ci sono volute due ore in due
tornate per capirlo. **Non si è potuto vedere in azione**: quando ho allineato il gateway il
container era già sparito da sé, nessuno collegato. Lo stato è comunque quello giusto.

### Il disco, ed è la cosa da fare per prima domattina

**111 GB liberi su 1,5 T, al 93%** — si lavora, ma il grosso è ancora lì. Il peso **non è
`~/yocto`** (che non si tocca): è `sws-runtime/target/debug`, e dentro `deps/` da solo faceva
124 GB. Quattro build di fila ne hanno riciclata una parte.

Il maintainer ha chiesto di fare stasera, **dopo il finalize**, la pulizia completa e una
compilazione da zero. I comandi pronti stanno in `tmp/stasera.md`. In breve:

```
rm -rf sws-runtime/target/debug/deps sws-runtime/target/debug/examples   # ~120 GB
find dist -name 'sws-runtime-*.tar.gz' ! -name '*2.23.4*' -delete        # ~6 GB
```

`release/` e la cross-build `aarch64` restano fuori da entrambi, quindi la prossima immagine non
ne risente. **La pulizia non l'ho fatta io**: è sua, e l'ha chiesta esplicitamente per sé.

Una nota che vale per sempre: **`podman system df` mente**. Diceva 307 GB; lo storage vero era 13.
Somma la dimensione piena di ogni immagine contando gli strati condivisi tante volte.

### Una cosa vista e non chiusa

- **WebSocket che non si aprono nel cloud**: nella console del maintainer, `wss://…/ws/tags` e
  soprattutto `wss://sws.soligo.net/ws/remote/logs` falliscono di continuo. Il secondo sta sulla
  **radice**, senza il prefisso del progetto: fa pensare a Traefik o al gateway più che al
  progetto. Non guardato.

Qui c'era anche «il WP630 non risponde più al nome mDNS». **Non era un'anomalia**: quel pannello
si spegne la sera, e dopo le 17:30 non rispondere è il suo comportamento normale. Detto dal
maintainer il 28-10 e scritto dove va cercato, in `docs/TEST_SETUPS.md`.

### Fatto oggi, in otto squash

Freccia alla variabile, ruolo dell'oggetto dalla variabile, tubo Fase 3, ricerca globale, fiducia
del browser del pannello, sfondo della pagina di boot — tutto mergiato nella mattinata. Poi: la
misura «dove se ne va il tempo» (pagina Istanza → Prestazioni, fasi del fotogramma del viewer e
lavori del runtime), il tubo nello stesso fotogramma (`flushSync`), le gesture del browser sugli
slider e l'orientamento su LVGL, **lo storico che scrive una transazione ogni dieci secondi invece
di una per campione**, **un thread per protocollo con un nome e una priorità**, i due nomi di
thread che il kernel troncava, lo sfondo di pagina su LVGL col raster acceso, la riadozione dei
container e il PNG di boot.

Due piani archiviati (il tubo che segue gli oggetti, dove se ne va il tempo), due nati (i thread,
il faceplate disegnato sul canvas), e `Appunti.txt` ha tre voci nuove con dentro i numeri.

## ▶ Prima — dove se ne va il tempo, e il tubo nello stesso fotogramma (2026-10-27, notte)

**Tutto mergiato su `main` il 27-10-2026**, in tre squash dal basso, e i rami eliminati:

```
feat/dove-se-ne-va-il-tempo              la misura
 └─ fix/tubo-stesso-fotogramma           il tubo nello stesso fotogramma
     └─ fix/gesture-del-browser-sugli-slider   gesture e orientamento
```

- **Il tubo che resta indietro: CORRETTO e confermato dal maintainer sul TC620** («sullo schermo ora si muove
  perfettamente»). Il TC620 mostra il **viewer web** (Chromium kiosk), non LVGL: la diagnosi qui sotto (canvas SVG su
  LVGL) era sul motore sbagliato. Era un fotogramma di ritardo di React (`setState` dentro `requestAnimationFrame`,
  eseguito dopo la pittura); ora `flushSync` in `useSegueIlMoto`. Misurato in Chromium con Playwright campionando in
  un `ResizeObserver`: da 55,6 px (un passo di moto pieno) a zero.
- **La misura «dove se ne va il tempo»**: viewer LVGL (fasi del fotogramma, mandate al runtime solo a richiesta),
  runtime (sorgenti, storico, allarmi, derivati, script, `/ws/tags`), pagina Configurazione → Istanza → Prestazioni,
  `sws_lavoro_secondi` in `/metrics`. Provata in locale col viewer SDL senza schermo.
- **Guardia** `check_rotte_preauth.sh`: ora legge tutti i gruppi `open`; è uscito `/api/project` sulla 7443 → seme
  `docs/plans/semi/2026-10-26-progetto-letto-da-un-anonimo.md` (il progetto intero, coi numeri dei reperibili, a un anonimo).
- **In servizio**: VPS gateway su `195e8c72-amd64`; TC620 su `195e8c72-arm64` ritaggata `rc-arm64`, ripiego
  `prima-della-prova` (= `ed9d47b5`). Il TC620 ha `AutoUpdate=registry`: può tornare da sé alla 2.23.0 pubblicata.
  Il container di progetto di CasaDomotica nel cloud è ancora sulla **2.22.0** (non riavviato, per regola): si
  rinnova chiudendo e riaprendo il progetto dalla console.

### Da fare

1. **Prova su LVGL, al lavoro (WP630)**: display su LVGL, pagina Prestazioni dall'IDE collegato, pompa che scorre —
   la colonna del pannello mostra il viewer con fps e fasi (compresi «Tubo: corpo» e «bocchettoni»). Il WP630 va
   portato a `195e8c72-arm64`. Collaudo in `docs/COLLAUDI_IN_SOSPESO.md`, sezione «Prestazioni».
2. **Da sistemare in ufficio — Prestazioni nel cloud** (screenshot del maintainer, 27-10-2026): su
   `sws.soligo.net/p/-/CasaDomotica/#config/prestazioni` **tutte e due le colonne** mostrano
   `API /api/prestazioni: 404 — <!doctype html>…` con l'intero `index.html` stampato in rosso.
   - **Il 404 è atteso**: la pagina la serve il container di progetto, ancora sulla **2.22.0** (non ha la rotta, e il
     ripiego della SPA risponde con l'`index.html`). Si rinnova chiudendo e riaprendo CasaDomotica dalla console;
     poi riprovare.
   - **Il messaggio invece è un difetto della pagina nuova** (`PrestazioniTab.tsx`, `ColonnaPrestazioni`): un errore
     che arriva come HTML va ridotto a una riga — p. es. «questa istanza non conosce ancora la pagina Prestazioni
     (versione precedente)» per un 404, e il testo dell'errore troncato per il resto. Guardare se c'è già un aiuto
     comune in `api/client.ts` per gli errori HTML, e se altre schede (Certificati) hanno lo stesso difetto.
3. **Da sistemare in ufficio — il container di progetto non segue l'immagine del gateway** (osservazione del
   maintainer, 27-10-2026: «ho rifatto il login, mi aspetto un riavvio del container»). Misurato nel codice:
   `Regia::riadotta` (`sws-web/src/gateway/progetti.rs`), all'avvio del gateway, riadotta **ogni** container di
   progetto acceso **senza confrontare l'immagine** con `--gateway-immagine`; un nuovo login riusa il container che
   c'è. Così CasaDomotica è rimasta sulla **2.22.0** attraverso tre aggiornamenti del gateway (2.23.0, `ed9d47b5`,
   `195e8c72`), e la pagina Prestazioni nel cloud dà 404. Proposta da verificare: in `riadotta`, un container con
   un'immagine diversa da quella del gateway non si adotta ma si ferma e si rimuove — la prossima apertura (il login)
   lo ricrea con l'immagine giusta. Il commento della funzione dice già che dopo un riavvio del gateway nessun
   browser è collegato, quindi non si toglie una sessione a nessuno. Serve l'immagine in `Contenitore`
   (`elenca_nostri`). Attenzione alla regola «mai `podman restart` del container di progetto»: qui è il gateway che
   lo ricrea, non un riavvio a mano.
4. Con la prova fatta: squash dei due rami su `main`, eliminarli, e decidere se farne la 2.23.1 (NOVITA già scritte).
5. Decisioni in coda: seme `progetto-letto-da-un-anonimo`; P5, P6 e C5-C8 del piano prima fascia; i 14 tutorial.

## ▶ Prima — 2.23.0 costruita, e un tubo che resta indietro (2026-10-26, sera)

**La 2.23.0 è su ghcr e `sws.soligo.net` ci gira sopra.** Due immagini verificate dal registry
(arm64 e amd64), quadlet 7 invariato, sette voci di `NOVITA.yaml` in due lingue dentro
l'etichetta. Gateway attivo, `/health` 200, zero errori.

### La cosa da riprendere per prima

**Il tubo resta indietro dalla pompa mentre si muove**, visto dal maintainer sul TC620. Non è una
regressione: prima il tubo non seguiva affatto. Diagnosi chiusa, rimedio da decidere.

- Lo scarto è **nella direzione del moto** (pompa in verticale → scarto verticale): è un ritardo
  nel tempo, non un errore di geometria. Si riduce rallentando, e forse sparisce — con lo slider
  non si riesce a muovere abbastanza piano per dirlo.
- Causa nel codice: corpo e bocchettoni del tubo sono **canvas**; `riposiziona` azzera la cache
  (`self.disegnato = None`) a ogni cambio di percorso, e `disegna` **ricostruisce una stringa
  SVG, la fa analizzare da `usvg` e la rasterizza con `resvg`** — una volta per il corpo
  (`CorpoSvg`) e una per i bocchettoni (`ExtraTubo`). La pompa è un `lv_obj_set_pos`: gratis.
- **Non si riproduce qui**: il tempo di `--istantanea` è simulato e un ridisegno non costa
  niente. Misurato a 1, 2, 3, 5 e 10 fotogrammi dal cambio: **zero pixel di spazio** ogni volta.
- Due strade, da scegliere: **(1)** non rifare ciò che non cambia — i bocchettoni, quando il tubo
  scorre senza cambiare angolo, disegnano la stessa identica immagine, e oggi la cache viene
  buttata comunque; **(2)** disegnare il corpo con le primitive di LVGL invece che con un SVG.
  Prima di scegliere servirebbe **quanto costa su quella CPU**, e quel numero oggi non si può
  avere → vedi il seme [dove se ne va il tempo](docs/archive/2026-10-26-dove-se-ne-va-il-tempo.md),
  che il maintainer chiede di valutare se fare **subito**.
- Il maintainer riprende **da casa, con accesso SSH al TC620**.

### Fatto oggi (tutto in `main`, rami chiusi ed eliminati)

Pila di sei rami annidati, mergiati dal basso e cancellati; il controllo prima di cancellare è
stato fatto sulla punta, che non aveva nessuna differenza di codice da `main`.

- **Freccia alla variabile** — un pulsante in `TagInput`, e tutti e diciotto i punti dell'IDE che
  chiedono una variabile lo ereditano. `navigateToConfig` esisteva già.
- **Ruolo dell'oggetto dalla variabile** — il campo mostra il minimo ereditato; scendere si può,
  con una conferma che dice la verità: **non apre niente**, la soglia la fa rispettare il server
  sul tag.
- **Tubo, Fase 3** — segue anche il moto su percorso. Sul web si legge la posizione vera dal
  browser solo mentre si muove: misurato in un Chromium vero che `getCTM()` include
  `offset-path`, ma anche zoom e panoramica, quindi si prende la matrice relativa al padre.
- **Ricerca globale** — campo verde fuori dal contenitore che scorre, cinque mondi, `Mod+K` dal
  registro delle scorciatoie. Il filtro degli Strumenti è stato assorbito, e il suo test
  riscritto sul posto nuovo.
- **Fiducia del browser del pannello** — il certificato del runtime si importa nell'archivio NSS
  come peer fidato; l'installatore una volta e `sws-fiducia.path` a ogni cambio. L'HTTPS si
  accende da sé dove `certutil` c'è. **Ritirato** tutto il percorso del certificato del
  dispositivo (script con `sudo`, proposta nella card, marcatori, due voci di audit, HOWTO §29
  riscritto).
- **Sfondo dell'immagine di boot** — il campo c'è anche sul boot, e il PNG non perde più le
  immagini del progetto nel cloud (`blob:` e `/images/…` adesso si incorporano).
- **`--istantanea-dopo-cambio`** — fotografa N fotogrammi dopo il cambio di un tag, per vedere i
  transitori. Serve anche a dire di no, come ha fatto oggi.

### Collaudi

§E (accesso dal pannello LVGL) **chiusa**, confermata sul WP630. G-ter 31 e 32 passano, **33 no**
— rinominando la radice di un tag composito la variabile si sdoppia, e il difetto è
nell'interfaccia: le due funzioni giuste esistono, non vengono eseguite perché scrivere nel campo
del nome rinomina solo quella riga. §A-bis riscritta per la fiducia del browser. Restano 57 voci.

### Aperto

- **Push**: fatto stasera con questa chiusura.
- **CasaDomotica** vuole lo sfondo del boot (regola del 16-10) e ha ancora dentro i residui del
  collaudo G-ter: tipo `motore`, tag `Pompa2`, l'orfano `'motore1.velocita '`, l'oggetto a
  `Home.yaml:79`.
- **Il TC620** ha ancora la copia della chiave del dispositivo fatta il 24-10: va tolta, era
  un'eccezione a una strada che non esiste più.
- **Disco al 98 %** su 1,5 T anche dopo i 40 GB liberati oggi da `pota_incremental.sh`.

---

## Sessione precedente — «Concludi tutti i piani iniziati»: P2, P3, P4, gruppo 6, C4, tunnel (2026-10-26)

Su `main` con **un solo squash** (pushato) della catena di otto rami annidati del 25-26/10. **Niente immagini
costruite**: la 2.21.1 è in `NOVITA.yaml` ma non ha tag — si tagga quando si costruisce (chiedere prima).

Fatto (i commit dei rami sono nello squash):
- **Certificati nel cloud** (colonna col nome del pannello, card TLS) e **i18n**: ~300 testi fissi nel catalogo.
- **MQTT, stato all'avvio**: una riga chiede lo stato al collegamento; ⟳ per Zigbee2MQTT (i led bianchi dopo un riavvio).
- **OPC-UA 4d**: il client legge le strutture; piani 4d, decisioni della Fase 4 e gestione tag archiviati.
- **C4**: l'HTTPS col certificato del dispositivo, proposto dal pannello; piano archiviato.
- **Gruppo 6**: trasporto Modbus nel catalogo, bus TCP implicito, configuratore dei moduli (solo le differenze).
- **P2** «Crea faceplate dalla selezione», **P3** report programmati PDF/Excel, **P4** SMS e voce via Twilio con
  reperibili a turni e riconoscimento dal telefono attraverso il cloud.
- **Programma funzioni utente** concluso e archiviato (gruppi 1-9).
- **Tunnel, ramo 7**: il gateway ascolta i battiti e chiude un tunnel muto (>95 s), spegnimento annunciato e pallino
  giallo nella console; corretti `Registro::esce` (la connessione vecchia toglieva la nuova) e «sospendi/sposta
  azienda» che non chiudevano il socket. **Misura dei sette giorni: 0,29 riaperture non spiegate al giorno** (soglia
  1), dopo aver corretto `misura_tunnel.sh`. **Piano dei residui archiviato.**

Da fare:
- **Collaudi** in `docs/COLLAUDI_IN_SOSPESO.md`: §A-bis…A-sexies (MQTT, OPC-UA strutture, report, Twilio, tunnel),
  G-ter, e quelli di C4/gruppo 6 sul TC620 con l'MCM. Prima serve la build (2.21.1): chiedere.
- **Manuale, ramo 3**: i 14 tutorial col laboratorio OpenPLC v4 + Mosquitto, eseguiti e fotografati; poi ramo 4.
- **Decide il maintainer**: se P5, P6 e C5-C8 del piano prima fascia/CRA rientrano in «piani iniziati».
- In coda (osservazioni): seme planimetrie 3D (`docs/archive/2026-10-25-planimetrie-3d.md`).

## ▶ Prima — 2.21.0 rilasciata, VPS aggiornato (2026-10-25)

**Release ufficiale 2.21.0** (`b090f6d4`, tag `2.21.0`), costruita e pubblicata: `2.21.0-arm64` (sposta
`latest-arm64` e `rc-arm64`) e `2.21.0-amd64`. Etichette controllate sull'immagine: versione 2.21.0, **quadlet 7**,
Novità it/en dentro, nessun avviso di compatibilità. **Il VPS è su `2.21.0-amd64`**, sano; container di progetto
tolti (ripartono all'apertura). Copia maestra del quadlet del gateway allineata.

Su `main` cinque squash, uno per ramo della catena annidata del 24-25-10, ognuno con l'albero identico al suo ramo
(i rami sono eliminati; `fix/esito-ricordato-dal-runtime` esiste ancora **su origin**, pushato prima):
1. `1cf63e2c` esito ricordato dal runtime, tunnel in TLS (502), riautenticazione e chiave IA nel cloud, scrittura
   senza login decisa dal tag, gateway che raggiunge i progetti per nome;
2. `aee9f80c` l'impianto lo tocca il pannello collegato (strada 3): sorgenti ferme nel cloud, scoperte dal pannello,
   ricollegamento da solo;
3. `09fc438a` sfondo dell'area attiva, login LVGL su comando rifiutato, marchi pre-auth a lista bianca;
4. `c921ebd0` corpo del testo su tutti i tipi e i testi che LVGL non disegnava;
5. `9d58dbf3` Sicurezza → Certificati a due colonne, quadlet 7 — piano dei certificati **archiviato**.

### Da fare

- **Collaudi sul TC620**: aggiornarlo alla 2.21.0 con **«Aggiorna ora»** (è anche il collaudo dell'esito ricordato:
  dopo, spegni e riaccendi, la notifica non deve tornare), poi applicare la configurazione del servizio (quadlet 7)
  dall'avviso e guardare Sicurezza → Certificati con le due colonne e l'archivio LVGL. Poi: valori vivi e scoperte
  dal cloud, sfondo dell'area attiva, scrittura senza login, riautenticazione, chiave IA, parità LVGL dei testi.
- Piani rimandati: OPC-UA 4d client (passi 10-12), ramo 7 del tunnel (misura del 26-10), tutorial del manuale,
  programma funzioni gruppo 5+.
- Decide il maintainer: togliere i tag `garage.switch.*` importati dalla scoperta (leggono i topic di config di HA).
- Nota: la radice del gateway risponde 404 col corpo dell'`index.html` (ripiego `not_found_service` della SPA, così
  da giugno): il browser apre la pagina, un controllo che guarda il codice no.

## ▶ Prima — 2.20.0 rilasciata, VPS aggiornato (2026-10-23)

**Tutto su `main` e su origin.** Niente rami aperti, albero pulito, definition of done verde al
completo: `cargo check`, `cargo test` (0 rossi), `pnpm build`, `vitest` 1603, **50 guardie**.

### La release

**2.20.0**, costruita e pubblicata, `main` e il tag su origin.

- arm64 `sha256:e394d94af36c71e5195`, amd64 `sha256:23e7024786d94ed95ff`, etichette delle Novità
  dentro (2 029 byte), verificate **dal registry** prima di taggare.
- **Il VPS è su `2.20.0-amd64`**, sano. Con lei si è portata anche una correzione che la macchina
  aveva saltato: il quadlet sul server era fermo a prima del 22-10 e gli mancavano le sei righe
  `Label=…=` che tolgono le etichette pesanti dal journal. Controllato **prima** di scrivere, con
  un `diff` fra la copia maestra e la macchina — è il motivo per cui si guarda invece di
  sovrascrivere.

Dentro la 2.20.0: OpenPLC opzionale sul pannello, le strutture OPC-UA vere (Fase 4d), Sparkplug B
che prima non poteva leggere un impianto vero, il pannello che riparte col TLS acceso, la tastiera
dell'accesso su LVGL, il certificato col nome vero e governato sul dispositivo, nove operazioni sui
certificati che lasciano traccia.

### I collaudi non si fanno da qui

**[`docs/COLLAUDI_IN_SOSPESO.md`](docs/COLLAUDI_IN_SOSPESO.md)**, 38 voci, da fare da casa sul
TC620 — istruzione del maintainer del 23-10-2026. La voce **A** è quella che blocca C4: cosa fa il
chromium del pannello davanti al proprio certificato autofirmato. È una misura, non un sì/no.

### Il piano dei tag — dov'è arrivato

[`2026-09-21-gestione-tag-oggetto-unico.md`](docs/archive/2026-09-21-gestione-tag-oggetto-unico.md):
fasi 0, 1, 2, 3 chiuse; Fase 4 con 4a, 4b, 4c **e 4d** su `main`. Della 4d sono fatti i passi 1-9
— il lato **server**, col collaudo client-contro-server dentro `cargo test` (due tipi, 0,23 s).

**Restano i passi 10-12**, il lato **client**: `DataTypeTree` + `DynamicTypeLoader` sulla sessione
e `da_variant` che impara a leggere un `ExtensionObject` da un server di **terzi**. Finché non ci
sono, un `ExtensionObject` in arrivo resta `Bad` — comportamento di oggi, non una regressione. Il
piano, con sedici insidie misurate e le tre correzioni degli scettici, è in
[`2026-10-23-opcua-4d-strutture-vere.md`](docs/archive/2026-10-23-opcua-4d-strutture-vere.md).

### La misura del tunnel (23-10-2026)

Chiusa per il **TC620**: 3 g 6h09m aperto su quattro giorni, sette interruzioni tutte sotto i 5
minuti (mediana 50 s), 18h32m ininterrotti chiusi **solo** dall'aggiornamento del gateway, e
riconnessione in 2 secondi. **Non chiusa per il WP630**, e non per colpa sua: il gateway non
registra i tentativi falliti, quindi «pannello spento» e «pannello che non rientra» sono lo stesso
silenzio. Numeri in [`deploy/vps/STATO.md`](deploy/vps/STATO.md), difetto nel seme
[il gateway non dice chi bussa](docs/plans/semi/2026-10-24-il-gateway-non-dice-chi-bussa.md).

**Una domanda al maintainer resta in sospeso**: nelle quattro finestre lunghe il WP630 era
alimentato? Se sì il test si chiude anche per lui, se no serve un log dal lato pannello.

### Deciso e non ancora fatto

- **C4**, pezzi 2 e 3: fermi sulla prova del browser sul TC620 (voce A dei collaudi). Le altre
  quattro risposte ci sono già.
- **Certificati**, decisioni 3, 4 e 8: la vista a due colonne (~1 500-2 000 righe) e l'archivio del
  viewer montato in sola lettura. Il piano dice **C4 prima, vista dopo**.
- **Decisione 6** dei certificati: due anni con rinnovo automatico. È un protocollo e ha il suo
  seme — il punto duro è che l'archivio tiene solo `sha256:<hex>`, e da un'impronta non si verifica
  una firma.


## Tutte le decisioni prese, e un difetto nuovo sul WP630 (2026-10-23)

### Il difetto, da prendere alla prima occasione utile

**Sul WP630, «Aggiorna ora» porta a un vicolo cieco.** Compare l'avviso di aggiornamento
disponibile; premendo «Aggiorna ora» si apre il pannellino 🔑 «Per aggiornare serve un
amministratore del pannello» **con il solo bottone Annulla, e nessun modo di fare il login**.

**Misurato subito, quel tanto che basta a non ripartire da zero.** La login **c'è ed è disegnata**:
`Avviso::Accesso` in `sws-lvgl-viewer/src/lvgl_avviso.rs:559`. Il solo «Annulla» nella card è
**voluto** — si scrive in una **tastiera a schermo** che occupa la metà bassa, ed è per questo che
la card si sposta in alto (`LV_ALIGN_TOP_MID`, `:331` e `:434`, con il commento che cita
l'istantanea del 20-10). Quindi quello che è mancato è **la tastiera**, non il pulsante.

La tubatura sembra a posto: `avanza_accesso` (`:199`) è chiamata da `sincronizza` (`:174`), e i
**tre** siti di chiamata in `main.rs` (1214, 1423, 1774) passano tutti `shared_session`. Il difetto
sta più in basso.

**E si riproduce qui, senza pannello**, perché il viewer ha l'opzione fatta apposta:

```
sws-lvgl-viewer --base-url ... --avviso-di-prova nuova \
  --istantanea tmp/agg.ppm --istantanea-ms 4000 --tocca "<x,y di Aggiorna ora>"
```

Si guarda la fotografia: se la tastiera non c'è, il difetto è lì davanti senza toccare il WP630.

### Le decisioni: tutte prese

Diciannove scelte in tre documenti, più due nate strada facendo. I tre piani non aspettano più
niente: da qui si aprono rami.

| Documento | Stato |
|---|---|
| [OpenPLC sul dispositivo](docs/archive/2026-10-20-openplc-sul-dispositivo.md) | **otto su otto** — governo ibrido, per board generiche **e** Pixsys, **opzionale**, logica in `<progetto>/openplc/` con git **e** deploy |
| [I certificati in un posto solo](docs/archive/2026-10-15-certificati-in-un-posto-solo.md) | **otto su otto** — vista a due colonne, rotte remote, trust store riparato col default della policy, certificato con nome e scadenza |
| [OPC-UA, Fase 4](docs/archive/2026-10-22-opcua-fase-4-decisioni.md) | **sei su sei** — la 4a è già nella 2.19.0; 4b e 4c diventano **un ramo solo** |
| [Server Modbus](docs/plans/semi/2026-10-23-server-modbus.md) | **seme nuovo**: SWS parla Modbus solo da client |

### Le tre cose che le decisioni fanno nascere, e che prima non c'erano

1. **Un segno sul disco delle unità scelte.** «OpenPLC opzionale» più «entra nel minimo solo se
   installata» chiedono una cosa che oggi non esiste: oggi un'unità non caricata vale 0, perché si
   **presume** sia un'installazione vecchia. Un'unità che non si vuole varrebbe 0 per sempre.
2. **La regola di compatibilità sul default della policy OPC-UA.** Cambiarlo tocca ogni sorgente
   che non lo dichiara, cioè le più vecchie: serve lo stesso «chi non ha mai scelto si comporta
   come prima» che la Fase 3 ha scritto per Modbus.
3. **Il server Modbus**, che è una funzione di SWS e non di OpenPLC: delle quattro combinazioni
   «chi legge chi» due funzionano e due no, e di quelle due **una sola è nostra**.

### E una domanda aperta che vale la pena non perdere

Mettere `openplc/` nel deploy vuol dire aggiungerla a **cinque elenchi scritti a mano** — e quegli
elenchi **già divergono**: `backups.rs` non ha `faceplates` né `cornici`, che gli altri due hanno.
È il momento buono per chiedersi se vadano unificati in uno solo. **Non è una decisione presa.**

## 2.19.0 pubblicata (2026-10-23)

### La release

**2.19.0 costruita, pubblicata e taggata.** Non c'è nessuna 2.18: il salto è voluto.

| Tag | Config |
|---|---|
| `2.19.0-arm64` e `latest-arm64` e `latest-arm64-generic` | `sha256:e78c57ab7c99` |
| `2.19.0-amd64` e `latest-amd64` | `sha256:1b1137b327d3` |

Verificati **dal registry** con `podman manifest inspect`, non dal log della build — il 21-10 il
log diceva ok e il push era fallito. Dentro l'immagine: `org.opencontainers.image.version=2.19.0`,
le Novità in italiano (680 byte) e in inglese (654), e `net.soligo.sws.quadlet=6`, quindi
**l'aggiornamento si porta dietro i quadlet nuovi** — quelli che tolgono le etichette dal journal e
spengono il controllo di salute del viewer.

I quattro rami annidati sono stati squash-mergiati in ordine (albero di `main` identico a quello
del ramo più esterno) e cancellati. `main` e il tag sono su origin, 48 guardie su 48 verdi.

### Cosa c'è dentro

- **Il tubo segue l'oggetto mosso da una variabile**, su tutti e due i motori. Il difetto non era
  «non segue»: nasceva staccato già al primo fotogramma.
- **`sws-runtime --mcp`**: il progetto come server MCP in sola lettura, undici strumenti.
- **Il journal del pannello**: 71 % in meno. Non erano i messaggi di aggiornamento, era podman che
  scrive tutte le etichette del container dentro ogni evento.
- **OPC-UA, Fase 4a**: la scala **non era mai stata applicata**, e un valore illeggibile diventava
  zero.

### Da provare sul pannello, in ordine di quanto è veloce

1. **Il tubo** — gemelli `demo-items-*`, pagina «Base e comandi»: trascina il cursore e guarda il
   tubo fra il rettangolo e l'ellisse. Web e pannello.
2. **L'MCP** — `claude mcp add sws -- sws-runtime --mcp --project ~/sws_projects/<nome>`.
3. **Il journal e i quadlet** — aggiorna un pannello alla 2.19.0 e guarda se il `journalctl` resta
   leggibile. **Qui c'è l'unica cosa non provata**: che la chiave di quadlet `Label=nome=` diventi
   `--label nome=`. I flag li ho provati a mano con podman, ma qui non c'è il generatore quadlet
   (nasce con la 4.4, questa macchina ha la 4.3.1). Se non funzionasse, il journal resta com'è e
   nessun servizio si ferma.
4. **OPC-UA** — serve un server. **Attenzione**: se un tuo tag OPC-UA ha una scala, i numeri a
   schermo cambiano, perché prima non veniva applicata.

### Le tre decisioni che aspettano te

Tre documenti fatti per decidere, non per leggere. Ognuno ha le opzioni e cosa cambia.

| Documento | Cosa decide |
|---|---|
| [OPC-UA, le sei decisioni](docs/archive/2026-10-22-opcua-fase-4-decisioni.md) | come si collauda una struttura senza un server che le esponga; `NumericRange` indirizza **solo** gli array; da dove arriva il `DataType`; se le scritture dal server passano dal bus |
| [I certificati in un posto solo](docs/archive/2026-10-15-certificati-in-un-posto-solo.md) | otto scelte. «Serve una dipendenza nuova» era **falso**: `x509-cert` è già dentro il binario. Il trust store OPC-UA **non funziona**, e correggere il percorso non basta |
| [OpenPLC sul dispositivo](docs/archive/2026-10-20-openplc-sul-dispositivo.md) | cinque scelte, e la seconda decide tutto. Il conflitto sulla 8443 **non esiste più** |

### E il collaudo a schermo della Fase 2 dei tag

Mai fatto: 2 timbri su 6. È tuo, non si automatizza.

## Quattro lavori su rami annidati (2026-10-22, notte)

### Dove sta il lavoro: niente mergiato e niente pushato

```
main  26897523
 └─ feat/tubo-che-segue-gli-oggetti   (2 commit)
     └─ feat/mcp-sola-lettura         (2 commit)
         └─ fix/journal-del-pannello  (2 commit)
             └─ feat/tag-4a-opcua-difetti   ← qui
```

**Quattro squash merge in ordine**, dal più interno al più esterno — o uno solo del più esterno.

### 4. OPC-UA, Fase 4a — i difetti che non chiedevano una decisione

Dei dieci punti della Fase 4, **uno era già chiuso** e **tutti i numeri di riga erano vecchi**. La
fase si è spezzata in tre e la prima è fatta:

- il dispatcher usava `set` invece di `ingest`, e `ingest` è **l'unico** punto del `TagDb` che
  applica `to_eng` — `grep -rn to_eng` in tutto il workspace dà due righe e basta. Quindi su
  OPC-UA la scala **non è mai stata applicata**, e un tag dichiarato `u16` teneva 29.8;
- un `Variant` che il motore non sa leggere diventava `Float(0.0)`: un nodo array su un tag `f64`
  mostrava **zero come se fosse un dato**;
- in scrittura ogni intero partiva come `Int64`: su un nodo `UInt16` molti server rispondono
  `BadTypeMismatch`;
- fermare una sorgente OPC-UA costava **due secondi** pieni, perché il plugin si creava un token
  che non scattava mai e il supervisore buttava via il suo.

Più la lettura degli array, con il ri-annidamento (OPC-UA li tiene piatti, `Forma::Array` è
annidata). Le conversioni sono uscite in `valore.rs` e la consegna in `consegna()`, apposta per
poterle provare **senza un server davanti**: da 11 test a 21.

### Le tre decisioni che aspettano te

Sono tre documenti fatti per decidere, non per leggere. Ognuno ha le opzioni e cosa cambia.

| Documento | Cosa decide |
|---|---|
| [OPC-UA, le sei decisioni](docs/archive/2026-10-22-opcua-fase-4-decisioni.md) | come si collauda una struttura se un server con strutture non ce l'abbiamo; come si scrive dentro una struttura (`NumericRange` indirizza **solo** gli array); da dove arriva il `DataType`; se le scritture dal server passano dal bus |
| [I certificati in un posto solo](docs/archive/2026-10-15-certificati-in-un-posto-solo.md) | otto scelte. «Serve una dipendenza nuova» era **falso**: `x509-cert` è già dentro il binario. Il trust store OPC-UA **non funziona**, e correggerlo non basta |
| [OpenPLC sul dispositivo](docs/archive/2026-10-20-openplc-sul-dispositivo.md) | cinque scelte, e la seconda decide tutto. Il conflitto sulla 8443 **non esiste più** |

### Quello che resta della Fase 2 dei tag

Il **collaudo a schermo**, mai fatto: 2 timbri su 6. È tuo, non si automatizza.

## Tre lavori su tre rami annidati (2026-10-22, sera)

### Dove sta il lavoro: niente mergiato e niente pushato

```
main  26897523
 └─ feat/tubo-che-segue-gli-oggetti   (2 commit)
     └─ feat/mcp-sola-lettura         (2 commit)
         └─ fix/journal-del-pannello  (1 commit)   ← qui
```

Annidati di proposito (regola «un ramo alla volta», opzione 2): ognuno parte dal precedente, così
rientra passando da lì. **Servono tre squash merge in ordine**, dal più interno al più esterno —
o uno solo del più esterno, che contiene tutto. Prima però serve la conferma a vetro: la
*definition of done* chiede cinque cose e la quinta è la tua.

### 3. Il journal del pannello — il punto che avevi rimandato

Referto: [`docs/archive/2026-10-22-journal-del-pannello.md`](docs/archive/2026-10-22-journal-del-pannello.md).

Non erano righe del runtime: era **podman**. Ogni suo evento porta dentro **tutte** le etichette
del container, e il controllo di salute ne produce due ogni 30 secondi contro i **5 872 byte** di
etichette dell'immagine — dove viaggiano le Novità. Misurato su una finestra vera, non calcolato:
**71 % di journal in meno** azzerandole.

Due rimedi: le etichette di contenuto non entrano più nei container (tre quadlet più lo spec Rust
dei container di progetto sul VPS, dove sono uno **per progetto aperto**), e il viewer perde un
controllo di salute che **misurava il runtime** — `Network=host`, quindi il suo curl alla 7443
finiva lì — e che non leggeva nessuno.

**Non** ho allungato l'intervallo da 30 a 120 secondi, che la prima analisi dava come la mossa più
sicura: è il contrario, avrebbe fatto tornare indietro ogni aggiornamento.

*Da confermare sul pannello*: che la chiave di quadlet `Label=nome=` diventi `--label nome=`. Qui
non c'è il generatore quadlet (nasce con podman 4.4, questa macchina ha la 4.3.1), quindi ho
provato i flag a mano al livello di `podman run`, che è dove arrivano. Se non funzionasse, il
journal resta com'è e nessun servizio si ferma. **Quadlet 5 → 6**: l'aggiornamento se li porta
dietro da solo.

### Cosa è stato fatto, e cosa manca

**1. Il tubo segue l'oggetto mosso da una variabile** — piano
[`docs/archive/2026-10-21-tubo-che-segue-gli-oggetti.md`](docs/archive/2026-10-21-tubo-che-segue-gli-oggetti.md),
da seme a piano d'esecuzione con le misure dentro. **Fase 1 e 2 fatte, Fase 3 (il `motion`)
aperta** perché è una decisione di prodotto.

Il seme sbagliava su tre cose, e tutte e tre spostano il lavoro: sul web le posizioni risolte dai
binding **non** arrivavano al tubo (`resolveObject` gira per-oggetto dentro il disegno di quel
solo oggetto); il difetto non era «non segue» ma **nasce staccato già al primo fotogramma**; e le
proprietà che muovono una bocca sono sette, non due.

*Da provare a vetro*: gemelli `demo-items-*`, pagina «Base e comandi» — trascina il cursore e
guarda il tubo fra il rettangolo e l'ellisse. Sul web e sul pannello.

**2. `sws-runtime --mcp`: il progetto come server MCP in sola lettura** — il piano di Q26 è in
[archivio](docs/archive/2026-09-18-mcp-editing-con-ia.md): cinque delle sue sei domande erano già
decise dal codice, mancava solo l'involucro. Undici strumenti, nessuno che scrive.

*Da provare*: `claude mcp add sws -- sws-runtime --mcp --project ~/sws_projects/<nome>` e poi
chiedere qualcosa sul progetto. Istruzioni in `docs/HOWTO.md` capitolo 26.

### Due decisioni prese senza di te, da ribaltare se sbagliate

Le ho prese per poter procedere; sono scritte anche nel piano, nella sezione che le nomina.

1. **Il tubo resta attaccato alla bocca** e il ricalcolo scatta **al cambio di posizione**, non
   per fotogramma. La prima non era nemmeno una scelta: il codice l'aveva già decisa, l'aggancio
   è sempre stato un riferimento e non una coordinata congelata.
2. **I punti intermedi disegnati a mano restano dove sono**; si muovono solo i capi agganciati.
   La scelta opposta costa poco: `instrada` accetta già una lista di `Tappa` qualsiasi. È una
   domanda di prodotto — «un gomito disegnato a mano trasla con l'oggetto o no?».

### Due strumenti nuovi che restano, oltre alle funzioni

- **`sws-lvgl-viewer --cambia-tag "nome=valore"`**: con `--istantanea`, cambia i tag a metà
  fotografia e continua a disegnare. Prima **tutto ciò che vive in `update_bindings` era fuori
  dalla portata di qualunque guardia**: il tempo di `--istantanea` è simulato, 60 secondi di LVGL
  costano 0,15 secondi di orologio, e un `curl` da uno script arriva sempre a viewer già finito.
  Ora si misura, e non solo per i tubi.
- **Due guardie nuove**: `check_tubo_segue_lvgl.sh` e `check_mcp.sh`, entrambe provate rosse
  togliendo la correzione. Quelle con stack sono 35.

### Il difetto che solo la prova ha trovato

Il banner del primo accesso stampava su `stdout`, che con `--mcp` è il canale del protocollo: sei
righe davanti alla prima risposta. Un client vero si stacca, e nei log non resta niente — è il
client a chiudere. Nessuna lettura del codice lo avrebbe prodotto.

### Il prossimo passo

Confermare i due lavori, mergiare, e poi **il journal del pannello**, che resta il punto aperto
di stamattina. Una misura in più da quella sessione: lo scettico ha smontato due dei tre conti
(journald deduplica i valori di campo, quindi le etichette **non** si pagano due volte per
evento; e la mossa «intervallo 30 s → 120 s», data come la più sicura, è quella che può far
tornare indietro un aggiornamento, perché con `Notify=healthy` il primo controllo fallisce sempre
e lo stato arriva a ≈ un intervallo, contro i 90 s di `TimeoutStartSec` predefinito). L'opzione
che nessuno aveva visto: il controllo di salute del **viewer** non lo legge nessuno, e spegnerlo
dimezza il carico senza rischi.

## 2.17.0 in produzione, i piani di settembre chiusi (2026-10-22, pomeriggio)

### Lo stato in tre righe

- **2.17.0 è costruita, pubblicata e collaudata**: `ghcr.io/soligolab/sws-runtime:2.17.0-arm64`
  (config `sha256:58170a4e689d`) e `:2.17.0-amd64` (`sha256:9a433d1d1ca3`), con `latest-*` sugli
  stessi digest. Il maintainer ha aggiornato il WP630 dall'IDE e ha confermato i quattro controlli
  a vetro. Il tag è stato creato **costruendo l'immagine**, come vuole la regola.
- **I piani vivi sono 19**, erano 32 stamattina. Di settembre ne restano due, e sono lavoro vero:
  [riorganizzare i file dell'editor](docs/plans/semi/2026-09-22-riorganizzare-i-file-dell-editor.md)
  (16 385 righe da dividere) e
  [tag come oggetto unico](docs/archive/2026-09-21-gestione-tag-oggetto-unico.md) (Fase 4 OPC-UA a
  zero righe, più il collaudo a schermo della Fase 2, 2 timbri su 6).
- **Niente rami aperti, albero pulito.**

### Fatto nel pomeriggio

**Tre piani di settembre archiviati**, dopo averli misurati contro il codice di oggi invece che
riletti:

- `2026-09-18-identita-utenti-istanze.md` (852 righe) — era in gran parte **falso**: OpenVPN non
  è mai esistito (al suo posto il tunnel WebSocket+yamux), la porta 8444 è 7443/7444 dal 21-10,
  `senza_autenticazione()` è stata cancellata, `ide_only` è diventato `FonteAutenticazione` con
  cinque varianti. Delle sue tre domande: **Q56 è costruita** (`sws-identita`), **Q44** vive nel
  piano cloud e in quattro piani archiviati, **Q54** è l'unica rimasta aperta ed è diventata il
  seme [utenti nati sul dispositivo](docs/archive/2026-10-22-utenti-nati-sul-dispositivo.md).
- `2026-09-18-workspace-dei-progetti.md` — chiuso dalla decisione «una radice alla volta».
- `2026-09-19-traduzioni-inglesi-revisione.md` — le voci inglesi dell'IDE, verificate.

**Un difetto trovato chiudendo il piano identità** e corretto: `POST /api/projects` prendeva per
buono l'`azienda_id` del corpo mentre scriveva il progetto dove diceva `parent_path`. Le due cose
potevano divergere, e allora il progetto stava fisicamente in uno spazio, risultava registrato in
un altro, e la quota la pagava chi non c'entrava. Ora **il segmento lo decide il percorso**, e la
richiesta viene rifiutata se contraddice l'azienda scelta; lo stesso buco c'era nel controllo di
quota di `upload_project_zip`. Test nuovo: `il_segmento_lo_decide_il_percorso`.

**Un secondo difetto, trovato da un avviso del compilatore** (`fn si() is never used`): l'avviso
dell'IDE «il collegamento c'è ma le credenziali non valgono più», introdotto il 16-10, non poteva
comparire **mai**. `RemoteStatus` aveva `skip_serializing_if = "std::ops::Not::not"` sul campo
`autenticato`, che lo toglieva dal JSON esattamente quando valeva `false` — e l'IDE lo legge con
`s.autenticato === false`. Ora il campo si serializza sempre. Test nuovo:
`il_collegamento_scaduto_si_vede_nel_json`. Voce in `NOVITA.yaml` sotto `Unreleased`.

**Due avvisi del compilatore spiegati invece che spenti**: `finestra_parametri` e `modale` nel
modello LVGL dicono ora perché nessuno li legge — la sostituzione dei `{nome}` si fa sul JSON
grezzo prima di deserializzare, e il velo della finestra c'è sempre per decisione del maintainer.
Ora `cargo check` non ha più avvisi.

### Il prossimo passo

**Il journal del pannello**, esplicitamente rimandato a dopo questi task. Misurato:
`HEALTHCHECK --interval=30s` su due container e un blocco `NOVITA` da circa 2 000 caratteri
fanno **~10 MB al giorno** di journal. La premessa è confermata — il controllo aggiornamenti
legge le etichette dal **registry** (`aggiornamento.rs:340`), non dal container in esecuzione,
quindi azzerare le etichette del container dal quadlet non lo romperebbe. **Resta da provare con
podman** che `--label chiave=` sovrascriva davvero un'etichetta ereditata dall'immagine.

## Il corpo del testo, secondo giro: cursori, scelte, barre, tabelle e grafici (2026-10-22, mattina)

> **Superata nello stesso giorno**: i quattro rami sono stati squash-mergiati e sono dentro la
> **2.17.0**, costruita e pubblicata. Questa sezione resta come racconto del lavoro, non come
> stato: per lo stato leggi la sezione qui sopra.

### Dove stava il lavoro: quattro rami annidati, poi tutti mergiati

```
main  836ef61c
 └─ fix/conferma-avvisi-compatibilita   ab5c455e
     └─ feat/font-size-ovunque          7253cdd7
         └─ fix/novita-che-non-si-perdono  004ffd1b
             └─ feat/font-size-secondo-giro  2822cd20   ← qui
```

La catena è annidata di proposito (regola «un ramo alla volta», opzione 2): ogni ramo parte dal
precedente, quindi rientra passando da lì. **Servono la conferma del maintainer e poi quattro
squash merge in ordine**, dal più interno al più esterno — o, se si preferisce, un solo squash
merge del ramo più esterno, che contiene tutto.

### Fatto in questa sessione — il secondo giro di `font_size`, quattro commit

Quattro risposte del maintainer hanno sbloccato il giro: **«un campo per testo»**, **«le misure
derivano dal corpo»**, **«prima si allinea, poi il corpo»** (setpoint), **«si unifica tutto su
`font_size`»** (tabelle e grafici). Un commit per strato:

1. **`30eb2856` — la tabella usa `font_size`** come ogni altro tipo. `table_font_size` resta nel
   tipo, marcato deprecato, e resta **letto**: un progetto già installato non si riapre
   nell'editor prima di rivederlo sul pannello, e finché il campo vecchio si legge si disegna
   identico.
2. **`0273027e` — le misure derivano dal corpo**, nei due motori: `passo_riga`,
   `altezza_etichetta`, `altezza_valore` (poi `corpo_secondario`), in
   `sws-core/src/geometria_testo.rs` e `sws-editor/src/canvas/geometriaTesto.ts`, con la fixture
   condivisa `tests/fixtures/geometria-testo.json`. Il vincolo è un test a sé: col corpo di oggi
   escono i numeri di oggi — `passo_riga(13) == 28`, `altezza_etichetta(11) == 20`.
3. **`c812fc03` — `radio`, `slider`, `progress_bar`**, due testi ciascuno: `font_size` il testo
   primario e il campo nuovo **`label_font_size`** l'etichetta.
4. **`2822cd20` — i grafici**, un campo solo: `trend`, `bar_chart`, `pie_chart`, `xy_plot`.

**Otto divergenze web/LVGL chiuse per costruzione** (le prime due dal primo giro): checkbox e
navbutton; poi le opzioni di un `radio` e la sua intestazione, che ereditavano i 14 dello schermo
contro 13 e 11; il valore di uno `slider`, contro 12; gli spicchi di una torta, 11 contro 10; il
testo nel foro, 16 contro 13.

**Un campo nuovo tocca quattro posti, e due si dimenticano**: oltre al tipo TS e al modello del
viewer, va in `sws-web/src/synoptic.rs` — senza, la GET di un sinottico lo perde al primo
round-trip — e lo schema dell'assistente IA va **rigenerato** con
`./scripts/gen_synoptic_schema.py`. E in `CAMPI_SCALATI`: `label_font_size` è pixel come
`font_size`, altrimenti un cambio di risoluzione lo lascia indietro. Il test che se ne accorge è
`scalaPagina.test.ts`, e lo ha fatto.

### Cosa resta fuori, e perché

- **Il setpoint.** Non è un problema di corpi: i due motori mostrano oggetti diversi — tre righe
  e due pulsanti sul web (cinque corpi: 11, 10, 12, 12, 13), due righe e un overlay a schermo
  intero su LVGL. «Prima si allinea» è lavoro suo, e *chi* si allinea a chi è una scelta del
  maintainer: il valore grande e il tastierino a pieno schermo sono fatti per un dito su un vetro
  da 7". **Seme**: `docs/archive/2026-10-22-setpoint-i-due-motori-non-combaciano.md`.
- **`gauge`, `kpi_tile`, `data_log`**: non erano in questo giro. Il gauge ha lo stesso guasto del
  setpoint in piccolo — valore e unità sono due testi sul web e **una** etichetta sola su LVGL,
  quindi dargli un corpo oggi ingrandirebbe anche l'unità. kpi_tile e data_log hanno tre corpi
  ciascuno (etichetta 11, valore 26, unità 12) e nessuna divergenza nota.
- **Un difetto di tipo preesistente in un test**, non mio e non di questo giro:
  `sws-editor/tests/variabiliDispositivo.test.ts:34` — `Spread types may only be created from
  object types`. Non ferma `pnpm build` (vite non controlla i tipi dei test) né `vitest`, ma
  `tsc --noEmit` lo riporta. Viene da uno dei rami annidati precedenti.

### Verificato

`cargo check` verde, `pnpm build` verde, `./scripts/check_static.sh` **47/47 verdi**,
`pnpm exec vitest run` **1591/1591**, `cargo test` di `sws-core` (163), `sws-web` (586) e
`sws-lvgl-viewer` (302). `check_predefiniti` confronta **45** ripieghi col valore della tabella,
contro i 30 di due giorni fa.

**Manca la quinta voce della definition of done: la conferma del maintainer a schermo.** Da
guardare: un `radio` e uno `slider` col corpo alzato (le spaziature devono seguire), una tabella
e un grafico, e il confronto fra browser e pannello sui tipi che avevano una divergenza.

### Il pannello si guarda senza build, e stavolta si e' fatto

`sws-lvgl-viewer --istantanea` disegna una pagina e salva un PNG **senza dispositivo e senza
immagine**: il rendering LVGL e' interamente software, SDL2 e DRM servono solo a mostrarlo. Le
istantanee prima/dopo stanno in `tmp/font-size-istantanee/` (col loro `LEGGIMI.md`), prese dallo
stesso runtime con due binari — uno compilato da `main` in un worktree isolato, uno dal ramo.

Quanto cambia davvero sul pannello, contato in pixel su `demo-items-lvgl`:

| caso | pagina | pixel diversi da `main` |
|---|---|---|
| progetto deployato, **mai riaperto nell'editor** | Base e comandi | 161 — solo il valore dello slider (14 → 12) |
| | Grafici e tabelle | 83 — solo il testo nel foro della torta (16 → 13) |
| | Indicatori | 276, ma sono **solo l'orologio**: niente e' cambiato |
| dopo che l'editor ha scritto i predefiniti | Base e comandi | 1709 — le opzioni del radio, 14 → 13, cioe' il numero del web |

**Una cosa che le istantanee dicono gratis**: LVGL apre al massimo 16 corpi distinti e poi smette
**senza dirlo** (`lvgl_font.rs`, `lv_freetype_init(24, 16, …)`). Queste pagine ne aprono 7.
Nessuna pressione, e adesso si sa come misurarlo: la riga `[font] corpo Npx aperto (N in tutto)`
che il viewer stampa da se'.

### Una regressione vera, trovata dalle istantanee e non da un test (`bdd00eec`)

I due motori leggono `font_size ?? table_font_size ?? 11`, quindi **`font_size` vince**. Ma
`riempiPredefinitiOggetti` scrive nel file il predefinito di ogni campo che manca, e una tabella
con `table_font_size: 16` `font_size` non ce l'ha: all'apertura del progetto le veniva scritto
dentro `font_size: 11`, e da quel momento si disegnava a 11 su tutti e due i motori, senza che
nessuno avesse toccato quel campo. Il rimedio esisteva gia' due righe sopra, per una coppia di
campi della stessa forma (`fill`/`bg_color`). Due test lo inchiodano.

**Nel repo nessun esempio dichiara `table_font_size`**, quindi niente qui cambia — ma era un
campo offerto dal pannello proprieta', quindi un progetto di un cliente ce l'ha. Vale come
promemoria generale: **ogni volta che un campo nuovo ne affianca uno vecchio che il renderer
legge come ripiego, `riempiPredefiniti` va guardato**, perche' scrivere il predefinito nuovo
spegne il campo vecchio.

**L'altra faccia, cercata e non trovata**: rendere vivo `font_size` su tipi che prima lo
ignoravano vuol dire anche che un valore **gia' scritto e finora inerte** si sveglia. Dal
pannello proprieta' non ci poteva arrivare (su `main` il campo lo offrivano solo `text`,
`text_list`, `clock`, `pipe`), ma lo schema dato all'assistente IA lo elenca per tutti i tipi, e
un YAML si modifica a mano. Contato: **zero** oggetti dei tipi di questo giro portano gia' un
corpo, ne' nei 14 template del repo ne' nelle 36 pagine dei progetti veri di `~/sws_projects`.
**CasaDomotica non sta su questa macchina** e non e' stata controllata: se dopo il merge un suo
grafico cambia dimensione, e' questo.

### ▶ FATTI IL 22-10-2026, ramo `fix/finestre-modali-lvgl` — da collaudare sul vetro

Tre piani chiusi, tutte le decisioni prese col maintainer e scritte nei piani prima di scrivere
codice. **Niente mergiato e niente pushato.**

| piano | cosa |
|---|---|
| [finestre modali](docs/archive/2026-10-22-finestre-modali-su-lvgl.md) | `close_popup` non lo ascoltava nessuno: ora la finestra c'è davvero, col velo, la barra e il ✕ |
| [setpoint](docs/archive/2026-10-22-setpoint-i-due-motori-non-combaciano.md) | il pannello si allinea al web: riga «Attuale:», campo, ✓ e ⌨ |
| [sessione dopo il deploy](docs/archive/2026-10-22-sessione-che-non-sopravvive-al-deploy.md) | quattro rimedi, dalla causa a chi doveva accorgersene |

**Le prove che costano niente e che si rifanno**: `tmp/prova-finestre/` ha un progetto scritto
apposta e le istantanee. Chiudendo la finestra, in tutti e due i modi, la pagina sotto torna
**identica a prima — zero pixel di differenza**. È la prova che il ripristino funziona, e nessun
test unitario la poteva dare.

**Quattro divergenze web/LVGL trovate strada facendo**, nessuna segnalata:

1. la sostituzione dei parametri su LVGL toccava **tre campi** (`tag`, `label`, `text`) contro
   *ogni stringa* del web: un faceplate con `state_tag: "{p}.running"` mostrava il segnaposto
   grezzo sul pannello e il valore giusto nel browser;
2. il valore del setpoint ereditava i 14 dello schermo contro i 12 del web;
3. mancava lo spazio prima dell'unità: «0.0bar» contro «0.0 bar»;
4. `open_faceplate` non era gestito affatto — quel bottone non faceva niente neanche lui.

**Da guardare sul vetro**, perché un numero non lo può dire:

- **il gesto del setpoint è cambiato**: il tastierino non scrive più da sé, riempie il campo e il
  ✓ scrive. Due passi invece di uno, più sicuro per un setpoint d'impianto, ma è il gesto che
  l'operatore conosce;
- **i setpoint esistenti si allargano**: sono sette fra template e progetti veri, stanno tutti a
  48 px e crescono tutti a 61. Su un sinottico denso può finire sopra quello sotto;
- la finestra modale su un vetro da 7", col `button-b_48` vero di «CasaDomotica (WP630_LVGL)»;
- dopo un deploy: la barra deve dire la verità, i comandi che non si possono più fare devono
  sparire, e una scrittura rifiutata deve **vedersi**.

**E la predizione da verificare**: ridistribuendo **due volte** lo stesso progetto, la seconda
volta la sessione non deve cadere affatto.

### ▶ RACCOLTA DIFETTI DAL COLLAUDO DEL MAINTAINER (22-10-2026) — la lista e' aperta

Il maintainer sta provando l'applicazione e segnala man mano. **Le voci 1 e 2 sono state
corrette** (vedi la sezione qui sopra); la **3 no**, per sua istruzione: «il journal lo sistemiamo
solo a lavoro finito su questi task». La lista resta aperta.

#### 1. «Chiudi finestra» non funziona su LVGL

Trovato dal maintainer sul WP630 il 22-10-2026, provando «CasaDomotica (WP630_LVGL)»; caso
`button-b_48`. **Diagnosi fatta, correzione no** (istruzione: «il bottone sistemalo poi prima
della build»).

**Non e' un difetto di un bottone: l'azione non esiste su quel motore.** `close_popup` non
compare **da nessuna parte** nel crate `sws-lvgl-viewer` — l'unica occorrenza in Rust e' una
fixture di `sws-web/src/validate.rs:2615`. Il bottone viene disegnato, cliccato, e non succede
niente perche' nessuno lo ascolta.

Il perche' sta nel ripiego dell'altra meta': su LVGL le finestre non ci sono, e `open_popup` e'
gia' tradotto in **naviga alla pagina a schermo pieno**, senza parametri — ripiego scelto dal
maintainer il 17-10-2026, `pagina_della_finestra` a `lvgl_render.rs:3529`. Ma se aprire una
finestra e' una navigazione, **chiuderla deve essere un ritorno**, e il ritorno non c'e': la
navigazione del viewer e' un `nav_tx: Sender<String>` che porta un id di pagina e basta
(`main.rs:1437`), senza nessuna storia.

**Forma del rimedio, da confermare**: un `Option<String>` accanto al ciclo di navigazione, scritto
quando la navigazione nasce da `pagina_della_finestra`, consumato da `close_popup`. La domanda
aperta e' cosa deve fare il bottone **quando non c'e' niente da cui tornare** (l'operatore e'
arrivato li' con un navigatore di pagine): niente, o la pagina iniziale. Propongo **niente**, che
non puo' sorprendere.

#### 2. Dopo un deploy dal cloud si sembra collegati ma non lo si e'

Parole sue: «se su un progetto ho fatto il login per esempio come admin, e faccio un deploy da
sws.soligo.net, a video sembra di essere loggati ma non lo si e' davvero, devo fare logout e poi
rifare il login».

Due sintomi, e vanno spiegati tutti e due: **(a)** la sessione smette di valere dopo il deploy, e
**(b)** l'interfaccia non se ne accorge e continua a mostrare l'utente. Il dettaglio che
restringe il campo e' il rimedio: **logout + login sblocca, un ricaricamento no** — quindi la
cosa rotta e' persistita da qualche parte, non e' solo stato in memoria della pagina.

Indagine lanciata su quattro tagli (dove vive la sessione e cosa la uccide; perche' il client
continua a dirsi collegato; cosa riavvia davvero un deploy dal cloud; riproduzione). **Esito non
ancora letto** quando questa riga e' stata scritta.

#### 3. Il journal del pannello è saturato dalle etichette dell'immagine

**Da sistemare DOPO** (istruzione del maintainer: «il journal lo sistemiamo solo a lavoro finito
su questi task»). Trovato sul WP630 il 22-10-2026.

Podman scrive un evento `container health_status` nel journal a **ogni** controllo di salute, e
l'evento porta con sé **tutte le etichette del container** — che eredita da quelle dell'immagine.
Fra quelle ci sono `net.soligo.sws.novita.it` e `.en`, cioè **il testo intero delle Novità**: è il
nostro disegno, le note di rilascio viaggiano come etichette perché il pannello le mostri *prima*
di aggiornare.

Misurato: `HEALTHCHECK --interval=30s` (`deploy/container/Containerfile.aarch64:160`), **due**
container — `sws-runtime` e `sws-lvgl-viewer`. Il blocco `Unreleased` di `NOVITA.yaml` è **1 967
caratteri** fra le due lingue (2.16.2 ne aveva 365, 2.16.1 ne aveva 621). Due container ogni 30 s
fanno dell'ordine di **10 MB al giorno** di note di rilascio scritte nel journal di un pannello.
Nello screenshot del maintainer gli eventi cadono alle 10:06:39 / 10:07:11 / 10:07:42 per il
runtime e alle 10:06:45 / 10:07:16 / 10:07:47 per il viewer: i 30 s si vedono.

**Le strade, da valutare quando si arriva** (nessuna decisa):

1. **Spegnere l'etichetta sul container senza toccare l'immagine.** Il controllo degli
   aggiornamenti legge le etichette dal **registry**, non dal container che gira: il quadlet
   potrebbe dichiarare `Label=net.soligo.sws.novita.it=` (vuota) e l'evento non porterebbe più
   niente. Da **provare**, non da dare per buono: che una `--label` vuota sovrascriva quella
   ereditata va verificato con podman in mano.
2. Allungare l'intervallo del controllo di salute (30 s → qualche minuto). Dieci volte meno
   rumore, ma il rumore resta. `Notify=healthy` guarda il **primo** controllo, non la cadenza,
   quindi l'avvio non ne risente.
3. Mandare gli eventi di podman su file invece che nel journal (`events_logger` in
   `containers.conf`). Toglie il problema dal journal e lo sposta.

### Il WP630: installazione pulita, riuscita (collaudo del maintainer, 22-10-2026)

Installazione da zero col percorso copia-incolla — `podman pull`, estrazione dei quadlet
dall'immagine, `install-container.sh --pull` — su `rc-arm64`. **Tutti e sei i passi verdi**:
`/health` dopo 1 secondo, browser del pannello puntato su `127.0.0.1:7443`, viewer LVGL
installato, mount del device-tree, linger gia' attivo, codice di abbinamento mostrato. Le porte
nuove **7443/7444 reggono anche su un'installazione pulita**, non solo in aggiornamento.

Due cose da notare, nessuna delle due un difetto:

- *«commutazione web/LVGL: il runtime non ha ancora detto niente»* — giusto cosi': lo dice il
  progetto quando ne viene aperto uno, non l'installatore.
- L'immagine `rc-arm64` **non contiene il lavoro di questo ramo**, che non e' ne' mergiato ne'
  pushato: il WP630 collauda l'installazione, non il corpo del testo.

Resta aperto il seme `docs/archive/2026-10-21-installazione-con-un-comando.md`: cinque comandi
funzionano, ma l'idea era uno solo.

**Riabbinato e deployato**: col codice mostrato dall'installatore il pannello e' stato riaggiunto
da dentro un progetto e **il cloud lo ha riconosciuto come `wp630-ufficio`, il nome di prima**,
pur essendo una installazione da zero con cartelle dati nuove. Non e' un caso: l'identita' viene
dalla scheda, e l'installatore monta il device-tree apposta (riga «mount del device-tree
(seriale/modello della scheda) aggiunto»). Poi deploy di **«CasaDomotica (WP630_LVGL)»**, cioe'
il progetto di riferimento sul motore LVGL — ed e' provandolo che e' saltato fuori il bottone
«Chiudi finestra» qui sopra.

---

## ▶ Riprendere da qui — 2.16.0-rc.1 (ritenzione), console dei progetti aperti, avviso sul pannello (2026-10-21)

### Fatto, tutto su `main`

- **Ritenzione automatica dei datastore** (piano in [archivio](docs/archive/2026-10-20-ritenzione-automatica.md),
  `5fc20bfd` + `dbffbfb0`, **2.16.0-rc.1** taggata e pushata). Giro notturno all'ora del progetto (03:00
  predefinite), anteprima e conferma per datastore la prima volta, conferma che decade se i limiti si stringono,
  VACUUM oltre il 10 %. Provata dal vivo su SQLite, IDE → pannello, riquadro nel browser; corretto il primo giro
  che partiva un minuto dopo una conferma serale; anteprima sugli indici (6 M righe: 0,57 s release); fuso
  `local` ai container di progetto del cloud (erano UTC). **Non provati: PostgreSQL, il TC620.**
- **Immagini 2.16.0-rc.1 pubblicate**: arm64 `fa73d5b6…`, amd64 `35218…` (anche `rc-*` e `dbffbfb0-*`);
  `latest-*`/`2.15.0-*` intatti. **TC620 e VPS sulla rc** (quadlet committato, `682c4412`); immagini vecchie tolte.
- **Ramo 1 dei residui — console** (`ec6f9d2d`): i progetti aperti contati davvero per azienda (prima `0 / N`),
  elenco con i collegati e «Chiudi» con conferma (409 `{collegati}`). Provato con un gateway locale. **Non è
  nell'immagine**: va nella prossima rc.
- **Ramo 6 dei residui — avviso d'aggiornamento, server e viewer web** (`e44bd309`): torna sullo schermo anche
  con utenti; login al momento di applicare; `/api/system` ridotto e `/api/update/status` in lettura sulla 8443,
  scritture Admin fissate da test; esito in una striscia. **Non è nell'immagine.**
- Manuale rimisurato (ramo 2), laboratorio OpenPLC v4 misurato, seme «OpenPLC sul dispositivo».

### Da fare

1. **Ramo 6, viewer LVGL**: login dentro l'avviso via `net_worker` (il widget di login della pagina sta sotto il
   layer top, e il login non va mai in `spawn`); poi togliere i due cancelli di `aggiornamento.rs`. Si prova con
   `--avviso-di-prova` e sul pannello.
2. Una **rc nuova** con console e avviso web, e il collaudo di ritenzione + console sul VPS e sul TC620.
3. Gli altri rami dei residui (2 branding, 4 simboli Comandi, 5 `font_size`, 7 tunnel: misura il **26-10**).
4. Seme OpenPLC: tre misure prima della sessione di plan (immagine arm64 sul TC620, porta REST, jitter).

## ▶ Riprendere da qui — la 2.15.0, con S7, il tubo a clic e la sessione che resta (2026-10-20, pomeriggio)

### Rilasciata la 2.15.0

Tag `2.15.0` su origin, immagini pubblicate e **digest verificati** per tutte e due le
architetture: `2.15.0-arm64`/`latest-arm64`/`rc-arm64` su `c485dc79…`, i tre amd64 su
`aae6a1ec…`. Cloud sulla 2.15.0 (`5a3d2f29`, quadlet con **due** righe cambiate insieme:
`Image=` e `--gateway-immagine`). **Il WP630 non è ancora stato aggiornato**: sta su `rc-arm64`,
quindi basta `podman auto-update` o il pulsante nell'IDE.

### Cosa c'è dentro

- **S7: la sorgente non si era mai collegata a nessun PLC** — `Options::new` lascia i timeout a
  zero e `set_read_timeout(Some(0))` è `InvalidInput`. Più la porta configurabile. Collaudato due
  volte contro il laboratorio OpenPLC v4, la seconda rimontandolo da zero su `theobroma` dal
  materiale allegato al piano del manuale (l'AppImage dell'Editor è in `/home/ut1/openplc-editor/`,
  **non nel repo**; il laboratorio in `/home/ut1/openplc-lab/`, container `oplc-prova`).
- **Il tubo si disegna a clic**, come la polilinea: Shift per il tratto dritto (il flag vive nel
  dato, `PipePoint.dritto`, così LVGL disegna quello che hai disegnato), maniglie dei punti,
  anteprima che segue l'instradamento vero, e i capi che si agganciano a una bocca **solo se le
  sono vicini**. Il punto 6 del piano delle tubazioni è **fuori perimetro** per decisione del
  maintainer.
- **La sessione col pannello si rinnova da sola.** È il difetto tornato tre volte: dopo il primo
  deploy serviva Disconnetti + Riconnetti. Il token moriva e nessuno lo rinnovava; il rientro
  automatico esisteva ma girava *dopo* il caricamento e solo se quel deploy aveva sostituito gli
  utenti, quindi un «Invia ora» (parziale) non lo attivava mai.
- Oggetto nuovo **al centro di ciò che si vede**; pull git ad **Admin**; testo OPC UA corretto;
  tre commenti fermi al no-auth.

### Perché era sopravvissuto tre volte, e cosa l'ha chiuso

Il fallimento era **invisibile da tutte e due le parti**: il server non logga niente quando il
deploy fallisce, e il client buttava via il motivo dopo otto secondi, tenendolo solo nel `title`
del pulsante. In più le sonde appiattivano il 401 in «il dispositivo non lo sa fare», e il deploy
consigliava di **aggiornare il runtime del pannello** a chi doveva solo riautenticarsi. Ora c'è
un `warn!` col motivo vero, l'errore resta in testata finché non lo si chiude, e un 401 non si
confonde più con altro.

### Attenzione, imparata oggi

Una build di container **muove i tag di canale secondo la versione in `Cargo.toml`**: costruire
un'immagine di lavoro mentre la versione dichiarata è quella di una release già fatta sposta
`X.Y.Z-*` e `latest-*` su codice post-rilascio. È successo con la 2.14.0-amd64 e si è riparato
ripubblicando il tag dall'immagine vera. Dopo un rilascio, **alzare subito la versione**.

### Prossimo passo

1. Aggiornare il WP630 alla 2.15.0 e provare il tubo a clic e il deploy ripetuto sul cloud.
2. **Ritenzione automatica dei datastore**: decisa in ogni punto, non ancora scritta — vedi
   [residui dal manuale](docs/archive/2026-10-20-residui-dal-manuale.md) §2. `purge` esiste già su
   tutti i backend, manca chi la chiami; il modello è il task dei backup in `main.rs:741`.
3. Il **26-10**: `scripts/misura_tunnel.sh`, ramo 7 dei residui (settimana di misura dal 19-10).
4. Sul WP630 `utenti_dispositivo.yaml` è **vuoto**: nessun Admin del dispositivo, quindi la
   sessione dell'IDE vive nell'archivio che un deploy completo sostituisce. Crearne uno lo
   renderebbe immune.

---

## ▶ Riprendere da qui — laboratorio OpenPLC v4, S7 riparato su un ramo, e un seme (2026-10-20, mattina)

### ⚠ Un ramo aperto: `feat/s7-porta` (pushato su origin, **non mergiato**)

`git fetch && git checkout feat/s7-porta` per il collaudo. Un commit (`394be357`):
- **la sorgente S7 non si è mai collegata a nessun PLC**: `s7::tcp::Options::new` lascia i timeout a zero e
  `set_read_timeout(Some(0))` è `InvalidInput`. Ora 5 s;
- **porta S7 configurabile** (`port`, assente = 102; campo nella card S7): crate `s7` 0.1.9 vendorizzato in
  `sws-plugin-s7/vendor/` con `Options::with_port`, patch in `patches/s7/`, verificata da `check_vendor_patches.sh`
  (che ora controlla anche che `s7` sia preso dal vendor nel `Cargo.lock`);
- NOVITA sotto **2.15.0** (numero da confermare), CHANGELOG, capitolo 06;
- definition of done verde; provato dal vivo contro il laboratorio (lettura DB1/DB2, scrittura di `soglia_alta`
  riletta in Modbus). **Manca la conferma del maintainer**, poi squash ed eliminazione del ramo.

### Il laboratorio del tutorial (ramo 3 del manuale), misurato

- Il maintainer ha scelto **OpenPLC v4** (non la v3), con T14 EtherNet/IP **rimandato** e T01–T13 confermati.
- Funziona tutto il giro senza interfaccia grafica: `openplc-cli create/compile` (AppImage dell'Editor 4.3.2, da
  lanciare **senza `ELECTRON_RUN_AS_NODE`**, che l'estensione di VS Code mette nell'ambiente), poi `program.zip` dalla
  cartella `build/…/src` caricato con l'API REST del runtime (`/api/upload-file`), perché la CLI carica solo sulla
  porta 8443, quella del viewer SWS. Dettagli nel [piano del manuale](docs/archive/2026-10-19-manuale-rifatto.md),
  §«La misura, fatta il 20-10-2026».
- Il progetto di prova (pompa, serbatoio, allarme; server Modbus, S7, OPC UA) è allegato al piano in
  [`docs/plans/allegati/2026-10-20-laboratorio-openplc/`](docs/plans/allegati/2026-10-20-laboratorio-openplc/README.md),
  col giro di comandi che ha funzionato. Il T01 lo porta in `examples/laboratorio/` con lo script di avvio. Due cose imparate: un valore iniziale su una `%QW` non vale, e nel
  `nodeId` OPC UA non si scrive `ns=2;s=` (lo aggiunge il plugin).

### Seme nuovo

- [OpenPLC sul dispositivo](docs/archive/2026-10-20-openplc-sul-dispositivo.md): l'idea del maintainer di farne una
  funzione di SWS anche in produzione, con le misure di oggi e tre strade. Va discusso in una sessione di plan.

### Prossimo passo

1. Collaudo di `feat/s7-porta` e merge.
2. T01: il laboratorio nel repo, `scripts/laboratorio.sh` (avvia / carica / ferma), il capitolo.
3. Il 26-10: `scripts/misura_tunnel.sh` (ramo 7 dei residui).

## ▶ Riprendere da qui — il manuale rimisurato sul codice (2026-10-20)

### Fatto, tutto su `main` (non pushato)

- **Ramo 2 del [piano del manuale](docs/archive/2026-10-19-manuale-rifatto.md) chiuso**: capitoli 01–17 e l'indice
  `MAIN.md` rimisurati contro il codice, un ramo e uno squash per capitolo, ognuno letto dal maintainer prima del
  merge (sul cellulare, coi file mandati in visione). Riscritti 02 (ora «installa, entra, abbina»), 03 (18 crate, le
  porte col rimando al 18) e 12 (la scheda Git di oggi: chiave del progetto, prova, fork, tag, firma); gli altri
  passata di verità. Timbro di verifica e barra di navigazione su tutti, catena 01→18 completa.
- **Errori seri trovati e corretti**: il 17 dava la 8444 del pannello su `127.0.0.1` (ascolta su `0.0.0.0`,
  `main.rs:1432`); il 04 aveva un esempio Python con un'API inesistente e il formato `{:.1f}` (è `{value:.1f}`); il
  05 un widget «Valore» che non è un tipo; l'08 un `/ws/history` che non esiste e PostgreSQL «previsto» (c'è); il 07
  Telegram «feed globale» e `until_ms` (è `duration_ms`); il 15 le emoji «non disegnate» su LVGL (lo sono dal T-71).
- **Seme nuovo** [residui dal manuale](docs/archive/2026-10-20-residui-dal-manuale.md): due decisioni (pull git da
  Operator contro rollback da Admin; ritenzione dei datastore solo a mano) e quattro correzioni piccole
  (`SWS_IP_ALLOWLIST` che ripiega su `X-Forwarded-For`, commenti e un testo dell'interfaccia fermi alla no-auth e a
  prima della fiducia OPC UA al primo contatto).

### Da fare

- **Ramo 3 del manuale, il tutorial**: primo passo misurare OpenPLC Runtime v4 in container (piano, §Ramo 3).
- **Ramo 7 dei residui**: rifare `scripts/misura_tunnel.sh` il **26-10** (settimana di misura dal 19-10).
- Rilettura del capitolo 18 da parte del maintainer, ancora in sospeso.

## ▶ Riprendere da qui — la 2.14.0 rilasciata, e il piano che chiude le code (2026-10-19, pomeriggio)

### Fatto, tutto su `main`

- **Rilasciata la 2.14.0** (`e14fbe15`, tag `2.14.0`, su origin). **Non era mai stata rilasciata**: esistevano solo
  le sue note in `NOVITA.yaml`, scritte il 19-10 come cumulative perché «la 2.13.0 non è mai uscita come release»,
  ma i quattro file dicevano ancora `2.13.0-rc.3`, il CHANGELOG non aveva la sezione e il tag non c'era.
  `check_release_coerente.sh` taceva perché una `-rc` non pretende una sezione sua: la guardia copriva «release
  senza tag», non «release mai iniziata».
- **Immagini pubblicate e verificate nel registry**, dieci tag. `2.14.0-arm64`, `rc-arm64` e `latest-arm64` puntano
  tutti e tre a `eb2f930c…`; i tre amd64 a `cabd8e69…`. **La verifica dei digest è il passo che era saltato
  l'altra volta**: fino a stamattina `rc-arm64` era fermo al 16-10 e `2.13.0-rc.3-arm64` non è mai esistito (solo
  il gemello amd64), mentre le immagini arm64 del 17, 18 e 19 erano state pubblicate **solo** come tag di commit.
- **Capitoli 09 e 13 del manuale** riscritti contro il codice (`93014203`, `1798865f`) — ramo 2 del piano del
  manuale, due su diciassette.
- **Cinque piani archiviati** e il piano nuovo della chiusura dei residui (`c4e5e9c7`).
- `fix/scala-da-proposto` chiuso (`ae69bd51`): il «Da» proposto dal dialogo «Cambia risoluzione» è la misura dello
  schermo, non la più frequente.

### Il prossimo passo

**Il WP630 va aggiornato alla 2.14.0** e non è stato fatto: a fine sessione non rispondeva più né a
`192.168.1.73` né in mDNS. Quando torna raggiungibile: Configurazione → Istanza → Device → Connessione, oppure
`install-container.sh --pull`. Il pannello gira `2.13.0-rc.3` sul canale `rc-arm64`, e la 2.14.0 è una release,
quindi vale sia per il canale stabile sia per quello di prova.

Poi, a scelta: i diciassette rami del manuale (ne restano quindici, il prossimo è il **03**, da legare al 18), o i
sette della [chiusura dei residui](docs/archive/2026-10-19-chiusura-dei-residui.md). **Il ramo 7 di quel piano
conviene aprirlo presto**: la misura della tenuta del tunnel vuole sette giorni di calendario col WP630 acceso, e
nel frattempo si lavora ad altro.

### Tre cose misurate oggi che vale la pena non riscoprire

- **L'avviso di aggiornamento sullo schermo del pannello non può più comparire dall'11-10.** Il componente web e il
  gemello LVGL mostrano qualcosa solo se non esistono utenti; da quando un pannello senza utenti è «in attesa di
  abbinamento», appena lo si abbina nasce l'Admin del dispositivo e quella condizione non si avvera più. Cadono con
  lui anche l'esito dell'aggiornamento, l'avviso del quadlet e la domanda di conferma. **E il lavoro è lato
  server**: togliere il cancello dal client non farebbe comparire niente, perché `/api/system` e
  `/api/update/status` rispondono 403 a chi sta davanti al vetro. Decisione del maintainer: l'avviso si vede
  comunque, le credenziali di Admin si chiedono **al momento di applicare**. È il ramo 6 del piano nuovo.
- **Il rimedio previsto per il `font_size` non funzionerebbe**: scrivere quel campo su un bottone non fa niente,
  perché nessuno dei due motori lo legge per quel tipo (`fontSize={14}` cablato; su LVGL `apply_font_size` la
  chiamano tre renderer). Il lavoro vero è renderlo vivo. Ramo 5, su **tutti** i tipi.
- **I due residui del gateway sono un lavoro solo, e piccolo**: `Regia::aperti_di`, `::elenco` e `::chiudi`
  esistono già e non hanno un chiamante fuori dai test; la console intanto mostra `0 / N` a tutti perché legge
  `project_dir`, che sul gateway è sempre vuoto. Ramo 1.

---

## ▶ Riprendere da qui — il manuale rifatto: capitolo 18 fatto, poi revisione e tutorial (2026-10-19)

Piano: **`docs/archive/2026-10-19-manuale-rifatto.md`** (decisioni del maintainer già scritte lì).

- **Fatto**: capitolo 18 «Il container e la comunicazione» (`docs/manual/18_container_e_comunicazione.md`,
  `71194e9b`) — immagine sws-runtime nei tre ruoli, porte, flussi, tunnel, identità, TLS, variabili, diagnosi. **Da
  rileggere** dal maintainer.
- **Note di rilascio**: `NOVITA.yaml` 2.14.0 riscritta come cumulativa (`9fe842b2`); `docs/RELEASE_NOTES.md` è un
  rimando.
- **Ramo 2 pianificato (19-10, pomeriggio)**: tutti i capitoli misurati contro il codice e il lavoro scritto per
  ciascuno nel piano. Diciassette rami, uno per capitolo, nell'ordine indicato lì; riscrittura piena solo per 09, 12
  e 13. Le tre bugie più gravi: il **09** dice che l'autenticazione è opzionale (dal 06-10 un runtime senza utenti è
  **chiuso** e mostra il codice di abbinamento), tre rotte del **13** non esistono con quel nome, e i conteggi dei
  simboli sono sbagliati in quattro punti (22 o 40 contro 138).
- **Poi — ramo 3, Parte II tutorial**: un impianto unico che cresce da T01 a T14, laboratorio **OpenPLC Runtime v4**
  (Modbus TCP, S7, OPC UA) + **Mosquitto** (MQTT), ogni passo eseguito davvero e fotografato. Primo passo: misurare
  come si installa OpenPLC Runtime v4 in container e cosa espone. Il maintainer può scegliere di partire dal tutorial
  invece che dalla revisione.
- **Poi — ramo 4**: le schermate dei capitoli di riferimento (elenco delle inquadrature da approvare prima).

Cloud e TC620 sull'immagine `8785a4b2`.

*(Il ramo `fix/scala-da-proposto` è stato chiuso nel pomeriggio: squash `ae69bd51`, ramo cancellato.)*

## ▶ Riprendere da qui — programma funzioni utente, gruppi 1–4 chiusi (2026-10-19)

Su `main`, tutto squashato e pushato. Cloud e TC620 sull'immagine `8785a4b2` (scorciatoie comprese), pubblicata dopo
la chiusura.

| | |
|---|---|
| `1726ce25` | **gruppo 3** trend del pannello come il web (⤢ a schermo intero, preset 1h/8h/24h/7g), CSV del pannello dall'IDE; il tratto che oscillava era la decimazione prima dei secchi (anche web) |
| `acdb0b8e` + `0fcc95ac` | **gruppo 4** archivio dei progetti: segno `.archiviato`, non apribile, conta nella quota di spazio, **stessi permessi di eliminare** |
| `9c8e3108` + `0fcc95ac` | **gruppo 4** log del pannello nel log dell'IDE collegato, da INFO; **DEBUG a richiesta solo per l'amministratore di piattaforma** (bus dei log con filtro ricaricabile, file e stdout restano a INFO) |
| `8785a4b2` | **gruppo 4** scorciatoie da un registro unico, modificabili in Preferenze IDE; Ctrl+, editor ↔ Configurazione, Alt+PagSu/PagGiù |

Tutto **da collaudare** dal maintainer, insieme ai gruppi 1–2 e al lavoro del 17-18 elencato sotto.

### Da sapere

- **Prossima release: 2.14.0, non rc** (decisione del 18-10): al prossimo set di modifiche, versione nei quattro file,
  `[Unreleased]` → `[2.14.0]`, tag git e immagini con `latest-arm64`. Da chiedere: cosa fare delle voci `2.13.0` di
  NOVITA mai rilasciate; e NOVITA 2.14.0 è già a 15 voci (trend a schermo intero, archivio, log, scorciatoie non ci
  sono — vanno scelte).
- **CasaDomotica**: alla riapertura nell'IDE di prova risultava «unsaved» subito: una normalizzazione all'apertura
  cambia qualcosa (forse gli alias dei font). Da guardare. La nuova SystemInfo è sul VPS, non committata nel git del
  progetto, da mandare al TC620 con «Invia ora».
- **Lezione della sessione**: mentre gira una build delle immagini il checkout non si tocca (due volte fermata in tempo).
- Il test `abbinaPannelloCloud` è caduto una volta sotto carico e passa da solo: sensibile ai tempi.

### Prossimo

**Gruppo 5** del programma (`docs/archive/2026-10-18-programma-funzioni-utente.md`): pezzi rimasti di piani avviati —
strumenti ramo 3, tubo che segue l'oggetto mosso da una variabile, predefiniti fasi 2-3, tag fasi dopo la 2. Ognuno
va riletto contro il codice e chiede decisioni al maintainer.

## ▶ Riprendere da qui — programma funzioni utente, gruppi 1 e 2; SystemInfo di CasaDomotica (2026-10-18)

Su `main` (nessun push). Cloud e TC620 sull'immagine `0ee6de5d`.

| | |
|---|---|
| `917fd706` | il kiosk non si ricaricava dopo un deploy che sostituisce gli utenti (401 → baseline azzerata) |
| `48a94418` | rilievi falsi: navigatore nella cornice, finestre popup, bottoni con azione |
| `4509a02a` | **C8** capitolo 17 del manuale, «Sicurezza» |
| `980db664` | programma delle funzioni utente in nove gruppi (`docs/archive/2026-10-18-programma-funzioni-utente.md`) |
| `6d2494e8` | **gruppo 1**: il display LVGL segue la pagina (centrata), avviso `size_mode` su LVGL, l'editor propone una cornice |
| `0ee6de5d` | **gruppo 2**: sei font uguali su web e LVGL (anche a segmenti), grassetto vero sul pannello, guardia `check_font` |

**CasaDomotica, SystemInfo completa** (fuori dal repo, scritta sul VPS il 18-10 alle 15:55): pagina con gauge,
trend e riquadri, cinque finestre modali (CPU, temperature, memoria e disco, rete, dispositivo e lingua), 11 metriche
host nuove e tre tag calcolati. Backup in `~/sws-vps/progetti/prima-systeminfo-20261018-155523`. Non committata nel git
del progetto; da mandare al TC620 con «Invia ora».

**Prossimo: gruppo 3, trend LVGL.** Decisioni prese: preset di tempo, schermo intero, CSV scaricato dall'IDE collegato.
Causa del tratto che oscilla trovata, lato server: `Historian::query` decima per indice (anello RAM denso + SQLite
rado) e i secchi si calcolano dopo la decimazione. Correzione: aggregare i campioni interi prima di decimare.

## ▶ Riprendere da qui — onda 2 chiusa: banco, intestazioni di sicurezza, limiti (2026-10-17/18)

Su `main` (nessun push), squash e rami eliminati. Cloud e TC620 sull'immagine `efbc6e94`.
Verdi: `cargo check`, 572 test `sws-web`, 1534 del frontend, `pnpm build`, 45 guardie.

### Fatto, **tutto da collaudare** dal maintainer

| | |
|---|---|
| `34ef954c` | finestre popup: una pagina con `finestra` si apre sopra la corrente (`open_popup`/`close_popup`, parametri) |
| `3d7c33aa` | cornici ramo 3: testata/navigazione nei template, `oggetti_nelle_fasce` per sovrapposizione |
| `bd202076` | tendina dei tag (`TendinaFluttuante`): non la taglia più il pannello proprietà |
| `47608f4c` + `9d1affcf` | Dispositivi: utente e password per riga, «Connetti» sempre attivo; «Non salvato» corretto all'apertura |
| `e0f2ce4a` | deploy coerente: pagina illeggibile = errore col nome, `no-cache` sulle API di progetto, impronta su cornici/faceplate/ricette/immagini |
| `56cb0763` | **P5** banco `sws-banco` + `scripts/banco_prestazioni.sh`, misure TC620/x86 in `docs/manual/16_prestazioni.md` |
| `d4eb1d1b` | **C6** CSP (`script-src 'self'`, script in linea tolti dagli HTML), nosniff, referrer, HSTS solo in HTTPS; iframe da origini dichiarate (Istanza → Device → «Incorporamento in iframe») |
| `4b50cf5d` + `efbc6e94` | **C6** limiti per indirizzo (letture 500/75 s, scritture 100/25 s, 429 + `Retry-After`) |

Piano dell'onda 2 archiviato (`docs/archive/2026-10-17-onda-2-prestazioni-e-protezioni.md`).

### Da sapere

- **Nel cloud i limiti oggi non agiscono**: Traefik rootless vede ogni visitatore come `10.89.0.89`
  (rootlessport), quindi il gateway non conta gli indirizzi privati. Seme
  `docs/plans/semi/2026-10-18-indirizzo-vero-dietro-traefik.md`.
- **TC620 giù per disco pieno il 18-10 alle 05:40** (colpa mia): tredici immagini da 554 MB in `/home`, il restart
  falliva con `no space left on device`. Tolte le dieci più vecchie (restano `efbc6e94`/`rc-arm64`, `d4eb1d1b`,
  `prima-della-prova`), ripartito da sé. D'ora in poi la pulizia fa parte dell'allineamento. Sul VPS ci sono 32
  immagini amd64, con 31 GB liberi.
- Il primo avvio di un'immagine nuova sul TC620 supera due volte su due il `TimeoutStartUSec` (1 min 30 s) e
  riparte al secondo tentativo: da guardare.
- CasaDomotica sul pannello dà `NameError: _print_` nello script globale: serve un deploy dal cloud (noto).
- Semi nuovi: `2026-10-17-tag-uguali-ritrasmessi`, `2026-10-17-finestra-lvgl-misura-schermo`,
  `2026-10-18-indirizzo-vero-dietro-traefik`.

### Prossimo passo

Collaudo del maintainer delle righe sopra (sul TC620 o sul WP630, sono uguali); poi l'onda 3 del
[piano prima fascia e CRA](docs/plans/2026-10-15-piano-prima-fascia-e-cra.md).

## ▶ Riprendere da qui — quattro difetti del cloud, e il keepalive che non batteva (2026-10-16, sera)

Su `main`, squash e rami eliminati: `866ed2b9`, `38ddf462`, `22bca649`, `2d06f80f`, più la
decisione su CasaDomotica (`7995fa7a`).

Verde: `cargo check`, 562 test `sws-web`, 1523 del frontend, `pnpm build`, 44 guardie.

### I quattro difetti, tutti trovati col WP630 in mano

| | |
|---|---|
| `866ed2b9` | «Salva come» e «Rinomina» davano 404 nel cloud: chiedevano l'indirizzo al **container**, che risponde `-/progetto` — il nome della cartella montata, uguale per ogni progetto. Lo sa solo l'URL |
| `38ddf462` | un progetto con uno **spazio** nel nome risultava vuoto: il gateway leggeva il percorso grezzo e cercava `CasaDomotica%20(WP630)`. Le parentesi erano innocenti. Il 404 adesso si registra: prima era muto, ed è il motivo per cui è costato mezz'ora |
| `22bca649` | il deploy porta gli utenti del progetto e il token di prima muore, ma l'IDE restava verde. Ora riusa le credenziali del «Connetti»; se non ce n'erano lo dice, e `remote_status` riporta `autenticato` |
| `2d06f80f` | il keepalive del tunnel **non mandava niente** (difetto mio del 09-10): il WP630 si riapriva ogni quindici minuti esatti |

### Due volte una guardia o un test hanno fermato una correzione sbagliata

- la sonda `/api/auth/whoami` per capire se il token valeva: quella rotta sulla porta di gestione
  **non esiste** (`--no-admin`), avrebbe detto «token morto» a ogni deploy. Fermata da
  `ogni_chiamata_dell_ide_ha_la_sua_rotta_sul_dispositivo`;
- il primo keepalive apriva uno stream e lo lasciava cadere: **yamux non manda niente finché non
  c'è qualcosa da mandare**, quindi non sarebbe arrivato. Fermato dal test nuovo
  `il_battito_arriva_dall_altra_parte`. Adesso scrive un byte.

### In servizio

VPS gateway su `22bca649-amd64`. WP630 (**192.168.1.71** oggi, la tabella dice `.120`) su
`f1a493f4-arm64` con CasaDomotica, tunnel come `wp630-ufficio`.

**Pronta e non pubblicata**: l'immagine arm64 da `2d06f80f`, costruita a fine sessione. Un
`podman push` e il WP630 può prendere il keepalive.

**TC620 di casa (`tc620-garage`)**, 16-10 alle 22:42: su `d3280088-arm64` (pubblicata, ritaggata `rc-arm64`);
ripiego `df0e4092-arm64` e `prima-della-prova`. Prima dell'aggiornamento il tunnel si riapriva a intervalli irregolari
(13:53, 15:36, 18:35 UTC), non ogni 15 minuti come il WP630: misura di partenza per il keepalive. L'autopilota delle
22:00 non ha toccato il pannello (la rc.3 dichiarata è più nuova della rc.2 del canale). Lo script di CasaDomotica con
`log` fallisce ancora all'avvio: serve il deploy dal cloud.

### Il prossimo passo

1. **Misurare il keepalive sul WP630**: pubblicare l'arm64, aggiornare il pannello e guardare se
   il ciclo dei quindici minuti sparisce (`journalctl --user -u sws-runtime | grep "tunnel aperto"`).
   È la verifica vera della correzione, e non è stata fatta.
2. **P1 popup generici**, decisioni prese il 16-10: modali e non modali scelti dalla pagina, **uno
   alla volta**, e **prima il web** — su LVGL il popup non esiste affatto (nemmeno quello dei
   faceplate), quindi la finestra sul pannello è una fetta sua. Sul web metà c'è già:
   `FaceplatePopup` (`SvgCanvas.tsx:3360`) è già un modale completo, va generalizzato perché il
   contenuto sia una **pagina**.
3. **Cornici, ramo 3**: il manuale le nomina **due volte in tutto**, dentro la sezione del cambio
   di risoluzione — manca il capitolo. E nessun template le usa (`examples/templates/*/cornici`
   non esiste).

### Lasciato aperto di proposito

- **Il limite del cambio di risoluzione** per gli oggetti senza `font_size`: la tabella dei
  predefiniti condivisa ha `font_size` per **quattro tipi soli** (`text`, `text_list`,
  `state_lamp`, `pipe`); il corpo del testo di un bottone vive dentro i due motori. Metterlo nella
  tabella materializza un valore dove oggi non c'è, **su ogni progetto esistente**: se il numero
  non coincide con quello che i motori usano, cambia la resa di tutti i testi. Il piano lo
  segnava già «da decidere», ed è una decisione.
- **Lo script di Sandokan con `log`**: è contenuto di un progetto del maintainer, non codice.
  Sul WP630 fallisce a ogni avvio (`NameError: name 'log' is not defined`) e si risolve con un
  deploy di CasaDomotica, che nel cloud ha già `print`.
- I tre difetti del [piano del 14-10](docs/archive/2026-10-14-revisione-ide-collaudo-wp630.md) —
  tendina dei tag, dispositivi registrati, «Invia ora» — sono ancora tutti aperti, verificati nel
  codice di oggi.

## ▶ Riprendere da qui — cornici, Data e ora, cambio di risoluzione in servizio (2026-10-16)

- **Su `main`** (squash, rami eliminati): fix del gateway per il container sparito (`0c6ce178`), oggetto
  «Data e ora» `clock` (`c741f6f3`), cornici di pagina (`49b3c6af`), cambio di risoluzione del progetto (`92f4ec68`).
  Dentro gli squash anche:
  - il motivo del dispositivo nei 502 di `/api/remote` (prima «runtime unavailable»);
  - l'esempio di script globale con `print()`;
  - LVGL che legge le serie di grafico senza colore (SystemInfo di CasaDomotica non si apriva dal navigatore);
  - le pagine servite dal navigatore della cornice non più orfane.
- **In servizio**: VPS gateway su `ghcr.io/soligolab/sws-runtime:df0e4092-amd64`; **tc620-garage** (TC620 di casa) su
  `df0e4092-arm64`, ritaggata `rc-arm64`, con l'immagine di prima come `prima-della-prova`. **Attenzione**:
  autopilota del pannello alle 22:00 ogni giorno (impostato su richiesta) + `AutoUpdate=registry` → stasera torna alla
  rc.2 pubblicata.
- **Da provare dal maintainer**: cornici e cambio di risoluzione su CasaDomotica (backup in
  `~/sws-vps/backup-manuali/` sul VPS); deploy di CasaDomotica sul pannello per portargli lo script corretto
  (nel cloud già `print`, sul pannello ancora `log`).
- **Restano**:
  - cornici ramo 3 (template, manuale, NOVITÀ fatta) e la proposta di una cornice alla prima pagina;
  - il limite del cambio di risoluzione per gli oggetti senza `font_size` (vedi piano);
  - Sandokan ha ancora lo script con `log`;
  - onda 1 P1 popup generici.
- Semi nuovi: [font e display a segmenti](docs/archive/2026-10-15-font-e-display-a-segmenti.md).

## Sessione precedente — git nel cloud in servizio, onda 1 avanti (2026-10-15, pomeriggio)

- **Su `main`**: C3 default sicuri (`15aafc0e`), git nel cloud e sui pannelli (`9260a9b4`). **Non pushati.**
- **VPS**: gateway su `ghcr.io/soligolab/sws-runtime:9260a9b4-amd64` (tag di commit, pubblicato a mano: `--push`
  avrebbe spostato `2.13.0-rc.3-amd64` e `rc-amd64`); copia del quadlet salvata come `sws-gateway.container.prima-git-*`.
  Il container di CasaMauro è stato tolto: rinasce con git alla prossima apertura.
- **Da provare dal maintainer**: su CasaMauro, Git → «Genera la chiave del progetto», registrarla come deploy key
  (con scrittura) su GitHub, «Usa questa chiave», push.
- **Prossimo dell'onda 1**: P1 finestre popup generiche (modali e non modali).
- Semi nuovi: [certificati in un posto solo](docs/archive/2026-10-15-certificati-in-un-posto-solo.md) (con l'onda 3).

## ▶ Riprendere da qui — onda 1: CRA P0 chiuso, avanti coi default sicuri (2026-10-15)

Piano [`docs/plans/2026-10-15-piano-prima-fascia-e-cra.md`](docs/plans/2026-10-15-piano-prima-fascia-e-cra.md)
(nasce dalla [gap analysis SCADA](docs/archive/2026-10-15-gap-analysis-scada-professionali.md)).

- **Fatto e pushato**: C1 + C2 (`ec630d24`) — `SECURITY.md`, `/.well-known/security.txt`, procedura art. 14;
  alias `security@soligo.net` verificato e segnalazione privata GitHub attivata dal maintainer; ENISA rimandata.
- **Prossimo**: C3 (OPC UA `trust_all_certs` → `false`, `/metrics` protetto, sandbox Python obbligatoria), poi P1
  popup generici (scelta: modali e non modali, più non modali insieme).

## ▶ Riprendere da qui — tubazioni su main e pushate (2026-10-15)

- **Rami A e B su `main`** (`86cea9a4`, `6e3a80c6`), squash dopo l'ok del maintainer, **pushati** su origin.
  Nessun ramo aperto.
- B: otto stili 2.5D ed estremità selezionabili, disegno condiviso web/pannello (stessa stringa SVG, fixture),
  anteprima nel pannello, template aggiornato. Provato dal vivo in locale; **collaudo sul TC620 di B non fatto**.
- Restano: il punto 6 del piano (tubo che segue oggetti mossi da una variabile, da confermare); le sottili
  giunzioni nei gomiti, visibili solo ingranditi; il ramo 3 di `strumenti-simboli-comandi` (famiglia «Comandi»).


Piano [`docs/archive/2026-10-15-tubazioni-bocche-e-stili.md`](docs/archive/2026-10-15-tubazioni-bocche-e-stili.md).
Ramo A **su `main`** (`86cea9a4`, ok del maintainer); **non pushato**. Si apre `feat/stili-tubo` (ramo B), con le
estremità selezionabili chieste dal maintainer.

- Fatto: bocche nel manifesto (116 su 57 simboli, dalle flange del generatore); aggancio con meet, specchiatura e
  rotazione; `orthogonal`/`diagonal` calcolati (web e LVGL, fixture condivisa calcolata anche in Python); calamita
  nell'IDE; menu dei capi nel pannello; avviso del validatore; i tubi nuovi nascono ortogonali.
- Provato dal vivo: runtime di prova con pompa → valvola → serbatoio, più pompa ruotata e valvola specchiata;
  web e istantanea LVGL coincidono; calamita con Playwright (10 bocche visibili, aggancio a `pompa/n-left`).
- Trovati e corretti nel collaudo: l'inversione a U attraverso il serbatoio, e i tubi agganciati con `points`
  vuoti che non avevano maniglie.
- Fuori piano (dichiarato): il percorso non aggira gli ostacoli.
- Dopo: ramo B, gli otto stili 2.5D.

## ▶ Riprendere da qui — il simbolo che comanda, collaudato sul TC620 (2026-10-14, notte)

**Su `main`** (`163a4921`, squash dopo l'ok del maintainer, 15-10), insieme al ramo annidato delle correzioni. Nessun ramo aperto. **Non pushato.**

- Fatto: le sette modalità del bottone su LVGL; il simbolo che comanda (`command_tag`, scelta del maintainer);
  template nuovo `comandi-pompa-pozzo`.
- **Collaudo sul TC620** con l'immagine arm64 del ramo caricata a mano (archivio, **non** pubblicata: `--push`
  avrebbe spostato `rc-arm64`), in un container di prova su 8593/8594 accanto a quello del maintainer, poi tolto
  insieme ai dati e all'immagine:
  - LVGL arm64 (`--istantanea --tocca`): 12 tocchi su 12 come previsto, conferma del faro con Conferma/Annulla;
  - web: 10 scritture su 10 accettate, valori riletti dal runtime del pannello.
- **Ramo annidato `fix/viewer-sessione-e-lvgl`** (da `feat/simbolo-che-comanda`, 15-10): corretti i tre difetti
  qui sotto — sessione del viewer, etichette dei bottoni LVGL, valore di barra e cursore LVGL. Rientra dal ramo padre.
- ~~Da fare in un ramo a parte~~ — difetto trovato nel collaudo, non di questo ramo:
  `sws-editor/src/viewer/RuntimeViewer.tsx:124` al montaggio sostituisce **sempre** il token con `no-auth`
  (`whoami().then(me => setAuth("no-auth", …))`). Un operatore loggato che ricarica la pagina del viewer perde la
  sessione, e su un pannello abbinato ogni sua scrittura torna «forbidden: Operator+ required». La correzione
  sembra quella già fatta in `App.tsx` (~760): tenere il token vero se c'è e funziona.
- Osservato su LVGL, prima di questo ramo: le etichette dei bottoni stanno in alto a sinistra (sul web centrate) e
  la barra di avanzamento mostra «0.0» sopra la propria etichetta.

## ▶ Riprendere da qui — Strumenti riorganizzato su `main`, si apre il ramo 2 (2026-10-14, sera)

Piano [`docs/archive/2026-10-14-strumenti-simboli-comandi.md`](docs/archive/2026-10-14-strumenti-simboli-comandi.md).

- **Ramo 1 chiuso** (squash `ff9d07c1`, ok del maintainer sugli screenshot): dieci gruppi, icone SVG
  (`editor/iconeStrumenti.ts`, misura 16/20/24/28 nelle Preferenze IDE), simboli famiglia ▸ tipologia ▸
  simbolo con anteprima, filtro in cima a Strumenti, guardia `check_icone_strumenti`. **Non pushato.**
- **Prossimo**: ramo 2 `feat/simbolo-che-comanda` — le sette modalità del bottone su LVGL (oggi solo
  `write`), poi il simbolo che comanda (modalità + assegnazioni anche su `type: symbol`).
- Screenshot fatti con un'istanza di prova `--instance 7` (porta 8472) e Playwright: la ricetta di
  accesso è `primo_amministratore_ide` di `scripts/accesso_guardie.sh`.

## ▶ Riprendere da qui — le guardie con lo stack tornano verdi (2026-10-14, notte) — su `main`

**Su `main`** (squash `02ce2c35`, dopo l'ok del maintainer). Ramo e worktree eliminati; l'IDE 8460
riacceso da `main`. **Pushato** su origin a fine giornata. Quasi tutto in `scripts/`; una sola correzione nel prodotto,
l'istantanea (sotto).

**Esito di `./scripts/verifica_completa.sh --solo-stack`**: 32 guardie su 33 verdi. Resta rossa
`check_e2e`.

**Cosa era rotto.** 31 guardie con lo stack su 33 erano rosse. Tutte rosse davvero, nessun falso
verde. Due cause:
- dal 06-10 l'IDE chiede le credenziali dell'installazione;
- dall'11-10 un pannello senza utenti è «da abbinare» e risponde 401 a tutto.

Più due mancanze della macchina: la CLI `sqlite3` (ora le guardie usano python3 se manca) e il
Chromium di Playwright (installato con `pnpm exec playwright install chromium`).

**Cosa ho fatto.**
- 24 guardie che non provano l'autenticazione: `--senza-autenticazione`.
- `check_forme_lvgl`: serve la libreria con `--www` e guarda la mandata della pompa nuova.
- 7 guardie che provano l'autenticazione: entrano come una persona, con il nuovo
  `scripts/accesso_guardie.sh` (primo amministratore dell'IDE, abbinamento del pannello).
- Due asserzioni rovesciate di proposito, perché il comportamento è cambiato l'11-10:
  - `check_deploy_preserve` caso 7: togliere gli utenti del progetto **non** apre più il pannello;
  - `check_connessione_remota`: un pannello senza utenti chiede il codice invece di connettersi.
- Il 409 «primo utente non Admin» non si raggiunge più dall'API di un dispositivo: quando si
  può creare un utente, l'Admin del dispositivo c'è già. Resta nei test di `router.rs`.

**Trovato strada facendo, nel prodotto: gli «occhi» dell'assistente erano ciechi dall'11-10.** Il banco
di prova dell'istantanea è un pannello senza utenti, quindi «da abbinare»: il viewer fotografava il
codice di abbinamento, sempre, a 800×480. Corretto in `istantanea.rs`: il banco nasce con un account che
nessuno può usare (password casuale, non conservata). Non `--senza-autenticazione`, che sul cloud il
runtime rifiuta.

**Resta rosso: `check_e2e`, 4 test su 6.** Le spec Playwright fanno chiamate senza token e cercano
testi dell'interfaccia che sono cambiati. Era già segnato «non è un gate» nel suo commento. È un
lavoro sulle spec in `sws-editor/e2e/`, non sullo script.

**Da fare**: aggiornare le spec di `check_e2e`, quando capita. Il collaudo del maintainer su questo
lavoro non c'è stato («ora non ho tempo di riprovarlo»): se salta fuori un difetto, un ramo di fix da
`main`.

**Giornata chiusa il 14-10-2026 sera**: `cargo check`, `pnpm build` e `check_static` verdi, nessun ramo
aperto, `main` pushato. Prossimo passo suggerito: le spec di `check_e2e`, o un collaudo sul WP630 della
libreria di simboli (Fase 7) con dati veri.

## ▶ Riprendere da qui — libreria di simboli SCADA: tutte e sette le fasi su `main` (2026-10-14, sera)

**Le Fasi 1–7 sono su `main`**: sette squash, dopo l'ok del maintainer. La libreria ha **138 simboli**
in quattro famiglie (178 disegnati sul pannello contando i 40 alias dei builtin storici).
- Rami e worktree `/home/ut1/sws-simboli` eliminati; alberi verificati identici prima di cancellare.
- I servizi di prova del worktree (8464, 8447, 8448) sono spenti; i loro dati sono copiati in
  `scratchpad/dati-prova` (non viaggiano con git).
- IDE 8460 riacceso da `main` (brand Pixsys, progetti in `~/sws_projects`).
- I piani sono conclusi e in `docs/archive/`.
- **Pushato** su origin a fine giornata (14-10, sera).

**Prossimi passi possibili**:
- ~~le 31 guardie con lo stack senza `--senza-autenticazione`~~: fatto, vedi sopra;
- il numero di versione è ancora `2.13.0-rc.3` mentre NOVITA ha il blocco `2.14.0`: si allinea al rilascio.

### Fasi 1-6 (14-10-2026)

**6b fatta** dopo l'ok del maintainer sui sostitutivi: tolti `library.tsx`, `draw_symbol` (≈1300 righe) e `VENDORED`; gli id builtin sono alias per sempre (`BUILTIN_STORICI`).

**Fase 6a** sul ramo `feat/simboli-lib-sostitutivi`, annidato sulla 5:
- i 31 sostitutivi, quindi 47 disegni, e tutti e 40 i builtin con `replaces`;
- gli alias su web e LVGL, col builtin di prima come ripiego;
- il comando «Adatta le proporzioni»;
- la voce `compatibilita` in NOVITA, perché l'aspetto dei sinottici esistenti cambia.

`check_simboli_lvgl` è verde su 87 simboli. **Resta la 6b**: togliere il JSX dei builtin e `draw_symbol`,
che oggi fanno da ripiego solo se il manifesto non arriva. Va decisa col maintainer dopo aver visto i
sostitutivi: è il passo che non si annulla con un alias.

**Fase 5** sul ramo `feat/simboli-lib-deploy`, annidato sulla 4:
- l'avviso al deploy con l'elenco dei simboli di libreria che il pannello non conosce, che si può
  confermare;
- `no-cache` su `/symbols/lib/`.

Cinque rami in fila: formato → fetta → parti → stile → deploy.

**Fase 4** (lo stile del progetto) sul ramo `feat/stile-del-progetto`, annidato sulla 3:
- la scheda Configurazione → Progetto → Stile, con l'anteprima;
- `project.symbol_style` e `PUT /api/project/symbol-style`;
- i colori di stato «da progetto», con la normalizzazione M6 all'apertura;
- le sovrascritture per oggetto;
- la transizione del livello.

Provata sul pannello con l'istantanea: volume 0, tinte, contorno chiaro, colore di marcia del progetto
su lib e builtin, sovrascritture dell'oggetto che vincono. **Quattro rami in fila, nessuno mergiato**:
formato → fetta → parti → stile.

### Fasi 1-3

**Il maintainer ha provato la Fase 2 dal vivo** con l'IDE 8464 e il runtime di prova 8448/8447: il serbatoio
segue uno slider. Ha chiesto il periodo di rotazione legabile a un tag, che è entrato nella Fase 3.
**Fase 3** sul ramo `feat/simboli-lib-parti`, annidato sulla 2:
- lancetta, leva e spie dal tag, su web e LVGL, con la fixture `parti-simbolo.json`;
- la sezione «Parti» nel pannello proprietà;
- il picker per famiglia e tipologia, con la ricerca;
- il periodo di rotazione legabile a un tag;
- il lampeggio per voce di `symbol_states` anche su LVGL.

I tre rami **non sono mergiati**, perché `main` è aperto nel checkout dell'altra sessione: gli squash vanno
fatti in ordine (formato, fetta, parti) quando quel checkout è libero.

### Fasi 1 e 2 (14-10-2026)

Piani: [seme](docs/archive/2026-10-14-libreria-simboli-scada.md) (decisioni 1-19) e
[esecuzione](docs/archive/2026-10-14-motore-simboli-lib.md) (M1-M11, sette fasi). Lavoro in un **worktree
a parte**, `/home/ut1/sws-simboli`, perché sul checkout principale lavorava un'altra sessione.

**Due rami, uno dentro l'altro, nessuno mergiato.** È l'opzione 2 della regola «un ramo alla volta»:
`feat/simboli-lib-fetta` è annidato su `feat/simboli-lib-formato`.
- `feat/simboli-lib-formato` (Fase 1, `936d8e88`):
  - generatore `scripts/simboli/` e 16 campioni in `public/symbols/lib/` col manifesto;
  - «applica stile» in TS e Rust, con la fixture `tests/fixtures/stile-simboli.json`;
  - la guardia `check_libreria_simboli.sh`.

  Tavola di confronto (artifact privato, versione 2): <https://claude.ai/artifact/BjDtv35fbe69bpBWyBBvkn>.
- `feat/simboli-lib-fetta` (Fase 2): `lib:process/centrifugal-pump` e `lib:process/vertical-tank`
  disegnati dal vivo su web e LVGL, con corpo di stato, livello e rotore.
  - Le voci del picker sono in un gruppo «Libreria» provvisorio.
  - Validatore e schema IA conoscono i `lib:`.
  - La regola di stato è condivisa (`tests/fixtures/stato-simbolo.json`), e corregge il pannello
    che leggeva «on» come spento.
  - Corretto anche il clic che deselezionava i builtin.

**Da fare per chiudere**:
1. Confermare l'aspetto della Fase 1 sulla tavola.
2. Provare la Fase 2 nell'IDE di prova, `http://192.168.0.201:8464`. È l'istanza 3, avviata dal
   worktree; i progetti sono in `.run-editor-3/projects`. Nel picker c'è il gruppo «Libreria».
3. Squash di `feat/simboli-lib-formato` su `main`, poi di `feat/simboli-lib-fetta`, e cancellazione
   dei due rami. Il worktree si toglie con `git worktree remove /home/ut1/sws-simboli`.

**Misura M2 sul WP630** (Cortex-A53, viewer release, 10 pompe da 140 px che girano, 1875 fotogrammi):

| Strada | Costo per fotogramma |
|---|---|
| fotogrammi precalcolati (la strada scelta) | **0,88 ms** |
| `lv_img_set_angle` sul solo rotore | 1,77 ms |
| builtin di oggi (canvas intero ruotato) | 4,57 ms |

Preparare gli strati di una pompa costa 20 ms. I fotogrammi sono confermati. La variante a angolo
resta dietro `SWS_ROTORE_ANGOLO=1`, solo per rifare la misura su un'altra scheda, e
`SWS_MISURA_SIMBOLI=1` stampa i tempi di preparazione.

**⚠ Trovato strada facendo, da guardare**: dall'11-10 un runtime senza utenti è «da abbinare» e mostra
il codice invece della pagina.
- `check_simboli_lvgl.sh` fotografava 56 schermate di abbinamento e diceva verde. Corretto qui con
  `--senza-autenticazione`.
- **Altre 31 guardie con lo stack** avviano il runtime senza quel flag (elenco:
  `grep -L -- --senza-autenticazione $(grep -l -- --admin-port scripts/check_*.sh)`).
- Quelle che fotografano LVGL (`check_forme_lvgl`, `check_luce_lvgl`, `check_fade_raster`,
  `check_fuori_pagina_lvgl`, `check_contrasto`) rischiano lo stesso falso verde. Non toccate: è un
  lavoro a sé.

**Fatto**: anche la Fase 7, vedi sopra.

## ▶ Riprendere da qui — collaudo del WP630 da zero, e i difetti che ha fatto uscire (2026-10-12/14)

Su `main`: tre squash del 12-10 (`9953836e` ritocchi dell'interfaccia, `7c104d6c` dipendenze morte,
`ec700541` versione 2.13.0-rc.2) più questo giro.

**L'aggiornamento del pannello funziona, provato sul WP630**: installazione da zero dopo un factory
reset, abbinamento col codice, poi l'IDE ha proposto la rc.2 e il maintainer l'ha approvata da lì.
Non provato il **pilota automatico** (la finestra in `aggiornamento.yaml`): lì l'aggiornamento parte
senza che nessuno prema niente, ed è un'altra strada.

> **Il pannello confronta i numeri di versione, non le immagini.** Pubblicare codice nuovo sotto la
> stessa versione lascia il pannello a dire «sei aggiornato» — con ragione. Ogni giro che si vuole
> veder arrivare su un dispositivo vuole una `-rc` in più.

### I difetti del cloud, tutti della stessa famiglia

Una richiesta che **va al container ma riguarda il gateway**. Il container di un progetto ha
montata solo la cartella di quel progetto: radice dei progetti vuota, nessun registro, nessun
archivio delle identità.

| cosa succedeva | adesso |
|---|---|
| chiudere il progetto lasciava il container **acceso e vuoto**, e chi rientrava trovava «nessun progetto» | nel cloud non si chiude; il server rifiuta con 409 se qualcun altro ci prova |
| il logout non invalidava la sessione **sul gateway** | il logout va alla radice |
| rinomina e duplica chiedevano a chi non sa niente dell'insieme | le rotte dell'insieme vanno al gateway; `open`/`close` restano al container |

Guardia nuova `check_container_non_si_svuota`: controlla i due lati **e l'ordine delle due righe**
in `App.tsx` — cioè l'errore che la prima correzione aveva fatto, chiudendo e *poi* guardando se
era il cloud.

### Da sapere per la prossima volta

**Un container di progetto in uno stato sbagliato non si aggiusta riavviando il gateway: si
butta.** All'avvio il gateway fa `riadotta`, che riprende i container vivi *così come sono* — e si
è ripreso anche quello vuoto. Si rimuove il container (i dati stanno nel bind mount) e lo si lascia
ricreare alla prima richiesta.

### Il prossimo passo

1. **Immagini rc.3** (amd64 per il VPS, arm64 per i pannelli) con le correzioni di questo giro:
   senza, su `sws.soligo.net` gira ancora la rc.2 e queste cose non si vedono.
2. Collaudo a schermo di: chiusura e logout dal cloud, elenco raggruppato per tecnologia e
   risoluzione, «Salva come…», e il chip «auto» col pannello proprietà stretto al minimo.
3. Poi il **P0 del CRA** (contatti in `SECURITY.md`, `security.txt`, procedura art. 14), che non
   chiede nessun dispositivo.

## ▶ Riprendere da qui — chiusura del 10/11-10: abbinamento, certificati, colore e assegnazioni (2026-10-12)

- Su `main` e pushati: verifica pubblica dei certificati (`9a76a732`), abbinamento del pannello A–E (`d9c6418e`),
  colore e assegnazioni (squash di `feat/colore-e-assegnazioni`, merge deciso dal maintainer a fine giornata).
- In servizio: VPS `1599b500-amd64`, TC620 `1599b500-arm64` abbinato come `tc620-garage` (azienda `-`), con il
  progetto del maintainer e l'utente `admin` (password di prova: da cambiare).
- **Prossimo passo**: immagine arm64 da `main` e collaudo sul TC620 di colore e assegnazioni (in particolare il
  ridisegno LVGL dello sfondo a un cambio della variabile, non visibile con `--istantanea`); poi archiviare il piano.
- **CRA rimisurato il 12-10** (`docs/archive/2026-10-05-cra-gap-analysis.md` § 8): chiusi primo accesso, IDE
  autenticato, lista bianca pre-auth, MQTT verificato, auto-update di default. Restano: **P0** contatti veri in
  `SECURITY.md` + `security.txt` + procedura art. 14 (già in vigore); **P1** TLS di default sul pannello (sessione
  di plan), OPC-UA `trust_all_certs` → `false`, `/metrics`, reset di fabbrica, sandbox Python obbligatoria; **P2**
  firma immagini, SBOM, Trivy, valutazione del rischio. Proposta: P0 subito, poi plan del TLS di default.
- Progetti locali copiati sul VPS e **verificati** (13 progetti, stessi file e byte) in `~/sws-vps/progetti/`.
- Colore e assegnazioni (piano `docs/archive/2026-10-11-colore-e-assegnazioni.md`): tipo `color`,
  bottone con assegnazioni, sfondo pagina da variabile. Provato dal vivo (runtime di prova + browser senza schermo +
  `--istantanea` LVGL: primo disegno sì, il tocco produce le due scritture). **Non** visto: il ridisegno LVGL a un
  cambio della variabile su uno schermo vero (l'istantanea corre più veloce del tempo reale) — da vedere sul TC620.
- Lo sfondo di un **oggetto** si lega con `bindings.fill` (non `bg_color`).
- `tests/avvisoAggiornamento.test.tsx` è instabile (una volta su tre rosso, senza modifiche): tempi del test, da
  sistemare a parte.

## ▶ Riprendere da qui — fetta E: dal cloud col solo codice, utenti col primo progetto (2026-10-11, notte)

- Scelte del maintainer: niente utente all'abbinamento dal cloud; il gateway vale da Admin **solo finché il pannello
  non ha utenti** (firma `X-SWS-Dal-Gateway`); primo deploy senza un Admin nel progetto **fermato** (428
  `serve-admin`); dopo l'abbinamento riepilogo + Rinomina. Piano `docs/archive/2026-10-11-abbinamento-e-primo-accesso.md`
  § «Fetta E».
- **In servizio**: VPS `1599b500-amd64`, TC620 `47e2e571-arm64`. `tc620-casa` tolto da `pannelli.yaml` (copia in
  `pannelli.yaml.prima-fetta-e`): il TC620 entra solo tramite l'abbinamento.
- **Provato dal vivo** (da Claude, via intestazioni del gateway verso il container del progetto): abbinamento col solo
  codice → riepilogo (runtime, progetto `f0b`, senza utenti) → Rinomina `tc620-casa-2` → `tc620-casa` → «Connetti» dal
  cloud senza credenziali → deploy del progetto `dimostrazione` (senza utenti) fermato con `serve-admin` → firma falsa
  dalla LAN 401. Due difetti trovati e corretti: `username: null` dal gateway (422), Rinomina assente nel router di
  `--no-admin` (404).
- **TC620 riportato in attesa** per il giro del maintainer: codice `KE31-H763-DE5P-KBDT`. Riabbinato alla stessa
  azienda torna `tc620-casa` (stessa riga, seriale).
- **Giro del maintainer**: «Abbina un pannello» col codice → riepilogo → «Usa in Connetti» → aggiungere un Admin al
  progetto (scheda Utenti) → deploy → pagina/schermo passano da «in attesa del primo progetto» a «Pannello abbinato» e
  poi alla pagina; da lì «Connetti» chiede le credenziali del progetto.
- Non ancora visto dal vivo: le schermate (pagina locale e LVGL) di «in attesa del primo progetto» — coperte da vitest
  e dal codice LVGL già provato con `--istantanea` per la schermata del codice.

## ▶ Riprendere da qui — abbinamento completo (A+B+C+D), pronto per il collaudo (2026-10-11, sera)

**Rami aperti, annidati**: `fix/tls-ca-prima-del-pin` → `feat/abbinamento-pannello` (piano
`docs/archive/2026-10-11-abbinamento-e-primo-accesso.md`, tutte e quattro le fette). Niente pushato su git. Il merge
aspetta il collaudo completo del maintainer (sua richiesta: «effettuerò un test completo al mio rientro»).

**In servizio**: VPS su `f10c0fc1-amd64`, TC620 su `f10c0fc1-arm64` (`rc-arm64`).

**Provato dal vivo da Claude (11-10)**: TC620 in attesa → sala d'attesa del gateway col seriale di fabbrica
(`seriale:P052600C00292600014`) → «Abbina un pannello» del container del progetto → gateway → tunnel → pannello:
nato l'Admin, nome `tc620-a-p3-c6-07aff9`, azienda `-`, ricollegato col nome nuovo, in «Trova runtime», login
attraverso il tunnel 200. Poi **riportato allo stato «appena installato»** (tolti `utenti_dispositivo.yaml` e
`abbinamento.json`): adesso mostra il codice `GXCR-65FM-4Y6C-T1H6`. La riga sul gateway (`pannelli_abbinati.json`)
è rimasta apposta: riabbinandolo alla stessa azienda rientra sulla stessa riga (riconoscimento dopo un reset).

**Il TC620 per la fetta D**: nella sua unit `SWS_TUNNEL_NOME` e `SWS_TUNNEL_TOKEN` sono **commentati** (copia
della unit di prima in `~/sws-runtime.container.prima-fetta-d`), quindi chiama il gateway dell'immagine e aspetta
l'abbinamento. `tc620-casa` in `pannelli.yaml` resta dichiarato ma nessuno lo usa più.

**Traccia del collaudo** (il codice è sullo schermo, nella pagina `:8443`/`:8444` e nel log):
1. schermo del TC620 (web): pagina col codice — se mostra la vecchia, ricaricare il browser del pannello;
2. IDE su `sws.soligo.net` (prima il login, che stamattina non andava) → Configurazione → Connessione →
   «Abbina un pannello»: codice, utente e password del nuovo Admin → «Connetti» → deploy, tag dal vivo;
3. console → Pannelli: la riga, il pallino «collegato», e il ban (che lo stacca e lo rifiuta anche se riabbinato);
4. in alternativa, in LAN: «Connetti» verso `http://tc620-a-p3-c6-07aff9.local:8444` col codice.

**Scoperte strada facendo**: podman maschera `/sys/firmware` nel container → il seriale si legge da
`/host/devicetree` (montato dall'installer); il codice dal cloud si consumava due volte (corretto, `f10c0fc1`).

## ▶ Riprendere da qui — abbinamento col codice, fette A+B+C sul TC620 (2026-10-11)

- Rami aperti, annidati: `fix/tls-ca-prima-del-pin` (verifica pubblica prima dell'impronta, provata dal vivo) →
  `feat/abbinamento-pannello` (piano `docs/archive/2026-10-11-abbinamento-e-primo-accesso.md`, A+B+C fatte).
- **TC620 di casa su `392d2542-arm64`**: il progetto `f0b` non ha utenti, quindi dopo l'aggiornamento il pannello è
  **in attesa** (codice nel log, API 401) — il caso «pannello in servizio aggiornato». Tunnel collegato.
- **VPS su `392d2542-amd64`**: dall'IDE cloud «Connetti» verso `https://sws.soligo.net/dev/tc620-casa` chiede il
  codice; attraverso il tunnel il pannello risponde in attesa.
- **Da fare**: collaudo del maintainer (schermo del TC620 — forse va ricaricato il browser —, abbinamento dalla pagina
  o da «Connetti»); poi fetta D (abbinamento dal cloud senza dichiarare il pannello a mano), merge dei due rami.
- Il login del maintainer su `sws.soligo.net` non andava stamattina: il servizio risponde normale (401 credenziali,
  nessun blocco); da riprovare a mano, password scritta senza autocompletamento.

## ▶ Riprendere da qui — deploy dal cloud al TC620 funziona (2026-10-10, sera)

- **Il TC620 di casa, resettato e installato da Cockpit come un cliente**, è nel tunnel come `tc620-casa`.
- **Dall'IDE su `https://sws.soligo.net` «Connetti» + deploy verso `https://sws.soligo.net/dev/tc620-casa`
  funzionano** — confermato dal maintainer. Prima dava 401: il container del progetto chiama `/dev/` dal server,
  senza sessione. Rimedio scelto dal maintainer, «segreto per container»: `gateway/ritorno.rs` (`93a8bd74`).
  Provato anche a mano dal container: senza chiave 401, chiave giusta 200, chiave falsa 401.
- **VPS**: gateway e progetti su `93a8bd74-amd64` (quadlet nel repo aggiornato, `69b288cf`). ghcr: `rc-amd64` =
  `93a8bd74`. Un container di progetto nato prima del cambio d'immagine **va rimosso** (`podman rm -f`) e il gateway
  riavviato: al riavvio il gateway riadotta i container accesi così come sono, immagine e ambiente vecchi compresi.
- Il maintainer ha detto che sul VPS i comandi operativi (restart, pull, rm) posso lanciarli io, finché non è
  produzione vera.

**Fatto dopo, la stessa notte (VPS su `ff2d183f-amd64`):**
1. ~~Token di `tc620-casa`~~ — rigenerato (48 hex, `openssl rand`) e scritto direttamente in `pannelli.yaml` e
   nella unit del pannello, mai stampato. Il vecchio non vale più.
2. ~~«Trova runtime» nel cloud~~ — `e0b9e00c`: dietro il gateway elenca i pannelli del tunnel dell'azienda (pillola
   «tunnel»); in locale resta mDNS. Confermato dal maintainer, che ha anche salvato il pannello fra i dispositivi.
3. ~~Tag fermi con l'IDE nel cloud~~ — `9172df99`: il tunnel non portava i websocket (il 101 arrivava, le socket non
   venivano cucite). Ora sì; verificato dal container: 101 e snapshot dei tag del TC620. **Da riconfermare
   dall'IDE** (dopo il deploy il progetto è stato ricreato: rifare «Connetti»).
4. ~~Healthcheck~~ — `ff2d183f`: ripiego sulla 8444 nei due Containerfile; gateway e progetto «healthy». Sui
   pannelli non cambia niente (la 8443 risponde).

**Ancora aperto:**
- ~~Pinning TLS verso `sws.soligo.net`~~ — ramo `fix/tls-ca-prima-del-pin` (`a4ff1c06`, VPS su `a4ff1c06-amd64`):
  prima la verifica con le autorità pubbliche, poi l'impronta. Provato dal vivo con un'impronta falsa piantata nel
  container: la chiamata a `sws.soligo.net` passa e l'archivio resta com'era. **Da confermare dal maintainer, poi
  merge.**
- Merge di `feat/4b-deploy-dal-cloud` (con 4a sotto) quando il maintainer lo decide; i commit del ramo non sono
  pushati su origin.

## ▶ Riprendere da qui — a casa, col TC620 appena resettato (2026-10-10)

**Due rami aperti e pushati, `main` non toccato.** `feat/4a-gateway-podman` (il gateway) e
`feat/4b-deploy-dal-cloud` annidato sopra (il tunnel): 22 commit in tutto. Il merge aspetta il
collaudo del maintainer — scelta sua, 10-10-2026.

A casa: `git fetch && git checkout feat/4b-deploy-dal-cloud`. Quello contiene anche 4a.

Verde: `cargo check`, 513 test `sws-web`, `pnpm build`, **42** guardie statiche.

### Cosa c'è in piedi adesso

| | |
|---|---|
| `https://sws.soligo.net` | il gateway, immagine `1599b500-amd64` (dall'11-10 notte, ramo abbinamento). Il maintainer ha fatto il primo accesso e ha un progetto aperto |
| `https://tunnel.soligo.net/tunnel/v1` | il tunnel dei pannelli, stesso container, router Traefik suo |
| `~/sws-vps/gateway-config/pannelli.yaml` | dichiara `tc620-casa`, azienda `-` (la radice: nessuna azienda esiste ancora) |
| ghcr | `rc-amd64` = `a146d6f7`, `rc-arm64` = `983fbcfa` |

**Il token del TC620** sta sul VPS in quel file. Rigenerarlo è un attimo, ma se serve lo stesso:
`ssh debian@37.187.181.142 'grep token ~/sws-vps/gateway-config/pannelli.yaml'`.

### Il prossimo passo, a casa

Il TC620 ha appena avuto un **factory reset**: è il caso «cliente che installa SWS per la prima
volta», che è esattamente quello che il maintainer voleva provare. La procedura è in
[HOWTO §25](docs/HOWTO.md), da **Cockpit → Terminale** (l'installer si tira fuori dall'immagine
stessa, non serve il repo sul pannello).

Prima di installare, **una misura che serve al seme dell'identità hardware** e che si fa solo con
il pannello davanti: i candidati per identificare la scatola (machine-id, MAC, CID della eMMC,
seriale della CPU, device-tree). Il comando è in fondo a
[docs/archive/2026-10-10-identita-del-pannello-e-token-ripetibile.md](docs/archive/2026-10-10-identita-del-pannello-e-token-ripetibile.md).
Va fatta **prima** dell'installazione: un pannello appena resettato è il momento in cui si vede
cosa sopravvive a un reset e cosa no, e quel momento non torna.

### Accesso al VPS da casa — da verificare per primo

Sul VPS le password sono spente: entra solo chi ha una chiave già autorizzata, e **una macchina
nuova non può autorizzarsi da sola** (`ssh-copy-id` chiederebbe una password che non esiste). Le
chiavi ammesse al 10-10-2026 sono due: `edp@pixsys.net` (il dev server in ufficio) e
`ut1@windows per sws-vps`.

Dal PC di casa, **prima di ogni altra cosa**:

```sh
ssh -o PasswordAuthentication=no debian@37.187.181.142 'hostname; echo accesso ok'
```

Se risponde, la seconda chiave è quella di casa e non serve altro. Se non risponde, la chiave va
aggiunta **da una macchina che entra già** — cioè da questo dev server, non da casa. Procedura in
[deploy/vps/README.md](deploy/vps/README.md), sezione «Entrare nel VPS da una macchina nuova».

Per il collaudo del TC620 il VPS serve a due cose: leggere il token e dichiarare altri pannelli.
Il token si può anche copiare adesso, così il primo giro non dipende dall'accesso.

### Deciso oggi, da fare

- **Installazione da Cockpit, tutt'e due le strade** (scelta del maintainer): il Terminale
  funziona oggi; l'**installatore che parte da Cockpit** — un container che si avvia una volta,
  scrive il quadlet vero e sparisce — è da scrivere. Serve perché il modulo podman di Cockpit non
  sa esprimere 31 righe del quadlet del pannello (seriali, `UserNS=keep-id`,
  `--group-add keep-groups`, `AutoUpdate`, `Notify=healthy`, `Timezone`): un pannello creato da lì
  sarebbe senza Modbus RTU, senza immagine di accensione e senza aggiornamento.
- **Fetta 2 del tunnel**: l'abbinamento col codice mostrato dal pannello. Il confine fra aziende
  c'è già (guardia `check_pannello_confinato`); manca il modo di arrivarci senza scrivere a mano
  un file sul gateway.
- **Seme nuovo**: il pannello come entità del server, riconosciuta dall'hardware — da cui licenze
  e ban. Vedi il piano citato sopra.

### Pulito a mano su questa macchina

Fermati i container e la rete di prova, e **tutti** i processi `sws-runtime` — compreso uno di
collaudo rimasto in piedi dal 2 ottobre (`specchio-prova` da `~/sws_projects`). Se serviva, si
rilancia con `./scripts/start_editor.sh`.

## ▶ Riprendere da qui — il tunnel dei pannelli (2026-10-09, notte)

Ramo **`feat/4b-deploy-dal-cloud`**, annidato su `feat/4a-gateway-podman`. Nessuno dei due è
mergiato: aspettano il collaudo del maintainer.

Richiesta del maintainer: «vorrei arrivare a poter connettere un pannello per fare il deploy».
Quello è il tunnel, cioè la **Fase 6** aperta fuori ordine. La Fase 5 (registrazione, email, 2FA)
resta dov'era.

### Prima ho misurato cosa c'era già

**Il deploy dal cloud funzionava già**, se il pannello è raggiungibile: IDE in un container dietro
il gateway, finto pannello (`--no-admin`) su un altro container, `connect` + `deploy`, progetto
arrivato sul disco. Questo chiude una domanda: tutto lo strato remoto compone `{base}/api/…` da
`RemoteTarget.url` e non sa com'è fatto quel `base`. Al tunnel non serve cambiarlo, gli serve
**esistere**.

### Poi il tunnel, e passa un deploy

Quattro moduli in `sws-runtime/crates/sws-web/src/tunnel/`: `filo.rs` (il WebSocket come flusso di
byte), `multiplex.rs` (yamux e il registro dei pannelli), `pannello.rs` (chiama e si riconnette),
`gateway.rs` (accetta, riconosce, instrada `/dev/<pannello>/…`).

```
pannelli collegati: ["tc620-di-prova"]
/dev/tc620-di-prova/health: 200        ← attraverso il tunnel
connect: {"ok":true}
✓ Caricato come "f0b" · ✓ attivo · 🚀 Deploy completato!
```

**Due decisioni del maintainer**: multiplexer a stream invece di messaggi richiesta/risposta, e
codice di abbinamento mostrato dal pannello. La seconda non è ancora implementata (fetta 2).

### Dove si è fermato

Due immagini in costruzione: **arm64** (serve ai pannelli veri — la 2.12.0 che hanno addosso non
ha il tunnel) e **amd64** per il gateway. L'amd64 è stata fermata perché le due build si
sarebbero scontrate su `sws-editor/dist`: **non si lanciano insieme**, tutt'e due fanno
`pnpm build` nella stessa cartella.

### Il prossimo passo

1. Finire le due immagini e pubblicarle.
2. Aggiornare il gateway sul VPS, copiare `traefik/dynamic/tunnel.yml`, scrivere
   `pannelli.yaml`.
3. Il pannello del maintainer: immagine arm64 nuova e tre argomenti nel quadlet — vedi
   [HOWTO §24](docs/HOWTO.md).
4. Poi la **fetta 2**, che è anche il primo buco di sicurezza da chiudere: oggi un pannello nel
   registro lo raggiunge chiunque sia entrato nel gateway, perché finché i pannelli stanno in un
   file non c'è un'azienda a cui chiederlo.

## ▶ Riprendere da qui — il gateway gira (2026-10-09, sera)

Ramo **`feat/4a-gateway-podman`** aperto, cinque commit, **non mergiato**: serve il collaudo del
maintainer.

Verde: `cargo check`, 500 test `sws-web`, 1189 del frontend, `pnpm build`, **41** guardie statiche
(nuova: `check_inoltro_identita`). **Manca il collaudo del maintainer**: il gateway è acceso ma
nessuno ci ha ancora lavorato dentro.

### Cosa c'è adesso

`sws-runtime --gateway` è una porta sola davanti a tutti i progetti: ogni progetto aperto gira nel
suo container, si accende alla prima richiesta e si spegne dopo venti minuti senza nessuna
finestra collegata.

Quattro moduli in `sws-runtime/crates/sws-web/src/gateway/`: `podman.rs` (il client del socket),
`progetti.rs` (chi è aperto, il tetto, i timer, la riadozione dopo un riavvio), `inoltro.rs` (il
proxy HTTP e WebSocket), `rotte.rs` (`/p/<azienda>/<progetto>/…`).

Le tre cose che non si indovinano stanno nel [piano](docs/archive/2026-10-09-fase-4-gateway.md), in
fondo: il guscio della SPA servito **senza token** (una navigazione non ne porta), l'identità che
scrive solo il gateway, e la radice dei progetti montata **allo stesso percorso** dentro e fuori.

### Provato a mano, con un gateway locale

`/p/-/impianto/` serve l'IDE; `/api/project` fa nascere il container e torna il progetto vero in
0,8 s; `/ws/tags` passa a 101; progetto inesistente 404; azienda inesistente 404; la stessa
richiesta mandata dritta alla porta del container prende 401, e un'intestazione `x-sws-utente`
falsa attraverso il gateway viene buttata via.

Due difetti trovati e chiusi prima del collaudo: il figlio veniva dichiarato aperto prima di
ascoltare (502 alla prima richiesta, funzionante alla seconda), e dieci richieste parallele — cioè
un browser che carica l'IDE — si cancellavano il container a vicenda.

### `sws.soligo.net` è il gateway, dalle 19:30 del 09-10

Immagine `3ba4f469-amd64` su ghcr, quadlet `sws-gateway.container`, router Traefik. Il perché di
ogni scelta sta in [`deploy/vps/STATO.md`](deploy/vps/STATO.md), sezione «Il gateway SWS».

**Il codice di primo accesso è nei log** (`journalctl --user -u sws-gateway`): l'amministratore lo
crea il maintainer, così la password la sceglie lui. Sul VPS c'è già un progetto `dimostrazione`
da aprire.

Due cose da sapere prima di provarlo:

- `https://sws.soligo.net/` risponde **404 con dentro l'IDE**. Lo fa ogni istanza SWS, non è il
  gateway: `ServeDir` serve il guscio della SPA come «non trovato», verificato uguale su un
  runtime normale. Lasciato com'è di proposito — con un 200, un bundle davvero mancante tornerebbe
  HTML con stato 200 e il browser proverebbe a eseguirlo come JavaScript.
- Dentro un progetto l'IDE vede solo quel progetto (vedi «Resta ruvido»).

### La prova generale ha trovato due difetti che il modo corto nascondeva

Il gateway **dentro** un container — socket di podman, rete, radice montata allo stesso percorso —
è un'altra cosa dal gateway come processo normale, e ha ripagato subito:

1. `netns: {nsmode: bridge}` mancava. Mettere `Networks` nella specifica non basta: il modo
   predefinito di un container creato via API non è bridge, e podman rifiutava ogni creazione con
   HTTP 500.
2. Il figlio si chiamava per nome, e il nome non rispondeva. Podman registra il nome come alias di
   rete solo quando il container nasce dalla riga di comando, non via API — e comunque risolverlo
   vuole il risolutore della rete, che qui non c'è (podman 4 + CNI senza `dnsname`, `dns=false`)
   mentre sul VPS sì. Adesso si va per **IP**, che podman sa dire dappertutto.

Il secondo è il più istruttivo: sul VPS avrebbe funzionato lo stesso, quindi senza la prova locale
nessuno se ne sarebbe accorto finché una macchina diversa non avesse smesso di funzionare.

### Resta ruvido, e si sa

Dentro il container di un progetto l'IDE vede **solo quel progetto**: se l'utente chiude il
progetto dal menu si trova un elenco vuoto, e ne esce tornando alla console. Si sistema in Fase 5,
quando l'IDE dietro il gateway saprà di essere dietro un gateway.

## ▶ Riprendere da qui — 2.13.0-rc.1, immagine amd64 (2026-10-09)

`main` pushato, nessun ramo aperto. La catena di rami annidati di oggi è entrata in **tre squash**
(`4bac6db0`, `552aaff0`, `209f3a75`). Versione alzata a **2.13.0-rc.1**: è una versione di prova,
quindi il suo lavoro resta sotto `[Unreleased]` nel CHANGELOG.

Verde: `cargo check`, 483 test `sws-web`, 35 `sws-identita`, 1185 del frontend, `pnpm build`,
40/40 guardie. **Manca il collaudo a schermo**: il maintainer non ha ancora provato niente di
oggi.

### Cos'è entrato

| squash | cosa |
|---|---|
| `4bac6db0` | le quote di spazio fermano (avviso all'85%, rifiuto al limite da entrambe le porte); data di build e revisione per runtime e pagina |
| `552aaff0` | la pagina d'ingresso non resta più in cache; Fase 3 chiusa, piano 3c in archivio |
| `209f3a75` | `max_progetti_aperti` col nome vero (schema v3); specifiche della Fase 4 decise |

### La Fase 4

Le specifiche sono decise (vedi [il piano](docs/archive/2026-10-09-fase-4-gateway.md)). Le quote
sono **due**: spazio e progetti aperti insieme. Questo supera la decisione 23, e i quattro punti
dei piani che dicevano il contrario sono stati corretti.

**Due cose da provare prima di scrivere codice del gateway:**

1. ~~L'immagine amd64 su ghcr~~ — **fatta, e non era nemmeno un ostacolo.** `2.12.0-amd64` e
   `latest-amd64` erano sul registry dal 06-10: avevo letto le note di release, che elencavano
   solo i tag `arm64`, e le avevo prese per lo stato del registry. Il 09-10 è stata comunque
   pubblicata `2.13.0-rc.1-amd64` (più `rc-amd64` e il tag di commit `5827e946-amd64`) con il
   lavoro di oggi: è quella con cui si proverà il gateway.
2. ~~Un container può avviarne un altro?~~ **Sì, provato sul VPS il 09-10.** Create + start via
   l'API di podman da dentro un container, e il figlio ha girato davvero. Il gateway può essere
   un container dietro Traefik. **Trappola**: il container deve girare come root al suo interno
   (fuori resta `debian`), o non raggiunge il socket — la prima prova è fallita per questo.

**Non resta più niente da provare prima di scrivere il gateway.** Serve la sessione di plan sul
suo funzionamento interno: come instrada, dove tiene lo stato dei container avviati, come passa
l'identità al figlio.

### Da provare a schermo

- Quote: metti uno spazio basso su un'azienda, verifica avviso e rifiuto, poi rialzalo.
- La riga di build: console → «Questa installazione», e in fondo al menu della barra dell'IDE.
- Che la pagina non resti in cache: dopo una ricompilazione basta un refresh normale.
- Che le quote si leggano ancora dopo la rinomina della colonna.

## ▶ Riprendere da qui — collaudo MCM sul TC620 dopo la 2.12.0 (2026-10-06)

Nessun codice, solo diagnosi (sessione da casa, TC620 raggiungibile). Il TC620 gira la **2.12.0**.
- **Il 5AD ha la configurazione delle sonde** (`tipo_sensore_ai1…4` = 12, 11, 11, 11 nella memoria del modulo) e legge
  24-29 °C, tutto Good: il modulo non ha perso niente.
- **Il progetto rifatto nell'editor non è ancora sul pannello**: il pannello gira ancora `tc620-sistema` coi tipi piatti
  (`mcm260x_5ad`, `mcm260x_9ad`); nell'editor il progetto ha i tipi annidati (`mcm260x_5ad_1.ingressi.ai1`,
  `mcm260x_9ad_2.diagnostica…`) → serve il **deploy**, poi i pallini e l'albero dei tag tornano a coincidere.
- **«Il tipo di sonda non è configurato»** che vedeva il maintainer: il 5AD è stato rifatto col **solo gruppo
  «ingressi»**, quindi `configurazione.tipo_sensore_aiN` non è nel progetto. Rimedio subito: «Dal catalogo» →
  «Riprendi `mcm260x_5ad_1`» con **Configurazione** spuntata (tipo allargato, percorsi `ingressi.*` invariati).
- **Proposto al maintainer, non deciso**: aprire la sessione di plan sul seme
  [configuratore dei moduli](docs/archive/2026-10-04-configuratore-moduli.md), così il tipo di sonda sta nel progetto e
  il runtime lo applica al modulo.
- Da pulire nel progetto: i tipi `pixsys_mcm260x_5ad_v2` e `…_9ad_v2`, piatti e senza istanze.

## ▶ Riprendere da qui — la console di amministrazione esiste (2026-10-07)

**Nessun ramo aperto.** Squash `51c88008`. Fase **3a** chiusa, collaudata dal maintainer
(«funziona, è abbastanza minimale ma per ora va bene»).

### Cosa c'è

- **Aziende** in `identita.db` (schema 2), con appartenenze e ruoli. Esistono **sempre**: un'installazione
  singola ne ha una implicita che non si mostra mai.
- **Console** su `/index-console.html`: applicazione a sé, non una schermata dell'IDE. Cinque schermate —
  aziende, marchi, persone, posta, questa installazione. Colonna a sinistra, elenco con dettaglio a lato.
- **Marchi configurabili**, logo compreso, in `<config>/branding/`; l'utente copre il prodotto e cancellando
  la copia l'originale torna.
- **Posta dell'installazione** in `<config>/smtp.yaml` (0600), password mascherata in lettura, prova di invio.
- `check_amministrazione.sh`, 33ª guardia, provata rossa in due modi.

### Due riparazioni che l'archivio fa da sé, trovate su dati veri

L'**azienda implicita** per un archivio che ha utenti e nessuna azienda, e l'**amministratore di piattaforma**
quando nessuno lo è. La seconda è emersa perché il maintainer non riusciva ad aprire la console: il suo utente
era nato prima che la colonna esistesse, quindi col valore di default. Non un errore — **una porta murata**, che
si scopre solo provando. È il promemoria che una migrazione non è «aggiungi la colonna» ma «cosa succede a chi
c'era già».

### Decisioni prese ieri, nel seme

- **44** — la versione sta sul **progetto**, non sull'azienda: un'azienda con decine di pannelli non li ha tutti
  aggiornati, e ciò che si deploya su un parco di pannelli è il progetto. Il dato esiste già (`saved_by`). Un
  progetto si lega solo a una **release**, mai a una `rc`, perché quelle si potano.
- **45** — i marchi si configurano dalla console, SVG compresi, senza sanificatore.

### Dove stanno le tre cose chieste il 07-10

Registrate nel [piano](docs/plans/2026-10-05-cloud-utenti-aziende-spazi.md): **risorse del server** — piccola,
i dati ci sono già in `/api/system`, si fa quando conviene; **backup per azienda** — non è nuova, è una domanda
aperta di Q44, e ha senso solo **dopo la 3b**; **regole VPN** — ⚠ la VPN non esiste più (decisione 38), la
domanda equivalente è quali pannelli appartengono a un'azienda, ed è la **Fase 6**.

Aggiunta la **Fase 3c**: i ruoli che governano qualcosa e l'amministratore d'azienda confinato alla sua azienda.
Dopo la 3b, perché confinare vuol dire sapere di chi è ogni cosa — e finché i progetti non appartengono a
un'azienda quella domanda non ha risposta per metà del contenuto.

### Prossimo passo

**Fase 3b**, il pezzo pericoloso: i progetti sotto `<radice>/<azienda>/<progetto>`, il registro indicizzato per
azienda e nome (oggi due aziende con un progetto «impianto» si sovrascrivono, `project_registry.rs:49`), la
regola `is_external` che diventerebbe vera per tutti (`projects.rs:1162`), e il confinamento mancante su
`upload_project_zip` (`projects.rs:1815`) — **un buco già presente oggi**.

Invariato: sul TC620 il deploy del progetto rifatto e il collaudo a schermo del lavoro LVGL. Da `theobroma` non
si raggiunge nessun dispositivo.

---

## ▶ Riprendere da qui — l'IDE chiede le credenziali (2026-10-06, sera)

**Nessun ramo aperto.** Squash `9fc2a391`. Fasi 1 e 2 del
[tronco cloud](docs/plans/2026-10-05-cloud-utenti-aziende-spazi.md), collaudate dal maintainer.

### Cosa è cambiato

- Crate **`sws-identita`**: gli utenti dell'**installazione** (chi apre l'IDE) in un SQLite
  `<config>/identita.db`, distinti da quelli del **progetto**, che viaggiano col deploy. Sessioni
  persistite, token salvato come SHA-256. Nessuna dipendenza nuova.
- `senza_autenticazione(ide_only, ha_utenti)` **non esiste più**: enum con tre fonti — `Nessuna`,
  `Progetto`, `Installazione`.
- **Primo accesso con codice monouso** stampato all'avvio (decisione 42). Si chiude da sé appena un
  utente esiste.
- `--senza-autenticazione` per lo sviluppo: rifiuta se la macchina ha un **indirizzo pubblico** —
  non «se non è loopback», che avrebbe reso il flag inutile visto che l'IDE si apre dalla LAN.
- **Fase 2**: ciclo di vita del progetto e `/api/fs/*` dietro `require_auth`, con la guardia
  **`check_rotte_preauth.sh`** (32ª) che tiene la lista delle rotte aperte come elenco dichiarato.
  Provata rossa; la prima stesura aveva un punto cieco sulle rotte scritte su più righe.

### La lezione da portarsi dietro

Tre difetti al collaudo, due introdotti da questo lavoro, **tutti della stessa famiglia**: il token
era usato di nascosto come segnale di «è cambiato qualcosa». Chiudere un progetto disconnetteva; le
pagine si caricavano solo perché aprire un progetto cambiava il token; la lista non scorreva. Una
sessione che **dura** ha tolto quel segnale a chi lo usava senza dichiararlo. Se nelle fasi
successive qualcosa non si aggiorna, guardare lì per primo.

### Sul pannello non cambia niente

Un dispositivo continua a usare `users.yaml`, e senza utenti resta aperto come prima — sparirà in
Fase 6 col codice di abbinamento. `NOVITA.yaml` ha la voce **2.13.0** con l'avviso di
compatibilità: l'IDE adesso chiede le credenziali.

### Prossimo passo

**Fase 3**: aziende, spazi di lavoro, quote — e con loro la console di amministrazione (decisione
42) dove si approvano le aziende e si associa il marchio (decisione 43).

Aspetta una tua scelta il **relay SMTP** (Infomaniak, `mail.infomaniak.com:587` STARTTLS): servono
le credenziali. Morde in Fase 5, sulla verifica degli indirizzi.

Invariato sul TC620: il deploy del progetto rifatto e il collaudo a schermo del lavoro LVGL.

---

## ▶ Riprendere da qui — il VPS di sws.soligo.net è in piedi (2026-10-06, sera)

**Nessun ramo aperto.** Squash `90e3ad48`, configurazione in [`deploy/vps/`](deploy/vps/).

### Il server

`debian@vps-5ea9b77b.vps.ovh.net` (37.187.181.142), VPS-1 OVH, Debian 13. Ospita **l'IDE come
servizio**; non ci si compila nulla. Due nomi, entrambi Cloudflare **solo DNS**:
`sws.soligo.net` (IDE) e `tunnel.soligo.net` (pannelli) — decisione 41.

- **Traefik** su 80 e 443 **senza root** (`ip_unprivileged_port_start=80`, invece di far girare come
  root il processo esposto a Internet), certificato Let's Encrypt con sfida HTTP-01, rinnovo
  automatico, timeout lunghi già tarati per il tunnel dei pannelli.
- **Configurazione a file, non a etichette**: in un posto solo e versionabile, e soprattutto Traefik
  **non ha il socket dei container** — che equivale ai poteri di root.
- **Rete interna**: solo Traefik pubblica porte, gli altri servizi non sono raggiungibili se non
  passando dal proxy.
- **Portainer** chiuso su `127.0.0.1`, si raggiunge con un tunnel SSH.
- **Sicurezza dell'accesso**: password SSH spente, firewall a tre porte, `fail2ban`. La macchina
  riceveva **22 063 tentativi falliti in 24 ore** *con le password attive* — l'inganno era che
  `sshd_config` diceva `no` e il file di cloud-init, che vince, diceva `yes`.
- **Aggiornamenti automatici** di sistema e immagini; **archivio giornaliero** dello stato.
- **Collaudato dal maintainer**: lucchetto valido su `https://sws.soligo.net`. Il **404** sotto è lo
  stato corretto — nessun router serve quel nome finché non arriva l'IDE.

### Immagine amd64 su ghcr

Pubblicata e verificata: `2.12.0-amd64`, `latest-amd64`, `rc-amd64` → `sha256:9b9bc0c6…`. Era il
prerequisito della Fase 4: il canale di rilascio era solo `rc-arm64` e il gateway gira su x86.
*Nota*: esiste anche un tag `f69c6d0b-amd64` il cui hash non è più nella storia, perché il commit
del ramo è stato corretto dopo. Innocuo, ma non risolve.

### Decisioni del maintainer su quella macchina

La **password di `debian` resta** (per SSH non serve più, si entra solo con chiave) e il **database
di Portainer resta in chiaro**, da cifrare più avanti. Sono scelte, non arretrati: stanno in
`deploy/vps/STATO.md` sotto «Decisioni prese, non dimenticanze», con le loro conseguenze.

### Prossimo passo

**Fase 1 del [tronco cloud](docs/plans/2026-10-05-cloud-utenti-aziende-spazi.md)**: il crate
`sws-identita`, l'identità sopra i progetti, e l'IDE che smette di non chiedere la password.

Aspetta invece una tua scelta il **relay SMTP sulla 587** (OVH blocca la 25 in uscita): serve un
fornitore e delle credenziali. Morde alla Fase 5, sulla verifica degli indirizzi in registrazione.

Invariato: sul TC620 restano il deploy del progetto rifatto e il collaudo a schermo del lavoro
LVGL — predefiniti Fasi 2-4 e specchio, mai visti sul vetro.

---

## ▶ Riprendere da qui — 2.12.0 rilasciata; si comincia il tronco cloud (2026-10-05, sera)

**Nessun ramo aperto.** Tag **2.12.0** su origin, immagine pubblicata e verificata.

### Il rilascio

- `7cca282d chore(release): 2.12.0`, tag `2.12.0`, pushati. Prima release dalla 2.11.1 del 21-09: dentro ci sono
  l'aggiornamento dal registry, l'email come canale, Modbus a bus e dispositivi, il catalogo Pixsys, i predefiniti
  espliciti e lo specchio su LVGL.
- **Immagine verificata sul registry**, non solo in locale: `2.12.0-arm64`, `latest-arm64` e `rc-arm64` puntano tutti
  a `sha256:95ead1fd…`; etichette `org.opencontainers.image.version=2.12.0` e `net.soligo.sws.quadlet=3`. Pubblicati
  anche gli alias `-generic` e il tag di commit `7cca282d-arm64`. Archivio
  `dist/sws-runtime-2.12.0-aarch64-image.tar.gz` (149 MB).
- Un rilascio sposta **tutti e due** i canali, quindi chi è su `rc-arm64` non resta indietro rispetto allo stabile.
- `NOVITA.yaml` non è stato toccato: le rc annunciavano già la 2.12.0, che è il comportamento previsto.

### Il primo passo della prossima sessione

**L'installazione pulita della 2.12.0 sul TC620**, che è il collaudo su cui era stato rimandato tutto il lavoro LVGL:
i **predefiniti delle Fasi 2, 3 e 4** e lo **specchio** sono su `main` con guardie e test, ma nessuno li ha ancora
visti sul vetro. Il progetto `~/sws_projects/collaudo-rc15` è pronto (140 oggetti, 38 tipi, quattro pagine
1920×1080). Se emerge qualcosa è una 2.12.1. Restano anche quadlet 2 → 3, i tre MCM rifatti dal catalogo, il deploy e
gli I/O del 9AD mai provati dal vivo.

### Disco di theobroma

Era al 98%. `pota_incremental.sh --esegui` ha liberato **58,1 GB** (960 cartelle di cache incrementale di cargo più
vecchie di due giorni); la potatura delle immagini di `ut1` ha portato il deposito da 7,0 a **3,6 GB** reali. Ora 95%.
**Resta da fare a mano**: l'archivio immagini di **root** (`sudo podman rmi -a -f`) — una ventina di immagini
`-arm64-generic` del vecchio percorso di build, niente di più nuovo della 2.7.1, nessun build attuale le usa.

> **Attenzione a come si misurano**: `podman system df` somma le dimensioni nominali e conta lo stesso strato
> condiviso molte volte. Dichiarava 49 GB quando il deposito ne occupava 4,8 veri. Si guarda `du` sul deposito, non
> la colonna SIZE.

### ~~Un difetto da correggere subito~~ — era mio, non dello script (corretto il 06-10-2026)

Il 05-10 avevo scritto che **`scripts/build_container.sh` esce con codice 0 quando lo staging
fallisce**. **È falso, e l'ho provato falso.** Lo script ha `set -euo pipefail` e si ferma
correttamente: con un `cp` che fallisce davvero esce con **1**.

A mascherare l'errore era il **modo in cui lo lanciavo io**: `script | tail` restituisce il codice
di uscita di `tail`, che riesce sempre. Il `pipefail` dentro lo script governa le pipe interne a
quello script, non quella della shell che lo invoca. Riproduzione:

```
./t.sh …              → exit = 1
./t.sh … 2>&1 | tail  → exit = 0        (con lo stesso errore stampato)
```

**La regola per me**: quando l'esito di un comando conta, non lo si incanala in `tail`. O si
guarda `${PIPESTATUS[0]}`, o si scrive l'output in un file e lo si legge dopo.

Resta vero il resto di quella giornata: due build lanciati per errore in parallelo si sono
scontrati sulla cartella di staging, che lo script cancella e ricrea a ogni avvio
(`rm -rf "$CTX"`, riga 260). Quello era un errore di conduzione, non di codice, e la causa prima
era aver dato per morto un processo vivo perché il suo file di output era vuoto.

### Poi

**Fase 1 del [tronco cloud](docs/plans/2026-10-05-cloud-utenti-aziende-spazi.md)**: il crate `sws-identita`,
l'identità sopra i progetti, e l'IDE che smette di non chiedere la password.

---

## ▶ Riprendere da qui — le cinque decisioni CRA sono prese; il prossimo lavoro è utenti/aziende/spazi (2026-10-05, sera)

**Nessun ramo aperto.** Solo documenti, nessun codice.

### Le cinque decisioni, risolte una alla volta

1. **Fabbricante: Soligonet, sola.** I pannelli Pixsys sono banco di sviluppo, il prodotto è software e solo del
   maintainer: Pixsys non immette nulla sul mercato ed esce dal quadro CRA.
2. **Supporto: 5 anni dall'ultima release**, supportata solo l'ultima, niente backport. Da scrivere in `SECURITY.md`.
3. **Aggiornamenti di sicurezza accesi di default**, con finestra, istantanea e ritorno automatico.
   ~~**Prerequisito**: prima si chiude il viewer che non riparte.~~ **Corretto il 06-10-2026: era già chiuso.** Il
   difetto è stato assorbito dal [piano del quadlet che viaggia](docs/archive/2026-10-02-quadlet-che-viaggia.md) §4 e
   risolto nella **rc.16**: `Restart=always` e sorveglianza ogni 30 s nel quadlet 3, guardia `check_quadlet.sh`
   provata rossa, collaudato sul TC620. Avevo guardato il nome del seme invece del suo stato.
   **Resta però un vincolo vero, e non è lo stesso**: la correzione vive nel **quadlet**, non nell'immagine, quindi
   arriva a un pannello solo quando qualcuno accetta «aggiorna la configurazione del servizio». Accendere
   l'automatico di default su un parco di pannelli fermi al quadlet 2 significa aggiornarli di notte con il viewer
   che ancora non riparte. Il prerequisito giusto è **che il pannello sia al quadlet 3**, non che il difetto sia
   corretto.
4. **Primo avvio: il codice di abbinamento è anche il primo accesso.** Un meccanismo solo: codice monouso sullo
   schermo LVGL e sulla pagina locale, nessun accesso prima che venga usato, prima credenziale fissata da chi lo
   inserisce nell'IDE. Spariscono l'Admin sintetico e `senza_autenticazione()`.
5. **Priorità: il CRA resta sul fondo, come linea guida.** Si fa il P0 (documentale, poche ore) e poi il lavoro
   vero: **utenti, aziende, spazi di lavoro, registrazione, 2FA** — serve al maintainer per mostrare il progetto a
   possibili aziende da un sito web. TLS di default, certificati di campo, reset di fabbrica, firma delle immagini,
   SBOM di prodotto e fascicolo tecnico **non** si fanno ora: restano scritti come lista della spesa.

### Due fatti nuovi che cambiano il perimetro

- **Il prodotto è un servizio su dominio**, `sws.soligo.net`: il cliente installa **solo il runtime** (immagine +
  viewer LVGL), l'IDE è ospitato. Il prodotto CRA è quindi il solo runtime; l'IDE ospitato è SaaS fuori perimetro
  CRA (art. 3(2): non è *integrale* al prodotto, il pannello funziona senza Internet) — ma resta un IDE esposto a
  Internet **che oggi non ha mai password** (`senza_autenticazione()`, Q56). È il difetto più urgente del repo,
  indipendentemente dal CRA, e `sws.soligo.net` non si accende prima di averlo chiuso.
- **Nulla è ancora sul mercato**, quindi **nemmeno l'art. 14 è attivo**: serve pronto prima della prima consegna,
  non oggi. La prima stesura della gap analysis diceva «già in ritardo» ed era sbagliata; corretta nel documento.

### La decisione 27, riscritta

Il servizio si fornisce **solo cloud** — business model scelto — ma la strada del **self-host resta aperta**, al
limite come container che il cliente avvia su un suo server; non deve essere installabile sul singolo PC. Non è una
funzionalità da costruire ora: è un **vincolo di architettura** scritto nel piano, perché le dipendenze dal cloud si
infilano una alla volta senza che nessuno le decida. Le quattro regole: il cloud è un modo di far girare l'IDE e non
un prodotto diverso (un'istanza con una sola azienda e senza gateway resta valida); il gateway è opzionale e non può
diventare l'unico posto dove l'autenticazione esiste; nessun indirizzo della VPS compilato dentro; niente verifiche
che telefonano a casa. Costa poco perché la strada esiste già — `scripts/start_editor.sh` è «l'IDE come lo avvierebbe
un cliente» — il rischio è lasciarla marcire.

Conseguenza CRA, da sapere prima di prometterlo a qualcuno: finché è solo cloud l'IDE è un servizio e sta fuori dal
regolamento; il giorno in cui il container self-host viene **consegnato**, è un prodotto con elementi digitali e si
porta dietro gli obblighi da fabbricante.

### Prossimo passo

**Sessione di plan approfondita sul [piano identità, utenti e istanze](docs/archive/2026-09-18-identita-utenti-istanze.md)**,
in Plan mode e senza codice: 29 decisioni del 27-09, più le due nuove (primo accesso, priorità), più la
contraddizione sulla 27. Il primo pezzo non è più il pannello ma il tronco cloud — registrazione, aziende, spazi di
lavoro, 2FA — con dentro il primo accesso e la lista bianca delle rotte pre-auth, che sono lo stesso lavoro visto
dall'altro lato.

Invariato: il TC620 (rc.23, quadlet 2 → 3, i tre MCM dal catalogo, deploy) e tutto il collaudo a schermo LVGL —
predefiniti Fasi 2-4 e specchio — aspettano l'installazione pulita. Da `theobroma` non si raggiunge nessun
dispositivo.

---

## ▶ Riprendere da qui — gap analysis CRA, integrata nel piano utenti (2026-10-05)

**Nessun ramo aperto**, tutto su origin. Lavoro di analisi, nessun codice.
- [Gap analysis CRA](docs/archive/2026-10-05-cra-gap-analysis.md) (Reg. UE 2024/2847): buona base di processo, lacune su
  «sicuro per default» (pannello aperto senza utenti, HTTP in chiaro, TLS di campo non verificato), aggiornamenti non
  firmati, procedura **art. 14 già in vigore dall'11-09-2026**. Roadmap P0/P1/P2 e **5 decisioni del maintainer**
  (fabbricante, periodo di supporto, auto-update di default, primo avvio, priorità).
- Il punto 1 (utenti) è **integrato** nel [piano identità, utenti e istanze](docs/archive/2026-09-18-identita-utenti-istanze.md),
  sezione «Vincoli dal CRA»: misure, incastro con le decisioni del 27-09, cinque vincoli, primo pezzo proposto (primo
  accesso del pannello + lista bianca delle rotte pre-auth) — **da decidere**.
- **Ancora da fare sul TC620**, dalla sezione sotto: installare la rc.23, quadlet 2 → 3, rifare i tre MCM dal catalogo
  (annidati), deploy.

## ▶ Riprendere da qui — rc.23 dal collaudo MCM260X sul TC620 (2026-10-04, notte)

**Nessun ramo aperto.** Su `main` e su origin: `c080f9d6` (collaudo MCM260X) + `22b8a1fa` (`chore(rc):
2.12.0-rc.23`), tag **2.12.0-rc.23**. Immagine pubblicata e verificata: `rc-arm64` = `2.12.0-rc.23-arm64` =
`22b8a1fa-arm64`, etichette versione 2.12.0-rc.23 e quadlet 3; archivio `dist/sws-runtime-2.12.0-rc.23-aarch64-image.tar.gz`
(155 MB).
- **Primo passo della prossima sessione**: il maintainer installa la rc.23 sul TC620 (il pannello ha la rc.22 **da
  archivio**: l'aggiornamento automatico lì è spento, quindi o reinstallazione dal canale `rc-arm64` per provarlo, o di
  nuovo dall'archivio) e conferma; poi quadlet 2 → 3, i tre MCM rifatti dal catalogo (annidati), deploy, pallini verdi.
- **Collaudo sul TC620** (rc.22 installata, quadlet corretto **a mano** sul pannello: `PodmanArgs=--group-add
  keep-groups` e `AddDevice=-/dev/ttyCOMn:/dev/ttyCOMn`, numero ancora «2»):
  - i due MCM260X stanno su **`/dev/ttyCOM2`** (= `ttyS0`, RS485-2) a 57600 8N1, **non** su `ttyCOM1`; RS-485 del
    driver non serve;
  - 5AD (unit 1): sonde impostate nel modulo **AI1 PTC1K (12)**, AI2-AI4 **NTC10K (11)** (provate tutte: solo
    queste danno valori validi) → 25.0 / 26.0 / 29.0 / 27.4 °C;
  - 9AD (unit 2): mappa verificata indirizzo per indirizzo, I/O non ancora provati dal vivo.
- **Da provare con la rc.23**: aggiornamento automatico dal canale di prova, poi «configurazione del servizio da
  aggiornare» 2 → 3; i pallini di stato presi dal pannello; rifare i tre MCM dal catalogo (annidati) e togliere i tipi
  piatti vecchi e i `_v2` rimasti senza istanze.
- **Semi nuovi**: [trend LVGL come il web](docs/archive/2026-10-04-trend-lvgl-come-il-web.md),
  [configuratore dei moduli all'avvio](docs/archive/2026-10-04-configuratore-moduli.md).
- Nota: la rc.22 su `rc-arm64` ha il quadlet 2 che podman 5.0.2 rifiuta (servizio che sparisce): la rc.23 la
  sostituisce sullo stesso canale.

## ▶ Riprendere da qui — quattro rami su main; seriali nel container per il collaudo MCM (2026-10-04, sera)

**Su `main`** (non pushato), squash su richiesta del maintainer prima del collaudo fisico: `61f24864` istanze/deploy,
`2fa62935` Modbus Fase 3 + riconnessione + deploy unificato, `9ff83436` bus → dispositivi, `641e9d36` catalogo Pixsys.
Rami eliminati, piani in archivio.
- **Collaudo fisico in corso**: MCM260X-5AD (id 1) e MCM260X-9AD (id 2) su `/dev/ttyCOM1` (= `ttyS2`, regola udev
  Pixsys `90-pixsys-hw-symlinks.rules`; `ttyCOM2` = `ttyS0`), 57600 8N1. Non comunicavano per tre motivi: il bus era
  solo nell'editor del PC (che apriva `/dev/ttyCOM1` sul PC), il TC620 gira la rc.21 (non conosce bus/catalogo), e il
  quadlet **non passa nessuna seriale al container** (porte `root:dialout` 0660, `user` è in `dialout`).
- **Fatto** (`a56110d8`): quadlet 2 (`AddDevice=-/dev/…`, `GroupAdd=keep-groups`, provato con podman 5.7: senza
  keep-groups «Permission denied»), `GET /api/host/seriali` + remoto, tendina delle porte con «Inserisci a mano…».
  **2.12.0-rc.22** costruita e pubblicata sul canale `rc-arm64` su richiesta del maintainer, per provare anche
  l'aggiornamento automatico.
- **Collaudo sul TC620**: aggiornamento alla rc.22 dal canale di prova → «configurazione del servizio da aggiornare»
  (quadlet 1 → 2) → deploy del progetto col bus `rtu-COM1` (MCM260X-5AD id 1, -9AD id 2, 57600 8N1) → la tendina
  deve mostrare `/dev/ttyCOM1 → ttyS2` raggiungibile, i pallini verdi, i LED di comunicazione accesi.

## ▶ Riprendere da qui — quattro rami annidati, catalogo dei dispositivi Pixsys (2026-10-04, sera)

**Rami aperti, annidati:** `feat/istanze-e-deploy-con-conferma` → `feat/tag-3-modbus` → `feat/modbus-dispositivi` →
`feat/catalogo-dispositivi`. Collaudati dal maintainer: istanze/deploy. Il resto aspetta il collaudo **fisico** che il
maintainer farà con un **MCM260X-9AD**.
- **Fatto su `feat/catalogo-dispositivi`** (piano [catalogo dispositivi](docs/archive/2026-10-04-catalogo-dispositivi.md)):
  file JSON in `catalogo/dispositivi/pixsys/` (16 modelli — MCM260X in sei varianti, 1AD…9AD — su 7 frammenti, icone da pixsys.net, fonti nel README della
  cartella), riletti a ogni richiesta; cartella utente `<config>/catalogo-dispositivi/`; «+ Dal catalogo…» nel bus crea
  tipo, variabile e dispositivo; il motore Modbus ha `formato`, `bit`, `sola_lettura` e la cache per giro. HOWTO cap. 22.
- **Provato qui** con un simulatore che imita un MCM260X, nell'editor di sviluppo (browser headless, screenshot mandati
  al maintainer) e su un runtime di prova per le scritture: AI1 −125 col segno, firmware 1.05, DI0/DI2 accesi, DO3
  scritto senza toccare DO0, AO1 = 7777, DI4 rifiutato (sola lettura). Progetti di prova cancellati, processi fermati.
- **Al collaudo con l'MCM260X-9AD vero**: la mappa dei registri viene dal documento fornito dal maintainer, **non è
  verificata sul manuale** — indirizzi, numero di I/O della versione 9AD, decimali degli ingressi analogici. Un errore
  si corregge nel JSON (`_mcm_di.json`, `_mcm_do.json`, `_mcm_analogici.json`, o il file della variante), senza ricompilare. Il bus va creato RTU (l'MCM260X è Modbus RTU / CANopen),
  19200 8N1 di fabbrica secondo la mappa.
- Nota: i membri dei gruppi non spuntati (es. «configurazione») esistono nel tipo ma non si leggono; nel TagDb partono
  col valore iniziale dell'istanza, e risultano «Good» a 0 — da guardare (non è del catalogo: è come nascono i membri
  delle istanze).
- **Poi**: squash dei quattro rami su `main` nell'ordine dell'annidamento, eliminazione dei rami, archivio dei piani.

## ▶ Riprendere da qui — tre rami annidati, Modbus a bus → dispositivi (2026-10-04, pomeriggio)

**Rami aperti, annidati:** `feat/istanze-e-deploy-con-conferma` (da `main`) → `feat/tag-3-modbus` →
`feat/modbus-dispositivi`. Collaudati dal maintainer: «Crea istanza», la conferma del deploy e il deploy dalla scheda
Dispositivi. Il maintainer ha detto: Modbus (Fase 3) **lo collauda dopo**, e intanto «inizia la riorganizzazione a
device».
- **Fatto su `feat/modbus-dispositivi`** (piano d'esecuzione [bus → dispositivi](docs/archive/2026-10-04-bus-e-dispositivi.md)):
  `devices` dentro la sorgente Modbus TCP/RTU (il formato di prima si legge ancora), una sessione per bus con ordine,
  polling e timeout per dispositivo, stato per dispositivo (`GET /api/sources/stato`) col pallino nell'albero della
  Configurazione (terzo livello), validatore. Provato dal vivo su un simulatore `pymodbus` a due slave più uno assente:
  valori giusti per ogni slave, lo slave assente rosso senza fermare gli altri, caduta e ritorno del bus.
- **Da collaudare a schermo (maintainer)**: Configurazione → Protocolli con un bus Modbus, i dispositivi nell'albero,
  aggiunta/apertura di un dispositivo, un progetto col formato di prima. L'editor di sviluppo va **riavviato** per
  avere l'endpoint dello stato (il backend è compilato all'avvio).
- **Poi**: squash dei tre rami su `main` (ordine: istanze/deploy, Modbus Fase 3, bus → dispositivi), eliminazione dei
  rami, archivio dei piani; una rc quando si vuole provare sul pannello.
- **Seme nuovo**: [catalogo dei dispositivi noti](docs/archive/2026-10-04-catalogo-dispositivi.md) — il modello del
  dispositivo è già pronto ad agganciarlo (`modello`, `nuovoDispositivo(bus, base?)`).
- Nota: lo stato delle sorgenti è servito dal router completo (IDE, porta admin), non dal viewer del runtime; l'IDE
  connesso a un dispositivo remoto mostra lo stato **della propria istanza**, non del pannello (da decidere quando
  servirà, insieme agli altri protocolli).
- Nota: `examples/templates/enip-demo/project.yaml` dice `kind: en_ip` e il serde vuole `enip`, eppure
  `tutti_i_template_si_caricano` passa — da capire a parte.
- Nota: in Tag da sorgenti le foglie di un'istanza non compaiono più come «senza variabile» (`2bbe9e3b`, su
  `feat/tag-3-modbus`).

## ▶ Riprendere da qui — due rami annidati in attesa di collaudo (2026-10-04)

**Rami aperti, annidati:** `feat/istanze-e-deploy-con-conferma` (da `main`) → `feat/tag-3-modbus` (sopra). Il primo
aspetta il collaudo del maintainer (rimandato al 04-10): «Crea istanza» nella scheda Tipi e la conferma del deploy che
sostituirebbe un progetto con un altro nome — tutto nell'IDE, l'editor di sviluppo gira già con quel codice. Il secondo
(Fase 3 del piano tag) è fatto e provato su un simulatore `pymodbus`: Modbus con tipi, aree, blocchi, ordine dei byte,
scrittura su foglia; e la riconnessione con attesa crescente per Modbus, S7, EtherNet/IP, OPC-UA, HomeAssistant
(`sws_core::riconnessione`). Squash di tutti e due dopo il collaudo; nessuna immagine nuova ancora (rc.22 quando serve
provarli sul pannello).
- **Dopo il collaudo e gli squash**: sessione di plan sul seme [bus → dispositivi → tag](docs/archive/2026-10-04-bus-e-dispositivi.md)
  (scelta del maintainer: partire da un `main` pulito).

- Nota: `tests/avvisoAggiornamento.test.tsx` «quando il runtime riparte…» è fallito una volta nella suite completa e
  passa tre volte su tre da solo: test con i timer, instabile sotto carico.

## ▶ Riprendere da qui — i valori dei protocolli prendono il tipo dichiarato (2026-10-03, notte)

**Nessun ramo aperto.** Squash su `main`, tag **2.12.0-rc.21**, su origin.

- `TagDb::ingest` porta i valori dei plugin al tipo dichiarato (tag o foglia): reale su intero arrotondato, fuori
  intervallo saturato e Uncertain, non convertibile → ultimo valore e Bad (scelte del maintainer). L'albero dei tag
  dell'IDE mostra decimali e unità, anche per le foglie. Collaudato sul TC620 e confermato dal maintainer.
- Il TC620 gira la rc.21 con `tc620-sistema`; la domanda «rc.20 → rc.21» è aperta (l'istantanea c'è).
- Dei tre semi annotati nella sezione sotto, questo è chiuso; gli altri due sono un seme unico:
  [istanze e deploy che sostituisce](docs/archive/2026-10-03-istanze-e-deploy-che-sostituisce.md).

## ▶ Riprendere da qui — aggiornamento con ritorno, storico compatto, template TC620 (2026-10-03, sera)

**Nessun ramo aperto.** Su `main` e su origin: `f89dd6cd` (cache incrementale), `5037f7a6` (aggiornamento con
ritorno), `59a8f9d5` (storico compatto + template TC620), tag **2.12.0-rc.20**. Piani in archivio:
[cache incrementale](docs/archive/2026-09-29-pulizia-disco-periodica.md),
[aggiornamento con ritorno](docs/archive/2026-10-03-pulizia-immagini-dopo-aggiornamento.md),
[storico](docs/archive/2026-09-26-storico-troppo-grande.md).

- **Cache di cargo**: `scripts/pota_incremental.sh` in `/finalizza-giornata` dopo il push (84,5 GB la prima volta).
- **Aggiornamento con ritorno**: istantanea di config e progetti prima di ogni aggiornamento; dopo 120 s la domanda
  (conferma e pulisci / dopo il riavvio / più tardi / torna con i dati), IDE e pannello web/LVGL; `immagini.sh` sull'host.
  HOWTO §21.
- **Storico compatto**: conversione in sottofondo a lotti con ripresa; backup automatici senza storico.
- **Template `tc620-sistema`**: tipo `host` con 31 foglie, orologio locale, sei pagine; storico ogni 10 s.
- **Collaudo TC620 rc.16 → rc.20**: tutto verde alla fine. Difetti trovati e corretti strada facendo: MB gonfiati
  (strati condivisi), conversione che sfiorava il timeout di systemd, archivio rimasto in `/tmp`, domanda dopo il
  ritorno, «database is locked» della conversione in sottofondo, sorgenti host ferme nei progetti da template.
- **Il TC620 adesso**: rc.20 (immagini rc.20 + rc.19), progetto `tc620-sistema` con lo storico acceso. In `/tmp/sws-deploy`
  restano gli archivi rc.17/rc.18 di prima della correzione: spariscono al riavvio. **Lo storico di `rc14_lvgl` sul
  pannello è stato perso** dal deploy di `tc620-sistema` (il deploy con un altro nome sostituisce il progetto): il
  progetto è intatto in `.run-editor/projects/rc14_lvgl`.
- **Semi nuovi**: [log del device nell'IDE](docs/archive/2026-10-03-log-del-device-nell-ide.md). Da registrare come seme
  (detto al maintainer, non ancora scritto): l'istanza di un tipo non si scopre dalla scheda Tipi, e i valori che arrivano
  da una sorgente non vengono convertiti al tipo della foglia (`i32` che tiene 29,8, `u64` che tiene 237593.0); e il deploy
  che cancella senza avvisare il progetto precedente sul pannello.
- Restano dai giorni scorsi: pareri sui marker delle pipe e sul segnaposto del `data_log` in edit, la decisione su «il
  deploy non segnala il cambio di progetto», il confronto IDE/LVGL della rc.15.

## ▶ Riprendere da qui — il quadlet che viaggia, collaudato sul TC620 (2026-10-03)

**Nessun ramo aperto.** Squash del ramo `feat/quadlet-che-viaggia` su `main`, tag **2.12.0-rc.16** (immagine arm64
pubblicata su `rc-arm64` dal commit di ramo `1ff473b4`; la correzione della cache sotto è arrivata dopo e non c'è
nell'immagine). Piano in [archivio](docs/archive/2026-10-02-quadlet-che-viaggia.md).

- I quadlet portano `[quadlet N]` nella `Description` e viaggiano dentro l'immagine; il pannello rileva quelli vecchi
  e li riscrive con conferma (IDE → Istanza → Device, o l'avviso sul pannello web/LVGL) con un servizio transitorio sul
  bus utente che lancia `install-container.sh --solo-unita`. Il viewer ha `Restart=always` e il runtime lo sorveglia.
- **Collaudo 03-10 sul TC620**: 0 → 1 riuscito, tutto conservato (immagine, dati, rete, device-tree, bus,
  `Timezone=local`); viewer fermato a mano ripartito in ~30 s. Sul TC620 il servizio gira sotto **`user`** (uid 1000),
  non `pixsys`: l'SSH con chiave ora entra su entrambi.
- Difetto visto e corretto: `/api/system` diceva «in corso» per un minuto dopo l'esito (cache di 60 s) — ora si svuota.
- **Il TC620 è su `localhost/sws-runtime:2.12.0-rc.16-arm64`**, caricato a mano: per collaudare il percorso nuovo si
  è simulato `podman auto-update` cambiando solo `Image=`. Ha ancora 9 immagini (863 MB recuperabili).
- **Prossimo**: il seme [pulizia delle immagini dopo un aggiornamento](docs/archive/2026-10-03-pulizia-immagini-dopo-aggiornamento.md),
  scelto dal maintainer come piano successivo — si apre con una sessione di plan.
- L'accesso SSH al TC620 è con chiave (`pixsys` e `user`). La password di `pixsys` resta quella: è un dispositivo di
  test, non un prodotto (decisione del maintainer, 03-10-2026).
- Restano dai giorni scorsi: pareri sui marker grandi delle pipe e sul segnaposto del `data_log` in edit, la decisione
  su «il deploy non segnala il cambio di progetto», il confronto IDE/LVGL della rc.15. La riga del piano dei
  predefiniti espliciti in `docs/plans/README.md` dice ancora «in corso» benché sia su `main`.

## ▶ Riprendere da qui — lo specchio si vede sul pannello (2026-10-02, chiusura)

**Nessun ramo aperto.** Squash `19a82387`. Versione dichiarata **2.12.0-rc.15**.

### Fatto

- **`flip_h`/`flip_v` funzionano sul viewer LVGL.** Stavano nel modello e nessuno li leggeva: un
  oggetto specchiato nell'editor arrivava dritto sul vetro. LVGL 8.3 **non ha uno specchio di
  stile** (`transform_zoom` rifiuta i negativi), quindi non c'era una via unica come
  `apply_rotation_from` per la rotazione — quattro famiglie, quattro tecniche:
  - **immagini e simboli caricati nel progetto** → lo specchio entra nella `Transform` di resvg,
    mentre il disegno è ancora vettoriale (`svg_raster.rs::specchia`);
  - **i 33 simboli della libreria** non sono SVG ma primitive disegnate alla dimensione finale →
    si ribalta il buffer del canvas (`specchia_buffer`), una permutazione esatta che li copre
    tutti insieme. La dimensione si **calcola** (3 byte/pixel): `data_size` è 0 sui canvas LVGL,
    e con quella il ribaltamento non faceva nulla;
  - **gauge** → angoli dell'arco riflessi **e verso di crescita invertito** (`angoli_gauge`
    restituisce anche `scambia`). Senza il secondo pezzo lo specchio sposta il disegno e lascia il
    minimo dov'era;
  - **barra** → `LV_BASE_DIR_RTL`, il lato da cui si riempie.
- **Testo, tabella, pulsanti, selettore lingua e navigatore pagine non specchiano**, per scelta:
  specchiare i glifi vorrebbe dire un secondo motore tipografico nel pannello accanto a quello di
  LVGL. Dichiarato nel manuale (§ «Lo specchio sul pannello LVGL») e nel commento sopra l'elenco
  dei tipi — è una divergenza voluta dal web, non una dimenticanza.
- **Verifiche**: 12 test puri nuovi, **3 provati rossi**; `check_forme_lvgl.sh` esteso con la
  **pompa** dritta e specchiata — la valvola che avevo usato prima è simmetrica e non provava
  niente — **provata rossa**. `cargo check`, `pnpm build`, `check_static.sh` (28/28) verdi.
- Piano d'esecuzione e seme del 26-09 **entrambi in archivio**.

### Cosa resta aperto

- **Il confronto a schermo IDE/LVGL**, specchio compreso, resta rimandato all'**installazione
  pulita** della release: `~/sws_projects/collaudo-rc15` è pronto (140 oggetti, 38 tipi, quattro
  pagine 1920×1080). Lo specchio sul pannello non è ancora stato visto da occhi umani: le prove
  sono la guardia fotografica e i test puri.
- Invariato dal resoconto precedente: **nessun tag** (dopo il bump della rc.15 sono entrati altri
  commit, quindi `main` non è l'albero su ghcr), il **deploy che non segnala** il cambio progetto
  (segnalare o riaprire? decisione del maintainer), le **estremità del tubo** scalate e il
  **`data_log` col segnaposto** in modifica — due pareri ancora da dare.
- Semi vivi: [il viewer che non riparte](docs/archive/2026-10-01-viewer-non-riparte-dopo-aggiornamento.md)
  e [il quadlet che non viaggia](docs/archive/2026-09-29-quadlet-che-non-viaggia.md).

### Le macchine

- **WP630** (`user@wp630-a-p3-07a077.local`): rc.15.
- **theobroma** (questa): l'IDE lo avvio e lo tengo allineato io, su `http://192.168.0.201:8460`,
  **in modalità Pixsys** (`--brand pixsys`). A casa va in SWS standard.

---

## ▶ Riprendere da qui — preset Pixsys fatti; il pannello aspetta la release (2026-10-02, sera)

**Nessun ramo aperto.** Squash `45e6c198`. Versione dichiarata **2.12.0-rc.15**, **non pushata**.

### Fatto oggi

- **I preset dispositivo sono il catalogo Pixsys**: venti modelli (per ogni schermo un capacitivo e
  uno resistivo — 570/770, 600/800, 615/815, 620/820, 630/830 — per `WP` e `TC`), in due gruppi
  ordinati per pollici. Il seme del 19-09 è in archivio: la nomenclatura data dal maintainer ha
  sciolto la domanda che poneva, perché **il nome contiene la risoluzione**.
  Il test verifica l'**appartenenza al catalogo**, non la generabilità: la regola produrrebbe anche
  `WP670` e `TC515`, che non esistono.
- **`--brand` sugli script di avvio dell'IDE** (anche `SWS_BRAND`): il branding si sceglie senza
  toccare un file versionato. Serve perché l'IDE va in **Pixsys in ufficio** e in **SWS standard a
  casa** — istruzione del maintainer.
- Prima, nella stessa giornata: predefiniti espliciti, trend con valore fermo, predefiniti dentro
  le griglie, memoria del viewer che sopravvive al riavvio (squash `e66485ee`).

### Cosa resta aperto

- **Il confronto a schermo IDE/LVGL** degli oggetti, rimandato dal maintainer all'**installazione
  pulita** della release. Il progetto `~/sws_projects/collaudo-rc15` è pronto: 140 oggetti, tutti e
  38 i tipi, quattro pagine 1920×1080, con i predefiniti verificati 240 su 240.
- **Nessun tag**: dopo il bump che ha prodotto l'immagine `2.12.0-rc.15` sono entrati altri commit,
  quindi `main` non è l'albero pubblicato su ghcr. Il tag va messo sulla versione che si costruirà
  per l'installazione pulita.
- **Il deploy non segnala il cambio di progetto**: segnalare soltanto, o riaprire il progetto?
  Decisione del maintainer.
- Le **estremità del tubo** scalate per lo spessore e il **`data_log` col segnaposto** in modifica:
  due pareri ancora da dare.
- Semi vivi della stessa famiglia: [il viewer che non riparte](docs/archive/2026-10-01-viewer-non-riparte-dopo-aggiornamento.md)
  e [il quadlet che non viaggia](docs/archive/2026-09-29-quadlet-che-non-viaggia.md) — cui si aggiunge
  il volume del viewer, che pure arriva solo reinstallando.

### Le macchine

- **WP630** (`user@wp630-a-p3-07a077.local`): rc.15.
- **theobroma** (questa): **l'IDE lo avvio e lo tengo allineato io**, su
  `http://192.168.0.201:8460`, **in modalità Pixsys** (`--brand pixsys`). A casa va in SWS standard.

## ▶ Riprendere da qui — predefiniti espliciti e trend fermo su `main`; il pannello aspetta la release (2026-10-02)

**Nessun ramo aperto.** Squash unico di `fix/trend-valore-fermo`, che portava dentro i tre rami
annidati più i due difetti trovati collaudando. Versione dichiarata **2.12.0-rc.15**.

### Cosa è entrato

- **Predefiniti espliciti**, Fasi 1-4 ([piano](docs/archive/2026-09-30-predefiniti-espliciti.md)):
  tabella unica anche per i campi non-colore, valori scritti nel file, e sul pannello i colori e
  gli sfondi che LVGL ignorava, il grafico a barre e la tabella/data_log rifatti su canvas.
- **Il trend con un valore fermo si disegna** — il secondo difetto segnalato dall'ufficio.
- **I predefiniti arrivano anche dentro le griglie**: il riempimento guardava i soli oggetti di
  primo livello, e un led in una cella restava senza colore.
- **Quel che il viewer LVGL ricorda sopravvive al riavvio del container** (esito chiuso, versione
  ignorata, sessione): volume nel quadlet, cartella dichiarata con `SWS_VIEWER_DATA`.

### Collaudato dal maintainer

Sul WP630 con la rc.15: avviso di aggiornamento, «Aggiorna ora», **esito col testo nuovo**, trend
su un tag fermo. Dall'IDE, sul progetto `collaudo-rc15`: i predefiniti scritti nel file, **240 su
240** dopo la correzione delle griglie (erano 234).

### Cosa resta aperto

- **Il confronto a schermo IDE/LVGL** degli oggetti: si chiude sull'**installazione pulita** della
  release, scelta del maintainer («aspettiamo la release finale e poi farò un'installazione
  pulita»). Il progetto `~/sws_projects/collaudo-rc15` è pronto apposta: 140 oggetti, tutti e 38 i
  tipi, quattro pagine 1920×1080.
- **Nessun tag su questo commit**: dopo il bump che ha prodotto l'immagine `2.12.0-rc.15` sono
  entrati due fix, quindi questo albero **non è** quello pubblicato su ghcr. Il tag va messo sulla
  versione che si costruirà per l'installazione pulita.
- **Il deploy non segnala il cambio di progetto** (`upload_project_zip` non chiama
  `signal_project_changed`): segnalare soltanto, o riaprire il progetto? Decisione del maintainer.
- Le **estremità del tubo** scalate per lo spessore e il **`data_log` col segnaposto** in modifica
  (contro la regola WYSIWYG): due pareri ancora da dare.
- Semi vivi: [il viewer che non riparte dopo un
  aggiornamento](docs/archive/2026-10-01-viewer-non-riparte-dopo-aggiornamento.md), [il quadlet che
  non viaggia](docs/archive/2026-09-29-quadlet-che-non-viaggia.md) — due casi della stessa famiglia,
  cui ora si aggiunge il volume del viewer, che pure arriva solo reinstallando.

### Le macchine

- **WP630** (`user@wp630-a-p3-07a077.local`): rc.15, raggiungibile.
- **theobroma** (questa): **l'IDE di sviluppo su `http://192.168.0.201:8460` lo avvio e lo tengo
  allineato io**, a ogni modifica del codice — istruzione del maintainer, è da lì che verifica.


## ▶ Riprendere da qui — aggiornamento ed email chiusi, nessun ramo aperto (2026-09-30)

**Le due code sono chiuse e i due piani sono in archivio.** Versione **2.12.0-rc.13**, sul canale
di prova. Nessun ramo aperto; `main` è avanti di alcuni commit su origin (**non ancora pushato**),
e `origin/feat/notifiche-email-progetto` è da cancellare al prossimo push.

### Cosa è stato collaudato sul WP630, dal maintainer

- **L'avviso di aggiornamento su LVGL** (R1): avviso, «Aggiorna ora», aggiornamento vero, esito.
- **Il fade** sulla polilinea del demo: «funziona».
- **Il pulsante di prova SMTP**: funziona, e con l'errore vero («Invalid login or password»).
- **Le notifiche** (R2): «mi sembra che le notifiche ora siano complete».

### Il lavoro di oggi, in ordine

1. `fix`: l'esito dell'aggiornamento si legge — titolo («Aggiornamento completato») e versioni
   separate — e un **allarme nuovo non nasce «vecchio»** (`emptyAlarm` costruiva ancora
   `condition`, cioè la forma che il server rifiuta).
2. `feat`: **R2**, l'email come canale — destinatari di progetto `{indirizzo, lingua}`, tabella
   eventi × canali, un'email per lingua, esito dell'aggiornamento via posta.
3. `feat`: il **pulsante di prova SMTP**, che a differenza di tutti gli altri invii **aspetta**
   l'esito: è l'errore il prodotto.
4. `fix`: **un esito non sopravvive alla versione che racconta** — il pannello, passato alla
   rc.13, mostrava ancora «aggiornato dalla rc.11 alla rc.12» di due giorni prima.
5. `feat`: la scheda Notifiche **divisa in tre foglie** (SMTP coi suoi destinatari, Telegram,
   «Cosa e dove») e la lingua delle notifiche spostata in **Lingue**.

### Due difetti trovati e non ancora corretti

- **Il deploy non segnala il cambio di progetto.** `upload_project_zip` scrive i file e non chiama
  `signal_project_changed`: il pannello continua a mostrare la pagina vecchia finché non si
  riavvia (il maintainer l'ha visto cambiando tipo di linea e sfondo). Letto nel codice, non
  ipotizzato. Resta da **decidere** se basta segnalare (il viewer ridisegna, ma tag e allarmi in
  memoria restano i vecchi) o se un deploy sul progetto attivo debba **riaprirlo**, come fa
  l'apertura dall'IDE — che però riavvia anche le sorgenti.
- **Il trend non disegna se la variabile non cambia.** Diagnosi probabile, **da riprodurre**: il
  trend si alimenta solo dallo storico, che registra al cambiamento; con un valore fermo la
  finestra è vuota e manca l'ancoraggio all'ultimo campione precedente. Se è così il difetto è
  nell'historian e riguarda **anche il viewer web**.

### Il prossimo passo

Una **rc.14** con il fix dell'esito superato e la scheda divisa, da installare **dal pannello**:
così il maintainer vede in un colpo solo l'avviso di versione nuova, «Aggiorna ora» e l'esito col
testo nuovo. Poi il piano grosso, [utenti e aziende](docs/archive/2026-09-18-identita-utenti-istanze.md),
che chiede **due volte** di aprirsi con una sessione di plan approfondita.

### Le macchine

- **WP630**: rc.13, progetto `LVGL_TEST` in LVGL, `languages.default: it`.
- **theobroma** (questa): l'**IDE di sviluppo resta acceso** su `http://192.168.0.201:8460`, alla
  rc.13, progetti in `~/sws_projects`. La riga di `docs/TEST_SETUPS.md` che la dà per «sola
  lettura, raggiunge: —» è **superata**: da qui si compila, si costruiscono e si pubblicano le
  immagini arm64, e si raggiunge il WP630. Disco al 95%.

## ▶ Riprendere da qui — aggiornamento del runtime finito (Fasi 1-4), tutto su `main` e pushato (2026-09-29)

**Su `main` e su origin, nessun ramo aperto.** Squash della Fase 4 `77c958f7`, tag `2.12.0-rc.10` pushato. Del piano
[aggiornamento runtime e bus utente](docs/archive/2026-09-27-aggiornamento-runtime-e-bus-utente.md) sono fatte le Fasi 1, 1b, 2, 3,
4 e le Novità brevi it/en; restano un destinatario email di progetto e l'avviso a schermo su LVGL. Nuovo seme:
[il quadlet che non viaggia con l'aggiornamento](docs/archive/2026-09-29-quadlet-che-non-viaggia.md). **Prossimo lavoro in fila**:
il [piano utenti e aziende](docs/archive/2026-09-18-identita-utenti-istanze.md) (29 decisioni), di cui l'aggiornamento era il
prerequisito.

### La Fase 4, com'era a fine notte (prima dello squash)

Fatto in autonomia su richiesta del maintainer («prosegui in
autonomia fino a completare la fase 4»). La commutazione web/LVGL la fa il runtime via D-Bus (`display_target.rs`); via
`display-target` e i tre pezzi sull'host; `check_via_di_fuga.sh` riscritta sul codice Rust (provata rossa),
`check_target_progetto.sh` in modalità dispositivo; lo stato in Connessione → «Schermo del pannello». Decisioni 59-62.

**Collaudato sul TC620 con la 2.12.0-rc.10** (dettagli nel piano): commutazione sul web all'avvio, andata e ritorno LVGL/web
con un progetto di prova (tolto), pulizia dell'installer, `Timezone=local`. **Fase 3 vista dal vivo**: esito «riuscito» rc.9 →
rc.10 e Telegram. **Da guardare al mattino**: sul pannello il riquadro «Aggiornato dalla 2.12.0-rc.9 alla 2.12.0-rc.10»
(da chiudere); su Telegram due messaggi della notte (l'aggiornamento, e `sandokan_power_on` ripartito riaprendo CasaDomotica
dopo il progetto di prova). Il pilota automatico del TC620 è ora il lunedì alle 19:45 **ora locale**.


## Riprendere da qui (precedente) — aggiornamento del runtime, Fasi 1b, 2 e 3 su `main`; TC620 sulla rc.9 (2026-09-29)

**Su `main`, nessun ramo aperto in locale.** Squash dei rami annidati `feat/aggiornamento-f1b-changelog` →
`feat/aggiornamento-f2-finestra` → `feat/aggiornamento-f3-esito`, su ok del maintainer. **Da fare al prossimo push**:
`git push origin --delete feat/aggiornamento-f1b-changelog` (il ramo della 1b esiste ancora su origin) e i tag
`2.12.0-rc.3` … `2.12.0-rc.9`.

Dentro (piano [aggiornamento runtime e bus utente](docs/archive/2026-09-27-aggiornamento-runtime-e-bus-utente.md), decisioni
41-58):
- **1b** — il changelog nell'immagine, gli avvisi di compatibilità con la seconda conferma, l'avviso a schermo sul pannello
  senza utenti (corretto due volte: rotte assenti sulla porta del viewer, e `progettoHaUtenti` che nel viewer nessuno
  imposta; ora ricontrolla anche quando il runtime riparte);
- **2** — la finestra programmata (una tantum e pilota automatico), ora del pannello con `Timezone=local`, riprogrammabile,
  campi che partono dall'orologio del pannello, task che si sveglia subito al cambio;
- **Novità brevi** — `NOVITA.yaml`, italiano e inglese, al posto del CHANGELOG nell'immagine (63 000 → ~1 600 caratteri);
  guardia `check_novita.sh`; `CLAUDE.md` e `/finalizza-giornata` dicono di aggiornarlo col CHANGELOG;
- **3** — l'esito di ogni aggiornamento sul pannello, nell'IDE e su Telegram.

**Collaudato dal maintainer sul TC620**: avviso a schermo, «Aggiorna» dal pannello, pilota automatico (rc.6 → rc.7 da solo),
Novità brevi. **Resta da vedere**: il riquadro «Aggiornato dalla X alla Y» della Fase 3 — compare dall'aggiornamento
*successivo* alla rc.9 (la versione che chiede scrive `in_corso`, la rc.8 non lo faceva). Il TC620 ha ancora il **pilota
acceso il lunedì alle 19:45 del pannello** (in UTC: il suo quadlet non ha `Timezone=local`, arriva reinstallando).

**Aperti nel piano**: il quadlet che non viaggia con l'aggiornamento (seme); un destinatario email di progetto per le
notifiche di sistema; l'avviso su LVGL; la Fase 4 (commutazione del display via bus utente).

## Riprendere da qui (precedente) — Fase 1b collaudata sul TC620 fino alla rc.5; manca solo l'avviso a schermo, alla prossima rc vera (2026-09-28, sera, casa)

**Un ramo aperto, `feat/aggiornamento-f1b-changelog`** (preso da origin a casa; commit locali non ancora pushati).
Pubblicate su `rc-arm64` la **rc.3**, la **rc.4** e la **rc.5** (`latest-arm64` intatto alla 2.11). Il TC620 è sulla
**2.12.0-rc.5**, canale di prova, *healthy*.

Collaudato a casa:
- le etichette del changelog si leggono dal registry senza pull; un salto rc.3 → rc.5 mostra le novità di **rc.4 e rc.5**;
- «Aggiorna ora» rc.2 → rc.3 (45 s) e rc.3 → rc.5 (40 s);
- **due difetti trovati e corretti**: l'avviso a schermo chiamava rotte assenti sulla porta del viewer (404 → corretto nella
  rc.5, test provato rosso); l'immagine si dichiarava `version = 24.04` (dalla rc.4 porta la versione di SWS);
- `session_start.sh` accetta le versioni `-rc.N` (`60b01c78`).

**Resta, alla prossima rc che nasce da lavoro vero** (regola del maintainer: «non sprecare build»): con il TC620 sulla
rc.5, pubblicare la rc.6 e riavviare il runtime → sul pannello (CasaDomotica non ha utenti) deve comparire l'avviso
«Novità / Aggiorna / Più tardi / Ignora questa versione». Poi squash del ramo. L'avviso **su LVGL** resta fuori dalla 1b.
Decisione 45: le novità di una `-rc` restano tutto `[Unreleased]`.

## Riprendere da qui (precedente) — Fase 1b scritta, aspetta una build: si finisce a casa (2026-09-28, sera)

**Un ramo aperto, `feat/aggiornamento-f1b-changelog`, pushato su origin.** La Fase 1 è già su `main`
(`add1b387`), collaudata in ufficio sul WP630; questo ramo è la **Fase 1b**, decisioni 41-44, scritta
per intero ma **non collaudata**: serve un'immagine che porti le etichette nuove, e nessuna di quelle
pubblicate ce l'ha.

| commit | cosa |
|---|---|
| `65da7661` | **42** — il changelog viaggia nell'immagine come etichetta OCI; il runtime lo legge dal registry senza scaricarla, anche per le versioni intermedie (tetto: 5) |
| `98cdea41` | **43** — avvisi di compatibilità: sottosezione `### ⚠ Compatibilità`, etichetta a parte, guardia sul formato (provata rossa), seconda conferma prima di aggiornare |
| `604af0e9` | bump a **2.12.0-rc.3** e avvisi di compatibilità veri nel CHANGELOG |
| `37fc20de` | **41 e 44** — l'avviso a schermo sul pannello senza utenti, con «Più tardi» e «Ignora questa versione»; cinque test sulle regole di comparsa |

**Da fare a casa, in quest'ordine:**

1. **La build della rc.3**: `./scripts/build_container.sh --push`. In ufficio era partita e l'ho
   **fermata** a metà (serviva ~50 min sotto emulazione, e il maintainer voleva farla a casa):
   **niente è stato pubblicato**, verificato — sul registry la rc.3 non c'è. `latest-arm64` resta la
   2.11, il canale `rc-arm64` la rc.2.
2. **Il collaudo**, che la build rende possibile: il TC620 (o il WP630) gira la rc.2 sul canale di
   prova, quindi la sezione dell'IDE deve mostrare la **rc.3 con le novità e gli avvisi di
   compatibilità** letti dal registry, e «Aggiorna ora» deve chiedere **due** conferme. È anche la
   prova che le etichette si leggono senza scaricare l'immagine.
3. **L'avviso a schermo** (41): si guarda su un pannello il cui progetto **non ha utenti**, al
   riavvio del runtime.
4. Poi lo squash su `main` e la cancellazione del ramo, anche su origin.

**Resta fuori dalla Fase 1b**: l'avviso a schermo **su LVGL**. È l'altra metà della decisione 41 —
ordine scelto dal maintainer, prima il web — e i pannelli che usano quel motore restano senza avviso
finché non si fa.

**Registry ripulito oggi**: da 128 etichette a 26, poi restano 13 build per commit da togliere
quando si vuole (elenco e script nello scratchpad della sessione, `pulisci_registry.py`, prova in
secco di default). La cosa da non dimenticare: su ghcr si cancella **l'immagine, non l'etichetta**,
e `latest-arm64` **è la stessa immagine** di `2.11.0-arm64`.

**Un difetto di `session_start.sh`, non ancora corretto**: il suo controllo sulle quattro versioni
usa il regex `^version = "[0-9.]+"`, che **non accetta il suffisso** `-rc.3`. Da stamattina dice
«i quattro file non sono d'accordo» con l'elenco vuoto, ed è falso — le guardie vere lo verificano
davvero. Un file meta, si corregge in due minuti.

## Riprendere da qui (precedente) — Fase 1 dell'aggiornamento su `main`, collaudata su due pannelli (2026-09-28, ufficio)

**Tutto su `main`, nessun ramo aperto.** `feat/aggiornamento-runtime-f1` è stato squashato dopo il collaudo del
maintainer in ufficio e cancellato; **resta da cancellare su origin**: `git push origin --delete
feat/aggiornamento-runtime-f1`.

**Il collaudo, in ufficio, sul WP630** (il TC620 è a casa): installato dal registry sul canale di prova partendo
dalla **rc.1** — pull della rc.1 e `podman tag` come `rc-arm64`, poi `install-container.sh --tag …:rc-arm64`, così
restava un salto da fare. Il maintainer ha premuto «Aggiorna ora» nell'IDE: il pannello è passato alla **rc.2**, il
container è tornato `healthy`, e progetto `test`, storico (16 MB) e sorgenti sono rimasti intatti. Verificato che
`podman-auto-update.service` è **disabled** e non ha timer: l'aggiornamento non parte mai da sé.

**Una prova che non è più isolabile**: il campo «disponibile» ora è vuoto per due motivi sovrapposti — la rc.2
confronta bene le versioni *e* le immagini `2026.7.0` non esistono più nel registry (vedi sotto). Il fix del
confronto si appoggia ai suoi test, non a questa osservazione.

**Registry ripulito** (28-09, decisione del maintainer: «le release vecchie occupano spazio e hanno nomi non più
coerenti»). Da **128 etichette a 26**, cancellando **47 immagini**: tutte le release dalla `0.1.0-dev` alla `2.10.1`
e le tre CalVer `2026.7.0`. La cosa da non dimenticare, se si rifà: su ghcr si cancella **l'immagine, non
l'etichetta**, e `latest-arm64` **è la stessa immagine** di `2.11.0-arm64` — la regola «via tutto tranne 2.12 e
latest» avrebbe portato via il canale di produzione. Lo script sta nello scratchpad della sessione
(`pulisci_registry.py`, prova in secco di default); restano 13 build per commit, da togliere quando si vuole.


**Da fare per primo, in ufficio:** `git fetch && git checkout feat/aggiornamento-runtime-f1`, editor da quel ramo,
Configurazione → Istanza → Device → Connessione → sezione «Aggiornamento del runtime» (il TC620 però è a casa: dall'ufficio
si guarda con un pannello sul canale di prova, oppure si rimanda a casa). Poi squash su `main`, controllo alberi, ramo
eliminato (anche su origin: `git push origin --delete feat/aggiornamento-runtime-f1`). Pubblicate su ghcr.io la **2.12.0-rc.1** e la
**2.12.0-rc.2** (canale `rc-arm64`; `latest-arm64` intatto alla 2.11). Il TC620 è installato **dal registry sul canale di
prova** e gira la rc.2. Collaudo fino al punto 4 fatto (dettagli nel piano): aggiornamento rc.1 → rc.2 in ~35 s, ritorno
indietro da un'immagine rotta riuscito ma con due note per le fasi successive (podman dice «rollback failed» anche
quando riesce; ~2,5 min di disservizio con un'immagine rotta). Resta: il maintainer guarda la sezione «Aggiornamento del
runtime» nell'IDE, poi squash. Dopo: **Fase 1b** (avviso sul pannello senza utenti, changelog nell'immagine,
decisioni 41-44). Il login di ghcr.io è in `~/.config/containers/auth.json` su `ufficio` (persistente).
Il maintainer ha dato la password di `pixsys` sul TC620 **in chat**: non scritta da nessuna parte. Resta quella
(dispositivo di test, decisione del 03-10-2026).

## Riprendere da qui (precedente) — Fase 1 scritta, collaudo fermo al login di ghcr.io (2026-09-27, notte)

**Un ramo aperto, `feat/aggiornamento-runtime-f1`, niente pushato.** Piano
[aggiornamento runtime e bus utente](docs/archive/2026-09-27-aggiornamento-runtime-e-bus-utente.md) (decisioni 30-40;
prerequisito del piano utenti e aziende). Prova del bus utente dal container sul TC620: **regge** (serve `keep-id`).
Fase 1 scritta e verde (cargo, 423 test web, 926 vitest, 26 guardie): quadlet con `AutoUpdate=registry`,
`Notify=healthy`, bus utente e `SWS_IMAGE`; runtime `aggiornamento.rs` + `/api/update/{status,apply}` (anche sulla
porta di gestione); sezione «Aggiornamento del runtime» nella scheda Connessione; `--push` sposta `rc-<arch>` /
`latest-<arch>`; **le immagini di prova si chiamano `-rc`** (HOWTO §19). Versione sul ramo: **2.12.0-rc.1**
(immagine costruita in locale, non pubblicata).

**Il collaudo si è fermato al punto 2: su questa macchina non ci sono credenziali per ghcr.io.** Da riprendere così:
1. il maintainer fa `podman login ghcr.io -u <utente>` (token classic con `write:packages`);
2. `build_container.sh --push` della rc.1 → `rc-arm64`; TC620 reinstallato **dal registry**:
   `install-container.sh --pull ghcr.io/soligolab/sws-runtime:rc-arm64`;
3. rc.2 pubblicata → la scheda dice «disponibile» → «Aggiorna ora» → il pannello torna su in rc.2;
4. rc.3 **rotta apposta** sullo stesso canale → il pannello deve tornare alla rc.2 da solo; poi subito una rc.4 buona
   (autorizzato dal maintainer: «prova a vedere se arrivi fino al punto 4»).

Il TC620 gira ancora la **dev.5** (da archivio). Tag mancanti: `2.12.0-dev.3/4/5` (sui commit di `main`), da creare
col push quando il maintainer lo chiede.

## Riprendere da qui (precedente) — immagine di boot su `main`, dev.5 sul TC620 (2026-09-27, sera)

**Su `main`, niente pushato, nessun ramo aperto.** `feat/boot-image-dbus` collaudato dal maintainer («ok, funziona
tutto») e squashato; piano e due semi in archivio. Il TC620 gira la **2.12.0-dev.5**; CODESYS con
`allow_url_override = false` (lo ha messo il maintainer: vedi `docs/TEST_SETUPS.md`). **Tag mancanti**:
`2.12.0-dev.3`, `dev.4`, `dev.5` — da creare col push, quando lo chiede. Prossimo lavoro scelto: utenti e aziende
([piano](docs/archive/2026-09-18-identita-utenti-istanze.md), 29 decisioni), **preceduto** dal suo prerequisito
[aggiornamento del runtime e bus utente](docs/archive/2026-09-27-aggiornamento-runtime-e-bus-utente.md) (assorbe la
commutazione del display via D-Bus). Prima prova: il bus utente dal container sul TC620.

### Il ramo, com'era prima dello squash

**Un ramo aperto, `feat/boot-image-dbus`, niente pushato.** Piano
[2026-09-27-immagine-di-boot-dal-container](docs/archive/2026-09-27-immagine-di-boot-dal-container.md) (sostituisce i
due semi del 19-09, da archiviare con lo squash). Tre difetti del 24-09 corretti (launcher chiamato solo al
cambio del trigger; `applicata`/`nota=` scritti ma `installato`/`messaggio` letti), via il `trigger`, pulsante
«Ripristina l'immagine di fabbrica» nella scheda Runtime. **Provato sul TC620 con la 2.12.0-dev.4**: all'avvio
l'immagine mai applicata dal 20-09 si applica da sola (`GetBackgroundImage → boot.png`); il ripristino dalla 8444
→ `Default`, `status` `fabbrica`; riaprendo il progetto si riapplica. **Resta al maintainer**: il pulsante
dall'IDE collegato (il proxy non l'ho provato per non toccare la connessione del suo editor) e l'immagine a
schermo al prossimo riavvio del pannello. Poi squash, tag `2.12.0-dev.3`/`dev.4` col push quando lo chiede.

## Riprendere da qui (precedente) — catena su `main` (squash `c631cd19`), dev.3 sul TC620 (2026-09-27)

**Su `main`, niente pushato, nessun ramo aperto.** La catena dei nove rami descritta qui sotto è entrata in
`main` con un solo squash (`c631cd19`) su ok del maintainer, alberi verificati, rami eliminati. Il TC620
gira la **2.12.0-dev.3**, costruita dal ramo in cima (`b52e1e68`, stesso codice). **Il tag `2.12.0-dev.3` non
esiste ancora**: va creato su `c631cd19` e pushato insieme a `main`, quando il maintainer chiede il push
(`check_release_coerente.sh` rifiuta un tag solo locale).

**Prossimo, scelto dal maintainer il 27-09** prima del lavoro grosso su utenti e aziende
([piano](docs/archive/2026-09-18-identita-utenti-istanze.md), prima sessione di plan fatta, 29 decisioni):
immagine di boot dal container via D-Bus provata sul TC620 + pulsante «ripristino di fabbrica»
([collaudo](docs/archive/2026-09-19-boot-image-collaudo-container.md),
[ripristino](docs/archive/2026-09-19-boot-image-ripristino-di-fabbrica.md)). Archiviati
`pannello-luce-forme` e `trasparenza-luminosita-e-forme`; `storico-troppo-grande` ridotto (restano formato
del campione e backup).

### La catena, com'era prima dello squash

**Quattro rami annidati, nessuno su `main`, niente pushato.** Piano
[`docs/archive/2026-09-26-pannello-luce-forme.md`](docs/archive/2026-09-26-pannello-luce-forme.md), deciso col maintainer
in cinque giri di domande. Catena: `main` → `feat/pannello-un-livello` → `feat/luce-e-fade` →
`feat/polilinea-poligoni` → `feat/rotazione-lvgl`. Collaudo unico, poi uno squash del ramo in cima.

Su `main` e **non pushati** (6 commit): Fase 1 del gestore del repository e il gestore finito/archiviato.

Da collaudare a schermo:
1. **Pannello destro** — si aprono i rami (uno + 📌), dentro sottotitoli fissi; il ramo del tipo c'è per ogni
   oggetto; il **tag del bottone** sta in «Bottone», accanto a modalità e valore; tubo e movimento senza terzo
   livello (resta apribile solo «Stato e allarme» del tubo).
2. **Luce** — Opacità e Luminosità in «Aspetto» per tutti i tipi, legabili col 🔗 (una waveform fa il fade);
   lampeggio «Sfumato» con fondo del respiro (default −60 %); lo stesso su un pannello LVGL.
3. **Forme** — Polilinea dalla palette: clic per punti, doppio clic/Invio finisce, Esc annulla; punti
   trascinabili, «Dividi qui», Canc. Poligono: lati, stella, raggio interno, rotazione. Anche su LVGL.
4. **Rotazione su LVGL** — un oggetto ruotato nell'editor ora gira anche sul pannello.

Aggiunti dopo, su rami annidati sopra (`feat/apertura-veloce` → `feat/deploy-a-comando` → `feat/storico-una-strada`):
5. **Apertura veloce** — aprire CasaDomotica aspettava ~9 s: `SELECT DISTINCT tag` leggeva tutto lo storico da
   590 MB (7,2 s a disco freddo). Ora la lista dei tag si fa a salti sulla chiave: 0,01 s.
6. **Deploy su comando** — in testata, a destra di Deploy: «⬆ Invia ora» (progetto, senza utenti né segreti),
   «👥🔑 Utenti e segreti» (completo, con conferma), interruttore «al salvataggio» (acceso di default).

7. **Storico a una strada, IDE quieto** (`feat/storico-una-strada`, ora il ramo in cima) — il buffer in RAM
   dei grafici non scrive più su disco (era il 93 % dello storico di CasaDomotica); un registratore solo per
   progetto, che si ferma quando il progetto cambia; l'IDE non registra campioni né eventi d'allarme e non
   avvia notifiche (Telegram, email, escalation). Guardia `check_ide_quieto.sh`, provata rossa due volte.

8. **Pulisci storico** (`feat/pulizia-storico`) — Configurazione → Dati → Database: «🧹
   Pulisci storico», locale e sul dispositivo collegato (quello serve il runtime dev.2). Anteprima con i conti,
   copia di sicurezza accanto al database, via i tag senza storico e le ripetizioni, compattazione. Usata sul
   vero il 27-09 notte: CasaDomotica **590 → 36 MB** (6,4 M campioni non storicizzati + 217 k ripetizioni tolti,
   484 k restano, integrità ok). La copia `history/historian-prima-della-pulizia-…db` (547 MB) si può cancellare
   quando il maintainer è tranquillo.

9. **Allarmi al ricaricamento** (`fix/allarmi-stato-al-ricaricamento`, ora il ramo in cima) — a ogni «Invia ora»
   verso il runtime dev.1 arrivava un Telegram per ogni allarme in corso: il deploy chiude e riapre il progetto,
   e gli allarmi ripartivano da zero, riscattando (e chiudendo come interrotta la riga di storico). Ora chiudere
   il progetto mette da parte lo stato, e riaprire **lo stesso** progetto riprende attivo/riconosciuto/timer/
   sospensione e la riga aperta degli allarmi con la definizione identica; un allarme cambiato, o un altro
   progetto, riparte da zero come prima. Vale anche salvando la scheda Allarmi. Guardia
   `check_allarmi_ricarica.sh`, provata rossa. **Sul dispositivo vale solo dopo l'aggiornamento a dev.2.**

10. **Collaudo sul TC620 (27-09)** — la **2.12.0-dev.3** (costruita dal ramo in cima, non taggata) è installata sul TC620
   con `install-container.sh --image` (cartella `~/sws-install` sul pannello). Provati dal vivo: chiudi/riapri di
   CasaDomotica con `sandokan_power_on` attivo → stesso scatto, nessuna riga interrotta, nessun Telegram; «Pulisci
   storico» in anteprima dalla porta di gestione → 200 (487 k non storicizzati, 170 k ripetuti, 137 k restano). La
   dev.2 aveva 404 lì: la rotta mancava da `deploy_only_app`, corretta con un test che confronta le chiamate
   dell'IDE con quella porta. Non provato: LVGL (il progetto è in modalità web). Lo script globale di CasaDomotica
   fallisce a ogni avvio con `NameError: log` — è il progetto, non il runtime (`log` non esiste, c'è `print`).

**Dopo il collaudo**: squash del ramo in cima (`fix/allarmi-stato-al-ricaricamento`), poi tag della versione di prova (ora **2.12.0-dev.3**) e container
di prova da `main` (`./scripts/build_container.sh`, senza `--push`) — richiesto dal maintainer, «dopo il collaudo».

Deviazione dal piano, detta al maintainer: su LVGL polilinea e poligono sono SVG rasterizzati (resvg) invece di
triangoli per `lv_canvas_draw_polygon` — i concavi non bloccano, bordi e tratteggi uguali al browser.
Guardie nuove con stack, tutte provate rosse: `check_luce_lvgl.sh`, `check_forme_lvgl.sh`. A fine catena **tutte le 30 guardie con stack verdi** al primo giro (e2e comprese). Seme nuovo:
[`docs/plans/2026-09-26-specchio-su-lvgl.md`](docs/plans/2026-09-26-specchio-su-lvgl.md).

## Riprendere da qui (precedente) — gestore del repository finito, tutto su `main` (2026-09-26, sera)

**Tutto su `main`, nessun ramo aperto, NIENTE PUSHATO** (l'ultimo push è `46dcb0fb`): da pubblicare quando il
maintainer lo chiede. Collaudato dal maintainer il 26-09 sera, poi uno squash solo della catena annidata
(`efb60868`) e i quattro rami eliminati. Il piano del gestore è in
[`docs/archive/2026-09-26-gestore-repository-progetto.md`](docs/archive/2026-09-26-gestore-repository-progetto.md).

Restano, e aspettano il maintainer: il piano-seme dello **storico troppo grande** (e dei backup che lo copiano);
l'immagine **2.12.0-dev.1 sul TC620** e il collaudo a schermo di R3/R4/storico allarmi (vedi la sezione della mattina).

## Riprendere da qui (precedente) — tre rami annidati da collaudare: prova, fork, allarmi, spiegazioni (2026-09-26, sera)

**Tre rami annidati, nessuno su `main`, niente pushato** (il maintainer era via: «risolvi in rami annidati, testo
tutto al rientro»). La catena, dal basso: `main` → `feat/git-prova-commit` → `feat/git-fork` →
`feat/allarmi-409-chiaro`. Collaudati insieme, si chiudono con **uno** squash di `feat/allarmi-409-chiaro` (che
contiene gli altri), poi controllo degli alberi ed eliminazione dei tre rami.

Su `main` e **non pushati**: lo squash della Fase 1 (storia e diff, collaudata) e i due commit di documentazione.

Da collaudare (riavviare prima `./scripts/start_editor_develop.sh`: quello in esecuzione ha solo la Fase 2):
1. **Prova di un commit vecchio** (Fase 2) — Storia → un commit non ultimo → «🧪 Prova la versione…»: banner viola
   ovunque, ogni salvataggio 409, «Torna all'ultima», «Riparti da qui» (commit nuovo, storia intatta).
2. **Fork** (Fase 3) — Storia → un commit → «⑂ Fork da…» → nome, segreti spenti di default → «Apri il nuovo
   progetto». Il nuovo ha la storia fino a quel commit e nessun `origin`.
3. **Blocco allarmi** — con un allarme vecchio su disco: il Salva salva Allarmi per prima, e le altre sezioni
   rifiutate dicono una frase sola invece del paragrafo intero.

Aggiunti dopo, sullo stesso ramo in cima (`feat/allarmi-409-chiaro`):
4. **Spiegazioni della scheda Git** — tooltip sui bottoni e «ⓘ Cosa fanno questi bottoni»; la conferma del
   **Rollback** (che resta: deciso dal maintainer, «è utile») nomina il commit tolto, dice che si perdono le modifiche
   non committate e avvisa se quel commit è già pubblicato.
5. **«Unisci qui»** sugli allarmi che condividono un tag: le soglie dell'altro diventano livelli di questo; la
   conferma elenca le impostazioni dell'allarme tolto che si perdono (ritardi, notifiche…). Il caso è
   `sandokan_power_on`/`off` di CasaDomotica.
6. **Un rilievo su un allarme porta alla sua riga**, evidenziata e scorsa al centro.

7. **Credenziali nel fork**: scelta esplicita «nuove» / «le stesse di questo progetto» (maintainer: servono anche i
   fork di impianti simili con credenziali uguali), ricordata nel browser fra un fork e l'altro.

Nessuna decisione aperta. Tutte le prove HTTP sono state fatte su runtime di scarto (porta 18460), terminati.

**Le guardie con stack, lanciate tutte il 26-09 sera** (ramo `feat/verifiche-stack`, annidato sopra gli altri tre):
le 27 di `CON_STACK` una alla volta, più la nuova `check_git_progetto.sh` (porta 8674, provata rossa con due
falsificazioni). 25 verdi al primo colpo; le 2 rosse erano guardie rimaste indietro, non difetti del codice:
- `check_ack_reason` creava l'allarme nel formato vecchio, che dal 23-09 blocca il salvataggio → ora a livelli;
- le e2e (`import-tags.spec.ts`) cliccavano il bottone «Configurazione» della testata, tolto il 25-09 → ora la
  foglia `foglia-config-tags`. Suite e2e: 6 verdi, 1 saltata (la chat IA, che vuole un modello).
Dopo le correzioni: **28 su 28 verdi**.

## Riprendere da qui (precedente) — git dall'IDE fino a GitHub, rilievi che portano al problema (2026-09-26, pomeriggio)

**Tutto su `main` e pushato, nessun ramo aperto.** CasaDomotica (`~/sws_projects/CasaDomotica`) è agganciato
dall'IDE a `git@github.com:soligolab/sws_domotica.git` e pushato: il maintainer l'ha fatto come un utente, e ogni
passo che si fermava è diventato una correzione (dettaglio nel `CHANGELOG`, squash unico dei rami annidati
`feat/git-chiave-ssh` → `feat/rilievi-cliccabili`, entrambi eliminati).

- **Git** — foglia Progetto › Git; chiave SSH per repository; URL modificabile; identità per progetto; stato senza
  commit; `.gitignore` con `backups/` e `*.db*`; guardie 50 MB al commit e 100 MB al push; primo push con upstream;
  repository nuovi su `main`. Collaudato dal vivo fino al push.
- **Rilievi** — clic che porta all'elemento; segni ⚠/△ nell'albero; allarmi vecchi e tag condivisi dichiarati nella
  scheda Allarmi con «Converti». Confermati dal maintainer.
- **Piano-seme** [`docs/archive/2026-09-26-storico-troppo-grande.md`](docs/archive/2026-09-26-storico-troppo-grande.md):
  590 MB di storico in 27 giorni su una casa, e i backup che lo copiano intero ogni volta.

**Prossimo, chiesto dal maintainer:** un gestore minimale del repository nella scheda Git — elenco dei commit,
tornare a uno precedente per provare, diff fra file, fork di un progetto. Da pianificare prima (piano in
`docs/plans/`).

Le voci «Da fare» della sessione della mattina (qui sotto) restano valide.

## Riprendere da qui (precedente) — storico allarmi su `main`, immagine di prova 2.12.0-dev.1 (2026-09-26)

**Tutto su `main` e pushato, nessun ramo aperto.** Versione dichiarata **`2.12.0-dev.1`**, con il tag
omonimo: è la prima immagine di prova secondo la prassi nuova (HOWTO §19 — le versioni `-dev` non
hanno una sezione nel CHANGELOG, il lavoro resta sotto `[Unreleased]`).

Dentro, oltre a R3/R4 del giorno prima:
- **Storico allarmi dallo scatto** (`76f3cf48`, piano in
  [`docs/archive/2026-09-25-storico-allarmi-dallo-scatto.md`](docs/archive/2026-09-25-storico-allarmi-dallo-scatto.md)):
  la riga nasce allo scatto e si aggiorna; righe interrotte; colonna Stato su LVGL; corretti messaggio
  vuoto e «Warning» sulle righe degli allarmi a livelli. Verificato dal vivo su uno stack di scarto.

**Da fare, nell'ordine:**
1. **Sul TC620, dalla macchina `ufficio`** (che è il PC **di casa**, e raggiunge il TC620 —
   `docs/TEST_SETUPS.md` §0): `./scripts/build_container.sh` (senza `--push`), poi dall'editor
   lanciato dal repo Configurazione → Istanza → Device → Installazione → «Archivio locale» →
   `sws-runtime-2.12.0-dev.1-aarch64-image.tar.gz`. È anche la prima prova da tempo
   dell'installazione dall'IDE con l'archivio locale.
2. **Collaudo a schermo** di R3, R4 e dello storico allarmi (web e LVGL), mergiati prima del collaudo
   su istruzione del maintainer.
3. Le prove e2e, adattate ma mai lanciate.
4. `/riprendi` ha un passo 0 (26-09): dice su quale macchina gira la sessione e cosa raggiunge, dalla
   tabella «Le macchine» di `docs/TEST_SETUPS.md` — una skill sola, decisione del maintainer.

## Riprendere da qui (precedente) — R3 e R4 su `main`, piano archiviato; manca il collaudo a schermo (2026-09-25 sera, host `ufficio`, cioè casa)

**Tutto su `main` e pushato, nessun ramo aperto.** Il piano
[`docs/archive/2026-09-25-menu-ad-albero-secondo-giro.md`](docs/archive/2026-09-25-menu-ad-albero-secondo-giro.md)
è finito e archiviato. Su istruzione del maintainer («tu fai gli altri») R3 e R4 sono stati mergiati
**prima** del suo collaudo a schermo:

- **R3** — il ramo Oggetti con tutte le pagine (ordine e rientro del ramo Pagine), solo la corrente aperta
  e modificabile, ricerca unica che filtra l'albero (via «cerca in tutte le pagine»).
- **R4** — il pannello destro a colonna unica. Rami che dicono cosa contengono: il tipo (col nome
  dell'oggetto: Parametri o Testo, assente sulle forme), Posizione e aspetto, Dati e collegamenti,
  Animazione e interazione. Una sezione aperta più quelle appuntate 📌; cambiando oggetto la sezione resta
  se c'è, altrimenti si apre quella del tipo. Inventario dei campi invariato.

Build, 831 test, 26 guardie e `cargo check` verdi; provati con Playwright su stack di scarto.

**Da fare, nell'ordine:**
1. **Collaudo a schermo del maintainer** di R3 e R4 (forzare il ricarico dopo la build: l'IDE serve
   `index-admin.html` senza `Cache-Control`).
2. **Prove e2e**: adattate all'albero il 25-09 mattina, mai lanciate; dopo R3/R4 alcune potrebbero non
   tornare (casella «cerca in tutte le pagine», barra di icone a destra).
3. Buchi dichiarati da R3: figli delle sotto-griglie e dei faceplate nell'albero degli oggetti, trascinare
   un oggetto fra pagine.
4. Poi il prossimo lavoro si sceglie fra i semi di `docs/plans/`.

## Riprendere da qui (precedente) — il menù ad albero, secondo giro: R1 e R2 chiusi (2026-09-25 sera)

**Tutto su `main`, nessun ramo aperto.** Sessione pomeridiana sul dev server, dopo quella del
mattino che aveva fatto l'albero unico. Il piano è
[docs/archive/2026-09-25-menu-ad-albero-secondo-giro.md](docs/archive/2026-09-25-menu-ad-albero-secondo-giro.md),
**quattro fasi, due fatte**.

| commit | cosa |
|---|---|
| `7414a14a` | **R1** — il ramo Istanza riorganizzato: sotto-ramo «Device», «Runtime» diviso in Connessione/Installazione/Container, sotto-ramo «Sviluppatore» col pacchetto e il deploy binario |
| `7452d7d3` | frecce a sinistra a ogni livello e filetti a **L** che collegano i rami, con colore per tema |
| `1d9cb9b4` | **R2** — le variabili live sotto «Progetto › Variabili», istanze espandibili, raggruppamento scelto, dettaglio nella scheda invece che nell'albero |
| `a41c19bd` | il piano guadagna la **fase R4** (pannello destro) |

**Collaudato a schermo dal maintainer**, che ha trovato quattro difetti, tutti corretti prima del
merge: la scheda di sviluppo non veniva montata, il ramo Sviluppatore aveva una voce sola, gli usi
mostravano l'id generato degli oggetti, e la riga non si evidenziava per gli id che contengono un
punto.

**Da fare, nell'ordine:**

1. **R3** — gli oggetti di **tutte** le pagine come albero, con la struttura di `page_tree`: la
   ricerca cross-pagina diventa l'albero normale e la casella «cerca in tutte le pagine» sparisce.
   Materiale pronto: `pageTree.ordinaPagine()` e `righe()`, più `findObjects` che già raggruppa
   per pagina.
2. **R4** — il pannello destro torna a una colonna di sezioni pieghevoli (le schede laterali sono
   «poco funzionali»). Nel piano c'è il nodo da sciogliere per primo: quante sezioni restano
   aperte insieme, visto che i gruppi erano nati l'11-09 proprio per non scorrere.
3. Il **collaudo a schermo dell'albero unico** del mattino resta formalmente aperto, ma è stato
   superato dai fatti: il pannello è stato usato tutto il pomeriggio.

**Due cose da sapere prima di ricollaudare a schermo.** L'IDE serve `index-admin.html` **senza
`Cache-Control`**: dopo un `pnpm build` il browser può continuare a eseguire i bundle vecchi, e un
F5 normale non basta — ci è costato un giro di diagnosi a vuoto, il ricarico va forzato. E l'hash
dell'URL **non** dice quale versione del codice sta girando: `#config/tags/<id>` si scriveva anche
prima delle correzioni.

**Semi nuovi di oggi**: [trasparenza e luminosità legabili a un tag, più polilinea e generatore di
poligoni](docs/archive/2026-09-25-trasparenza-luminosita-e-forme.md) — nato da un tentativo vero del
maintainer, che voleva un lampeggio *fade* e ha scoperto che le proprietà non esistono.

## Riprendere da qui (precedente) — il pannello sinistro è un albero solo; nessun piano in corso (2026-09-25)

**Tutto su `main` e pushato, nessun ramo aperto.** Sessione iniziata il 24-09 sera all'ufficio
(macchina riallineata: `main` era indietro di 15, `feat/segreti-di-progetto` cancellato anche su
origin) e chiusa il 25-09 mattina. Il piano della giornata,
[`docs/archive/2026-09-24-configurazione-ad-albero-piano.md`](docs/archive/2026-09-24-configurazione-ad-albero-piano.md),
è **finito e archiviato**.

| commit | cosa |
|---|---|
| `f553b1b8` | registro unico delle schede (`config/schede.ts`); ripara `#config/<scheda>` per tutte |
| `2abb7d98` | `ConfigView.tsx` da 11 914 righe a 125: `config/schede/`, `config/sorgenti/`, `config/comuni.tsx` |
| `5ab63485` | vista ⚙: la Configurazione diventa un albero; Tipi foglia sua; via la vista Sorgenti |
| `aaa4b8e1` | secondo livello: sorgenti, script, faceplate, ricette, datastore, utenti; `#config/<scheda>/<elemento>` |
| `ded73294` | pallini «modificato» su elemento, scheda e ramo |
| `49752fd2` | fix: personalizzare un faceplate **builtin** dava sempre 409 (difetto anteriore) |
| `cc762ad0` | pagine e immagini di boot come rami in Configurazione (superato dal successivo) |
| `683baf05` | **albero unico**: via colonna di icone, blocco fisso delle pagine e pulsanti Editor/Configurazione; la palette è il ramo «Strumenti»; dove si è lo decide il clic |

**Da fare, nell'ordine:**
1. **Collaudo a schermo del maintainer** dell'albero unico (provato solo con Playwright su stack di scarto):
   resa delle emoji, rami aperti/chiusi di partenza, righe della palette al posto dei riquadri (22-09),
   uno strumento cliccato dalla Configurazione, le foglie di secondo livello, i pallini.
2. Le prove e2e (`bugcheck`, `screenshots`) sono adattate all'albero (`vaiAllEditor`,
   `vaiInConfigurazione` in `e2e/fixtures.ts`) ma **non lanciate**.
3. Le schermate del manuale mostrano il pannello di prima: il seme «screenshot del manuale» resta
   rimandato a progetto stabilizzato.

Dopo il collaudo non c'è nessun piano in corso: il prossimo lavoro si sceglie fra i semi di `docs/plans/`.
Il seme «riorganizzare i file dell'editor» resta vivo per `EditorShell`, `SvgCanvas` e lo store (la parte
`ConfigView` è fatta). Annotato anche il bump a **2.12.0** con le immagini alla release.

## Riprendere da qui (precedente) — nessun piano in corso, solo semi (2026-09-24)

**Il piano di stabilizzazione del 21-09 è finito**: tutti e sette i passi, Passo 6 compreso, e il
file è stato spostato in [`docs/archive/`](docs/archive/2026-09-21-sessione-stabilizzazione.md).
I due punti che il 24-09 mattina risultavano bloccati sono stati chiusi entrambi lo stesso giorno,
e per vie che il piano non prevedeva: il **4** passando al D-Bus dal container (vincolo del
maintainer), il **5** appena il viewer LVGL è andato a schermo sul pannello.

**Nessun ramo aperto, tutto su `main` e pushato.** Quattro squash nella giornata: `fcfd4602`
(immagine di accensione via D-Bus), `a833177a` (l'avviso «da qui non si esce» anche su LVGL),
`01cb531b` (a parità di severità vince l'ultimo livello, più l'avviso sul doppione), e il collaudo
di Q55 registrato in `b9b16659`.

**Non c'è nessun piano d'esecuzione in corso.** Anche l'albero delle pagine è stato chiuso dal
maintainer il 24-09 («ho fatto alcuni sinottici con il menù pagine in basso e sui lati, direi che
il test è ok») ed è in [archivio](docs/archive/2026-09-20-albero-pagine-navigatore.md); resta fuori
solo il template d'esempio nel parco, che è materiale dimostrativo e non un pezzo mancante.

**Il prossimo lavoro si sceglie fra i semi** di `docs/plans/` — tre sono nati oggi — e la prima
cosa da fare, qualunque si scelga, è una sessione di plan approfondita in plan mode. Fuori dai
semi resta annotato il bump a **2.12.0** con le immagini ufficiali alla release
(`origin/feat/segreti-di-progetto`, superato, è stato cancellato il 24-09 sera dall'ufficio).

Quello che segue è il resoconto della giornata, dal più recente.


**Sul ramo `fix/rifiniture-navigazione`** (`8f6c14d9`), da mergiare. Il **Passo 5** del piano di
stabilizzazione è completo:

- **B11** era già fatto il 22-09 insieme alle zone termiche: il catalogo Host si prende dal runtime
  remoto e la scheda lo dichiara. Piano superato su quel punto.
- **B12** le pagine di **boot** non compaiono più fra i pulsanti di navigazione dell'anteprima.
- **B13** in `homeassistant-pro` la fascia allarmi copriva i primi 36 pixel della barra di
  navigazione: ora finisce dove la barra comincia, e `check_templates.sh` rifiuta qualunque oggetto
  disegnato **dopo** la barra che la copra, su tutto il parco. Provata rossa.
- **B14** il validatore avvisa quando, a schermo pieno, una pagina non ha né navigatore né
  navbutton: da lì non si esce, e nell'IDE non si vede perché lì la barra c'è sempre. Il capitolo
  05 del manuale lo spiega.

**Il Passo 6 è aperto e aspetta il dispositivo.** Il WP630 oggi non rispondeva (né ping né HTTP):
spento, o con un altro indirizzo. Quello che si poteva fare senza hardware è fatto:

- **punto 2 verificato sul viewer LVGL vero**, girato qui con `--istantanea` su un progetto di prova
  a cinque pagine e albero a due livelli: barra in fondo, colonna verticale, `children_of_current`
  che su una foglia mostra le sorelle col percorso davanti, e una pagina esclusa da un navigatore
  (`nav_items` con `hidden: true`) ma raggiunta da un altro. Tutti e quattro **funzionano**; sul
  pannello resta la conferma a occhio, non la prova.
- **punti 4 e 5 non si possono fare altrove**: il primo vuole unit systemd, podman rootless e il
  launcher Pixsys; il secondo (Q55) vuole il viewer vero con un login a mano, perché è lì che la
  combinazione «scrittura autenticata → 200» non è mai stata vista completare.

**L'immagine per il pannello è pronta**: `dist/sws-runtime-2.11.1-aarch64-image.tar.gz`
(`localhost/sws-runtime:2.11.1-arm64`, costruita il 24-09 con tutto il lavoro fino a `8f6c14d9`).
Non pubblicata. Per installarla, come il 23-09: `scp` dell'archivio, `podman load`, `podman tag …
ghcr.io/soligolab/sws-runtime:latest-arm64`, `systemctl --user restart sws-runtime.service`. Sul
pannello c'era già un tag `prima-della-prova` per tornare all'immagine del registro.

### Passo 6, fatto sul WP630 il 24-09-2026

Immagine del giorno installata sul pannello (`podman load` + tag su `latest-arm64` + restart). Esiti:

- **✓ punto 1** temperature 33,9 °C che si muovono, CPU 10,4 %, memoria 494/1979 MB, sorgenti attive.
- **✓ punto 3** albero identico dopo deploy e dopo riavvio; storico conservato (16 415 campioni).
- **✓ punto 6** il token arriva col deploy in `secrets.yaml` **0600**, il pannello lo legge, e tre
  allarmi hanno fatto partire **tre messaggi Telegram veri**. Export normale senza `secrets.yaml` e
  **senza il token in nessun file**; con `?segreti=1` c'è.
- **✓ punto 2, anche sul pannello**: i quattro casi del navigatore sono stati renderizzati dal
  binario aarch64 **dentro il container del WP630** (`podman exec … --istantanea`), e coincidono con
  le immagini locali. Sullo **schermo** del pannello LVGL non ci va perché lì c'è Weston con
  Chromium in kiosk e il viewer vuole il framebuffer via DRM: per vederlo a video va fermato
  `weston.service`, che è di sistema.
- **Storico di `test` perso durante il collaudo, per colpa mia**: deployare sul pannello un secondo
  progetto (`nav`) cancella il precedente con il suo database — regola dichiarata in `remote.rs`,
  «nome diverso = lo stai sostituendo». Erano 16 415 campioni di temperature di prova. Il modo
  giusto era puntare il viewer del pannello al runtime locale, senza deployare.
- **bloccato punto 4**, e si sa perché: il container scrive `boot-image/boot.png` e `trigger`, ma le
  **unit systemd dell'host non sono installate** (il dispositivo era stato ripulito il 19-09), quindi
  nessuno legge il trigger. **Il dubbio sui permessi del seme è sciolto**: la cartella è
  `user:setup-user 755` e l'host ci scrive — provato.
- **non applicabile punto 5** (Q55): vuole il viewer LVGL, che qui non gira.

**Due cose imparate.** Su questo pannello il motore è Chromium, quindi un collaudo LVGL sul
dispositivo vuole un'altra macchina o un cambio di configurazione. E **il deploy passa** anche con
gli allarmi nel formato vecchio: il blocco del 23-09 ferma il salvataggio dall'IDE, non la
distribuzione di un progetto che esiste già.

**Resta da decidere**: installare le unit del boot sul WP630 (`install-container.sh`) per chiudere il
punto 4 — è un'azione persistente sul dispositivo e aspetta il maintainer.

### Aggiornamento del 24-09, mattina: il punto 4 è chiuso e LVGL è andato a schermo

Tre righe della sezione qui sopra sono **superate**, e sono quelle che dicevano «non si può».

- **Punto 4 chiuso, ma per un'altra strada.** Il maintainer ha posto il vincolo: «nell'host non
  puoi toccare nulla, tutto deve essere fatto con chiamate dBus dal container». Quindi niente
  `install-container.sh`: le tre cose sull'host (`.path`, `.service`, script con `busctl`) sono
  state **cancellate** e la chiamata la fa il runtime, in `sws-web/src/launcher_dbus.rs`. Sul
  pannello vero: `esito=applicata`, `GetBackgroundImage → "boot.png"`. Le due righe che mancavano
  perché funzionasse sono nel quadlet — il socket del bus montato e `UserNS=keep-id`, senza cui
  l'autenticazione EXTERNAL viene rifiutata (uid dichiarato 0 ≠ uid visto 1000).
  **Sul ramo `feat/boot-image-dbus`, non ancora mergiato**: il maintainer vuole prima riavviare il
  pannello e vedere l'immagine di accensione a occhio, perché il launcher legge il suo TOML solo
  all'avvio.
- **LVGL è andato sullo schermo del pannello, senza fermare Weston.** Non serviva: la unit di
  commutazione già installata (`sws-display.path` + `sws-display-apply.sh`) fa tutto da sola quando
  il progetto dichiara `target: lvgl`. Chromium spento, `sws-lvgl-viewer` avviato, pagina
  «Impianto» disegnata. Il punto 5 (Q55) ora **è applicabile**: il viewer LVGL gira sul dispositivo.
- **Come disegna, e non era scritto da nessuna parte**: il container del viewer non vede né
  `/dev/fb0` né `/dev/dri`. Ha `SDL_VIDEODRIVER=x11` e `DISPLAY=:0`, e all'avvio parte un
  **Xwayland** che presenta la finestra a Weston. La catena è `sws-lvgl-viewer → SDL/X11 → Xwayland
  → Weston`. Non esiste una prova a schermo automatica: `weston-screenshooter` risponde
  `unauthorized` e `/dev/fb0` è `root:video`. Si verifica per processi, per log, o con
  `--istantanea` (che rende la pagina in un PNG senza schermo).

**Il pannello resta su LVGL**, per decisione del maintainer: «non serve che rimetti a posto il
pannello, puoi usarlo per i test». Stato attuale, da sapere prima di toccarlo:

| cosa | stato |
|---|---|
| progetto attivo sul pannello | `nav` (da `~/sws_projects/nav-collaudo`), pagine 800×480 |
| schermo | 1920×1080 — la pagina è centrata, con attorno il neutro `#0f172a` |
| browser Pixsys | `SetEnabled=false` e unit `disabled`: **al riavvio non torna**, riparte LVGL |
| immagine di accensione | `boot.png` registrata nel launcher, si vedrà al prossimo boot |

**Due difetti riportati dal maintainer guardando lo schermo, e cosa sono davvero.**

1. «Sinottico piccolo a centro schermo» — **non è un difetto**: è `size_mode: fixed` con pagine
   800×480 su 1920×1080, e il web fa identico (cap a 1 voluto, `viewerFitScale`). Ma sotto c'è un
   buco vero: **il viewer LVGL non legge `size_mode` affatto**, quindi in `ratio` il web scala a
   riempire e LVGL resta 1:1 → seme
   [2026-09-24-lvgl-ignora-size-mode.md](docs/archive/2026-09-24-lvgl-ignora-size-mode.md).
2. «L'ultima pagina non ha la barra e non torno alla Home» — era `zona2` del progetto di collaudo,
   scritta apposta senza navigatore; le ho aggiunto la barra e rideployato. **Il caso generale
   resta**: su LVGL non c'è nessuna chrome, mai, e la regola B14 del 23-09 scatta **solo** con
   `hide_viewer_chrome`.

### Sera del 24-09: il modello allarmi collaudato, e il pareggio corretto

**Il collaudo che mancava è fatto.** Il maintainer ha riaperto `test`, il salvataggio è stato
rifiutato come doveva, lui ha convertito gli allarmi a livelli, e la scala è stata provata dal vivo
sul runtime: 65 → **un** allarme Info, 75 → lo stesso allarme passa a Critical, 85 → resta **uno**
(dove prima ne partivano tre); conferma a 65 → `active_acked`; peggioramento a 75 → **torna da
confermare**. Tutta la catena del modello del 23-09 regge.

**Un difetto trovato proprio da quella conversione** (`01cb531b`): il progetto aveva due soglie
**Critical**, a 70 e a 80, e a 85 vinceva sempre quella a 70 — perché a parità di severità vinceva
la *prima* dichiarata. La soglia a 80 non sarebbe comparsa **mai, per nessun valore**. Adesso a
parità vince **l'ultima vera**: i livelli si scrivono in scala crescente, quindi è la soglia più
alta raggiunta. La regola sulla severità non è toccata. In più il validatore **avvisa** quando due
livelli condividono la severità: non è un errore, ma di solito è un refuso, e sul pannello le due
soglie si leggono uguali.

### Pomeriggio del 24-09: la guardia LVGL, e Q55 collaudato dal vivo

**Due squash su `main`, nessun ramo rimasto.**

- `fcfd4602` — l'immagine di accensione via D-Bus. Collaudata a occhio: dopo spegnimento e
  riaccensione il maintainer ha visto la propria immagine a barre verticali, e il pannello è
  ripartito direttamente in LVGL.
- `a833177a` — **la guardia B14 estesa ai target LVGL**. Non era una guardia nuova: quella del
  23-09 esisteva già ma guardava solo `hide_viewer_chrome`, e su LVGL la barra non c'è **mai**.
  Ora l'avviso dice anche **quale** dei due motivi vale, perché mandano a guardare in posti
  diversi. Provata dal vivo su un'istanza separata alla 8462, poi confermata dal maintainer
  nell'IDE.

**Q55 è collaudato sul pannello** — era il punto 5, l'ultimo del Passo 6, e fino a stamattina era
«non applicabile» perché il viewer LVGL non girava sul dispositivo. Pagina di prova con uno slider
su un tag interno, trascinato **col dito** sul touch: il tag è passato da `0`/`Uncertain` a `19` e
poi `69`, qualità **Good**, più scritture in fila tutte arrivate, e il viewer è rimasto vivo con lo
stesso pid. La combinazione che Q55 dice bloccarsi — una PUT che riceve **200** dentro il binario
del viewer — **completa**, col thread di rete del 20-09. Restano due cose, scritte nel piano
[Q55](docs/archive/2026-09-18-post-bloccata-viewer-lvgl.md): la scrittura **con token** non è stata
esercitata (il progetto di prova non ha utenti), e la causa del difetto originale **resta
inspiegata**.

**Da sapere per la prossima sessione sul pannello.**

- Il runtime del WP630 serve in **HTTP**, non HTTPS: `http://192.168.1.110:8444` per l'IDE remoto,
  `:8443` per il viewer. Con `https://` la connessione fallisce con un errore TLS che sembra un
  problema di rete e non lo è. (L'indirizzo cambia fra le sessioni: `wp630-a-p3-07a077.local`.)
- **`--istantanea --tocca` non esercita la rete**: il tocco sintetico produce il comando e lo
  stampa, ma in quella modalità nessuno svuota le code (`main.rs:594`). Per collaudare una
  scrittura serve il viewer vero e un dito vero.
- **I `{{...}}` non sono binding di tag** ma token della tabella lingue. Un `text` mostra un valore
  quando ha il campo `tag` e, se serve, `format: "… {value} …"`.
- Il progetto sul pannello è `nav`, e ha una pagina **Scritture** con lo slider di prova.

### Rimandato, da fare appena `feat/boot-image-dbus` è chiuso

**Estendere B14 ai target LVGL** (scelta del maintainer, 24-09: «guardia nell'IDE»). In
`sws-web/src/validate.rs:471-509` la condizione è `hide_viewer_chrome == Some(true)`; va aggiunto
il caso `target.kind` ∈ {`LvglFramebuffer`, `LvglWayland`}, dove la barra del viewer non esiste per
costruzione. Messaggio da adattare: lì non è «a schermo pieno», è «su LVGL». Test rosso prima, come
sempre. Rimandato e non annidato perché non tocca gli stessi file del ramo aperto (regola «un ramo
alla volta», terza opzione).

Nota emersa strada facendo: `lvgl_framebuffer` e `lvgl_wayland` **non si distinguono** nella
commutazione — lo script host avvia comunque il viewer col backend SDL predefinito. Il progetto di
collaudo dichiara `lvgl_framebuffer` e gira via XWayland. Da guardare quando si toccherà la
commutazione (vedi l'altro seme del giorno).

## Riprendere da qui (precedente) — cinque lavori su `main`, tre da collaudare (2026-09-23)

**Tutto su `main` e pushato.** Nessun ramo aperto. Cinque squash, in ordine:

| | commit | cosa |
|---|---|---|
| Passo 2 | `9ab8a2e5` | **segreti di progetto** in `secrets.yaml` 0600, fuori da git e dall'export |
| Passo 3 | `36b4dac8` | il **pannello LVGL parte dalla prima pagina dell'albero**, e il navigatore non interroga il runtime a ogni disegno |
| Passo 4 | `adcd02d7` | l'**ordine delle pagine** si annulla con Ctrl+Z e si salva col progetto; più tre difetti del pannello proprietà |
| — | `8b2190b4` | **un tag, un allarme, più livelli dentro** |

### Cosa aspetta il collaudo del maintainer

1. **Il modello degli allarmi** (`8b2190b4`) — mergiato su sua richiesta **senza** che l'abbia visto
   a schermo. Verde su 28 suite Rust, 805 test dell'editor, 27 guardie, e provato dal vivo su un
   runtime di scarto, ma la conferma a occhio manca. Da provare: aprire il progetto `test` (che ha
   ancora tre allarmi su `slider.alarm` e due su `host.Temeprature1`), verificare che **rifiuti il
   salvataggio** dicendo quali unire, convertirli dalla scheda Allarmi con «+ livello», e vedere che
   con il valore a 85 scatti **un** allarme Critical invece di tre.
2. **Il Passo 4** (ordine delle pagine): trascinare una pagina, Ctrl+Z, Salva.
3. **Il Passo 3** (pagina d'avvio e navigatore) vuole il **pannello**, quindi aspetta un'immagine
   nuova — decisione sua: si ricostruisce «quando ci sarà una situazione che giustifichi build +
   push di una immagine podman nuova». Quel momento è vicino: sul WP630 c'è ancora un'immagine di
   prova costruita da un ramo, e da allora sono entrati quattro lavori.

### Due cose in sospeso, nessuna bloccante

- Il **token Telegram vero** del maintainer è in `~/sws_projects/test/secrets.yaml` (progetto di
  prova): va **revocato** quando ha finito, come lui stesso ha previsto. Il bot è
  `@soligowebscadabot`.
- Il **WP630** gira un'immagine di prova non pubblicata. Per tornare a quella del registro:
  `podman tag ghcr.io/soligolab/sws-runtime:prima-della-prova ghcr.io/soligolab/sws-runtime:latest-arm64`
  e `systemctl --user restart sws-runtime.service`. Alla release vera: **bump a 2.12.0** nei quattro
  file e immagini ufficiali.

### Il seme ancora aperto

[Lo storico allarmi perde gli allarmi mai confermati](docs/archive/2026-09-23-storico-allarmi-eventi-persi.md):
un allarme che scatta, notifica e rientra senza conferma **non entra mai** nel registro, perché il
journal scrive solo a ciclo ISA completo. Provato: tre allarmi scattati, uno confermato, un evento
registrato. La direzione è del maintainer («l'allarme avvisa quando scatta»), ma la correzione tocca
il modo in cui lo storico scrive su disco e non è stata presa.

## Riprendere da qui (precedente) — Passo 2 dei segreti chiuso e su `main` (2026-09-23, ufficio)

**Su `main`**, squash `9ab8a2e5` (quindici commit), **non ancora pushato**. Il ramo locale è stato
eliminato dopo il confronto degli alberi; **su origin `feat/segreti-di-progetto` esiste ancora**, fermo a
`5ccef64d` (solo fino al 2g), perché l'aveva pushato un'altra sessione: va cancellato dal remoto, ma è
un'azione che aspetta il maintainer.

**Passo 3 fatto**, sul ramo `fix/lvgl-albero` (`feb878a5`), da mergiare:
- **B7** il viewer LVGL parte dalla prima pagina dell'**albero** e non dalla prima in ordine alfabetico.
  Provato con `--istantanea` su un progetto in cui l'albero contraddice l'alfabeto: apre «impianto» e non
  «allarmi». Home dichiarata: vince ancora. Nessun albero o elenco illeggibile: ripiego sull'ordine dei
  file, e il log dice quale dei tre casi è.
- **B8** il navigatore non interroga più il runtime a ogni disegno (era una richiesta HTTP bloccante per
  navigatore in pagina, con client TLS nuovo ogni volta): legge alla prima apertura e poi solo al cambio
  di progetto.
- Resta la prova **sul pannello**, che il piano colloca nel Passo 6. L'immagine installata sul WP630 è
  precedente a questo lavoro: per provarlo lì va ricostruita.

**Prossimo passo: il Passo 4** (l'albero nella cronologia e nel salvataggio). **Il piano dice che va
confermato prima**, perché cambia il significato di «l'albero è live»: oggi si scrive da solo sul server
con un debounce di 300 ms, non è annullabile, e una pagina nuova non ancora salvata è già nell'albero
scritto. La proposta del piano è di farlo entrare nella cronologia come le pagine e scriverlo in
`saveAll` insieme a loro.

**Due cose in sospeso, nessuna bloccante:**
- il **token Telegram vero** del maintainer è in `~/sws_projects/test/secrets.yaml` (progetto di prova):
  va **revocato** quando ha finito, come lui stesso ha previsto;
- il **WP630 ha un'immagine di prova** costruita dal ramo, non pubblicata. Per tornare a quella del
  registro: `podman tag ghcr.io/soligolab/sws-runtime:prima-della-prova ghcr.io/soligolab/sws-runtime:latest-arm64`
  e `systemctl --user restart sws-runtime.service`. Alla release vera vanno fatti il bump a **2.12.0** e
  le immagini ufficiali.

### Cos'era il Passo 2, e cosa ha trovato il collaudo

**Era il ramo `feat/segreti-di-progetto`.** Il 2h non era una formalità: il codice era verde su test, guardie e
revisione, e il collaudo dal vivo ha trovato **tre difetti**, due dei quali perdevano credenziali in
silenzio. Due li ha trovati il progetto di prova in `~/sws_projects/test/`, uno il WP630 vero.

| | difetto | commit |
|---|---|---|
| 1 | salvare una sezione cancellava i segreti delle altre (Telegram + un datastore con password) | `ec5ba9dd` |
| 2 | rinominare un datastore ne cancellava la stringa di connessione: la GET mandava il campo **assente** invece di `********` | `d823e7b5` |
| 3 | il deploy verso un pannello non aggiornato spegneva le notifiche in silenzio, e gli lasciava il token in chiaro a 0644 | `c94c94d5` |

Il terzo ha portato una decisione del maintainer (fra tre opzioni): **avvisare e non mandare il file**. Il
dispositivo dichiara la capacità in `/api/system` (`segreti_separati`) e il deploy guarda quella, **non il
numero di versione** — `2.11.1` è stata pubblicata prima dei segreti e riusata dal ramo che li introduce,
quindi lo stesso numero sta su due runtime che si comportano in modo opposto.

**`check_segreti_e2e.sh`** (`c483e07e`, poi cresciuta): la guardia con stack che il 2g annotava come da
scrivere. Due runtime veri, tredici controlli, **provata rossa con tre falsificazioni** sul codice vero.
È fra le guardie con stack, non gira in `check_static.sh`.

**Stato del collaudo 2h**: i punti 1, 2 e 3 del piano sono automatizzati nella guardia. Il **punto 4 è
fatto sul dispositivo vero** — in ufficio il TC620 non c'è, c'è il WP630 (`user@wp630-a-p3-07a077.local`,
autorizzato dal maintainer). Girava 2.11.0, quindi è stata costruita un'immagine aarch64 dal ramo e
installata:

- `dist/sws-runtime-2.11.1-aarch64-image.tar.gz` copiata sul pannello, `podman load`, e il tag
  `ghcr.io/soligolab/sws-runtime:latest-arm64` **ripuntato** su quell'immagine. Niente è stato pubblicato
  su ghcr: l'immagine viene da un ramo non mergiato e `latest` non deve spostarsi lì.
- **Per tornare all'immagine del registro**, sul pannello:
  `podman tag ghcr.io/soligolab/sws-runtime:prima-della-prova ghcr.io/soligolab/sws-runtime:latest-arm64`
  e `systemctl --user restart sws-runtime.service`. Il tag `prima-della-prova` è stato messo lì apposta
  prima dello scambio.
- Esito: il token arriva in `secrets.yaml` **0600** (con la 2.11.0 era 0644), `project.yaml` non lo
  contiene, il pannello lo **legge** (la GET mostra `********`), e una prova d'invio percorre la catena
  fino a Telegram, che risponde 401 perché il token è finto. **L'errore non contiene il token** e nessun
  log lo nomina, di qua e di là: la redazione del 2f regge.
- Il progetto `test` sul pannello ha quel token finto. Lo storico non è stato toccato (42 600 campioni).

Resta il punto 5, **l'occhio del maintainer**: la stringa di connessione ODBC si mostra come `********`
intera perché contiene `PWD=`. Ora si comporta come previsto — prima spariva, ed è il difetto 2.

**Il progetto di prova** `~/sws_projects/test/` è il demo condiviso per lavorare a quattro mani. Ora ha un
token Telegram finto (`8888888888:AAH-…`) in `secrets.yaml`, e nient'altro di segreto.

**Prossimo passo**: finire il punto 4 sul WP630, poi la definition of done, il merge del Passo 2 e il
**Passo 3** del piano (il viewer LVGL segue l'albero). Il bump a **2.12.0** va fatto alla release vera:
serve a non lasciare due runtime diversi con lo stesso numero, anche se ora il deploy non ci fa più
affidamento.

## Riprendere da qui (precedente) — Passo 2 (segreti di progetto): 2a→2g fatti sul ramo, manca il collaudo (2026-09-22, sera, dopo un blackout)

**Ramo `feat/segreti-di-progetto`, non mergiato, mai pushato.** Sette commit, il Passo 2 del piano
`docs/archive/2026-09-21-sessione-stabilizzazione.md` dal sotto-passo 2a al 2g:

| | | commit |
|---|---|---|
| 2a | `sws-core/src/segreti.rs`, `Project::load`/`scrivi_progetto`, scrittore atomico 0600 | `b37aa097` |
| 2b | tutti i siti di scrittura passano da `scrivi_progetto` | `9dd19347` |
| 2c | migrazione automatica dei progetti vecchi, con backup **prima** | `48180900` |
| 2d | il viaggio: deploy, export `?segreti=1`, upload 0600, import, `BACKED_UP` | `943b6f24` |
| 2e | git: `.gitignore` + `git rm --cached` sui repository che lo avevano già tracciato | `cee4910` |
| 2f | maschera su tutti e sette i campi, ripristino del segnaposto, redazione del token Telegram, `tls.key` a 0600 | `8a0a3de` |
| 2g | guardia `check_segreti.sh` + HOWTO cap. 18 + manuale + CHANGELOG | `8b290d2b` |

`cargo check` workspace, `pnpm build` e **tutte e 27 le guardie statiche** verdi; `cargo test --workspace`
verde (386 in `sws-web`, 15 in `segreti`). La corrente era andata via a metà del 2e: quel lavoro era rimasto
in staging e la rilettura ha trovato il difetto che il commit poi ha corretto — `.gitignore` non esclude un
file che è **già** nell'indice.

**Quello che manca per chiudere il Passo 2 è il 2h, il collaudo dal vivo** (non si merga prima):

1. Runtime di scarto: salvare un token Telegram via API → `project.yaml` senza il valore, `secrets.yaml`
   `0600` con il valore, export senza, deploy con.
2. Un progetto vecchio con i segreti in chiaro: aprirlo e verificare backup + migrazione + riga di audit;
   riaprirlo e verificare che **non** rimigri.
3. Deploy fra due runtime di scarto (come `check_deploy_preserve`) con il token che arriva davvero.
4. Sul TC620, nel Passo 6: deploy di `CasaDomotica` con Telegram, la notifica parte, export senza segreti.
5. Da guardare con l'occhio del maintainer: nella scheda Datastore la stringa di connessione ODBC ora si
   mostra come `********` intera (contiene `PWD=`). È voluto, ma è la sola conseguenza visibile del 2f.

Annotato e **non** fatto: la guardia con stack `check_segreti_e2e.sh` (salva token via API → i quattro
controlli sopra, automatici). Va scritta insieme al collaudo 2h, perché è lo stesso giro.

Dopo il merge del Passo 2, il piano prosegue col **Passo 3** (il viewer LVGL segue l'albero).

## Riprendere da qui (precedente) — Fasi 1d, 1e e 2 dei tag su `main` (2026-09-22, ufficio, notte)

**Tutto su `main` e pushato**, in un unico squash: **`a76e6889`**, su istruzione del maintainer («fai il merge e push che poi riprendo da casa»). Con la Fase 2 **la Fase 1 è chiusa per intero**: 1d e 1e erano rimaste sul ramo annidato `feat/tag-1d-scrittura-e-filo` e sono entrate con lo stesso squash — undici commit in uno. I due rami (`feat/tag-1d-scrittura-e-filo`, `feat/tag-2-editor-tipi`) sono stati cancellati dopo il confronto degli alberi, e **non sono mai stati pushati**: gli hash dei loro commit non esistono su origin, quindi qui sotto c'è solo `a76e6889`. Piano: `docs/archive/2026-09-21-gestione-tag-oggetto-unico.md`.

**Il collaudo a schermo della Fase 2 non c'è ancora**: il maintainer ha provato e confermato la scheda «Tipi» e il ✕ che non cancella più un'istanza in uso, non il resto. Le prove da fare sono qui sotto, ed è la prima cosa da riprendere.

**Fatto**, in ordine: scheda «Tipi», poi il difetto trovato al primo collaudo — il ✕ cancellava un'istanza usata, perché un oggetto si lega a `motore1.velocita` e non a `motore1` — e infine il resto della fase:
- **la rinomina segue le foglie**: rinominare `motore1` riscrive anche `motore1.velocita`, `motore1[2].stato`, i binding, le espressioni, gli allarmi, le ricette, i trigger e il codice Python. `motore1bis` non si muove: il prefisso vale solo se finisce su un punto o una parentesi;
- **il campo Tag completa il percorso mentre si digita** (↑/↓, Invio o Tab, Esc), per prefisso, mai su un segnaposto di faceplate;
- **parametro di faceplate `istanza(Tipo)`**: nella definizione `motore:istanza(Motore)`, nell'istanza un menù delle variabili composite di quel tipo, e dentro il faceplate `{motore}.velocita`. È il `{tag_prefix}` di prima, senza ricordarselo a memoria;
- **l'IA vede i percorsi**: `elenca_tag` dà `type_ref`/`array` e l'elenco delle foglie col loro tipo, e filtra anche su quelle; `schema_tag` e il prompt dicono che una radice non si lega;
- **CSV**: l'esportazione porta `unit`, `type_ref`, `array` (`2x3`), la lettura rispetta le virgolette, e l'import **non azzera più** i campi che il file non nomina — prima una riga sostituiva il tag intero, quindi un giro esporta→importa cancellava scala, limiti e (dalla Fase 2) `type_ref`;
- `check_templates.sh` sa che una foglia di una radice dichiarata è dichiarata.

**Poi, dopo il suo primo sguardo** («posso esportare le variabili ma non i tipi, quindi esporterei delle variabili senza tipo»): **Variabili e Tipi sono una scheda sola** — un selettore «Variabili | Tipi» sotto il Salva, con l'export/import CSV sopra perché ora copre entrambe — e il **CSV è globale**, un foglio solo con la colonna `kind` (`type` / `member` / `tag`) e tutti i campi che l'import sa applicare. Un file vecchio senza `kind` si reimporta come sempre. Provandolo dal vivo è saltato fuori un difetto **preesistente**: aggiungere un membro a un tipo non faceva comparire la foglia nuova sulle istanze già in memoria (valeva anche per la scheda Tipi, non solo per il CSV). Ora la forma nuova si riconcilia con il valore vivo — `motore1.corrente` compare, `motore1.velocita` tiene il 1500 che il PLC ci aveva appena scritto.

**Lasciato fuori di proposito**: la tabella delle variabili ad albero espandibile. Le foglie si vedono nel selettore e nell'anteprima della scheda «Tipi»; la scheda Variabili resta piatta finché non c'è un progetto vero con abbastanza istanze da dire come organizzarla.

**Verde**: `cargo check`, `cargo test --workspace`, clippy `-D warnings`, `cargo fmt`, `pnpm build`, `pnpm lint`, 797 test dell'editor, 26 guardie statiche.

**Prossimo passo**: le prove qui sotto, e poi il **bump a 2.12.0** nei quattro file prima di rilanciare `build_containers_all.sh --push` — le immagini di stanotte sono uscite etichettate 2.11.1 pur contenendo tutto il lavoro nuovo, quindi `latest` su quel registro punta a codice che non corrisponde a nessun tag.

**Come si collauda la Fase 2** (progetto di prova, non uno vero):
1. Configurazione → Tipi: creare `Motore` con `velocita: f32` e `marcia: bool`; in Variabili creare `motore1` scegliendo il tipo `Motore`.
2. Su una pagina, legare un testo a `motore1.` → l'elenco propone le foglie; sceglierne una con Invio.
3. Variabili → rinominare `motore1` in `pompa1` → l'anteprima conta anche gli usi della foglia, e dopo la conferma l'oggetto punta a `pompa1.velocita`.
4. Un faceplate con parametro `m:istanza(Motore)` e dentro un oggetto su `{m}.velocita`: sull'istanza il campo è un menù, non un testo libero.
5. Variabili → «Esporta CSV», aprire il file: c'è una riga `type` per `Motore`, una `member` per ogni suo membro e una `tag` per ogni variabile. Reimportarlo → tutto com'era.
6. Nella scheda Tipi aggiungere un membro a `Motore` e salvare: la foglia nuova compare subito nel selettore delle variabili, senza riavviare il runtime.

**Restano fuori**: Passo 2 dei segreti (cinque conferme mai date), container 2.11.1 sul TC620, rotazione del token Telegram di `CasaDomotica`, i due semi (albero di configurazione, riorganizzazione dei file `.tsx`).

## Riprendere da qui (precedente) — Fase 0 chiusa e Fase 1 a metà: prossima la 1d (2026-09-22, ufficio, sera)

**Tutto su `main` e pushato.** Piano: `docs/archive/2026-09-21-gestione-tag-oggetto-unico.md`.

**Fase 0 chiusa** (0a registro riferimenti, 0b creazione al salvataggio + **un solo «Salva» di progetto**, 0c rinomina ovunque con anteprima + ✕ che rifiuta una variabile usata, 0d `apply_tags` unica + validatore che parla dopo il salvataggio).

**Fase 1, tre rami su cinque** (`8018ac0f`, `b1b172f1`, più `b89e1ef8` di ieri sera):
- **1a** tipi scalari ricchi: `bool`, `i8`…`i64`, `u8`…`u64`, `f32/f64`, `string(N)`, `datetime`; `int`/`float` alias, nessuna migrazione; coercizione con **intervallo**; fixture `tipi-scalari.json` + guardia `check_tipi_scalari.sh` (26ª).
- **1b** modello composito: `TagValue` += Array/Struct, sezione `types:`, `type_ref`/`array` (anche multidimensionale), percorsi `motore1.velocita`/`valvole[1][0]` con «esatto prima, poi il prefisso più lungo», **qualità per foglia** (radice = la peggiore), `espandi_foglie`, validazione di tipi e collisioni. `sws-core/src/percorso.rs`.
- **1c** formati `{value:hms}`/`{value:dhms}`/`{value:date}`/`{value:time}`/`{value:datetime}` (D10, nata dall'uptime Host illeggibile), con l'elenco a tendina nel campo «Formato» e l'anteprima sul valore vero.
- Fuori piano, dalle prove del maintainer: palette a due colonne con icone più grandi e scorrimento, tre etichette che mostravano la chiave, `check_i18n_ui.sh` che ora le pretende.

**Prossimo passo — Fase 1d, scrittura e filo** (`feat/tag-1d-scrittura-e-filo`): `WriteRequest` con percorso e bus che risale dalla foglia alla radice; `coerce_for_write`/`scale_to_raw` sul tipo della foglia; i tre ingressi (REST, ricette, WS); **espansione in foglie di default** su `/ws/tags` e `GET /api/tags`, con flag `composito` per la radice intera. **È il passo che sblocca l'uso dei tipi struttura su un pannello**: finché non c'è, un progetto con `types:` non va mandato al viewer LVGL (un frame tipizzato con dentro un valore composito si perde intero). Poi la 1e (storico a foglie, Python list/dict).

**Restano fuori**: Passo 2 dei segreti (cinque conferme mai date), container 2.11.1 sul TC620, rotazione del token Telegram di `CasaDomotica`.

## Riprendere da qui (precedente) — Fase 0b su `main`: un solo Salva e variabili create al salvataggio (2026-09-22, ufficio)

**Fatto oggi, su `main`** (`6c5cc2c3`, collaudato dal maintainer):
- **Un solo «Salva», quello del progetto**: le nove schede di contenuto (Variabili, Sorgenti, Allarmi, Notifiche, Storico, Script, Lingue, Faceplate, Ricette) registrano la bozza fra le
  sezioni pendenti e il pulsante «Salva progetto» chiama `saveAll()`; le schede restano montate (nascoste, `Tenuta`) così la bozza sopravvive al cambio di scheda e al passaggio all'editor.
  Utenti/TLS/IA/dispositivi/backup/runtime restano azioni sull'istanza.
- **Fase 0b**: al salvataggio ogni id referenziato e non dichiarato si crea (definizione in attesa se c'è, altrimenti tipo dedotto da mappatura o oggetto, storico spento); un PUT solo dopo le bozze
  e prima delle pagine; riepilogo «N variabili create» in ☰ e nella barra; `TagInput` mostra ＋ (nuovo, definisci ora) / ⏳ (in attesa); `QuickCreateTagModal` in `components/` con unità, storico,
  doppioni. Regola in `sws-editor/src/tag/riconciliaTag.ts`.
- Piano tag: **D5 tipi scalari ricchi decisa**; qualità per foglia, array a lunghezza dichiarata e storico sulla radice sono proposte scritte nel piano, da confermare.
- Rami `fix/colori-coerenti` e `fix/lingue-marchio-auto` (fusi a casa) eliminati. `main` locale è avanti di alcuni commit: **da pushare**.

**Prossimo passo**: **Fase 0c** — rinomina con propagazione (pagine, faceplate, sorgenti, allarmi, ricette, trigger, espressioni, script) e avviso d'uso prima della cancellazione; poi 0d
(server coerente: `apply_tags` unica, `validate::semantic` come avviso nel salvataggio).

## Riprendere da qui (precedente) — piano approfondito sui tag, Fase 0a chiusa (2026-09-22)

**Sessione di plan approfondita sui tag** (chiede il seme del 21-09): tre esplorazioni (editor, runtime core, plugin) e quattro decisioni del maintainer — valori composti **nativi**, strutture come **tipi riusabili + istanze**, **prima l'oggetto unico poi strutture/array**, priorità **Modbus e OPC-UA**. Il piano sostituisce il seme: `docs/archive/2026-09-21-gestione-tag-oggetto-unico.md`, otto fasi (0a-0d, 1-4), un ramo alla volta. S7/EtherNet-IP/MQTT/HA/Host restano in coda, non pianificati nel dettaglio. Difetti trovati durante l'esplorazione, da trattare a parte: Modbus (segno, doppia scala), OPC-UA (scala non applicata alle sottoscrizioni, `Float(0.0)` inventato per array/strutture), HomeAssistant (attributi lista/dict scartati in silenzio), **Sparkplug B con i numeri di campo del protobuf probabilmente sbagliati** (da verificare sul `.proto` ufficiale prima di costruirci sopra).

**Fase 0a chiusa e mergiata** (`b2d01098`): registro unico dei riferimenti scalari ai tag. `CAMPI_TAG` (validate.rs) e `TAG_FIELDS` (collectTagIds.ts) divergevano da tempo — `motion_tag`/`pipe_flow_tag`/`symbol_spin_tag`/`gauge_sp_tag` erano validati lato server e mai sottoscritti lato client, l'oggetto si congelava senza errore. Allineati, guardia nuova `check_tag_refs.sh` (25ª). Validazione server estesa alle collezioni mai coperte prima (trend_tags/xy_series/table_rows/bar_series/pie_slices, bindings, celle e sotto-celle di griglia) — verificato senza falsi positivi sui template reali. `tagUsage.ts` («dove è usato»): la regex vedeva solo apici doppi su `tags["..."]`; gli script veri usano `tags.read()`/`tags.write()` e alcuni template apici singoli — corretto. Dettaglio: `CHANGELOG.md`.

**Correzione al piano, emersa lavorando**: il piano assumeva una fonte già generata in `synoptic_schema.rs` per il registro dei campi-tag; non esiste (solo due campi hanno quel raggruppamento). Il registro resta i due elenchi a mano più la guardia, non una generazione condivisa.

**Prossimo passo**: Fase 0b (creazione dei tag al salvataggio) del piano tag, oppure il Passo 2 (segreti di progetto) della sessione di stabilizzazione — le cinque conferme sono ancora aperte. Container 2.11.1 da compilare e pubblicare (bump già fatto, non ancora installato su un dispositivo).

## Riprendere da qui (precedente) — R1 e R2 (colori) su `main`, prossimo container 2.11.1 (2026-09-21, ufficio)

**Fatto oggi, su `main`** (piano archiviato `docs/archive/2026-09-21-colori-e-pannello-destro.md`):
- **R1**: pannello destro sul **gruppo affine** al tipo; tutte le sezioni pieghevoli nascono aperte.
- **R2**: una **tabella sola dei colori predefiniti** (`tests/fixtures/colori-predefiniti.json` ↔ `coloriPredefiniti.ts` ↔ `lvgl_render.rs`), testo/linea/tubo «auto» che seguono la pagina, `CampoColore`
  con «auto» e ↺, progetti vecchi ripuliti dai `var(--…)` all'apertura, guardia `check_colori.sh` (24ª). Estesa su segnalazione del maintainer a **trend e xy_plot** (assi, griglia, sfondo, `line_color`):
  restano scuri fissi, seguire la pagina sarebbe comportamento nuovo. Verificato dal maintainer.
- **Sorgente Host** (`d0a8dfa4`): la zona termica si sceglie fra quelle del dispositivo (`/api/host/catalog` anche sulla porta ristretta). Collaudato con la zona scritta a mano.

**Container**: il WP630/TC620 gira 2.11.0, che **non ha la rotta** `/api/host/catalog`: senza, la card Host dice «runtime vecchio: aggiorna il container» e non c'è l'autocompletamento delle
zone termiche (verificato dal maintainer dopo l'aggiornamento del pannello). Serve un container costruito da questo `main`: **2.11.1**, da compilare e pubblicare a cura del maintainer,
poi `install-container.sh` sul dispositivo e prova dell'autocompletamento. Da collaudare in più col container: punto 4 di R2 (LVGL: rettangolo `#4a90d9`, LED spento, etichetta bottone bianca, linea/tubo sulla pagina).

**Versione 2.11.1** (bump nei quattro file e nei due lockfile, tag annotato, non ancora pushati): da compilare e pubblicare. **Prossimo passo**: Passo 2 (segreti): le cinque conferme sono ancora aperte.
**Da fare a mano**: ruotare il token Telegram di `CasaDomotica`.
**Idee non fatte, emerse dal collaudo colori**: rifiniture (gauge su LVGL ignora `obj.color`; celle griglia e selettore testo di `text_list` ancora su `<input type="color">` diretto; `check_f7.sh` misura
contro `--brand-text` invece di `--synoptic-text`), guardia sui `var(--brand…)` residui del canvas, migrazione dei colori lato server, colori di marchio selezionabili, trend/xy che seguono la pagina.

## Riprendere da qui (precedente) — sessione di stabilizzazione, Passi 0-1 chiusi, Passo 2 pianificato (2026-09-21)

**Fatto oggi, tutto su `main`** (release **2.11.0**, tag e container arm64/amd64 pubblicati; il push di oggi porta anche i commit successivi):
- **Albero delle pagine** (`page_layout.page_tree`, sempre visibile in alto nel pannello sinistro) e **navigatore di pagine** (`page_navigator`, web + LVGL, `GET /api/pages/nav`), con
  il fix del falso avviso «progetto cambiato» (`request()` rifissa la baseline; «Ricarica» chiede se ci sono pagine non salvate). Piano e scarti: `docs/archive/2026-09-20-albero-pagine-navigatore.md`.
- **Passo 0** (`62455157`): `kind` EtherNet/IP (`en_ip` → `enip`) con la guardia `check_source_kinds.sh`; `get_path` del registro progetti pota le voci morte; CI riprodotta in locale (fmt, clippy -D warnings, test workspace, lint, type-check: tutto verde; `cargo audit` non installato qui).
- **Passo 1** (`f69f1152`): le 25 guardie con stack tornano verdi (esclusa `check_chiave_host`, che vuole un dispositivo). Nessun difetto del prodotto: fixture invecchiate («Page 1» di semina dal 19-09, scala 0..100 delle barre dal 12-09, istanze senza `--viewer-port` usate come dispositivi con utenti). `demo-items`: terza serie del bar chart ora visibile (`min: -50`).
- Collaudati dal maintainer sul TC620: emoji, notifiche Telegram con allarme tokenizzato, «Migra i testi…», sorgente Host con seriale e nome host.

**Piano in corso**: `docs/archive/2026-09-21-sessione-stabilizzazione.md` — un passo alla volta, un ramo alla volta. **Passo 2 (segreti di progetto) è dettagliato e aspetta cinque conferme del maintainer** prima del codice:
1. tutti e sette i campi + le perdite (consigliato); 2. deploy: il dispositivo tiene il suo `secrets.yaml` se lo zip non lo porta (consigliato); 3. `.gitignore` anche nei repository esistenti (consigliato);
4. `tls.key` a 0600 nello stesso passo (consigliato); 5. backup vecchi: solo avvertire (consigliato). Poi sotto-passi 2a-2h.

**Cosa resta**: Passo 2 (segreti), 3 (viewer LVGL sull'albero: pagina iniziale e richieste del navigatore), 4 (albero nella cronologia e nel salvataggio), 5 (rifiniture: catalogo Host sul remoto, barra del viewer, banner di `homeassistant-pro`, schermo pieno),
6 (collaudo TC620: temperatura Host, navigatore LVGL, boot image nel container, Q55, segreti).
**A carico del maintainer**: ruotare il token Telegram di `CasaDomotica` (comparso in chiaro nei log di una sessione); installare/collaudare il container 2.11.0 sul TC620 (riavviato `install-container.sh` per il mount del device-tree).
**Prossimo passo suggerito**: rispondere alle cinque conferme e partire da 2a (`sws-core/src/segreti.rs`).

## Riprendere da qui (precedente) — release 2.11.0 (21-09-2026)

**Versione 2.11.0** (bump nei quattro file e nei due lockfile, tag annotato). Dentro: fix del falso avviso «progetto cambiato» (`request()` rifissa la baseline del sorvegliante,
«Ricarica» chiede se ci sono pagine non salvate), **albero delle pagine** (`page_layout.page_tree`, sempre visibile in alto nel pannello sinistro) e
**navigatore di pagine** (`page_navigator`, web + LVGL, `GET /api/pages/nav`). Piano e scarti: `docs/archive/2026-09-20-albero-pagine-navigatore.md`.

**Template**: `homeassistant-pro` usa albero e navigatore (mergiato). Il container 2.11.0 lo ricostruisce e pubblica chi ha lanciato la release.

**Collaudato dal maintainer sul TC620 (21-09-2026)**: emoji via `@font-face`, notifiche Telegram con allarme tokenizzato, «Migra i testi…» su `CasaDomotica`, sorgente «host» con seriale e nome host pubblicati su `CasaDomotica`.
**Ancora da collaudare sul TC620 col container 2.11.0**: la temperatura della sorgente «host» (~60 °C) e il navigatore di pagine (web e LVGL) sul pannello vero.

**Semi ancora aperti** (vedi `docs/plans/README.md`): preset Pixsys, ripristino di fabbrica dell'immagine di boot, widget congelati, splash OS,
revisione traduzioni EN, screenshot/manuale (rimandato), Q16 decoder raster, identità-utenti, workspace, ROS2, MCP. Idee dette a voce e non fatte: voci
indentate nel navigatore verticale, menù contestuale/mappa grafica dell'albero, «Migra i testi» sulle etichette degli override.

## Riprendere da qui (precedente) — release 2.10.1 (2026-09-20)

**Versione 2.10.1**, tag annotato. Dentro: sorgente «host» (risorse di sistema come tag, con seriale/modello dal
device-tree), font emoji servito dal runtime (il Chromium del pannello Pixsys non ne ha), correzioni di «Migra i testi».

**Da collaudare sul TC620 col container 2.10.1**: (1) aggiungere la sorgente Host da Configurazione → Sorgenti e verificare
`temp` (~60 °C) e CPU; (2) rilanciare `install-container.sh` sul dispositivo già installato, altrimenti il mount del
device-tree non c'è e seriale/modello restano Bad; (3) le emoji nella pagina web senza font nell'host; (4) notifiche
Telegram con un allarme tokenizzato.

## Riprendere da qui (precedente) — release 2.10.0 (2026-09-20)

**Versione 2.10.0**: bump nei quattro file e nei due lockfile, sezione `[2.10.0]` nel `CHANGELOG.md`, tag
annotato. Il maintainer ricostruisce il container dopo il push.

**Da guardare dopo la ricostruzione, sul PLC**: (1) l'emoji 🦟 su LVGL — se resta `[]`, controllare
`/etc/sws/fonts/NotoEmoji-Regular.ttf` nel container e le righe `[font]` del log del viewer; (2) le notifiche
Telegram con un allarme tokenizzato devono arrivare tradotte; (3) «Migra i testi…» su `CasaDomotica` (i progetti
stanno ora in `~/sws_projects`; il registro `.run-editor/config/known_projects.json` è stato riallineato a mano).

## Riprendere da qui (precedente) — F6 del multilingua fatta, dialoghi a zero (2026-09-19)

Ripresa dopo un blackout: il lavoro di F6 era intero sull'albero, non committato. Verificato e chiuso.

- **Dialoghi**: tutti e 35 i `confirm/alert/prompt` cablati passano da `t()`; `DIALOGHI` è vuoto
  in `check_i18n_ui.sh` (tolleranza zero da qui). Tetti scesi: ConfigView 392→334, EditorShell
  71→70, LeftPanel 23→15, SvgCanvas 19→11.
- **`FunctionEditor` e `TrendExpanded`** chiusi per intero (scelta del maintainer, in anticipo su
  F7): namespace `functionEditor`/`trendExpanded`, tetti tolti. Restano in F7 gli altri componenti muti.
- **Difetto lasciato dal blackout**: `t` non definito in `deployToTarget` (funzione fuori dai
  componenti) → `i18n.t`. Lo ha trovato `pnpm build`, non la guardia: `tsc` va sempre lanciato.
- **Guardia**: lo scanner ora riconosce i letterali regex (prima un apice in `/[",\n]/` lo mandava
  in `IndexError`).
- Gate verde: `cargo check`, `pnpm build/lint/test` (548), `check_static.sh` 21/21. Collaudo dal
  vivo del maintainer: «mi pare ok».

**Prossimo passo del piano**: F7 (store neutro con chiavi, componenti muti rimasti: TrendCanvas,
AlarmHistory, DataTable, XyPlotCanvas, PythonEditor, PageTabs, BarraAvviso, symbols/library).

Non ancora pushato: F4, F5 e F6 su `main`, serve un «fai il push» esplicito; e va tolto
`origin/fix/lingue-marchio-auto`.

## ▶ Riprendere da qui — screenshot del manuale rigenerati (tampone), manuale rimandato (2026-09-20)

Primo dei tre semi «pronti» chiesti dal maintainer (gli altri due: indagine sulla causa di Q55, decoder raster
Q16). **Sul ramo `docs/screenshot-manuale`, non mergiato.** Gli screenshot di `docs/manual/screenshots/` sono
**rigenerati come tampone** con `./scripts/check_e2e.sh --screenshots` (il generatore c'era già; era rotto: passava l'opzione anche a
Playwright), più uno nuovo, `11_immagine_di_boot.png`, citato nel manuale 04. Tolto `scripts/capture_screenshots.ts`
(obsoleto, puntava a :5173).

**Il manuale intero — testo e schermate — è rimandato a progetto stabilizzato** (decisione del maintainer): il seme
resta in `docs/archive/2026-09-19-screenshot-del-manuale.md`, riscritto.

**Aggiunta il 20-09, dalla prova del maintainer sull'immagine di boot**: un testo a capo dava «Tainted canvases may
not be exported» (`<foreignObject>` macchia il canvas). Riprodotto in Chromium con il codice vecchio e corretto:
`rasterizza.ts` ora spezza i testi a capo in un `text` per riga (su una copia della pagina) e toglie con avviso ciò
che macchierebbe comunque il canvas. Provato in browser: il PNG con testo a capo, centrato, è giusto.

**Trovato guardando le schermate**: tutte mostravano «il progetto sul runtime è cambiato». Era un difetto vero — il
sorvegliante del progetto scambiava il «non autenticato» per «nessun progetto», e dopo il login vedeva un'impronta
comparire. Corretto (`projectWatcher.ts`, tre test), e stessa cura per «Rigenera PNG». Gate verde: `pnpm
test` 607, `check_static.sh` 22/22.

## ▶ Riprendere da qui — Q55: thread di rete per le scritture, su main (2026-09-20)

Seme `docs/archive/2026-09-18-post-bloccata-viewer-lvgl.md`. **Su `main` e pushato (`ced35dc9`).**
Sessione di plan: il difetto **non si riproduce** fuori dal viewer (nove combinazioni + un login vero in HTTP e
HTTPS, con `lvgl-sys` linkato: tutte completano). Scelta: opzione **B** — `net_worker.rs`, un thread di rete
dedicato per `put_tag`/`ack_alarm`/`apply_recipe`, in ordine, con tetto di 15 s. Gate verde: `cargo check/clippy/
fmt/test` (671, di cui 6 nuovi), `check_static.sh` 22/22. **Non provato dal vivo sul pannello.** La causa resta
inspiegata: residuo opzionale (riprodurre nel viewer vero).

## ▶ Riprendere da qui — T-72 chiuso: F1-F6 su `main`, piano archiviato (2026-09-19)

L'immagine di boot del pannello (T-72) è finita: F1-F6 su `main` e pushate, piano in
`docs/archive/2026-09-18-immagine-di-boot.md`. **Provata sul TC620 vero** (`tc620-a-p3-c6-07aff9`, come `user`),
compreso il riavvio: il maintainer ha visto l'immagine. Dispositivo ripulito.

**Il «non fatto» è diventato sette semi** in `docs/plans/` (regola del 18-09: una domanda aperta è un file di
piano, con la frase che quando comincerà servirà una sessione di plan approfondita):

| Seme | Cosa |
|---|---|
| `boot-image-collaudo-container` | verifica — il runtime nel container non è mai girato sul dispositivo; permessi container↔host |
| `preset-pixsys-catalogo` | decisione — servono i nomi dei modelli per 480×272, 1280×768, 1366×768 (aggiunto solo il TD710) |
| `screenshot-del-manuale` | pronto — gli screenshot sono anteriori a T-52 |
| `boot-image-ripristino-di-fabbrica` | decisione — `ResetBackgroundImage` dall'IDE |
| `boot-image-widget-congelati` | decisione — trend/tabelle «fotografati» sulla pagina di boot |
| `splash-os-psplash` | decisione — lo splash prima del launcher (ex Q13) |
| `traduzioni-inglesi-revisione` | verifica — ~400 voci EN mai riviste, IDE in EN mai collaudato |

Nessun piano d'esecuzione è in corso. Restano anche, dal multilingua, i timbri di Q43 e Q57 (li mette il
maintainer).

## ▶ Riprendere da qui — multilingua chiuso: F6-F9 su `main`, piano archiviato (2026-09-19)

Il maintainer ha chiesto di completare il piano e di mergiare senza aspettare la revisione delle
traduzioni inglesi («per ora l'importante è che tutte le stringhe siano su file di lingua»).
Squash-merge `f926652e` (F7-F9) dopo `ce079ddc` (F6, già pushata); ramo eliminato dopo il confronto
degli alberi; piano in `docs/archive/2026-09-18-multilingua-chiusura.md`.

- Lo store registra chiavi (`history.*`, `storeErr.*`); `ConfigView`, `EditorShell`, `LeftPanel`,
  `SvgCanvas` e ventinove file più piccoli passano da `t()`/`<Trans>`.
- `check_i18n_ui.sh`: `TETTI` vuoto, tolleranza zero su tutto `src/`.
- Gate verde: `cargo check`, `pnpm build/lint/test` (550), `check_static.sh` 21/21.

**Da fare, dichiarato dal maintainer**:
1. **Revisione accurata delle traduzioni inglesi** (~400 voci nuove, scritte da Claude in fretta;
   chiavi `cfgUi.*` generate dal testo inglese).
2. **Collaudo dal vivo dell'IDE in EN**, mai fatto: `ConfigView` e i paragrafi `<Trans>` per primi.
3. I timbri di Q43 e Q57 (li mette il maintainer).

**Limite della guardia**: euristica — non vede il testo JSX attaccato a `{espressione}` né parole
italiane sole senza accento: qualche scritta italiana può restare, e `--elenca` non la mostra.

**Non pushato**: `main` ha in locale `f926652e` e i commit meta di oggi; serve un «fai il push».

## ▶ Riprendere da qui — T-71 riverificato dal vivo, nessun codice toccato (2026-09-19)

Il maintainer ha chiesto di «finire» T-71: risultava già chiuso e archiviato il 16-09
(`docs/archive/2026-09-16-T71-selettore-caratteri.md`), quindi ho riverificato dal vivo le tre
fasi invece di riaprire un piano concluso:

- **Fase A** (protezione dei simboli dalla traduzione): `cargo test -p sws-core traduzione` — 20
  test verdi, incluso `un_emoji_del_catalogo_sopravvive_dentro_una_frase`.
- **Fase C** (selettore nell'editor): `npx vitest run tests/campoTestoTradotto.test.tsx` — 11
  test verdi, inclusi i quattro sul selettore.
- **Fase B** (font emoji su LVGL): collaudo dal vivo vero, non solo test — runtime di scarto
  (fuori dal repo, distrutto a fine verifica) con una copia del template `homeassistant-demo`
  (porta già 💧 su `ha1_int_hum`), `sws-lvgl-viewer --backend sdl2 --istantanea`. Il PPM mostra la
  goccia disegnata (profilo dei pixel per colonna coerente con un glifo, non rumore), e il log
  conferma `'.../NotoEmoji-Regular.ttf' a 17px agganciato come fallback`. DejaVu Sans non ha
  U+1F4A7: l'unica fonte di quell'inchiostro è il fallback della Fase B.

Nessun difetto trovato, nessun codice toccato — solo questa nota.

## ▶ Riprendere da qui — F5 del multilingua mergiata, configurazione del fornitore persistita (2026-09-19)

Fase F5 del piano [`docs/plans/2026-09-18-multilingua-chiusura.md`](docs/plans/2026-09-18-multilingua-chiusura.md):
fornitore/URL/chiave della traduzione ora si salvano **nell'istanza**, non nel progetto — stesso
schema già in uso per l'assistente IA (`ai/client.rs`).

- Estratto `segreti.rs` (nuovo, in `sws-web`): leggere/scrivere/cancellare un file-chiave con
  permessi 0600, la parte davvero identica fra IA e traduzione, prima duplicata. `ai/client.rs`
  ora vi delega, comportamento invariato (test preesistenti tutti verdi).
- `traduttore.rs`: `ConfigTraduzione::carica/salva` — YAML in `config_dir/traduzione.yaml`
  (solo fornitore+url, la chiave non ci finisce mai, forzata a `None` sia in scrittura che in
  lettura difensiva); `nome_file_chiave()` decide il file per fornitore (Google/LibreTranslate
  sì, MyMemory/Ia no — quest'ultima riusa la chiave dell'assistente IA); `risolvi_config()` è la
  precedenza pura **esplicito > persistito > default MyMemory**, con backfill della chiave dal
  disco quando manca. Nuovi endpoint `GET/PUT/DELETE /api/traduzione/config` (Admin, solo-IDE,
  in `system_ctrl_routes`, accanto a `/api/ai/config`), 9 test nuovi in `tests_config_persistita`.
- Editor: `ConfigView.tsx` (scheda lingue) — bottoni «Salva impostazioni fornitore» e «Cancella
  chiave», placeholder quando una chiave è già salvata; tipi e chiamate API in `types/index.ts` e
  `api/client.ts`.
- `check_i18n_ui.sh`: il tetto di `src/api/client.ts` è salito da 4 a 5 — un solo motivo, il
  percorso di rotta `"/api/traduzione/config"` ripetuto (falso positivo dello scanner, non testo
  utente), ridotto da 3 occorrenze a 1 con una costante condivisa prima di alzare il tetto.
- Collaudo dal vivo su istanza IDE di scarto (`start_editor.sh --instance 11`,
  `SWS_PROJECTS_ROOT` isolata): salvato Google + chiave, **ricaricato il browser**, tradotto senza
  ridigitare la chiave — esattamente il DoD del piano; poi «Cancella chiave» verificato.
- Gate verde: `cargo check/test/clippy/fmt --workspace`, `pnpm build/test`, `check_static.sh`.
  Squash-merge `6429cb9`, alberi `main`/ramo identici, ramo eliminato.

**Prossimo passo del piano**: F6 (dialoghi e attributi a zero — `ConfigView.tsx`, `SvgCanvas.tsx`,
`LeftPanel.tsx`, `EditorShell.tsx`, `FunctionEditor.tsx`, `TrendExpanded.tsx`), quando si vorrà.
Resta anche il piano dell'immagine di boot (sotto), da prendere **uno alla volta** con questo.

Non ancora pushato: questa sessione ha mergiato F4 (da un'altra macchina, collaudo fatto qui) e F5
(fatto qui) — serve un «fai il push» esplicito per mandarli su origin, e con loro va tolto anche
`origin/fix/lingue-marchio-auto` (già mergiato).

## ▶ Riprendere da qui — F4 del multilingua mergiata, collaudo dal vivo fatto (2026-09-18/19)

Sessione di continuazione da un'altra macchina: `fix/lingue-marchio-auto` (pushato ieri sera, **non
ancora mergiato**, F4 del piano [`docs/plans/2026-09-18-multilingua-chiusura.md`](docs/plans/2026-09-18-multilingua-chiusura.md))
era l'unico ramo aperto — «un ramo alla volta» impediva di iniziare altro prima di chiuderlo.
Mancava solo il collaudo dal vivo descritto nel piano; l'ho eseguito io su un'istanza IDE di
scarto (`start_editor.sh`, non `start_runtime.sh` — la traduzione automatica è **solo-IDE**,
`solo_ide()` risponde 404 sul runtime in modalità dispositivo, scoperto per tentativi):

- tradotto verso `de` con MyMemory: `Temperatura {value:.1f} °C` → proposta rossa «da approvare»
  (contiene un segnaposto, D4); `Pompa` → `Pumpe` col bordo tratteggiato (marchio automatico, D3);
- corretta `Pumpe` a mano → bordo tratteggiato sparito;
- salvato: `project.yaml` risultante non ha più `de` in `auto` per quella voce, esattamente il
  criterio del piano.

Squash-merge fatto (`3ad506d`), gate verde fresco su questa macchina (non solo fidandosi del
referto della sessione precedente): `cargo check/test --workspace`, `pnpm test` 548/548, `pnpm
build`, `check_static.sh` 21/21. Ramo locale e remoto (`origin/fix/lingue-marchio-auto`)
eliminati dopo aver capito che l'unica differenza fra gli alberi era la nota di STATUS.md che il
ramo portava con sé («F4 sul ramo, manca il collaudo») — ormai superata dal merge stesso, nessun
codice perso.

**Prossimo passo del piano**: F5 (configurazione del fornitore persistita nell'istanza), quando si
vorrà — vedi il piano per il disegno. Resta anche il piano dell'immagine di boot (sotto), da
prendere **uno alla volta** con questo.

**Trovato per strada, non affrontato**: `start_editor.sh --instance N` con `N≠1` scrive i log in
`logs/` alla radice del repo invece che in `.run-editor-N/logs` — non tracciato, non in
`.gitignore`. Non l'ho toccato (fuori scope), ma è un rametto da tirare la prossima volta che si
tocca quello script.

## ▶ Riprendere da qui — l'immagine di boot ha un piano d'esecuzione (2026-09-18, sera)

Sessione di plan sul seme Q13, **senza codice**. Il maintainer ha portato quattro requisiti nuovi
— l'immagine di boot è un *tipo di pagina*, più pagine ma una sola «abilitata», progetto vuoto
con una pagina di boot e una sinottica, la prima modificata definisce lo stile delle altre — e
`docs/archive/2026-09-18-immagine-di-boot.md` è stato riscritto da seme a piano: misure sul codice
(§1), design (§2), sei fasi da una sessione ciascuna (§3), verifica end-to-end (§5). Le note
D-Bus sono in Appendice A, la scheda Q13 in Appendice B.

Decisioni prese da lui in sessione: default di progetto **visibile** (non regola nascosta); palette
di boot **solo vettoriale statica**; deploy senza pagina abilitata **non tocca nulla**; PNG **al
salvataggio** con anteprima; ripiego sul **path assoluto** ammesso ma segnalato nello stato; pagine
di boot **fuori dalla striscia di tab**; pagina di boot anche nei progetti **da template**.

Tre cose misurate che valgono al di là del piano: il canvas è un solo `<svg>` ma metà della
palette è `<foreignObject>`/`<canvas>`; axum senza `DefaultBodyLimit` blocca a **2 MiB** ogni
upload (immagini e ZIP di deploy) prima del cap dichiarato di 5 MiB; nessuno ha verificato che
`user` possa scrivere sotto `/run/media` sul pannello.

**Prossimo passo**: F1 (modello e server) su un ramo `feat/…-immagine-di-boot-f1`, quando il
maintainer dà il via e assegna il numero T-xx.

## ▶ Riprendere da qui — release 2.9.0 (2026-09-18)

**Versione 2.9.0**: bump nei quattro file e nei due lockfile, sezione `[2.9.0] — 2026-09-18`
tagliata nel `CHANGELOG.md` con sedici voci, tag annotato. Prima della release, su decisione del
maintainer, **`casa-locale` è uscito dal parco template** (`6ab93078`): era l'impianto di casa
sua e l'unico template ancora fuori dalle regole R1/R3 — il debito del parco scende da 6 a **4**
eccezioni, tutte di semplicità. Una copia sta in `~/sws_projects/casa-locale`, la radice di
produzione, dove gli indirizzi `mqtt.example.invalid` vanno rimessi al broker vero.

Una cosa che sarebbe andata persa e non lo è: `casa-locale` era l'unico esempio nel parco di una
sorgente MQTT che **scrive** (`publish_topic`), ed è da lì che l'assistente IA imparava che si
può. Ora quel ruolo lo ha la presa Zigbee di `nebulizzatore-sandokan`, che si legge e si comanda
— `zigbee2mqtt/<dispositivo>/set/state` col valore nudo, che è quello che il runtime pubblica.

**Definition of done su `main`**: 19/19 guardie statiche, `cargo check`, 443 test editor,
`pnpm build`; il maintainer ha collaudato dal vivo in questi tre giorni ogni pezzo grosso della
release (multilingua, Q58 su `s7-demo`, il riflusso, T-71 a casa).

### Cosa resta aperto

1. **Il container**: `./scripts/build_container.sh` lanciato per la 2.9.0 (aarch64); la
   pubblicazione sul registry (`--push`) è una decisione del maintainer, e non è stata fatta.
2. **Le quattro eccezioni** del parco template, tutte R3: i due `demo-items` (4 pagine per 35
   widget), `homeassistant-demo` (62 oggetti), `homeassistant-pro` (la vetrina).
3. **I sette semi** in `docs/plans/README.md`, con `multilingua-residuo` e `immagine-di-boot` come
   i più maturi; identità/utenti e workspace in coda per decisione del maintainer.

## ▶ Riprendere da qui — multilingua-chiusura: F0-F3 su `main`, F4 sul ramo (2026-09-18, sera)

Il piano è [`docs/plans/2026-09-18-multilingua-chiusura.md`](docs/plans/2026-09-18-multilingua-chiusura.md):
nato la mattina da una sessione di plan col maintainer, con due misure e quattro decisioni sue
(D1 IDE it/en; D3 MyMemory default col marchio visibile; D4 le voci con segnaposto o simbolo sono
proposte da approvare; D5 lingua delle notifiche **per canale**). Chiuso qui per la giornata su
richiesta del maintainer; si riprende da casa.

### Su `main` (pushato)

| commit | fase | cosa |
|---|---|---|
| `c3b95ad8` | **F1** | `check_i18n_ui.sh`, 20ª guardia: **627 stringhe italiane fuori da `t()`** in 36 file (il doppio della stima: guarda anche il testo JSX), 35 dialoghi letterali. Tetti per file che scendono e basta; `--elenca`, `--autotest` |
| `ebf49103` | **F2** | notifiche: l'oggetto email portava il token grezzo, «ALLARME ATTIVO» era cablato, la scheda **cancellava `notify_lang` a ogni salvataggio**; lingua per canale con `lingua_per()` in un punto solo, tre `select` |
| `e5b79aed` | F2b | **il messaggio d'allarme scritto dall'IDE non diventava mai una voce in tabella** (era un `<input>` nudo: la promessa «compresi gli allarmi» valeva solo per i template); il progetto vuoto nasceva con `languages.default: ''`, ora nasce con la lingua dell'IDE |
| `b05b37e8` | F2c | D4: «Allarme di prova con 🎨 e testo» → «… 🎨 E Testo»: ogni voce con segnaposto o simbolo è una proposta (`va_approvata`); la scheda Variabili distingue la riga dei filtri |
| `d894e2a0` | **F3** | il testo di sistema è una tabella sola (`tests/fixtures/testi-sistema.json`, 16 voci × 5 lingue), `sws_core::testi_sistema` per pannello **e** notifiche, `testiSistema.ts` per il web che ora segue la lingua dei **contenuti**; 21ª guardia `check_testi_sistema.sh`. Con F3 la riga vuota in Variabili (il `useEffect` era vinto dalla sincronizzazione: ora sta nello stato) |

### Sul ramo `fix/lingue-marchio-auto` (pushato, NON mergiato) — **F4**

Il marchio «tradotta dalla macchina» si vede (bordo tratteggiato + «⚙ N automatiche da
rileggere») e una correzione a mano lo toglie (`marcaComeUmana`, nove test); chiave anche per
LibreTranslate; dropdown e titoli dal catalogo. 548 test editor, build, 21/21 guardie. **Manca il
collaudo dal vivo del maintainer**: tradurre verso `de`, vedere il tratteggio, correggere una
cella → tratteggio via, «ritraduci» non la tocca. Poi squash-merge e `-D`.

### Un falso positivo della guardia, da correggere in F6

`ConfigView.tsx` misura **392** dopo F4, uno in più di prima, nonostante una decina di stringhe
siano passate a `t()`. I candidati nuovi sono **frammenti di codice**: un apostrofo in un testo
JSX («l'autore») apre una falsa stringa nello scanner di `check_i18n_ui.sh`, che legge storto
fino a fine riga. Il tetto a 392 è quello misurato — dichiarato qui perché non nasconda che il
metodo ha un buco: la correzione è nella guardia (riconoscere il testo JSX prima dei letterali, o
non aprire stringhe con `'` fuori da un contesto JS), non nel numero.

### Cosa resta del piano

**F5** configurazione del fornitore persistita nell'istanza (`traduzione.yaml` + chiavi 0600,
`GET/PUT/DELETE /api/traduzione/config` solo-IDE) · **F6** dialoghi a zero + attributi (26+31) ·
**F7** store neutro e dieci componenti senza `useTranslation` · **F8a/b** `ConfigView.tsx` per
schede · **F9** gli ultimi tre file, `TETTI` vuoto. In coda i semi identità/utenti e workspace.

## ▶ Riprendere da qui — le domande aperte sono diventate semi di piano (2026-09-18)

Decisione del maintainer, con una regola nuova in `CLAUDE.md` che cambia il modo di lavorare:
**una domanda aperta non diventa più una scheda in `docs/OPEN_QUESTIONS.md`, diventa un file di
piano sintetico** in `docs/plans/` — l'idea, le misure di quel momento, e la frase che quando quel
lavoro comincerà servirà una sessione di plan approfondita. Il file delle domande è **congelato**:
tiene i numeri già assegnati e un rimando per scheda, e `check_documenti.sh` continua a fare i
conti. Non nascono più Q-numeri.

Le quattordici schede vive sono state ricondotte a **sette semi**, spostando il testo parola per
parola (con uno script, non riscrivendo: il travaso a mano è il modo di perdere una riga senza
accorgersene):

| Seme | Da | Stato |
|---|---|---|
| `identita-utenti-istanze` | Q44 + Q54 + Q56 | **in coda** — il lavoro più corposo, dopo tutto il resto |
| `workspace-dei-progetti` | Q60 | **in coda** con il precedente |
| `multilingua-residuo` | Q43 + Q57 | due scelte di prodotto rimaste scoperte |
| `post-bloccata-viewer-lvgl` | Q55 | l'unico difetto vero fra le schede |
| `immagine-di-boot` | Q13 | con l'idea nuova: pagina statica → PNG, e D-Bus al deploy |
| `ros2-robot-come-sorgente` | Q23 | più avanti |
| `mcp-editing-con-ia` | Q26 | più avanti |

**Q58** e **Q59**, le uniche due rimaste con testo proprio, sono state **timbrate e archiviate** in
`docs/history/OPEN_QUESTIONS-chiuse.md` con l'ok esplicito del maintainer (18-09, passo per passo:
verifica sul codice, poi spostamento). Il file vivo è sceso da 301 a 152 righe, tutte rimandi:
12 schede da tre righe più le due tabelle. Q16 e Q53 erano già rimandi.

Il seme dell'immagine di boot merita una riga: contiene le **note D-Bus del maintainer** sul
launcher Pixsys, con la trappola di `PathBuf::push` che fa funzionare un path assoluto per il
motivo sbagliato. Sono la parte da leggere prima di scrivere lo script di deploy.

Aggiornate le skill `riprendi` e `finalizza-giornata`, che mandavano ancora le domande nuove al
file congelato.

## ▶ Riprendere da qui — `docs/plans/` è vuoto: non resta nessun piano di lavoro (2026-09-18)

Chiusi gli ultimi due piani vivi, su decisione del maintainer. In `docs/plans/` resta **solo** la
scheda-piano di Q16, che lui ha chiesto di tenere in sospeso: il decoder raster per `image` su
LVGL si costruisce se emerge un bisogno reale, non prima.

### `start_editor.sh` è la corsa di produzione (`d3d84e89`)

Punto 1 del piano workspace, e nasce da un'osservazione sua: creando un progetto l'IDE proponeva
`/home/ut1/sws/.run-editor/projects`, dentro il checkout. La decisione di tenere i progetti fuori
dal repo c'era dal 09-09 — il default del binario è `~/sws_projects` — ma questo script la
scavalcava, quindi su questa macchina non entrava mai in gioco. «L'ho sempre inteso come run di
produzione, come fossi il cliente.»

Ora lo script **non calcola la radice**: passa `--projects-root` *solo* se `SWS_PROJECTS_ROOT` è
impostata, altrimenti non lo passa affatto e decide il runtime. La radice ha un posto solo da cui
venire invece di due che possono divergere. Il banner stampa la radice **e da dove viene**, perché
un percorso implicito era metà del problema. `start_editor_develop.sh` fa la corsa di sviluppo con
una variabile e un `exec` — non una copia, che in un mese diverge.

`start_runtime.sh` **non** è stato toccato: simula un dispositivo, dove la radice la decide chi
installa, ed è una decisione a sé.

### I due piani chiusi

- **workspace-cartella-progetti** → archiviato. Parte 1 fatta (sopra); la parte 2 è diventata
  **Q60**, perché il maintainer ha detto che «la gestione dei workspace merita un plan dedicato
  per strutturarla a dovere». La scheda porta con sé le misure già fatte, che sono la parte utile:
  `ProjectRegistry` è metà del meccanismo già costruita ma un livello sotto (tiene i *progetti*,
  non le radici), e c'è una contraddizione da sciogliere — quel file dichiara di coprire progetti
  «esterni», ma da **Q46** non è più possibile crearli. Deciso già: alla prima apertura la scelta
  è **proposta e non bloccante**, e vale solo per l'IDE.
- **casamauro-arricchimento-demo** → archiviato come **superato**. La premessa non è più vera:
  CasaMauro non esiste più su questa macchina (verificato — `.run-editor/projects/` contiene solo
  `.ambiente`, `known_projects.json` è vuoto, niente sul disco), e le feature F2-F6 che il piano
  voleva far esercitare le esercitano ormai i template del parco, rivisti tutti fra il 14 e il 17.

### Cosa resta aperto

1. **14 domande** in `docs/OPEN_QUESTIONS.md`, fra cui le due nuove: **Q59** (la prima metà
   risolta oggi) e **Q60** (i workspace, da cui nascerà il piano dedicato).
3. **Le sei eccezioni** alle regole del parco template.
4. **La release 2.9.0**, quando si vorrà.

## ▶ Riprendere da qui — casa e ufficio riconciliati: Q58 chiusa, Q59 e il seme workspace (2026-09-18)

Due sessioni in parallelo sullo stesso `main`, e questa volta si sono incontrate senza perdite.
L'ufficio aveva tre commit non pushati, casa ne aveva cinque su `origin`: **rebase dei tre sopra
i cinque**, due conflitti, entrambi di sola documentazione.

### Cosa veniva dall'ufficio (17-09, pushato il 18)

| commit | cosa |
|---|---|
| `6887afe7` | `feat(Q58)` — un progetto nato da un template non si collega prima che qualcuno guardi dove |
| `c5f00288` | `docs(Q59)` — la cartella dei progetti: il default c'è, ma gli script lo scavalcano |
| `405568d8` | `docs(piano)` — il seme su workspace e cartella progetti |

**Q58** è realizzata e **collaudata dal vivo dal maintainer** su un progetto creato da `s7-demo`:
il flag `Project::sorgenti_da_rivedere`, acceso dalla creazione da template e spento dal
salvataggio della scheda Sorgenti, impedisce al runtime di collegarsi a indirizzi che nessuno ha
ancora guardato. Per progetto e non per sorgente — la scelta e il perché stanno nella scheda.
**Resta solo il timbro** del campo `Decided`, che non tocco io (regola 3).

**Q59** è nata da un'osservazione del maintainer — l'IDE gli proponeva
`/home/ut1/sws/.run-editor/projects`, dentro il checkout — e si è allargata quando ha chiarito
che `start_editor.sh` l'ha sempre inteso come **run di produzione**. Il seme del piano è in
`docs/archive/2026-09-17-workspace-cartella-progetti.md`.

### I due conflitti, e come sono stati sciolti

- **`CHANGELOG.md`**: tre voci nuove nella stessa sezione, nessuna in contrasto. Restano tutte e
  tre, quelle di casa per prime perché erano già su `origin`.
- **`docs/plans/README.md`**: casa ha archiviato il piano F7 (riga tolta), l'ufficio aveva
  aggiunto la riga del piano workspace **sopra** quella di F7. Risolto tenendo la riga nuova e
  non facendo tornare quella archiviata — un merge testuale ingenuo l'avrebbe resuscitata.

### Un incrocio fra le due sessioni che vale la pena notare

Il `fix(homeassistant)` di casa dice che il difetto «diventa visibile su **ogni** apertura di
`homeassistant-demo`/`-pro` da template, proprio perché R5 ha appena reso gli indirizzi
placeholder non raggiungibili». È vero, ed è anche il motivo per cui Q58 e quel fix si completano:
con Q58 le sorgenti di un progetto appena creato **non partono affatto**, quindi il caso non si
presenta finché l'utente non conferma; ma appena conferma con un indirizzo ancora sbagliato,
torna — e lì il fix di casa è quello che gli evita di leggere `false` su un tag `float`.

### Cosa resta aperto

1. **Le sei eccezioni** alle regole del parco template (`check_templates.sh` le conta a ogni giro).
2. ~~Il timbro di Q58~~ — **fatto il 18-09**, archiviata con Q59. Restano le decisioni del seme workspace.
3. **La release 2.9.0**: `[Unreleased]` ha T-71, la guardia sulle release, le regole del parco,
   F7 parte B, i difetti del 17 e del 18, e Q58.

## ▶ Riprendere da qui — F7 chiuso, collaudo del riflusso fatto, due difetti trovati e corretti (2026-09-17/18)

Sessione di continuazione: chiuso il piano F7 residui minori (entrambe le parti — vedi
`docs/archive/2026-09-12-f7-residui-minori.md`), poi fatto il collaudo a schermo del riflusso
1280×800 che la sessione precedente aveva lasciato aperto (punto 1 sotto). Due difetti reali
trovati, nessuno dei due era quello ipotizzato ("bande laterali vuote" su `homeassistant-pro`):

- **`fix(homeassistant-pro)` (`20a8b628`)** — nel riquadro PERIMETRO & MOVIMENTO della pagina
  Sicurezza & Ctrl, tre etichette ("Veicolo", "Piazzale", "Mauro a casa") stavano quasi alla
  stessa coordinata Y di "Persona esterna", illeggibili una sopra l'altra — copia-incolla senza
  incrementare Y. Riscalate, riquadro allargato (181→275px).
- **`fix(homeassistant)` (`97ae585`)** — qualunque tag alimentato da una sorgente `homeassistant`
  irraggiungibile mostrava `false` invece di un valore del proprio tipo (`sole.elevazione`,
  `float`, leggeva `{"value":false}`). Il plugin scriveva sempre `TagValue::Bool(false)` sul
  bail-out, sovrascrivendo il default corretto già seminato da `populate_tags`. `sws-plugin-mqtt`
  era già stato corretto il 16-09 con lo stesso identico problema (vedi il commento di
  `marca_qualita` in `sws-core::tag`) — quel giro non aveva incluso `homeassistant`. Ora usa
  `marca_qualita` anche qui. Diventa visibile su **ogni** apertura di `homeassistant-demo`/`-pro`
  da template, proprio perché R5 ha appena reso gli indirizzi placeholder non raggiungibili per
  definizione — non un difetto raro.

Entrambi verificati dal vivo su runtime di scarto, gate verde. Un'osservazione non affrontata:
`cargo fmt --all -- --check` è rosso su `sws-lvgl-viewer/src/lvgl_render.rs` (drift preesistente,
non nei file toccati da nessuno dei due fix di oggi — probabilmente sfuggito all'ultimo giro di
formattazione della sessione precedente). Non l'ho toccato per non mescolare un ramo con l'altro.

> **Risolto dalla riconciliazione del 18-09**: quel drift era nel lavoro dell'ufficio non ancora
> pushato (il `format_value` riscritto), e il `cargo fmt --all` di quel ramo l'ha sistemato.
> Dopo il rebase `cargo fmt --all -- --check` è verde. Era un sintomo della divergenza, non un
> debito.

## ▶ Riprendere da qui — le regole del parco template, e il parco che le rispetta (2026-09-17)

Quattro squash merge su `main`, i due rami (`feat/regole-template` e l'annidato
`fix/modifica-testo-tradotto`) eliminati dopo il confronto degli alberi:

| commit | cosa |
|---|---|
| `c3aed814` | `feat(template)` — le cinque regole diventano guardie, e il Passo 5 le applica ai sei template fermi al 28-08 |
| `6864d632` | `fix(formato)` — il numero perdeva la sua unità, in due modi diversi |
| `285fc849` | `feat(template)` — R2 e R5 a zero: ogni template completo in tre lingue |
| `3b959745` | `fix(i18n)` — modificare un testo tradotto coniava una chiave nuova e vuota |

**Le regole** stanno in `examples/templates/README.md`, il referto della discussione (misure,
alternative scartate, le quattro decisioni del maintainer) in
[`docs/archive/2026-09-17-regole-dei-template.md`](docs/archive/2026-09-17-regole-dei-template.md).
Sono verificate da `check_templates.sh`, dentro `check_static.sh`.

**Il debito dichiarato del parco è passato da 30 eccezioni a 6**, tutte di forma:

| Template | Regola | Perché |
|---|---|---|
| `casa-locale` | R1, R3 | 800×680, 5 pagine, 94 oggetti nella più piena — riflusso e sfoltimento si fanno dal **suo** piano (`2026-09-12-casamauro-arricchimento-demo.md`), non di straforo |
| `demo-items-web` / `-lvgl` | R3 | 4 pagine, perché i tipi di widget sono 35 |
| `homeassistant-demo` | R3 | 62 oggetti nella panoramica, due sopra il tetto |
| `homeassistant-pro` | R3 | la vetrina del «cosa si può fare» — eccezione decisa dal maintainer |

**R2 e R5 sono a zero.** Ogni testo visibile di ogni template passa dalla tabella lingue, ogni
template dichiara `it/en/es` con le tre colonne piene (~660 voci, scritte a mano), e nessuno porta
l'indirizzo o le credenziali di una rete vera.

### Cosa resta aperto

1. ~~**Il collaudo a schermo del riflusso.**~~ — **fatto il 17/18-09-2026**, vedi la voce più
   recente in cima al file: due difetti trovati e corretti, nessuno era la voce "bande laterali
   vuote" ipotizzata qui.
2. **Le sei eccezioni**, sopra.
3. **La release 2.9.0**, quando si vorrà: `[Unreleased]` ha già dentro T-71, la guardia sulle
   release, le regole del parco, i tre difetti di ieri e i due di oggi.
4. ~~**`2.7.3` non è mai stata taggata**~~ — **fatto**, vedi `chore: la 2.7.3 ha il suo tag`
   (`e2474b1b`).

### Una cosa imparata, che vale più della sessione

La 2.8.0 aveva incontrato metà del difetto di formattazione e l'aveva chiuso dalla parte
sbagliata, scrivendolo a chiare lettere nel CHANGELOG: «*Nessuna modifica al motore di
formattazione: il difetto era nel contenuto dei template, non nel codice*». Era nel codice, in
**tutti e due** i motori, e sistemare i tre template l'aveva soltanto nascosto — fino a che una
regola non ha costretto a guardare tutti i template insieme. Le regole servono anche a questo:
non a fare ordine, ma a far emergere ciò che un caso singolo lascia passare.

## ▶ Riprendere da qui — T-71 chiuso: emoji vere su LVGL + selettore nell'editor (2026-09-16)

Piano `docs/plans/2026-09-16-T71-selettore-caratteri.md` concluso e archiviato. Tre fasi, un
ramo alla volta:

- **Fase B — font emoji su LVGL** (`c8a53a01`): `lv_font_t.fallback` (risolto ricorsivamente da
  LVGL) aggancia Noto Emoji monocromo/outline a DejaVu — non serve un font unico. Font
  vendorizzato in `sws-runtime/crates/sws-lvgl-viewer/assets/fonts/` (licenza OFL, ~2 MB, non le
  "decine di MB" temute — quella stima era per la variante a colori, che qui non renderebbe
  comunque: LVGL/FreeType disegna contorni). Imbarcato nel container via `build_container.sh` +
  `Containerfile.aarch64`. Verificato dal vivo via `sws-lvgl-viewer --istantanea` su runtime di
  scarto: 🏠 🔐 🔧 💡 disegnati in fallback su DejaVu.
- **Fase A — protezione dalla traduzione automatica** (`75dc22aa`): `sws-core::traduzione`
  estesa a trattare un carattere `Emoji=YES` (via `unicode-properties`, nuova dipendenza) come
  un `Pezzo::Segnaposto`, stesso meccanismo già in uso per i segnaposto di formato. Cifre ASCII e
  `#`/`*` escluse di proposito (sono `Emoji=YES` solo per le sequenze keycap).
- **Fase C — selettore nell'editor** (`3d31756`): catalogo curato a 5 categorie
  (`sws-editor/src/i18n/catalogoCaratteri.ts` — energia/allarmi/stati/misure/altro, tutti
  garantiti dalla Fase B), `CharacterPickerModal` sullo schema di `SymbolGallery`/
  `SymbolPickerModal`, bottone su `CampoTestoTradotto` che inserisce alla posizione del cursore.
  Verificato dal vivo: 🔐Testo🏠 inserito correttamente sia in testa sia in coda.

Gate verde a ogni fase: `cargo check/test/clippy/fmt --workspace`, `pnpm test` 414/414, `tsc`,
`lint`, `pnpm build`, `check_static.sh` 18/18.

## ▶ Riprendere da qui — release 2.8.0: multilingua su `main`, tag e container fatti (2026-09-16)

**Quattro squash merge su `main`**, in quest'ordine, e i due rami (`feat/multilingua` e il suo
annidato `fix/ide-non-comanda-impianto`) sono stati eliminati dopo aver verificato che
`main^{tree}` coincidesse con l'albero del ramo:

| commit | cosa |
|---|---|
| `1c8eda07` | `feat(i18n)` — il multilingua di progetto, otto fasi del piano del 15-09 |
| `413fb8eb` | `fix(ide)` — l'IDE apriva un progetto e governava l'impianto |
| `26e5686b` | `fix(allarmi)` — il runtime inventava uno zero e poi ci credeva |
| `48d01aee` | `feat(editor)` — 16:10 fra i rapporti standard, e i segnaposti che non si perdono |

Erano tre nel piano concordato; sono quattro perché 16:10 e l'ultima correzione della traduzione
sono nati **dopo** i due fix, e riordinarli avrebbe prodotto commit intermedi che non
compilavano. Ogni commit è un pezzo coerente della sequenza del ramo, e l'albero finale è
identico.

**Versione portata a 2.8.0** (`sws-runtime/Cargo.toml`, i due crate con Cargo.toml proprio,
`sws-editor/package.json`, i due lockfile) e sezione `[2.8.0]` tagliata nel `CHANGELOG.md`.
Minor e non patch: il multilingua è una funzionalità nuova, non una correzione.

**Definition of done soddisfatta su `main`**: `cargo clippy --workspace -D warnings` verde,
26 suite Rust verdi, `pnpm test` 406 verdi, `pnpm build` verde, `./scripts/check_static.sh`
18/18 — e il maintainer ha confermato dal vivo che la traduzione multilingua funziona («ora
funziona», 16-09).

Tag annotato **`2.8.0`** creato e pushato con `main` (skill `finalizza-giornata`).

### Cosa manca per chiudere la release

1. **Il container aarch64 è costruito**: `dist/sws-runtime-2.8.0-aarch64-image.tar.gz`, 142 MB,
   immagine `sws-runtime:2.8.0-arm64`. **La pubblicazione sul registry (`--push` verso
   `ghcr.io/soligolab/sws-runtime`) NON è stata fatta**: tocca i dispositivi che si aggiornano da
   lì, ed è una decisione del maintainer. Manca anche l'immagine x86_64
   (`build_containers_all.sh` le fa entrambe).

   *Attenzione al contenuto*: l'archivio è stato costruito da `0b4426dd`, cioè **prima** che
   arrivasse T-71 (le emoji su LVGL e il selettore). Se serve un container con dentro anche
   quello, va rifatto.
2. **`2.7.3` non è mai stato taggato**: la sezione esiste nel `CHANGELOG.md` dal 12-09 e la
   versione era in `Cargo.toml`, ma i tag si fermano a `2.7.2`. Non l'ho aggiunto
   retroattivamente: va deciso se recuperarlo o lasciarlo come release solo di changelog.
3. **`origin/feat/multilingua` è ancora vivo sul remoto.** Non porta niente che non sia in `main`
   — verificato per contenuto e per patch-id — ma va cancellato, e non l'ho fatto da solo.

### Lavoro dichiarato e non iniziato

- **Le regole dei template**, che il maintainer vuole definire *prima* di implementare: 16:10 a
  1280×800 (ora è il default dell'IDE, quindi la regola è già applicabile), almeno tre lingue
  (it/en/es), template semplici, un tipo di risorsa + casi d'uso realistici. A queste ne ho
  proposta una quinta, che nasce da un difetto vero visto in questa sessione: **un template non
  deve portare indirizzi o credenziali di un impianto reale** — `nebulizzatore-sandokan` porta
  `192.168.1.6`, e aprire un progetto da quel template ha riempito il log di 1950 righe di
  «connection refused». È l'unica delle cinque che riguarda la sicurezza e non la forma, quindi è
  registrata come **Q58** in `docs/OPEN_QUESTIONS.md` e non solo qui.
- **Passo 5 della revisione template** (i sei template fermi al 28-08).

*(T-71, il selettore di caratteri speciali, era in questo elenco: il maintainer l'ha chiuso la
notte fra il 16 e il 17 lavorando da casa — vedi la scheda in cima.)*

## ▶ Riprendere da qui — skill finalizza-giornata, sessione chiusa e pushata (2026-09-16)

Aggiunta `.claude/skills/finalizza-giornata/SKILL.md` (`f136fbe`): chiude la giornata dove
`/riprendi` la lascia aperta — verifica niente rami aperti e niente lavoro a metà, *definition
of done* completa, riepilogo in `STATUS.md`, `CHANGELOG.md`, commit dei meta file e **push**.
L'invocazione stessa vale come l'istruzione esplicita richiesta dalla regola 1 di `CLAUDE.md`
per il push di quella sessione — non è un'abitudine automatica, la prossima sessione richiede
una nuova invocazione.

Con questa skill è stata chiusa la sessione odierna: tutto il lavoro sotto (revisione template,
Passi 1-3, e prima ancora T-56 collaudato/archiviato) era già mergiato su `main` ma non
pushato — ora è su `origin/main`.

**Il lavoro sostanziale da riprendere resta quello descritto sotto**: Passo 5 della revisione
template (i sei template fermi al 28-08), non ancora iniziato — il maintainer non ha ancora dato
il via libera a proseguire.

## ▶ Riprendere da qui — revisione template, Passi 1-3 fatti (2026-09-16)

Ripreso il piano `docs/archive/2026-09-14-revisione-template.md`. Fatti i primi tre passi,
ognuno collaudato dal vivo e mergiato separatamente:

**Passo 1 — verità dei documenti di licenza** (`3b08bc5`): `casa-locale/CREDITS.md`
riscritto (7 degli 8 SVG elencati non esistevano più, diventati builtin con Q40); rimosso
`solar-power-variant.svg`, orfano non referenziato. Il maintainer ha confermato che i sette
ridisegni builtin non sono opere derivate — l'attribuzione MDI non serve più, scritto in
`ATTRIBUTION.md`.

**Passo 2 — un ruolo dichiarato per ognuno** (`701b59f`): README.md per cartella (scelta del
maintainer sul meccanismo, non un campo `meta:`) su tutti e undici i template — quattro ruoli
(inventario, banco di prova di protocollo, banco di prova di una feature — quarto ruolo non
previsto dal piano, per `grid-playground` — applicazione realistica), ognuno col proprio
metro di giudizio.

**Passo 3 — le funzioni senza vetrina**, tutte e quattro:
- `recipes:` (`c252b5f`) — due ricette nei gemelli demo-items, `recipe_panel` non è più vuoto.
- `min_role` (`4a9627a`) — homeassistant-demo, luce esterna a Supervisor+.
- waypoint (`643166f`) — nebulizzatore-sandokan, pompa→serbatoio con flusso animato.
- `target:` (`153f1b6`) — esplicito su demo-items-web e nebulizzatore-sandokan (entrambi
  `web`, nessun cambio di comportamento — LVGL non collaudato dal vivo di recente, non
  passato a nessun template reale).

**Trovati e corretti per strada**, applicando il metro di ogni ruolo:
- `enip-demo`/`s7-demo` promettevano "write-back" senza un controllo scrivibile in pagina —
  aggiunto (setpoint + checkbox). `sparkplug-demo` aveva lo stesso gap senza la promessa
  esplicita, corretto per coerenza.
- `opcua-demo`: una tabella di 24 `text` posizionati a mano sostituita da un solo widget
  `table`.
- Difetto di formattazione pre-esistente: `format: "testo {value} testo"` senza specifica
  decimale (`{value:.Nf}`) perde il testo attorno e mostra solo il numero grezzo — capitava in
  nebulizzatore-sandokan (5 readout), grid-playground e opcua-demo (1 ciascuno), corretti
  tutti e tre.
- Su indicazione del maintainer, `nebulizzatore-sandokan` è stato ridisegnato da 900×920
  (verticale) a 1280×600 (i pannelli target sono landscape a quella risoluzione) — i tre
  trend impilati sono ora affiancati.

Gate verde a ogni passo: `cargo check/test`, `pnpm build/test`, `check_static.sh` 17/17
(incluso `check_templates.sh`/`check_demo_templates.sh`), collaudo dal vivo via Playwright su
runtime di scarto per ogni modifica visibile.

**Resta il Passo 5**: i sei template fermi al 28-08 (`enip`/`s7`/`sparkplug`/`opcua-demo`, i
due `homeassistant`) — guardarli uno per uno col metro del passo 2 e decidere per ognuno:
aggiornare, lasciare com'è dichiarando perché, o togliere.

## ▶ Riprendere da qui — T-56 collaudato a fondo e archiviato (2026-09-15)

Ripreso il piano T-56 (i due pannelli dell'editor) per il collaudo a fondo che mancava.
Automatico verde (`pnpm test` 39 file/362 test, `tsc`, `lint`, `build`, `check_static.sh`
17/17). A mano: un giro guidato via Playwright su un IDE di scarto (istanza 2, porta 8462,
terminata a fine collaudo) — sei viste a sinistra con persistenza al **ricaricamento reale**
della pagina (non solo smontaggio/rimontaggio come nel test unitario), sezioni canoniche
verificate su `rect`/`text`/`trend`/`grid`/`symbol`, selezione multipla e multi-tipo con gli
stessi nomi di sezione, tema chiaro/scuro verificato **a livello di pixel** (screenshot da
soli ingannevoli: il canvas del progetto è scuro di suo e domina l'area, la chrome
dell'editor passa davvero da bianco a blu-grigio scuro), larghezza pannelli regolabile e
ricordata dopo un reload vero. Nessun difetto trovato. Piano spostato in `docs/archive/`.
## ▶ Fatto — T-71: un selettore di caratteri speciali per i campi di testo (2026-09-15, chiuso il 16-09)

**Richiesta del maintainer**, mentre collaudava il multilingua: nelle stringhe compaiono spesso
caratteri come 🏠 ☀ ⚡ 🔐, e un utente inesperto deve poterli mettere **senza importare
un'immagine**. Serve un selettore agganciato ai campi di testo.

### Il fatto che decide la forma della funzione, misurato il 15-09-2026

Il pannello LVGL disegna con **DejaVu Sans** (`lvgl_font.rs:37-42`). Leggendo la sua tabella dei
caratteri, dei quattro esempi del maintainer:

| Carattere | Codice | Sul pannello |
|---|---|---|
| ☀ sole | `U+2600` | **si vede** |
| ⚡ fulmine | `U+26A1` | **si vede** |
| 🏠 casa | `U+1F3E0` | **non si vede** |
| 🔐 lucchetto | `U+1F510` | **non si vede** |

Il confine non è «emoji sì / emoji no»: è il **Piano Multilingue di Base**. I simboli dei blocchi
`U+2600`–`U+27BF` (☀ ⚠ ⚙ → ■ …) ci sono; le emoji vere, da `U+1F300` in su, no. E
**LVGL senza glifo non disegna niente** — non un quadratino, non un punto interrogativo: il vuoto,
più un avviso a ogni ridisegno (Q24).

Quindi un selettore ingenuo sarebbe una **trappola**: il progettista sceglie la casetta, la vede
benissimo nell'IDE — il browser usa i font di sistema, che le emoji ce l'hanno — e sul pannello
in campo non compare niente. È la stessa forma di difetto che questa settimana è passata sette
volte: si vede solo davanti al cliente.

### Cosa deve fare il selettore, di conseguenza

1. **Offrire per primi i caratteri che il pannello sa disegnare**, raggruppati per uso (stati,
   allarmi, energia, frecce, misure) invece che per blocco Unicode, che a un utente inesperto non
   dice niente.
2. **Dire a colpo d'occhio quali NON arriveranno sul pannello**, e perché — non nasconderli: su
   un progetto `target: web` funzionano, ed è metà dei progetti.
3. Attaccarsi **a tutti i campi di testo**, che dalla Fase 3 passano già da un imbuto solo
   (`textInput` in `EditorShell.tsx` → `CampoTestoTradotto`): il punto d'innesto esiste già.
4. Tenere conto che dalla Fase 3 quel testo finisce **nella tabella lingue**: un carattere scelto
   lì diventa parte del valore tradotto, e la traduzione automatica non deve mangiarselo — lo
   stesso problema dei segnaposti di formato, già risolto in `sws_core::traduzione`.

### Misurato il 16-09-2026, chiudendo la Fase 7 del multilingua

I template contengono **18 emoji distinte** che il pannello **non disegna**:
🌀 🌙 🌡 🍳 🎨 🏠 💡 💧 📈 🔋 🔌 🔍 🔐 🔒 🗂 🤖 🦟 🪟. Non è un'ipotesi sul futuro
selettore: è ciò che i template mostrano **oggi** su un vetro LVGL — cioè niente,
in quei punti. Sul browser si vedono tutte, ed è per questo che non se n'è mai
accorto nessuno.

### La domanda da fare al maintainer prima di scrivere codice

Se le emoji vere servono davvero sul **pannello**, non basta un selettore: serve un secondo font
sul dispositivo (Noto Emoji o simile, decine di MB) e bisogna verificare il limite
`lv_freetype_init(8, 8, …)` sulle facce aperte. È un lavoro a sé, e va deciso prima — non
scoperto a selettore fatto.

## ▶ Riprendere da qui — multilingua di progetto, fasi 0-4 su ramo (2026-09-15)

⚠️ **Il lavoro NON è su `main`.** Sta sul ramo **`feat/multilingua`**, 12 commit, pushato su
origin. A casa: `git fetch && git checkout feat/multilingua` **prima** di qualunque cosa, o
`/riprendi` guarderà un `main` che non contiene niente di tutto questo.

Piano: `docs/archive/2026-09-15-multilingua-di-progetto.md`, otto fasi. **Fatte la 0, 1, 2, 3 e 4.**

### Perché questo lavoro è nato

Richiesta del maintainer: il testo digitato deve diventare da solo una voce della tabella lingue,
con proposta di riuso, traduzione automatica e bandiere — e deve coprire **anche allarmi, Telegram
e script**. La premessa andava corretta: la tabella lingue **esisteva già** (T-40). Il lavoro non
era costruirla, era **chiudere i buchi**, e i buchi erano molti più di quanti il piano prevedesse.

### Le divergenze trovate, tutte reali e misurate

Sette difetti, nessuno ipotizzato. Sei riguardavano lo **stesso progetto disegnato da due motori
che non si erano mai confrontati**:

1. Una chiave senza traduzioni mostrava sul web **il nome nudo della chiave** come testo vero.
2. `{{a b}}` era prosa sul web e un token vero su LVGL.
3. Il pannello traduceva **6 campi su 16**, e il commento del codice negava che li disegnasse —
   falso per sette di essi.
4. I token dentro **griglie e faceplate** non si risolvevano affatto sul web (su LVGL sì).
5. Gli **allarmi** erano tradotti sul web e grezzi sul pannello; lo **storico** grezzo su entrambi.
6. **Telegram ed email** mandavano il token grezzo, dentro un template con le etichette cablate in
   italiano.
7. `TagDef.unit` non si sarebbe mai risolta: la localizzazione girava **prima** di
   `applyTagDefaults`.

### Cosa c'è ora

- **Una sola tabella di casi** (`tests/fixtures/risoluzione-token.json`) letta da **tre**
  risolutori: web, viewer LVGL e `sws-core` (quest'ultimo nuovo, per le notifiche).
- **`scripts/check_i18n_parita.sh`** (18ª guardia statica): confronta gli insiemi di campi
  tradotti dai due motori estraendoli **dal codice**, conta il debito dichiarato, e verifica che il
  contesto React della lingua sia **montato davvero** — lezione di `GruppoAttivo`, 11-09.
- **Fase 3**: digiti «Avvio pompa», nel progetto va `{{t0001}}`. Si scrive alla conferma e non a
  ogni tasto; il riuso si **propone** dicendo quante volte la chiave è già usata; `prossimaChiave`
  non riempie i buchi lasciati dalle righe cancellate.
- **Fase 4**: quattro fornitori dietro un'astrazione — MyMemory (**senza chiave**, il default),
  LibreTranslate (ospitabile in casa), Google, e l'assistente IA già configurato. I segnaposti di
  formato escono dal testo e rientrano identici; se il fornitore ne perde uno la riga si
  **scarta**. Una traduzione **umana** non si sovrascrive mai (`LangEntry.auto`). Endpoint
  **solo-IDE**, 404 altrove.
- Selettore della lingua di anteprima **nella barra dell'editor**: serviva alla rilettura umana, e
  prima stava sepolto in un'altra scheda.

### Il collaudo dal vivo del maintainer ha trovato quattro difetti, tutti corretti

1. **415 Unsupported Media Type** alla prima traduzione: mandavo JSON senza dichiararlo. Ora
   `request` mette il `Content-Type` da sé quando manca.
2. **La barra «il progetto sul runtime è cambiato»** compariva inserendo oggetti, e «Ricarica»
   faceva **perdere il lavoro non salvato**. Causa: la scheda Lingue era l'unica di ConfigView a
   non chiamare `markSaveOk()`, e il campo della Fase 3 ha ereditato il buco — che con una
   scrittura per ogni etichetta digitata è diventato costante.
3. **Una colonna si svuotava** traducendo verso due lingue di fila: ricaricavo il progetto nello
   store ma non la copia locale della scheda, e il salvataggio successivo rimandava la tabella
   vecchia.
4. **Nessun segnale durante l'attesa**: una richiesta di rete per voce, in fila. Ora dice prima
   quante ne manda e quanto può durare.

### Da fare, in ordine

- **Fase 5**: `bg_image` letto anche da LVGL (è la decisione del maintainer per le bandiere; il
  campo è dichiarato in `model.rs:488` e non viene mai letto); la lingua scelta sul pannello **non
  sopravvive al riavvio** (`SharedLang` riparte dal default); le intestazioni cablate in italiano
  del viewer operatore (`"Messaggio"`, `"Ora"`, `"Conf."`, `"sì"`/`"no"`, `"DATI"`, `"N/D"`,
  `"altro"`) — sono una **terza categoria**, né progetto né i18n dell'editor, e LVGL non ha
  nessun asse i18n.
- **Fase 6**: `tr()` esposto agli script Python; i valori dei tag `string` e i toast risolti.
- **Fase 7**: i template — migrazione degli slug a id opachi, allarmi tokenizzati, e
  `docs/manual/15_multilingua.md` che dichiara una conformità IT/EN che tre template non hanno.
- Poi la **revisione del parco template** (`docs/archive/2026-09-14-revisione-template.md`), che
  aspetta ancora una risposta del maintainer sull'attribuzione MDI.

### Due cose aperte che non ho deciso io

- **Q57** (nuova): una notifica non ha uno schermo, quindi la sua lingua sta nel progetto — una
  sola. Destinatari misti (manutenzione locale + costruttore italiano) restano scoperti.
- **Q43** aggiornata con ciò che è stato realizzato, **non chiusa**: restano quale fornitore sia
  quello giusto per un impianto consegnato, e se una traduzione automatica debba poter raggiungere
  un dispositivo in servizio senza che una persona l'abbia riletta.
- Fuori tema ma emerso qui: **«Ricarica» scarta il lavoro non salvato**. Ora la barra compare solo
  per cambi veri, ma quando comparirà per un deploy esterno il pulsante farà ancora la stessa cosa.

## ▶ Riprendere da qui — template di collaudo T-69 pronto, terzo difetto trovato e corretto (2026-09-15)

Template diagnostico `examples/templates/t69-collaudo/` (`4136973`), due pagine per esercitare
a mano tutte e cinque le fasi di T-69: generatore nativo (rampa/triangolo/quadra) con le
istruzioni per verificare il rifiuto in scrittura via curl, rampa manuale con
`delta_ms()+state` affiancata al generatore nativo, `interval_ms` che vince su `interval_s`,
`now_ms()`/`uptime_ms()`, `functions.run` + pulsante + `POST /api/script/run/:name` sullo
stesso contatore, il divieto di `functions.run` da dentro una funzione, la sonda
`send_telegram`.

Costruendolo sono emersi altri due difetti (il terzo e il quarto della giornata, dopo
`write_tag` in Fase D e l'identità `fn:<nome>` di ieri):

3. **`ScriptTrigger::Interval.interval_s` non aveva un default**: uno script che voleva SOLO
   `interval_ms` era comunque costretto a scrivere anche `interval_s` — l'opposto di
   "additivo". Default a 1: il progetto non caricava affatto senza questo.
4. **Più a fondo — `functions.run` eseguiva sul motore SBAGLIATO**: ogni script globale ha un
   Engine Python privato (`GlobalScriptSupervisor::start`), e `functions.run` eseguiva la
   funzione chiamata su QUEL motore, non su quello canonico (`AppState.py`, usato da un
   pulsante/HTTP). Lo stato non era mai davvero condiviso fra le due vie nonostante il
   commento del codice lo promettesse fin dalla Fase C, e il divieto "functions.run da dentro
   una funzione" non scattava se il chiamante aveva un registro configurato (la funzione lo
   ereditava per clonazione). Scoperto dal vivo: un pulsante e uno script che incrementavano
   lo stesso contatore non tornavano mai lo stesso numero. Corretto con un nuovo campo
   `Engine::functions_engine` che instrada sempre `functions.run` verso il motore canonico;
   due nuovi test che replicano la topologia reale (due Engine distinti, non uno).

Verificato dal vivo sul template stesso, su un runtime di scarto: pulsante+script sullo
stesso contatore (2+10=12, esatto), divieto di ricorsione col messaggio giusto, rifiuto in
scrittura sul generatore, cadenza `interval_ms` confermata a ~100ms nonostante `interval_s:10`
presente nello stesso trigger. Gate verde: cargo check/test(39 sws-core, 16 sws-pyscript)/
clippy/fmt --workspace, pnpm build/test, 17/17 guardie statiche incluso `check_templates.sh`
e `check_synoptic_schema` (rigenerato).

**T-69 resta chiuso** (tutte e cinque le fasi su `main`) — questi sono difetti trovati e
corretti DOPO la chiusura, mentre si costruiva lo strumento per collaudarlo in ufficio.

## ▶ Riprendere da qui — bug post-chiusura in `functions.run` corretto, template di collaudo in corso (2026-09-15)

Costruendo il template dedicato a collaudare T-69 in ufficio, trovato un secondo difetto
(dopo quello di `write_tag` in Fase D): `functions.run` (Fase C) usava l'identità `fn:<nome>`
per `delta_ms()`/`state`, mentre `POST /api/script/run/:name` (il percorso di un pulsante)
passa il nome nudo — due chiavi diverse nella stessa mappa `states`, nonostante il commento
del codice promettesse "lo stesso schema". Una funzione richiamata sia da un pulsante sia da
uno script globale (`functions.run`) finiva su due contatori indipendenti invece di uno
condiviso. Corretto (`eccbee1`): tolto il prefisso `fn:`, nuovo test che chiama
`functions.run` e poi `execute_with_args` con lo stesso nome nudo e verifica che vedano lo
stesso stato. Gate verde: cargo check/test(15 sws-pyscript)/clippy/fmt, pnpm build,
17/17 guardie statiche.

**Prossimo passo**: template `examples/templates/t69-collaudo/` per esercitare dal vivo
tutte e cinque le fasi (generatore nativo, orologio+stato, `interval_ms`, `functions.run`+
pulsante sullo stesso contatore, sonda `send_telegram`) — in corso.

## ▶ Riprendere da qui — T-69 chiuso, tutte e cinque le fasi fatte (2026-09-15)

**Fase D (`25d1d68`), fatta — l'ultima.** `TagDef.generator: Option<GeneratorSpec>`
(shape ramp/triangle/square, period_ms, min, max, enabled) — funzione **pura** del tempo
(`value_at(now_ms)`), ricalcolata ogni 100ms da un supervisor dedicato in
`sws-runtime/main.rs`, non dal loop event-driven dei tag derivati: quel loop reagisce ai
cambi di `TagDb`, un generatore deve ticchettare da solo.

**Corretto un difetto adiacente trovato esplorando**, non previsto dal piano: `write_tag`
non rifiutava mai una scrittura API su un tag con `expression` — solo il validatore statico
(`validate.rs`) lo segnalava a design-time, non il runtime. Aggiunta `TagDb::computed_tags`
(stesso pattern di `scales`/`write_roles`/`data_types`, aggiornata negli stessi 5 punti +
2 clear) e la guardia in `write_tag`, che ora rifiuta con 400 sia `expression` che
`generator` attivo (`TagDef::is_computed()`). Il claim della doc/schema IA («le scritture
vengono rifiutate») ora è vero anche a runtime, non solo sulla carta.

Editor: terzo toggle "∿" nella riga tag di `ConfigView.tsx`, tipo TS `GeneratorSpec`, i18n
IT/EN. Schema IA rigenerato (`gen_synoptic_schema.py`). Nuovo capitolo 16 in `docs/HOWTO.md`.

Collaudato dal vivo su un runtime di scarto (progetto Sandokan, tag scratch rimosso a fine
prova): rampa/triangolo/quadra misurati nel tempo — valori coerenti col periodo dichiarato
(triangle 2000ms, square 1000ms) — scrittura rifiutata mentre attivo, tornata possibile
disattivandolo. Gate verde: cargo check/test(298 sws-web+sws-core)/clippy/fmt --workspace,
tsc, pnpm build/test, 17/17 guardie statiche incluso `check_synoptic_schema`.

**T-69 chiuso**: tutte e cinque le fasi (A orologio+stato, B `interval_ms`, C `functions.run`,
E doc parametri, D generatore) fatte e su `main`. Piano spostato in
`docs/archive/2026-09-14-T69-tempo-stato-script.md`.

## ▶ Riprendere da qui — T-69 in corso, Fase C+E chiuse: funzioni da script globale (2026-09-15)

Stesso piano, stesso giorno. **Fase C+E (`f1201ac`), fatta.** Nuovo binding `functions.run(name,
**kwargs)`: uno script globale richiama una funzione di progetto in-process (stesso registro di
`POST /api/script/run/:name`, identità propria `fn:<nome>` per `delta_ms()`/`state`). Niente
trigger proprio su `FunctionDef` — duplicherebbe la macchina di scheduling già negli script
globali. Non disponibile sull'engine condiviso (`AppState.py`): una funzione non può richiamarne
un'altra, errore esplicito invece di ricorsione mai pensata.

Fase E nello stesso ramo: nuovo capitolo 15 in `docs/HOWTO.md` (il passaggio parametri funziona
dal 6-09 ma non si trovava) + riquadro "Bindings" del pannello Funzioni aggiornato (elencava solo
`tags`/`print`, mancavano tutti i binding T-69).

Verificato dal vivo: script globale `startup` → `functions.run(...)` con argomento nominale →
tag scritto col valore atteso. Gate verde: cargo build/test(14 sws-pyscript)/clippy/fmt, tsc,
pnpm build/test(362), 17/17 guardie statiche.

**Resta la Fase D**, la più grande: tipo di tag «generatore» nativo (rampa/triangolo/quadra), un
ciclo di valutazione a tempo tutto nuovo — vedi il piano per il disegno già verificato sul codice.

## ▶ Riprendere da qui — T-69 in corso, Fase B chiusa: `interval_ms` sui trigger (2026-09-15)

Stesso piano, proseguito il giorno dopo. **Fase B (`b0f5bb6`), fatta.** `ScriptTrigger::Interval`
guadagna `interval_ms: Option<u64>`, additivo — vince su `interval_s` quando presente, pavimento
50ms. Verificato dal vivo su un runtime di scarto: uno script a `interval_ms: 200` misura
~203ms/tick in regime stazionario (la prima lettura, 52 tick in 2.2s, era un artefatto del setup
— PUT ravvicinati che riavviano il supervisore più volte — non un difetto).

**Trovato e corretto un secondo difetto adiacente**, toccando lo schema per l'assistente IA:
`tags` era documentato come indicizzabile (`tags['id']`), ma `TagApi` non implementa
`__getitem__`/`__setitem__` — verificato empiricamente che solleva sempre `TypeError`. L'API
vera è `tags.read(id)`/`tags.write(id, valore)`, corretta nello schema. Aggiunta nello stesso
punto la documentazione dei quattro binding della Fase A, dimenticata il giorno prima.

**Restano tre fasi**: C (+E) — `functions.run(name, **kwargs)` da uno script globale, più far
trovare la documentazione del passaggio parametri; D — tipo di tag «generatore» nativo, la più
grande.

## ▶ Riprendere da qui — T-69 in corso, Fase A chiusa: orologio + stato negli script (2026-09-14)

Ciclo `/riprendi` proseguito nella stessa giornata. Il maintainer ha chiesto di affrontare T-69
per intero (tutti e sei i miglioramenti della nota dell'11-09, non solo i due a resa più alta) —
piano in `docs/plans/2026-09-14-T69-tempo-stato-script.md`, cinque fasi, un ramo alla volta.

**Fase A — orologio + stato ritenuto (`89af24c`), fatta.** Quattro binding nuovi nel sandbox
Python: `now_ms()`, `uptime_ms()`, `delta_ms()` (dalla prima/ultima invocazione di
un'**identità** — id dello script globale, o nome della funzione — non un solo campo
sull'`Engine`: quello condiviso serve tutte le funzioni insieme), `state.get(key, default)`/
`state.set(key, value)` per ricordare cose piccole senza un tag di servizio. `delta_ms()` alla
prima invocazione vale 0 (deciso dal maintainer). **Corretto nello stesso intervento** un
difetto preesistente trovato esplorando: `send_telegram(...)` non arrivava mai nel dizionario
`__sws_globals__` dove il codice utente gira davvero — sempre `NameError`, mai un test se ne
era accorto.

Collaudato dal vivo su un runtime di scarto: uno script globale con `delta_ms()`+`state` ha
fatto avanzare una rampa 0→100 in modo coerente col tempo reale (non un passo fisso), wrap
corretto, contatore persistente fra i giri — il caso esatto che aveva aperto T-69. Gate verde:
cargo build/test/clippy/fmt --workspace, pnpm build, 17/17 guardie statiche.

**Restano quattro fasi**, ognuna un ramo a sé (vedi il piano per il disegno già verificato sul
codice): B — `interval_ms` sui trigger degli script globali; C (+E) — funzioni di progetto
chiamabili da uno script globale (`functions.run(name, **kwargs)`) + far trovare la
documentazione del passaggio parametri; D — tipo di tag «generatore» nativo (rampa/triangolo/
quadra), la più grande, un ciclo di valutazione a tempo tutto nuovo.

## ▶ Riprendere da qui — le guardie accusavano a caso, e nessuno se n'era accorto (2026-09-14)

Trovato verificando la fase due di Q53: `check_static.sh` dava rosso su una guardia **diversa a
ogni giro**, e ogni guardia accusata passava se lanciata da sola. Non era flakiness del
contenuto — era il **runner**.

`printf '%s\n' "${STATICHE[@]}" "${CON_STACK[@]}" | grep -qx "$n"`, sotto `set -o pipefail`:
`grep -q` esce al primo match, `printf` muore di SIGPIPE mentre sta ancora scrivendo (141), e
`pipefail` propaga quel 141 come fallimento della pipeline. Misurato: **11 falsi positivi su 40
giri**. Peggio ancora, quel controllo sta **prima** dell'esecuzione: un falso positivo abortiva
l'intera suite senza lanciare una sola guardia.

Corretto con un confronto dentro bash, senza pipe: **0 falsi positivi su 200 giri**, e tre giri
completi di `check_static.sh` di fila tutti verdi. La stessa trappola c'era in altre cinque
guardie (11 pipeline in tutto): convertite a here-string, che non ha un produttore da uccidere.
In `scripts/` non resta nessuna `| grep -q` sotto `pipefail`.

**Preesistente, e scoperto per caso.** Conta più del solito perché `check_static.sh` è entrato
nella *definition of done* poche ore prima: una guardia che accusa a caso insegna a rilanciare
finché non è verde — cioè a non guardarla. È la stessa lezione delle due guardie rosse di
stamattina, presa dall'altro verso: lì nessuno le guardava, qui avrebbero smesso di meritarlo.

Fatto su un **ramo annidato** (`fix/guardie-falso-positivo-sigpipe` da
`chore/Q53-rimozione-sdk-qemu`), che è l'opzione 2 della regola «Un ramo alla volta» decisa
poco prima: il difetto è emerso dentro un ramo aperto e bloccava proprio lo strumento che
doveva chiuderlo.

## ▶ Riprendere da qui — Q53 fase due: un solo percorso di build aarch64 (2026-09-14)

Il piano chiedeva una misura sul campo prima di togliere i percorsi storici. **La misura c'era
già** — WP630, 10-09: runtime su in 0,30 s, 1,2 % di un core, RSS 9,8 MB — e la conclusione era
già scritta qui sotto: «il runtime non ha nulla da invidiare all'SDK». Mancava solo la rimozione.

**Via**: `scripts/build_container_aarch64_generic.sh`, i tre `Containerfile.aarch64-generic*`, il
flag `--sdk` di `build_container.sh` (col ramo che chiamava `scripts/yocto/build.sh`),
`--with-generic` e `--require-sdk` di `build_containers_all.sh`. Con loro se n'è andato tutto il
giro dei privilegi root, che serviva **solo** alla build emulata.

**Restano, di proposito**: gli **alias** `-arm64-generic`, ora pubblicati sempre invece che sotto
condizione, così i dispositivi installati con quel riferimento continuano ad aggiornarsi;
`scripts/yocto/build.sh`, che il piano nominava solo «dal percorso container» e serve ancora ai
pacchetti non-container; `parse_image_tarball` in `packaging.rs`, che continua a leggere i vecchi
archivi `-aarch64-generic` che un dispositivo può avere sul disco.

Le tre flag ritirate non danno «Flag non riconosciuta» ma **un messaggio che dice cosa usare**:
erano flag vere fino a ieri. E il referto del perché QEMU non reggeva — 51 minuti, e il SIGSEGV
di `cc` su `aws-lc-sys` che costringeva a `opt-level 0`, cioè un binario pubblicato **non
ottimizzato** senza che il nome del tag lo dicesse — non è stato cancellato col codice: sta in
`docs/DEPLOY_CONTAINER_AARCH64.md` §«Perché il percorso QEMU è stato abbandonato», perché è
esattamente il tipo di strada che qualcuno riprova.

Piano archiviato in `docs/archive/2026-09-12-q53-misura-rimozione-sdk-qemu.md` con l'esito in
testa; la scheda Q53 in `OPEN_QUESTIONS` è timbrata «fase due chiusa».

## ▶ Riprendere da qui — regola nuova: un ramo alla volta (2026-09-14)

Decisa dal maintainer subito dopo il quasi-incidente sull'avviso del ruolo minimo, scritta in
`CLAUDE.md` § «Un ramo alla volta». **Mai un secondo ramo mentre uno è aperto**; a ramo aperto, di
fronte a qualcosa di nuovo, le opzioni sono sempre tre: chiudere-mergiare-eliminare, **annidare**
(partire dal ramo attuale, non da `main`), o rimandare.

**Due conseguenze pratiche, entrambe già applicate.**

1. **La vecchia regola «non cancellare il ramo, decide il maintainer» è stata sostituita**: ora il
   ramo si elimina appena mergiato, perché è la cancellazione a rendere impossibile il parallelo.
   Con una cautela che la regola dice esplicitamente: prima si verifica che `main^{tree}` e
   `<ramo>^{tree}` coincidano, e **serve `-D`, non `-d`** — con lo squash merge i commit del ramo
   non sono antenati di `main`, quindi `-d` rifiuta *ogni* ramo mergiato correttamente in questo
   repo (stessa ragione per cui `git branch --merged` qui non serve a niente).
2. I tre rami della giornata sono stati verificati albero per albero contro il rispettivo commit
   di merge e **cancellati**. In locale resta solo `main` più
   `backup/main-pre-riscrittura-2026-09-09`, che non è un ramo di lavoro e non si tocca.

La skill `/riprendi` è stata allineata: il suo passo 1 citava la regola vecchia parola per parola.
Ora distingue i rami **anteriori** alla regola (si propongono, non si cancellano senza un sì) da
quelli mergiati **nella sessione in corso** (si cancellano subito dopo il controllo sugli alberi).

## ▶ Riprendere da qui — l'avviso sul ruolo minimo, e l'insidia che la correzione di stamattina gli aveva teso (2026-09-14)

Il ramo `fix/ruolo-minimo-avviso-noauth` era pronto dalle 12:18 e aspettava solo un via libera.
Prima di mergiarlo è emerso che **le due correzioni della giornata si toccavano**, e nel verso
peggiore.

L'avviso («il progetto non ha utenti: ogni visitatore è Admin e il ruolo minimo non avrà
effetto») era condizionato su `authToken === "no-auth"`. Era il segnale giusto **finché** la
sentinella valeva esattamente quando il progetto era senza utenti. La correzione delle 14 ha
rotto quella coincidenza: un'istanza IDE non si autentica più in nessun caso, quindi nell'editor
il token è **sempre** `"no-auth"`. Mergiato così, l'avviso sarebbe comparso su ogni oggetto con
un ruolo minimo — **dicendo «il progetto non ha utenti» a chi li aveva appena definiti**, e
sconsigliando una funzione che sul dispositivo avrebbe funzionato benissimo.

È la stessa forma di difetto che questa settimana è passata quattro volte: il testo diceva una
cosa e la condizione ne guardava un'altra. Qui però la divergenza non c'era al momento della
scrittura — **l'ha creata un commit successivo**, il che è il motivo per cui un ramo fermo qualche
ora va riletto contro il `main` di adesso, non contro quello da cui è nato.

**Corretto prima del merge**: la condizione guarda il **fatto**, non la modalità —
`progettoHaUtenti` nello store, da `auth_required` di `GET /api/system`, che è `has_users()` sul
progetto aperto e **non** è stato toccato dalla correzione di stamattina. Si rilegge a ogni cambio
di progetto (`users.yaml` è per progetto) e quando la scheda Utenti cambia qualcosa, così
definire il primo utente spegne l'avviso subito. `null` (non ancora saputo) non mostra niente: un
avviso sbagliato è peggio di un avviso assente.

I test fissano entrambi gli errori già fatti — `authRole`, che non sarebbe mai comparso, e
`authToken`, che da oggi comparirebbe sempre.

## ▶ Riprendere da qui — le due guardie rosse, e perché nessuno le aveva guardate (2026-09-14)

Trovate di sfuggita mentre si chiudeva il lavoro sul primo utente, e chiuse subito: erano
**rosse entrambe da meno di 48 ore**, e nessuna delle due era un problema nuovo — erano due
rifiniture mancate da lavoro *buono*.

- **`check_templates`, 8 problemi, tutti la stessa cosa.** Il commit di Q40 (`2d095087`) ha reso
  builtin i 24 simboli e svuotato `VENDORED`, cancellando gli SVG sotto
  `sws-editor/public/symbols/` — ne resta uno solo. Ma `casa-locale` disegnava ancora 9 icone
  come `type: image` con `src: /symbols/*.svg`: sul web erano **vuote**, su LVGL riquadri rossi.
  Tutte e nove avevano un builtin che le sostituisce, e sono state convertite in `type: symbol`
  con `symbol_id` e il colore del riquadro che le contiene (`state_off_color`, che senza
  `state_tag` è il modo supportato di dare un colore fisso). Tutte le caselle sono quadrate e
  i builtin hanno `viewBox 0 0 100 100`: nessuna deformazione. La nona (`cl2_pv_svg`,
  `solar-power-variant.svg`) era l'unica ancora legata a un file, ed è stata convertita su
  istruzione del maintainer («aggiornarli tutti, non esistono applicazioni finali ma solo
  semplici test»): riquadro portato da 160x60 a 60x60 con lo stesso centro, perché una casella
  non quadrata rimpicciolirebbe il disegno lasciando margini. **Nessun template dipende più da
  `/symbols/`.** Le nove icone sono state confermate dal vivo dal maintainer.
- **`check_synoptic_schema`, una sola differenza.** Il file era indietro di una rigenerazione
  rispetto a `135150be` (le quattro divergenze web/LVGL del collaudo dal vivo), che ha cambiato
  `options` del tipo `radio` da lista di stringhe a `{label, value}`. È il vocabolario che
  diamo all'assistente IA: vecchio, fa scrivere campi che serde scarta in silenzio. Rigenerato.
  Effetto collaterale buono: l'esempio del tipo `image` ora pesca `cl2_pv_svg`, che punta a un
  file che **esiste**, invece di uno cancellato.

**La cosa che conta non sono le due correzioni.** Entrambe le guardie avevano ragione, erano già
scritte, e nessuno le ha rilanciate prima dello squash merge. È la stessa forma dei tre difetti
della settimana scorsa — dire una cosa e averne costruita un'altra — con una variante peggiore:
qui il controllo che l'avrebbe detto **esisteva e girava rosso**. Perciò `./scripts/check_static.sh`
è entrato nella *definition of done* di `CLAUDE.md`, accanto a `cargo check` e `pnpm build`, e
nella lista di fine sessione. Una guardia che nessuno guarda smette di essere un segnale.

Ora: **17 guardie statiche su 17 verdi.**

**E da qui nasce la prossima sessione.** Il maintainer: «se parliamo dei template direi di
aggiornarli tutti, non esistono ad oggi applicazioni finali ma solo semplici test. Anzi, avvierei
una sessione di revisione dei template». Piano scritto coi numeri misurati oggi in
`docs/archive/2026-09-14-revisione-template.md`. Il risultato controintuitivo della misura: la
copertura dei **tipi** è completa (35 su 35, nessuno usato una volta sola — merito dei gemelli
`demo-items`), ma **funzioni intere non hanno un solo esempio in undici template**: `recipes:` a
zero mentre `recipe_panel` è in vetrina su due pagine e si disegna vuoto; `min_role` a zero dopo
tutto Q36; i waypoint di T-53 a zero; `target:` solo in `demo-items-lvgl`. In più un residuo di
licenza da chiudere **prima** del resto: `casa-locale/CREDITS.md` elenca 8 SVG MDI di cui **sette
cancellati da Q40**, e `public/symbols/ATTRIBUTION.md` descrive un meccanismo (`vendored`) che ora
ha zero utenti. La domanda sull'attribuzione dei 7 builtin ridisegnati è per il maintainer, non
da decidere in corsa.

## ▶ Riprendere da qui — definire un utente chiudeva l'IDE fuori dal proprio progetto (2026-09-14)

**Guasto vero, segnalato dal maintainer mentre provava la scheda Utenti**: «appena definisco un
utente (in questo caso `user` con ruolo operatore) se salvo mi dice "Sessione scaduta" ma non ho
un utente admin definito e comunque sarebbe un utente per il dispositivo target, non per l'IDE».
Poi: «Ora per esempio non ho più modo di accedere al progetto TestWP630 dove ho creato l'utente
user».

**La catena, per intero.** La modalità senza utenti non è uno stato salvato: è ricalcolata a ogni
richiesta da `has_users()`. Quindi la `POST /api/auth/users` passa ancora in no-auth, scrive
`users.yaml`, e **da quell'istante** l'istanza è autenticata — la `GET` subito dopo presenta il
token sentinella `"no-auth"`, che il server non ha mai emesso, e riceve 401. Il modale
«Sessione scaduta» non poteva salvare la situazione: chiede la password dell'utente in sessione,
cioè `admin`, l'Admin **sintetico** che in `users.yaml` non esiste. E con un solo Operator
l'editor era comunque vietato (`canConfigureProject`). Il progetto era irraggiungibile.

**Due decisioni del maintainer, entrambe realizzate** (ramo `fix/primo-utente-non-chiude-fuori`,
piano in `docs/archive/2026-09-14-primo-utente-non-chiude-fuori.md`):

1. **Su un'istanza IDE la porta admin resta senza autenticazione**, anche con `users.yaml`
   presente (`senza_autenticazione(ide_only, ha_utenti)` in `router.rs`, usata dai due soli punti
   che decidevano: `require_auth` e `optional_auth`). Quegli account governano il **dispositivo**
   e viaggiano col deploy; non hanno mai governato l'editor.
2. **Sul dispositivo il primo account dev'essere un Admin** —
   `primo_utente_non_amministratore(ide_only, ha_utenti, ruolo)`, guardia nel handler `create_user`
   (non in `sws-auth`: l'autenticazione non deve sapere che esistono gli IDE), 409
   `primo_utente_non_admin`. È la simmetrica del rifiuto che `replace_users_file` fa già a una
   lista vuota. **Cambiamento di comportamento**, non solo una correzione: chi creava un primo
   Operator via API riceveva 201.

Lato editor: il modale non compare più quando non c'è una sessione da rinnovare
(`azionePerSessioneRifiutata`), si va alla schermata di accesso **con scritto perché**; la scheda
Utenti ora dice a chi servono quegli account; il 409 nuovo ha un messaggio suo invece di finire
nel ramo «l'utente esiste già».

**Guardia**: `scripts/check_primo_utente.sh` — due runtime veri, un IDE e un dispositivo, provata
rossa ripristinando le decisioni vecchie (riproduce il 401 esatto). Registrata in `check_static.sh`
fra le `CON_STACK`.

**Il prezzo, dichiarato**: un IDE raggiungibile in rete ora non ha password, in modo permanente
invece che solo finché non si definiscono utenti. È **Q56** in `docs/OPEN_QUESTIONS.md`,
imparentata con Q44 (utenti *sopra* i progetti) e Q54.

**Recupero fatto**: `~/sws/.run-editor/projects/TestWP630/users.yaml` era stato **spostato** (non
cancellato) in `/tmp/users-TestWP630.yaml` per sbloccare subito il progetto, ed è stato **rimesso
al suo posto** per il collaudo. La copia in `/tmp` resta come rete.

**✅ Confermato dal vivo dal maintainer il 14-09-2026**: «ora il progetto WP630 si apre» — con
`users.yaml` al suo posto e l'unico account un Operator, cioè esattamente la condizione che prima
chiudeva fuori. Definition of done completa; squash-mergiato su `main`. `cargo test --workspace`,
clippy, fmt, `pnpm test` (358), `tsc`, eslint e `pnpm build`: verdi.

**Resta da vedere quando capita un dispositivo a portata**, non bloccante: che il 409
`primo_utente_non_admin` si comporti bene anche dal vivo su un pannello vero (qui è provato dalla
guardia su un runtime con `--viewer-port`, che è la stessa condizione), e che dopo un deploy gli
utenti del progetto valgano ancora **sul pannello** — cioè che la separazione sia davvero fra IDE
e dispositivo e non fra IDE e progetto.

**Le due guardie rosse trovate di sfuggita sono state chiuse subito dopo** — vedi la sezione qui
sotto.

## ▶ Riprendere da qui — Q45 chiusa: il linger si abilita da solo, nessun permesso mancante (2026-09-13)

Ciclo `/riprendi` proseguito nella stessa giornata. Nessun ramo obsoleto (solo `main` in locale
dopo la pulizia di fine sessione precedente). Scelto Q45 fra i piani "pronti", visto che il TC620
era già raggiungibile.

**Misurato dal vivo sul TC620** (Pixsys OS 2.1.1): `loginctl enable-linger`/`disable-linger` per
il **proprio** utente riescono senza `sudo`, in entrambe le direzioni — provato disattivando e
riattivando il linger come `user`. Non è una regola Pixsys: `/usr/share/polkit-1/actions/
org.freedesktop.login1.policy` ha un'azione dedicata, `set-self-linger` (`allow_any: yes` di
default), distinta da `set-linger` (il linger di un ALTRO utente, quella sì riservata a root) —
la scheda originale confondeva le due. Il timore («l'utente finale non ha il permesso») non si
verifica su questo hardware.

**Deciso dal maintainer (opzione 1)**: `deploy/container/install-container.sh` non avvisa più e
continua se il passo fallisce — ora si ferma con un errore (`fix/q45-linger-self-service-
verificato` → `main`, `067d7a2`), perché un fallimento indicherebbe qualcos'altro di rotto sul
dispositivo, non un permesso mancante da aggirare. Verificato dal vivo anche il ramo "abilitato"
(disattivato il linger e rilanciata la stessa logica dello script, riattivato senza errori).

Scheda Q45 archiviata in `docs/history/OPEN_QUESTIONS-chiuse.md`; piano spostato da
`docs/plans/` a `docs/archive/2026-09-12-q45-linger-permesso-produzione.md`.

## ▶ Riprendere da qui — collaudo dal vivo sul TC620: quattro pezzi confermati e mergiati (2026-09-13)

Sessione di collaudo su hardware vero, richiesta dal maintainer per chiudere tutto ciò che
aspettava "la sua conferma di persona" — F7 parte A (sospesa da una sessione precedente
interrotta) e Q40 (appena costruito), più tutto ciò che risultava "verificato solo per lettura di
codice, mai dal vivo" in `main`. Container aggiornato e installato sul TC620
(`tc620-a-p3-c6-07aff9.local`, `192.168.1.179`, cross-build via `build_container.sh`, nessun push
al registry) tre volte nel corso della sessione, man mano che emergevano difetti dal collaudo
stesso.

**Quattro pezzi, tutti confermati dal vivo e mergiati in `main`:**

1. **F7 parte A** (`bd773d4`) — bordo per-cella nella griglia + fix barra gruppi pannello
   proprietà. Confermato dal maintainer nell'editor.
2. **Q40** (`2d09508`) — tutti e 24 i simboli (13 mancanti + 4 vendored facili + 7 MDI
   ridisegnati) confermati riconoscibili e ricolorabili sullo schermo fisico del TC620. Scheda
   archiviata in `docs/history/OPEN_QUESTIONS-chiuse.md`.
3. **Fix tastiera LVGL** (`7516e6a`, nuovo, scoperto oggi) — la tastiera di login mostrava `[]` su
   backspace/invio/ecc.: eredita `text_font` dallo schermo, e il font DejaVu (caricato per gli
   accenti italiani) non contiene i glifi `LV_SYMBOL_*` che quei tasti usano, solo Montserrat li
   ha. Confermato dal vivo dopo la correzione.
4. **Fix sfondo widget sinottici** (`5816a9a`, nuovo, scoperto oggi) — 10 tipi di widget
   (kpi_tile, data_log, table, xy_plot, alarm_history, alarm_viewer, alarm_bell, recipe_panel,
   lang_button, lang_selector) avevano sfondo/bordo bianco sul pannello: usavano
   `var(--brand-surface, …)`, che segue il tema chiaro/scuro dell'app (risolto da
   `prefers-color-scheme`) e non lo sfondo della pagina — un browser kiosk senza segnale di tema
   scuro dall'OS risolve "chiaro". Stessa classe di difetto di Q18 (là per il testo). Confermato
   dal vivo dopo la correzione.

**Q36 (login/logout con rinavigazione automatica) e F5.3x (parità web/LVGL su table/progress_bar/
radio/gauge_zones) erano già su `main` da sessioni precedenti**: entrambi confermati dal vivo per
la prima volta in questa sessione (mai fatto prima con un tocco reale sul pannello / mai
riportato sul TC620 dopo le correzioni). **T-68** (deploy da "Dispositivi registrati" dopo
discovery, con un pannello senza utenti configurati) confermato: parte senza chiedere nulla, come
atteso.

**Capito solo a posteriori, non un difetto**: durante il collaudo i progetti del TC620 sono
spariti due volte (`demo-items-web`, `collaudo-f7`, gli utenti configurati), sostituiti dal solo
progetto appena mandato. La prima volta sembrava un incidente; la seconda — riprodotta
osservando l'esatta sequenza — ha chiarito il meccanismo: il TC620 (come ogni pannello di campo
in questo progetto) tiene **un solo progetto attivo alla volta**, e **Deploy dall'editor
sostituisce l'intero contenuto** di `/var/sws/projects` con quello inviato, utenti compresi — non
lo aggiunge accanto agli altri. Avere più progetti insieme sul dispositivo (come nel collaudo,
via upload diretto) è uno stato transitorio che il primo Deploy successivo (anche accidentale,
con qualunque progetto fosse aperto in quel momento nell'editor) riporta a uno solo. Nessun dato
reale perso (tutti i progetti coinvolti erano ricostruibili dai template del repo). Non un
`OPEN_QUESTIONS.md`: è il comportamento voluto per un dispositivo a un progetto solo, solo non
documentato in un posto ovvio per chi tiene più progetti di prova sullo stesso pannello.

**Q49 resta con lo stesso residuo di prima** (pinning MQTT mai provato contro un broker TLS
reale) — rimandata di comune accordo, nessun broker disponibile in sessione.

Gate pieno verde su `main` dopo tutti e quattro i merge: `cargo fmt/build/test/clippy
--workspace`, `pnpm build` (tsc) + `pnpm test` (355/355), tutte le guardie LVGL
(`check_lvgl_parity/types/demo_templates/documenti/lvgl_symbols/simboli_lvgl`). Pushato su
`origin/main` su richiesta esplicita del maintainer.

**Rami da proporre in cancellazione** (lavoro confluito in `main` via squash, non cancellati
senza un sì esplicito): `feat/f7-bordo-cella-griglia`, `feat/q40-simboli-lvgl`,
`fix/lvgl-tastiera-simboli-mancanti`, `fix/sinottico-sfondo-tema-app`, `test/collaudo-f7-q40`
(ramo di integrazione usato solo per il collaudo, mai destinato a un merge proprio).

## ▶ Riprendere da qui — Q49 completa: pinning TLS su viewer LVGL e MQTT (2026-09-13)

Stesso ciclo `/riprendi`, dopo che il maintainer è dovuto uscire ("sono fuori, non riesco a fare
le prove sul prodotto") a metà del collaudo di F7 (vedi sezione sotto). Scelto Q49 come task
indipendente dal prodotto fisico — costruibile e collaudabile con un runtime di test, senza
bisogno del maintainer davanti allo schermo.

**Il piano segnalava un ostacolo prima di scrivere codice**: rumqttc 0.24 usa una rustls
vendorizzata (0.22) diversa da quella del workspace (0.23) — il verificatore di `certificati.rs`
non ci sarebbe entrato senza duplicarlo. Verificato empiricamente (non solo dedotto): rumqttc
0.25.1 con la feature `use-rustls-no-provider` allinea la sua rustls alla 0.23 del workspace,
eliminando l'ostacolo alla radice — zero duplicazione di verificatore, un solo modulo di pinning
condiviso ovunque.

**Costruito** (`chore/q49-tls-pinning` → `main`, `1b52423`): il meccanismo TOFU
(`sws-web/src/certificati.rs`) spostato in `sws_core::pin_tls`, riusabile senza tirarsi dietro
tutto `sws-web` (axum, l'intero stack HTTP). `certificati.rs` resta un thin wrapper, stessi nomi,
zero modifiche ai chiamanti esistenti. Viewer LVGL: `AcceptAnyCert` sostituito dal pinning vero
su tutti e 17 i punti che parlano TLS (14 client REST + 3 WebSocket),
`~/.config/sws/lvgl_tls_conosciuti.yaml`; un'impronta cambiata blocca l'avvio con un messaggio
che dice quale riga togliere a mano (nessuna UI qui, è un CLI). MQTT: terza via accanto a
`insecure_skip_verify`/`ca_cert_path` — pinning per broker, condiviso fra le sorgenti vere e lo
sfoglia-topic dell'editor. Come effetto collaterale, chiuso anche un difetto preesistente
(2026-08-24) in `browse`: senza CA né `insecure_skip_verify` si parlava in chiaro a una porta
TLS, il broker chiudeva, e lo sfoglia-topic tornava un elenco vuoto senza dire perché.

**Collaudato dal vivo** (LVGL): runtime di test con TLS generato al volo
(`POST /api/system/tls/generate`) — primo contatto, connessione silenziosa alla seconda, rifiuto
con messaggio chiaro dopo aver rigenerato il certificato, nuovo primo contatto dopo aver tolto
la riga dall'archivio. Ciclo completo su tutti e quattro gli stati. **Non collaudato dal vivo**:
il pinning MQTT contro un broker TLS reale — verificato per lettura di codice e dai test
unitari di `pin_tls` (stessa logica già in uso per editor↔dispositivo).

Gate verde: `cargo check/test/clippy/fmt --workspace`, `pnpm build`, `check_lvgl_parity/types/
demo_templates/documenti`.

## ▶ Riprendere da qui — F7 parte A pronta, in attesa di collaudo del maintainer (2026-09-13)

Ciclo `/riprendi` proseguito su F7 (bordo per-cella nella griglia). **Parte A costruita e
committata** sul ramo `feat/f7-bordo-cella-griglia` (`7879943`), **non ancora mergiata**: il
maintainer voleva provarla di persona nell'editor prima dello squash-merge, ma la sessione si è
interrotta ("sono fuori, non riesco a fare le prove") prima di poterlo fare. **Non mergiare senza
la sua conferma esplicita.**

Contenuto del ramo: `border_color` su `GridCell`/`SubCellEntry` (web + LVGL + pannello
proprietà), più un bug scorrelato trovato dal maintainer testando dal vivo — selezionare il
figlio di una cella/sotto-cella nascondeva la barra dei gruppi del pannello proprietà
(sezioni Identità/Aspetto/Dato irraggiungibili). Corretto con una nuova funzione
`figlioProprietaAttivo` in `EditorShell.tsx`. Dettagli completi nel messaggio di commit.

Verificato: `cargo check/test/clippy/fmt`, `pnpm build` (tsc), `pnpm test` (355/355),
`check_lvgl_parity/types/demo_templates`. Collaudato dal vivo dal lato mio (runtime di test
isolato) per `border_color`; il fix della barra gruppi **non ancora riverificato dal vivo dal
maintainer** — solo dedotto dal codice e coperto da 7 nuovi test unitari.

**Resta da fare**: conferma del maintainer (poi squash-merge in main), F7 parte B (rimando
all'audit dallo storico allarmi — scope ridotto, deciso dal maintainer: niente migrazione di
schema).

## ▶ Riprendere da qui — Q36 completa: gate min_role nel rendering LVGL (2026-09-13)

Continuazione dello stesso ciclo `/riprendi`. Parte 2 di Q36 (vedi sezione sotto per la parte 1):
il gate `min_role`/`min_role_effect`, mai stato letto da `lvgl_render.rs` prima d'ora.

**Costruito** (`fix/Q36-min-role-lvgl` → `main`, `7a2c3a0`): porto di `isRoleAllowed`/F3.1
(`SvgCanvas.tsx`). `session::role_allowed()` confronta il ruolo della sessione con `min_role`
(anonimo sotto Viewer, stringa non riconosciuta vale Viewer, come sul web — 9 test unitari). Nel
ciclo principale di `render_page_objects`: `min_role_effect: "hide"` non crea l'oggetto (finisce
in `summary.skipped_role`, stampato come "nascosti per ruolo insufficiente"); qualunque altro
caso ("disable", assente) lo crea attenuato — opacità 0.45 combinata moltiplicativamente con
l'`opacity` di progetto (`combined_opa`) — e non cliccabile (`disable_clickable_from` toglie
`LV_OBJ_FLAG_CLICKABLE`, l'equivalente LVGL di `pointerEvents:none`; faceplate e griglie sono
figli piatti dello schermo in questo motore, quindi lo stesso range li copre già tutti senza
ricorsione).

**Aggiunto oltre al piano originale**, segnalato e confermato dal maintainer: login e logout ora
rinavigano da soli verso la pagina corrente (stessa idea di `lang_button` per il cambio lingua),
così il gate si aggiorna subito e non solo alla prossima navigazione.

**Collaudato dal vivo** su runtime di test isolato (due checkbox di prova aggiunte solo alla
copia scratch del progetto demo, mai ai template del repo): da anonimo l'oggetto "hide" sparisce
e quello "disable" resta ma attenuato e il tocco non produce comando; da Admin (sessione
persistita da un login precedente) entrambi tornano normali e cliccabili; login e logout
innescano davvero la rinavigazione (confermato dal log diagnostico "navigazione richiesta").
**Non verificabile dal vivo**: che la rinavigazione ridisegni *durante* una sessione interattiva
reale — `--istantanea` riporta le navigazioni in coda, non le esegue (stesso limite già noto
per le scritture autenticate di parte 1); il meccanismo riusa però lo stesso canale `nav_tx` già
provato per `lang_button`.

Gate verde: `cargo check/test/clippy --workspace -- -D warnings`, `cargo fmt --check`,
`check_lvgl_parity.sh`, `check_lvgl_types.sh`, `check_demo_templates.sh`, `check_documenti.sh`.

**Q36 è ora completa in entrambe le parti.** Il piano è stato archiviato in
[`docs/archive/2026-09-12-q36-min-role-lvgl.md`](docs/archive/2026-09-12-q36-min-role-lvgl.md);
la scheda originale è stata spostata in `docs/history/OPEN_QUESTIONS-chiuse.md` (non compariva
più come voce viva in `docs/OPEN_QUESTIONS.md` dal 2026-09-12, essendo già "decisa"). Resta
aperta [Q55](docs/OPEN_QUESTIONS.md) (il blocco `spawn()` scoperto in parte 1), non toccata da
questa parte 2.

## ▶ Riprendere da qui — Q36 parte 1 mergiata: sessione vera nel client LVGL (2026-09-13)

Ciclo `/riprendi`. Scelto Q36, la più grande fra le "pronte". Su indicazione del maintainer,
spezzata in due rami in sequenza: questa sessione ha chiuso solo la **parte 1** (sessione,
login/logout, persistenza) — la parte 2 (gate `min_role`/`min_role_effect` nel rendering)
resta un ramo futuro, non ancora iniziato.

**Costruito** (`feat/Q36-sessione-lvgl` → `main`, `12c8ad1`): pulsante persistente
login/logout in alto a destra su ogni pagina (ricreato ad ogni `render_page_objects`, non
esiste un layer di chrome globale in questo motore); overlay a schermo intero con
`lv_textarea` × 2 (utente, password mascherata) + `lv_keyboard` in `MODE_TEXT_LOWER`; nuovo
`session.rs` con tipi minimi locali (`Role`/`LoginOk`/`SessionState`, non una dipendenza da
`sws-auth` per non tirare dentro `argon2`/`uuid`/`serde_yaml` in un binario cross-compilato —
stesso principio già seguito per l'istantanea in PPM invece di PNG); token persistito in
`~/.config/sws/lvgl_session.json`; `put_tag`/`ack_alarm`/`apply_recipe` allegano
`Authorization: Bearer` quando c'è una sessione.

**Bug serio scoperto e risolto dal vivo**: `client::login()` lanciato via `rt_handle.spawn()`
(lo stesso pattern già in uso per le tre scritture) non tornava **mai** — nessun errore, nessun
panico, pur col server che accettava regolarmente la richiesta. Isolato per esclusione, con
più esperimenti dal vivo, a "POST che riceve 200, via `spawn`, dentro questo processo": la
stessa identica richiesta funziona all'istante via `curl`, da un binario Rust a sé stante, o
via `rt_handle.block_on()` nello stesso callback. Login ora usa `block_on`, come già fa la
navigazione (`nav_rx`) in questo stesso file — un blocco del render loop accettabile per
un'azione innescata da un tocco umano. Causa profonda non isolata (sospetto: l'override
`strncmp`/`strcmp` di `lvgl-sys`, già visto rompere `libdbus` in passato) — **non decisa qui,
registrata come [Q55](docs/OPEN_QUESTIONS.md)**: qualunque `spawn` futuro verso un esito 200
in questo binario rischia lo stesso blocco silenzioso.

**Collaudato dal vivo** su runtime di test isolato (porte 9910/9911, mai toccata l'istanza del
maintainer): login e logout in una sola `--istantanea --tocca`, nessun blocco; persistenza
verificata riavviando il processo (riparte già loggato leggendo il file salvato). **Non
verificato dal vivo**: l'header `Authorization` sulle scritture autenticate — `--istantanea`
non svuota mai le code dei comandi verso il server (limite preesistente dello strumento,
`main.rs:557`, non introdotto da questa sessione); verificato solo per lettura di codice.

Gate verde: `cargo check/test/clippy --workspace -- -D warnings`, `cargo fmt --check`,
`check_lvgl_parity.sh`, `check_lvgl_types.sh`, `check_demo_templates.sh`, `check_documenti.sh`.

Il piano resta aperto (non ancora archiviato) finché non è fatta anche la parte 2 — **fatta**
nella stessa sessione, vedi la sezione sopra: il piano è ora in
[`docs/archive/2026-09-12-q36-min-role-lvgl.md`](docs/archive/2026-09-12-q36-min-role-lvgl.md).

## ▶ Riprendere da qui — F5.3x Parte B chiusa, programma SCADA-widgets concluso (2026-09-12/13)

Ciclo `/riprendi` ripreso dopo Q29. Nessun ramo obsoleto (solo `main` in locale). Scelto di
ripartire dalla Parte B di F5.3x (verifica dal vivo della parità LVGL sul TC620), l'unico
piano PARZIALE rimasto in `docs/plans/`.

**Collegato al TC620** (`tc620-a-p3-c6-07aff9.local`, autorizzato dal maintainer per questa
sessione). Deployato `demo-items-web` sovrascrivendo `collaudo-xy-plot` (col via libera del
maintainer — non serviva più tenerlo, storico incluso). Confronto pagina per pagina: screenshot
browser + istantanea `sws-lvgl-viewer --istantanea` dentro lo stesso container, senza toccare
lo schermo fisico né fermare Chromium/Weston (il device non ha un servizio LVGL live, solo il
binario dentro il container).

**Quattro divergenze trovate e confermate nel codice** (non nella semplice differenza dei dati
simulati fra le due istantanee), tutte corrette in `fix/F9c-parita-lvgl` → `main` (`135150b`):
`table` (intestazioni sbagliate: `obj.label` invece di `table_label_header`, "VAL" invece di
"VALORE"), `progress_bar`/`slider` (l'etichetta del valore non veniva mai disegnata pur essendo
dichiarata nel modello), `radio` (un gruppo a N opzioni collassava in un solo checkbox a 2
stati — non un'approssimazione estetica, una perdita di dati vera: ora N checkbox mutuamente
esclusivi), `gauge_zones` (dichiarato ma mai letto — ora disegna le fasce colorate fisse come
il web). Trovato per strada: i due template gemelli avevano `radio.options` in un formato
legacy (stringhe semplici) mai migrato — il web tollerava in silenzio, la nuova
deserializzazione tipata di LVGL falliva a caricare l'intera pagina; corretto il contenuto dei
template.

Verificato **localmente** (x86_64, istantanea) prima del merge — gate pieno verde. **Non
ancora ricompilato per aarch64 né riportato sul TC620**: rimandato, su decisione del
maintainer, alla prossima release che tocca comunque il binario del dispositivo (stesso
codice, nessun ramo per architettura).

**F5.3x è ora chiusa per intero** (Parte A confermata su hardware nella sessione precedente,
Parte B in questa) — ed era l'ultimo residuo del programma `2026-08-21-scada-widgets.md`, ora
anch'esso archiviato: **F0-F9 del piano SCADA-widgets sono tutti conclusi**.

**Restano "pronte" da costruire**: Q36 (sessione vera nel client LVGL — la più grande),
Q16/Q45/Q49/Q53. Restano piani "da fare" non derivati da Q-xx: `ruolo-minimo-avviso-noauth`,
`f7-residui-minori`, `casamauro-arricchimento-demo`. **`docs/plans/` non ha più piani
PARZIALE/in corso** — solo questi tre "da fare" più le sei domande Q-xx "pronte"/"decisione".

## ▶ Riprendere da qui — Q29 mergiata (2026-09-12)

**Q29 — `write_data_type`, un tag due tipi quando lettura e scrittura divergono**: su `main`
(`dab5ef8`), squash-merge confermato. Nuovo campo `TagDef.write_data_type: Option<String>`
(`sws-core/src/project.rs`, accanto a `data_type`); il validatore lo usa per il controllo sul
valore scritto (`write_value`/`release_value`/`checked_value`/`unchecked_value`), non per
`on_value` (confronto, resta sul solo `data_type`). Le dodici eccezioni di `casa-locale`
(`ECCEZIONI_NOTE` in `validate.rs`) sono **tolte**, non lasciate morte: con `write_data_type:
string` dichiarato sui quattro tag delle tapparelle, il test `i_template_non_hanno_errori` passa
senza più bisogno di elencarle — prova diretta che il campo risolve i dodici casi.

Un chiarimento sul dove, non scontato dal piano: il campo vive nella scheda Tags dell'editor
(riga avanzata, accanto al gemello `write_min_role`), **non** nel pannello sorgenti MQTT dove
vive `publish_topic` — `write_data_type` è su `TagDef`, universale per qualunque sorgente. Lo
schema per l'assistente IA (`TAG_FIELDS`/`schema_tag`) si è rigenerato da solo dai commenti doc
di `TagDef`, nessuna modifica a mano; stesso trattamento di `write_min_role`: nel vocabolario per
dichiarare un tag nuovo, non nell'elenco minimale di `elenca_tag`.

Difetto trovato e corretto per strada: il CSV-import dei tag (`router.rs`) non compilava più
dopo il nuovo campo — mancava l'inizializzazione. Trovato da `cargo check`, non da un test.

Verificato dal vivo: round-trip YAML → API su un'istanza di prova con `casa-locale`, screenshot
dell'editor con "Tipo in scrittura: Stringa" sulla riga di `shutter.garage`. Gate pieno verde
(workspace intero, tsc/build/348 vitest, 17/17 guardie). Scheda archiviata in
`docs/history/OPEN_QUESTIONS-chiuse.md`, piano in `docs/archive/2026-09-12-q29-tag-due-tipi.md`.

**Restano "pronte" da costruire**: Q36 (sessione vera nel client LVGL — la più grande),
Q16/Q45/Q49/Q53. Restano piani "da fare" non derivati da Q-xx: `ruolo-minimo-avviso-noauth`,
`f7-residui-minori`, `casamauro-arricchimento-demo`, più la Parte B di F5.3x (verifica dal vivo
della parità LVGL sul TC620, sbloccata dalla 2.7.3, non ancora affrontata).

## ▶ Riprendere da qui — Q28 mergiata, cinque decisioni Q-xx più due verifiche chiuse in un ciclo `/riprendi` (2026-09-12)

Ciclo `/riprendi` ripreso dopo il precedente (2.7.3/T-70). Nessun ramo obsoleto da pulire (solo
`main` in locale su questa macchina). Prima chiusi **Q31** e **Q46** (verifiche dal vivo, vedi
sotto), poi scelto **Q28** come piano da costruire.

**Q28 — bar_chart a scala per serie, fuori da `stacked`**: su `main` (`f8e7fc6`), squash-merge
confermato. Grouped/affiancate passa a scala per serie (`bar_series[i].min/max`, default `0..100`
fisso, come LVGL ha sempre avuto); `stacked` resta a scala condivisa. **LVGL non ha richiesto
alcuna modifica** — il default e i campi esistevano già in `model.rs`/`lvgl_render.rs`, tutto il
lavoro è stato in `sws-editor`. Due dettagli emersi riverificando il codice prima di scrivere,
confermati col maintainer: lo **zero per-barra** (ogni barra affiancata calcola il proprio zero
dalla propria scala, non da uno condiviso — necessario per correttezza, non una scelta), e le
**tacche numerate** spente con lo stesso criterio già usato per le soglie (solo a scala comune fra
le serie). Verificato dal vivo con un'istanza di prova isolata: screenshot browser + istantanea
`sws-lvgl-viewer --istantanea` sulla stessa pagina (tre serie, due a default e una a 0..500)
mostrano le stesse proporzioni relative nei due motori. Gate pieno verde. Scheda archiviata in
`docs/history/OPEN_QUESTIONS-chiuse.md`, piano in `docs/archive/2026-09-12-q28-scala-bar-chart.md`.

**Q31 e Q46 — due verifiche dal vivo, chiuse senza codice**: entrambe erano "decisa e realizzata,
manca solo la conferma a schermo". Fatte con istanze di prova isolate (mai toccata l'istanza
dell'editor su :8460):
- **Q31** (chat con runtime remoto collegato): due runtime di prova (un "device" e un "editor"
  collegato ad esso), un browser vero. Confermati tutti e quattro i punti del piano — l'avviso
  «progetto locale» compare, il socket `/ws/ai` resta locale (mai `/ws/remote/ai`), nessun
  404/loop, la proposta della chat cita il progetto locale e non quello del device.
- **Q46** (`browse-dirs`/`mkdir` dentro `projects_root`): unit test verdi + istanza di prova con
  un link simbolico che punta fuori dalla radice — ogni tentativo di fuga respinto (400), una
  `mkdir` legittima riesce. Corretto per strada un commento ormai falso in `projects.rs:1211`.

Entrambe archiviate in `docs/history/OPEN_QUESTIONS-chiuse.md`, piani spostati in `docs/archive/`.

**Restano "pronte" da costruire**: Q29 (`write_data_type`), Q36 (sessione vera nel client LVGL —
la più grande, decisa nella sessione precedente), Q16/Q45/Q49/Q53. Restano piani "da fare" non
derivati da Q-xx: `ruolo-minimo-avviso-noauth`, `f7-residui-minori`, `casamauro-arricchimento-demo`,
più la Parte B di F5.3x (verifica dal vivo della parità LVGL sul TC620, ora sbloccata dalla
2.7.3, non ancora affrontata).

## ▶ Riprendere da qui — 2.7.3 pubblicata e installata sul TC620, T-70 confermato dal vivo (2026-09-12)

Chiuso il blocco della sezione precedente. Versione **2.7.3** taggata (`main`, `1caeb3b`..`da100f8`
inclusi nel bump, tag git `2.7.3`) e pubblicata su `ghcr.io/soligolab/sws-runtime:2.7.3-arm64`
(cross-build Q53, senza SDK Pixsys — solo podman + qemu-aarch64, già presenti su questa
macchina). Installata su `tc620-a-p3-c6-07aff9.local` via `install-container.sh --pull` (SSH,
autorizzato dal maintainer per questa sessione).

**T-70 confermato anche su hardware vero**, non solo in locale: `runtime_version: "2.7.3"`,
`xy_series` sopravvive al round-trip sul progetto reale (`collaudo-xy-plot`, lasciato dal
maintainer sul dispositivo), `GET /api/history/xy` risponde con 1045 punti reali del backfill.
Il blocco di ieri (firmware vecchio che scartava `xy_series` in silenzio) è risolto.

**Attenzione — build container non del tutto pulita**: durante la pubblicazione la cache di
podman ha riusato il binario del primo tentativo (taggato erroneamente 2.7.2 per un bump di
versione avvenuto a metà build) invece di ricompilare; verificato con `podman run --entrypoint
... --version` che il binario avesse comunque 2.7.3 e con `grep` sul binario che contenesse
`history/xy` prima di pubblicare — ma è stato un controllo a posteriori, non una garanzia
strutturale. Da tenere a mente: bumpare la versione **prima** di lanciare `build_container.sh`,
mai a build in corso.

**Questo sblocca anche la Parte B** (verifica dal vivo della parità LVGL) dello stesso piano —
il dispositivo ha ora un binario aggiornato. Non ancora affrontata in questa sessione.

## ▶ Riprendere da qui — T-70 Parte A su `main`, Parte B bloccata sul dispositivo (2026-09-12)

**T-70/F5.3x — xy_plot multi-coppia con backfill, Parte A**: su `main` (`262c17c`), non
pushato. Schema `xy_series[]` (tre posti: TS, `synoptic.rs`, `model.rs` LVGL), migrazione
automatica dal formato legacy (stesso taglio di `trend_tags`), nuovo `GET /api/history/xy`
con merge a riempimento (`sws_historian::merge_xy`, non un join — due tag storicizzati
indipendentemente non hanno timestamp in comune), rendering multi-serie su web e LVGL,
pannello proprietà con editor per l'array di coppie. Gate pieno verde (cargo check/test/
clippy/fmt, pnpm build+tsc, 469 test Rust). Dettaglio nel piano
`docs/archive/2026-09-12-F5.3x-xy-plot-e-verifica-lvgl.md`.

Verificato dal vivo (API + istantanea LVGL), **non sul TC620**: il dispositivo gira ancora il
firmware precedente, che non conosce `xy_series` e lo scarta in silenzio — un progetto
migrato ci arriva senza coppia, il grafico resta vuoto. Non è un difetto del codice, è un
disallineamento firmware/progetto. Riprovare quando il dispositivo avrà un binario
aggiornato (serve una build/deploy del runtime per aarch64, non il solo deploy di progetto).

Nel mezzo, tre pacchetti `-dev` mancanti dopo l'upgrade a **Ubuntu 26.04.1 LTS** su questa
macchina (`python3.14-dev`, `libsdl2-dev`, `libfreetype-dev` — quest'ultimi due già elencati
in `docs/YOCTO_CROSSCOMPILE.md` punto 6, scoperti a build fallite invece che da lì). Ora c'è
`./scripts/install_dev_prereqs.sh` (su `main`, `bac9afb`) per verificarli/installarli tutti
insieme la prossima volta.

**Rami locali da proporre in cancellazione** (lavoro già confluito in `main` via squash):
`feat/T-70-xy-history-merge`, `feat/T-70-xy-plot-multi-coppia` — non cancellati senza un sì
esplicito del maintainer (regola di `CLAUDE.md`).

**Prossima sessione**: **Parte B** dello stesso piano (verifica dal vivo della parità LVGL)
resta l'unico lavoro vivo in `docs/plans/` — ma condivide il blocco di cui sopra: serve un
binario aggiornato sul TC620 prima di poterla fare per davvero. Valutare se vale la pena
affrontare prima quel passo (build/deploy del runtime aarch64) come lavoro a sé.

## ▶ Riprendere da qui — collaudo "gli occhi della chat" chiuso (2026-09-12)

Ciclo `/riprendi` di inizio sessione su "ufficio". Puliti dieci rami locali confermati superati
(contenuto già su `main` sotto altro nome — `fix/mqtt-topic-vuoto`,
`salvataggio-main-2026-09-09`, `test/validazione-2026-09-06`, `feat/Q41-risorse-chat`,
`fix/Q37-cornice-lvgl`, `fix/Q38-ratio-materializza`, `fix/Q17-ricette-soglia`,
`fix/Q42-scaling-script`, `fix/Q27-tipo-in-scrittura`, `fix/revisione-documenti`).

**Nel mezzo, un problema di ambiente non di codice**: la macchina ha concluso un avanzamento a
**Ubuntu 26.04.1 LTS** durante la sessione (riavvio a metà). `python3` di sistema è passato
alla 3.14 e mancava `python3.14-dev` (niente header/symlink per il link di
`sws-pyscript`/pyo3): `cargo build -p sws-runtime` falliva con `unable to find library
-lpython3.14`. `python3.13`, usato come ripiego transitorio, è stato rimosso dall'upgrade
stesso. **Rimedio definitivo**: `sudo apt install -y python3.14-dev` (lanciato dal maintainer,
non da questa sessione — nessun permesso per `sudo`, anche a voce). Dopo l'installazione la
build torna pulita senza alcuna variabile d'ambiente.

**Il collaudo vero è riuscito.** `docs/archive/2026-09-12-collaudo-occhi-chat.md` (il residuo
reale di T-51/fase 3 — non "i passi 3-6" di `docs/plans/README.md`, nota datata corretta nello
stesso giro): progetto scratch dal template `demo-items-lvgl`, chat staccata nella sua
finestra, richiesta che obbligava `istantanea_pagina` sulla pagina «Grafici e tabelle».
L'assistente (Kimi, chiave già configurata su questa macchina) ha chiamato **davvero**
`istantanea_pagina` + `leggi_pagina` + `schema_oggetto`, e la risposta cita dettagli concreti e
verificabili — i colori esadecimali dichiarati delle tre serie, le soglie a 70/90 disegnate
correttamente — non genericità: il percorso HTTP e il blocco immagine, scritti ma mai
esercitati, funzionano nella chat staccata con un modello vero. **Chiude il residuo di
T-51/fase 3.**

Osservazione emersa, **non un difetto confermato**: l'assistente ha notato le tre barre del
`bar_chart` identiche (stessa altezza, blu scuro) invece che colorate per serie, ma l'ha
segnalato con la cautela giusta. Verificato nel codice (`lvgl_render.rs`, `render_bar_chart`/
`update_bar_chart`): a valore 0 l'indicatore colorato è invisibile e si vede solo il track di
sfondo (stile di tema, non colorato) — comportamento atteso per un bar_chart a zero, non un
bug. I tag del banco di prova partono tutti a 0 per il limite già noto dell'istantanea
usa-e-getta (`docs/HOWTO.md` §6: "non si collega al campo"). Da riverificare con dati vivi solo
se un giorno serve togliersi il dubbio del tutto — il maintainer ha scelto di non farlo ora.

Progetto scratch chiuso e cancellato. **Istanza di prova lasciata accesa su :8460** (permesso
allargato dal maintainer: su "ufficio" si può riavviare da sola quando serve, senza chiedere
ogni volta — resta comunque una macchina di test, non toccare i progetti già dentro).

**Prossima sessione**: decidere se archiviare `docs/archive/2026-08-31-chat-ai-nelleditor.md`
(il residuo che restava — Fase 4, server MCP autonomo — è esplicitamente fuori scope per ora) e
`docs/archive/2026-09-12-collaudo-occhi-chat.md` (chiuso). Nessun'altra cosa lasciata a metà.

## ▶ Riprendere da qui — chiusura della sessione dell'11-09-2026

**`main` è a `origin/main`, working tree pulito, in locale resta il solo ramo
`backup/main-pre-riscrittura-2026-09-09`.** A casa: `./scripts/session_start.sh` vedrà `main`
indietro e proporrà il `pull` — è il caso normale, non la divergenza del 09-09.

La giornata, in ordine: T-57 (pannello appena installato che rifiutava la connessione) → **gli
utenti appartengono al progetto** (rovesciata la decisione del 2026-07-30) → i 19 piani conclusi in
`docs/archive/` → `alarm_banner` che divergeva fra i due motori → la via di fuga STOP con la sua
guardia → **T-56 + T-55** (i due pannelli dell'editor) → il pannello destro a gruppi → **T-53**
(waypoint sul canvas) → **T-68** (credenziali del dispositivo) → **T-58** (motore di rendering
dall'IDE). Tutto mergiato, pushato e collaudato dal maintainer.

### Quello che resta da fare, in ordine di valore

1. **T-59 — referto di compatibilità LVGL**, la traccia più grossa e quella che il maintainer ha
   chiamato interessante. Decisione già presa: **lo si chiede al motore vero**, non a una lista di
   limiti scritta a parte. `istantanea.rs` fa già tutto il lavoro pesante; manca una costante e un
   giro sulle pagine. Oggi l'avviso della conversione verso LVGL è generico, ed è il suo posto.
2. **T-69 — il Python di progetto non sa che ora è.** Appena registrata, con le otto affermazioni
   dell'assistente IA riverificate: sette reggono, **una no** (i parametri si passano già). La
   cosa che sbloccherebbe davvero è `delta_ms` nella sandbox, perché rende la logica indipendente
   dalla cadenza del trigger.
3. Le altre otto tracce dall'HOWTO (T-60…T-67) e **T-54** (il log staccato), l'unica delle
   richieste del 10-09 rimasta intatta.

### Tre cose imparate oggi che vale la pena non ridimenticare

- **Tre difetti su tre avevano la stessa forma**: dire una cosa e averne costruita un'altra. Il
  `Provider` dei gruppi dichiarato e mai fornito; il tracciato del percorso che «diventa inerte» in
  cattura e invece spariva; il selettore annunciato in una scheda di Configurazione che non esiste.
  I test provavano le due metà e nessuno il punto in cui si incontrano.
- Per questo `check_target_progetto.sh` prova la **catena intera** — rotta → `project.yaml` →
  `display-target` — e non i pezzi: è lì che un cablaggio dimenticato non si vede, perché la rotta
  risponde 204 e il file cambia lo stesso.
- Il test d'inventario del pannello proprietà **ha smesso di funzionare in silenzio** (apriva le
  sezioni con un evento nativo fuori da `act()`) e continuava a passare confrontando un inventario
  dimezzato con sé stesso. Un aiutante di test che fallisce in silenzio è peggio di nessun test.

## ▶ Da fare nella prossima sessione

### ⏱ T-69 — il Python di progetto non sa che ora è, e non può avere una cadenza sua (2026-09-11)

Il maintainer ha provato a farsi scrivere dall'assistente IA una rampa ciclica 0→100→0 con periodo
in decimi di secondo, e l'assistente si è fermato elencando i limiti. **Ho riverificato tutte e
otto le affermazioni nel codice**: sette reggono, una no — ed è quella che avrebbe fatto perdere
più tempo a chi apre il piano.

**Quello che blocca davvero:**

1. **Niente tempo dentro gli script.** L'API esposta è `tags.read`, `tags.write` e
   `send_telegram`, e basta (`sws-pyscript/src/lib.rs:572-577`, metodi a `:204-283`). Nessun
   orologio, nessun uptime, nessun «quanto è passato dall'ultima volta». Una rampa temporizzata
   **non è esprimibile**: lo script può solo avanzare di un passo, la cadenza la deve dare altro.
2. **Il trigger `interval` è in secondi interi** — `Interval { interval_s: u64 }`
   (`sws-core/src/project.rs:833`). Minimo 1 s, risoluzione 1 s: un `time_tick` sotto i 10 decimi
   non è generabile. `cron` sta più in alto ancora.
3. **Nessun generatore nativo** di rampa/onda/impulso sui tag, e nessun tipo di tag «generatore»:
   un tag con `expression` (`project.rs:48`) è calcolato, non animato.
4. **Le funzioni di progetto non hanno un trigger proprio**, e uno script globale **non può
   chiamarle**: l'unico modo di eseguirle è `on_press_fn`/`on_release_fn` da un oggetto o
   `POST /api/script/run/:name` (`router.rs:470`). Quindi la stessa logica va duplicata, o la
   periodicità arriva da fuori.
5. **Nessuno stato ritenuto per script**: per ricordare la direzione della rampa servono tag di
   servizio, che finiscono nell'elenco insieme a quelli d'impianto.
6. **Timeout di 5 s** (`SWS_SCRIPT_TIMEOUT_MS`, `sws-pyscript/src/lib.rs:5`): occupare il tempo con
   un ciclo non è una via d'uscita.
7. **Il Python non si prova davvero in IDE**: la verifica compila e non esegue, e **RestrictedPython
   è opzionale** — dove non è installato gli script girano con i builtin pieni
   (`lib.rs:339-344`). Quindi il divieto di `import` vale sul dispositivo ma non necessariamente
   dove si sviluppa: una differenza fra le due macchine che oggi non si vede.

⚠️ **L'ottava affermazione è sbagliata, e va corretta prima che diventi un requisito.** L'assistente
ha detto «`params[]` esiste ma non è chiaro come si passano i valori». **Si passano, e funziona
già**: `__sws_args__` viene iniettato come variabili globali dello script (`lib.rs:163-167`), il
chiamante API lo manda in `{"args": {…}}` (`RunBody`, `router.rs:4250`) e un oggetto in pagina lo
manda in `on_press_args` (`SvgCanvas.tsx:1741`). Il difetto **non è il meccanismo, è che non si
trova**: né la documentazione né l'IDE lo dicono abbastanza da permettere a chi guarda il progetto
di scoprirlo. Rimedio piccolo, non una funzione nuova.

**Cosa sbloccherebbe il caso, in ordine di resa** (dall'assistente, e le prime due mi paiono
giuste anche a me):

- **Un orologio in sola lettura nella sandbox**: `now_ms`, `uptime_ms` e soprattutto `delta_ms`
  dall'invocazione precedente. Con `delta_ms` la rampa si scrive in cinque righe **e diventa
  indipendente dalla cadenza del trigger** — che è la proprietà che conta: la logica smette di
  dipendere da quanto spesso qualcuno la chiama.
- **`interval_ms`** (o `interval_s` frazionario) sugli script globali.
- Un **tipo di tag «generatore»** nativo (rampa/triangolo/quadra) con periodo, limiti e
  abilitazione: coprirebbe anche tutti i collaudi senza impianto.
- Poter **chiamare una funzione di progetto da uno script globale**, e/o dare un trigger alle
  funzioni.
- **Stato ritenuto per script**, per non sporcare l'elenco tag con variabili d'appoggio.
- **Far trovare il passaggio dei parametri** (documentazione + IDE) — non è da implementare, è da
  mostrare.

**Quello che si può già fare oggi**, se serve prima: script globale con `interval_s: 1` che avanza
la rampa di `(limite_up - limite_down)/N` al secondo, con `time_tick` letto in decimi ma arrotondato
al secondo, e il limite scritto nel commento del codice.

### 📋 Dieci tracce dall'HOWTO — T-58…T-67 (2026-09-11)

`docs/HOWTO.md` è cresciuto a 14 capitoli, uno per ogni «come faccio a…» posto al vivo. Riletti
tutti insieme con una domanda sola — **«perché devo farlo a mano?»** — dieci hanno prodotto una
traccia. Ogni capitolo la nomina in coda, così il rimando vale nei due sensi.

Quattro capitoli **non** producono niente ed è giusto così, altrimenti qualcuno ci ritorna: §3
(certificato), §7 (chiave IA), §12 (installazione) e §13 (lista dispositivi) toccano hardware,
credenziali o scelte umane — o sono già diventati funzioni.

| # | Traccia | Costa oggi | Dove guardare |
|---|---|---|---|
| **T-58** | ✅ **FATTO** l'11-09-2026 — il target si cambia dal pannello destro, sezione «IMPOSTAZIONI PROGETTO» |
| **T-59** | Referto di compatibilità LVGL, chiesto al motore | «apri ogni pagina e guardala sul pannello» | `istantanea.rs:429` (`note_utili`), `main.rs:311-330` del viewer |
| **T-60** | Una fonte di verità sola su cosa il pannello disegna | quattro copie tenute insieme da quattro guardie | `lvgl_render.rs:68`, `LeftPanel.tsx:612`, `check_lvgl_types.sh` |
| **T-61** | L'archivio di release dice da quale ramo viene | due `mv` rituali a ogni prova su ramo | HOWTO §10; il nome dipende da `version`, non dal ramo |
| **T-62** | «Mostrami questa pagina come la disegna il pannello», nell'IDE | 4-5 comandi a scatto | `istantanea.rs` fa già tutto, per l'assistente |
| **T-63** | Una guardia di parità di rendering riusabile | 30-60 min riscritti da capo a ogni sospetto | `check_fuori_pagina_lvgl.sh` è l'esempio da parametrizzare |
| **T-64** | Dopo «dimentica la chiave», il software prova se entra | un giro di deploy perso se si sbaglia l'ordine | `sonda-dispositivo.sh` esiste e nessuno la lancia lì |
| **T-65** | `session_start.sh` dice stato della CI e spazio su disco | la CI è stata rossa **per mesi** senza che nessuno leggesse | `gh run list --limit 1`, `df -h` |
| **T-66** | Un lock negli script di build | è già costato una build di 51 minuti | `scripts/build_container*.sh` |
| **T-67** | Riscrivere HOWTO §1 | descrive un `podman run` che oggi è una quadlet | `sws-lvgl-viewer.container`, Q25 |

**Le tre della conversione, in dettaglio, perché sono legate.**

**T-58** è la più piccola e sblocca le altre. `PUT /api/project/target` accanto a
`/api/project/page-layout`, stesso genere di campo, più un selettore nel **pannello destro**, sezione
«IMPOSTAZIONI PROGETTO», accanto alle impostazioni di pagina: è lì che vivono già le cose di livello
progetto, e tenerne due case sarebbe il modo di farle divergere. ⚠️ Il piano diceva «Configurazione →
Progetto», ma **quella voce non esiste**: `ConfigView` ha sedici schede e nessuna è «Progetto».
Prima `target.kind` era letto in **un punto solo** dell'editor (`LeftPanel.tsx:668`) e non si vedeva
da nessuna parte. Passando dalla rotta **sparisce la trappola**: il progetto in memoria si aggiorna
e `display_target::publish` riscrive `display-target` da sé.

**T-59** è il referto **chiesto al motore vero** (decisione del maintainer). Attenzione a una cosa
che ribalta l'idea ovvia: `SUPPORTED_TYPES` contiene **già tutti e 35 i tipi**, quindi un referto
costruito sul *tipo* direbbe sempre «zero problemi» — mentirebbe per omissione. Le incompatibilità
vere sono a livello di **campo e valore** (`bar_orientation: horizontal`, `pie_mode` ≠ donut,
`symbol_id: custom:*`, le immagini PNG, `button_action` che sul pannello non fa nulla) e sono già
tutte nei `bail!` e nei «gap dichiarato». Il referto **esiste già**: il viewer stampa
`non supportati/ignorati (N)` a ogni pagina, e `istantanea.rs` sa già avviare un runtime usa e getta
e filtrare lo stderr utile — manca una costante e un giro sulle pagine. La finestra da copiare è
«Verifica collegamenti» (`LinkReportModal`), che ha già il pulsante «Vai» che salta alla pagina e
seleziona l'oggetto.

**T-60** è quella che rende inutili le altre due se fatta male: se il referto diventasse una lista
di limiti scritta a mano sarebbe la **quinta** copia della verità sul motore, e il giorno che il
motore cambia il referto mente.

⚠️ **Dieci tracce sono un debito dichiarato, non pagato.** Il valore è che smettano di essere
invisibili dentro una ricetta; il rischio è che questa sezione diventi un cimitero. Quelle che non
si faranno mai è meglio cancellarle che lasciarle a fare numero.


### ✅ T-68 — il Deploy dalla scheda Dispositivi non aveva credenziali da usare — **FATTO** (2026-09-11)

Segnalato dal maintainer provando: «Connetti» riesce, e subito dopo **Deploy** risponde
`✗ Login target fallito: 429 Too Many Requests`. La domanda che l'accompagna è quella giusta:
«come faccio il deploy qua se non posso inserire le credenziali?». **Oggi non puoi.**

Quattro cose, in fila, che si sono sommate:

1. **Un dispositivo registrato dal discovery nasce senza utente.** `dispositivoDaRete` e
   `dispositivoDaRuntime` (`dispositiviRegistrati.ts:72,78`) mettono `user: ""` — giustamente, chi
   fa il discovery non sa come è configurato quel pannello.
2. **E non c'è modo di aggiungerlo dopo.** Il campo password nella riga compare solo se
   `mancaPassword`, che è `!!d.user && …` (`ConfigView.tsx:10118`): con l'utente vuoto è **sempre
   falso**, quindi il campo non appare mai. La riga non mostra nemmeno **quale** utente è
   registrato, quindi non si vede che è vuoto. L'unica via è cancellare il dispositivo e
   riaggiungerlo dal modulo in basso, che i campi ce li ha.
3. **Il deploy fa comunque il login**, con utente e password vuoti
   (`deployToTarget`, `ConfigView.tsx:9840-9845`) — e non ha la lezione di T-57: su un pannello
   **senza utenti** il login non serve affatto, e fallisce comunque perché quell'utente non esiste.
   È la stessa divergenza già vista oggi fra i due percorsi di deploy: questo è un secondo deploy,
   scritto nel browser, separato da `remote_deploy`.
4. **I tentativi falliti bloccano l'account.** Cinque in 60 s (`main.rs:425-432`) e scatta il
   lockout; e «*while already locked: extend lockout on every new attempt*»
   (`sws-auth/src/lib.rs:772`) — quindi **riprovare lo tiene bloccato**. Il messaggio dice solo
   «429 Too Many Requests», che non spiega né la causa né che basta aspettare un minuto **senza**
   ritentare.

Da fare: rendere modificabili utente e password di un dispositivo già in lista (e mostrarli nella
riga); far saltare il login al deploy quando il dispositivo dichiara `auth_required: false`, come
fa già «Connetti»; e tradurre il 429 in una frase che dica di aspettare **senza** ritentare. Da
valutare se questo secondo percorso di deploy debba esistere o confluire in `remote_deploy`.

**Nel frattempo**, per sbloccarsi: cancellare il dispositivo e riaggiungerlo dal modulo
«Aggiungi dispositivo» compilando Utente SWS e password, oppure usare «Deploy progetto attivo»
nella sezione Runtime, che passa dall'altro percorso. Il lockout si scioglie da sé in 60 s se non
si ritenta.

**Fatto l'11-09-2026**, ramo `fix/T-68-credenziali-dispositivi`. I punti 1-4 sono chiusi:
l'utente ha una colonna sua nella riga, modificabile, col bordo giallo quando manca — e cambiarlo
scarta la password in memoria, che è quella *di quell'utente*; il deploy guarda `auth_required` in
`/api/system` e su un pannello senza utenti non fa il login né manda l'header; con le credenziali
davvero mancanti non tenta affatto, perché un login a vuoto è un fallimento sicuro su un budget di
cinque; e il 429 ora dice quanto aspettare e **di non riprovare**, che è la cosa che dal codice di
stato non si indovina.

Le decisioni stanno in `src/config/credenzialiDispositivo.ts` con 11 test: quando serve il login
(«non lo so» vale prudenza, si prova) e come si spiega un rifiuto.

⚠️ **Resta aperta la domanda più grossa**, di proposito: se questo **secondo percorso di deploy** —
scritto nel browser, separato da `remote_deploy` — debba esistere o confluire. Due implementazioni
della stessa operazione sono il modo in cui si diverge, e oggi divergono già: `remote_deploy` ha la
casella «Sostituisci anche gli utenti» e la conferma 428, questo no.

**Da provare a mano**: dispositivo preso dal discovery → scrivere l'utente nella riga → Deploy. E
su un pannello appena installato senza utenti, il deploy deve partire **senza** chiedere nulla.


### 🔌 La scheda Dispositivi registrati: tre asperità tolte (2026-09-11)

Viste dal maintainer provandola.

- **L'URL preferisce il nome mDNS.** In lista finiva l'indirizzo (`http://192.168.1.61:8444`) col
  nome `.local` lì accanto e inutilizzato. L'indirizzo lo assegna il DHCP e cambia; il nome segue
  il dispositivo, e una lista registrata per indirizzo invecchia da sola senza che nessuno se ne
  accorga finché «Connetti» non risponde più. `preferisciMdns` sostituisce il solo host numerico
  IPv4: un dispositivo che annuncia già un nome suo lo tiene.
- **«Utente» e «password» non dicevano quali fossero**: sono le credenziali applicative SWS, non
  quelle SSH. Ora si chiamano così e portano la stessa riga di spiegazione di T-57 — era proprio
  la confusione che T-57 aveva tolto altrove, in un pannello che allora non era stato guardato.
- **«Connetti» non rispondeva**: un fallimento finiva in `console.warn`. Ora dice «Connessione…»
  mentre lavora, l'esito compare sotto la tabella in verde o rosso col motivo, e sul dispositivo
  connesso il pulsante diventa **Disconnetti** verde — solo per quello a cui si è davvero
  connessi, non per tutti quando una connessione è aperta da qualche parte.


### 🎨 Il pannello destro prende la forma di quello sinistro — **su `main`** (2026-09-11)

Seguito di T-56, chiesto dal maintainer dopo la prova rapida: «completerei l'IDE con il menù a
destra nello stile di quello sinistro». Le sezioni canoniche si raccolgono in **cinque** gruppi
(🧩 Oggetto, 🅣 Testo, 📊 Dato, ⚡ Comportamento, 👁 Resa) e se ne vede uno per volta, con la stessa
barra di icone del pannello sinistro — `BarraIcone` è ora un componente solo in `stilePannelli`,
`lato` decide da che parte cade il bordo.

Due aggiunte chieste guardando il pannello nuovo: **«Testo» ha una scheda sua** (è il blocco più
fitto e su un `text` soffocava il resto) ed è l'unico gruppo che non vale per tutti i tipi — cinque
icone su un testo, quattro altrove, perché una scheda vuota è peggio di una assente; **«Identità»
e «Posizione e dimensioni» sono una sezione sola** con le etichette a fianco dei campi invece che
sopra, circa 70 px recuperati.

Scelte prese in corsa, tutte scritte nel codice: «Elimina oggetto» resta nel solo gruppo Oggetto
(in gruppi corti finirebbe sotto il pollice in tutti e quattro); la barra non compare con la
selezione multipla né su una cella di griglia, e quella decisione è una funzione pura
(`barraGruppiVisibile`) perché le condizioni sulla griglia vivono in due punti; le sezioni fuori
gruppo rendono `null` invece di nascondersi col CSS.

**Il criterio di accettazione è stato rispettato**: il test d'inventario ora gira i quattro gruppi
e `tests/fixtures/campiPannelloProprieta.json` è rimasto **byte-identico** — ogni sezione è finita
in un gruppo, e in uno solo. Provato rosso assegnando una sezione a un gruppo inesistente.
⚠️ **Un difetto trovato dal maintainer e la lacuna che l'ha lasciato passare.** Alla prima stesura
il `Provider` del contesto non c'era: la barra si illuminava, il titolo cambiava da OGGETTO a DATO,
e sotto restavano le sezioni del gruppo Oggetto perché `CollapsibleSection` leggeva il valore di
default. Il contesto aveva **due consumatori e zero fornitori**. Nessun test se n'era accorto: quello
dell'inventario **fornisce lui** il contesto per girare i gruppi, quindi provava l'assegnazione
delle sezioni e non il cablaggio; gli altri provavano funzioni pure e la barra isolata. Nessuno
guardava il punto in cui le due metà si incontrano. Il guscio è diventato un componente,
`PannelloDestro`, con il `Provider` dentro, e tre test nuovi con un figlio-spia — provati rossi
rimettendo il difetto.

Gate: tsc, eslint, 299 vitest, `pnpm build`, 17/17 guardie statiche.

**Da provare a mano**: le quattro icone e la scelta che sopravvive al ricaricamento; su
`rect`/`text`/`trend`/`symbol`/`grid` girando i gruppi si ritrovano tutte le sezioni di prima;
selezione multipla, cella di griglia e nessuna selezione senza barra; tema chiaro e scuro;
larghezza ancora regolabile; pagina bloccata che disabilita ancora tutto.

⚠️ **Una guardia statica è fallita una volta sola e non si è più ripetuta**: `check_static.sh` ha
dato `check_demo_templates` come «non classificata» pur essendo in `STATICHE`, subito dopo un
`pnpm build`; tre esecuzioni successive sono verdi. Non l'ho inseguita perché non l'ho riprodotta —
se ricapita, vale la pena guardarci.


### ✅ La giornata dell'11-09 è su `main`, in sei commit (2026-09-11)

**Pulizia dei rami, stesso giorno.** Cancellati gli undici rami il cui contenuto era già in `main`,
dopo tre verifiche: nessun file esclusivo, contenuto identico al rispettivo commit di squash, e —
per i piani, che nel frattempo si erano spostati in `docs/archive/` — confronto riga per riga fra la
versione sul ramo e quella archiviata (zero righe perse; le tre che ho ampliato sono
soprainsiemi esatti). Le punte, se un giorno servissero:

| Ramo | Punta |
|---|---|
| `docs/lvgl-default` | `f2c59588` |
| `fix/ci-librerie-di-sistema` | `071861a0` |
| `fix/ci-sbom` | `bf46d06e` |
| `fix/riepilogo-senza-root` | `a98abac7` |
| `fix/ci-toolchain` | `8d16718f` |
| `fix/etichetta-os-doppia` | `2ec42344` |
| `feat/Q48-installa-dalla-welcome` | `21664404` |
| `feat/Q50-dispositivi-sul-server` | `28baefcd` |
| `feat/Q51-Q52-installa-guidata` | `bfa0bd47` |
| `feat/Q53-crossbuild-arm64` | `0079cf67` |
| `feat/T-57-credenziali-sws-vs-ssh` | `c4084cfe` |
| `feat/utenti-nel-progetto` | `9d2eb119` |
| `main-pre-merge-2026-09-11` | `afbbbc43` |
| `feat/T-56-pannello-destro` | `6ef970ff` |
| `feat/T-53-waypoint-sul-canvas` | `5ef99e72` |
| `fix/T-68-credenziali-dispositivi` | `b938f675` |
| `feat/T-58-target-dall-ide` | `3569f9ed` |

⚠️ **Quei rami non andavano mergiati, solo cancellati**, ed è il motivo per cui li ho provati in un
worktree isolato prima di decidere: sono più vecchi di `main`, e un merge «per sicurezza» avrebbe
riportato indietro il codice. Misurato: `feat/Q50` avrebbe **tolto** `data_path` da `deviceProbe`,
arrivato dopo con Q53. E tutti tengono ancora i piani al vecchio percorso `docs/plans/`: mergiarne
uno avrebbe fatto ricomparire venti file accanto ai loro gemelli in `docs/archive/`.

**Tenuto un ramo solo**: `backup/main-pre-riscrittura-2026-09-09` — l'unica copia della storia dei
15 commit usciti come `pixsysedp`; su `origin` è stata force-pushata via. Ha un file che `main` non
ha più (`sws-web/src/deploy.rs`, rimosso da Q48). **Non si tocca.**

Dopo il push sono stati cancellati anche gli altri, che il maintainer teneva come rete:
`feat/utenti-nel-progetto` (`9d2eb119`, i 13 commit originali prima della ricostruzione in sei),
`main-pre-merge-2026-09-11` (`afbbbc43`, la punta di `main` prima di quel merge) e
`feat/T-56-pannello-destro` (`6ef970ff`, il pannello destro e la scheda Dispositivi, ricostruiti in
tre commit). Le punte sono tutte nella tabella qui sopra: un ramo cancellato prima o poi sparisce
anche dal reflog.

**Alla sera dell'11-09-2026 `main` è a `e6ff656e`, allineato a `origin/main`, e in locale resta il
solo ramo di backup.**

Il lavoro era cresciuto tutto su `feat/utenti-nel-progetto`, in sequenza. Invece di impacchettarlo
in un `merge --squash` solo, è stato **ricostruito su `main` come sei commit distinti**, uno per
lavoro, ognuno con l'albero esatto del punto corrispondente del ramo (verificato: i sei alberi
coincidono con quelli del ramo, e la punta di `main` coincide con la punta del ramo — nessun file
perso o aggiunto):

| Commit | Lavoro |
|---|---|
| `fdc7d63f` | T-57 — il pannello appena installato rifiutava la connessione |
| `64c1b0db` | gli utenti appartengono al progetto |
| `80fc4e3d` | i 19 piani conclusi escono da `docs/plans/` |
| `8ff30255` | `alarm_banner` divergeva fra browser e pannello (chiude l'audit 2026-08-06) |
| `0367ddfe` | la via di fuga STOP ha una guardia |
| `bd26c74f` | T-56 + T-55 — i due pannelli dell'editor |

Gate su `main` dopo il merge: `cargo fmt/clippy -D warnings`, 26 suite Rust verdi, 275 vitest,
tsc, eslint, `pnpm build`, 17/17 guardie statiche.

**Pushato** l'11-09-2026 in fast-forward, `afbbbc43..1d3f3997` (otto commit, i sei più due meta);
locale e `origin/main` verificati allineati dopo il fetch.

**Resta da collaudare a mano** (il maintainer ha fatto solo una prova rapida dell'editor): il
deploy con e senza la casella utenti, la conferma 428 che non deve ripartire in ciclo, le sei viste
del pannello sinistro, le sezioni canoniche su `rect`/`text`/`trend`/`symbol`/`grid`, e sul
pannello un allarme rientrato **non** confermato, che deve restare nella barra LVGL.


### 🛟 La via di fuga STOP ora ha una guardia (2026-09-11)

Il piano del 2026-09-03 (vincoli riusabili per un secondo progetto) è stato riverificato vincolo
per vincolo: **tutti e undici erano rispettati**. A mancare era chi se ne accorgesse se
smettessero — la via di fuga era tenuta in piedi dalla memoria di chi l'aveva scritta.

Due aggiunte: `scripts/check_via_di_fuga.sh` (17ª guardia statica, vincoli 1-7 e 11, **provata
rossa in tre modi** — l'azione sullo schermo prima del controllo di modalità, cioè il guasto vero
della 2.3.0; una lettura sola al posto del ciclo; un `systemctl stop chromium@wp-control`) e
quattro test su `display_target::publish` per il vincolo 8, che era l'unico senza rete: riscrivere
`display-target` identico farebbe scattare `PathChanged=` e riavviare il programma a schermo, cioè
un lampeggio del pannello a ogni salvataggio. Il test parte da un file senza newline finale, così
distingue «non ha scritto» da «ha riscritto identico» senza dipendere dall'mtime.

Restano aperti di proposito: il `RIPIEGO` pre-PixsysOS 2.1.0 (si toglie quando 2.1.0 è su tutto il
parco installato — decisione del maintainer, si trova cercando `RIPIEGO`) e **Q25**, che questo
meccanismo serve ma non chiude.

Il piano è archiviato. In `docs/plans/` restano quattro piani.


### 🔔 `alarm_banner` si comportava in due modi — audit del 2026-08-06 chiuso (2026-09-11)

Riverificando l'audit prima di archiviarlo, sei sezioni su sette erano già chiuse dal lavoro
ordinario (binding, color picker, `faceplate` nella palette, i quattro tipi widget mancanti,
`check_synoptic_schema.sh` come specchio automatico, `src/id.ts`). La settima era **peggio** di
come il piano la descriveva: non un'incoerenza fra widget ma una **divergenza fra i due motori** —
il `alarm_banner` del browser mostrava gli allarmi da confermare (`active_unacked` +
`normal_unacked`), quello del viewer LVGL gli allarmi **attivi**. Stesso progetto, stesso banner,
due comportamenti a seconda del pannello; nessun test poteva notarlo, sono due linguaggi e due
crate.

**Decisione del maintainer: la barra mostra quelli da confermare** (ISA-18.2) e il viewer LVGL si
allinea. Campanella e viewer restano sugli **attivi**: tre widget, tre mestieri.

`AlarmStateLite` acquista `isa_state`, perché la decisione **non è derivabile** dai due booleani
di compatibilità — un allarme rientrato e confermato (`normal`) arriva con `acknowledged: false`,
per come `sync_compat` li deriva in `sws-core`. La scelta è una funzione pura per parte
(`nella_barra`, `nellaBarra`), 4 test Rust + 3 vitest, e la guardia nuova
`scripts/check_barra_allarmi.sh` (statica, la 16ª) verifica che le due nominino gli stessi stati —
**provata rossa in due modi**: rimettendo il filtro `a.active`, e facendo nominare a un motore un
insieme diverso. Gate: 527 test Rust, 234 vitest, clippy, fmt, tsc, eslint, 16/16 guardie statiche.

**Da provare a mano sul pannello**: far scattare un allarme, farlo rientrare **senza** confermarlo
— deve restare nella barra del pannello LVGL, come già faceva nel browser.


### 🗂️ I piani conclusi sono passati in `docs/archive/` (2026-09-11)

`docs/plans/` era diventato un misto di lavoro fatto e lavoro da fare: 25 file, di cui 19 finiti o
superati. Quelli sono ora in [`docs/archive/`](docs/archive/README.md), con la tabella di stato e
l'evidenza per ciascuno; i **33 riferimenti** che li citavano (CHANGELOG, STATUS, `docs/`, e
`sws-runtime/.cargo/audit.toml`) sono stati riscritti nello stesso commit, e `git log --follow`
continua a seguirli. La regola «i file di `docs/plans/` non si spostano», scritta il 2026-09-06
proprio per via di quei riferimenti, è decaduta con l'instruzione del maintainer; CLAUDE.md ora
dice di archiviare un piano quando finisce.

Restano vivi quattro piani: `2026-08-21-scada-widgets` (F5.3x), `2026-08-31-chat-ai-nelleditor`
(passi 3-6 e chat staccata), `2026-09-03-via-di-fuga-stop-pixsys` (vincoli, non lavoro),
`2026-09-10-T56-pannelli-editor` (da fare) e `2026-09-11-utenti-nel-progetto` (realizzato, non
ancora collaudato né mergiato).

⚠️ **Una correzione a quanto avevo scritto qui il mattino dell'11-09.** Avevo tenuto fuori
dall'archivio `2026-08-06-audit-widget-e-codice` dicendo che il binding sui campi di `pipe`
mancava: **era falso**, la mia finestra di `grep` era troppo corta. `pipe` è bindable su tutti e
cinque i campi. Riverificando l'audit per intero (vedi la voce sotto) sei sezioni su sette erano
già chiuse, e il piano è ora archiviato.


### 👥 Gli utenti appartengono al progetto — su `main` (2026-09-11)

Sviluppato su un ramo impilato su T-57, perché il log nuovo del deploy usa `senza_utenti()`, che
T-57 ha riscritto; su `main` i due sono due commit in fila, `fdc7d63f` poi `64c1b0db`.

Decisione del maintainer, che **rovescia** quella del 2026-07-30: *«gli utenti partono dal
progetto e se ricarico il progetto sul pannello devo poterli sovrascrivere»*. Quella vecchia,
oltretutto, non era mai stata una regola: `users.yaml` veniva saltato solo ridistribuendo un
progetto con lo **stesso nome**, quindi il comportamento dipendeva da una coincidenza di nomi
invisibile a chi premeva il pulsante.

Cinque scelte, tutte del maintainer: sostituisce per default con casella per saltare; progetto
senza utenti ⇒ dispositivo senza utenti (pannello aperto, conseguenza accettata); il seed da env
diventa di **solo recupero**; conferma esplicita quando il deploy toglierebbe ogni account a un
dispositivo che ne ha; l'auto-deploy del salvataggio **non** porta gli utenti.

Fatto, in quattro commit: `sws-auth` con `applica_seed_di_recupero` (5 test nuovi, 16 in tutto);
`replace_users` a tre stati in `UploadQuery` con due funzioni pure; `DeployBody` e il **428**
deciso sul server prima di toccare qualcosa, con l'elenco degli account che sparirebbero;
`api.deployToRuntime()` unica per ConfigView e store, casella e `window.confirm` che si richiama
una volta sola. `report_user_divergence` smontata: girava dopo `open_project`, prendeva 401 e
stampava lo stesso «Il deploy non ha modificato gli account del dispositivo».

⚠️ **`scripts/check_deploy_preserve.sh` ha un'asserzione rovesciata di proposito**: dove
pretendeva «utenti del dispositivo conservati» ora pretende il contrario. È scritto in testa al
file — non è una regressione. Tre casi nuovi (casella spenta, 428 senza conferma, rimozione con
conferma) più il codice d'uscita, che prima mancava: lo script stampava e usciva 0 comunque.

Gate: 523 test Rust, 231 vitest, clippy `-D warnings`, fmt, tsc, eslint, build;
`check_deploy_preserve.sh` 7/7 casi, `test_t34.sh` 21/21, `check_no_admin.sh` 31/31,
`check_static.sh` 15/15, `check_password_browser.sh`, `check_documenti.sh`. Q54 aperta (un
dispositivo che crea utenti propri). **Su `main` dall'11-09-2026** (`64c1b0db`), non pushato.

**Da provare a mano** con i due runtime locali: casella accesa da un progetto con utenti → sul
dispositivo si entra con le credenziali **del progetto**; casella spenta → valgono ancora le
vecchie; salvataggio a connessione attiva → gli utenti del dispositivo non cambiano; progetto
senza utenti → la conferma compare **una volta sola** e non riparte in ciclo. Poi un giro vero
sul WP630.

⚠️ **Compatibilità**: un dispositivo non aggiornato ignora `replace_users` e tiene i suoi utenti;
l'IDE dirà «sostituiti» e non lo saranno. Va aggiornato prima il runtime del dispositivo.


### 🔌 T-57 — il pannello appena installato rifiutava la connessione: ramo `feat/T-57-credenziali-sws-vs-ssh` (2026-09-11)

Il maintainer, da casa, aveva preparato `docs/archive/2026-09-11-diagnosi-login-8444.md` con
l'ipotesi «credenziali applicative SWS confuse con quelle SSH». In ufficio la precisazione che
ha cambiato tutto: **il pannello era appena installato pulito, senza progetto** — utenti residui
non ce ne potevano essere, e il primo deploy doveva passare.

Misurato sul WP630 prima di scrivere codice: `whoami` → **404**, `/api/system` → 200 con
`auth_required: false`, `login` → 401. `senza_utenti()` (`remote.rs`) sondava
`/api/auth/whoami`, che non è montata in `deploy_only_app`, cioè la porta di gestione di **ogni**
runtime in container. Il 404 diventava «ha utenti» e l'editor rifiutava una connessione che
sarebbe passata. La protezione del 2026-09-08 non ha mai funzionato sui dispositivi veri.

Fatto sul ramo: sonda `/api/system` con la decisione estratta in `niente_autenticazione()`
(pura, 3 test); etichette «Utente SWS»/«Password SWS» e «Utente SSH»/«Password SSH» con due
righe di spiegazione speculari; `check_no_admin.sh` §2d **legge dal sorgente quale rotta sonda
`senza_utenti`** e la prova sulla porta stretta — provata rossa rimettendo `whoami`, dice il
guasto con le parole giuste. Gate: 513 test Rust, 231 vitest, clippy, fmt, lint, build, guardie.

Prova end-to-end contro il WP630 con le stesse credenziali del caso reale: `ok: true` più la
nota «non ha utenti definiti: connesso senza autenticazione». **Su `main` dall'11-09-2026**
(`fdc7d63f`), non pushato.

**Da provare a mano**: dall'editor, «Connetti» al pannello appena installato scrivendo un utente
qualsiasi → si collega e mostra la nota; poi il deploy. E guardare che le due coppie di campi
ora si distinguano a colpo d'occhio.

**Nota per dopo**: dopo il primo deploy su un dispositivo vuoto, `users.yaml` del progetto viene
estratto (solo al primo upload di un nome nuovo; i ri-deploy lo saltano) e da quel momento il
pannello **pretende** gli utenti del progetto. È il comportamento voluto, ma è il prossimo punto
in cui la connessione può sembrare rompersi da sola.


### ✅ T-53 — i waypoint del percorso di movimento si modificano sul canvas — **FATTO** (2026-09-11)

Riguarda **MOVIMENTO su percorso** (F6.10, `motion_path` di un oggetto: `types/index.ts` L269,
sezione MOVIMENTO in `EditorShell.tsx` ~L4514, cattura ＋ e crocino in `SvgCanvas.tsx` ~L636 e
~L1820). Oggi i waypoint si vedono solo come **tabella** di coordinate nel pannello proprietà,
il canvas mostra un crocino soltanto per la riga in modifica, e si aggiungono solo con la
cattura ＋ (click sul canvas, Esc per uscire). Il maintainer vuole che il percorso si veda e si
modifichi **direttamente sul disegno**, e che la tabella smetta di occupare spazio:

1. **«Mostra tracciato»**, opzione **attiva di default**: con l'oggetto selezionato si vedono i
   crocini di tutti i waypoint e una linea che li collega **nell'ordine logico** (da `min` a
   `max` del tag di movimento), non solo il crocino della riga in modifica.
2. **Trascinare i crocini** per riposizionarli; la tabella si aggiorna da sola.
3. **Eliminare un crocino dal canvas**: si seleziona e si preme **Canc**.
4. **Aggiungere un crocino dalla linea**: si seleziona un segmento del tracciato e si sceglie
   «Aggiungi» (in coda) o «Dividi» (nel punto cliccato, fra i due waypoint del segmento).
5. **La tabella delle coordinate è nascosta di default** e si apre solo quando serve correggere
   un waypoint a mano, digitando le coordinate.

Vincoli che valgono già: WYSIWYG (le regole UI dell'editor in `CLAUDE.md`: il ramo edit-mode
usa lo stesso rendering del runtime, gli effetti — il movimento compreso — con «Anteprima
effetti»), **una sezione per dato** (la tabella e i crocini scrivono lo stesso `motion_path`:
un solo punto di verità nello store, la tabella è una vista), niente polling. Da guardare come
modello le **maniglie dei waypoint delle pipe** già presenti (`SvgCanvas.tsx` ~L1878: pipe
singola selezionata in edit mode, drag con `openInteraction`), che fanno metà del lavoro per un
altro oggetto: il tracciato del movimento è la stessa cosa con un ordine e un tag.

Non ancora pianificato nel dettaglio: quando si parte, piano in `docs/plans/` e ramo
`feat/T-53-waypoint-sul-canvas`.

**Confermato dal maintainer l'11-09-2026** («funziona come mi aspettavo»). Piano archiviato in
[`docs/archive/2026-09-11-T53-waypoint-sul-canvas.md`](docs/archive/2026-09-11-T53-waypoint-sul-canvas.md).
Tutti e cinque i punti. Due scelte del maintainer: i comandi «Dividi qui»/«Aggiungi in coda» sono
una **barretta sul canvas** accanto al segmento scelto, e la **cattura ＋ resta** (serve a posare
molti punti di fila) con l'overlay che si fa da parte mentre è attiva.

Tre cose decise scrivendo, tutte motivate nel codice: il tracciato **non** dipende da «Anteprima
effetti» né da `motion_tag` — quello accende il movimento, e un percorso si modifica guardandolo
fermo; il tag è la variabile che lo percorre e la geometria esiste prima. Il drag apre
`openInteraction` come i waypoint delle pipe, altrimenti `updateObject` riempirebbe la cronologia
di un passo per pixel. La barretta è in SVG puro, non in `foreignObject`: tutto diviso per lo
zoom, come le maniglie.

`src/canvas/percorsoMovimento.ts` raccoglie le decisioni: `puntiMovimento` legge anche la forma
`[[x,y]]` che il viewer LVGL accetta «perché è quello che si trova nei progetti veri» — senza,
le maniglie uscirebbero a NaN proprio sui progetti vecchi; `dividiSegmento` è uno `splice` perché
l'ordine dell'array **è** l'ordine da `motion_min` a `motion_max`; `cosaCancella` dichiara la
precedenza del tasto Canc, che senza si porterebbe via l'oggetto intero (con un waypoint scelto
l'oggetto è selezionato anche lui).

24 test dove non ce n'era **nessuno**. ⚠️ **Un anello resta scoperto**: che l'handler della
tastiera chiami `cancellaWaypointScelto()`. La funzione è provata contro lo store vero, il suo
unico punto di chiamata no — servirebbe montare `EditorShell`. Verificato a mano dal maintainer.

**Due difetti trovati al primo uso, corretti subito** (`9c44e8a7`): il tracciato spariva durante
la cattura ＋, quindi si posavano punti alla cieca — nel codice era finito `!captureTarget` invece
dello stile inerte che il piano diceva; e rilasciando un crocino si perdeva la selezione, perché il
`click` risaliva all'`<svg>` e deselezionava. Il secondo **era più vecchio di T-53**: vale anche
per i waypoint delle pipe e per le maniglie di ridimensionamento, e i crocini l'hanno solo reso
facile da incontrare.


### 🪟 T-54 — il log staccato sparisce dal fondo, si sgancia dalla sua barra, si nasconde e si riaggancia (richiesta del maintainer, 2026-09-10)

Oggi «Log in una finestra» (menu ☰ → `staccaLog`, `App.tsx` ~L126, via `apriFinestra`) apre
`index-log.html`, ma il cassetto in basso **resta**: `App.tsx` ~L837 rende `<LogPanel open={logOpen}>`
senza guardia. La chat, che è il modello, fa già la cosa giusta: `open={chatOpen && !chatStaccata}`
(~L830) e `staccaChat` chiude il cassetto (~L233-236). Lo sgancio del log si raggiunge solo dal
menu, non dalla barra del pannello (`LogPanel.tsx` ~L137-242: i pulsanti dei livelli a ~L213-237,
la ✕ a ~L239-241). La finestra separata (`LogWindow.tsx`) non ha né «Nascondi» né «Riaggancia», e
alla sua chiusura nessuno riporta il cassetto: `sorvegliaChiusura` annulla solo una ref
(`App.tsx` ~L140), che non è reattiva. Il maintainer vuole:

1. **Staccato il log, il cassetto sparisce dal fondo pagina** (e la voce «Pannello log» del menu si
   spegne con un suggerimento, come `menu.chatDetachedHint`).
2. **Il pulsante di sgancio sta nella barra del log**, fra i pulsanti dei livelli (…ERROR) e la ✕ in
   alto a destra.
3. **Nella finestra separata**: «**Nascondi**» riporta il fuoco all'editor e lascia la finestra
   dietro senza chiuderla (i browser non hanno minimize; il log continua a scorrere);
   «**Riaggancia**» chiude la finestra e riapre il cassetto in basso.

Come farlo, in breve: uno stato `logStaccato` al posto della ref, messo a `true` in `staccaLog`
(che chiude anche il cassetto, come `staccaChat`) e a `false` nel callback di `sorvegliaChiusura`;
la guardia `open={logOpen && !logStaccato}`; «Riaggancia» = la finestra si chiude da sé
(`window.close()`) e l'editor, al `sorvegliaChiusura`, riapre il cassetto solo se era stato
riagganciato e non semplicemente chiuso — serve un segnale: basta un `localStorage` flag
`sws.log.riaggancia` scritto dalla finestra prima di chiudersi, o il ponte `BroadcastChannel` che la
chat già usa (`ai/ponte.ts`) se si vuole anche sopravvivere al reload dell'editor. Chiavi i18n
nuove (it **e** en, c'è il test di parità): `logs.detach`, `logWindow.hide`, `logWindow.reattach`,
`menu.logDetachedHint`. Test: `tests/apriFinestra.test.ts` è il posto per le regole nuove sul
riaggancio. Ramo: `feat/T-54-log-staccato`.

### 🧹 T-55 — la sezione CRONOLOGIA esce dal pannello sinistro (richiesta del maintainer, 2026-09-10)

`HistorySection` (`LeftPanel.tsx` ~L1750-1856, montata a ~L1737) è aperta di default, alta fino a
180 px più i pulsanti Annulla/Rifai: «troppo invasiva». Decisione del maintainer: **toglierla dal
pannello**. Annulla e Rifai restano dove sono già, con Ctrl-Z / Ctrl-Y (`EditorShell.tsx` ~L393-396,
elenco scorciatoie ~L1073); l'elenco visuale dei passi (`past`/`future` dello store, `jumpToPast`/
`jumpToFuture`) resta raggiungibile **dal menu** (o da un popover sui pulsanti Annulla/Rifai, se in
sede di realizzazione risulta più a portata). Le chiavi `editor.historyBack`/`historyRestore` e
`shortcut.undo`/`redo` ci sono già; «CRONOLOGIA», «Stato iniziale», «▶ CORRENTE», «↶ Annulla», «↷
Rifai» sono oggi stringhe fisse e passano alle chiavi mentre si sposta il componente. Ramo:
`feat/T-55-cronologia-fuori-dal-pannello`. Piccolo: si può fare insieme a T-54.

**Fatto l'11-09-2026**, dentro il lavoro su T-56 (ne era il prerequisito). L'elenco dei passi è
una tendina `▾` accanto a ↶/↷ nella barra dell'editor: **i due pulsanti c'erano già lì**, quindi
togliendo la sezione non si è perso nessun comando, solo la lista — che ora sta accanto ai comandi
che fanno la stessa cosa. Le cinque stringhe fisse sono passate a i18n in entrambe le lingue.


### 🎨 T-56 — i due pannelli dell'editor: una vista per volta a sinistra, sezioni canoniche a destra (2026-09-10)

Richiesta del maintainer: «non è molto chiara la divisione pagine/oggetti… si fondono un po' tutte
le sezioni, e a destra le proprietà andrebbero riorganizzate in modo più ordinato». **Piano scritto
e deciso, non realizzato: `docs/plans/2026-09-10-T56-pannelli-editor.md`.**

Decisioni prese: a sinistra **una vista per volta** (barra di icone verticale — Pagine, Oggetti,
Struttura, Tag, Sorgenti, Funzioni — e la vista scelta occupa tutta l'altezza); a destra **sezioni
canoniche** nello stesso ordine per ogni tipo, senza più controlli sciolti sopra; **struttura e
stile insieme**, con una scala condivisa di spaziature e dimensioni in `src/editor/stilePannelli.ts`
usata da entrambi i pannelli.

Perché si fondono, misurato: le sette fisarmoniche di sinistra hanno tutte la stessa intestazione
(che ignora perfino il proprio parametro `open`), l'unico separatore vero è quello della
Cronologia, e nessuna ricorda se era aperta; la palette annida una terza intestazione ancora
diversa; a destra due terzi del pannello sono controlli sciolti (~14 per un `rect`, ~20 per un
`text`) con micro-titoli in linea ripetuti in dieci punti; i due pannelli non condividono nessuno
stile, e la selezione multipla ha una seconda tassonomia di sezioni con altri nomi.

Tre passi mergiabili separatamente: (1) fondamenta — scala e componenti condivisi, adottati senza
spostare niente; (2) sinistra — dipende da **T-55** (la Cronologia deve uscire prima); (3) destra —
il più lungo, `ObjectProps` è una catena di ~65 rami. Rete di sicurezza per il passo 3: un test che
per ognuno dei 35 tipi verifica che l'insieme dei campi resi sia identico a prima. Vincolo che non
si tocca: «una sezione per dato» (`CLAUDE.md`) — le sezioni si rinominano e si riordinano, un campo
resta in un posto solo. Ramo: `feat/T-56-pannelli-editor`.

**Realizzato l'11-09-2026, tutti e tre i passi, e su `main`** (`bd26c74f`, insieme a T-55) —
non ancora collaudato a fondo dal maintainer, che ha fatto solo una prova rapida.

- **Passo 1** `src/editor/stilePannelli.tsx`: scala (spaziature 4/6/8/12; testo per rango 11 titolo,
  11 etichetta, 12 riga, 10 nota) più `IntestazioneSezione` e `RigaProprieta`, adottati da entrambi
  i pannelli senza spostare niente. L'intestazione è un `<button>`: a sinistra era un `<div>`, cioè
  inaccessibile da tastiera. Memorie tutte sotto `sws.pannelli.`, con migrazione delle
  `sws.objprops.*`.
- **Passo 2** barra di icone da 40 px fuori dal ridimensionamento, una vista per volta a tutta
  altezza, scelta ricordata. I tetti in pixel dei corpi valgono solo in colonna (`useCorpo`). «OGGETTI
  PAGINA» → «STRUTTURA». Cinque test, compreso il caso della vista memorizzata che non esiste più.
- **Passo 3** tredici sezioni canoniche nello stesso ordine per ogni tipo; «Parametri» solo per i 31
  tipi che ne hanno una; memoria **per tipo**; `CrossTypeProps`/`MultiSelectionProps` coi nomi
  canonici; 12 micro-titoli ricondotti a un `SottoTitolo` solo; 20 stringhe a i18n.

⚠️ **Il test d'inventario aveva un difetto che lo rendeva inutile proprio quando serviva**: apriva
le sezioni con `nodo.click()`, evento nativo fuori da `act()`. Con l'annidamento del passo 3 ha
smesso di aprirle e **continuava a passare**, confrontando un inventario dimezzato con sé stesso.
Ora usa `fireEvent.click` e lancia se dopo otto giri restano sezioni chiuse. La base di confronto è
stata rigenerata dal codice del passo 2 con l'aiutante corretto: **zero campi persi** su 35 tipi.

**Da provare a mano** (`./scripts/start_editor.sh`): le sei viste a sinistra e la scelta che
sopravvive al ricaricamento; su `rect`, `text`, `trend`, `symbol`, `grid` le sezioni nell'ordine
della tabella, ogni campo presente una volta sola; selezione multipla e multi-tipo con gli stessi
nomi di sezione; tema chiaro e scuro; larghezze ancora regolabili. E il costo dichiarato dal piano:
chi guardava insieme albero e palette ora paga un clic — se dà fastidio, la seconda opzione (due
zone fisse) resta a portata.


### 📏 La 2.7.2 cross sul WP630: misure del 2026-09-10 pomeriggio

Il maintainer ha aggiornato il WP630 (`wp630-a-p3-07a077`, Pixsys OS 2.1.1, `ID=pixsys`, 6 core,
podman 5.0.2) con `latest-arm64` = `2.7.2-arm64` cross (digest `bb48386…`, lo stesso di
`latest-arm64-generic`) e caricato un progetto LVGL minimo. Letto via ssh come `pixsys`, solo
comandi di lettura, con il suo permesso:

| Misura | Valore |
|---|---|
| runtime, da start del container a «runtime listener ready» (log JSONL) | **0,30 s** |
| runtime, CPU a regime (`podman stats`) / RSS | 1,2 % di un core / 9,8 MB |
| viewer LVGL, CPU a regime (`podman stats`) / RSS | 39 % di un core / 19 MB |
| Xwayland + weston sull'host (il viewer disegna via SDL2 → X11) | ~60 % + ~20 % di un core |
| load average | ~6 su 6 core, con CPU al 75 % idle: processi Pixsys (portal, connhex, CodeMeter), non nostri |

Lettura: il binario cross è ottimizzato e il runtime lo mostra (0,3 s, 1 %). Il costo del viewer
non è della build: è la catena SDL2 → Xwayland → weston, `SDL_VIDEODRIVER=x11` perché il Wayland
nativo va in SIGSEGV (quadlet). Non c'è una baseline 2.7.1 sullo stesso pannello da confrontare
(il 43 % di ieri era il pannello congelato). Per la fase due di Q53 i numeri bastano: il runtime
non ha nulla da invidiare all'SDK. Il costo del rendering del viewer merita una Q a sé (DRM/KMS
diretto invece di SDL2 via Xwayland).

I log dei container vanno a journald (`LogDriver=journald`) ma `podman logs` e `journalctl
_UID=1000` non mostrano niente su Pixsys OS: la sola fonte è il JSONL del runtime in
`/data/user/sws/logs/`. Da tenere a mente per la prossima diagnosi.

### 🎯 Rilasciata la 2.7.2 — da compilare, pubblicare e collaudare (2026-09-10)

Q51, Q52, Q53 e Q50 su `main`, taggata. **Il primo giro del maintainer sul builder è fallito
due volte**, e il tag `2.7.2` è stato spostato sul commit con la correzione prima che qualcosa
fosse pubblicato: (1) `FROM ubuntu:24.04` senza `--platform` prendeva la base arm64 in cache;
(2) il multiarch nello stesso sistema pretende versioni identiche fra archive (amd64) e ports
(arm64), e `libpython3.12-stdlib` era 0.17 su uno e 0.16 sull'altro. Rimedio: builder a due
stadi, sysroot arm64 separato. **Due immagini** da qui: `./scripts/build_containers_all.sh
--push` costruisce aarch64 (cross, niente SDK né sudo) e x86_64, e pubblica anche gli alias
`-arm64-generic`. La prima build aarch64 costruisce il builder (qualche centinaio di MB da
ports.ubuntu.com) e compila da zero (~8 + 3 minuti); poi incrementale. Sul TC620/WP630:
«Aggiorna» dall'editor, e la misura che decide la fase due di Q53: CPU del viewer LVGL e tempo
di avvio contro la 2.7.1.

### 🔧 Q50 — i dispositivi registrati sul server: ramo `feat/Q50-dispositivi-sul-server` (2026-09-10)

Decisa dal maintainer («in sws_projects prevederei una cartella di configurazione…»): la lista
sta in `<cartella progetti>/.ambiente/dispositivi.yaml`, `GET`/`PUT /api/devices`, mai la
password. La scheda legge dal server, migra la vecchia lista del browser una volta sola, ha
«Cerca dispositivi in rete» con «+», e «Cerca runtime» ha «+ Dispositivi». Provato qui su un
runtime di prova: PUT con `pass` → 422, URL rotto → 400, lista scritta e riletta, `.ambiente`
non compare fra i progetti, riga nell'audit. **Su `main`, nella 2.7.2.** Da provare a mano a
casa: aprire Configurazione → Dispositivi con la vecchia lista nel browser → messaggio «spostata
sul server»; «Cerca dispositivi in rete» → «+» sul TC620 → compare in lista; «Cerca runtime» →
«+ Dispositivi». Il file: `cat ~/sws_projects/.ambiente/dispositivi.yaml` (con `start_editor.sh`
è `.run-editor/project/.ambiente/`).

### 🔧 Q53 — un'immagine aarch64 sola, cross-compilata: ramo `feat/Q53-crossbuild-arm64` (2026-09-10)

Decisa dal maintainer la mattina («vale la pena percorrere la strada del crossbuild»). Realizzato
e **provato su theobroma**: il builder Ubuntu multiarch si costruisce, `sws-runtime` aarch64 esce
`[optimized]` in 8 minuti con `GLIBC_2.39` e `libpython3.12`, l'immagine `2.7.1-arm64` si
assembla con lo stesso `Containerfile.aarch64` di prima. Due intoppi trovati e risolti nel
Containerfile del builder: pyo3 (`_sysconfigdata` del target, → `PYO3_CONFIG_FILE`) e FreeType
per l'host (build script di `lvgl`). **Su `main`, nella 2.7.2.**

Aggiunte prima del tag, sullo stesso ramo: `sws-runtime --version`, la sonda che controlla la
cartella dati scelta nel modulo (`sh -s -- <cartella>`, validata come i percorsi del deploy), le
intestazioni «storico» sui file del percorso QEMU. **Il tag `2.7.2` è libero** (su origin e su
ghcr ci sono solo 2.7.0 e 2.7.1).

**Prossimo passo, tuo**: `git pull` del ramo quando lo pusho (o merge), poi
`./scripts/build_containers_all.sh --push` — due immagini, niente sudo — e sul TC620 «Aggiorna»
dall'editor: `latest-arm64` è ora la cross. **Da misurare** contro la 2.7.1 di ieri: CPU del viewer
LVGL (`top` sul pannello) e tempo di avvio. Se regge, fase due: via SDK, QEMU e alias.

### 🔧 Q51 + Q52 — la scheda Runtime per l'utente — **su `main`** (`a68802e`, 2026-09-09 sera), da collaudare

Decise dal maintainer (un ramo solo, tutto il flusso, tabella nel modulo Installa), realizzate sul
ramo `feat/Q51-Q52-installa-guidata`, **mergiate in squash e pushate** su sua istruzione («ok
mergia e pusha»). Il ramo resta in locale su theobroma, cancellabile. Prossimo passo, a casa:
`session_start.sh` → `start_editor.sh` → prove qui sotto → se regge, «tagga la 2.7.2» e build
delle immagini (NON ricompilare sulla 2.7.1: le `2.7.1-*` su ghcr sono quelle del pomeriggio). Server: `GET /api/build/stato`, `POST /api/device/probe`
(`sonda.rs` + `deploy/container/sonda-dispositivo.sh` incorporata), `GET /api/discover/dispositivi`
(`discover.rs`), tutte admin e assenti su `--no-admin`. Editor: «Pacchetto runtime» e il deploy
binario solo con il repo; «Installa su dispositivo» in cinque passi con tabella mDNS di tutta la
LAN, credenziali `user`, «Verifica dispositivo» con lista di controlli, immagine proposta,
«Installa/Aggiorna». Componenti nuovi in `src/config/installazione/`. Gate: 17+15+1 test Rust
nuovi, 220 vitest (parità it/en e helper puri), tsc/lint/build, clippy `-D warnings`, fmt,
**15 guardie statiche** (nuova `check_sonda`), `check_no_admin` (27 prove), smoke test del probe
con password sbagliata su 127.0.0.1 (risposta in 4 s, «Permission denied», niente password
nell'audit) e del discovery (tre host della LAN in 3 s, uno con SWS).

**Seguito nella stessa serata**, su richiesta («task utili per una compilazione che abbia senso»):
`/api/system` con `arch`/`hostname`/`container` (rilevamento del motore spostato in
`sws_web::system`), variante immagine proposta dal dispositivo connesso, «Verifica dispositivo»
anche nel modale della WelcomeScreen, `install-container.sh` con i controlli podman ≥ 4.4 e
subuid/subgid in testa. Tutto nel binario o nell'immagine: la ricompilazione le porta sul WP630.

**Per provarlo serve il binario nuovo**: l'editor sulla 8460 gira ancora sul vecchio, che non ha
le tre rotte — dopo un ricaricamento vedrebbe la UI nuova ma con `build/stato` a 404, quindi
niente sezione sviluppo, e «Cerca dispositivi»/«Verifica» falliti. Riavviare `start_editor.sh`.

**Da provare a mano** (piano in `~/.claude/plans/…installa…md`, copiato in
`docs/archive/2026-09-09-q51-q52-installa-guidata.md`): (1) con il repo: «Pacchetto runtime» c'è,
Container preselezionato, «Archivio locale» c'è; (2) da una cartella senza `scripts/`: nessuna
UI di sviluppo, nessun lampeggio; (3) connesso al WP630: Host SSH precompilato, un valore scritto
a mano resta; (4) «Cerca dispositivi in rete»: il WP630 con i servizi e «SWS v2.7.1», click →
host; (5) «Verifica dispositivo» con `user`: riga «wp630 · aarch64 · …», lista, «SWS già
installato», riferimento → `…:latest-arm64` con nota; pulsante «Aggiorna»; (6) password
sbagliata: «Connessione SSH non riuscita», Installa spento con il perché; (7) dopo factory
reset: box giallo → «Dimentica» rilancia la verifica; (8) cambiare porta/utente azzera la lista;
(9) un deploy vero, log in streaming, «Gestione container» intatto. **Primo sondaggio reale
fatto a casa la sera stessa** su un TC620 (`tc620-a-p3-c6-07aff9`, Pixsys OS 2.1.1, podman
5.0.2, tutto ✓, SWS `latest-arm64` attivo): l'euristica arm64 ha scelto giusto ed è fissata nel
test con il `PRETTY_NAME` vero. Unico difetto visto: «Pixsys OS 2.1.1 2.1.1», la versione ripetuta
nell'etichetta — corretto (`etichettaDispositivo`).


**Immagini pubblicate** (verificato sull'API di ghcr.io): `2.7.1-arm64`, `2.7.1-arm64-generic`,
`2.7.1-amd64`, i tre `latest-*` e i tre `d1fde9e-*`. Lo sha è `d1fde9e` e non `4d22de8` (il tag
git) perché fra i due ci sono solo commit di documenti; il codice è identico. Il riepilogo diceva
«caricata nel deposito di root» per la generica senza la riga «pubblicata»: era solo che
`podman images` da utente non la vede — su ghcr c'è. Lo stesso riepilogo suggeriva
`scp … root@<device>` e `podman load` come root: contro la specifica delle credenziali, corretto
con il percorso rootless (editor, o `install-container.sh --pull` come `user`).

**La prima build è morta per colpa mia**: ho modificato il commento in testa a
`build_container_aarch64_generic.sh` mentre girava; bash legge per offset e dopo 51 minuti ha
letto un frammento di riga (`build: command not found`). Nessuna immagine prodotta né pushata:
quello script è il primo della sequenza. Il binario aarch64 di sws-runtime è compilato e
incrementale, il rilancio di `build_containers_all.sh --push` lo riusa. Trappola aggiunta a
HOWTO §5 e in memoria.

Stesso codice della 2.7.0 più la catena CI/CD verde (toolchain 1.94, librerie di sistema,
cargo-audit 0.22 con `audit.toml`, SBOM). Taggata su richiesta del maintainer perché il tag git
e il commit da cui nascono le immagini coincidano. Il tag `2.7.0` resta su `45c8221`.


Tutto ciò che segue (revisione pre-2.7.0, Q46–Q49, Q48, password nel browser, identità git)
è su `main` e taggato `2.7.0`. Il maintainer compila e pubblica con
`./scripts/build_containers_all.sh --push` (più `--with-lvgl` per il viewer del WP630).
Verde su `main`: **474 test Rust, 208 vitest, 14 guardie statiche**, clippy `-D warnings`,
fmt. Il collaudo generale è l'elenco delle sezioni sotto, «Da provare a mano».

### 🔧 Q48 — «Installa runtime» ripuntato al container, sul ramo `feat/Q48-installa-dalla-welcome` (2026-09-09)

Decisa dal maintainer («ok, parti con Q48») e realizzata; **non mergiata, non pushata**.
Cosa contiene: i sei file di `deploy/container/` incorporati nel binario
(`CONTAINER_DEPLOY_EMBEDDED` in `packaging.rs`, così il deploy container non richiede il
checkout del repo — prima 503; l'archivio locale continua a volerlo, 400 se manca);
`deploy.rs` e `/api/deploy/remote` rimossi; la `DeploySection` della WelcomeScreen riscritta
su `/api/deploy/device-container` (registry, `imageRef` vuoto → il dispositivo sceglie
`latest-<arch>`, utente predefinito `user`, **niente password in localStorage**, pulsante
«Dimentica la vecchia chiave» come in ConfigView). Gate: 474 test Rust, 204 vitest, clippy
`-D warnings` 0, fmt verde, 13 guardie statiche verdi, `check_chiave_host` e
`check_no_admin` verdi sul binario di debug.

**Trovato per strada — e corretto sullo stesso ramo:** il commit `cargo fmt` di stamattina
(`7084524`) aveva messo in rosso **due guardie statiche**, `check_off_page` (tabella
`CASI_FUORI_PAGINA` spezzata, la regex non la leggeva più) e `check_synoptic_schema` (file
generato riformattato, il generatore diceva un'altra forma). Il «13 guardie verdi» scritto
qui sotto era stato misurato *prima* del fmt. Rimedio: `#[rustfmt::skip]` sulla tabella e
il generatore che passa da `rustfmt`.

**Da provare a mano:** dalla WelcomeScreen dell'IDE (`:8460`), «Installa runtime» verso il
WP630 con `user`: deve tirare `latest-aarch64` dal registry e finire con `DONE`; poi
riprovare dopo aver cancellato la riga da `known_hosts` sul dispositivo resettato — deve
comparire il pulsante e non deve procedere da solo.

**Fatto nello stesso ramo, su richiesta («finiamo»):** anche ConfigView non salva più
password in `localStorage` — `sws.runtime.targetPass` e il campo `pass` di
`sws.saved-devices` sono spariti; nel pannello Dispositivi la riga chiede la password
(campo «non salvata») e tiene spenti Connetti/Deploy finché manca; il riconnetti a un click
dell'intestazione vale solo per dispositivi senza utenti. All'avvio `dimenticaPasswordLegacy`
pulisce il profilo dalle tre famiglie di password vecchie (4 vitest). Guardia statica nuova
`check_password_browser.sh`, provata rossa; ora le guardie statiche sono **14**. Editor: 208
vitest, tsc/lint/build verdi. **Da provare a mano:** aprire l'IDE con un profilo che aveva
le password salvate → in DevTools `localStorage` non deve più contenerle; nel pannello
Dispositivi inserire la password nella riga e verificare che la firma si legga e Deploy si
accenda.

### 🔍 Revisione pre-2.7.0 — **su `main`** dal pomeriggio del 2026-09-09, da collaudare

Giornata autonoma su richiesta del maintainer: sicurezza, funzioni a metà o non usate,
duplicati. **Il referto è `docs/archive/2026-09-09-revisione-pre-2.7.0.md`** — tre colonne:
corretto, da decidere tu, lasciato stare e perché. Le decisioni sono **Q46–Q49** in
`OPEN_QUESTIONS.md`: Q46, Q47 e Q49 decise dal maintainer e realizzate lo stesso giorno;
Q48 decisa e realizzata sul suo ramo (sezione sopra). Il ramo è stato **mergiato in squash su `main`** (`b032d9d`) su
istruzione del maintainer, seguito dal commit `cargo fmt` da solo: la CI ora ha fmt e
clippy verdi. `main` **non è pushato**. In locale resta solo `main`: i rami `chore/revisione-pre-2.7.0`,
`fix/relay-ws-dispositivo` e `fix/testo-riquadro` sono stati cancellati dopo aver verificato per
contenuto che fossero dentro. **Su origin si possono cancellare** `fix/mqtt-topic-vuoto`,
`fix/relay-ws-dispositivo` e `fix/testo-riquadro`: tutto il loro contenuto è in `main`.

Numeri: `cargo audit` 16 → 5 (le cinque a monte, senza correzione), `pnpm audit` 25 → 0,
clippy `-D warnings` da 43 avvisi a **0** in entrambe le forme, 9 dipendenze mai usate
tolte, 470 test Rust, 204 vitest, 13 guardie statiche verdi. 17 commit, `main` intatto.

**Decisioni prese dal maintainer nel pomeriggio, e già realizzate sul ramo:** Q46 (cartella
dei progetti dichiarata, default `~/sws_projects`, confine per `browse-dirs`/`mkdir`/
`parent_path`), Q47 (`/api/script/exec` rimosso), Q49 (pinning del certificato TLS alla prima
connessione, con «dimentica e riprova» — per ora editor ↔ dispositivo; viewer LVGL e MQTT
restano). Q48 è in discussione: il maintainer propende per ripuntare la WelcomeScreen al
deploy container — vedi l'analisi in chat del 2026-09-09 e la Q.

**Da provare a mano su Q49**: «Connetti» a un pannello in **HTTPS** due volte (la seconda
deve passare in silenzio), poi rigenerare il certificato sul pannello (o cancellare
`dispositivi_conosciuti.yaml` a metà): «Connetti» deve fermarsi con il pulsante, e il pulsante
deve sbloccare. In HTTP non cambia niente.

**Le correzioni di sicurezza, in ordine di peso:** `sshpass -p` → `-e` (la password stava in
`ps aux`); `user@host` validato nei quattro handler ssh (prima solo in `ssh-keygen -R`);
nomi dei tag git che potevano essere opzioni; sanificazione SVG via DOM con lista di
ammessi + rifiuto lato server (e l'anteprima simboli non la chiamava affatto).

**Da provare a mano prima di fidarsi** (referto §5): un deploy container sul WP630 dopo il
cambio a `sshpass -e`; un simbolo SVG custom esistente deve rendersi identico; le finestre
staccate (chat, log) dopo il refactor.

**Fatto:** il commit `cargo fmt` da solo subito dopo il merge (71 file, nessun cambio di
comportamento: 479 test e clippy verdi prima e dopo).

### 🎯 Rilasciata la 2.6.6 — da compilare e collaudare (2026-09-09)

I due rami del 2026-09-08 sono su `main` in squash e la versione è taggata. In
locale restano `fix/relay-ws-dispositivo` e `fix/testo-riquadro`: il contenuto è
dentro `main`, si possono cancellare quando vuoi (anche su origin).

Verde su `main`: **463 test Rust, 194 vitest, 13 guardie statiche**,
`cargo check --workspace` e `pnpm build`.

**Il collaudo generale**, in ordine di valore:

1. **Il pannello LVGL** — è la correzione che vale di più e l'unica che richiede
   una nuova immagine sul dispositivo. Deploy con un progetto LVGL attivo: il
   companion deve **ripartire da solo** e mostrare il progetto NUOVO. Poi
   riavviare il runtime e verificare che il pannello **non si congeli**: prima
   restava sull'ultimo fotogramma per sempre.
2. **La variabile che spariva** — aggiungerne una, salvare le **Sorgenti**,
   tornare alle variabili: la riga deve esserci ancora, con la barra che chiede
   cosa fare. Serve un ricaricamento forzato della pagina.
3. **Il testo nel riquadro** — trascinare una maniglia su un testo: diventa un
   riquadro vero e le lettere ci stanno dentro.
4. **I valori vivi da remoto** — «Connetti» a un pannello: i tag si devono
   popolare, e nel registro deve restare **una sola riga INFO** sui log non
   disponibili (è deliberato), non un muro di 404.
5. **Sandokan / MQTT** — solo a casa, il progetto è rimasto rotto apposta.
6. **Q38** (materializzazione ratio) e **Q37** (cornice del pannello).

**Lo stato del WP630, che non è pulito.** Ci si è lavorato in SSH con il permesso
del maintainer: runtime `2.6.5-arm64` con installazione **pulita** (progetti,
configurazione e storico azzerati) e `sws-lvgl-viewer` **riavviato a mano** alle
17:15 del 2026-09-08, perché girava ancora sull'immagine di due ore prima. Il
progetto lì caricato ha una pagina con **un solo oggetto testo**, quindi lo
schermo è quasi vuoto anche quando funziona: resta da confermare se il nero visto
era solo il congelamento o se c'è dell'altro fra LVGL e Weston.

Ambiente del pannello, misurato: `desktop.target` attivo, Weston con
`xwayland=true`, il viewer connesso davvero a Xwayland (4 socket X11),
`card1-LVDS-1` a 1920×1080 — coerente con la geometria SDL2. Il browser
disabilitato è **corretto**: è la funzione nuova di PixsysOS 2.1.0 per i progetti
LVGL. E la trappola che è costata mezz'ora: quelle unit sono `systemctl --user`
dell'utente **`user`** — interrogate da root rispondono «No entries» e sembrano
assenti.

### 🎯 Rilasciata la 2.6.5 — pronta da compilare e installare (2026-09-08)

`main` contiene tutto: il lavoro notturno (`fix/mqtt-topic-vuoto`, squash) più
l'allineamento SSH descritto sotto. Tag annotato `2.6.5`, pushato.

**Le prove che restano al maintainer**, in ordine di valore:

1. **WP630 appena resettato (ufficio)** — è il banco di prova della modifica SSH. Dopo il
   factory reset il deploy **deve** fermarsi con l'avviso e il pulsante «Dimentica la vecchia
   chiave e riprova»; il pulsante toglie la chiave vecchia ma **non installa** quella nuova,
   quindi serve comunque `ssh-copy-id`. Poi: il pannello deve mostrare SWS e non Cockpit.
2. **Sandokan / MQTT — solo a casa.** Il progetto è rimasto rotto apposta: apri Sorgenti,
   salva (la potatura toglie la riga senza topic), ridistribuisci, e verifica che `mqtt-casa`
   si colleghi e **resti su**.
3. **Q38** (materializzazione ratio) e **Q37** (cornice del pannello, sul dispositivo).

**Rami**: in locale è rimasto solo `main`. `feat/lvgl-gap`, `fix/sws-display-path-loop` e
`test/validazione-2026-09-06` erano già dentro `main` **per contenuto** — verificato file per
file, non per ancestry — e mergiarli avrebbe fatto tornare indietro il repo (il ramo di
validazione dichiarava ancora `2.5.0`). Cancellati in locale; su origin lo erano già.
**Resta da cancellare su origin `fix/mqtt-topic-vuoto`**, quando vuoi.

### 🔐 La specifica SSH, e il punto in cui non la rispettavamo (2026-09-08)

Tre regole dichiarate dal maintainer: `user` sono le credenziali **limitate** dell'utente
finale (`user`/`123456` è solo di prova, il cliente definirà le sue); `pixsys` è l'accesso
**privilegiato**, utile solo ora in test, e nessun comando di produzione può presupporlo; la
chiave SSH **non si cancella mai da sola** — se cambia dopo un factory reset la connessione
deve fallire, e l'utente si agevola con un pulsante, non si scavalca.

Sui primi due punti eravamo a posto, ed è stato verificato: `123456` non compare come
credenziale da nessuna parte, `pixsys@` non è cablato in nessun comando eseguito (solo nella
documentazione e nella riga d'uso di `scripts/yocto/deploy.sh`), e il percorso di produzione —
il container — non esegue **un solo `sudo`**.

Sul terzo **no**. Il pulsante era stato scritto il 2026-09-07, ma
`StrictHostKeyChecking=no` era rimasto in **sedici** invocazioni. E quell'opzione non fa
quello che sembra: da `ssh_config(5)`, con `no` una chiave *cambiata* lascia proseguire la
connessione disabilitando password e keyboard-interactive — **non** la chiave pubblica. Su un
dispositivo con `ssh-copy-id` già fatto, il deploy verso un host che aveva cambiato identità
sarebbe passato in silenzio, e il pulsante non sarebbe mai comparso. Il 2026-09-07 il guasto
si è visto **solo** perché il reset aveva cancellato anche `authorized_keys`.

Ora è `accept-new` ovunque: primo contatto invariato, chiave cambiata rifiutata.
`check_chiave_host.sh` ha una regola che lo sorveglia, **provata rossa** su un'invocazione
vera — la prima prova era un falso negativo perché `sed` aveva colpito la citazione in un
commento invece del codice.

### ⚠️ La CI era rossa da tempo, e adesso si sa perché — ramo `fix/ci-toolchain` (2026-09-09)

Il maintainer ha ricevuto la mail di GitHub sul push della 2.7.0: **Rust lint** e **Rust
audit** rossi, **Rust build & test** e **SBOM** mai partiti (dipendono dal lint), tutto il
lato TypeScript verde (208 vitest anche là), DCO «saltato» perché gira solo sulle pull request.

**Rust lint moriva in 13 secondi, senza compilare niente.** `ci.yml` pinnava la toolchain
**1.75** (dicembre 2023). Il `Cargo.lock` è in formato 4 (serve cargo ≥ 1.78) e le
dipendenze `time`/`icu` vogliono ≥ 1.88: cargo 1.75 non riusciva nemmeno a leggere il
lockfile, «exit code 101». Quindi il «fmt e clippy rossi» annotato qui sotto il 2026-09-08 era
solo la metà: anche dopo il `cargo fmt` quei job non potevano passare. Rimedio sul ramo:
toolchain CI **1.94** (quella delle macchine di sviluppo, così `cargo fmt --check` dice la
stessa cosa qui e là), `rust-version = "1.88"` in `Cargo.toml` (la MSRV vera, verificata con
`cargo +1.88 check --workspace`), documenti allineati (README, CONTEXT, TESTING_GUIDE,
CLAUDE_CODE_SETUP).

**Rust audit non arrivava nemmeno a guardare le dipendenze.** Il registro del job, letto dal
maintainer: cargo-audit **0.21.0** (pinnato in `ci.yml`) non sa leggere il database degli avvisi,
che dal 2026 porta punteggi CVSS 4.0 — «unsupported CVSS version: 4.0», exit 1. Rimedio:
cargo-audit 0.22.2, che è quello che gira in locale. Passato quello, il job avrebbe detto la
verità: **5 vulnerabilità**, le stesse cinque «a monte» del referto
(`rsa` via async-opcua senza correzione esistente; `rustls-webpki` 0.102 via rumqttc, la cui
correzione rompe il provider ring). Ora `sws-runtime/.cargo/audit.toml` le dichiara ignorate
**una per una, con il perché accanto** — un avviso nuovo fa fallire il job come deve. Da
rivedere quando rumqttc o async-opcua si aggiornano.

**Gli avvisi gialli «Node.js 20 is deprecated»** riguardano le *azioni* di GitHub (checkout,
setup-node, pnpm), non il nostro codice: GitHub le esegue su Node 24 comunque, sono avvisi e
non errori. Alzate a `checkout@v5`, `setup-node@v5`, `upload-artifact@v5`,
`pnpm/action-setup@v4`; Node del progetto in CI da 20 (fine vita aprile 2026) a 22.

**Il disco di theobroma era al 100 %** (503 MB liberi su 1,5 TB) — la verifica della MSRV è
fallita al primo colpo per «No space left on device», e la build delle immagini sarebbe morta
allo stesso modo. Tolto `target/debug` del workspace con `cargo clean --profile dev` (57,8 GiB,
rigenerabile: il prossimo `cargo build` ricompila da zero, HOWTO §2). Liberato quello si è
**ancora al 97 %**: il resto è `~/yocto` (la build Yocto Pixsys), voluta e **da non toccare** —
parola del maintainer, che non aveva chiesto indagini sul disco. Restano
da togliere, quando si vuole: la toolchain `1.88` installata per la verifica
(`rustup toolchain uninstall 1.88`) e la cartella `target-msrv` nello scratchpad della sessione.

**Primo giro con la toolchain nuova (`6a8ce23`): fmt verde, clippy rosso, exit 101.** I
registri dei job richiedono un token e non si leggono dall'API pubblica; l'annotazione dice solo
«exit code 101». La causa più probabile, e l'unica coerente con «fmt passa, clippy no»: il
runner `ubuntu-latest` non ha le librerie di sistema che il README elenca come prerequisiti non
opzionali (SDL2, libdrm, FreeType, libclang per bindgen, python3-dev per pyo3) — il build
script di `sws-lvgl-viewer` muore prima di qualunque riga Rust. Aggiunto un passo `apt-get`
ai due job che compilano (lint e build & test). Se anche questo giro è rosso, serve il registro
del job: dalla pagina Actions, «Rust lint» → il passo rosso → copiare le ultime righe.

**Secondo giro (`071861a`): lint, build & test, audit e tutto il TypeScript verdi** — le librerie
di sistema erano la causa. È caduto solo **SBOM**, che partiva per la prima volta: `cargo install
cargo-cyclonedx` senza versione prende la 0.5.9, dove `--output-file` non esiste. Pinnata la
0.5.9, `--override-filename sbom`, e l'artefatto raccoglie gli `sbom.json` di tutti i crate
(provato in locale: 14 file, uno per crate). Aggiunti a `.gitignore`.

**Terzo giro (`bf46d06`): tutto verde**, confermato dal maintainer sulla pagina Actions — la
prima CI verde del progetto. HOWTO §11 spiega come leggere la mail e la pagina, e la tabella
delle quattro cause. Regola: ogni strumento della CI è pinnato a una versione. Se resta
rosso, la mail di GitHub dice quale job, e il registro del job dice la riga.

### 🔒 «Connetti» a un pannello senza utenti chiudeva fuori dall'editor (2026-09-08)

Segnalato con schermata: pannello con un progetto **senza utenti**, credenziali rimaste nel
modulo, e all'atto di connettersi comparivano **insieme** «✗ unauthorized» e il modale
«Sessione scaduta — inserisci la password per continuare come admin / Password errata». Due
vicoli ciechi in uno: la sessione locale era viva, e quella password non poteva funzionare.

Catena: `connect_remote` rispondeva **401** quando il login sul dispositivo falliva; `request()`
in `client.ts` tratta *qualunque* 401 come scadenza della propria sessione e apre l'overlay.
Ma la UI controllava `result.ok` — cioè era progettata per un **200 con `ok:false`**, e quel
ramo non veniva mai raggiunto perché `request()` lanciava prima.

Tre correzioni:
1. **`connect_remote` non usa più lo stato HTTP per gli esiti remoti**: tutto nel corpo
   (`ok`/`error`/`nota`), che è ciò che la schermata sa già leggere.
2. **Il 401 di un altro runtime non è il nostro**: in `client.ts` le rotte `/api/remote/*` non
   scatenano più `sws:session-expired` (lista dichiarata, nello stile di `PATH_RIPORTANO_VERSIONE`).
3. **Il no-auth si riconosce**: se il login remoto dà 401, si sonda `GET /api/auth/whoami` senza
   token — 200 significa «nessun utente» — e allora ci si connette **senza** credenziali,
   dicendolo nella nota. Con credenziali davvero sbagliate il messaggio nomina utente e URL.

Scoperto strada facendo e utile saperlo: **gli utenti appartengono al progetto** (aprirne uno
scambia lo user store), quindi un runtime senza progetto è per forza in no-auth — è il motivo
per cui la guardia deve seminare un progetto per avere un admin.

Prove: `check_connessione_remota.sh` (25ª con stack) con **due runtime veri**, uno con utenti e
uno senza, 7 controlli sul caso esatto della segnalazione; **provata rossa** ripristinando il 401.

### 📺 Il pannello mostrava Cockpit dopo il deploy — e lo Stato non diceva niente

Due segnalazioni del maintainer del 2026-09-07 sera, stesso ramo.

**Il browser del pannello — due difetti, non uno.** Misurato sul dispositivo: `GetUrl`
rispondeva `http://127.0.0.1:9443`, cioè il **valore di fabbrica** — quindi il `SetUrl`
dell'installer *non era mai andato a buon fine*, e il blocco non aveva un ramo `else`: una
chiamata rifiutata si leggeva come un successo. Inoltre stava **dentro** il ramo «/health ha
risposto», quindi qualunque intoppo nell'attesa se lo portava via. Ora il `SetUrl` sta prima
dell'attesa, indipendente, e **stampa l'errore** col comando da rifare a mano.
Secondo difetto, sotto: `chromium-start main-app` legge l'URL **solo all'avvio**: col browser
già in esecuzione — dopo un factory reset lo è, sulla pagina di configurazione, che è il valore
di fabbrica — l'installazione riusciva e lo schermo non cambiava. Ora l'installer riavvia
`chromium@main-app.service` dopo il `SetUrl`, **solo se era già attivo** (con STOP premuto il
launcher tiene Cockpit su `wp-control` e non avvia main-app: avviarlo noi coprirebbe la via di
fuga). Copre anche il caso dell'aggiornamento: una SPA già caricata resta quella finché il
browser non riparte. Tre regole nuove in `check_systemd_units.sh` (riavvio presente, condizionato a
`is-active`, e `SetUrl` che riporta il fallimento), **tutte provate rosse** — e la prima
versione di una era un falso negativo, perché trovava la stringa dentro un `echo` di aiuto
invece del comando eseguito. Corretto anche il controllo `/health`, che provava solo HTTP:
su un aggiornamento sopra una config con TLS avrebbe dichiarato «il runtime non risponde»
a installazione riuscita.

**Lo Stato della Gestione container.** Filtrava i container sul nome esatto `sws-runtime`:
niente companion LVGL, e su una macchina pulita l'intestazione nuda di `podman ps`, che si
legge come un guasto. Ora elenca container SWS ed estranei, immagini (le 10 più recenti),
stato del companion, e dice «nessuno» a parole; in testa dichiara **dove** ha guardato
(questa macchina, oppure `utente@host:porta`). Il test che sorveglia quel comando ora
verifica anche l'escaping delle graffe del template Go — `format!` le dimezza, e con
`{.Names}` podman stamperebbe righe vuote.

### 🔑 Il factory reset che bloccava il deploy — stesso ramo `fix/mqtt-topic-vuoto`

Inciampato due volte nello stesso giorno dal maintainer: dopo il factory reset del TC620, il
deploy container si fermava con «ERROR: ssh fallito (exit 255)» e la riga utile (la chiave host
cambiata) era sepolta nello stderr di ssh. Il `known_hosts` di questa macchina è già stato
ripulito a mano (3 voci stantie: ECDSA, ED25519, RSA — backup in `known_hosts.old`).

Ora è gestito dall'editor: `run_ssh_cmd_stdin` riconosce le due righe di OpenSSH e manda alla UI
un marcatore, il pannello Container mostra un avviso che nomina il factory reset e un pulsante
«Dimentica la vecchia chiave e riprova» → `POST /api/device/hostkey/forget` (Admin, audit,
`ssh-keygen -R` sul `known_hosts` di **questo PC**, anche nella forma `[host]:porta`).

**Scelta deliberata**: la chiave non si toglie mai da sola e `StrictHostKeyChecking=no` non entra
nel codice — spegnerebbe la protezione per sempre; così la si spegne una volta, per un host, con
un gesto umano.

Prove: 2 unit test (le righe vere di OpenSSH; la validazione dell'host, che finisce in
`ssh-keygen -R`), guardia `check_chiave_host.sh` (24ª con stack, gira con una **HOME finta**:
non tocca il `known_hosts` di chi la lancia) con 12 controlli, **provata rossa** su due fronti.

### 🐛 La riga MQTT vuota che uccideva la sorgente — `fix/mqtt-topic-vuoto` (2026-09-07)

Segnalato dal maintainer: `mqtt-casa` di Sandokan in loop di riconnessione ogni 5 s con
«Broken pipe». **Non era il container, né la rete, né il broker.**

Diagnosi (fatta dai file, senza SSH sul dispositivo): il client che flappava era il runtime
**dell'editor di questa macchina** — `.run-editor/config/instance_id` = `1778ef` combacia col
client_id del log (`sws-mtkk4cm8g33iz-1778ef`), e `topics: 28` combacia con la copia editor di
Sandokan (quella in `.run/` ne ha 25). Causa: la **prima riga di `mqtt-casa` ha `topic: ''`** —
filtro a lunghezza zero, errore di protocollo MQTT 3.1.1 §4.7.3, il broker chiude appena riceve
la SUBSCRIBE. Non muore la riga: muore l'intera sorgente, e infatti i tag di casa erano fermi
mentre `mqtt-sandokan` (6 topic, pulita) funzionava — da cui «il dispositivo sembra funzionare».

**Escluso** il difetto di client_id che aveva morso questo stesso dispositivo due volte in
agosto (archivio `STATUS-2026-07_08.md`): tutti e cinque i punti che riavviano le sorgenti
chiamano `resolve_mqtt_client_ids`, e le tre sorgenti hanno `random_client_id` attivo.

Tre strati, perché ognuno copre un caso che gli altri non coprono:
1. **runtime** (`sws-plugin-mqtt`): salta le righe senza topic con un WARN che dice cosa fare →
   *un progetto già installato riparte senza toccarlo*; e non crea più il tag con id vuoto a
   ogni retry (`db.ingest("")`, succedeva davvero);
2. **salvataggio** (`PUT /api/project/sources` + `ConfigView`): le righe vuote non arrivano al
   disco → *e quindi non finiscono nel deploy*. Si potano invece di rifiutare con 400 (come si
   fa per gli id duplicati) perché una riga vuota non contiene lavoro da perdere;
3. **validatore**: errore sulla riga senza topic (col perché), avviso su quella senza tag.

Prove: 2 unit test nel plugin, 4 vitest, guardia `check_mqtt_topic_vuoto.sh` (23ª con stack)
**provata rossa**. 452 test Rust, 181 vitest, clippy 0, 13 statiche verdi.

**Da fare col maintainer**: il progetto è rimasto rotto apposta — apri Sorgenti, salva, ridistribuisci
sul dispositivo (dopo il factory reset + 2.1.1) e verifica che `mqtt-casa` si colleghi e resti su.


### 🧪 `test/validazione-2026-09-06` — il ramo da provare, poi merge su main + push

**Tutto pushato su origin il 2026-09-07** (main con la revisione documenti, i sei rami Q,
`fix/revisione-documenti` e questo ramo): da qualunque macchina, `git fetch` e
`git checkout test/validazione-2026-09-06` bastano per il collaudo.

Contiene **tutte e sette le questioni chiuse il 2026-09-06** (la pila è lineare, la cima
contiene tutto): Q27 tipo, Q42 scaling script, Q17 ricette, Q35 (solo docs), Q38 ratio,
Q37 cornice, Q41 risorse chat. Verificato sul ramo: 450 test workspace, 172 vitest, clippy 0,
13 statiche + 8 guardie con stack dell'area toccata, tutte verdi.

**Collaudo a mano (in ordine di valore):**

1. ✅ **Q41 — confermata dal maintainer il 2026-09-07.** La riga ◔ coi token compare e cresce
   a ogni risposta con la chiave vera. Niente da rifare.
2. **Q38** — apri un progetto in «solo proporzioni» con pagine senza misure (o creane una
   nuova): la pagina mostra subito bordo/riempimento T-52, il progetto risulta da salvare,
   e dopo il salvataggio le misure stanno nel file.
3. ✅ **Q27 — verde il 2026-09-07** con `./scripts/check_tipo_scrittura.sh` (10 controlli su 10,
   compreso il difetto storico: `"true"` ora arriva come booleano, non come stringa).

   > **Il testo di prima mandava su una strada senza uscita**: diceva di scrivere «abc» in un
   > setpoint, ma quel widget filtra già a monte (`<input type="number">` sul web,
   > `lv_textarea_set_accepted_chars` su LVGL) e non è nessuno dei quattro percorsi che Q27
   > protegge (`PUT /api/tags/:id`, WebSocket, ricette, script Python). Per provarlo a mano serve
   > un `button` con `write_value: abc`, uno script, o una ricetta — e un progetto che **dichiari**
   > i tag: su un progetto senza tag il tipo è ignoto e per disegno non vincola.
4. ✅ **Q17 — verde il 2026-09-07** con `./scripts/check_ricette.sh` (8 controlli su 8: il 403
   nomina il tag vietato, l'all-or-nothing regge, e l'audit firma l'utente autenticato).
5. **Q37** — sul TC620 (quando capita): pagina più piccola dello schermo → cornice neutra
   scura uniforme, non spazzatura video.

Dopo il tuo ok: squash merge su `main` (un merge per ramo, nomi già in questa sezione) e push
— **su tua istruzione**, come da regola.


### ✅ Q41 + Q37 + Q38 — il terzo giro di questioni, sui rami impilati (2026-09-06, sera)

- **Q41 — la chat mostra token e credito** (`feat/Q41-risorse-chat`): frame `risorse` dopo ogni
  turno (il dato era già in `Risposta.usage`, zero chiamate extra) sommati per conversazione;
  frame `saldo` all'apertura, solo per chi lo espone (Kimi ha `/v1/users/me/balance`; Anthropic
  non espone il saldo con la chiave d'uso — verificato). Riga presente di default, nascondibile
  col ◔ (preferenza per-utente nel browser); vale anche per la finestra staccata.
  **Da provare con la chiave vera**: `SWS_AI_FAKE` non produce `usage`.
- **Q37 — la cornice attorno al foglio sul pannello è deliberata** (`fix/Q37-cornice-lvgl`):
  il neutro delle bande web (#0f172a) — `fill_rect` condizionale su SDL2, `riempi()` una volta
  su DRM. Il taglio resta dichiarato. **Prova visiva da pannello vero.**
- **Q38 — in `ratio` le misure si scrivono nel file** (`fix/Q38-ratio-materializza`): `addPage`
  semina la risoluzione di riferimento, `useMaterializzaRatio` sana i progetti vecchi
  all'apertura (marcandoli sporchi: modifica vera, salvataggio esplicito).

Stato: 450 test workspace, 172 vitest, clippy 0, build verdi. **14 vive + 28 archiviate = Q1..Q42.**

### ✅ Q35 — chiusa senza codice: l'esplicito esisteva già (`visible`)

Il maintainer aveva scelto l'opzione 2 (campo `disabled` esplicito); la verifica pre-implementazione
ha scoperto che **è già realizzata sotto il nome `visible`** — campo statico + `visible_tag`
dinamico in tutti e tre gli specchi, checkbox nel pannello, fantasma 0.35 in editor, applicazione
live su LVGL, voci nel manuale. Aggiungere `disabled` avrebbe violato la regola UI n. 2 (mai due
punti del pannello per lo stesso dato). Deciso su queste premesse: si chiude constatando la
coesistenza — fuori-pagina e visibilità in OR, parcheggio esente dal validatore, `visible: false`
ancora validato e resuscitabile da tag. La semantica completa è nella scheda archiviata.
Zero righe di codice: il valore della sessione è la scoperta, registrata prima che qualcuno
implementasse un doppione. 17 vive + 25 archiviate = Q1..Q42.

### ✅ Q17 — la soglia per-tag vale anche per le ricette, su `fix/Q17-ricette-soglia` (impilato su Q42)

Terza della famiglia dei confini di scrittura (Q27 il tipo, Q42 lo scaling, Q17 il **chi**).
Opzione 1 scelta dal maintainer, con semantica **all-or-nothing**: un setpoint sopra il ruolo
→ 403 con l'elenco, niente applicato. In più l'apply ora firma l'audit hash-chained
(`recipe.apply` / `recipe.apply_denied` con l'utente autenticato — prima era l'unico percorso
di scrittura senza traccia, e lo storico si fidava dell'`applied_by` autodichiarato).
Guardia nuova `check_ricette.sh` (21ª con stack, si porta il suo progetto perché nessun
template ha ricette né `write_min_role`), 8 controlli, **provata rossa**. 209 test sws-web,
clippy 0. Scheda archiviata: 18 vive + 24 archiviate = Q1..Q42.

### ✅ Q42 — gli script scrivono in unità ingegneristiche, su `fix/Q42-scaling-script` (impilato su Q27)

La scoperta collaterale di Q27, chiusa il giorno stesso col giro «proponi → decidi → implementa
→ archivia». `tags.write` era l'unico dei quattro percorsi senza `scale_to_raw`: uno script che
scriveva un tag scalato posseduto da un plugin consegnava al PLC l'eng come raw. Prima di
toccare il motore si è misurato il rischio della doppia compensazione (nessun template del repo
definisce scaling; il maintainer ha confermato per i progetti reali). Fix di una riga speculare
a `write_tag`, contratto nel docstring, unit test 4-20 mA (eng 50 → raw 12 sul bus, eng 50 nel
fallback virtuale) **provato rosso e verde**. 450 test workspace, clippy 0. Scheda archiviata:
19 vive + 23 archiviate = Q1..Q42.

### ✅ Q27 — il `data_type` è un contratto, su `fix/Q27-tipo-in-scrittura` (da confermare e mergiare)

Prima questione chiusa col nuovo giro «proponi → decidi → implementa → archivia». Politica
scelta dal maintainer: **coercizione senza perdita** (Int→float, Float intero→int,
`"true"`/`"false"` e stringhe numeriche; il resto 400 col motivo). Un solo punto di verità —
`TagDb::coerce_for_write` + mappa `data_types` in `sws-core` — chiamato da PUT, WebSocket,
ricette e script Python; l'editor mostra già gli errori (toast F3.7), zero modifiche client.
Prove: 2 unit test nuovi (449 totali workspace), guardia `check_tipo_scrittura.sh` (20ª con
stack) **provata rossa** spegnendo la coercizione — vede anche il difetto originale, la stringa
`"true"` conservata su un tag bool. Scheda archiviata con la decisione; **scoperta collaterale
Q42**: gli script scrivono senza `scale_to_raw`, unico percorso dei quattro — aperta, non decisa.

Verifica rapida a mano, con lo stack su:
```bash
curl -s -X PUT localhost:8444/api/tags/demo.cmd.enable -H 'Content-Type: application/json' -d '{"value":"abc"}'
# → 400 {"error":"il tag «demo.cmd.enable» è dichiarato bool, ricevuto string («abc»)"}
```

### 🧹 Revisione dei documenti — fatta il 2026-09-06, su `fix/revisione-documenti`

Cinque mesi di pianificazione rimessi a dire il vero, col piano approvato in
[`docs/archive/2026-09-06-revisione-documenti.md`](docs/archive/2026-09-06-revisione-documenti.md):

- **`docs/OPEN_QUESTIONS.md` 3476 → 1366 righe**: 21 schede decise-e-realizzate, **ognuna
  verificata sul codice prima di archiviarla** (l'artefatto che dichiara, non la prosa),
  spostate integrali in [`docs/history/OPEN_QUESTIONS-chiuse.md`](docs/history/OPEN_QUESTIONS-chiuse.md)
  col timbro e la prova. Le cinque schede che si contraddicevano (testa «Decided», coda «not yet»)
  risolte **con un fatto**, non con una decisione. Restano vive 20 schede.
- **`STATUS.md` 4022 → ~810 righe**: luglio e agosto integrali in
  [`docs/history/STATUS-2026-07_08.md`](docs/history/STATUS-2026-07_08.md); le ~76 voci del log
  piatto «Release 2.1.0» hanno finalmente intestazioni markdown. Una riga per gruppo in «Storico».
- **`docs/plans/README.md`** (nuovo): 20 piani, ognuno con esito verificato ed evidenza; riga di
  stato in testa ai 14 fatti. `global-scripts-template-snippets.md` è **segnalato come falso**
  (punta a un file mai esistito) ma la rimozione è una chiamata del maintainer.
  *(Aggiornato l'11-09-2026: i 19 piani conclusi o superati — `global-scripts-template-snippets.md`
  compreso — sono passati in [`docs/archive/`](docs/archive/README.md), con i 33 riferimenti
  riscritti. In `docs/plans/` restano i 6 ancora in gioco.)*
- **`docs/CONTEXT.md` §3** riscritta contro il codice di oggi (era «as of June 2026»).
- **Guardia nuova `scripts/check_documenti.sh`** (fra le statiche, provata rossa in due modi):
  vivo + archivio = Q1..Q41 senza buchi né doppioni, ogni `Q<n>` citato in STATUS / TESTING_GUIDE /
  CONTEXT / codice si risolve, ogni scheda archiviata porta il timbro.
- Quattro affermazioni stantie corrette qui dentro con la data (push fatti, comando `--delete`
  riscritto, ramo T-51 inesistente, punto F9c superato dai seguiti di Q14).

**Da decidere dal maintainer** (il report è il prodotto della revisione): le 20 questioni vive —
elenco corto consegnato a fine sessione. In sospeso anche: i **5 rami su origin** ancora da
cancellare col comando corretto (vedi sotto), e la scheda Q16 «riverificata: metà è fatta».

### ✅ T-52 e il fix Q30 — mergiati in `main` il 2026-09-05 (pushati il 2026-09-06)

Confermati a schermo dal maintainer, poi due squash merge distinti su `main`
(`27f19ac` T-52, `c3099cd` il fix). L'albero di `main` è **byte per byte identico** al ramo di
prova su cui la conferma è avvenuta. I rami di lavoro sono stati chiusi; il maintainer ha
pushato tutto il 2026-09-06 (`4ddacc5..b0e0e6c`, coi tag).

**T-52 — il limite della pagina è morbido.** Il colore si ferma al bordo (con il tavolo neutro
attorno, e le bande del letterbox nel viewer `ratio`); il bordo trattiene con ~24 px schermo di
resistenza ma lascia uscire chi trascina con decisione; un oggetto portato interamente fuori dal
foglio è **parcheggiato** — resta nel file, si vede grigio in editor, e non viene disegnato né nel
browser né sul pannello né controllato dal validatore. Il piano è
`docs/archive/2026-09-04-limite-pagina-morbido.md`, le nove correzioni che l'analisi gli ha fatto
sono in `docs/archive/2026-09-05-T-52-sessioni-B-E.md`.

**Fix Q30 — «Aggiorna progetto» rifiutava ogni salvataggio successivo.** Trovato dal maintainer
*mentre* provava T-52. `/api/project/migrate` riscrive `project.yaml` e la sua risposta porta
l'ETag nuovo; il client lo buttava, e da lì ogni salvataggio prendeva un 409 con scritto «qualcun
altro ha modificato il progetto» — dove il qualcun altro era lui stesso. Corretto anche il gemello
sulla rinomina del progetto aperto, che nessuno aveva ancora colpito.

**Due guardie nuove**, entrambe provate anche rosse, che sono la parte che sopravvive:

- `check_off_page.sh` — la tabella di casi del «fuori pagina» è dichiarata come **dato** in Rust e
  in TypeScript, e la guardia le confronta riga per riga; più il controllo che i due crate
  **chiamino** `is_off_page` invece di riscriverlo.
- `check_versione_progetto.sh` — legge il **corpo** di ogni handler che scrive un file di progetto,
  lo classifica (confronta `If-Match` / riporta la versione / scrive da sé) e pretende che il
  client lo copra nel modo giusto. Una rotta nuova non classificata la fa fallire. Esiste perché il
  difetto Q30 era nato da una frase in prosa — «se cambia lì, cambia qui» — che ha mentito per due
  settimane senza che niente lo dicesse.
- `check_soft_edge.sh` — il limite morbido misurato col mouse vero: fra la funzione pura e
  l'oggetto che si muove ci sono la gabbia della presa, gli offset, lo zoom e la cascata di snap, e
  nessun unit test vede quel tratto.

Stato al merge: 164 test editor, `cargo test --workspace` 441 passati, **11 guardie statiche**
verdi, `check_lvgl_parity` verde a 238 campi.

#### 🔜 Da fare, in ordine di costo

1. ~~Il push di `main`~~ — **fatto dal maintainer il 2026-09-06**.
2. **`check_f7.sh` ha un rosso preesistente e ha torto lei.** Misura il colore del testo di un
   oggetto e lo confronta con `var(--brand-text)`, il token del **tema dell'app**; ma Q18 ha
   deciso che quel colore viene dallo **sfondo della pagina**, via `--synoptic-text`. Sono due cose
   diverse per costruzione, e la guardia passa solo quando tema e sfondo pagina hanno per caso la
   stessa polarità. Verificato che non c'entra T-52: `--synoptic-text` non compare nel diff.
   Correzione: una riga nel measure, sondare `--synoptic-text` dentro il canvas.
3. **Le schermate del manuale mostrano il canvas di prima di T-52** —
   `docs/manual/screenshots/02_editor_main.png` e le vicine. Da rifare dalla macchina che ha il
   progetto `demo-manual` coi suoi 109 oggetti: rifarle su un progetto diverso darebbe schermate
   sbagliate in un altro modo.
4. **`check_viewer_layout.sh` non può passare in nessun checkout**: crea un progetto dal template
   `demo-items`, che non esiste più (ci sono `demo-items-lvgl` e `demo-items-web`). E la stessa
   guardia esce `7` **senza una riga di output** quando manca `LD_LIBRARY_PATH` a libpython — lo
   stesso difetto già corretto in `check_project_write_safety.sh`, stessa toppa.

### ✅ Tutto mergiato in `main` il 2026-09-06 — **e pushato** (`4ddacc5..b0e0e6c`)

`main` è a `e89a830`, **quattro commit sopra origin**, albero pulito. Confermato a schermo dal
maintainer (T-52, i tre difetti minori, e il tema chiaro provato commutando l'IDE).

| Commit | Cosa |
|---|---|
| `27f19ac` | T-52 — il limite della pagina è morbido |
| `c3099cd` | Q30 — «Aggiorna progetto» rifiutava ogni salvataggio successivo |
| `af657f9` | manutenzione: guardie rotte, il blocco del pannello, il tema chiaro |
| `e89a830` | tre corse in `ponte.test.ts`: la suite era intermittente |

#### I rami: cosa ne è stato

**Verificato prima di cancellare**, perché il progetto usa lo squash merge e un ramo già mergiato
risulta comunque «non mergiato» per ascendenza — la parentela non dice niente, conta il contenuto.

| Ramo | Esito |
|---|---|
| `fix/manutenzione-notturna` | mergiato in `af657f9`; albero di `main` **byte per byte identico** al ramo |
| `fix/editor-pannello-minori` | contenuto dentro il precedente (verificato con `merge-base --is-ancestor`) |
| `feat/T-50-chat-ai` | **già in `main`**: 5 righe caratteristiche su 5 presenti |
| `origin/feat/lvgl-gap`, `origin/feat/editor-runtime-chiarezza` | **già in `main`**: 5 su 5 |
| `origin/feat/chat-staccata-e-python` | **già in `main`**: 4 su 5 |
| `origin/fix/sws-display-path-loop` | **già in `main`**: i tre file di codice sono byte per byte identici, e il `PathExists=` che il fix toglieva non c'è più |
| `feat/scada-f6`, `feat/scada-f7` | **pre-riscrittura**, del 23 agosto. Solo 1 riga su 8 ritrovata in `main` — ma quel codice è stato riscritto da T-46 in poi, quindi la misura non prova niente in nessuna direzione |

I due pre-riscrittura non esistevano su origin: cancellarli sarebbe stato irreversibile, quindi
prima sono stati **archiviati con un tag** — `archivio/scada-f6` e `archivio/scada-f7`, locali e non
pushati. Se un giorno servisse qualcosa da lì, i commit ci sono ancora.

Tutti i rami locali sono spariti: resta **solo `main`**.

#### 🔜 Cosa resta

1. **Il push**, quando lo si vuole: `git push origin main` (quattro commit) e i tag di archivio
   `git push origin archivio/scada-f6 archivio/scada-f7` se li si vuole al sicuro anche su GitHub.
2. **I rami su origin non sono stati toccati** — cancellarli è un push, e serve un'istruzione
   esplicita:
   Il primo tentativo (2026-09-06) è fallito **in blocco**: conteneva
   `feat/T-52-limite-pagina-morbido`, che su origin non c'era più, e git rifiuta tutto il push se
   un riferimento non esiste. I cinque rami sono quindi ancora là:
   ```bash
   git push origin --delete feat/T-50-chat-ai feat/lvgl-gap \
       feat/editor-runtime-chiarezza feat/chat-staccata-e-python fix/sws-display-path-loop
   ```
3. **Le schermate del manuale** mostrano ancora il canvas di prima di T-52: vanno rifatte dalla
   macchina che ha il progetto `demo-manual`.
4. **F2 non è mai stato provato sul vetro**: vuole un avvio `--backend drm` con pagina e display di
   misura diversa. La matematica ha sei casi provati, il comportamento no.

### ▶ Cose rimaste in sospeso da prima di T-52

#### 👁 T-51 / fase 3 «gli occhi» — in `main` (`5af3be4`), da provare con un modello

L'assistente ha lo strumento `istantanea_pagina`: restituisce un'immagine di come **LVGL** disegna
una pagina, così può verificare invece di dichiarare fatto.

> Il maintainer ha detto che **T-51 lo sta definendo un'altra sessione**: questo ramo è la fase 3
> del piano della chat, presa nel frattempo. Non toccare `docs/CONTEXT.md` per il numero.

Il pezzo di disegno che conta: **un banco di prova**, non il runtime che gira. Il viewer LVGL vuole
una porta *viewer*, e l'IDE dove si chatta gira sull'editor, che non ne ha — e sul dispositivo,
dalla 2.4.0, l'IDE non c'è più. Quindi si avvia un runtime usa e getta su una copia del progetto in
una directory temporanea.

**Il banco di prova non si collega al campo**: il progetto copiato perde sorgenti, script globali,
notifiche e datastore. Senza, ogni fotografia avrebbe aperto Modbus e OPC-UA, si sarebbe presentata
al broker MQTT con lo stesso client id del runtime vero (l'incidente del 2026-08-21) e avrebbe
mandato email e Telegram. Ne segue che **i tag valgono il valore iniziale**: l'immagine dice com'è
fatta la pagina, non cosa mostra l'impianto adesso.

Verificato: `./scripts/check_istantanea.sh` (guardia nuova, fra le CON_STACK) prova la catena intera
e riapre il PNG per contare i pixel del rettangolo — 18784 su 20000 teorici. Provata anche rossa.
14 test: la lettura del PPM, il PNG, il filtro delle note, la sterilizzazione (sulla funzione **e**
sulla copia, perché una funzione giusta che nessuno invoca non protegge niente) e la forma del
blocco immagine, che è l'unica parte del percorso verso il modello provabile senza un modello.

**Da provare con un modello vero**: che l'assistente chiami lo strumento e *usi* l'immagine. Il
percorso HTTP e il blocco immagine sono scritti ma nessun modello li ha ancora esercitati — è la
stessa cosa che manca alla chat staccata.

Nota: `sws-lvgl-viewer` non è nell'immagine container **x86_64**, solo nell'arm64. Là lo strumento
dice perché non può.

#### Le due prove sul dispositivo che restano da fare

1. **Q34** — nell'IDE, uno script globale con `*/5 * * * *`: deve partire, e il campo cron deve
   mostrare il suggerimento con le forme ammesse passandoci sopra col mouse. **Questa si collauda
   a mano davvero.**
2. **Q30** — nel browser guarda le **regressioni**, non la corsa: che i salvataggi vadano, che
   backup/restore/import funzionino, che niente si pianti. La corsa in sé **non è riproducibile a
   mano** — la finestra è di millisecondi, due salvataggi da due schede sono lontani secondi — e la
   prova sta nel caso 6 di `./scripts/check_project_write_safety.sh` (10/10, e rosso disattivando
   il lock).

E le tre che nessuna guardia prova: il **Deploy completo** verso un dispositivo vero attraverso la
porta stretta `--no-admin`; la **chat staccata** con una proposta di modello vera;
`e2e/chat-ai.spec.ts`.

#### Cosa si potrebbe prendere in mano adesso

Nessuna di queste è iniziata, e ognuna sta in una sessione:

- **Q33** — lo «Stop» dell'acquisizione viene annullato in silenzio da un salvataggio delle
  Sorgenti: fermi l'impianto per lavorare in sicurezza e un salvataggio lo riavvia. Tre opzioni in
  scheda, **serve la tua scelta** prima di partire (l'opzione 1 — un `armed` esplicito nel
  supervisore — è 2-3h e prepara Q8-E).
- **La spia mancante nell'IDE** per uno script globale non schedulato: l'errore del cron va nel log
  e nel validatore, ma chi non guarda il log non lo scopre (addendum a Q34).
- **Q30, il pezzo che resta**: due schede che salvano la *stessa* sezione. Nessun lock lo risolve,
  serve un controllo ottimistico — e `calcola_impronta` è la granularità sbagliata (darebbe 409 a
  chi salva un tag perché un altro ha mosso un rettangolo). Serve un'impronta del solo
  `project.yaml` o un contatore di versione, che ora è facile: c'è un punto solo dove incrementarlo.
- **Il video della demo**, unico residuo di Fase 5 — task tuo, fuori dallo scope di Claude Code.

# x86_64, nessun SDK richiesto
./scripts/build_container_x86_64.sh --push
# aarch64 generico (Raspberry Pi, VM arm64): nessun SDK, tutto sotto QEMU
./scripts/build_container_aarch64_generic.sh --push
# aarch64 Pixsys: richiede l'SDK Yocto in /usr/local/oecore-x86_64/
./scripts/build_container.sh --push
```

Poi sul dispositivo: `./deploy/container/install-container.sh --pull`.

**Il primo dispositivo aggiornato è anche il primo collaudo del giro di deploy attraverso la
porta stretta** — la guardia dimostra che le rotte ci sono e rispondono, non che `remote_deploy`
arrivi in fondo. Se qualcosa non torna, la via di recupero è togliere il `#` dalla riga `Exec=`
in `~/.config/containers/systemd/sws-runtime.container` e
`systemctl --user daemon-reload && systemctl --user restart sws-runtime`: quella riga è già
scritta là dentro di proposito, perché `Exec=` sovrascrive il comando dell'immagine per intero e
ricomporlo a memoria su un dispositivo in campo vuol dire sbagliarne un pezzo.

**Cosa c'è dentro** (i sette commit sono nella history del ramo, con il dettaglio):

1. la chat dell'assistente si stacca in una finestra propria — l'ultimo pezzo del piano di T-50;
2. `POST /api/script/check` compila Python **senza eseguirlo**, più `controlla_python`,
   `leggi_script`, `schema_python`;
3. le regole del validatore sugli script globali, e il `child` delle celle di griglia che prima
   non veniva validato;
4. il diff dell'assistente ora **vede il Python**, riga per riga;
5. `--no-admin` diventa il default sui deploy, nella forma «porta stretta» invece che «porta
   assente»;
6. il passo AST nel controllo Python — vedi sotto, è la storia più istruttiva della sessione;
7. la riga `Exec=` pronta nel quadlet.

**Tre difetti vivi trovati strada facendo**, e due erano peggio di quel che stavo aggiungendo: il
cron che non capisce `*/5` e **non parte mai** in silenzio (**Q34**, registrata, non risolta); il
diff che mostrava «nessuna modifica» su una proposta che riscriveva una funzione; un bottone
dentro una cella di griglia che puntava al nulla senza che niente lo dicesse.

**La storia da ricordare**: il maintainer ha installato RestrictedPython su richiesta, e il ramo
del test sul sandbox — che prima si **saltava**, quindi non l'aveva mai eseguito nessuno — è
fallito subito, scoprendo un difetto nel disegno: `compile_restricted` compila `import os` e
`open(...)` senza obiettare, perché non sono costrutti proibiti ma nomi che a esecuzione non
esistono. Serviva il passo AST. Un test che si salta in silenzio è verde e cieco proprio sul
comportamento per cui esiste.

**Non provato, e va provato sul dispositivo:**

- il **giro completo del Deploy** verso un dispositivo in `--no-admin`;
- la **chat staccata con una proposta vera** dal modello (serve la chiave);
- la prova end-to-end della chat (`e2e/chat-ai.spec.ts`), che non è mai girata.

**Nota per i test Rust**: servono `LD_LIBRARY_PATH` verso la libpython di pyenv, altrimenti il
binario di test non parte. `export LD_LIBRARY_PATH=$(python3 -c 'import sysconfig;print(sysconfig.get_config_var("LIBDIR"))')`.

**Domande aperte accumulate in questa sessione**: **Q32** (quale delle due porte è la via normale
per modificare un progetto), **Q33** (`system/stop` annullato dal Salva delle Sorgenti), **Q34**
(il cron). Q8 ha ora un `Decided` del maintainer per l'opzione A.

---

### 0. Lo stato reale dopo il trasloco su frodo (2026-08-31, sera)

Il lavoro del **2026-08-31** è **su `main`**: i due rami (`fix/sws-display-path-loop`,
`feat/lvgl-gap`) sono stati squash-mergiati, pushati e rilasciati come **2.3.4**. I rami
esistono ancora su locale e su `origin` — verificato dalla sessione su theobroma che **non
contengono nulla di assente da `main`** (unica differenza: due righe di testo che main ha già
corretto). La cancellazione resta decisione del maintainer.

**Il lavoro è ripreso su `frodo`** (`pixsys@frodo`, `/home/pixsys/sws`), theobroma era al 99%
di disco. Verificato sulla macchina nuova, il 2026-08-31:

| | Esito su frodo |
|---|---|
| `cargo check --workspace --all-targets` | ✅ verde, 14 crate compreso `sws-lvgl-viewer` (clang 19 + SDL2 2.32 di Debian 13 vanno bene) |
| `cargo test --workspace` | ✅ **318 passati, 0 falliti** |
| `pnpm build` | ✅ verde (da lanciare **dentro `sws-editor/`**: fuori, `pnpm` non esiste) |
| `./scripts/check_static.sh` | ✅ **7 guardie statiche verdi** (le altre 13 vogliono uno stack in ascolto) |
| Prerequisiti di sistema | ✅ clang/libclang, SDL2, freetype, python3-yaml, qemu-user-static, binfmt, uidmap, podman 5.4.2. Mancano `rsync`, `skopeo`, `fuse-overlayfs` (nessuno indispensabile) |
| SDK Yocto | ✅ `/usr/local/oecore-x86_64/` (Pixsys 1.8.0, sysroot con libpython3.12, SDL2, libdrm) |
| Rete verso il WP630 | ✅ `192.168.1.120` risponde (la `/23` di `ens18` copre 192.168.1.x) |

Trappole di frodo, imparate durante il trasloco:

- **`pnpm` arriva da corepack**, che legge `packageManager` dal `package.json`: funziona solo
  dentro `sws-editor/`. Da altrove, `command not found`.
- **`python3` è pyenv 3.11.2** (`~/.bashrc` fa `pyenv init`), il Python di sistema è 3.13.5. Un
  controllo lanciato con `sudo` o da shell non interattiva usa un Python diverso da quello del
  maintainer, e può **passare per il motivo sbagliato**.
- **`rsync` non c'è**: per i trasferimenti, `tar cf - dir | ssh host 'tar xf -'`.
- **Il percorso dell'SDK è cablato in tre script** (`build_container.sh:66`,
  `build_containers_all.sh:68`, `yocto/build.sh:41`): deve stare in `/usr/local/oecore-x86_64/`.
- Identità git **locale al repo** (`Mauro Soligo <mauro@soligo.net>`), non globale.

**Il referto integrale del trasloco è in `docs/archive/2026-08-31-trasloco-frodo.md`** — sta solo
su theobroma e va ancora portato qui.

### 0-bis. `--istantanea`: si può guardare il pannello senza il pannello

La cosa più utile della giornata, e non era nel piano. Il viewer disegna una
pagina, salva un'immagine PPM ed esce; `--tocca "x,y;x,y"` tocca lo schermo
prima di fotografare e **dice quali comandi il tocco ha prodotto**.

```
sws-lvgl-viewer --base-url http://… --page "Indicatori" --istantanea /tmp/p.ppm
convert /tmp/p.ppm /tmp/p.png
```

Costa **+21 KB** sul binario ARM (misurati), perché il rendering di LVGL era già
interamente software: SDL2 e DRM servono solo a *mostrare* il buffer.

Nelle prime ore di vita ha trovato **otto** difetti, sei dei quali silenziosi:

| Difetto | Da quanto c'era |
|---|---|
| `LV_COLOR_SCREEN_TRANSP 0`: un oggetto semitrasparente **non veniva disegnato** invece di sbiadire | da sempre |
| Le pipe che salgono venivano tagliate (origine dal primo punto invece che dall'angolo) | da sempre |
| Le celle della griglia della demo erano vuote — **anche nel browser** (`objects:` non è un campo di `GridCell`) | mesi |
| La `setpoint` era una scheda bianca con le barre di scorrimento e il valore tagliato | da sempre |
| Widget catturati a (0,0) prima del calcolo di layout — **lo stesso difetto del 2026-08-24**, ripetuto scrivendo il movimento | ripetuto |
| `o_anchor_rule` della demo: intendeva una riga verticale, i due motori ne disegnavano una orizzontale | da sempre |
| Il percorso del movimento disegnato con `points` su una `line`, che nessun motore legge | introdotto oggi |
| `lv_msgbox_create` conserva il puntatore all'array dei pulsanti: array locale → **segfault** | introdotto oggi |

Il quinto merita una riga a parte: il 24 agosto quel difetto l'aveva trovato il
maintainer davanti al pannello, in una sessione. Il 31 l'ho ritrovato in due
minuti.


# se binario e SPA sono già costruiti, aggiungere --no-rust --no-spa: salta ~10 min
```

Sul dispositivo è rimasto il progetto **`ProvaDemoWeb`**, che è del 25 agosto e
contiene un `import math` che la sandbox blocca: fa errori ogni secondo. Non è un
difetto del template — quello è sano — ma di quel progetto. **Va ricreato dal
modello e rideployato.**

### 2. I test mai fatti sul dispositivo

> 🔴 **Prima di collegarti: il WP630 è rimasto in modalità configurazione.** Misurato su
> theobroma il 2026-08-31 alle 16: uptime 442 minuti (nessun riavvio in giornata),
> `chromium@wp-control.service` attivo, `desktop.target` **inactive**. In quello stato
> `sws-display-apply.sh` si rifiuta — correttamente — di toccare lo schermo, quindi **qualunque
> prova di commutazione fallirà per il motivo sbagliato**. Serve un riavvio normale (senza
> premere STOP). Le unit della commutazione, dopo la correzione della 2.3.4, sono sane
> (`sws-display.path` active, non failed).
>
> ⚠️ **Contraddizione da sciogliere**: a metà giornata il maintainer ha detto «il test al
> riavvio funziona», ma sul WP630 non risulta alcun riavvio. Forse era un altro dispositivo.
> Il test 13 resta da rifare su un device di cui si conosce lo stato.

| | Cosa | Esito |
|---|---|---|
| 10 | **Riavvio tenendo premuto STOP** (angolo in alto a **destra**, oltre 10 s) | ✅ **2026-08-29**: compare la login di Cockpit; nel manager podman `sws-lvgl-viewer` fermo, `sws-runtime` attivo |
| 11 | Il runtime non si ferma | ✅ `/health` 200, admin 200, Cockpit 200 |
| 12 | Il log dice perché | ✅ «il launcher è in modalità configurazione (chromium@wp-control.service attivo)» |
| 13 | Ritorno alla normalità | 🔲 riavvio senza toccare nulla → il pannello torna sul motore del progetto |
| 14 | Deploy **senza riavviare il runtime** | 🔲 lo schermo commuta da solo entro una decina di secondi — **richiede la 2.3.4 sul device** |
| 15 | Progetto da `enip-demo` creato **sul dispositivo** | 🔲 si apre e mostra la pagina di partenza — **richiede la 2.3.4 sul device** |

**Il passo 10 è superato.** Era il pezzo con meno certezza: fino al 2026-08-29
era stato provato solo *simulando* la modalità configurazione (avviando a mano
`chromium@wp-control`), mai col gesto vero all'avvio. Ora è confermato che il
meccanismo del launcher Pixsys e il nostro si rispettano, e che la via di fuga
del pannello resta aperta anche con SWS installato.

Misurato in modalità configurazione: `desktop.target` **inactive** — è il
discriminante su cui si regge `sws-display-apply.sh`, e regge.

### 5. Cosa aspetta ancora una conferma a schermo

Da tre sessioni: il **pull del progetto dall'IDE**, la **sezione Python unificata**, il **colore
del testo derivato dallo sfondo pagina**. Sono lavori finiti che nessuno ha mai guardato.

### 6. Il divario che resta fra web e LVGL

`model.rs` dichiara 238 campi. Erano **112 mai disegnati**; con `feat/lvgl-gap`
sono **71** — misurato di nuovo su `main` il 2026-08-31, non a memoria (confronto
dei nomi fra `model.rs` e `lvgl_render.rs` + `effects.rs`; il comando è nel referto del
trasloco). Le prime stesure di questa sezione dicevano 84: era il conto a metà del piano, prima
dei passi 9-10.

Chiusi il 2026-08-31: `opacity`, `z_index`, tutto il gruppo `blink_*`,
`stale_after_s`, `bad_value_style`, `show_alarm_state`, `quality_dot*`,
`text_wrap`/`text_valign`/`line_height`, `symbol_spin*`, `symbol_states`,
`motion_*`, `from_obj_id`/`to_obj_id` e le porte, `require_confirm`/
`confirm_message`/`critical`, più il gauge che segue le soglie dal vivo.

Restano, per ordine di conseguenza:

- **`require_reason` e la ri-autenticazione di `critical`** — il motivo di una
  scrittura critica non finisce nell'audit se il comando parte dal pannello.
  Servirebbe una tastiera e una sessione autenticata nel viewer.
- **`pipe_flow`** (tratteggio in movimento) e i marcatori delle pipe.
- **Grafici**: `bar_mode` (impilate/affiancate), legende, soglie,
  `pie_show_labels`, raggruppamento delle fette sotto soglia — 13 campi.
- **Trend**: il gruppo `trend_dt_*` sul formato di data e ora, i marcatori di
  allarme, la scala logaritmica.
- **`alarm_bell_sound*`** — il pannello non ha un suono.
- Il resto è editor-only (`locked`, `group_id`) o UX (`min_role`, dichiarato
  tale in `sws-core/src/project.rs`).

---

### Difetti trovati strada facendo

- **Nessun campo opzionale del progetto poteva essere cancellato** (2026-08-27).
  `merge_preserved` in `patch_project` ricopia le chiavi di primo livello che il file ha e la
  serializzazione non contiene — serve a non perdere ciò che una versione più nuova ha scritto.
  Ma azzerare un campo opzionale lo fa sparire dalla serializzazione: la conservazione lo
  scambiava per "chiave che non conosco" e **rimetteva il valore vecchio**.
  `PUT /api/project/page-layout` con corpo `null` rispondeva 204 e non cancellava niente, mentre il
  commento dell'endpoint dice che lo fa. Valeva per **ogni** campo opzionale di primo livello, non
  solo `page_layout`.
  Corretto confrontando con le chiavi che la struttura produceva *prima* della modifica — dedotte
  serializzando, non da un elenco a mano: un elenco si disallinea al primo campo nuovo, e quel
  campo diventerebbe silenziosamente incancellabile.
  Trovato **per caso**, ripristinando il device dopo una prova. Provato end-to-end sul WP630: set →
  presente, `null` → sparito, resto del progetto intatto.


- **Il riempimento `end-to-start` era rotto sul web**: partiva dal capo
  sbagliato e a livello pieno spariva del tutto. Trovato solo riscrivendo la
  stessa cosa per LVGL — due implementazioni della stessa regola si controllano
  a vicenda.
- **Il logo della demo era rotto anche sul web**: `src: logo.svg` si risolve
  alla radice del runtime, dove non c'è nulla (il logo sta sotto
  `/branding/<marchio>/`). Corretto in entrambe le varianti.
- **Q24 (nuova): il font del pannello non ha le lettere accentate.** Montserrat
  di LVGL copre solo l'ASCII, e ciò che manca non si disegna affatto. Su
  `demo-items-lvgl` mancano `—` (32 volte), `→` e `ù`. Il terzo è quello che
  conta: l'interfaccia è in italiano. I template **non** sono stati riscritti
  per aggirarlo — sarebbe nascondere il difetto.
- **Q23 (nuova): driver ROS 2**, chiesta dal maintainer. Portata ridotta da lui
  stesso: servono dati semplici agganciati a gauge/led/trend/button, non la
  rappresentazione del robot. Resta quindi solo la questione del *source*.

### Guardie nuove

`scripts/check_lvgl_symbols.sh` — la tabella dei simboli vendored del viewer
contro quella dell'editor, più l'esistenza dei file. Serve perché 7 nomi file su
11 **non** coincidono con l'id (`battery` → `battery-charging-high.svg`): chi si
fidasse della convenzione otterrebbe 7 simboli muti su 11. Provata in entrambi i
versi.

`check_demo_templates.sh` ha fatto il suo lavoro da solo: appena `image` è
diventato un tipo supportato da LVGL ha segnalato che palette, elenco solo-web e
template erano rimasti indietro.

**Aggiunte il 2026-08-31** (sui due rami in attesa di merge):

| Guardia | Cosa impedisce |
|---|---|
| `check_lvgl_types.sh` | il badge «L» della palette mente sui tipi che il pannello disegna |
| `check_systemd_units.sh` | condizioni di livello che fanno ciclare una unit, `.path` verso unit inesistenti, `ExecStart=` relativi |
| `check_static.sh` | **le altre non venivano lanciate**: a fine sessione se ne ricordavano sei, per nome, a memoria. Le lancia tutte, e fallisce se in `scripts/` compare un `check_*.sh` non classificato |

E dentro `check_templates.sh`: ancoraggi delle pipe verso oggetti inesistenti,
porte sconosciute, celle di griglia che non disegnano niente, `points` su una
`line`, `write_value` di un tipo diverso da quello del tag.

Tutte provate **anche nel verso rotto**. Una guardia che non si è vista fallire
non è una guardia.


> **SUPERATO** — vale fino alla 2.1.1; da allora sono uscite 2.2.0, 2.3.0, 2.3.1,
> 2.3.2 e 2.3.3. Tenuto perché la trappola del `[patch.crates-io]` fuori dalla
> radice del workspace vale ancora, ed è la ragione di
> `scripts/check_vendor_patches.sh`.
>
> **2.1.1 rilasciata; immagine arm64 RIPUBBLICATA il 2026-08-26.** Il pannello può
> essere aggiornato: `./install-container.sh --pull` prende `latest-arm64`.
>
> ⚠️ **Se hai aggiornato un dispositivo il 25 agosto, rifai il pull.** La prima
> immagine pubblicata sotto quel tag conteneva LVGL senza la correzione del crash
> (`[patch.crates-io]` va nella radice del workspace, e c'era finito nel manifest
> del crate — cargo lo ignora). Verificato sul WP630: quella usciva con SIGSEGV in
> 20 s sulla pagina dei grafici, questa regge 75 s. Il tag git `2.1.1` è stato
> spostato sul commit che corregge.

### 1. Il WP630 è aggiornato alla 2.1.1

Fatto il 2026-08-26 con `./install-container.sh --pull`, dal percorso documentato.
`/health` ha risposto dopo 2 s.

| | |
|---|---|
| Runtime | 2.1.0 → **2.1.1** |
| Progetto | `DemoItemsLVGL` intatto, 23 tag, 4 pagine |
| Storico | **773.861 campioni conservati** |
| Viewer | dall'immagine — **nessun binario montato a mano** |
| Pagina "Grafici e tabelle" | 20 widget, nessun crash |
| Ricarica automatica (Q20) | funziona: salvata una pagina dall'IDE, il pannello si ridisegna da solo |

Per aggiornare un altro dispositivo servono `install-container.sh` e
`sws-runtime.container` da `deploy/container/` — sul WP630 non c'erano e li ho
copiati in `/data/user/sws-container/`.

### 2. Immagini pubblicate, e quella che manca

| Tag | Stato |
|---|---|
| `2.1.1-arm64`, `9afcb27-arm64`, `latest-arm64` | ✅ **è quello dei pannelli Pixsys** |
| `2.1.1-arm64-generic`, `9afcb27-arm64-generic`, `latest-arm64-generic` | ✅ aggiornata il 26/08 |
| `2.1.1-amd64`, `9afcb27-amd64`, `latest-amd64` | ✅ pubblicata |

Tutte e tre allineate al commit `9afcb27` di `main`, verificate interrogando il
registry con token anonimo — non dal log della build.

Provate sul WP630 sulla pagina "Grafici e tabelle", quella che senza la
correzione di Q22 fa uscire il viewer con SIGSEGV in 20 secondi:

| Immagine | Esito |
|---|---|
| `2.1.1-arm64` | 75 s stabile, 0 errori |
| `2.1.1-arm64-generic` | 60 s stabile, 0 errori, 20 widget creati |

L'immagine `amd64` non contiene il viewer LVGL (verificato: solo `sws-runtime`),
quindi non era interessata dal difetto.

L'immagine **aarch64-generica non l'ho potuta fare**: quel percorso richiede
`sudo` con password, e non c'eri. Serve lanciare a mano:

```
./scripts/build_container_aarch64_generic.sh --push
```

Non è quella che usano i pannelli Pixsys (loro prendono `latest-arm64`), quindi
non blocca niente di immediato.

### 3. Da provare — le cose che non ho visto confermate da te

| Cosa | Dove |
|---|---|
| **Riaprire nell'IDE il progetto del dispositivo** | Configurazione → Runtime, sotto Deploy |
| **La sezione Python unica** | Configurazione → Python |
| **Il testo che segue lo sfondo pagina** | una pagina con sfondo scuro e tema app chiaro |

Il resto l'ho verificato dal vivo sul WP630.

### 4. Il programma: cosa resta

**E — F9c: ✅ fatto il 2026-08-26.** Il modello del pannello dichiara tutti i 238
campi del mirror autorevole; prima ne conosceva 101 e gli altri 137 sparivano in
silenzio. `scripts/check_lvgl_parity.sh` confronta le due struct e fallisce se il
web ne aggiunge uno e il pannello resta indietro — provato in entrambi i versi.

⚠️ **Dichiarato non vuol dire disegnato**, ed è la distinzione da non perdere:

- *conosciuto* — il valore attraversa il modello e sopravvive al round-trip di un
  progetto. È quello che è stato chiuso adesso, e chiude la categoria dei difetti
  **muti**;
- *reso* — esiste il codice nel `render_*`. Qui resta lavoro: rifiniture di forma
  (raggio, sfumature, zone del gauge), table/bar/pie, simboli e animazioni F6.
  Ora però è un elenco visibile, non un buco.

Il modo giusto di attaccarlo è il banco di prova: aprire le stesse pagine dei
template gemelli sui due motori e annotare le differenze, dal più vistoso al più
sottile.

**D2 — rasterizzazione SVG**: ✅ fatto e rilasciato nella 2.3.0. Simboli vendored,
simboli custom e widget `image` si disegnano con `resvg`. Misure prese prima di
cablare: binario +1,26 MB, sul WP630 10,68 MB di RAM su 2,08 GB.

### 5. Stato del WP630

> Sezione superata. Lo stato corrente è in cima al file: **2.3.2 installata
> pulita dall'IDE il 2026-08-28** dopo un factory reset, nessun binario montato
> a mano. Quanto segue descriveva la 2.1.0 ed è conservato solo per la storia.

### 6. Due trappole degli script Python, imparate a caro prezzo

Scritte nei commenti dello script del template, dove le legge chi ne scriverà un
altro:

- **niente `import`** — gli script girano in RestrictedPython con `safe_builtins`.
  Insidioso perché sul PC di sviluppo RestrictedPython di solito non è installato
  e il runtime ricade sull'esecuzione non ristretta: lì l'import passa, e si
  scopre tutto solo sul pannello;
- **una funzione non vede le costanti definite fuori** — il runtime esegue con
  `exec(codice, globals, {})`, e le assegnazioni di primo livello finiscono in un
  dizionario locale usa-e-getta.

---

## ▶ Da fare, dalle sessioni precedenti

> **Riverificato il 2026-09-12** e trasformato in piani singoli dove il lavoro era ancora vivo
> (istruzione del maintainer: "varie questioni aperte, trasformale in singoli plan"). Questa
> sezione ora punta ai piani invece di ripetere il testo.

1. ~~**Riaprire nell'IDE il progetto che sta sul runtime (pull)**~~ — **fatto**. Resta solo la
   conferma a schermo.
2. **Ruolo minimo inefficace in no-auth, l'editor non lo dice** — misura (a) confermata dal vivo
   il 2026-09-12 (`whoami` risponde Admin sintetico), dichiarazione (c) già fatta (Q36). Resta
   solo l'avviso nell'editor (b): piano in
   [`docs/archive/2026-09-12-ruolo-minimo-avviso-noauth.md`](../docs/archive/2026-09-12-ruolo-minimo-avviso-noauth.md).
3. **F9c — parità LVGL, verifica dal vivo**: il grosso è già fatto (35 tipi, 238 campi, i due
   check di coerenza esistono entrambi — verificato il 2026-09-12, `check_lvgl_types.sh` incluso,
   diversamente da quanto diceva questa voce). Resta solo il collaudo sul dispositivo, ora
   possibile (2.7.3 installata sul TC620): è la **Parte B** di
   [`docs/plans/2026-09-12-F5.3x-xy-plot-e-verifica-lvgl.md`](../docs/plans/2026-09-12-F5.3x-xy-plot-e-verifica-lvgl.md),
   non un piano a parte.
4. ~~**F5.3x — XY plot multi-coppia**~~ — **fatto**, release 2.7.3, confermato anche sul TC620
   (vedi sopra). Vedi
   [`docs/plans/2026-09-12-F5.3x-xy-plot-e-verifica-lvgl.md`](../docs/plans/2026-09-12-F5.3x-xy-plot-e-verifica-lvgl.md).
5. ~~**F7 residui minori**~~ — **fatto**, entrambe le parti (bordo per-cella griglia, rimando al
   motivo dell'ACK nello storico allarmi). Referto in
   [`docs/archive/2026-09-12-f7-residui-minori.md`](../docs/archive/2026-09-12-f7-residui-minori.md).
6. ~~**Q18 aperta**~~ — **decisa e implementata**. Resta solo la conferma a schermo.
7. **Pagine demo CasaMauro** ferme alle feature F2-F6: piano in
   [`docs/archive/2026-09-12-casamauro-arricchimento-demo.md`](../docs/archive/2026-09-12-casamauro-arricchimento-demo.md)
   — non tocca il repo, è il progetto personale del maintainer su questa macchina.

## Storico (sessioni chiuse: mergiate e verificate — dettaglio in `CHANGELOG.md` e `git log`)
**Sessioni di luglio-settembre spostate in [`docs/history/STATUS-2026-07_08.md`](docs/history/STATUS-2026-07_08.md) il 2026-09-06** — una riga ciascuna:

- 2026-09-02 · Release **2.4.0** (superata dalla 2.5.0) e divisione editor/runtime (`e98138b`, ADR 0003)
- 2026-09-01 · T-50 chat IA mergiato; chiusure delle sessioni notturne del 31/08-01/09
- 2026-08-31 · trasloco su frodo; immagini 2.3.4 pubblicate; `--istantanea`
- 2026-08-28 · lavoro sui template chiuso; `sudo` chiesto all'inizio (2.3.3)
- 2026-08-23 · Release **2.1.0** — F6 (faceplate 2.0, simboli N-stati, animazioni), F7 (table/bar/pie/allarmi 2.0), F8 (strumenti di layout), editor coerente. ~76 voci di sessione dal 2026-08-07 al 2026-08-23, integrali nell'archivio
- 2026-08-07/08 · motore LVGL fasi 1-3 (branch `feature/lvgl*`)
- 2026-08-05/06 · MQTT: client_id, riconnessione col watchdog, timeout su poll; T-41…T-45; boot con `--project`
- 2026-08-02/03 · container aarch64 generico; sorgente MQTT che moriva per sempre
- 2026-07-30/31 · Release **2026.7.0**; container x86_64 e installazione dal registry; riconciliazione dei branch


- **2026-07-09** — fix tema chiaro: righelli canvas + pannello LOG, colori hardcoded → `var(--brand-*)` (`71fb0d9`). Confermato in browser.
- **2026-07-08** — **T-38 brand Pixsys** white-label (`cfee5f1`): `public/branding/pixsys/` (brand.json 10 token, logo, favicon), `active.json` → `pixsys`.
- **2026-07-07** — **T-37 build pacchetti** (`2a991e9`): `scripts/build_deploy.sh` → 4 tarball editor/runtime × x86_64/aarch64; installer `deploy/{editor,yocto,generic-linux}`; fix `--viewer-port` mancante nei launcher.
- **2026-07-06** — **T-35 infrastruttura white-label**: `public/branding/` + loader `applyBranding()` (CSS var `--brand-*`, title, favicon); ~977 colori di chrome portati a `var(--brand-*)`.
- **2026-06-20** — **GitHub issue #2** (import progetto: `<input type=file>` smontato alla chiusura del menu → `onChange` mai eseguito), regression test `e2e/import-tags.spec.ts`; bugfix grid paste/cut in sub-celle, riscrittura `TagInput`, valore live in Variabili, auto-deploy al salvataggio.
- **T-34** — runtime mono-progetto (marker `.active-project`), versionamento progetto (`saved_by`, `POST /api/project/migrate`), no-auth mode. Verificato da `scripts/test_t34.sh` (18/18 verdi).
- **WebSocket remote bridge + no-auth + deploy relay** — `POST/DELETE /api/remote/connect`, `GET /api/remote/status`, `/ws/remote/{tags,alarms,logs}`, `POST /api/remote/deploy` (nessun fetch diretto browser→device).
- **TLS opzionale** — HTTP plain di default, HTTPS se `config/tls.crt` è presente all'avvio; endpoint admin genera self-signed / carica cert+key / disabilita, con reboot.
- **Split `dev.sh`** → `start_runtime.sh` (viewer 8443 + IDE 8444 + companion HTTP 8080) e `start_editor.sh` (IDE 8460 + companion 8090).
- **T-29…T-33** — widget canvas Bar Chart, Pie/Donut, Sparkline, Text List, Alarm Viewer inline.
- **T-28** — IDE package builder + deploy SSH su device. **T-27** — packaging generic Linux (`package.sh` + installer systemd). **T-26** — git commit/push dall'IDE. **T-25** — remote log viewer. **T-24** — project fingerprint SHA256 + dashboard Device.

**Branch**: `main` = `c4d8e62`, allineato a `origin/main`. Pulizia branch del 2026-07-27: eliminati i branch già assorbiti in `main` (`feat/T-37-build-deploy`, `fix/light-theme-ruler-log`, `feat/T-39-ide-i18n`, `feat/T-40-project-i18n`, `fix/T-40-regressions`). Aperto e **non mergiato**: `feat/project-location-and-brand-presets` (da testare in browser). Tenuti apposta: `archive/office-line-2026-05-21`, `backup/friday-phase-a1`.

---

## Remaining tasks

> Unica traccia del lavoro ancora aperto. Aggiorna man mano che gli item si chiudono.

> **Piano "migliorie editor" (2026-07-27)**: 4 blocchi decisi col maintainer — (1) stato "non salvato" ✅, `feat/dirty-state-and-save`; (2) zoom + toolbar contestuale ✅, `feat/editor-zoom-toolbar`; (3) header a due livelli ✅, `feat/slim-app-header`; (4) creazione cartelle nel picker + copia progetto sul PC ✅ fatto, branch `feat/fs-mkdir` sopra `feat/project-location-and-brand-presets`. Tutti e 4 mergiati in `main` il 2026-07-27 dopo validazione in browser.

**Validazioni in sospeso (browser / runtime reale)**

- [ ] **Audit log + `--no-admin`** (2026-07-26): vista Audit in Configurazione → Sistema; `--no-admin` su un device reale (richiede `--viewer-port`).
- [ ] **Telegram** (2026-07-26): rebuild+restart runtime per attivare allarmi Telegram e `send_telegram` negli script; validare l'uniformazione del tasto Salva.
- [ ] **MQTT** (2026-07-24): riavvio runtime per il cap browse a 120 s; hard-refresh per palette su progetto vuoto e "Estrai da JSON".
- [ ] **Multilingua T-39/T-40** (2026-07-13/21): switch lingua UI, tab Lingue (2 selettori + filtro/ordinamento), `lang_selector` in un template, anteprima canvas in lingua Editor.
- [ ] **Branding** (T-35/T-38, entrambi in `main`): logo/palette/titolo/favicon Pixsys in tema **chiaro e scuro**, IDE (8460/8444) e viewer (8443); switch brand via `public/branding/active.json`.
- [ ] **Pacchetti T-37 su device reale**: `sws-runtime-*-linux-aarch64.tar.gz` su un Pixsys (`sudo ./install.sh` → `/data/user/sws`), viewer `:8443` + IDE `:8444`; su PC `sws-editor-*` + `./run-editor.sh`.
- [ ] **Verifica manuale T-27** — packaging tarball + installer generic Linux. Comandi sotto.
- [ ] **Verifica manuale T-24/T-25/T-26** — fingerprint/device dashboard, remote logs, git commit/push. Comandi sotto.

**Debito tecnico noto (non bloccante)**

- [x] **`sws-kiosk` non rispetta `--viewer-port`** — **risolto 2026-08-13**: lo spawn passava
  `https://localhost:8443` a mano invece della variabile `vport` già disponibile nella stessa
  funzione (branch `fix/mdns-interfaces-kiosk-viewerport`, non ancora mergiato).
- [ ] **`stop_existing()` in `scripts/start_runtime.sh` usa `fuser`** — su macOS o sistemi senza `fuser` non funziona. Non prioritario (sviluppo su Linux).
- [ ] **mDNS**: in container serve `--host-network` (la rete bridge di podman non passa il multicast). Verificato che attraversa `192.168.0.x` ↔ `192.168.1.x` su questa LAN, quindi il vecchio appunto "non attraversa subnet" era sbagliato. Il punto sotto ("un device con più interfacce compare più volte") **verificato 2026-08-13 già risolto** dalla dedup per `fullname` esistente in `discover.rs` (`seen: HashMap`, con promozione dell'indirizzo su risposte migliori) — nessun cambio necessario, la nota era superata.
- [x] **T-49 — mDNS annuncia anche sulle interfacce veth di podman/docker, l'editor sceglie quella sbagliata** — **risolto 2026-08-13** (branch `fix/mdns-interfaces-kiosk-viewerport`, non ancora mergiato): `announce_mdns()` ora annuncia solo l'indirizzo di `detect_lan_ip()` (già esistente nello stesso file) invece di chiamare `enable_addr_auto()`, che pubblicava un indirizzo per ogni interfaccia — comprese le veth link-local. Ripiego sul vecchio comportamento se `detect_lan_ip()` fallisce.
- [ ] **Q8 C/E/F** — reload granulare, split processi runtime/IDE, python out-of-process. Vedi `docs/OPEN_QUESTIONS.md`.

### Verifica manuale T-27 da fare

```bash
# Build tarball completo (richiede ~5 min per cargo + pnpm)
./scripts/package.sh

# Verifica struttura
tar tzf dist/sws-0.1.0-dev-linux-x86_64.tar.gz | head -10

# Test installer in locale (o su VM)
tar xzf dist/sws-0.1.0-dev-linux-x86_64.tar.gz
sudo ./sws-0.1.0-dev-linux-x86_64/install.sh
# → apri https://localhost:8443 e https://localhost:8444
```

### Verifica manuale T-24/T-25/T-26 da fare

```bash
# Avviare runtime locale (viewer 8443 + IDE/admin 8444)
./scripts/start_runtime.sh

# T-26: Configurazione → Runtime → connettiti → sezione "GitOps"
# → "💾 Commit" → scrivi messaggio → Salva
# → "↑ Push (N)" → confirm → mostra output git push

# T-24: Configurazione → tab "Device"
# → aggiungi device (URL del runtime locale: https://localhost:8444, admin/admin)
# → "Aggiorna" → mostra stato online + firma SHA256
# → "Connetti" → l'IDE si connette a quel runtime

# T-25: Configurazione → Runtime → connettiti
# → sezione "Log remoti" → "Aggiorna" → lista log
# → "● Live" → aggiornamento automatico ogni 5 s

# Smoke fingerprint:
TOKEN=$(curl -sk -X POST https://localhost:8444/api/auth/login \
  -H 'Content-Type: application/json' -d '{"username":"admin","password":"admin"}' | jq -r .token)
curl -sk -H "Authorization: Bearer $TOKEN" https://localhost:8444/api/project/fingerprint
# → {"sha256":"...","computed_at_ms":...}
```

---

## Feature set consegnato (PoC completo T-01…T-40)

| Area | Funzionalità |
|------|-------------|
| **Protocolli** | Modbus TCP+RTU, MQTT+Sparkplug B, OPC-UA client+server, HomeAssistant WS, Siemens S7, EtherNet/IP |
| **Editor canvas** | Tutti i widget, symbol picker (22 built-in + custom), faceplate, grid, undo/redo 200 step, gestione pagine (dimensionamento, riordino, miniature, lock, home) |
| **Auth/RBAC** | Argon2id, 4 ruoli, ABAC zone, session TTL configurabile per utente, audit log hash-chain |
| **Allarmi** | ISA-18.2 state machine, multi-condizione, delay, inhibit, shelving, webhook, SMTP escalation, Telegram |
| **Historian** | Ring-buffer + SQLite per-progetto, CSV export, trend interattivo |
| **Deploy** | Dual-port 8443/8444, `--instance N`, `--no-admin` (operator-only), mDNS discovery, deploy remoto via SCP/systemd, GitOps (pull/rollback/commit/push) |
| **Observability** | Project fingerprint SHA256, device dashboard multi-runtime, remote log viewer live, audit log verificabile |
| **Canvas** | Pipe/tubazione multi-waypoint (flat/tube/wire), SVG path animato, drag waypoint |
| **Widget avanzati** | Bar Chart, Pie/Donut, Sparkline, Text List, Alarm Viewer inline |
| **Multilingua** | UI IT/EN (react-i18next, ~667 chiavi) + tabella lingue di progetto (`{{token}}`, CSV, `lang_selector`) |
| **Branding** | White-label via `public/branding/` (brand.json + logo + favicon + 10 token colore); brand Pixsys |
| **Packaging** | `scripts/build_deploy.sh` → tarball editor/runtime x86_64+aarch64; installer systemd generic-linux e Yocto |
| **IDE deploy** | Build tarball + deploy SSH su device direttamente da Configurazione → Runtime |
| **PWA** | Service worker, manifest, auto-rotate kiosk, mobile layout |
| **Infra** | Yocto cross-compile (aarch64), Prometheus `/metrics`, log JSONL rotato, backup auto |

---

## Open questions

Vedi `docs/OPEN_QUESTIONS.md` — Q1…Q7 decise. **Q8** (isolamento runtime↔IDE): A/B/D fatti, **C/E/F aperti**.
