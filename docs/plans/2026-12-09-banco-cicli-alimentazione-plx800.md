# Banco di prova dei cicli di alimentazione su PLX800 (porting di PowerSupplyCycleTool)

> Piano approvato dal maintainer il 09-12-2026. Stato: **fasi 1 e 2 fatte** (09-12-2026, in `main` dal 10-12, nella
> dev.41 e dopo); **prima versione del progetto `PowerCycleBench` fatta l'11-12-2026** in
> [`docs/progetti/power-cycle-bench/`](../progetti/power-cycle-bench/README.md), provata sul PC. Restano l'import nel
> cloud, il deploy sul PLX800 (aggiornato alla dev.41 o dopo), il collaudo con il teleruttore e i simboli.

## Contesto

`tmp/PowerSupplyCycleTool.tar.gz` è il programma Python/Tkinter usato per provare i TCxxx e ora i PLX800.
Accende i dispositivi, aspetta che rispondano tutti, controlla un contatore Modbus, li spegne e ricomincia.
Il maintainer vuole lo stesso banco come **progetto SWS su un PLX800**: l'on-off passa dal RIGOL DP832
all'**uscita 0 del PLX800**, che comanda un teleruttore. Il progetto non è un template: va nel cloud, per
l'utente edp@pixsys.net.

Decisioni del maintainer (09-12-2026):
1. La presenza si controlla con **HTTP GET**, come oggi: serve una sorgente nuova.
2. Il **riavvio via SSH** serve anche in SWS.
3. L'**elenco dei dispositivi si modifica dalla pagina**.
4. Su un dispositivo che non riparte, **una spunta nella pagina** sceglie fra «fermati» e «continua».

## Il programma di partenza, in breve

- Ciclo (passo 0,5 s): accensione → attesa `pre_check_delay` → HTTP GET finché rispondono tutti → riga nel
  report → 5 s → registro Modbus 0 = numero di ciclo, altrimenti `Failure` → 5 s → spegnimento, oppure SSH
  e controlli inversi (Modbus muto, poi HTTP muto) → attesa `poweroff_delay` → ciclo successivo.
- HTTP: `curl -k`, timeout 2 s, vale solo il 200. Modbus: registro 0 accensioni, registro 1 tempo, timeout 1 s.
- Report: `data ora; ciclo; primo URL; ultimo URL; ritardo`.
- Difetti da non copiare: il ping non ha scadenza; `modbus_enabled` è ignorato; `loop_check_period` non è
  usato; `PsuInit` si blocca con RIGOL e SSH attivi; la password SSH è in chiaro in `config.json`.

## Che cosa c'è già in SWS (da riusare)

- Uscita 0: sorgente `plx800_io`, punto `out0`, `writes: true` (`sws-plugin-plx800`,
  esempio `examples/templates/plx800-io/project.yaml`). Si ferma → uscite a OFF. La scrittura non dà conferma.
- Logica: `global_scripts` Python, `trigger: {kind: interval, interval_ms: 500}`
  (`sws-web/src/global_scripts.rs`); `state`, `now_ms()`, `tags.read/write`, `functions.run`.
- Tag `persistent: true`, tipi `types:` e array, tag `string` e `datetime`.
- Modbus TCP con FC6 (`sws-plugin-modbus`).
- Oggetti: `button` (`on_press_fn`), `checkbox`, `setpoint`, `text` (`{value:hms}`), `table` (celle
  `writable: true`: sul web scrivono anche stringhe, `SvgCanvas.tsx:5980-5993`), `state_lamp`, `symbol`,
  `faceplate`, `data_log`.
- Esportazione CSV dello storico: `GET /api/history/export`.
- Assistente IA: `bozza_simbolo` e `proponi_modifica` (`sws-web/src/ai/tools.rs`).

## Che cosa si aggiunge a SWS

Tre rami da `main`, uno alla volta, ognuno con la sua dev. Codice e commenti in inglese.

### Fase 1 — sonda HTTP e qualità negli script (bloccante)

**Fatta il 09-12-2026** (ramo `feat/bench-http-probe`, annidato su `feat/template-descriptions-i18n`). Provata in
locale: un runtime con una copia del validatore, la pagina `v_p12` interroga il runtime stesso; i tre passi dello
script danno 200, 0 (porta senza server) e destinazione spenta, con qualità `Good` e l'età dell'ultimo 200 che cresce.
Una scelta in più: `tags.timestamp_ms` dà None anche per un tag che non ha mai avuto un valore (timestamp 0).
Il collaudo vero si fa sul PLX800 con la dev.

1. Sorgente `http_probe`, crate nuovo `sws-plugin-http-probe`, copiato da `sws-plugin-host` (ciclo) e da
   `sws-plugin-homeassistant/src/lib.rs:73-97` (`reqwest`).
   - Config: `poll_interval_ms` (500), `timeout_ms` (2000), `verify_tls` (false), `targets[]`.
   - Ogni target: `url` oppure `url_tag` (tag stringa letto a ogni giro), `enabled_tag` facoltativo.
   - Tag scritti per target: `online` (bool), `last_ok` (`datetime`, ms), `response_ms`, `http_status`.
   - Richieste in parallelo, una per target.
2. `sws-pyscript/src/lib.rs`: `tags.quality(id)` e `tags.timestamp_ms(id)`.
3. `modbus_tcp`: `host_tag` (la sessione riparte quando il tag cambia) e `reconnect_max_s` (tetto
   all'attesa di `sws-core/src/riconnessione.rs`, oggi 30 s).
4. Punti di aggancio (gli stessi di LogicLab): `SourceDef` in `sws-core/src/project.rs:614`, `enabled()` e
   `sola_lettura()`; `source_supervisor.rs` (`start_one`, `source_id`, `tags_of`, `nome_motore`);
   `sws-web/src/validate.rs`; `sws-editor/src/types/index.ts`, scheda in `sws-editor/src/config/sorgenti/`,
   pulsante in `ProtocolsTab.tsx`; `scripts/gen_synoptic_schema.py`.
5. Prova nel `sws-validator` (pagina e sezione del README), voce in `docs/manual/06_protocols.md`,
   `CHANGELOG.md`, `NOVITA.yaml`.

### Fase 2 — comando SSH

**Fatta il 09-12-2026** (ramo `feat/bench-ssh-exec`, annidato su `feat/bench-http-probe`). Una scelta diversa dal
punto 3: `sshpass` **non** è nell'immagine base (c'è solo `openssh-client`), quindi la password passa con
`SSH_ASKPASS_REQUIRE=force` (OpenSSH 8.4 o dopo; l'immagine ha la 9.6) e uno script askpass che la legge
dall'ambiente del processo `ssh`. Nessun pacchetto nuovo, nessuna immagine base da ricostruire. Due campi in più:
`accept_any_host_key` (default spento) e `timeout_ms`. Provata con un `ssh` finto nei test (password via askpass,
errore, timeout) e con l'`ssh` vero in locale (rifiuto in 3 s, niente blocchi); il successo su un dispositivo vero si
collauda sul banco.

1. Sorgente `ssh_exec`: `targets[]` con `host_tag`, `enabled_tag`; `username`, `command`; password in
   `secrets.yaml` (maschera in `sws-core/src/segreti.rs`).
2. Un tag di comando per sorgente: la scrittura lancia il comando su tutti i target abilitati. Tag di
   esito per target (`ok`, `last_error`).
3. Riuso di `sws-web/src/packaging.rs:1769-1787` (`sshpass -e ssh -o ConnectTimeout=10`). Da verificare
   prima: `sshpass` e `ssh` sono nell'immagine del runtime.
4. Scrittura con ruolo minimo alto: è un comando eseguito su altre macchine.

### Fase 3 — campo di testo (non bloccante)

Per la prima versione gli IP si scrivono nelle celle `writable` della tabella (solo web, ed è il motore del
PLX800). Un oggetto «campo di testo» vero, sui due motori, nasce come seme in `docs/plans/semi/`.

## Il progetto `PowerCycleBench`

Motore web, 1920×1080, come `plx800-io`. Sta in `docs/progetti/power-cycle-bench/` (decisione del maintainer,
11-12-2026: «committalo in docs»), generato da `build.py`. Le scelte della prima versione, diverse da qui sotto:
due tipi per dispositivo invece del solo `Dut`: `DutConfig` (`dutNN_cfg`: `ip`, `enabled`, `modbus`,
persistente) e `Dut` (`dutNN`: i valori vivi, non persistente), perché un'istanza di tipo si salva intera e lo stato
cambia ogni secondo (richiesta del maintainer dell'11-12-2026: «risci a modificarlo usando i Types?»; fino ad allora
erano tag piatti `dutNN.*`); comandi dai pulsanti con le assegnazioni su `bench.cmd`, senza funzioni; la riga di ogni dispositivo
nella pagina «Banco» invece di 16 faceplate.

- **Tipo `Dut`**, array di 16 posti, persistente dove serve: `ip`, `enabled`, `modbus_enabled`; e di stato:
  `online`, `first_ok` (ms), `boot_s`, `counter`, `state`.
- **Tag del banco** (`bench.*`), persistenti: i tempi, `cycle_count`, `anomaly_count`, `use_ssh`,
  `modbus_check`, `stop_on_anomaly`, `url_template`. Di stato: `state`, `running`, `paused`, `elapsed_s`,
  `next_state_s`, `last_report` (stringa con storico), `log` (stringa con storico).
- **Sorgenti**: `io` (`plx800_io`, `out0`), 1 `http_probe` con 16 target, 16 `modbus_tcp` con `host_tag`
  (registri 0 e 1), 1 `ssh_exec`.
- **Script `bench_tick`** (500 ms): la macchina a stati del Python, con queste differenze:
  - scadenza `max_startup_delay` sul ping, poi «fermati» o «continua» secondo `stop_on_anomaly`;
  - `boot_s` = tempo dall'accensione alla prima risposta, per dispositivo (misura nuova);
  - `modbus_enabled` rispettato; il contatore vale solo con qualità buona e ora successiva all'accensione;
  - rilettura di `io.out0` dopo ogni scrittura; all'avvio del runtime il test parte fermo.
- **Funzioni** dei pulsanti: start, stop, pause, power on/off, reset cycle count, reset time count, send SSH.
- **Pagine**: «Bench» (comandi, contatori, tempi, 16 faceplate dei dispositivi, stato del teleruttore),
  «Devices» (tabella con IP e spunte), «Settings» (tempi e opzioni), «Report» (`data_log` e CSV).
- **Simboli** con l'assistente IA, dopo l'import: dispositivo in prova (spento, in avvio, in linea, in
  ritardo, in errore), teleruttore, alimentatore. La sessione prepara le descrizioni; il maintainer li genera.
- `io.out0` con `write_min_role` alto: solo lo script e i due pulsanti lo scrivono.

## Messa nel cloud e sul PLX800

1. Validare fuori linea: `sws-runtime --mcp --project tmp/PowerCycleBench` (`valida`).
2. ZIP (`manifest.json`, `project.yaml`, `synoptics/`). Mai `secrets.yaml` con la password dentro lo ZIP in `tmp/`.
3. Nel cloud: «Nuovo progetto → Da ZIP» da parte del maintainer, oppure copia in
   `~/sws-vps/progetti/<cartella azienda>/` **dopo il sì all'SSH** (regola 5). La cartella si legge solo sul VPS.
4. Deploy dall'IDE sul PLX800 abbinato, aggiornato alla dev della fase 1 (e 2).

## Verifica

- Ogni fase: `cargo check`, `pnpm build`, `./scripts/check_static.sh`, `cargo test`, `pnpm exec vitest run`.
- Test dei crate nuovi: server HTTP locale (200, 500, muto), slave Modbus finto, cambio di `url_tag` e `host_tag`.
- Sul PC: `./scripts/start_runtime.sh` con il progetto e `qmb800_sim.py --loopback`; tre server
  `python3 -m http.server` come dispositivi finti, spenti e riaccesi a mano; un ciclo completo, una
  anomalia con «fermati» e una con «continua».
- Sul PLX800 con il teleruttore: `/test-changes`. Confronto di un report con uno del programma Python.

## Avvertenze

- Il PLX800 del banco non sta sotto il suo teleruttore. I tag persistenti si salvano al più ogni 10 s.
- Un deploy che cambia la sorgente `io` apre il teleruttore.
- Prima del ramo della fase 1 va chiuso il ramo aperto su questa macchina («un ramo alla volta»).
