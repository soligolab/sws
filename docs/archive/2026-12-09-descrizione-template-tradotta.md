# La descrizione dei template nella lingua dell'IDE (piano, 09-12-2026)

> Nato come seme il 09-12-2026, diventato piano lo stesso giorno: il maintainer ha scelto la forma e le lingue
> (sezione «Decisioni»). Stato: **fatto**, in `main` dal 10-12-2026 (`b0b4e6a0`, nella dev.41 e dopo); archiviato il
> 13-12-2026. Resta la voce di collaudo «Template nella lingua dell'IDE» in `docs/COLLAUDI_IN_SOSPESO.md`.

## L'idea

Nella finestra «New project» → «From template», la descrizione del template è sempre in italiano, anche con l'IDE in
inglese. Il maintainer l'ha vista il 09-12-2026 nel cloud, con l'IDE in inglese e il template «PLX800 I/O»: «Il
modulo I/O di un PLX800 (ingressi, DIP, uscite, …)». Anche il nome del template (`label`) ha una sola lingua.
La descrizione e il nome devono seguire la lingua dell'IDE, come il resto della finestra.

## Le misure di oggi

- **Il formato.** `examples/templates/<id>/template.yaml` ha tre chiavi: `id`, `label` e `description`, una stringa
  sola. I 18 template le hanno così; `homeassistant-pro` ha anche `tags_count` e `requires`, e una descrizione di 14
  righe. Quasi tutte le descrizioni sono in italiano; qualche `label` è in inglese («PLX800 demo»).
- **Il server.** `sws-web/src/templates.rs`: `TemplateYaml` legge solo `label` e `description`, e `TemplateEntry`
  (`GET /api/templates`) li manda come stanno. Il server non sa quale lingua chiede l'IDE.
- **L'IDE.** `components/benvenuto/NuovoProgetto.tsx` mostra `description` del template scelto, sotto il selettore.
  L'IDE ha due lingue: `en` e `it` (`sws-editor/src/i18n/`).
- **Le regole dei template** (`examples/templates/README.md`): R2 vuole ogni testo visibile del *progetto* nella
  tabella lingue (`it`, `en`, `es`; il validatore `en` e `it`). `template.yaml` non è parte del progetto, e nessuna
  guardia lo controlla.

## Le opzioni che si vedono

1. **Una mappa per lingua** in `template.yaml`: `label: {en: …, it: …}` e `description: {en: …, it: …}`, e una
   stringa sola che resta valida. Il server manda la mappa, o sceglie con `?lang=`. Semplice; i testi restano vicino
   al template.
2. **Chiavi sorelle**: `description_en`, `label_en`. Ancora più semplice, ma cresce male con una terza lingua.
3. **La tabella lingue del template**: `description: '{{t0001}}'`, risolta dalla tabella di `project.yaml` del template.
   Una sola regola per tutti i testi (R2), ma il server deve leggere `project.yaml` per fare l'elenco.

In ogni caso: una guardia in `check_templates.sh` che vuole `en` e `it` per ogni template, e il ripiego sulla lingua
che c'è quando manca quella dell'IDE.

## Decisioni del maintainer (09-12-2026)

1. **Una mappa per lingua** (opzione 1): `label` e `description` sono `{en: …, it: …}`. Una stringa sola resta
   valida, per un template di terzi o vecchio.
2. **Le lingue obbligatorie sono `en` e `it`**, le due dell'IDE. Lo spagnolo resta nei testi dei progetti (R2).

## Il lavoro

1. **Server** (`sws-web/src/templates.rs`):
   - `TemplateYaml` legge `label` e `description` come stringa **o** mappa (enum `serde(untagged)`);
   - `GET /api/templates?lang=xx` sceglie la lingua: `lang`, poi `en`, poi `it`, poi la prima della mappa;
   - la risposta non cambia forma (`{id, label, description}`): un IDE vecchio senza `lang` riceve l'inglese;
   - test: stringa sola, mappa, ripiego, lingua assente.
2. **IDE**: `api.listTemplates(lang)` manda `i18n.language`; `NuovoProgetto.tsx` lo passa. Test vitest.
3. **I 18 template**: `label` e `description` con `en` e `it`. Il testo italiano di oggi resta, quello inglese si
   scrive (STE). `sws-validator` ha la descrizione in inglese: si scrive quella italiana.
   `scripts/genera_template_demo_slider.py` scrive la mappa.
4. **Guardia** in `check_templates.sh`: ogni `template.yaml` ha `label` e `description` con `en` e `it`, non vuoti.
5. **Documenti**: `examples/templates/README.md` (il formato di `template.yaml`), `CHANGELOG.md`. Niente
   `NOVITA.yaml`: dal pannello non si vede.

## Verifica

`cargo test -p sws-web templates`, `pnpm exec vitest run`, `./scripts/check_static.sh`; nell'IDE locale la finestra
«New project» in inglese e in italiano.
