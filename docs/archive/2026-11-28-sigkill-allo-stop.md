# Il runtime finisce in SIGKILL a ogni stop (28-11-2026)

**Stato: FATTO e collaudato** (28-11-2026, `2.28.0-dev.9` sul TC620). Lo stop del processo della dev.9, con «Fix a
version…»: segnale → annuncio 3 ms → sorgenti 15 ms → coda dello storico 25 ms (46 campioni) → «sorgenti chiuse,
esco» 26 ms; nessun SIGKILL, fermo completo 33 s. Anche lo stop della dev.8 verso la dev.9, col database nuovo, è uscito
in 40 ms. `/api/system` 0,13-0,16 s (prima circa 1 s). Storico su cambio: in 14,5 minuti `host.serial_number` 3 righe,
`host.swap` 51, `temperature.kitchen` 3. I residui sono nel seme
[`2026-11-28-residui-dello-spegnimento-e-dello-storico.md`](../plans/semi/2026-11-28-residui-dello-spegnimento-e-dello-storico.md).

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

Il log del runtime è sincrono (`fmt::layer().json()`, nessuno scrittore non bloccante): se l'uscita fosse arrivata a
«sorgenti chiuse, esco» la riga ci sarebbe. Quindi il blocco è in uno dei tre punti, non dopo `main`.

Il sospetto principale è il 3: entra dopo il 28-07 (la coda dello storico è del 27-10), e `svuota_coda` prende la
connessione con un `blocking_lock` dentro uno `spawn_blocking`. La stessa connessione la tengono le statistiche
(`full_stats`: tre `COUNT(*)` su tutta la tabella `campioni`), chiamate a ogni `GET /api/system` tramite `all_stats()`
(`system.rs`): sul TC620 una chiamata dura circa 1 s (misurato tre volte il 28-11, 0,96–1,10 s). Il viewer la chiede
una volta al minuto, quindi da sola non spiega tre blocchi su tre: la misura del passo 1 serve davvero.

## Perché lo storico è così grande (misurato il 28-11-2026 sul TC620, in sola lettura)

`historian.db` 1,69 GB (412.097 pagine da 4 KB, nessuna libera): **39,3 milioni di righe su 67 tag**, circa 43 byte
a riga con gli indici. I 15 tag `host.*` della sorgente `host-info` fanno circa 30 milioni di righe:
`host.net_rx_kbs` e `host.net_tx_kbs` 4,7 milioni ciascuno (una riga ogni 0,75 s), gli altri circa 1,7-1,8 milioni
(una ogni 2 s). `host.sn`, il numero di serie, un testo che non cambia mai, ha 1,79 milioni di righe (34 MB). Il
dettaglio è in `tmp/test-changes/2026-11-28/storico-per-tag.txt` su `ufficio`.

Tre cause:
1. **il registratore scrive ogni aggiornamento**, anche con lo stesso valore, se il tag non ha `history_deadband` o
   `history_min_interval_ms` (`TagFilter::should_record`, `sws-historian/src/registry.rs`);
2. **i tag host di CasaDomotica non hanno né l'una né l'altro**, con `poll_interval_ms: 2000`;
3. **la ritenzione non lavora**: il primo giro aspetta la conferma di un Admin (decisione del 20-10-2026), e sul TC620
   non è mai arrivata (`ritenzione.json`: `conferme: {}`). I dati coprono 41 giorni con `retention_days: 30`.

Altro, da guardare: i tag dell'inverter hanno almeno un campione con un timestamp vicino al 1970.

E un legame col SIGKILL: `/api/system`, che l'IDE chiede ogni pochi secondi, fa tre `COUNT(*)` su tutta la tabella a
ogni chiamata (circa 1 s sul TC620) tenendo la connessione SQLite che la scrittura finale dello storico aspetta.

## Il database nuovo sul TC620 (28-11-2026, 21:24)

Il maintainer: «Il database non ha dati estremamente importanti, puoi anche metterlo al sicuro (non si sa mai) e
ripartire con un db nuovo». Fatto: `sws-runtime` fermato, `historian.db` con `-wal` e `-shm` spostati in
`history/storico-prima-ripartenza-20261128/` sul pannello, runtime riavviato con un database vuoto. Copia anche su
`ufficio`: `tmp/test-changes/2026-11-28/storico-tc620-prima-ripartenza-20261128.tar` (1,7 GB; `quick_check` ok,
39.324.610 righe e 154 eventi d'allarme). Lo storico degli allarmi riparte vuoto anche lui.

**Lo stop di quel riavvio è uscito pulito in 0,1 s** (1098 campioni scritti, «sorgenti chiuse, esco», niente
SIGKILL), senza un aggiornamento in corso e senza l'IDE aperto su Device. I tre stop col SIGKILL erano tutti dentro un
aggiornamento o una versione fissata, con l'IDE aperto: conferma il sospetto sulla connessione SQLite occupata dai
`COUNT(*)` di `/api/system`.

## Le decisioni del maintainer (28-11-2026)

Il maintainer: «I prodotti tipo il tc620, wp e plx normalmente vengono spenti togliendo alimentazione e hanno un ups
che garantisce circa 15sec di autonomia, é importante trovare un compromesso per cui lo spegnimento di sws avvenga in
meno di 10sec».

1. **Tetto all'uscita: 8 s in tutto.** Sorgenti in parallelo al più 2 s, scrittura della coda dello storico al più
   5 s, poi l'uscita comunque (`std::process::exit`, così il runtime di tokio non aspetta i thread bloccanti). Ogni
   passo scrive la sua durata; un passo tagliato scrive un WARN col suo nome. Niente `--stop-timeout` nel quadlet.
2. **I numeri dello storico di `/api/system` in una cache** aggiornata al più ogni 5 minuti, in background.
3. **Lo storico registra su cambio**: una riga quando cambiano valore o qualità, più una ogni 10 minuti anche se non
   cambia niente. Vale per tutti i tag con `history: true`; banda morta e intervallo minimo restano, sopra questa
   regola. Prima di un cambio dopo una pausa si scrive anche l'ultimo valore visto, così il trend resta a gradino.
4. **Le metriche host**: nel prodotto i tag nuovi di una sorgente host nascono con `history_min_interval_ms: 60000`; in
   CasaDomotica gli stessi 60000 sui tag `host.*`, nel progetto sul cloud, con la copia di sicurezza prima. Poi il
   maintainer: «puoi modificare tutti i progetti del vps». Fatto il 28-11 sui 12 progetti del VPS con una sorgente
   host (le cinque copie di CasaDomotica, le demo TY570 e WP630, `Prova_Nuovo`, `tiny-ty`, `dimostrazione`,
   `prima-systeminfo-20261018-155523`), con `project.yaml.prima-host-intervallo-20261128` accanto a ognuno. Sui
   pannelli arriva col deploy; un progetto aperto nell'IDE va ricaricato prima di salvarlo.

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
