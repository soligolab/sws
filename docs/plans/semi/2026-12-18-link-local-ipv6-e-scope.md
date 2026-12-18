# Il link-local IPv6 conta «dentro» senza guardare la scheda — seme

> **Stato: seme — decisione.** Nato il 18-12-2026, dal revisore della fase L1 del piano
> [link remoto al sinottico](../2026-12-17-link-remoto-al-sinottico.md). Scritto nella fase D7.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Il contesto

- Dalla fase L1 il pannello decide «dentro» o «da fuori» con l'indirizzo della connessione:
  `netif::richiesta_esterna` (`sws-web/src/netif.rs`).
- IPv4: dentro il loopback e le sottoreti delle schede del pannello. Le schede di una VPN (`wg`, `ppp`, `tailscale`,
  `zt`, `ipsec`, `vti`, `tun` e i collegamenti punto-punto) non contano: una VPN su un'altra sottorete è «da fuori».
- IPv6: dentro il loopback e **ogni** indirizzo link-local `fe80::/10`. L'idea: un link-local non si instrada, quindi
  arriva solo da un collegamento su cui il pannello c'è.
- Il limite: un link-local arriva anche da una scheda VPN. ZeroTier e una scheda `tun` possono avere indirizzi
  `fe80::…`. Un peer che parla al pannello con il link-local attraverso la VPN risulta «dentro» e non vede il login.
  È un caso raro: serve che il client usi l'indirizzo link-local del pannello sulla VPN.

## La cura che si vede

- Il `SocketAddrV6` del peer ha uno `scope_id`: l'indice della scheda da cui arriva. `if-addrs` dà l'indice di ogni
  scheda. Un link-local è dentro solo se lo `scope_id` è di una scheda non VPN.
- Da misurare: se il server riceve davvero lo `scope_id` (con `Network=host` e con `--bridge`), e cosa arriva
  attraverso il reverse proxy.

## Da decidere

- Se chiuderlo ora o lasciarlo scritto nel manuale come limite.
