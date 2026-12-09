# La dev.36: i punti aperti della registrazione, e l'aspetto di menù e console

> **Stato: fatto, archiviato il 09-12-2026.** Uscito nella dev.36 (`e6e7af42`), aggiornata sul gateway l'08-12; journal a
> 12 mesi applicato l'08-12; caselle `privacy@` e `security@` attive dal 09-12. Resta una sola azione del maintainer, fuori
> dal codice: il limite di pannelli per gli spazi personali nati con la dev.35, dalla console.

## Le decisioni del 07-12-2026

1. **Approvazione prima dell'accesso** (fatta, `fa1bff64`).
2. **Limite pannelli**: chi si è iscritto da sé abbina 1 pannello; il secondo è rifiutato con un messaggio. Il numero si
   alza dalla console. Le aziende create dalla console restano senza limite.
3. **Rifiuta**: cancella account e azienda personale e manda un'e-mail breve. L'indirizzo può iscriversi di nuovo.
4. **Promemoria**: un'iscrizione in attesa da 3 giorni genera un'e-mail all'amministratore. Niente si cancella da sé.
5. **Logo**: la scritta segue il tema.
6. **Console**: il riquadro «In attesa» in testa, con Approva e Rifiuta.
7. **Menù e console** (console di piattaforma, menù e barra in alto): il difetto è estetico. Si scrive il codice e il
   maintainer guarda dal vivo.
8. **VPS, con l'aggiornamento**: applicare `deploy/vps/sistema/90-sws-journal.conf` (sì del maintainer).
9. **Registrazione**: resta aperta con la dev.35 fino alla dev.36.

## Del maintainer

- Creare `privacy@soligo.net` e `security@soligo.net`, e provarle prima della build.
