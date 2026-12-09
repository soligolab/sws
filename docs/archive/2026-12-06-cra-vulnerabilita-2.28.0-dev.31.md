# Piano — le vulnerabilità note della 2.28.0-dev.31

> Nato il 06-12-2026 dalla prima scansione della skill `cra-vulnerabilita`, sul tag `2.28.0-dev.31`. Il report è
> [`docs/sicurezza/vulnerabilita/2.28.0-dev.31.md`](../sicurezza/vulnerabilita/2.28.0-dev.31.md) (interno).
> Nessuna falla è sfruttata (CISA KEV): non è un caso art. 14. Le decisioni sono del maintainer.

> **Stato: chiuso, archiviato il 09-12-2026.** V1, V2 e V3 fatti (dev.37 e dev.38). V4, V5 e V6 non ci toccano: sono
> passati nel seme [dipendenze V4-V6](../plans/semi/2026-12-09-dipendenze-v4-v6.md).

## Cosa c'è da fare, dal più importante

**08-12-2026: V1 e V3 fatti** (`fix/mqtt-tls-webpki`). Nel lavoro è emerso che la sessione Sparkplug B non usava il TLS:
corretto nello stesso ramo. Le tre verifiche di V1 sono nelle prove di `sws-plugin-mqtt/tests/tls.rs`. Il maintainer lo
stesso giorno: «Falle note CRA».

**08-12-2026: V2 fatto** (base `2026.12.1`). Scansione della `2.28.0-dev.37`: avvisi dell'immagine **con** correzione
da 81 (amd64) e 88 (arm64) a **0**; senza correzione 78 e 109 (nuovi 17 e 21, tutti medium); nessuno nel KEV.
La stessa scansione ha trovato tre avvisi nuovi su `serde_json` 1.0.151 (del 06-12): corretti con la 1.0.157 nella
dev.38. Restano V4, V5, V6.

| # | Cosa | Stato oggi | Correzione proposta | Branch |
|---|---|---|---|---|
| V1 | MQTT con `ca_cert_path`: la catena del broker la verifica `rustls-webpki` 0.102.8 (5 avvisi RustSec) | da capire | La verifica la costruiamo noi | `fix/mqtt-tls-webpki` |
| V2 | Immagine base Ubuntu 24.04: 81 (amd64) e 88 (arm64) avvisi medium e low con correzione | da capire, in gruppo | Digest nuovo e `apt-get upgrade` | `chore/base-image-refresh` |
| V3 | `rsa` 0.9 dentro `async-opcua` (Marvin, RUSTSEC-2023-0071) | eccezione con un motivo vecchio | Motivo riscritto; `async-opcua` 0.19 quando serve | con V1 |
| V4 | Dipendenza inutilizzata `@tanstack/react-router` (porta `seroval`, 5 avvisi) | non ci tocca, non è nel bundle | Togliere la dipendenza | con V5 |
| V5 | `i18next` 24.2.3 (GHSA-6jcc-5g8w-32mx) | non ci tocca | Aggiornare a ≥ 26.3.4 quando si tocca l'i18n | `chore/js-deps` |
| V6 | Avvisi informativi Rust: `heapless` unsound (8), 10 crate unmaintained, `pin-project-lite` yanked | debito | Rivedere chi usa `heapless`; `cargo update -p pin-project-lite` | `chore/rust-deps` |

## V1 — la verifica TLS di MQTT con una CA

**Il fatto.** `rumqttc` 0.25.1 è l'ultima versione (crates.io, 06-12-2026) e chiede ancora `rustls-webpki ^0.102.8`.
Nessuna versione di `rumqttc` porta la 0.103. Il ramo `ca_cert_path` di `sws-plugin-mqtt/src/lib.rs:349-359` usa
`TlsConfiguration::Simple`, e lascia la verifica a `rumqttc`. Gli altri due rami (impronta TOFU e
`insecure_skip_verify`) usano già `TlsConfiguration::Rustls` con un `ClientConfig` costruito da noi.

**La correzione.** Il ramo `ca_cert_path` costruisce anche lui un `ClientConfig`, con le radici di `ca_cert_path`, dalla
rustls che `rumqttc` riesporta (`rumqttc::tokio_rustls::rustls`, la 0.23). Così la catena la verifica la rustls 0.23,
che usa `rustls-webpki` 0.103.16. La 0.102 resta nel `Cargo.lock`, ma nessuno la chiama più per la verifica.

**Da verificare nel lavoro:**
1. che con `rumqttc` 0.25.1 la rustls riesportata sia la 0.23 (il commento in `lib.rs:83-87` parla di `rumqttc` 0.24
   e rustls 0.22: è vecchio);
2. che `rumqttc` non usi la 0.102 altrove (per esempio per leggere i certificati del client);
3. una prova con un broker con un certificato firmato da una CA nostra: connessione buona, e rifiuto con una CA
   diversa.

**Dopo:** le 5 eccezioni di `audit.toml` restano (il crate è ancora nel lock), ma col motivo vero: «la 0.102 è nel lock
per `rumqttc`; la verifica la fa la rustls 0.23 del workspace, dal 2.28.0-dev.N».

## V2 — l'immagine base

**Il fatto.** `Containerfile.base.x86_64` e `.aarch64` partono da `ubuntu:24.04@sha256:9c7f200c…`. Trivy 0.77.0 trova
143 avvisi su amd64 e 177 su arm64, tutti medium o low: 81 e 88 hanno una correzione in Ubuntu. Fra i pacchetti con
correzione ci sono `python3.12` (il motore degli script), `libc6`, `libssl3t64`/`openssl`, `git` (GitOps nel cloud).

**La correzione.**
1. Il digest nuovo di `ubuntu:24.04` nei due `Containerfile.base.*`.
2. Un `apt-get upgrade -y` nella build della base, prima della pulizia.
3. La base ricostruita, poi una dev.
4. Una scansione nuova con la skill sul tag della dev: gli avvisi con correzione devono essere 0.

**Da decidere:** ogni quanto si rinfresca la base. Proposta: a ogni rc, e subito se compare un high o un critical con
correzione.

## V3 — `rsa` in `async-opcua`

**Il fatto.** L'eccezione in `audit.toml` dice «`rsa` non ha una versione corretta». Oggi la 0.10.0 corregge, ma
`async-opcua-crypto` 0.19.0 (l'ultima) chiede ancora `rsa ^0.9`. L'esposizione non cambia: la chiave privata del client
OPC UA, su LAN, verso server scelti dall'utente.

**La correzione.** Riscrivere il motivo dell'eccezione con questi fatti. Passare a `async-opcua` 0.19 non chiude
l'avviso: lo si fa per altri motivi, non per questo.

## V4 e V5 — le librerie JS

- **V4**: `@tanstack/react-router` è in `sws-editor/package.json`, ma nessun file di `sws-editor/src` lo importa, e nel
  bundle non c'è (verificato nell'immagine). Toglierla accorcia il lockfile e lo SBOM, e fa sparire 5 avvisi che non ci
  toccano. Prova: `pnpm build` e `vitest` verdi.
- **V5**: `i18next` riceve solo i file di lingua del prodotto, quindi la falla non ci tocca. L'aggiornamento è un
  salto di versione maggiore (24 → 26): si fa con `react-i18next`, quando si lavora sull'i18n, non da solo.

## V6 — il debito Rust

- `heapless` (8 avvisi unsound): capire chi lo tira (`cargo tree -i heapless`) e se usiamo le API colpite.
- `pin-project-lite` yanked: `cargo update -p pin-project-lite`.
- I 10 crate unmaintained: un elenco nel prossimo `docs/sicurezza/gestione-vulnerabilita.md`, con chi li tira.

## Le domande per il maintainer

1. V1 e V3 in un branch solo, prima della prossima rc?
2. V2: il rinfresco della base a ogni rc, o anche a ogni dev?
3. V4: togliere `@tanstack/react-router` adesso?
4. La skill gira a ogni rc in automatico (dentro `build_rc.sh`), o la lancia il maintainer?
