# Il flusso dell'oggetto «Energia»: stili, dimensione e un simbolo disegnato — seme

> **Stato: seme — decisione.** Nato il 06-12-2026. Richiesta del maintainer, guardando il flusso (rete, produzione,
> batteria, casa) dell'oggetto «Energia»: «puoi inserire un **selettore per spaziare tra stili diversi**? E vorrei poterne
> **definire anche la dimensione**. Questo oltretutto è poco significativo. L'ideale sarebbe **richiamare l'editor dei
> simboli e il relativo assistente AI** e generare **un simbolo specifico, passandogli già una parte dei vincoli**».
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Le misure di oggi (06-12-2026)

- Il flusso è la funzione `Flow` in `sws-editor/src/components/EnergyView.tsx`: un SVG fisso (`viewBox 240×110`) con
  quattro punti (rete a sinistra, produzione in alto, accumulo in basso, casa a destra), una linea per ognuno, una
  freccia a metà che segue il verso dell'energia, e due righe di testo (nome e potenza). I colori sono scritti nel codice.
- Si accende o si spegne con `energy_show_flow`. Non ha né stile né misura: prende la larghezza del riquadro, con
  un'altezza massima di dieci volte il corpo del testo.
- L'oggetto è nel viewer web. Sul pannello LVGL ci sono solo le tessere (i gemelli del validatore).

## L'idea

1. **Un selettore di stile** nella sezione Energia del pannello proprietà: per esempio punti e linee (quello di oggi),
   fasce di spessore proporzionale alla potenza, icone ai nodi.
2. **La dimensione definita dall'utente**: oggi dipende solo dal riquadro.
3. **Un flusso disegnato come simbolo**: l'utente apre l'editor dei simboli e l'assistente IA, e genera un disegno
   specifico dell'impianto (una casa, un inverter, una batteria). L'oggetto gli passa **già i vincoli**: quali nodi
   servono (rete, produzione, accumulo, casa), dove vanno i punti di ancoraggio per le linee, e dove stanno i testi
   della potenza.

## Le misure per la sessione di plan

- L'editor dei simboli e l'assistente esistono (piani archiviati
  [assistente che disegna i simboli](../../archive/2026-11-03-assistente-genera-simboli-e-sinottici.md) e
  [editor dei simboli](../../archive/2026-11-18-editor-dei-simboli.md)): le descrizioni `prj:`, i pezzi, l'ancoraggio.
  Il residuo dei pezzi generici con l'ancoraggio è nel seme
  [libreria dei simboli più ricca](2026-11-03-libreria-simboli-piu-ricca.md) (30-11-2026).

## Da decidere nella sessione di plan

- Come un simbolo dice «qui entra la rete»: un tipo di simbolo con nodi con nome, o pezzi con un ruolo.
- Se le linee e le frecce restano disegnate dall'oggetto e il simbolo mette solo i nodi, o se il simbolo disegna tutto.
- Gli stili sono pochi e fissi, o una famiglia di simboli di partenza.
- La parità con il pannello LVGL (regola WYSIWYG e due motori): oggi il flusso non c'è su LVGL.
- La dimensione: pixel, percentuale del riquadro, o solo «piccolo, medio, grande».
- Il testo di una cosa «poco significativa»: forse manca anche il senso (per esempio il flusso verso la casa
  senza il carico di ogni utilizzatore).
