# Installare SWS su Proxmox, in un container LXC — seme

> **Stato: seme — decisione.** Nato il 06-12-2026. Richiesta del maintainer: un altro modo di installare SWS,
> specifico per **Proxmox VE**, in un **container LXC**, con uno script nello stile di
> [community-scripts](https://community-scripts.org/) (ProxmoxVE Helper-Scripts), cioè un comando solo da lanciare
> nella shell dell'host Proxmox, per esempio `bash -c "$(curl -fsSL <indirizzo dello script>)"`.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.** Qui ci sono l'idea e le misure del 06-12-2026.

## L'idea

Chi ha già un Proxmox installa SWS (runtime, gateway o IDE) in un container LXC con un comando, senza costruire
nulla a mano. Lo script fa le domande di base (numero del container, risorse, rete), crea il container Debian,
installa SWS e stampa l'indirizzo da aprire.

## Le misure di oggi

- SWS gira come immagine OCI con **podman** (`deploy/container/`, `install-container.sh`, unità Quadlet
  `sws-runtime.container`). Le immagini stanno su ghcr, per amd64 e arm64.
- `deploy/generic-linux/` esiste ma è vuoto. Un'installazione senza container (binario più unità systemd) non c'è.
- Il maintainer ha già un Proxmox di casa (vedi il seme del repository su server locale).

## Le domande per la sessione di plan

- **Che cosa si installa dentro l'LXC**: l'immagine OCI con podman rootless (podman dentro LXC chiede
  `nesting` e `keyctl`, da provare), oppure il binario con una unità systemd. Il secondo è più leggero, ma è un
  secondo modo di consegnare SWS da mantenere (CRA: un artefatto in più).
- **Quale componente**: runtime del pannello, gateway, IDE cloud, o una scelta nello script.
- **Come arriva lo script**: nel repository di SWS e servito da un indirizzo nostro, oppure proposto a
  community-scripts (hanno regole proprie di revisione e di stile). Non si lancia mai uno script scaricato senza che
  il cliente possa leggerlo: va pubblicato con la firma o l'impronta, come per le immagini.
- **Aggiornamenti**: come il container si aggiorna (il pannello già aggiorna dall'immagine; l'LXC deve fare lo stesso).
- **Dati**: dove vivono progetti e `config/` (volume, o `mp0` dell'LXC) perché sopravvivano a un nuovo container.
- **Hardware**: l'LXC non ha schermo, quindi il motore LVGL e il display non servono; vale solo per il lato web.
- **Licenza e CRA**: cosa dichiariamo per un modo di installare che non controlliamo (versione del Proxmox, del Debian).
