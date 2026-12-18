#!/usr/bin/env bash
#
# Lancia tutte le guardie che NON richiedono uno stack in ascolto.
#
# PERCHÉ ESISTE
#
# Le guardie sono quarantasette e nessuno le lanciava tutte: a fine sessione se
# ne ricordavano sei, per nome, a memoria. Una guardia che non viene lanciata è
# codice morto che dà l'illusione di una rete di sicurezza — peggio del non
# averla, perché ci si fida.
#
# Ventuno girano su file fermi (YAML, sorgenti, tabelle) e finiscono in pochi
# secondi: sono queste. Le altre ventisei vogliono un runtime in ascolto, podman
# o un dispositivo, e restano da lanciare a mano quando lo stack c'è —
# `scripts/README.md` dice quale serve quando.
#
# LA PARTE CHE SI MANTIENE DA SOLA
#
# I due elenchi qui sotto coprono per forza tutti i `check_*.sh` presenti: se ne
# compare uno nuovo che non è in nessuno dei due, questo script **fallisce**.
# Così una guardia nuova non può restare fuori in silenzio — chi la scrive deve
# dire a quale gruppo appartiene. È la stessa idea delle guardie stesse.
#
# Uso:  ./scripts/check_static.sh     (esce != 0 se una qualsiasi fallisce)
set -uo pipefail
cd "$(dirname "$0")/.."

# Girano su file fermi: nessuna porta in ascolto, nessun dispositivo.
STATICHE=(
    check_lvgl_types        # badge «L» della palette contro il motore
    check_source_kinds      # i `kind` delle sorgenti: Rust contro IDE
    check_lvgl_parity       # campi del modello contro quelli disegnati
    check_vendor_patches    # le patch al sorgente vendored sono ancora applicate
    check_licenze           # licenze di terze parti ammesse, e THIRD-PARTY-NOTICES.txt allineato a Cargo.lock e pnpm-lock.yaml
    check_templates         # tutti i template contro il runtime
    check_demo_templates    # i due gemelli "Demo Items" fra loro
    check_fixture_template  # la fixture della guardia dipendenzeComplete è quella dei template
    check_systemd_units     # trappole note nelle unit che spediamo
     # lo script host dell'immagine di boot, provato con un launcher finto
    check_synoptic_schema   # il vocabolario dato all'assistente IA contro le sue fonti
    check_session_start     # session_start.sh non deve poter perdere lavoro
    check_novita               # le Novità che finiscono nell'immagine: due lingue, voci brevi, la versione c'è
    check_off_page          # «fuori pagina»: la stessa tabella in Rust e in TypeScript
    check_nomi_thread       # i nomi dei thread stanno nei 15 caratteri che Linux mostra
    check_documenti         # le domande aperte: vivo + archivio senza buchi, rimandi che risolvono
    check_versione_progetto # chi riscrive project.yaml e chi se ne accorge (Q30)
    check_manuale_widget    # il capitolo dei widget nomina tutti i tipi della palette
    check_manuale_privacy   # il manuale pubblico non carica niente da altri host: niente Google Fonts né unpkg, CSP con gli hash
    check_password_browser  # nessuna password salvata in localStorage/sessionStorage
    check_rotte_preauth     # le rotte senza credenziali sono una lista bianca dichiarata, non una conseguenza
    check_security_docs     # security docs: complete index, the 14 requirements, citations in range, no false claim back
    check_amministrazione   # ogni rotta della console passa dalla sua guardia, e da nessun'altra parte
    check_confinamento      # chi riceve un percorso da fuori lo confina nella radice dei progetti (Q46), tutti
    check_audit_attore      # ogni azione della console di amministrazione dice chi l'ha fatta
    check_indirizzo_progetto # chi riceve l'indirizzo di un progetto passa dal risolutore che verifica l'azienda
    check_tipo_dei_valori   # un valore che entra in TagDb passa dal tipo dichiarato del tag
    check_salvataggio_muto  # un salvataggio rifiutato lo dice, invece di sparire
    check_console_salva     # nella console si scrive col pulsante, non passando su un campo
    check_quota_progetti    # chi fa nascere un progetto guarda la quota, da tutte e due le porte
    check_inoltro_identita  # dietro il gateway chi sei lo dice il gateway, non la tua intestazione
    check_pannello_confinato # il pannello di un'altra azienda non si raggiunge e non si vede
    check_container_non_si_svuota # nel cloud il progetto del container non si chiude
    check_sonda             # la sonda del dispositivo (Q52) gira con sh -s e stampa solo fatti
    check_barra_allarmi     # alarm_banner: web e LVGL selezionano gli stessi stati ISA
    check_via_di_fuga       # la via di fuga STOP del pannello resta raggiungibile
    check_i18n_parita       # web e pannello LVGL traducono lo stesso insieme di campi
    check_release_coerente  # versione, CHANGELOG e tag dicono la stessa cosa (anche su origin)
    check_i18n_ui           # l'interfaccia dell'IDE parla dal catalogo: italiano cablato per file, tetti che scendono
    check_finestra_avviso   # i pop-up del browser (alert/confirm/prompt) non tornano: tetti per file che scendono, a zero dopo F3
    check_testi_sistema     # «Ora», «sì», «N/D»: una tabella, e le due implementazioni la contengono parola per parola
    check_campi_numerici    # i campi numerici dell'editor passano da CampoNumero: il «-» da tastiera non si perde
    check_campi_password    # i campi password passano da CampoPassword: l'occhio che mostra quello che si è scritto, ovunque
    check_colori            # i colori predefiniti sono una tabella sola: creazione, pannello e template senza var(--), swatch sempre hex
    check_colori_ide        # nell'IDE niente colori esadecimali scritti a mano: passano dalle variabili del tema (stile sobrio)
    check_stile_oggetti     # lo stile di progetto degli oggetti: una tabella sola per i due motori, tipi e campi veri, nessun valore solo web
    check_predefiniti       # i predefiniti dei campi: una tabella scritta nei file (creazione e apertura), e i ripieghi web che non la contraddicono
    check_intestazioni      # CSP, nosniff, referrer e limiti per indirizzo su ogni router, e nessuno script in linea nelle pagine dell'IDE
    check_font              # l'elenco dei font: fixture, @font-face, file del browser, ttf del pannello e licenze (con i nomi riservati) coincidono
    check_quadlet           # i quadlet portano la loro versione, cambiano solo alzandola, viaggiano nell'immagine e --solo-unita li sa riscrivere
    check_gateway_immagine  # Image= e --gateway-immagine del quadlet del VPS sulla stessa immagine
    check_stato_viewer      # quello che il viewer LVGL deve ricordare passa da cartella_stato(): dentro il container $HOME non è montato
    check_pota_incremental  # la potatura della cache incrementale toglie solo le cartelle vecchie: mai deps, mai aarch64, mai sotto una compilazione
    check_tipi_scalari      # i tipi delle variabili (D5) sono una tabella sola: fixture, tipo.rs, tipiScalari.ts, select e validatore d'accordo
    check_tag_refs          # i campi-tag scalari di un oggetto: la stessa lista in Rust e in TS
    check_segreti           # i sette campi segreti: tabella sola, project.yaml a elenco chiuso, niente token nei log, template puliti
    check_libreria_simboli  # la libreria di simboli SCADA è quella del generatore: formato, materiali, parti, etichette
    check_icone_strumenti   # le icone di Strumenti: una per tipo della palette, nessun doppione, niente emoji né colori cablati
    check_catalogo          # il catalogo dei dispositivi: JSON validi, include risolti, formati e bit sensati, due lingue, immagini leggere
    check_etichette_container check_unita_scelte
    check_base              # il runtime parte dall'immagine base fissata al digest: niente apt-get nei Containerfile del runtime
    check_schema_tls        # http/https non si scrive a mano: controllo di salute, browser del pannello, installer e ripiego del viewer sanno stare in tutti e due
)

# Vogliono uno stack in ascolto, podman o un dispositivo: a mano, non qui.
# (Elencate perché il controllo di copertura sotto possa vederle.)
CON_STACK=(
    check_ack_reason check_database_mgmt check_deploy_preserve check_deploy_caldo check_discover
    check_e2e check_f7 check_f76 check_f8 check_multiselect_drag
    check_project_write_safety check_spa_autoreload check_viewer_layout
    check_wysiwyg check_no_admin check_istantanea check_soft_edge check_fuori_pagina_lvgl
    check_simboli_lvgl check_contrasto check_tipo_scrittura check_ricette check_mqtt_topic_vuoto check_chiave_host check_connessione_remota
    check_target_progetto check_primo_utente check_segreti_e2e check_git_progetto check_luce_lvgl check_manuale_sito check_fade_raster check_forme_lvgl check_ide_quieto check_allarmi_ricarica
    check_tubo_segue_lvgl check_mcp check_accesso_lvgl check_pezzi_lvgl
    check_llx_plugin        # the built LogicLab plugin (needs podman): build_llx_plugin.sh runs it
)

# ── nessuna guardia resta fuori in silenzio ───────────────────────────────────
# Il confronto è dentro bash, senza pipe, e non è un vezzo: `printf ... | grep
# -qx` qui accusava una guardia **a caso** a ogni giro. `grep -q` esce al primo
# match, `printf` muore di SIGPIPE mentre sta ancora scrivendo (141), e
# `set -o pipefail` — due righe più su — propaga quel 141 come fallimento della
# pipeline. Misurato il 14-09-2026: 11 falsi positivi su 40 giri, ogni volta su
# guardie diverse, tutte regolarmente classificate. Una guardia che accusa a caso
# è peggio di nessuna guardia: insegna a rilanciare finché non è verde.
elenco=" ${STATICHE[*]} ${CON_STACK[*]} "
note=""
for f in scripts/check_*.sh; do
    n="$(basename "$f" .sh)"
    [ "$n" = "check_static" ] && continue
    [[ "$elenco" == *" $n "* ]] || note="$note $n"
done
if [ -n "$note" ]; then
    echo -e "\033[31m✗\033[0m guardie non classificate:$note"
    echo "    Aggiungile a STATICHE o a CON_STACK in $0 — una guardia che nessuno"
    echo "    lancia è codice morto che dà l'illusione di una rete di sicurezza."
    exit 1
fi

# ── e ora lanciale ────────────────────────────────────────────────────────────
falliti=()
for n in "${STATICHE[@]}"; do
    printf '\033[1m── %s ──\033[0m\n' "$n"
    if "./scripts/$n.sh"; then
        echo
    else
        echo -e "\033[31m   ($n è uscito con $?)\033[0m\n"
        falliti+=("$n")
    fi
done

echo "════════════════════════════════════════════════════════════════════"
if [ ${#falliti[@]} -gt 0 ]; then
    echo -e "\033[31m${#falliti[@]} guardie su ${#STATICHE[@]} fallite: ${falliti[*]}\033[0m"
    exit 1
fi
echo -e "\033[32mtutte e ${#STATICHE[@]} le guardie statiche verdi.\033[0m"
echo "    (le altre ${#CON_STACK[@]} vogliono uno stack in ascolto — vedi scripts/README.md)"
