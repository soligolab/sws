# Il navigatore di pagine a riga singola, con «indietro» (seme, 12-12-2026)

> **Diventato il piano [quattro semi in una sessione](../plans/2026-12-13-quattro-semi-in-una-sessione.md)** il 13-12-2026,
> dopo la sessione di plan col maintainer (sessione B). Le decisioni stanno nel piano; questo file resta come referto.

Richiesta del maintainer, 12-12-2026, durante la fase B4 del piano trend e barre, da fare appena quel piano è chiuso:
«Nel menù di navigazione pagine ora gestisci i livelli ma con più righe sovrapposte. Mi sono accorto che sarebbe utile
anche la modalità a riga singola, quando entri in un gruppo di pagine la riga viene ridisegnata con i bottoni di quel
livello più il tasto back per tornare al menù precedente. Questo può essere il comportamento di default.»

**Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita e dedicata, per definire ogni
dettaglio.** Questo file è materiale di partenza, non un piano d'esecuzione.

## L'idea

Il navigatore mostra una riga sola:
- all'inizio, i pulsanti delle pagine del primo livello;
- un tocco su un gruppo ridisegna la riga con i pulsanti delle sue pagine, più un pulsante «indietro»;
- «indietro» torna alla riga del livello sopra.

Il maintainer la vede come comportamento di default.

## Cosa c'è oggi (misurato il 12-12-2026)

L'oggetto è `page_navigator`. Quali pagine mostra lo dice `nav_source` (`sws-editor/src/types/index.ts:438`):

| `nav_source` | Cosa mostra |
|---|---|
| `all` (default) | tutte le pagine dell'albero, in fila |
| `roots` | le pagine del primo livello |
| `children_of` | le pagine figlie di `nav_node`; con `nav_breadcrumb` anche il percorso |
| `children_of_current` | le figlie della pagina corrente; se non ne ha, le sorelle |
| `levels` (03-12-2026) | `nav_lines` righe (da 1 a 4). La riga k ha le figlie della pagina accesa nella riga k−1. I pulsanti in più (`nav_links`) stanno nella prima riga, e il percorso non c'è. `nav_lines_reversed` capovolge l'ordine delle righe |

- Il gruppo resta acceso mentre si è in una sua pagina (02-12-2026).
- Le voci le calcolano due funzioni gemelle che leggono lo stesso fixture:
  - `vociNavigatore` in `sws-editor/src/pageNavigator.ts`;
  - `voci_navigatore` in `sws-runtime/crates/sws-core/src/page_tree.rs`;
  - il fixture è `tests/fixtures/navigatore-pagine.json`.
- La geometria sta in due posti:
  - web: `sws-editor/src/canvas/PageNavigatorView.tsx` (`geometriaPerLinee` per i livelli);
  - LVGL: `sws-runtime/crates/sws-lvgl-viewer/src/lvgl_render.rs`.
- Il validatore usa il navigatore nella cornice: il piede sceglie il gruppo, la testata la pagina del gruppo.

## Le domande per la sessione di plan

- **Dove sta la modalità**: un valore nuovo di `nav_source` o `levels` con una riga sola? E quale default:
  - per i navigatori nuovi della palette;
  - per quelli che ci sono già e non scrivono `nav_source`, che oggi vuol dire «tutte»? Questo cambierebbe l'aspetto
    dei progetti, e serve l'elenco per CasaDomotica e per i template.
- **Il tocco su un gruppo**: apre la pagina del gruppo e mostra le figlie, o mostra solo le figlie senza cambiare
  pagina?
- **«Indietro»**: torna solo alla riga di sopra, o apre anche la pagina del gruppo di sopra? Che posto ha nella riga,
  quale icona, quale testo nei file di lingua?
- **La pagina cambiata da un'altra parte**: un pulsante della pagina o un allarme aprono una pagina di un altro gruppo.
  La riga segue il livello della pagina corrente?
- **I pulsanti in più** (`nav_links`): su ogni livello o solo sul primo? Il percorso (`nav_breadcrumb`) serve ancora?
- **I due motori**: le voci nel fixture condiviso, la geometria su web e LVGL, la pagina del validatore.
