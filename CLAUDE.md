# Claude Code Instructions

> Auto-loaded when this repo is opened. Process and pointers only — never duplicated context.
> The maintainer writes in Italian; reply in Italian.

## Hard rules

1. **Never `git push`** without an explicit instruction in the current session. Confirming that a feature works is *not* approval to push.
2. **Never commit directly to `main` or to a `release/X.Y` branch**, except meta commits (`STATUS.md`, `CHANGELOG.md`, `CLAUDE.md`, `docs/**`), the squash merges described below, and the version commits (`chore(dev)`, `chore(rc)`) described in `docs/HOWTO.md` §19.
3. **Never resolve an item in `docs/OPEN_QUESTIONS.md`**, and since 2026-09-18 **never add one either**: a new open question becomes a **short plan file** in `docs/plans/` (see «Plans»). The questions file is frozen — it keeps its numbers and its references, nothing more.
4. **Never ask permission for commands allowed in `.claude/settings.json`** (cargo, pnpm, git, ls/cat/grep, mkdir, podman…). Just run them. If a safe, recurring command is denied, propose a specific allow rule — never `Bash(*)`.
5. **Never SSH into a test device without asking** — addresses change every session.
6. **`docs/CONTEXT.md` beats `docs/SWS_Project_Specification.md`** wherever they conflict, until the PoC graduates to a product. The spec is the long-term destination; CONTEXT.md is the short-term reality.

## Regole UI dell'editor (decise dal maintainer, 2026-08-23)

1. **WYSIWYG obbligatorio**: l'edit-mode usa lo stesso rendering del runtime; un placeholder diverso è un bug.
2. **Una sezione per dato**: mai due punti del pannello proprietà che scrivono lo stesso campo.
3. **Ciò che si crea chiede prima il nome**, quando quel nome si usa altrove; Annulla non crea niente.
4. **Il Save è uno solo, in alto a destra** nella testata fissa; la conferma è una barra verde.

Prima di toccare l'editor leggi i dettagli: [docs/regole/editor-ui.md](docs/regole/editor-ui.md).

## CasaDomotica, il progetto di riferimento

È l'impianto vero di casa del maintainer: non si rompe, non ci si fanno prove, **ogni modifica chiede il suo sì**.
`examples/templates/sws-validator` è il progetto di prova: ogni funzione visibile nuova o cambiata porta lì la sua
prova. Se cambi chiavi, default o validatore, o aggiungi una funzione visibile, leggi
[docs/regole/progetti-di-riferimento.md](docs/regole/progetti-di-riferimento.md).

## Lingua e file di lavoro

- **I file che il maintainer deve guardare vanno in `sws/tmp/`**, mai in `/tmp`.
- **ASD-STE100 (circa 80%)** per chat, commit, `docs/`, `STATUS.md`, `CHANGELOG.md`, commenti e file di lingua:
  frasi corte (20 parole un'istruzione, 25 una descrizione), un'istruzione per frase, forma attiva, un termine per
  concetto, numeri precisi, avvertenze prima del passo.
- **Il codice è in inglese**, commenti e log compresi. Restano in italiano file di lingua, `docs/`, `STATUS.md`,
  `CHANGELOG.md`, `CLAUDE.md`, commit e risposte. Un nome esistente non si traduce di passaggio: prima di farlo leggi
  [docs/regole/lingua.md](docs/regole/lingua.md).

## Session start

**First, run `./scripts/session_start.sh`.** It compares this machine with
origin, offers the right remedy for each common case (diverged `main`, tags left
on the pre-rewrite history, missing `node_modules`), and ends by printing where
the last session stopped. It never pushes, never deletes a branch, and never
resets over local commits that carry content origin doesn't have.

Then read, in order:

1. `docs/CONTEXT.md` — context, working mode, frozen architectural decisions, phase plan, task roadmap (T-xx).
2. `STATUS.md` — where the last session stopped, what's working, what to pick up.
3. `docs/OPEN_QUESTIONS.md` — deferred decisions, off-limits in a vibecode session. Since 2026-09-18 it is a frozen index: each remaining card points to the plan file that holds its text.

Then state, in three short lines: what the last session ended with, what you plan to do now, any blockers. **Wait for the go-ahead before writing code.**

Read these only when the trigger applies:

| Trigger | File |
|---|---|
| Touching `scripts/yocto/` or `deploy/yocto/` | `docs/YOCTO_CROSSCOMPILE.md` |
| Deploying to or testing on a device | `docs/TEST_SETUPS.md` |
| A permission prompt looks wrong | `docs/CLAUDE_CODE_SETUP.md` |
| Maintainer asks "come faccio a…?" | `docs/HOWTO.md` — answer from it, and add a new numbered chapter if the answer isn't there yet |
| Running the local stack | `scripts/README.md` |

## Working mode

- **Proof of concept, not a product.** Ship the smallest thing that works — see `docs/CONTEXT.md` §1.
- **Solo maintainer, sparse sessions of 3-4h.** Lost context between sessions is risk #1, permission friction is #2. Plan work that fits one session and stop at clean points.
- **Local stack:**
  - `./scripts/start_runtime.sh` — device runtime: viewer 7443 + IDE/admin 7444 + HTTP companion 8080, auto-opens project `default`.
  - `./scripts/start_editor.sh` — IDE **as a customer would run it**: 8460 + HTTP companion 8090, no viewer, projects in `~/sws_projects` (or `SWS_PROJECTS_ROOT`). Deploy via Configurazione → Istanza → Device → Connessione → "Connetti" with the remote runtime URL.
  - `./scripts/start_editor_develop.sh` — the same IDE with projects inside the checkout (`.run-editor/projects`). Use this one while developing; the other is the production run.
  - First access: open `http://localhost:8080` (runtime) or `:8090` (editor) to accept the self-signed cert without leaving the app.

## Ultracode: dirlo prima di ogni task

Prima di iniziare, una riga: «Ultracode: acceso / spento — conviene / non conviene, perché…». Conviene per il lavoro
largo e parallelo, non per quello sequenziale. Decide il maintainer.

## Definition of done

`cargo check` green **and** `pnpm build` green **and** `./scripts/check_static.sh` green **and** `cargo test` + `pnpm exec vitest run` green **and** the maintainer has confirmed the feature works. All five, before anything reaches `main`.

**The maintainer's confirmation goes through `/test-changes`** (`.claude/skills/test-changes/`, 2026-11-05). It picks the items to try from `STATUS.md` («Il collaudo, cosa guardare») and `docs/COLLAUDI_IN_SOSPESO.md`, checks that panel, gateway and IDE run the right version, proposes one test at a time, and records the outcome in those same two files. Use it whenever the maintainer wants to validate changes — including the common case where the maintainer asked for merge and release first, and the panel is already updated: then the collaudo closes the definition of done after the fact, and its anomalies become the next patch.

## Git workflow per task

Every roadmap task (T-01…T-20 and beyond):

1. **Branch** from `main`: `git checkout main && git checkout -b feat/T-01-pid-symbols`
2. **Develop** — all intermediate commits stay on the branch.
3. **Verify** — meet the definition of done above.
4. **Squash merge**, only after the maintainer confirms it works:
   ```
   git checkout main
   git merge --squash feat/T-01-pid-symbols
   git commit -s -m "feat(T-01): ..."
   ```
5. **Delete the branch** right after the squash merge — see «Un ramo alla volta» below.
   ```
   [ "$(git rev-parse main^{tree})" = "$(git rev-parse <branch>^{tree})" ] || echo FERMATI
   git branch -D <branch>
   ```
   The tree check **is** the safety: if the two hashes differ, something was lost — stop and say so, don't delete. And it has to be `-D`, not `-d`: with a squash merge the branch's commits are not ancestors of `main`, so `-d` refuses every branch this repo ever merges correctly. Same reason `git branch --merged` is useless here.
6. **Push only when told to**, and name the branch you're about to push before doing it.

All commits use `-s` (`Signed-off-by:` trailer).

## Un ramo alla volta (regola del maintainer, 2026-09-14)

**Mai un secondo ramo mentre uno è aperto.** Ci sono tre opzioni: chiudere il ramo attuale (squash merge ed
eliminazione), annidare il nuovo ramo su quello attuale, o rimandare il lavoro. Eccezioni:
`backup/main-pre-riscrittura-2026-09-09` (**non si tocca**), i rami `release/X.Y`, e le due sessioni del piano
[lavoro in due sessioni](docs/plans/2026-12-13-lavoro-in-due-sessioni.md) (solo la sessione A, `ufficio`, costruisce
le dev). Dettagli: [docs/regole/rami.md](docs/regole/rami.md).

## Dev, rc e release

Il lavoro nuovo esce come **dev** (`X.Y.Z-dev.N`) da `main`; le **rc** sono solo correzioni e prestazioni.
**Il tag si crea quando si costruisce l'immagine.** Prima di una release stabile `/cra-vulnerabilita` è
obbligatoria. Prima di versionare, taggare o rilasciare leggi [docs/regole/rilasci.md](docs/regole/rilasci.md).

## Un'anomalia che rovina l'uso passa davanti

Un pannello che non risponde, un dato vecchio mostrato come buono, un comando che non parte: chiudi il lavoro in
corso e parti subito con piano e correzione. I difetti estetici e i casi rari vanno in un seme.

## Plans

I piani stanno in `docs/plans/<date>-<slug>.md`, committati, mai in `~/.claude/plans/`. Le idee e le domande aperte
sono **semi** in `docs/plans/semi/`. Un piano finito va in `docs/archive/`; un'idea lasciata va in
`docs/plans/abbandonati/`. Prima di creare, chiudere o spostare un
piano leggi [docs/regole/piani.md](docs/regole/piani.md).

## Session end — and whenever context is running low

Do this *before* you run out of room, not after:

1. `cargo check` / `pnpm build` / `./scripts/check_static.sh` green.
2. Update `STATUS.md` — what was done, what's next, anything left half-finished.
3. Update `CHANGELOG.md` under `[Unreleased]`, **and `NOVITA.yaml`** for anything a panel user would notice: one short line in Italian **and** English (it is what panels show before updating — `check_novita.sh` checks both languages and the length). **While the declared version is an `-rc` or a `-dev`, or the block belongs to a release still being stabilised (no tag yet), add every entry: no 15-entry limit, no merging, no "the block is full" warnings** (maintainer's rule, 2026-11-20). The limit comes back when the version loses its `-rc` — `check_novita.sh` turns red there, and the entries are summarized **together with the maintainer** before the final release.
4. Commit with `-s` and a clear message.
5. Anything architectural that surfaced → a **short plan file** in `docs/plans/` (see «Plans»), not a decision. Not `docs/OPEN_QUESTIONS.md` any more.
