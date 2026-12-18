# Gli utenti LDAP da fuori la rete del pannello — seme

> **Stato: seme — decisione.** Nato il 18-12-2026, dai punti aperti delle fasi L1 (chi ha implementato e il revisore)
> del piano [link remoto al sinottico](../2026-12-17-link-remoto-al-sinottico.md). Scritto nella fase D7.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Il contesto

- Dalla fase L1 (18-12-2026) un pannello chiede il login a chi arriva **da fuori** le sue reti (VPN su un'altra
  sottorete, Internet, schermo remoto del cloud). Entra solo un utente con la spunta «Accesso remoto»
  (`remote_access` in `users.yaml`). L'Admin nato all'abbinamento entra sempre.
- Gli utenti del dominio aziendale entrano con LDAP (piano `2026-11-21-p6-2fa-e-ldap`): il login prova prima
  `users.yaml`, poi l'Admin del dispositivo, poi `ldap_auth::login_via_ldap` (`router.rs`, funzione `login`).
- Un utente LDAP **non ha una spunta**: non sta in `users.yaml`. Da fuori `rifiuto_da_fuori` lo rifiuta sempre,
  con il messaggio «questo utente non ha l'accesso remoto».

## Cosa misurare quando il lavoro parte

- Quanti clienti usano LDAP sui pannelli, e se chiedono l'accesso da fuori.
- Cosa legge oggi `ldap_auth` dalla directory (gruppi? attributi?) e cosa scrive in sessione.

## Le strade che si vedono

1. **Un gruppo LDAP** nella configurazione LDAP del progetto (per esempio `sws-accesso-remoto`): chi ne fa parte
   entra anche da fuori. Il gruppo si legge a ogni login.
2. **Una spunta per tutto LDAP** nella configurazione: tutti gli utenti del dominio entrano da fuori, oppure nessuno.
3. **Niente**: LDAP resta solo per la rete locale. Da fuori servono utenti di `users.yaml`. È la regola di oggi, va
   solo scritta nel manuale come scelta.

## Da decidere

- Quale strada. Con la strada 1: il nome del gruppo, e cosa succede a una sessione aperta quando l'utente esce dal
  gruppo (la spunta di `users.yaml` si rilegge a ogni richiesta, il gruppo LDAP no).
