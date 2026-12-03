# Il navigatore delle pagine su più righe (piano, 03-12-2026; seme del 24-11-2026)

> **Stato: pronto** (03-12-2026). Sessione di plan del 03-12-2026 (il maintainer: «andiamo avanti con i piani-semi»,
> poi «Navigatore su più righe»). Le quattro decisioni sono prese, tutte sulla proposta. Le misure nuove e la proposta
> sono in fondo, dopo il testo del seme.

## L'idea

Il maintainer, 24-11-2026, chiedendo una copia verticale di CasaDomotica per il TC620: «con il menù in basso su due
righe». Poi: «Per ora un navigatore unico, crea un seme per il multi riga».

Un progetto verticale (800×1280) ha poco spazio in larghezza: con una decina di pagine radice, i bottoni di un
navigatore orizzontale su una riga sola diventano stretti e i nomi si tagliano.

## Le misure di oggi

- `page_navigator` (`sws-editor/src/types/index.ts`, campi `nav_*`): `nav_orientation` orizzontale o verticale,
  `nav_fill` (i bottoni si dividono lo spazio) o `nav_btn_size` fisso, `nav_align`, `nav_gap`, le voci da
  `nav_source` o `nav_items`. **Nessuna opzione per andare a capo** o per un numero di righe.
- Due motori: il web (`PageNavigatorView.tsx`) e LVGL (`lvgl_render.rs`). La regola di parità
  (`check_lvgl_parity`) vuole la funzione su tutti e due.
- Ripiego possibile senza codice: due navigatori nella cornice, ciascuno con il suo `nav_items`.

## Le domande per la sessione di plan

1. **La forma**: un numero di righe fisso (`nav_rows`), oppure l'andare a capo automatico quando i bottoni scendono
   sotto una larghezza minima?
2. **L'ordine**: le voci riempiono una riga e poi la successiva, o si dividono a metà?
3. **La riga dell'attiva**: la voce attiva resta dov'è, o la sua riga passa vicino al contenuto?
4. **LVGL**: un flex con wrap (`LV_FLEX_FLOW_ROW_WRAP`) basta, o serve una griglia per allineare le colonne?
5. **Verticale**: vale anche per `nav_orientation: vertical` (più colonne)?
6. **CasaDomotica**: la copia verticale per il TC620 è il caso di prova naturale.

## Le misure della sessione di plan (03-12-2026)

1. **La geometria dei bottoni è una funzione sola, con un gemello.** `geometriaNavigatore` (`sws-editor/src/pageNavigator.ts`)
   e `geometria_navigatore` (`sws-core/src/page_tree.rs`) danno i rettangoli dei bottoni, relativi all'oggetto, in
   pixel interi; la fixture `tests/fixtures/geometria-navigatore.json` li tiene uguali. Il web
   (`PageNavigatorView.tsx`) e LVGL (`lvgl_render.rs`, riga 5783 circa) mettono i bottoni in quei rettangoli.
   **Quindi la domanda 4 non serve**: niente flex né griglia di LVGL, la forma su più righe sta tutta nella geometria
   condivisa, e i due motori la seguono da soli.
2. **Il testo si accorcia sulla larghezza del bottone** (`accorcia(v.label, r.w, corpo)` sul web): con bottoni più
   larghi i nomi interi tornano da soli.
3. **Il caso di CasaDomotica (TC620_Verticale)**, letto sul VPS: il navigatore sta nella cornice, a `y` 1250, 800×30,
   orizzontale, `nav_fill`, `nav_gap` 4, `nav_source: roots`. Le radici dell'albero sono 17 (alcune sono finestre, che
   il navigatore salta). Su una riga ogni bottone ha circa 43 px; su due righe circa 85 px.
4. **Il pannello proprietà** del navigatore è `editor/NavigatorProperties.tsx` (orientamento, riempimento,
   larghezza, spazio, allineamento).

## La proposta

1. **Un campo nuovo, `nav_lines`** (intero da 1 a 4, default 1): il numero di righe del navigatore orizzontale, o di
   colonne di quello verticale. Un nome solo per i due orientamenti, come `nav_btn_size` vale per larghezza o altezza.
2. **La geometria**: con `L` linee e `n` voci, ogni linea ha `ceil(n / L)` posti. Le voci riempiono la prima linea, poi
   la seconda (ordine di lettura). Sull'asse trasversale l'oggetto si divide in `L` linee, con lo stesso `nav_gap` fra
   una linea e l'altra. I posti hanno la stessa misura su tutte le linee, così i bottoni restano in colonna; l'ultima
   linea, se ha meno voci, si allinea con `nav_align` (default a sinistra).
3. **La voce attiva resta dove sta**: nessuna linea si sposta quando cambia la pagina.
4. **Il pannello proprietà**: il campo «Righe» (o «Colonne» col navigatore verticale) accanto all'orientamento.
5. **Validatore e schema**: `nav_lines` da 1 a 4; lo schema dei sinottici rigenerato.
6. **Fixture**: casi nuovi in `geometria-navigatore.json` (2 righe pari e dispari, 3 righe, verticale a 2 colonne,
   `nav_fill: false` con `nav_align`), letti dai due test.
7. **Esempio nei gemelli** `demo-items-web` e `demo-items-lvgl`: un navigatore su due righe.
8. **CasaDomotica**: dopo la dev, la proposta per la copia verticale (`nav_lines: 2`, altezza 30 → 64), solo col sì
   del maintainer e con la copia di sicurezza.

## Le decisioni del maintainer (03-12-2026)

Tutte e quattro sulla proposta.

| | Domanda | Decisione |
|---|---|---|
| 1 | La forma: un numero di righe fisso, o l'andare a capo automatico sotto una larghezza minima? | **Numero fisso** (`nav_lines`): prevedibile, uguale sui due motori, si vede subito nell'editor. L'automatico cambia forma quando cambiano le pagine. |
| 2 | L'ordine delle voci | **Riga per riga**, nell'ordine di lettura, coi bottoni in colonna; l'ultima riga più corta segue `nav_align`. |
| 3 | La riga della voce attiva | **Resta dov'è.** Spostare le righe a ogni pagina cambia la posizione dei bottoni sotto il dito. |
| 4 | Il navigatore verticale | **Sì, lo stesso campo**: con `vertical` sono colonne. |
