# Il modulo Energia — piano (dal seme del 01-11-2026)

> **Stato: piano, pronto** (05-12-2026). Nato come seme il 01-11-2026 (il testo del seme è in fondo, «Il seme»); la
> sessione di plan del 05-12-2026 ha preso le decisioni qui sotto. Il maintainer: «l'ideale sarebbe avere un componente
> globale in cui inserisco tutti i generatori, utilizzatori e moduli bidirezionali […] il risultato deve essere qualcosa
> che mi dia una visibilità sui consumi di casa divisi per utilizzatori».

## Contesto

**La concorrenza** (05-12-2026): Home Assistant Energy configura dei **ruoli** (rete con prelievo e immissione, fotovoltaico,
batteria con carica e scarica, dispositivi singoli); i dispositivi sono la ripartizione del consumo della casa, e il
resto è «untracked». Lavora su contatori cumulativi e su statistiche orarie. Sense ed Emporia mettono in evidenza il
consumo di fondo («always on», quasi un quarto dei consumi secondo Sense). Ignition non ha un modulo: si costruisce a
mano. OpenEMS è un EMS vero (comanda la batteria): va oltre la visibilità.

**CasaDomotica** (inventario del 05-12-2026): 9 elettrodomestici con potenza (W) e contatore (kWh) propri (prese Zigbee,
Tuya, Tasmota: `plug.*`, `sandokan`, `heat_pump`, `printer_plug`), 2 sottocontatori di rack (`upstairs_meter`,
`garage_meter` bidirezionale), l'inverter ZCS (`inverter.main.grid_power` + prelievo / − immissione, `load_power`,
`pv_power`, `battery_power`, i contatori `energy_*_today` e `_total`). Nessun contatore generale a parte l'inverter. Lo
storico tiene 30 giorni. Gli script `zigbee_plugs` e `zigbee_plugs_midnight` fanno a mano «oggi» per tre prese.

**Il codice** (05-12-2026): la media dello storico è pesata nel tempo (dal 28-11) e `tratti()` dà già i segmenti per un
integrale, ma non c'è somma né integrale; i bucket sono allineati all'epoch, non al giorno locale; report a finestra
mobile; `bar_chart` e `pie_chart` solo valori vivi. Il fuso è quello del processo (`chrono::Local`, quadlet
`Timezone=local`); i tag persistenti (05-12-2026) ci sono.

## Le decisioni del maintainer (05-12-2026)

1. **Ruoli e albero.** Rete (bidirezionale), Produzione (fotovoltaico), Accumulo (batteria, bidirezionale) e gli
   Utilizzatori in un **albero** con i sottocontatori. Il consumo della casa si calcola dai ruoli (o da un tag di carico
   casa, se c'è); **«non attribuito»** = nodo − somma dei figli, a ogni livello.
2. **Il dato**: il contatore cumulativo (kWh) se c'è, con la differenza e gli azzeramenti; se no l'integrale della
   potenza nel tempo (valore tenuto, vuoto massimo). L'IDE propone il contatore dello stesso dispositivo.
3. **La vista**: un **oggetto di pagina «Energia» pronto**: totali, barre per periodo con ◀ ▶ e il periodo prima,
   ripartizione per utilizzatore con «non attribuito», flusso. Prima il web, poi LVGL.
4. **La grana**: **il minuto**, con una **politica di compattazione**: i minuti per N giorni (default 365), poi le ore,
   per sempre. Somme esatte: compattare toglie il dettaglio dentro l'ora, non cambia i totali.

## Fase 1 — Il motore, la configurazione, i tag (una dev)

1. **Modello** (`sws-core/src/project.rs`, `Project.energy: Option<EnergyConfig>`):
   - `grid`: `power_tag` (segno: + prelievo), `import_counter`, `export_counter` (tutti facoltativi, almeno uno);
   - `production[]` e `storage[]`: `id`, `name`, `power_tag`, i contatori (per l'accumulo carica e scarica);
   - `house_power_tag` facoltativo (per esempio `inverter.main.load_power`): se manca, casa = prelievo − immissione +
     produzione − carica + scarica;
   - `consumers[]`: un albero di nodi `{ id, name, power_tag?, counter_tag?, children[] }`; un nodo senza tag è un gruppo;
   - `retention.minute_days` (default 365), `max_gap_s` (default 900).
2. **Il motore** (`sws-web/src/energy/`, compito per progetto come lo storico; non sulle istanze IDE):
   - per elemento un accumulatore: contatore → differenza con gli azzeramenti (un valore più piccolo = ripartenza);
     potenza → `E += P_tenuta × Δt` a ogni aggiornamento e a un battito di 10 s, fermo oltre `max_gap_s` o con
     qualità Bad; i secondi coperti per la **copertura**;
   - **un database suo** `energy.db` nella cartella del progetto (SQLite, fuori dalla ritenzione dello storico, il
     deploy lo conserva, in `.gitignore`): `minute(element, start_ms, kwh_in, kwh_out, covered_s)` e
     `hour(element, start_ms, …)`; il minuto corrente si chiude al cambio di minuto;
   - la **compattazione** una volta al giorno: i minuti più vecchi di `minute_days` diventano ore (somme) e si tolgono;
   - i totali per periodo **nel fuso del pannello** con l'ora legale (un giorno di 23, 24 o 25 ore): un aiuto comune
     per «inizio del giorno / del mese» al posto dei tre privati di oggi (`ritenzione.rs`, `report/mod.rs`,
     `aggiornamento_finestra.rs`).
3. **I tag esposti**, di sola lettura, come i tag di diagnostica delle sorgenti: per ogni elemento e nodo
   `energy.<id>.power`, `.today`, `.yesterday`, `.month`, `.last_month`, `.year`; per la casa anche
   `energy.house.unattributed_today`, e `energy.self_consumption_today` / `energy.self_sufficiency_today` (%). Così
   kpi_tile, testi, gauge, allarmi, script e LVGL funzionano subito.
4. **API**: `GET /api/energy/series?node&from&to&grain=minute|hour|day|month|year`, `GET /api/energy/breakdown?node&from&to`
   (i figli e «non attribuito»), `GET /api/energy/status` (elementi, copertura degli ultimi 7 giorni); le gemelle
   `/api/remote/…` per l'IDE del cloud (pannello collegato).
5. **IDE**: Configurazione → Progetto → **Energia** (sul modello della scheda Report): le sezioni Rete, Produzione,
   Accumulo, Casa, e l'albero degli Utilizzatori (aggiungi, sposta, raggruppa); i tag dall'albero dei tag; per una
   potenza, la proposta del contatore dello stesso dispositivo (`plug.tv.power` → `plug.tv.energy`); accanto a ogni
   riga la potenza viva e «oggi»; la politica di compattazione.
6. **Validatore del progetto**: un tag che non esiste, un nodo che compare due volte, unità non W/kW/Wh/kWh (avviso).
7. **Test**: l'integrale (valore tenuto, vuoto massimo, Bad), il contatore (azzeramento), il giorno con l'ora legale,
   la compattazione (le somme restano), «non attribuito».

## Fase 2 — L'oggetto «Energia» (web)

- Un tipo di oggetto `energy_view` con le schede **Oggi / Giorno / Mese / Anno** e ◀ ▶: le barre (minuti raggruppati
  per un giorno, giorni per un mese, mesi per un anno), impilate per utilizzatore, con la barra fantasma del periodo
  prima; la ripartizione (elenco o torta) con «non attribuito»; le tessere dei totali (consumo, prelievo, immissione,
  produzione, autoconsumo, autosufficienza); il flusso rete-fotovoltaico-batteria-casa con le potenze vive.
- Il nodo di partenza è una proprietà (la casa, o un gruppo); un clic su una barra o su un utilizzatore scende.
- WYSIWYG nell'editor con i dati veri (regola UI 1). Il validatore: una pagina «Energy» con contatori finti
  (`generator`). I gemelli `demo-items-web`/`-lvgl` (guardia `check_demo_templates.sh`).

### Fase 2 — fatta il 06-12-2026 (ramo `feat/energy-view`)

Quello che c'è, e dove la realizzazione si scosta dal testo sopra:

- `energy_view` (`components/EnergyView.tsx`, la parte pura in `canvas/energyViewModel.ts` con 13 test): i pulsanti
  **Giorno / Mese / Anno** e un pulsante **Oggi** che torna al periodo corrente, al posto di una scheda «Oggi»; il
  giorno mostra le ore, il mese i giorni, l'anno i mesi. Il periodo prima è un contorno tratteggiato sopra la barra.
- La ripartizione è un **elenco** con la barretta della percentuale, non una torta: si legge anche stretta e porta il
  clic per scendere nell'albero. La torta, se serve, è un punto della fase 3.
- Le tessere sono della casa (i ruoli); sotto un gruppo resta il Consumo del gruppo. Rotta nuova
  `GET /api/energy/summary` (e la remota), con la regola di autoconsumo e autosufficienza comune ai tag
  (`energy::self_use`).
- Il flusso dice la direzione a parole (Rete · Prelievo / Immissione, Batteria · Carica / Scarica) oltre alla freccia.
- Solo web: `WEB_ONLY = {"energy_view"}` in `check_demo_templates.sh`; il modello LVGL legge i 5 campi senza usarli,
  per la guardia di parità. I gemelli hanno la pagina «Energia» (`demo_p5`) con una sezione energia finta; il
  validatore il gruppo «Energy» con `v_p11`.
- Una lingua dei contenuti vuota (l'editor la dà così) faceva cadere `Intl` e la pagina: `locale()` ripiega su `en`.

## Fase 3 e oltre (dev separate, piano breve ciascuna)

LVGL per `energy_view` (**fatto il 15-12-2026**, senza il flusso: piano
[2026-12-15-energy-view-lvgl](2026-12-15-energy-view-lvgl.md)); il report con periodi di calendario e una sezione energia; le tariffe (F1/F2/F3, costi);
«ricalcola dallo storico»; il consumo di fondo (minimo notturno), i cicli degli elettrodomestici e la notifica «finito»;
il limite di potenza del contratto. Le domande del seme che restano (tariffe, fase 4) si fanno al loro piano.

## CasaDomotica

Niente cambia da solo: la sezione `energy` è nuova. A fine fase 1 la sessione propone al maintainer la configurazione
della casa (rete e accumulo dall'inverter, le 9 prese, i due rack con le loro prese sotto) e, col suo sì, la mette con
la copia di sicurezza. Gli script `zigbee_plugs_midnight` e i `*.energy_today` a mano diventano superflui: si tolgono
solo col sì.

## Verifica

Definition of done completa per ogni fase. Fase 1: su un progetto di prova con generatori di potenza e un contatore,
`energy.<id>.today` cresce come l'integrale atteso; un riavvio non perde il contatore; la compattazione di un giorno
finto lascia uguali i totali. Fase 2: l'oggetto sul web, nell'editor e nel viewer, con i dati di CasaDomotica (una
copia) sul pannello.

---

## Il seme (01-11-2026), materiale di partenza


> **Stato: seme — decisione.** Nato il 01-11-2026 dalla domotica di CasaDomotica; il maintainer ha chiesto di
> salvarlo come seme da riprendere più avanti. Contiene già un'analisi ampia (l'esistente misurato, una specifica
> proposta, le funzioni accessorie, le fasi) e sei domande aperte in fondo.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli**: prima le risposte alle sei domande, poi una nuova misura del codice (le righe citate qui
> invecchiano), e solo allora modello dati, nomi YAML, migrazioni e rami. La specifica qui sotto è materiale per
> quella sessione, non un piano d'esecuzione.

## L'idea, con le parole del maintainer

«Visto che sws lo sto usando per la domotica, pensavo di introdurre delle funzioni speciali per esempio per gestire
l'energia a partire dal dato istantaneo di consumo di un dispositivo. Qualcosa in cui inserisco un numero a piacere
di tag in ingresso e mi fornisca i dati di energia consumata per periodo di ciascuno e di gruppi di essi, aiutami a
definire bene le specifiche e tutte le funzioni accessorie o aggiuntive.»

## Cosa c'è oggi (misurato il 01-11-2026)

| Pezzo | Stato | Dove |
|---|---|---|
| Storico | SQLite/Postgres/ODBC; registra **al cambiamento** con banda morta e intervallo minimo, mai a periodo fisso; ritenzione per giorni o righe, **nessun riassunto** (rollup) | `sws-historian/src/sqlite.rs:67-89`, `registry.rs:44-75`, `ritenzione.rs` |
| Aggregati | `aggregate_samples` dà min, max, avg, first, last, count per bucket; **avg per campione, non pesata nel tempo**; bucket allineati all'epoch, **non al giorno locale**; nessuna somma né integrale | `sws-historian/src/lib.rs:504-530` |
| API storico | `/api/history/:tag?bucket_ms`, `/stats` (per campione), `/xy`, `/export` CSV | `sws-web/src/router.rs:3502-3752` |
| Tag calcolati | `expression` Python **senza stato**, ricalcolata a ogni aggiornamento; i derivati non si concatenano | `sws-runtime/src/main.rs:932-1015` |
| Script globali | `Interval`/`Cron`, `delta_ms()` e `state` — oggi l'unico posto dove scrivere a mano un integratore, ma `state` **si perde al riavvio** | `sws-web/src/global_scripts.rs`, `sws-pyscript/src/lib.rs:175-201` |
| Valori dei tag | **nessuna persistenza**: al riavvio valore iniziale e qualità Uncertain | `sws-core/src/project.rs:355` |
| Report | turno/giorno/settimana/mese a **finestra mobile** che finisce all'ora di generazione; solo min/max/media/conteggio | `sws-web/src/report/` |
| Widget | solo `trend` interroga bucket; `bar_chart` mostra valori vivi; nessun widget per periodo | `TrendCanvas.tsx:448`, `SvgCanvas.tsx:5510` |
| Allarmi | soglie su un tag vivo; nessuna soglia su un totale di periodo | `sws-core/src/alarm.rs` |
| Home Assistant | mappa stato o attributo su tag; nessuna conoscenza di energia/potenza | `sws-plugin-homeassistant/src/lib.rs` |

**Conseguenza**: l'energia non si può ricavare bene dalle funzioni di oggi. La media per campione di uno storico
«al cambiamento» è sbilanciata: un carico fermo a 0 W per sei ore e acceso a 2000 W per dieci minuti, con 3 campioni
fermi e 40 accesi, fa una media sbagliata di un ordine di grandezza. Serve un integrale **nel tempo**, con il valore
tenuto fra un campione e l'altro.

## Il cuore: il contatore di energia

Una sezione nuova del progetto, **Energia**, con tre oggetti: **contatori**, **gruppi**, **tariffe**.

### Il contatore (uno per tag d'ingresso, quanti se ne vuole)

| Campo | Significato |
|---|---|
| `id`, `nome` | come gli altri oggetti del progetto |
| `tag` | il tag d'ingresso |
| `modo` | **`potenza`**: il tag è una potenza istantanea (W o kW) e si **integra**; **`contatore`**: il tag è già un'energia cumulativa (kWh di uno Shelly, di un contatore Modbus) e si fa la **differenza**, gestendo azzeramenti e giri |
| `unita` | W, kW (potenza) o Wh, kWh (contatore), con fattore di scala; proposta automatica dall'`unit` del tag |
| `verso` | `consumo`, `produzione` (fotovoltaico) o `bidirezionale` (il punto di scambio: positivo prelievo, negativo immissione; due totali separati) |
| `vuoto_massimo` | oltre quanto tempo senza dati smettere di integrare (proposta: 15 min); il buco si segna, non si inventa |
| `gruppo` | il gruppo padre (vedi sotto) |
| `etichette` | categorie trasversali: illuminazione, clima, cucina… |
| `tariffa` | quale tariffa applica, se diversa da quella del gruppo |

**Come integra.** Nel runtime, non nello storico: a ogni aggiornamento del tag e a un battito fisso (proposta: 10 s),
`E += P_tenuta × Δt`. Si usa il valore **tenuto** dall'ultimo campione, la stessa semantica della registrazione «al
cambiamento» con banda morta. Qualità Bad o buco oltre `vuoto_massimo` → non si integra, e il periodo porta una
**copertura** (percentuale del tempo con dati buoni) che lo dice.

**Dove salva.** Una tabella sua, separata dallo storico e fuori dalla sua ritenzione:
`energia(contatore, inizio_quarto_d_ora, kwh, kwh_immessa, secondi_coperti)`. Il **quarto d'ora** è la stessa grana
dei contatori elettronici italiani; ore, giorni, mesi e anni si ottengono sommando quarti d'ora **nel fuso
locale**, con l'ora legale giusta (un giorno ha 92, 96 o 100 quarti). Sono circa 35.000 righe l'anno per contatore:
si tengono per sempre.

**Il riavvio.** L'accumulatore del quarto d'ora corrente si salva ogni minuto e allo spegnimento. Il tempo a runtime
spento è un buco, con la copertura che lo dice. In modo `contatore` il buco non c'è: la differenza al riavvio
recupera tutto.

**Ricostruire dal passato.** Se il tag ha lo storico, un bottone **«Ricalcola dallo storico»** riempie i quarti d'ora
all'indietro con lo stesso integrale. Su CasaDomotica, con 540 MB di storico, un contatore nuovo nasce già con mesi
di dati.

### I gruppi

- Un **albero** (Casa → Piano terra → Cucina → Forno): un contatore sta in un gruppo solo, così le somme non
  contano due volte.
- Un gruppo può avere un **contatore proprio** (il generale sulla linea, il sottoquadro). Allora il gruppo mostra
  anche **«non attribuito»** = proprio − somma dei figli: è quanto consuma la casa che nessun contatore vede, e di
  solito è la scoperta più utile.
- Le **etichette** danno il secondo taglio (tutta l'illuminazione, tutto il clima), senza toccare l'albero.

### I tag che il contatore espone

Ogni contatore e ogni gruppo pubblica tag di sola lettura, per esempio `energia.cucina.oggi`, `.ieri`, `.mese`,
`.mese_scorso`, `.anno`, `.totale`, `.potenza` (per un gruppo, la somma dei figli), `.costo_oggi`, `.costo_mese`.
Così **tutto quello che c'è già funziona subito**: `kpi_tile`, `text`, `gauge`, `bar_chart` vivo, gli allarmi a
soglia, gli script, LVGL compreso. Restano utilizzabili nelle espressioni.

## Le funzioni accessorie

Divise per quanto valgono in una casa; le prime due stanno nella fase 1 e 2, le altre sono da scegliere.

### A. Vedere (fase 2)
1. **Barre per periodo**: le ore di un giorno, i giorni di un mese, i mesi di un anno, con navigazione ◀ ▶ e il
   **confronto col periodo prima** (barra fantasma). Impilate per figli del gruppo. Si propone una modalità
   «storico per periodo» di `bar_chart`, con lo stesso disegno su web e LVGL.
2. **Ripartizione**: la torta o la tabella dei figli di un gruppo nel periodo scelto (`pie_chart` e `table` in
   modalità periodo), con «non attribuito» come fetta.
3. **Pagina Energia pronta**: un bottone che genera la pagina dal modello (totali, barre, ripartizione, potenza
   istantanea), da ritoccare come ogni altra pagina.
4. **Report**: una sezione energia nei report programmati, con **periodi da calendario** (ieri, la settimana
   scorsa, il mese scorso) e non finestre mobili; esportazione CSV/XLSX dei quarti d'ora.

### B. Costi (fase 3)
5. **Tariffe**: prezzo unico; **fasce F1/F2/F3** dell'ARERA con le festività; prezzo dell'energia immessa; quota
   fissa mensile facoltativa. Costo per contatore, gruppo e periodo.
6. **Fotovoltaico**: produzione, prelievo, immissione, **autoconsumo** = produzione − immissione, e
   **autosufficienza** % = autoconsumo / consumo.

### C. Proteggere (fase 4)
7. **Limite di potenza del contratto** (i 3 kW di casa, con la tolleranza del contatore): avviso quando la potenza
   del generale resta sopra soglia per N secondi, prima che il contatore stacchi.
8. **Distacco carichi**: un elenco di carichi con priorità; sopra il limite si spegne il meno importante scrivendo
   il suo tag, e si riaccende quando torna il margine, con un tempo di guardia per non farli ballare.
9. **Picco del quarto d'ora**: il massimo di potenza media per periodo, utile per scegliere la potenza del
   contratto.

### D. Capire (fase 4)
10. **Consumo di fondo**: il minimo notturno di ogni giorno (proposta: media fra le 2 e le 5), con la sua tendenza:
    il frigorifero che invecchia, la presa dimenticata.
11. **Cicli degli elettrodomestici**: inizio e fine riconosciuti da soglia di potenza e durata minima; kWh e durata
    di ogni ciclo, numero di cicli, e **la notifica «lavatrice finita»** tramite le notifiche che ci sono già.
12. **Anomalie**: oggi rispetto alla media dello stesso giorno della settimana; un carico acceso molto più a lungo
    del solito.
13. **Previsione**: a fine mese, al ritmo attuale, X kWh e Y €; allarme su un **budget** mensile.
14. **Soglie sui totali**: allarmi su `.oggi` o `.mese` sopra una soglia, con gli allarmi esistenti.

## L'interfaccia nell'IDE

- **Configurazione → Energia**, tre schede: **Contatori** (si scelgono i tag dall'albero, anche più insieme; unità
  e modo proposti dal tag; potenza viva e «oggi» accanto a ogni riga), **Gruppi** (albero con trascinamento),
  **Tariffe**.
- Il controllo che si vede subito: per ogni contatore la copertura degli ultimi 7 giorni e il bottone «Ricalcola
  dallo storico».
- API: `GET /api/energia?contatore|gruppo|etichetta&da&a&grana=15m|h|g|mese|anno` (fuso del progetto), più l'elenco
  e lo stato dei contatori.

## Dove nasce l'errore, detto chiaro

- Integrare una potenza campionata «al cambiamento» con banda morta sbaglia di poco sui carichi stabili e di più su
  quelli che variano veloci. **Quando il dispositivo ha un contatore cumulativo** (Shelly `aenergy.total`, i
  contatori Modbus), il modo `contatore` è più preciso: l'IDE lo suggerisce quando trova un tag in Wh/kWh dello
  stesso dispositivo.
- La copertura si mostra sempre: un totale con il 70 % di copertura non deve sembrare vero.

## Le fasi proposte

| Fase | Contenuto | Esito visibile |
|---|---|---|
| 1 | contatori (potenza e contatore), quarti d'ora salvati, riavvio, ricalcolo dallo storico, gruppi con «non attribuito», tag esposti, API, Configurazione → Energia | `kpi_tile` con «oggi» e «mese» su CasaDomotica |
| 2 | barre per periodo, ripartizione, pagina pronta, sezione nei report, parità LVGL | la pagina Energia di CasaDomotica |
| 3 | tariffe F1/F2/F3, costi, fotovoltaico e autoconsumo | € al giorno e al mese |
| 4 | limite di potenza e distacco carichi, picco, consumo di fondo, cicli, anomalie, previsione | scelte dal maintainer |

CasaDomotica: per la regola del 16-10-2026 ogni fase entra anche lì, con i dispositivi veri di casa.

## Domande per il maintainer

1. **Cosa misura oggi casa tua?** Potenza istantanea per dispositivo (prese Shelly, Zigbee)? Contatori cumulativi?
   Un contatore sul **generale** (Shelly EM o simili)? Fotovoltaico, accumulo?
2. **Gruppi**: basta l'albero, o servono subito anche le etichette trasversali?
3. **Riavvio**: il buco a runtime spento si lascia come buco (proposta), o si stima col valore di prima?
4. **Tariffa**: prezzo unico, fasce F1/F2/F3, o prezzo orario (PUN)?
5. **Fase 4**: quali delle funzioni C e D vuoi, e in che ordine? Il distacco carichi scrive sui dispositivi: è
   quella con più responsabilità.
6. **Grana**: il quarto d'ora va bene, o vuoi il minuto per vedere i cicli più fini (60 righe/ora per contatore)?
