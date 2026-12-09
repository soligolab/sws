# Le build una gamba alla volta, con un limite di memoria — piano

> Nato dal seme del 30-11-2026 («la build di una dev che esaurisce la RAM della macchina»). Il 06-12-2026 il seme è
> diventato questo piano, con la decisione del maintainer.
>
> **Stato: fatto e provato, archiviato il 09-12-2026.** Le dev da .37 a .40 (08-12 e 09-12) hanno costruito le gambe
> una alla volta (amd64, poi il pacchetto Tiny TY), senza esaurire la RAM. Ramo d'origine `fix/build-ram`, dopo la dev.31.
> Il seme d'origine era `docs/plans/semi/2026-11-30-build-che-esaurisce-la-ram.md`: questo file lo sostituisce.

## Il fatto

Il fatto è successo due volte su `ufficio`:

- **30-11-2026, dev.13:** il PC si è bloccato alle 04:09 («Severe demand for real memory») ed è ripartito alle 04:40.
- **06-12-2026, dev.31:** alle 09:21 l'OOM killer del kernel ha ucciso VS Code (`code`, `oom_score_adj` 300), non la
  build. Con VS Code è morta la sessione di Claude Code, e con lei le due build. Nel registro di podman sono rimasti
  due container «Up» che non giravano più.

La causa è la stessa: `build_dev.sh --arm64` lancia amd64 e arm64 **in parallelo** (`esegui_gambe` in
`scripts/lib_build.sh`). Ogni gamba compila `sws_web` con circa 5 GB di `rustc`.

## Le misure del 06-12-2026

- **Core:** `ufficio` ne ha 4. Due gambe in parallelo si dividono gli stessi core, quindi il parallelo fa risparmiare
  poco tempo.
- **Tempi:** la dev.30, una gamba alla volta, ha impiegato 15 min 39 s (amd64) e 15 min 43 s (arm64). La dev.14 e la
  dev.15, con `--solo amd64`, hanno impiegato 11 min 45 s e 9 min 51 s.
- **RAM:** 22 GB in tutto e 8 GB di swap. Prima della build ne restavano 5-7 disponibili: rust-analyzer da solo
  occupava 3,9 GB, e VS Code, Chrome e l'app desktop occupavano il resto.
- **Cgroup:** v2 con systemd. Il controller `memory` è delegato all'utente (`cpu memory pids`), quindi
  `podman run --memory` funziona anche rootless.

## La decisione del maintainer (06-12-2026)

1. **Le gambe vanno una alla volta di default**, in `build_dev.sh` e in `build_rc.sh`. Il parallelo resta solo con
   un'opzione esplicita, `--parallelo`.
2. **Ogni container di build ha un limite di memoria.** Se la RAM finisce, cade la build con un errore chiaro, non il
   desktop.

## Il lavoro

1. **`scripts/lib_build.sh`**:
   - `esegui_gambe` aspetta la fine di una gamba prima di lanciare la successiva. Con `SWS_BUILD_PARALLELO=1` lancia
     le gambe insieme, come oggi.
   - Una variabile `PODMAN_MEMORIA`, con gli argomenti `--memory <limite> --memory-swap <limite>`. Il limite di
     default è 10 GB. `SWS_BUILD_MEMORIA` lo cambia; `SWS_BUILD_MEMORIA=0` lo toglie.
   - Il riepilogo finale dice per ogni gamba se è caduta per memoria. Il segno è «SIGKILL» nel log: quando il cgroup
     ferma un `rustc`, cargo esce con 101, non con 137, quindi il codice d'uscita non basta.
2. **`build_dev.sh` e `build_rc.sh`**: l'opzione `--parallelo`, nell'aiuto e nel parsing.
3. **`build_container.sh`, `build_container_x86_64.sh`, `build_armv7.sh`**: `${PODMAN_MEMORIA[@]}` in ogni
   `podman run` del builder. `build_llx_plugin.sh` resta com'è: non compila `sws_web`.
4. **`docs/HOWTO.md` §19**: la tabella «Le build» e i punti in comune dicono «una gamba alla volta», il limite e le
   due variabili.
5. **Prova**: `bash -n` sugli script e `shellcheck`, se c'è. Poi una dev vera con `--solo amd64` e una con `--arm64`
   (in sequenza), al momento della dev dopo: niente build solo per provare (memoria «Build non sprecate»).

## Fuori da questo piano

- Togliere per nome i container rimasti dopo un'interruzione (il 06-12 ne sono rimasti due «Up» nel registro di
  podman, ma non giravano). Un `podman rm -f` per nome fermerebbe anche la build di un altro checkout sulla stessa
  macchina (`~/sws-build-rc16`). Le voci rimaste non fanno danni: si tolgono a mano.

- Il limite sui `cargo` dell'host (rust-analyzer, `cargo test`): non sono build di immagini.
- Un limite calcolato dalla RAM della macchina: il numero fisso con la variabile basta per le due macchine di oggi.

## Com'è andata (06-12-2026)

- Fatto sul ramo `fix/build-ram`: i punti 1-4. Le prove dei punti 1-3 sono a vuoto, in locale: `esegui_gambe` in
  sequenza e con `SWS_BUILD_PARALLELO=1`, l'avviso con «SIGKILL» nel log, `podman_memoria` con e senza limite, e un
  container alpine con `--memory 10g` che legge `memory.max` = 10737418240.
- La dev.31 è stata costruita a mano con `--solo amd64` e poi `--solo arm64`: 8 min 27 s ciascuna.
- **Da provare**: la prossima dev con `--arm64`, senza `--solo`, col desktop aperto.
