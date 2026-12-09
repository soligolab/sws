# Seme — tre debiti delle dipendenze, dalla scansione CRA della dev.31 (V4, V5, V6)

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo quello che è rimasto, con le misure del 06-12-2026.

Nati nel piano [vulnerabilità della 2.28.0-dev.31](../../archive/2026-12-06-cra-vulnerabilita-2.28.0-dev.31.md),
archiviato il 09-12-2026 con V1, V2 e V3 fatti. **Nessuno dei tre ci tocca**: sono pulizia, non falle da correggere.
Il report interno è `docs/sicurezza/vulnerabilita/2.28.0-dev.31.md`.

## V4 — una dipendenza JS che non usiamo

`@tanstack/react-router` sta in `sws-editor/package.json`, ma nessun file di `sws-editor/src` lo importa, e nel bundle
non c'è (verificato nell'immagine). Porta `seroval`, con 5 avvisi. Toglierla accorcia il lockfile e lo SBOM. Prova:
`pnpm build` e `vitest` verdi.

## V5 — `i18next` 24.2.3 (GHSA-6jcc-5g8w-32mx)

`i18next` riceve solo i file di lingua del prodotto, quindi la falla non ci tocca. L'aggiornamento è un salto di
versione maggiore (24 → 26): si fa insieme a `react-i18next`, quando si lavora sull'i18n, non da solo.

## V6 — il debito Rust

- `heapless` (8 avvisi unsound): capire chi lo tira (`cargo tree -i heapless`) e se usiamo le API colpite.
- `pin-project-lite` yanked: `cargo update -p pin-project-lite`.
- I 10 crate unmaintained: un elenco nel prossimo `docs/sicurezza/gestione-vulnerabilita.md`, con chi li tira.

## Le domande rimaste dal piano

1. V4: togliere `@tanstack/react-router` subito, in un ramo `chore/js-deps`?
2. La skill `cra-vulnerabilita` gira a ogni rc in automatico (dentro `build_rc.sh`), o la lancia il maintainer?

**Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita e dedicata** per sviscerare ogni
dettaglio.
