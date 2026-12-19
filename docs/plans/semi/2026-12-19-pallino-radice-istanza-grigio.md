# Seme — il pallino grigio sulla radice di un'istanza (19-12-2026)

> Seme, non piano. Quando qualcuno lo prende in mano, prima una sessione di plan.

## L'idea

Nell'albero dei tag dell'IDE, la radice di un'istanza (per esempio `EnergyMeterMain`, il 2300 del TC620) ha un pallino
scuro, quasi nero nel tema scuro. Le sue foglie hanno il pallino verde. Il maintainer l'ha visto il 19-12-2026,
collaudando la messa in servizio, e l'ha letto come un'anomalia.

Non lo è: una radice di istanza non ha un valore (ce l'hanno le foglie), quindi non ha una qualità. Senza qualità
`colorePallino` (`sws-editor/src/editor/RigaTagLive.tsx`) usa il grigio `--brand-surface-2` (`#334155`), lo stesso di
«non attivo». Il segno è corretto in codice, ma si legge come «spento».

Il tooltip della riga dice «Nessun riferimento trovato»: è il tooltip dell'uso del nodo (nessuna pagina, allarme,
espressione o script lo usa ancora), non del pallino.

## Le strade

1. Nessun pallino sulla radice di un'istanza.
2. Un pallino con la qualità peggiore delle foglie.
3. Un pallino vuoto (contorno), diverso dal grigio pieno di «non attivo».

## Le misure di adesso

- Il pallino ha 6 px di diametro.
- Difetto estetico, nessun effetto sui dati. Il collaudo MS-4 su TC620 è passato lo stesso.

Quando questo lavoro comincerà, servirà una sessione di plan approfondita.
