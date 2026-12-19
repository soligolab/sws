# Seme — le prove vitest che scadono sotto carico (19-12-2026)

> Seme, non piano. Quando qualcuno lo prende in mano, prima una sessione di plan.

## L'idea

Nei controlli completi del 18-12-2026 alcune prove vitest hanno superato il limite di 5 s, ma solo quando `cargo test`
girava nello stesso momento sul portatile (4 core):

- Z2: `symbolEditor.test.tsx` (anche in D1, riga 342);
- D1: `symbolGalleryKind.test.tsx:87`;
- Z4: `controlPanel.test.tsx`;
- Z5: `symbolGalleryKind.test.tsx`.

Da sola, e nel secondo giro completo, ogni prova è verde. Non è un difetto del codice, ma un giro rosso costa un
secondo giro completo (4491 prove, alcuni minuti) e fa dubitare di un risultato buono.

La fase D7 ha già dato più tempo a `symbolEditor.test.tsx`. Le strade per le altre:

1. un `testTimeout` più alto per tutto vitest (per esempio 15 s), in `vite.config.ts`;
2. un tempo più alto solo per i file pesanti (editor dei simboli, galleria, pannello di controllo);
3. i workflow che non lanciano `cargo test` e vitest insieme.

## Le misure di adesso

Portatile `ut1-HP-EliteBook-850-G6`, 16 GB di RAM, 4 core. Vitest: 422 file, 4491 prove. Log in
`tmp/lavoro-notte/Z2-*.log`, `D1-rev-*.log`, `Z4-*.log` e `Z5-*.log` (solo su quella macchina).

## Da decidere

Quale strada, e se la 3 diventa una regola dei workflow. Quando il lavoro comincia, serve una sessione di plan.
