# La libreria dei simboli, più ricca di dettaglio — seme

> **Stato: seme — decisione.** Nato il 03-11-2026 guardando le prime bozze dell'assistente che disegna i simboli
> (piano [`2026-11-03-assistente-genera-simboli-e-sinottici.md`](../../archive/2026-11-03-assistente-genera-simboli-e-sinottici.md)):
> il maintainer le ha trovate «molto semplificate e prive di dettaglio», e alla domanda su quale livello volesse ha
> risposto «alzare anche la libreria».
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.** Qui ci sono l'idea e le misure del 03-11-2026.

## Aggiornamento del 16-12-2026

Misure rifatte nella sessione di plan della fase 5 dell'[aspetto grafico unificato](../../archive/2026-12-06-aspetto-grafico-unificato.md).
Il seme resta seme: prima di decidere servono le misure sul pannello.

- **La libreria è ferma dal 04-11-2026** (`b36b8ed6`): 195 simboli, mediana 16 operazioni, 4 forme, 42 materiali,
  12 veli. Il vocabolario è cresciuto solo per i simboli di progetto (`prj:`, `simboli_prj.rs`): colori liberi,
  immagini, gruppi, effetti, fino a 300 operazioni.
- **Due limiti scritti sotto non valgono più.** Dal 12-11-2026 (`dd5f74b0`) il pannello LVGL disegna il testo
  (resvg 0.45 con DejaVu Sans) e i filtri (l'alone usa `feGaussianBlur`). Li vieta solo la regola della libreria
  (`VIETATI`, `scripts/simboli/genera.py:453`): toglierla è una scelta, non un limite del motore.
- **A volume 0 i veli spariscono** (`stile_simboli.rs:13`, `:33`): il dettaglio fatto di ombre e gradienti non si
  vede in ISA-101. La leggibilità piatta deve venire da forme e materiali.
- **Gli esempi dell'assistente sono tre simboli fissi** (`scripts/gen_synoptic_schema.py:231`): quali siano è una
  scelta a sé.
- **Le misure da fare sul pannello** (TC620, WP630, TY da 256 MB), con `SWS_MISURA_SIMBOLI` e la fase
  `canvas.simbolo`: il tempo di preparazione di un simbolo al crescere delle operazioni e della misura (da 60-120 px
  a un terzo di schermo HD); la memoria dei fotogrammi del rotore contro i tetti di 8 MB e 6 MB; il tempo della
  prima apertura di una pagina, perché gli strati si rifanno a ogni visita. Oggi non c'è nessuna misura.

## L'idea

Le bozze dell'assistente sono semplici quanto la libreria, perché è la libreria che gli si dà come misura. Per avere
simboli più ricchi va alzata la libreria stessa (195 disegni di `scripts/simboli/disegni*.py`), e l'assistente la segue:
i suoi esempi si generano dalla libreria (`gen_synoptic_schema.py`, `SYMBOL_EXAMPLES_JSON`).

## Le misure di oggi

- 195 simboli, **mediana 16 operazioni** di disegno; i più «ricchi» (69–75: `chain-conveyor`,
  `air-cooled-condenser`, `chiller`) lo sono per ripetizione (maglie, alette), non per dettaglio costruttivo.
- Il vocabolario: 4 forme (rect, circle, ellipse, path), 42 materiali, 12 veli bianchi e neri, contorno per strato.
  Niente testo, filtri, raster: il pannello LVGL non li disegna (resvg senza font, filtri saltati).
- I limiti che contano per un disegno più ricco:
  - **LVGL**: ogni strato è una bitmap; più forme = più tempo di preparazione (rotore: fino a 120 fotogrammi). Da
    misurare su TC620/WP630 e sul TY (256 MB) prima di decidere quanto si può alzare;
  - **lo stile del progetto**: volume 0 (ISA-101, piatto) deve restare leggibile anche con più dettaglio;
  - **la leggibilità a 60–120 px**, la misura tipica in pagina.

## Un requisito in più (03-11-2026)

Il maintainer: «può essere che mi servano sinottici con pochi oggetti che coprono buona parte di uno schermo HD». Il
vettoriale scala senza perdere (e dal 03-11-2026 anche il pannello LVGL disegna i simboli fino a 2048 px, commit
`e4842c02`), ma un disegno pensato per 80 px, ingrandito a 800, è nitido e **vuoto**. Il dettaglio va pensato anche per
simboli grandi un terzo o metà dello schermo — forse con dettagli che compaiono solo sopra una certa misura.

## Il vocabolario si allarga (decisione del maintainer, 03-11-2026)

Al punto 3 della revisione delle prime bozze («come allarghiamo quello che un simbolo può esprimere?») il maintainer
ha scelto **tutti e due**: il vocabolario della descrizione cresce, e resta anche l'SVG libero (fase F7 del piano
dell'assistente). La parte che sta qui è la prima: veli nuovi (ombra portata, gradienti a più angoli), più materiali
(ottone, ghisa, vernici industriali), opacità per forma, motivi ripetuti (grata, lamiera striata). Cresce in
`genera.py` e in `simboli_prj.rs` insieme — la parità `compila_come_genera_py` lo tiene onesto — e ogni aggiunta va
provata sul pannello LVGL (`check_simboli_lvgl.sh`) e a volume 0.

## Le domande per la sessione di plan

- Che cosa vuol dire «più dettaglio»: dettagli costruttivi (bulloni, carter, nervature, basamenti), ombre portate,
  più veli, un materiale in più per le parti scure? Una tavola di prova su 5–6 simboli, prima di toccarne 195.
- Si alza tutta la libreria o una famiglia per volta (macchine e processo prima)?
- Due livelli (essenziale per ISA-101 e pannelli piccoli, ricco per il resto), scelti dallo stile del progetto?
- Il costo su LVGL, misurato.
- La parità con `simboli_prj.rs` resta automatica (il test `compila_come_genera_py`), ma il vocabolario può crescere
  (veli nuovi, materiali nuovi): va aggiunto ai due lati.

## Aggiunta del 18-11-2026 — L'editor dei simboli: esplodere, animare, farsi aiutare dall'IA

> **Diventata un piano il 18-11-2026**: [l'editor dei simboli](../../archive/2026-11-18-editor-dei-simboli.md). Il testo qui sotto è
> l'appunto originale; le decisioni stanno nel piano. Il resto di questo seme (più dettaglio nei disegni della libreria)
> resta seme.

> Appunto preso in velocità dal maintainer in una riunione; non è un seme a parte perché il tema è questo. Vale la regola del seme: la sessione di plan viene prima.

Un editor dei simboli vero, con queste capacità:
- **esplodere** un simbolo ed **editare i singoli pezzi**;
- **l'aspetto legato a un tag** (lo stato): ogni pezzo cambia in funzione del valore;
- **animazioni**, scelte da un menù delle più tipiche: rotazione, oscillazione, riempimento, sfocatura, bollicine, fumo, fuoco, neon, vibrazione, ecc.;
- **ogni componente del simbolo ha le sue proprietà**, tra cui il **punto di ancoraggio** per il movimento;
- un **form dedicato per l'IA**, per modificare il simbolo a parole.

- Seme [libreria dei simboli più ricca](2026-11-03-libreria-simboli-piu-ricca.md) e piano archiviato dell'[assistente che disegna i simboli](../../archive/2026-11-03-assistente-genera-simboli-e-sinottici.md): la sorgente dei simboli e l'IA che li disegna esistono già.
- Da decidere nella sessione di plan: dove vive l'animazione (dato del simbolo o dell'oggetto), la parità con il motore LVGL (regola WYSIWYG e due motori), il costo sui pannelli piccoli.

## Aggiunta del 30-11-2026 — il residuo del piano dell'editor dei simboli

Il piano [editor dei simboli](../../archive/2026-11-18-editor-dei-simboli.md) (18-11-2026) è in archivio dal 30-11-2026.
Le fasi 1, 2, 3, 6, 7 e 8 sono fatte; il formato `sym:` non si fa (decisione del 21-11-2026: si estendono le
descrizioni `prj:`). Le animazioni agganciate ai tag sono entrate il 19-11-2026, come anticipo della fase 5.
Restano tre punti, che il piano chiamava fasi 4 e 5:

1. **I pezzi generici con l'ancoraggio** (fase 4): ogni componente del simbolo con le sue proprietà, e la conversione
   dei pezzi storici in pezzi generici.
2. **Le regole e le animazioni che mancano** (fasi 4 e 5): oggi ci sono la foto per stato, gli effetti come proprietà
   di forme e gruppi (rc.29) e le animazioni del 19-11. Prima di tutto si misura cosa manca rispetto all'elenco del
   piano (colore, visibile, opacità, lampeggio; rotazione, oscillazione, vibrazione, pulsazione, riempimento,
   spostamento), sui due motori.
3. **La sfocatura**, l'unico effetto della fase 8 che non ha avuto un ramo.

Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, come per il resto del seme.
