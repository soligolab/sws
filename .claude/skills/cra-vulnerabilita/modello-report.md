# Vulnerabilità note — <tag>

> Report **interno** (CRA, Allegato I parte II). Scritto dalla skill `cra-vulnerabilita`. Non si pubblica finché nomina
> una falla che ci tocca e non è ancora corretta.

| | |
|---|---|
| Tag | `<tag>` |
| Commit | `<commit>` |
| Immagini | `ghcr.io/soligolab/sws-runtime:<commit>-amd64`, `-arm64` |
| Scansioni | <data> (prima); <data> (aggiornamento) |
| Strumenti | cargo audit <versione> (RustSec al <data>), pnpm audit, Trivy <versione>, NVD, CISA KEV del <data> |

## Riassunto

| Componente | Critical | High | Medium | Low | Ci toccano | Da capire |
|---|---|---|---|---|---|---|
| Crate Rust | | | | | | |
| Librerie JS (bundle) | | | | | | |
| Immagine amd64 | | | | | | |
| Immagine arm64 | | | | | | |
| Librerie C incluse | | | | | | |

**Casi CISA KEV**: nessuno / `<CVE>` → procedura art. 14 aperta il <data>.

## Ci toccano o da capire

| Componente | Pacchetto e versione | Avviso | Gravità | Stato | Perché | Correzione |
|---|---|---|---|---|---|---|

## Non ci toccano

| Componente | Pacchetto e versione | Avviso | Gravità | Perché non ci tocca |
|---|---|---|---|---|

## Eccezioni accettate (`sws-runtime/.cargo/audit.toml`)

| Crate | Avviso | Motivo scritto in audit.toml | Ancora vero? |
|---|---|---|---|

## Avvisi informativi (unmaintained, unsound, yanked)

| Crate | Avviso | Tipo | Nota |
|---|---|---|---|

## Limiti di questa scansione

-

## Conclusione

<una o due frasi>. Piano: [`docs/plans/<data>-cra-vulnerabilita-<tag>.md`](../../plans/<file>) / nessun piano.
