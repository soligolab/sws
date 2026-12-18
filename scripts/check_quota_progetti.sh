#!/usr/bin/env bash
#
# Chi fa nascere un progetto guarda la quota. Tutti e due.
#
# PERCHÉ ESISTE
#
# Sono **due** le strade che fanno nascere un progetto, `create_project` e
# `upload_project_zip`, ed è esattamente la coppia su cui la correzione Q46 ne
# sistemò una e dimenticò l'altra per un mese: il confinamento del percorso
# arrivò su `create_project` e non sull'upload, e nessuno se ne accorse finché
# non lo si andò a cercare (vedi `check_confinamento.sh`).
#
# La quota di spazio ha la stessa forma: una regola che vale per chi crea un
# progetto, e due posti dove crearlo. Metterla in uno solo vorrebbe dire che
# il limite si aggira caricando uno zip.
#
# COSA VERIFICA
#
#   Ogni funzione di `projects.rs` che **crea** un progetto — quelle che
#   nominano `known_projects.touch` o `register_unopened` con una chiave
#   nuova — nomina **tutte e due** le quote: `rifiuta_se_piena` (lo spazio) e `rifiuta_se_troppi` (il
#   numero di progetti, dal 28-10-2026). La seconda e nata per le aziende
#   personali di `docs/archive/2026-10-26-aprire-sws-soligo-net.md`, e la prima
#   stesura la metteva solo su `create_project`: esattamente il difetto che
#   questa guardia esiste per prendere.
#
#   Dal 18-12-2026 le strade sono tre: anche `duplicate_project` fa nascere un
#   progetto, e fino ad allora passava sopra a tutte e due le quote. Registra
#   la copia con `register_unopened`, che la guardia prima non guardava: per
#   questo le cerca tutte e due.
#
#   E i salvataggi dentro un progetto, nel cloud, passano dal gateway: la
#   guardia verifica anche che `inoltra_al_progetto` (`gateway/rotte.rs`)
#   chieda `scrittura_che_cresce` e `rifiuta_scrittura_se_piena` prima di
#   girare la richiesta al container (vedi `quota.rs`).
#
# Uso: ./scripts/check_quota_progetti.sh
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
F=sws-runtime/crates/sws-web/src/projects.rs

echo "── Chi fa nascere un progetto guarda la quota ──"
[ -f "$F" ] || { echo "  manca $F"; exit 1; }

# Le due funzioni sono dichiarate per nome: un elenco che si verifica da sé,
# come `check_rotte_preauth`. Se ne nasce una terza va aggiunta qui, ed è
# proprio il momento in cui ci si ricorda che deve guardare la quota.
CREANO=(create_project upload_project_zip duplicate_project)

mancanti=()
for fn in "${CREANO[@]}"; do
    corpo=$(awk -v fn="$fn" '
        $0 ~ "^(pub )?(async )?fn " fn "\\(" { dentro = 1 }
        dentro { print }
        dentro && /^\}/ { exit }
    ' "$F")
    if [ -z "$corpo" ]; then
        mancanti+=("$fn (non trovata: rinominata?)")
    else
        # **Niente `echo … | grep -q`**, ed è una correzione, non uno stile
        # (28-10-2026). Con `set -o pipefail` quella forma è *non
        # deterministica*: `grep -q` esce al primo riscontro, `echo` si becca
        # un SIGPIPE, e lo stato della pipeline diventa 141 — cioè «non
        # trovato» — **anche quando il riscontro c'è**. Dipende da chi arriva
        # prima, quindi la guardia falliva una volta sì e una no, e le due
        # volte accusava campi diversi. Il confronto di bash non ha pipe e non
        # ha questo problema.
        for quota in rifiuta_se_piena rifiuta_se_troppi; do
            case "$corpo" in
                *"$quota("*) ;;
                *) mancanti+=("$fn (manca $quota)") ;;
            esac
        done
    fi
done

# E nessun'altra funzione crea progetti di nascosto: chi chiama `touch` sul
# registro o sta nell'elenco, o sta spostando qualcosa che esiste già.
altre=$(awk '
    /^(pub |pub\(crate\) )?(async )?fn [a-z_]+/ {
        nome = $0; sub(/^.*fn /, "", nome); sub(/[(<].*$/, "", nome);
    }
    /known_projects\.(touch|register_unopened)\(/ { print nome }
' "$F" | sort -u)
NOTE=(create_project upload_project_zip open_project rename_project duplicate_project)
for a in $altre; do
    conosciuta=0
    for n in "${NOTE[@]}"; do [ "$a" = "$n" ] && conosciuta=1; done
    [ "$conosciuta" -eq 1 ] || mancanti+=("$a (registra un progetto e non è dichiarata qui)")
done

# The saves inside a project, in the cloud: the gateway asks the quota before
# it forwards (18-12-2026).
R=sws-runtime/crates/sws-web/src/gateway/rotte.rs
inoltro=$(awk '
    /^pub async fn inoltra_al_progetto\(/ { dentro = 1 }
    dentro { print }
    dentro && /^\}/ { exit }
' "$R")
if [ -z "$inoltro" ]; then
    mancanti+=("inoltra_al_progetto (non trovata in $R: rinominata?)")
else
    for f in scrittura_che_cresce rifiuta_scrittura_se_piena; do
        case "$inoltro" in
            *"$f("*) ;;
            *) mancanti+=("inoltra_al_progetto (manca $f: i salvataggi nel cloud passano sopra la quota)") ;;
        esac
    done
fi

if [ "${#mancanti[@]}" -eq 0 ]; then
    echo -e "  \033[32m✓\033[0m tutte e ${#CREANO[@]} le strade che creano un progetto guardano le due quote"
    echo -e "  \033[32m✓\033[0m il gateway guarda lo spazio prima di girare un salvataggio al progetto"
    echo
    echo -e "\033[32mquota: non si aggira da nessuna porta.\033[0m"
    exit 0
else
    for m in "${mancanti[@]}"; do
        echo -e "  \033[31m✗\033[0m $m"
    done
    echo
    echo "      Un progetto nuovo è ciò che fa crescere lo spazio: chi lo crea"
    echo "      chiama \`rifiuta_se_piena\` prima di scrivere. Una porta senza"
    echo "      controllo vuol dire che il limite si aggira da quella porta —"
    echo "      è la stessa coppia su cui Q46 dimenticò l'upload per un mese."
    echo
    echo -e "\033[31mquota: una porta non la guarda.\033[0m"
    exit 1
fi
