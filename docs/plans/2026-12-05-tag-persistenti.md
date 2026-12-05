# I tag persistenti — il valore che sopravvive al riavvio

## Contesto

Richiesta del maintainer del 05-12-2026, arrivata dalla sessione `sws-ce` (`tmp/prompt-tag-con-memoria.md`). Oggi, al
riavvio del runtime e a ogni apertura del progetto, `apply_tags` (`sws-web/src/projects.rs`) semina i tag nuovi col
valore iniziale, qualità Uncertain e timestamp 0 (`TagDb::semina`). Un valore scritto da uno script si perde.

Dove serve:
- CasaDomotica, l'asciugatrice: ultima accensione, ultimo spegnimento, energia dell'ultimo ciclo e base del ciclo in
  corso (4 tag `dryer.*`, scritti da uno script);
- lo script `zigbee_plugs`: `energy_midnight` perde la base dei kWh di oggi a ogni riavvio.

## Le decisioni del maintainer (05-12-2026)

1. **Il nome**: `persistent: true` sul tag. `retain` c'è già nel progetto, per la pubblicazione MQTT.
2. **Dove**: un file JSON nella cartella del progetto sul dispositivo, fuori da `project.yaml` e da git
   (`persistent_values.json`, in `.gitignore` del progetto), scritto in modo atomico (file temporaneo + rename).
   Il deploy lo conserva; la copia del progetto (zip) lo porta con sé.
3. **Ogni quanto**: solo se un valore persistente è cambiato, al più ogni 10 s, e alla chiusura ordinata del runtime.
4. **Rinomina e tipo**: «Rinomina ovunque» sposta anche il valore salvato; un cambio di tipo che non si converte fa
   ripartire dal valore iniziale, con un avviso nel log.

## Cosa fare

1. **Modello**: `TagDef.persistent: Option<bool>` (`sws-core/src/project.rs`, `skip_serializing_if`), il tipo
   TypeScript, lo schema e le guardie che elencano i campi del tag.
2. **Runtime**: un modulo `persistent_values` in `sws-web`:
   - all'apertura del progetto, dopo `apply_tags`: legge il file e rimette il valore dei tag persistenti che esistono,
     con la qualità e il timestamp salvati (non Uncertain/0); un valore che non si converte al tipo si scarta con un
     avviso;
   - un compito che ascolta il bus dei tag, segna «sporco» quando cambia un tag persistente, e scrive al più ogni
     10 s; scrive anche alla chiusura del progetto e del runtime;
   - il file tiene solo i tag che sono ancora persistenti: un tag tolto o non più persistente esce alla scrittura
     successiva.
3. **Rinomina ovunque**: la rotta di rinomina sposta la chiave nel file.
4. **IDE**: la casella «Persistente» nella scheda Tags (colonna o pannello ⚙, come i campi simili), con l'aiuto;
   i testi it/en.
5. **Validatore del progetto**: un tag calcolato (`expression`) o con generatore non può essere persistente (lo
   riscrive il runtime): avviso.
6. **Test**: Rust (salva e rilegge; scrittura rada; rinomina; tipo che non si converte); vitest (la casella).
7. **sws-validator**: una pagina o un blocco con un tag persistente scritto da uno script (un contatore che cresce): dopo
   un riavvio del runtime riparte dal valore di prima. README con «Correct if».
8. CHANGELOG, NOVITA (it/en), manuale (il capitolo dei tag).

## Dopo

Quando è in una dev sul pannello, la sessione `sws-ce` aggiunge `persistent: true` ai 4 tag `dryer.*` di CasaDomotica
(regola CasaDomotica: col sì del maintainer, con la copia di sicurezza).

## Verifica

Definition of done completa. Sul pannello o in locale: un tag persistente scritto da uno script; riavvio del runtime;
il valore torna, con il suo timestamp. Il file non cresce oltre i tag persistenti. Le scritture sul disco: al più una
ogni 10 s.
