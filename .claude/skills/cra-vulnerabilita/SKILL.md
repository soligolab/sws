---
name: cra-vulnerabilita
description: Controlla le vulnerabilità note delle librerie di un tag di SWS già rilasciato (crate Rust, librerie JS del bundle, immagine container amd64/arm64, librerie C incluse come SQLite e LVGL), valuta per ogni falla se tocca davvero SWS, scrive il report del tag in docs/sicurezza/vulnerabilita/ e, se una falla ci tocca o è da capire, il piano di correzione in docs/plans/. Incrocia le CVE con l'elenco CISA KEV delle falle sfruttate: un caso lì fa partire la procedura dell'art. 14. Obbligatoria prima di una release stabile (sull'ultima rc), e da lanciare a ogni rc. Usala anche quando il maintainer chiede «ci sono falle note nella 2.28.0», «controlla le vulnerabilità del tag», «report CRA del rilascio», «audit delle dipendenze», «scansione vulnerabilità», o la invoca con /cra-vulnerabilita.
argument-hint: "[tag | ultimo | tutti-dal <tag>]"
---

# Vulnerabilità note di un rilascio (CRA, Allegato I parte II)

Argomenti ricevuti: `$ARGUMENTS`

La skill dà la visibilità che chiede il CRA su un rilascio già uscito: quali falle note ci sono nelle librerie che
quel tag contiene, quali toccano davvero SWS, e cosa si fa. È il primo pezzo operativo di
`docs/sicurezza/gestione-vulnerabilita.md` (da scrivere, sessioni 5 e 6 del piano
`docs/plans/2026-11-17-cra-sessioni-e-decisioni.md`).

**Non corregge niente.** Legge il tag, scrive un report e, se serve, un piano. Le correzioni passano dal ciclo normale
di `CLAUDE.md` (un branch, la definition of done, una dev o una rc).

## Quando

- **Obbligatoria prima di una release stabile** (regola del maintainer, 06-12-2026, in `CLAUDE.md`): sull'ultima rc,
  prima di `versione.sh --imposta X.Y.Z`. Le falle che ci toccano si correggono in una rc nuova, e la release aspetta.
  Una falla che ci tocca e resta aperta vuole una decisione scritta del maintainer nel report.
- **A ogni rc**, e quando una sessione chiude una serie di dev: sull'ultimo tag costruito.
- **Di nuovo su un tag già controllato**, quando passa tempo: i database crescono.

## Regole, per tutta la skill

1. **Il checkout non si tocca.** Lo script legge il tag con `git show <tag>:<file>`: niente `git checkout`, niente
   branch. Nella stessa cartella può lavorare un'altra sessione.
2. **I file di lavoro vanno in `sws/tmp/cra-scan/<tag>/`**, mai in `/tmp` (regola di `CLAUDE.md`).
3. **Il report è interno**, come la valutazione dei rischi: nomina falle che possono non essere ancora corrette. Non si
   pubblica, non si incolla in un issue pubblico, non si manda a servizi esterni oltre ai database interrogati qui.
4. **Un caso in CISA KEV su un componente che ci tocca è un caso art. 14.** Prima di ogni altra cosa: fermati, dillo
   al maintainer e apri `docs/sicurezza/procedura-art14.md` (24 ore dalla conoscenza).
5. **L'esposizione si decide leggendo il codice, non il titolo dell'avviso.** «Non ci tocca» vuole sempre il motivo
   scritto (il codice vulnerabile non c'è, non è raggiungibile, l'input non è controllato da chi attacca, c'è una
   difesa). Nel dubbio: «da capire», mai «non ci tocca».

## 1. Quale tag

- Un tag dato: quello.
- `ultimo` o niente: il tag più recente con un'immagine sul registry
  (`git tag --sort=-creatordate | head -1`, poi controlla che l'immagine `<commit>-arm64` esista, passo 2).
- `tutti-dal <tag>`: ogni tag dopo quello, dal più vecchio. Uno alla volta: report per report.

Se per il tag esiste già `docs/sicurezza/vulnerabilita/<tag>.md`, la scansione nuova lo **aggiorna**: i database
crescono, e una falla scoperta oggi tocca anche un rilascio di ieri. Il report tiene la data di ogni scansione.

## 2. La scansione

Requisiti sulla macchina: `cargo audit` (0.22.2, la versione della CI), `pnpm`, `podman`, e la rete verso GitHub
(RustSec), il registry npm, ghcr.io, NVD e CISA.

```
python3 .claude/skills/cra-vulnerabilita/scripts/scan.py <tag>
```

Lo script scrive `sws/tmp/cra-scan/<tag>/findings.json` e i dati grezzi in `raw/`. Controlla:

| Componente | Come | Da dove |
|---|---|---|
| Crate Rust | `cargo audit`, con e senza le eccezioni di `sws-runtime/.cargo/audit.toml` del tag | `Cargo.lock` del tag |
| Librerie JS dell'IDE e del viewer | `pnpm audit --prod` (solo il bundle) | `sws-editor/package.json` e `pnpm-lock.yaml` del tag |
| Immagine container | Trivy 0.77.0 come container podman, amd64 e arm64 | `ghcr.io/soligolab/sws-runtime:<commit>-<arch>` |
| Librerie C incluse | NVD per prodotto, con gli intervalli di versione | SQLite di `libsqlite3-sys`, LVGL di `lvgl-sys` |
| Falle sfruttate | elenco CISA KEV | tutte le CVE trovate |

Un passo che fallisce non ferma gli altri: nel JSON c'è `ERRORE: …`. Una scansione con un passo in errore **non** è un
report completo: dillo nel report, nella riga di quel componente.

**Limiti noti, da scrivere nel report:**
- RustSec non dà la gravità, solo il vettore CVSS (campo `cvss`): la gravità la stimi tu dal vettore.
- LVGL non è nel NVD con quel nome: per le librerie C guarda anche gli avvisi del loro repository
  (`https://github.com/lvgl/lvgl/security/advisories`) e il changelog della versione inclusa.
- Altro codice C/vendored del tag da elencare a mano: `llexec-plugin/sws_llx.c` (nostro),
  `sws-plugin-s7/vendor/s7-*` (crate Rust vendored: lo copre `cargo audit` solo se il nome è nel `Cargo.lock`).
- Il sistema operativo del pannello (Pixsys OS, Yocto) è fuori: lo mantiene Pixsys.

## 3. La valutazione, falla per falla

Per ogni voce di `findings.json` decidi lo stato, con i nomi di VEX (CISA/CSAF), in italiano nel report:

| Stato | Quando |
|---|---|
| **ci tocca** (*affected*) | il codice vulnerabile c'è ed è raggiungibile da chi attacca |
| **non ci tocca** (*not affected*) | con il motivo: codice assente, non raggiungibile, input non controllabile, difesa presente |
| **da capire** (*under investigation*) | non hai prove per le altre due |
| **corretta** (*fixed*) | il tag dopo ha la versione corretta (solo nel confronto fra tag) |

Come si decide, in ordine:
1. Il pacchetto finisce nel prodotto? (Per il JS: `pnpm why <pacchetto> --prod` sul lockfile; per l'immagine: il
   pacchetto è nell'immagine finale, non nel builder.)
2. Chi lo usa? Cerca nel codice del tag (`git grep <simbolo> <tag> -- sws-editor/src sws-runtime/crates`) le chiamate
   alla funzione vulnerabile.
3. Chi controlla l'input? Un file del progetto, la rete locale, il cloud, un utente senza accesso?
4. Le eccezioni di `audit.toml`: riporta il motivo scritto lì, e controlla che sia ancora vero.

**L'immagine**: i pacchetti di Ubuntu con una correzione disponibile si chiudono con un'immagine base più recente.
Raggruppali in una riga («N pacchetti, correzione con il digest nuovo di `ubuntu:24.04`»): non serve valutarli uno per
uno, se non sono high o critical. Gli high e i critical si valutano uno per uno.

Gli avvisi informativi di `cargo audit` (unmaintained, unsound, yanked) vanno in una sezione loro, senza stato VEX: sono
debito, non falle.

## 4. Il report

File: `docs/sicurezza/vulnerabilita/<tag>.md`, con lo scheletro di `modello-report.md` (in questa cartella della
skill). Poi una riga nell'indice `docs/sicurezza/vulnerabilita/LEGGIMI.md`, dal tag più recente.

Il report dice, in quest'ordine:
1. tag, commit, data della scansione, versione degli strumenti e dei database;
2. il riassunto: per componente, quante falle per gravità e quante **ci toccano**;
3. le falle che ci toccano o da capire, una riga ciascuna, con il motivo;
4. le falle che non ci toccano, con il motivo;
5. le eccezioni accettate di `audit.toml`;
6. gli avvisi informativi;
7. i limiti di questa scansione;
8. la conclusione, e il rimando al piano se c'è.

## 5. Il piano di correzione

**Solo se almeno una falla ci tocca o è da capire** (decisione del maintainer, 06-12-2026). File:
`docs/plans/<data>-cra-vulnerabilita-<tag>.md`, riga in `docs/plans/README.md`.

Il piano dice, per ogni falla (dalla più grave):
- la correzione: la versione nuova e il comando (`cargo update -p <crate>@<versione>`, `pnpm update <pacchetto>`, il
  digest nuovo dell'immagine base), o la mitigazione se una correzione non c'è;
- cosa può rompere l'aggiornamento (major, API cambiata) e come si prova;
- il branch proposto e se va in una dev o, per una release in stabilizzazione, in una rc;
- per «da capire»: la prova da fare per decidere.

Il piano è una proposta: **le decisioni le prende il maintainer** (domande a risposta multipla, regola della memoria).

## 6. La chiusura

1. I documenti in `docs/` sono meta: si committano su `main` (`CLAUDE.md`, regola 2), con `-s`. Se il checkout è su
   un branch di un'altra sessione, usa un worktree di `main` in `sws/tmp/` e toglilo alla fine.
2. `./scripts/check_security_docs.sh` deve essere verde: la cartella `vulnerabilita/` è nel `LEGGIMI.md` di
   `docs/sicurezza/`.
3. **Push solo su richiesta.**
4. Riassumi al maintainer in poche righe: quante falle, quante ci toccano, se c'è un caso KEV, dov'è il piano.
