# Seme — l'azienda dal dominio della mail, e l'azienda personale che resta

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo l'idea e quello che si è misurato.

## Come è nato

L'11-12-2026 il maintainer ha messo l'utente `edp@pixsys.net` nell'azienda Pixsys del cloud. L'utente è rimasto
membro di due aziende: Pixsys e l'azienda personale con il suo nome, nata alla registrazione. Parole del maintainer:
«apri un seme per gestire questa cosa in automatico quando un utente si registra, identifica l'azienda dal dominio
della mail e se lo sposto io in una azienda chiedimi di eliminare l'azienda virtuale che hai creato».

## L'idea, in due parti

1. **Alla registrazione**: se il dominio della mail (`pixsys.net`) è quello di un'azienda che esiste, l'utente non
   riceve un'azienda personale. Entra in quell'azienda, o chiede di entrarci.
2. **Quando un amministratore aggiunge l'utente a un'azienda**: se l'utente ha un'azienda personale, la console
   chiede se eliminarla.

## Misure dell'11-12-2026

- `sws-identita/src/lib.rs`, `crea_azienda_personale`: chi si registra da solo riceve un'azienda con `personale = 1`,
  stato `in_prova`, e il tetto `registrazione::PERSONAL_PANELS`.
- La tabella `aziende` non ha un campo per il dominio. Un'azienda non dichiara oggi quali domini sono suoi.
- La pagina «People» della console mostra le aziende di un utente con una «×» per ciascuna. Non dice se l'azienda
  personale ha progetti.

## Domande da decidere

- Chi dichiara il dominio di un'azienda, e chi lo verifica. Un dominio pubblico (`gmail.com`) non deve mai valere.
- L'ingresso è automatico o chiede il sì di un amministratore dell'azienda. Con l'ingresso automatico, chiunque abbia
  una casella in quel dominio vede i progetti dell'azienda.
- Che cosa succede ai progetti e ai pannelli dell'azienda personale quando si elimina: si spostano nell'azienda
  nuova, o l'eliminazione è permessa solo se l'azienda è vuota.
- Il periodo di prova dell'azienda personale (`in_prova`) quando l'utente entra in un'azienda approvata.
