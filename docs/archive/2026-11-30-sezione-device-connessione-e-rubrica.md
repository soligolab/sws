# La sezione «Device» dell'IDE: Connessione e Dispositivi — seme

> Nato il 30-11-2026, quando il maintainer ha aggiornato il TC620 di casa alla dev.17 dall'IDE del cloud: «quel
> "device" è un menu di cui capisco poco il senso», «all'interno della sezione device ci sono connection e ancora
> un'altra voce device».
>
> **Stato: seme — decisione.** Quando questo lavoro comincerà, il primo passo è una sessione di plan approfondita e
> dedicata, per sviscerarne tutti i dettagli. Qui ci sono il fatto e le misure del 30-11-2026, non un progetto.

## Il fatto

Nel menu di configurazione, il gruppo **«Device»** (`config.sottorami.device`, in inglese anche nel file `it.json`)
contiene, fra le altre, due voci che si confondono:

| Voce | Chiave | Cosa fa |
|---|---|---|
| **Connessione** | `config.tabs.runtime`, `RuntimeConnectionTab.tsx` | il pannello a cui l'IDE è collegato **adesso**: indirizzo (nel cloud `https://sws.soligo.net/dev/<pannello>`, dal tunnel del gateway), «Connect», deploy, aggiornamento del runtime («Fissa una versione…»), abbinamento di un pannello nuovo |
| **Dispositivi** | `config.tabs.devices`, `DevicesTab.tsx` | una **rubrica** di pannelli (T-24, Q50): etichetta, URL admin, utente; ricerca mDNS sulla rete locale. La lista sta sul server dell'IDE, in `.ambiente/dispositivi.yaml` |

- Nel cloud la rubrica è vuota: il cloud non vede la rete di casa, e i pannelli entrano con l'abbinamento.
- La rubrica serve con l'IDE in locale e più pannelli sulla stessa rete.
- «Dispositivi» è anche il nome della sezione dei dispositivi MQTT e Modbus dentro le sorgenti (`sorgenti.sezioni.dispositivi`):
  tre cose diverse con due nomi.
- «Fissa una versione…» compare solo a collegamento fatto, in fondo a «Connessione», sotto deploy, utenti e log: il
  30-11 la sessione l'ha cercato in «Install» e in «Dispositivi» prima di trovarlo.

## Le strade già visibili

1. La rubrica dentro «Connessione», come «Pannelli salvati» sotto l'indirizzo.
2. La rubrica nascosta nell'IDE del cloud (`in_cloud`), dove si usa l'abbinamento.
3. Nomi nuovi: il gruppo «Pannello», le voci «Collegamento» e «Rubrica dei pannelli»; l'aggiornamento del runtime in
   una voce sua.

Quale strada lo decide il maintainer. Vale la regola UI 2 di `CLAUDE.md` («una sezione per dato»).
