# Un tag calcolato che legge tag inesistenti si presenta come buono (seme, 29-11-2026)

**Stato: seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan dedicata e
approfondita per definirne ogni dettaglio.

## Cosa si è visto

Collaudo dei residui della rc.30 sul TC620, 29-11-2026. In CasaDomotica (TC620_Verticale) i quattro tag
`openings.ground_open`, `openings.upper_open`, `openings.ground_shutters_up` e `openings.upper_shutters_up` hanno
espressioni che leggono **39 tag che non esistono più**: i nomi di prima del passaggio ai nomi in inglese
(`state.finestra_cucina_sx`, `window_attic_1`, `shutter_kitchen_left.position`…), mentre i tag del progetto si chiamano
`window.kids_room_1`, `shutter.kitchen_right.position` e così via. `tags.get(...)` dà `None`, le espressioni danno una
costante, e la qualità che il pannello mostra è **Good**: un conteggio di finestre aperte sempre uguale, che sembra
vero.

La regola della qualità dei derivati (`sws-pyscript/src/derived.rs`, `derived_quality`, dalla rc.30) prende la qualità
peggiore fra gli ingressi che esistono; un ingresso che non c'è non conta, e un derivato senza ingressi è trattato come
una costante (Good).

## Le domande

1. Un calcolato che legge un tag **inesistente** deve essere Uncertain (o Bad), invece di Good?
2. Il validatore del progetto lo segnala già (il cloud dice «21 findings» su CasaDomotica)? Se no, deve segnalarlo come
   errore e non come avviso?
3. «Rinomina ovunque» riscrive anche i `tags['x']` e `tags.get('x')` dentro le espressioni? Se i nomi sono cambiati con
   un altro strumento (a mano, un import), come si aiuta chi deve sistemarli: un elenco «ingressi che non esistono» nella
   scheda Tags?

## Per CasaDomotica

La correzione delle quattro espressioni (i nomi nuovi al posto dei vecchi) è una modifica del progetto della casa: si
propone al maintainer e si fa solo col suo sì, con la copia di sicurezza prima.
