# Seme — il deploy senza riavvio, e le uscite del PLC durante un deploy

> **Diventato il piano [quattro semi in una sessione](../plans/2026-12-13-quattro-semi-in-una-sessione.md)** il 13-12-2026,
> dopo la sessione di plan col maintainer (sessione B). Le decisioni stanno nel piano; questo file resta come referto.

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo l'idea e quello che si è misurato.

## Come è nato

L'11-12-2026, con il banco cicli PowerCycleBench sul PLX800, il maintainer ha chiesto come si comporta il progetto a
un download, «in particolare per le uscite del PLC (idealmente dovrebbe essere un download senza riavvio)».

## Misure dell'11-12-2026

Un deploy fa chiudi → sostituisci → riapri (`sws-web/src/projects.rs`). Alla chiusura:

- tutte le sorgenti si fermano. La sorgente `plx800_io` mette le uscite nello **stato sicuro** (spente), se le ha
  scritte lei e nessun altro ha scritto dopo (`sws-plugin-plx800/src/lib.rs`, «outputs put in their safe state»);
- `TagDb` si svuota. I tag `persistent` tornano dal file `persistent_values.json`; gli altri ripartono dal valore
  iniziale;
- gli script globali ripartono, e `state` è vuoto;
- allarmi, utenti e sessioni sono messi da parte e ripresi (22-10-2026): per loro il deploy è già «senza riavvio».

Per il banco vuol dire: un deploy toglie l'alimentazione ai dispositivi in prova e ferma il test.

`source_supervisor.rs` ha già `reload`, che confronta le sorgenti per id e configurazione e ferma solo quelle
cambiate. Lo usa il salvataggio dall'IDE, non il deploy.

## Le opzioni che si vedono

1. **Il deploy usa il confronto**: le sorgenti con la stessa configurazione non si fermano, e le uscite restano.
   Restano da decidere i tag (svuotare solo quelli tolti) e lo stato degli script.
2. **Una scelta per sorgente**: «a un deploy le uscite restano come sono» invece dello stato sicuro.
3. **Lasciare com'è e dirlo**: la finestra «Before the deploy» avvisa che le uscite si spengono.

## Domande da decidere

- Uno script cambiato dal deploy tiene il suo `state` o riparte.
- Lo stato sicuro alla chiusura è una protezione: quando è giusto non applicarlo.
