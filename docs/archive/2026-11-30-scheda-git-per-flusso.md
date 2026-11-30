# La scheda Git per flusso di lavoro, e i comandi per l'ultimo commit

> **In archivio dal 30-11-2026.** **FATTO**, in `main` il 30-11-2026 (`8dc8192b`), uscito nella `2.28.0-dev.15`; collaudo in sospeso. La scheda Git per flusso, «Correggi il messaggio» e «Annulla il commit, tieni le modifiche» finché il commit non è pubblicato, Invio che va a capo, `*.prima-*` fuori da git. Le 6 voci sono in `COLLAUDI_IN_SOSPESO.md`, sezione dev.15.

> Stato: **in corso** (30-11-2026, ramo `feat/git-tab`). Uscita prevista: 2.28.0-dev.15.

## Da dove nasce

Il 30-11-2026 il maintainer prova git su CasaDomotica. Scrive «Update to 2.27.0-dev.13», preme Invio a metà, e il
commit parte con «Update to 2». Il commit non è pubblicato, ma la scheda non ha un modo per correggerlo. Parole del
maintainer: «puoi inserire dei comandi per gestire queste evenienze? La scheda Git come potrebbe essere migliorata, ora
è un po' confusa...». Il messaggio è stato corretto a mano col `--amend` (`389f49a`).

**Cosa non va oggi** (`sws-editor/src/config/schede/GitTab.tsx`):
1. Il campo del messaggio registra il commit col solo Invio.
2. Per l'ultimo commit c'è solo «Rollback (HEAD~1)», cioè `git reset --hard HEAD~1`: toglie il commit **e** butta le
   modifiche. Non serve a correggere un messaggio.
3. Le impostazioni che si fanno una volta (URL, chiave SSH, autore) stanno in cima. Le azioni di ogni giorno stanno in
   mezzo, e il Rollback distruttivo sta accanto al Commit.
4. Dopo un commit la barra verde mostra l'uscita grezza di git: 46 righe «create mode 100644 …».

## Le decisioni del maintainer (30-11-2026)

- La scheda si riorganizza **per flusso di lavoro** (la proposta con lo schema, scelta fra due).
- Il lavoro va dopo la dev.14, in un ramo suo, e esce nella dev.15.

## Il lavoro

**Runtime** (`sws-runtime/crates/sws-web/src/git_deploy.rs`, rotte in `router.rs`):
1. `GitStatus.head_published`: vero se un ramo remoto contiene HEAD (`git branch -r --contains HEAD`).
   `unpushed_commits` non basta: senza upstream vale 0 anche per un commit mai pubblicato.
2. `POST /api/project/git/amend {message}` → `git commit --amend --only -m`: cambia solo il messaggio. Rifiutato
   (409) se HEAD è pubblicato.
3. `POST /api/project/git/undo-commit` → `git reset --soft HEAD~1`: il commit sparisce, le modifiche restano.
   Rifiutato (409) se HEAD è pubblicato o è il primo commit. I file non cambiano: niente ricarica del progetto.
4. La risposta di `commit` porta anche il riassunto: sha, file nuovi, cambiati e tolti, e i loro nomi. Il testo lo
   compone l'IDE dai file di lingua.
5. Le due rotte nuove stanno con `git_commit` (Supervisor) e sotto `/api/project/`, quindi `blocca_in_prova` le ferma
   durante una prova.
6. Test su un repository temporaneo con un remote nudo: amend, undo, rifiuti dopo il push.

**IDE** (`GitTab.tsx`, `api/client.ts`, `types/index.ts`, `i18n/it.json` + `en.json`):
1. **Stato**, una riga: ramo, sha, messaggio dell'ultimo commit, «N file cambiati», «N da pubblicare».
2. **Registra una versione**: i file cambiati (`api.gitChanges({})`), il messaggio in un campo a più righe (Invio va a
   capo, Ctrl+Invio registra), Commit. Dopo il commit: una riga di riassunto, e i file in un `<details>`.
3. **L'ultimo commit**, solo se non è pubblicato: «Correggi il messaggio» (il campo si apre col messaggio di adesso) e
   «Annulla il commit, tieni le modifiche».
4. **Pubblica (N)** e **Scarica dal remoto** (oggi «Push» e «Deploy (git pull)»).
5. **Storia** e **Tag** come oggi.
6. **Impostazioni del repository**, chiuse: URL, chiave SSH, autore.
7. **Zona di pericolo**, chiusa: «Scarta l'ultimo commit e le modifiche», cioè il Rollback di oggi con la sua conferma.
8. La legenda «Cosa fanno questi bottoni» prende le voci nuove e i nomi nuovi.

## Le copie di sicurezza fuori da git (sì del maintainer, 30-11-2026)

Le copie `project.yaml.prima-*` di CasaDomotica sono entrate nel primo commit. Ora `*.prima-*` sta nel `.gitignore`
che l'IDE mantiene (`RIGHE_GITIGNORE_DATI`) e fra i file di dati (`e_file_di_dati`): le copie già tracciate escono
dall'indice col commit dopo e restano sul disco. Per CasaDomotica, che non ha ancora pubblicato il primo commit, la
via pulita è «Annulla il commit, tieni le modifiche» e un commit nuovo: così le copie non entrano mai nella storia.

## Verifica

1. Definition of done completa.
2. dev.15, gateway nel cloud.
3. Collaudo su un progetto di prova o su una copia, **non** su CasaDomotica: Invio nel messaggio va a capo; «Correggi
   il messaggio» e «Annulla, tieni le modifiche» su un commit non pubblicato; dopo il Push la sezione sparisce; il
   riassunto del commit in una riga.
