#!/usr/bin/env bash
#
# Le rotte raggiungibili SENZA credenziali sono una lista bianca, non una
# conseguenza.
#
# PERCHÉ ESISTE
#
# Fino al 06-10-2026 il router completo lasciava pre-auth tutto il ciclo di
# vita del progetto: creare, aprire, rinominare, cancellare e caricare un
# progetto, più `/api/fs/browse-dirs` e `/api/fs/mkdir`, che navigano il
# filesystem. Non era una svista: la WelcomeScreen chiamava quelle rotte prima
# che un token potesse esistere, perché su un IDE non c'era nessun login da
# superare. Il prezzo era scritto in un commento e nessuno lo rileggeva.
#
# Con l'archivio delle identità quel vincolo è caduto e il gruppo è passato
# dietro `require_auth`. Ma una cosa spostata una volta torna indietro da sola:
# basta un endpoint nuovo che "serve prima del login", aggiunto in fretta nel
# gruppo sbagliato, e il buco si riapre senza che nessuno lo decida.
#
# COSA VERIFICA
#
#   1. i gruppi aperti dei tre router (`open` del router completo e della
#      porta del viewer, `aperte` della porta di gestione dei pannelli)
#      contengono SOLO le rotte dichiarate qui sotto;
#   2. le rotte del ciclo di vita del progetto NON sono nel gruppo `open`;
#   3. `/api/fs/browse-dirs` e `/api/fs/mkdir` non sono pre-auth;
#   4. il pannello di controllo (`control_panel/mod.rs`, montato nei tre
#      router) ha aperte solo le sue due rotte dichiarate, e tutto il resto
#      dietro la sessione di servizio. Fino al 18-11-2026 questa guardia non lo
#      vedeva: stava in un altro file, dentro un `.merge` (CRA, sessione 3).
#   5. i testi legali e la registrazione del gateway;
#   6. i gruppi aperti del gateway e del tunnel (`gateway_aperto`,
#      `tunnel_aperto`), che sono il primo elemento di una coppia e non un
#      `let open`: fino al 18-12-2026 (fase L3 del link remoto) questa
#      guardia non li leggeva.
#
# Uso: ./scripts/check_rotte_preauth.sh
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
ROUTER=sws-runtime/crates/sws-web/src/router.rs

fatti=0; passati=0
esito() {
    fatti=$((fatti + 1))
    if [ "$1" = ok ]; then passati=$((passati + 1)); echo -e "  \033[32m✓\033[0m $2";
    else echo -e "  \033[31m✗\033[0m $2"; fi
}

# ── La lista bianca ──────────────────────────────────────────────────────────
#
# Ogni voce è una rotta che DEVE poter essere chiamata senza credenziali, con
# il motivo. Aggiungerne una è una decisione: si scrive qui, e il perché si
# scrive accanto.
#
#   /health                              sonda di vita, nessun dato
#   (/metrics non c'è più: dal 15-10-2026 vuole una sessione o il token
#                                        statico SWS_METRICS_TOKEN — CRA, onda 1)
#   /cert                                il certificato è la chiave PUBBLICA
#   /sw.js                               service worker che si disinstalla
#   /api/auth/login                      senza, non si entra
#   /api/identita/stato                  dice QUALE schermata mostrare, e a
#                                        quel punto nessun token esiste
#   /api/identita/primo-amministratore   protetta dal codice stampato
#                                        all'avvio; si chiude da sé appena un
#                                        utente esiste
#   /branding/:marchio/:file             logo e favicon: la schermata di
#                                        ACCESSO li mostra, quindi prima che
#                                        un token esista. ⚠ È l'unica rotta
#                                        aperta che serve file SCRIVIBILI da
#                                        fuori (la console li carica), ed è
#                                        per questo che `marchi.rs` limita le
#                                        estensioni a un elenco chiuso, pone
#                                        un tetto di 1 MB e manda
#                                        `Content-Security-Policy` +
#                                        `nosniff`: un SVG caricato da terzi
#                                        non deve poter eseguire script
#   /.well-known/security.txt            (15-10-2026, CRA) dove si segnala una
#                                        vulnerabilità: testo statico, nessun dato
#   /api/abbinamento                     (11-10-2026) dice al pannello in
#                                        attesa di mostrare il codice; il
#                                        codice esce SOLO in attesa, cioè
#                                        quando non c'è nessun utente, e dal
#                                        18-11-2026 solo a una richiesta da
#                                        questa macchina (CRA D16)
#   /api/abbinamento/rivendica           il primo accesso del pannello:
#                                        protetta dal codice (80 bit, limite
#                                        ai tentativi), si chiude da sé appena
#                                        un utente esiste
#   /api/abbinamento/nome                (fetta E) la Rinomina dal cloud: senza
#                                        sessione ma NON aperta — la protegge
#                                        la firma del gateway (HMAC del token
#                                        del tunnel), che conoscono solo
#                                        gateway e pannello
#   /api/update/cap                      (26-11-2026) il blocco di versione
#                                        dalla console della piattaforma: come
#                                        la Rinomina, senza sessione ma NON
#                                        aperta — firma del gateway, 404 senza
#   /api/telefono/voce                   (26-10-2026, P4) il tasto «1» premuto
#   /api/telefono/sms                    in una chiamata o la risposta «OK» a
#                                        un SMS: le chiama Twilio, che non ha
#                                        una sessione. NON aperte: l'handler
#                                        verifica la firma X-Twilio-Signature
#                                        col token del progetto (confronto a
#                                        tempo costante), la chiamata vuole
#                                        anche un gettone monouso che scade in
#                                        un'ora; possono solo riconoscere un
#                                        allarme già mandato a quel numero
#   /api/project                         SOLO sulla porta del viewer (7443,
#                                        `build_runtime_inner`): il progetto
#                                        attivo coi segreti mascherati, che il
#                                        viewer anonimo legge. Mai controllata
#                                        fino al 26-10-2026 (la guardia leggeva
#                                        solo il primo gruppo `open`). Porta con
#                                        sé anche destinatari email e numeri dei
#                                        reperibili: la decisione è nel seme
#                                        docs/plans/semi/2026-10-26-progetto-letto-da-un-anonimo.md.
#                                        Dal 18-12-2026 (fase L1 del link
#                                        remoto) è pre-auth solo DENTRO la rete
#                                        del pannello: da fuori `login_da_fuori`
#                                        vuole il login, come il resto delle API
#   /api/prestazioni/richiesta           (26-10-2026) il viewer LVGL chiede se
#   /api/prestazioni/viewer              qualcuno guarda le prestazioni, e se sì
#                                        manda il riassunto delle fasi del suo
#                                        fotogramma. Il viewer di un pannello
#                                        senza utenti non ha una sessione, e la
#                                        rete rootless non lascia distinguere il
#                                        loopback. Innocue: la prima dice solo
#                                        sì/no; la seconda tiene un riassunto
#                                        (≤16 KB, ≤64 voci) solo mentre un
#                                        Supervisor ha la pagina aperta, e lo
#                                        mostra solo a lui
#   /api/identita/registrazione          (30-10-2026, ramo C di aprire-sws-soligo-net)
#   /api/identita/registrazione/conferma chi si registra non ha un account, chi
#   /api/auth/pin                        chiede un PIN non ha la password. Le
#   /api/auth/pin/accesso                protegge un codice monouso per posta
#   /api/auth/second-factor[/setup[/confirm]]  the second factor (22-11-2026):
#                                        protected by the challenge a right password
#                                        gave (five minutes) and by the same limit
#                                        (10 minuti, 5 tentativi per indirizzo
#                                        contati con la password); rispondono
#                                        uguale per iscritti e no, e la posta
#                                        parte dopo la risposta. Le prime due
#                                        danno 404 se il gateway non ha
#                                        `--gateway-registrazione`
#   /condizioni  /privacy                (30-10-2026) i testi da accettare alla
#                                        registrazione, da leggere prima di
#                                        avere un account. Dal 17-12-2026
#                                        stanno sul gateway con i testi legali
#                                        (`--gateway-testi-legali` o
#                                        `--gateway-registrazione`), anche a
#                                        registrazione chiusa; 404 altrove
#                                        (controllo 5)
ATTESE=(
    "/health"
    "/.well-known/security.txt"
    "/cert"
    "/sw.js"
    "/api/auth/login"
    "/api/identita/stato"
    "/api/identita/primo-amministratore"
    "/branding/:marchio/:file"
    "/api/abbinamento"
    "/api/abbinamento/rivendica"
    "/api/abbinamento/nome"
    "/api/update/cap"
    "/api/telefono/voce"
    "/api/telefono/sms"
    "/api/project"
    "/api/prestazioni/richiesta"
    "/api/prestazioni/viewer"
    "/api/identita/registrazione"
    "/api/identita/registrazione/conferma"
    "/api/auth/pin"
    "/api/auth/pin/accesso"
    "/api/auth/second-factor"
    "/api/auth/second-factor/setup"
    "/api/auth/second-factor/setup/confirm"
    "/condizioni"
    "/privacy"
)

echo "── Rotte raggiungibili senza credenziali ──"

# I gruppi `open`: dalla riga `let open = Router::new()` fino al `;` che la
# chiude, **tutti**. Fino al 26-10-2026 si leggeva solo il primo, quello del
# router completo, e il gruppo aperto della porta del viewer (7443,
# `build_runtime_inner`) non l'ha mai guardato nessuno.
blocco_open() {
    awk '/let (open|aperte) = Router::new\(\)/ {dentro=1}
         dentro {print}
         dentro && /;[[:space:]]*$/ {dentro=0}' "$ROUTER"
}

# Si estraggono TUTTE le stringhe che cominciano con `/`, non i soli
# `.route("…")` su una riga: axum permette di scrivere la rotta sulla riga
# dopo, ed è proprio la forma che userebbe chi aggiunge un percorso lungo. Una
# guardia cieca su quella forma sarebbe peggio di nessuna guardia — la prima
# stesura di questo script lo era, e non vedeva
# `/api/identita/primo-amministratore`.
mapfile -t TROVATE < <(blocco_open | grep -oE '"/[^"]*"' | tr -d '"' | sort -u)

if [ "${#TROVATE[@]}" -eq 0 ]; then
    esito ko "lettura del gruppo \`open\` fallita: il router è cambiato, aggiorna questa guardia"
else
    intruse=()
    for r in "${TROVATE[@]}"; do
        trovata=0
        for a in "${ATTESE[@]}"; do [ "$r" = "$a" ] && trovata=1 && break; done
        [ "$trovata" -eq 0 ] && intruse+=("$r")
    done
    if [ "${#intruse[@]}" -eq 0 ]; then
        esito ok "il gruppo \`open\` ha solo le ${#TROVATE[@]} rotte dichiarate"
    else
        esito ko "rotte pre-auth non dichiarate: ${intruse[*]}"
        echo "      Se davvero devono stare senza credenziali, aggiungile alla lista"
        echo "      bianca in questa guardia **con il motivo**. Se no, spostale dietro"
        echo "      \`require_auth\`."
    fi
fi

# 2. il ciclo di vita del progetto non deve tornare pre-auth
CICLO=("/api/projects" "/api/projects/:name/open" "/api/projects/:name/rename" "/api/projects/:name/duplicate" "/api/projects/close" "/api/projects/upload")
rientrate=()
for r in "${CICLO[@]}"; do
    for t in "${TROVATE[@]:-}"; do [ "$r" = "$t" ] && rientrate+=("$r"); done
done
if [ "${#rientrate[@]}" -eq 0 ]; then
    esito ok "il ciclo di vita del progetto è dietro l'autenticazione"
else
    esito ko "tornate pre-auth: ${rientrate[*]} — creare e cancellare progetti senza credenziali"
fi

# 3. il filesystem non si naviga senza credenziali
fs_aperte=()
for t in "${TROVATE[@]:-}"; do
    case "$t" in /api/fs/*) fs_aperte+=("$t") ;; esac
done
if [ "${#fs_aperte[@]}" -eq 0 ]; then
    esito ok "nessuna rotta \`/api/fs/*\` è pre-auth"
else
    esito ko "filesystem navigabile senza credenziali: ${fs_aperte[*]}"
fi

# 4. il pannello di controllo: aperte solo le sue due, il resto dietro la sessione
#
#   /api/control-panel            lo stato pubblico: se il gesto c'è e QUALE PIN
#                                 vale da dove arriva la richiesta, mai il PIN
#   /api/control-panel/session    il PIN di servizio apre una sessione breve. Il
#                                 PIN del dispositivo vale solo dallo schermo
#                                 (CRA D13), gli errori si contano per origine e
#                                 vanno nell'audit (D15)
PANNELLO=sws-runtime/crates/sws-web/src/control_panel/mod.rs
CP_ATTESE=("/api/control-panel" "/api/control-panel/session")
cp_blocco() { # cp_blocco <nome del gruppo>
    awk -v g="let $1 = Router::new()" 'index($0, g) {dentro=1}
         dentro {print}
         dentro && /;[[:space:]]*$/ {dentro=0}' "$PANNELLO"
}
mapfile -t CP_APERTE < <(cp_blocco open | grep -oE '"/[^"]*"' | tr -d '"' | sort -u)
cp_intruse=()
for r in "${CP_APERTE[@]:-}"; do
    trovata=0
    for a in "${CP_ATTESE[@]}"; do [ "$r" = "$a" ] && trovata=1 && break; done
    [ "$trovata" -eq 0 ] && cp_intruse+=("$r")
done
if [ "${#CP_APERTE[@]}" -eq 0 ]; then
    esito ko "lettura del gruppo aperto del pannello di controllo fallita: aggiorna questa guardia"
elif [ "${#cp_intruse[@]}" -eq 0 ]; then
    esito ok "il pannello di controllo ha aperte solo ${CP_APERTE[*]}"
else
    esito ko "pannello di controllo, rotte aperte non dichiarate: ${cp_intruse[*]} — vanno nel gruppo \`guarded\`"
fi
if cp_blocco guarded | grep -q 'route_layer(middleware::from_fn(require_session))'; then
    esito ok "il resto del pannello di controllo è dietro la sessione di servizio"
else
    esito ko "il gruppo \`guarded\` del pannello di controllo non finisce con \`require_session\`"
fi
if [ "$(grep -c 'control_panel::routes(' sws-runtime/crates/sws-web/src/router.rs)" -eq 1 ]; then
    esito ok "il pannello di controllo si monta da un posto solo (solo dove c'è un dispositivo)"
else
    esito ko "\`control_panel::routes(\` compare più di una volta in router.rs: passa da \`control_panel_where_there_is_a_device\`"
fi

# 5. i testi legali e la registrazione (17-12-2026): `/condizioni` e
#    `/privacy` dipendono dall'opzione del gateway, non dalla registrazione
#    aperta; la registrazione e la sua conferma restano chiuse senza la posta.
REG=sws-runtime/crates/sws-web/src/registrazione.rs
corpo_fn() { # corpo_fn <nome>: il corpo della funzione, fino alla `}` in colonna 1
    awk -v f="fn $1(" 'index($0, f) {dentro=1}
         dentro {print}
         dentro && /^}/ {dentro=0}' "$REG"
}
legale=$(corpo_fn testo_legale)
if grep -q 'testi_legali_accesi(s)' <<<"$legale" && ! grep -q 'registrazione_aperta' <<<"$legale"; then
    esito ok "\`/condizioni\` e \`/privacy\` dipendono dall'opzione dei testi legali del gateway"
else
    esito ko "\`testo_legale\` non controlla \`testi_legali_accesi\`, o dipende dalla registrazione aperta"
fi
if corpo_fn testi_legali_accesi | grep -q 'r.testi_legali()'; then
    esito ok "i testi legali esistono solo sul gateway (\`regia\`) con l'opzione accesa"
else
    esito ko "\`testi_legali_accesi\` non legge l'opzione del gateway"
fi
reg_ok=1
for f in registra conferma; do
    grep -q 'if !registrazione_aperta(&s).await' <<<"$(corpo_fn "$f")" || reg_ok=0
done
if [ "$reg_ok" -eq 1 ]; then
    esito ok "registrazione e conferma restano chiuse a registrazione chiusa"
else
    esito ko "\`registra\` o \`conferma\` non controllano più \`registrazione_aperta\`"
fi

# 6. i gruppi aperti del gateway e del tunnel (18-12-2026, fase L3 del link
#    remoto). Sono il primo elemento di una coppia:
#
#        let (gateway_aperto, gateway_protetto) = if … { ( Router::new()…, Router::new()… ) }
#
#    Si legge dal primo `Router::new()` dopo il `let` fino alla riga che chiude
#    le parentesi con una virgola, cioè la fine del primo elemento. I commenti
#    si tolgono prima di contare le parentesi.
#
#   GATEWAY (`gateway_aperto`)
#   /                                    la pagina di presentazione: pubblica
#   /login  /login/                      il documento dell'IDE, che apre il
#                                        login: nessun dato dentro (fino al
#                                        18-12-2026 stava su /accedi)
#   /accedi  /accedi/                    (fase D9, decisione 16) l'indirizzo di
#                                        prima del login: solo un 308 verso
#                                        /login, con la query; percorso fisso,
#                                        nessun dato. Lo portano i segnalibri e
#                                        le e-mail «account attivo» già spedite
#   /open/:pannello  /open/:pannello/    (18-12-2026, fase L3; fase D8) il
#                                        link dello schermo di un pannello: lo
#                                        stesso documento dell'IDE. Chiede il
#                                        login e poi il biglietto, che resta
#                                        protetto
#   /apri/:pannello  /apri/:pannello/    (fase D8) il link di prima: solo un
#                                        308 verso /open, con la query; nessun
#                                        dato, nessun cookie
#   /p/:azienda/:progetto[/]             il guscio dell'IDE di un progetto: una
#   /p/…/index-chat.html                 navigazione non porta il token (vedi il
#   /p/…/index-log.html                  commento in router.rs); il resto sotto
#   /p/…/index-symbols.html              il prefisso è dietro `require_auth`
#
#   TUNNEL (`tunnel_aperto`)
#   /tunnel/v1                           il pannello che si collega: lo
#                                        riconosce il suo token, a tempo costante
#   /telefono/:pannello/:tipo            Twilio che richiama un pannello: la
#                                        firma la verifica il pannello
#   /screen/:pannello[/][*resto]         (fase D8) lo schermo remoto: lo
#                                        protegge il cookie che il biglietto
#                                        posa
#   /schermo/:pannello[/][*resto]        (fase D8) il percorso di prima: un
#                                        308 verso /screen, oppure lo schermo
#                                        di un pannello di prima della D8, con
#                                        lo stesso cookie
#   /api/pannelli/:nome/schermo/accesso  (18-12-2026, fase L3) «Entra con un
#                                        utente del pannello» dal link: il
#                                        login va al pannello attraverso il
#                                        tunnel e conta «da fuori», quindi
#                                        serve «Accesso remoto»; il gateway
#                                        limita i tentativi per indirizzo
GATEWAY_ATTESE=(
    "/"
    "/login"
    "/login/"
    "/accedi"
    "/accedi/"
    "/open/:pannello"
    "/open/:pannello/"
    "/apri/:pannello"
    "/apri/:pannello/"
    "/p/:azienda/:progetto"
    "/p/:azienda/:progetto/"
    "/p/:azienda/:progetto/index-chat.html"
    "/p/:azienda/:progetto/index-log.html"
    "/p/:azienda/:progetto/index-symbols.html"
)
TUNNEL_ATTESE=(
    "/tunnel/v1"
    "/telefono/:pannello/:tipo"
    "/screen/:pannello"
    "/screen/:pannello/"
    "/screen/:pannello/*resto"
    "/schermo/:pannello"
    "/schermo/:pannello/"
    "/schermo/:pannello/*resto"
    "/api/pannelli/:nome/schermo/accesso"
)
blocco_coppia() { # blocco_coppia <nome del primo elemento>
    awk -v g="let ($1," '
        index($0, g) { armato = 1; next }
        armato && !dentro && /Router::new\(\)/ { dentro = 1; prof = 0 }
        dentro {
            riga = $0
            sub(/\/\/.*/, "", riga)
            print riga
            prof += gsub(/\(/, "(", riga) - gsub(/\)/, ")", riga)
            if (prof <= 0 && riga ~ /,[[:space:]]*$/) exit
        }' "$ROUTER"
}
controlla_coppia() { # controlla_coppia <nome> <rotte attese…>
    local nome=$1; shift
    local attese=("$@") trovate intruse=() r a ok
    mapfile -t trovate < <(blocco_coppia "$nome" | grep -oE '"/[^"]*"' | tr -d '"' | sort -u)
    if [ "${#trovate[@]}" -eq 0 ]; then
        esito ko "lettura di \`$nome\` fallita: il router è cambiato, aggiorna questa guardia"
        return
    fi
    for r in "${trovate[@]}"; do
        ok=0
        for a in "${attese[@]}"; do [ "$r" = "$a" ] && ok=1 && break; done
        [ "$ok" -eq 0 ] && intruse+=("$r")
    done
    if [ "${#intruse[@]}" -eq 0 ]; then
        esito ok "\`$nome\` ha solo le ${#trovate[@]} rotte dichiarate"
    else
        esito ko "\`$nome\`, rotte pre-auth non dichiarate: ${intruse[*]} — dichiarale qui col motivo, o spostale nel gruppo protetto"
    fi
}
controlla_coppia gateway_aperto "${GATEWAY_ATTESE[@]}"
controlla_coppia tunnel_aperto "${TUNNEL_ATTESE[@]}"

echo
if [ "$passati" -eq "$fatti" ]; then
    echo -e "\033[32mrotte pre-auth: $passati/$fatti, solo quelle dichiarate.\033[0m"
    exit 0
else
    echo -e "\033[31mrotte pre-auth: $((fatti - passati)) controlli su $fatti falliti.\033[0m"
    exit 1
fi
