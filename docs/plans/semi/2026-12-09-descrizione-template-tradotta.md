# La descrizione dei template nella lingua dell'IDE (seme, 09-12-2026)

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita per
> sviscerarne tutti i dettagli. Qui ci sono solo l'idea e le misure del 09-12-2026.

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
