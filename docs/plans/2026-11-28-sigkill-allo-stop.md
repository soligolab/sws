# Il runtime finisce in SIGKILL a ogni stop (28-11-2026)

Nato dal collaudo della 2.28.0-dev.8 sul TC620. Il maintainer: «sì, registra e parti col piano del SIGKILL». Regola
«un'anomalia che rovina l'uso passa davanti»: il rischio è uno storico o un `project.yaml` scritti a metà a ogni
aggiornamento e a ogni riavvio.

## Cosa si è misurato

Tre stop su tre il 28-11-2026 sul TC620 (08:47, 18:45, 19:31), con CasaDomotica (TC620_Verticale): 4 sorgenti
(`inverter-zcs`, `rtu-COM1`, `host-info`, `mqtt-casa`), storico SQLite di circa 1,5 GB. Lo stop delle 19:31:

| ora | riga |
|---|---|
| 19:31:49.608 | systemd: `Stopping SWS runtime` |
| 19:31:49.891 | runtime: `shutdown signal received` |
| 19:31:49.897 | runtime: `tunnel: spegnimento annunciato al gateway` |
| 19:31:49.900 – .962 | runtime: `stopping source task` per le 4 sorgenti, nessun «did not stop within 2 s» |
| — | **niente più**: manca `sorgenti chiuse, esco` |
| 19:31:59.914 | podman: `StopSignal SIGTERM failed to stop container sws-runtime in 10 seconds, resorting to SIGKILL` |

Il 28-07-2026 lo stop durava 1,3 s (`docs/DEPLOY_CONTAINER_AARCH64.md`, «Verifica»). Il quadlet ha `TimeoutStopSec=30`
apposta per non finire in SIGKILL, ma il limite che scatta è quello di podman (10 s), non quello di systemd.

## Dove si ferma

In `crates/sws-runtime/src/main.rs`, dopo il ciclo di accept: `annuncia_spegnimento` → `supervisor.stop_all()` →
`registry_uscita.read().await` → `reg.svuota()` (la coda dello storico, dal 27-10-2026) → `info!("sorgenti chiuse,
esco")`. Le sorgenti si fermano tutte entro 60 ms. Restano tre punti:

1. `bus.unregister_many` dell'ultima sorgente (`stop_one` in `source_supervisor.rs`);
2. il `RwLock` di `registry_uscita`: un lock di scrittura in attesa blocca i lettori nuovi;
3. `svuota_coda` (`sws-historian/src/sqlite.rs`), che aspetta la connessione SQLite condivisa.

Il sospetto principale è il 3: entra dopo il 28-07, e aspetta una connessione che altri possono tenere.

## I passi

1. **Misurare.** Una riga di log con la durata per ogni passo dell'uscita. Riprodurre in locale con un runtime di
   prova dichiarato (storico SQLite, una sorgente MQTT, `kill -TERM`), poi sul TC620 con una dev.
2. **Correggere la causa** trovata al passo 1.
3. **Un tetto all'uscita**, che il maintainer deve decidere: ogni passo con un limite (per esempio 5 s per lo storico),
   e l'uscita entro 8 s in ogni caso, prima dei 10 s di podman. Un passo che non finisce scrive un WARN e si salta.
4. **La rete di sicurezza nel quadlet**, da decidere anche questa: `PodmanArgs=--stop-timeout=25`, allineato a
   `TimeoutStopSec=30`. Cambia il quadlet (versione 8 → 9): i pannelli lo vedono in «Service configuration» e lo
   aggiornano dall'IDE.
5. **Nello stesso ramo, i dettagli del collaudo:** il plurale («1 versions», «1 images removed»), la conferma di «Fix a
   version» che dice «about one minute» (misurati 53 s con l'immagine presente, circa 2 min con un aggiornamento), la
   conferma del canale Sviluppo rossa anche quando non installa niente.

## Verifica

Definition of done di `CLAUDE.md`; un test sull'uscita con uno storico la cui connessione è occupata; sul TC620, con
la dev che esce, lo stop senza la riga del SIGKILL e con `sorgenti chiuse, esco` nel journal.
