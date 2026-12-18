#!/usr/bin/env bash
#
# L'interfaccia dell'IDE parla dal catalogo, o ha ancora italiano cablato?
#
# PERCHÉ ESISTE
#
# Il 18-09-2026 una misura ha detto che `it.json` ed `en.json` sono in parità
# perfetta — 1271 chiavi, protette da `tests/i18nParita.test.ts` — e che
# nonostante questo l'IDE ha **~320 stringhe italiane fuori dal catalogo**: 204
# in un solo file, 26 dentro `confirm`/`alert`/`prompt`, 31 in `title` e
# `placeholder`. La parità del catalogo era protetta; la **copertura** del
# catalogo — quante stringhe ci finiscono dentro — non la guardava nessuno, e
# un debito che nessuno conta cresce.
#
# Questa guardia conta. Non pretende di trovare tutto: un'euristica su un
# linguaggio che non viene parsato ha falsi negativi («OK», «Reset»). Serve a
# **non tornare indietro**: ogni file ha il suo tetto, misurato il giorno in cui
# la guardia è nata, e il tetto può solo scendere.
#
# TRE ASSI, E QUESTA NE GUARDA UNO
#
# (a) la lingua dell'interfaccia dell'IDE — menu, schede, dialoghi: it.json/en.json,
#     `t()`. **È questo.**
# (b) i contenuti di progetto — «Testo», «Bottone», «Vai alla pagina» come valori
#     predefiniti degli oggetti sono asse (b) e NON vanno in `t()`: li esclude il
#     punto 5, leggendo i campi da `projectI18n.ts` come fa `check_i18n_parita.sh`.
# (c) il testo di sistema del viewer — `testi_sistema.rs`, `viewerChrome.*`: ha
#     la sua guardia.
#
# Uso:
#   ./scripts/check_i18n_ui.sh                        # verifica contro i tetti
#   ./scripts/check_i18n_ui.sh --elenca <file>        # tutti i candidati, con riga
#   ./scripts/check_i18n_ui.sh --autotest             # l'euristica su un frammento noto
set -uo pipefail
cd "$(dirname "$0")/.."
exec python3 - "$PWD" "$@" <<'PY'
import os, re, sys

root = sys.argv[1]
argv = sys.argv[2:]
SRC = f"{root}/sws-editor/src"
PI18N = f"{SRC}/i18n/projectI18n.ts"

# ── Debito dichiarato ────────────────────────────────────────────────────────
#
# Stringhe italiane fuori da `t()` per file, misurate dal PRIMO giro di questa
# guardia il 18-09-2026. Se un file cresce la guardia fallisce; se cala chiede
# di abbassare il numero; un file a zero va tolto. Vuoto = capitolo chiuso: se
# ricompare una riga, è un file tornato indietro.
# Vuoto dal 19-09-2026: ogni stringa italiana fuori da t() in `src/` è `problema`.
# Se ricompare una riga qui, è un file tornato indietro — e va pagato, non dichiarato.
TETTI = {}

# `confirm`/`alert`/`prompt` con testo letterale: bloccano l'utente con una
# frase che non può cambiare lingua. F6 (19-09-2026) ha azzerato gli ultimi
# quattro file che ne portavano ancora: da qui in avanti è tolleranza zero,
# un `confirm`/`alert`/`prompt` con un letterale ovunque nel codice è
# `problema`, non un debito dichiarabile.
DIALOGHI = {}

# ── I campi di testo dei contenuti (asse b) ──────────────────────────────────
#
# Un letterale che è il VALORE di uno di questi campi (`text: "Testo"`,
# `label: "Bottone"`) è contenuto predefinito di un oggetto, non interfaccia.
# L'elenco si legge dalla fonte — `TEXT_FIELDS` in projectI18n.ts, la stessa
# estrazione di `check_i18n_parita.sh` — così non marcisce.
def campi_contenuto():
    testo = open(PI18N, encoding="utf-8").read()
    m = re.search(r"const TEXT_FIELDS[^=]*=\s*\[(.*?)\];", testo, re.S)
    if not m:
        print("  \033[31m✗\033[0m TEXT_FIELDS non trovato in projectI18n.ts: la guardia non sa più cos'è contenuto")
        sys.exit(1)
    campi = set(re.findall(r'"([a-z_]+)"', m.group(1)))
    # I valori dentro gli array annidati (options[].label, table_rows[].label…)
    # passano tutti da `label`, che è già nell'elenco. `name` è il nome di
    # pagina/oggetto: contenuto anche lui.
    campi |= {"label", "name"}
    return campi

CAMPI = campi_contenuto()

# ── Lo scanner ───────────────────────────────────────────────────────────────
#
# A caratteri, non regex sul file intero: distingue stringhe, template,
# commenti riga/blocco e JSX `{/* */}`. Restituisce i letterali con riga e
# contesto, e il sorgente con commenti e letterali SOSTITUITI da spazi (a
# lunghezza uguale, a capo conservati) per la ricerca del testo JSX.
def scansiona(src):
    letterali = []          # (riga, testo, contesto_prima)
    pulito = list(src)      # senza commenti né letterali
    senza_commenti = list(src)
    i, n = 0, len(src)

    def cancella(buf, a, b):
        for k in range(a, b):
            if buf[k] != "\n":
                buf[k] = " "

    while i < n:
        c = src[i]
        due = src[i:i+2]
        if due == "//":
            j = src.find("\n", i)
            j = n if j < 0 else j
            cancella(pulito, i, j); cancella(senza_commenti, i, j)
            i = j
        elif due == "/*":
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            cancella(pulito, i, j); cancella(senza_commenti, i, j)
            i = j
        elif c == "'" and i > 0 and src[i-1].isalpha():
            # Un apostrofo dopo una lettera è testo JSX («l'assistente»), non
            # l'apertura di una stringa: in TypeScript un letterale non comincia
            # mai attaccato a un identificatore. Prima inghiottiva il resto della
            # riga come se fosse una stringa, e il testo spariva dal conto.
            i += 1
        elif c in "\"'":
            j = i + 1
            while j < n and src[j] != c:
                if src[j] == "\\": j += 1
                if src[j] == "\n": break
                j += 1
            testo = src[i+1:j]
            letterali.append((src.count("\n", 0, i) + 1, testo, src[max(0, i-80):i]))
            cancella(pulito, i, j + 1)
            i = j + 1
        elif c == "`":
            j = i + 1
            pezzi = []
            inizio = j
            while j < n and src[j] != "`":
                if src[j] == "\\":
                    j += 2; continue
                if src[j:j+2] == "${":
                    pezzi.append(src[inizio:j])
                    prof = 1; j += 2
                    while j < n and prof:
                        if src[j] == "{": prof += 1
                        elif src[j] == "}": prof -= 1
                        j += 1
                    inizio = j
                    continue
                j += 1
            pezzi.append(src[inizio:j])
            testo = " ".join(p.strip() for p in pezzi if p.strip())
            letterali.append((src.count("\n", 0, i) + 1, testo, src[max(0, i-80):i]))
            cancella(pulito, i, j + 1)
            i = j + 1
        elif c == "/" and src[max(0, i - 1):i].strip() in (
            "", "(", "[", "{", ",", ";", ":", "!", "&", "|", "?", "=", "+", "-", "*", "%", "^", "~", "<", ">",
        ):
            # Un letterale regex — `/[",\n]/`, `/"/g` — non un commento né una
            # divisione. Senza questo ramo un `"` dentro le parentesi quadre
            # della classe di caratteri veniva letto come apertura di stringa,
            # e la ricerca del suo chiusa finiva per inghiottire il resto del
            # file fino al prossimo apice sopravvissuto per caso — un backtick
            # vero decine di migliaia di caratteri più avanti, scambiato per
            # l'apertura di un nuovo template literal mai chiuso. La
            # precedenza (carattere non alfanumerico prima dello slash, non
            # `)`/`]`/`}` — quelli sì che sarebbero una divisione) è la stessa
            # euristica usata dai tokenizer JS "sloppy". Trovato il 19-09-2026
            # quando F6 ha tolto un dialogo fra la regex CSV e un commento con
            # backtick: il conteggio di apici che pareggiava per caso è
            # diventato dispari, e la guardia è esplosa con un IndexError.
            j = i + 1
            in_class = False
            chiuso = False
            while j < n:
                cj = src[j]
                if cj == "\\":
                    j += 2
                    continue
                if cj == "\n":
                    break
                if cj == "[":
                    in_class = True
                elif cj == "]":
                    in_class = False
                elif cj == "/" and not in_class:
                    j += 1
                    chiuso = True
                    break
                j += 1
            if not chiuso:
                # L'euristica ha abboccato a una divisione vera (raro coi
                # caratteri ammessi sopra, ma possibile): niente panico, si
                # tratta `/` come un carattere qualunque e si va avanti.
                i += 1
                continue
            while j < n and src[j].isalpha():  # flag: g, i, m, u, s, y…
                j += 1
            cancella(pulito, i, j); cancella(senza_commenti, i, j)
            i = j
        else:
            i += 1
    return letterali, "".join(pulito), "".join(senza_commenti)

# ── È italiano? ──────────────────────────────────────────────────────────────
ACCENTI = re.compile(r"[àèéìòùÀÈÉÌÒÙ]")
FORTI = re.compile(r"\b(della|delle|degli|dell|nessun[ao]?|già|elimina(re|ta|to)?|salva(re|to|taggio)?|"
                   r"annulla(re)?|conferma(re|to)?|aggiungi|rimuovi|carica(re|to|mento)?|modifica(re|to)?|"
                   r"traduci|traduzione|fallit[ao]|pagin[ae]|oggett[oi]|progett[oi]|allarm[ei]|chiave|"
                   r"fornitore|operazione|irreversibile|ricarica|verrà|scarica|nuov[oa]|vuot[oa]|errore|"
                   r"sorgent[ei]|dispositiv[oi]|variabil[ei]|tutt[ei]|nessuna|attesa|impostazioni|"
                   r"seleziona|inserisci|motivo|obbligatorio|ancora|riga|voce|collegament[oi]|"
                   r"connessione|avvi[oa]|marcia|fermo|dati|valore|storico|finestra|campion[ei]|"
                   r"esporta|importa|cerca|filtra|ordina|apri|chiudi|indietro|avanti|pronto)\b", re.I)
DEBOLI = re.compile(r"\b(il|lo|la|gli|le|un|una|con|per|non|che|del|dei|sul|nel|anche|tutto|se|di|da|in|è)\b", re.I)

# Il lessico dal catalogo (25-10-2026): le parole che compaiono nei testi di
# it.json e mai in quelli di en.json. L'elenco FORTI qui sopra da solo non
# vedeva «Certificato TLS», «Genera», «Disabilita», «Lingua interfaccia»: ogni
# parola che non era nella lista passava, e nel collaudo della vista dei
# certificati l'IDE inglese era pieno di italiano con la guardia verde. Il
# lessico cresce da solo: ogni testo che entra nel catalogo insegna le sue parole.
def _parole(v, out):
    if isinstance(v, dict):
        for x in v.values():
            _parole(x, out)
    elif isinstance(v, str):
        out.update(w.lower() for w in re.findall(r"[A-Za-zÀ-ÿ]{4,}", re.sub(r"\{\{[^}]*\}\}", " ", v)))

def _lessico():
    import json
    it, en = set(), set()
    _parole(json.load(open(f"{SRC}/i18n/it.json", encoding="utf-8")), it)
    _parole(json.load(open(f"{SRC}/i18n/en.json", encoding="utf-8")), en)
    return it - en

LESSICO = _lessico()

def e_italiano(s):
    if not re.search(r"[A-Za-zÀ-ÿ]", s):
        return False
    if ACCENTI.search(s):
        return True
    if FORTI.search(s):
        return True
    if any(w.lower() in LESSICO for w in re.findall(r"[A-Za-zÀ-ÿ]{4,}", s)):
        return True
    # Due parole deboli **distinte**: «Lo-Lo» (soglia di allarme) ne ha una
    # sola ripetuta e non è italiano.
    return len({w.lower() for w in DEBOLI.findall(s)}) >= 2

# Un identificatore travestito da stringa: `"non-trovato"`, `"senza-login"`,
# `"my_memory"`. Niente spazi, solo minuscole e separatori.
# Anche con il separatore in coda (`stato-albero-` prima di un `${…}`) o in
# camelCase (`impianto.sorgentiSenzaPannello`, una chiave del catalogo).
IDENTIFICATORE = re.compile(r"^[a-z0-9]+([._:/-][a-zA-Z0-9]*)+$|^[a-z]+[A-Z][a-zA-Z0-9]*$")

# ── Esclusioni sul contesto che precede il letterale ─────────────────────────
#
# Ognuna con il perché. Aggiungerne una senza motivo scritto è il modo di
# far scendere il conto senza far scendere il debito.
ESCLUSIONI = [
    # già tradotto: è l'argomento di t() / i18n.t() / tr()
    (re.compile(r"(?:^|[^\w.])(?:i18n\.)?tr?\(\s*$"), "argomento di t()"),
    # la CHIAVE di una voce del testo di sistema («dati», «valore»): passa dalla
    # tabella condivisa con il pannello LVGL, nella lingua dei contenuti — è
    # l'altro asse, non una scritta dell'IDE
    (re.compile(r"\btestoSistema\(\s*$"), "chiave del testo di sistema"),
    # rivolto allo sviluppatore, non all'operatore
    (re.compile(r"console\.(?:log|warn|error|info|debug)\(\s*$"), "console"),
    (re.compile(r"new Error\(\s*$"), "Error — ATTENZIONE: se finisce in un alert(e.message) è debito vero"),
    # import, confronti e switch: è un valore, non una scritta
    (re.compile(r"\bfrom\s*$"), "import"),
    # e l'import dinamico (`await import("@/progetto/anteprima")`, 29-10-2026):
    # un percorso di modulo, anche se le sue parole sono italiane
    (re.compile(r"\bimport\(\s*$"), "import dinamico"),
    (re.compile(r"(?:===|!==|==|!=)\s*$"), "confronto"),
    (re.compile(r"\bcase\s*$"), "case"),
    # chiave del catalogo scritta a mano (t(k) dove k è il letterale)
    (re.compile(r"\b(?:key|chiave|id|type|kind|mode|value|className|style|href|src|d|gruppo|testid|data-testid|storageKey|tono)\s*[:=]\s*$"), "valore tecnico"),
    # Il NOME di un'icona (`<IconaUI nome="chiudi" />`, `ICONE_UI`): e la
    # chiave di una tabella, come `type` o `kind`, e si da il caso che quella
    # tabella sia scritta in italiano perche lo e tutto il codice nuovo. Non
    # e una scritta: non compare da nessuna parte sullo schermo, e tradurla
    # vorrebbe dire cercare l'icona «close» in una tabella che non ce l'ha.
    # Il testo che accompagna l'icona passa da `titolo=`, che resta fuori da
    # questo elenco apposta (28-10-2026).
    (re.compile(r"\bnome\s*=\s*$"), "nome di un'icona"),
]

def esclusa(contesto, testo):
    ctx = contesto.rstrip()
    for rx, _ in ESCLUSIONI:
        if rx.search(ctx):
            return True
    # valore di un campo di contenuto: `text: "…"`, `label: "…"`
    m = re.search(r"\b([a-z_]+)\s*:\s*$", ctx)
    if m and m.group(1) in CAMPI:
        return True
    if IDENTIFICATORE.match(testo.strip()):
        return True
    # Una parola minuscola sola in un letterale è un identificatore — stato,
    # tipo, id di vista o di gruppo (`"errore"`, `"storico"`, `"oggetto"`) — non
    # una scritta. Restano contate quelle dentro un attributo (`placeholder="nessuno"`).
    if re.fullmatch(r"[a-z]+", testo.strip()) and not re.search(r"[\w-]+=\s*$", ctx):
        return True
    # Un percorso di rotta (`"/api/traduzione/config"`): non è testo per l'utente.
    # Anche con dei `${…}` dentro, che lo scanner lascia come spazi.
    if re.fullmatch(r"/[\w/.-]+", testo.strip()) or testo.strip().startswith("/api/"):
        return True
    # … e un percorso composto con `${…}` (`${base}/${id}/genera` → «/ /genera»):
    # solo caratteri da URL, con gli spazi dei buchi.
    if re.fullmatch(r"/[\w/.?=&-]*(\s+/?[\w/.?=&-]*)*", testo.strip()):
        return True
    # Dal 25-10-2026, col lessico del catalogo, passano per italiano anche cose
    # che non sono scritte. Ognuna col suo perché:
    # - un identificatore costruito con `${…}` (`bocca-${id}-${porta}` → «bocca- -»):
    #   tolti gli spazi dei buchi è un identificatore come gli altri;
    if IDENTIFICATORE.match(re.sub(r"\s+", "", testo.strip())):
        return True
    # - le sentinelle (`"__nessuna"`, `"\u0000a-mano"`): valori che non si
    #   mostrano mai, scelti apposta per non collidere con un nome vero;
    if re.fullmatch(r"__\w+", testo.strip()) or testo.startswith("\\u0000"):
        return True
    # - le costanti d'ambiente (`VITE_AI_WS_URL`);
    if re.fullmatch(r"[A-Z][A-Z0-9_]+", testo.strip()):
        return True
    # - il CSS (`--brand-guida`, `linear-gradient(…)`, `@keyframes`) e il markup
    #   SVG costruito a stringa (`<g data-tubo=…>`).
    if re.match(r"\s*(--|@keyframes|<)", testo) or "gradient(" in testo or "var(--" in testo:
        return True
    return False

# Il testo JSX sta fra `>` o `}` e `<` o `{`: «Vuoto = {predefinito}.» finisce
# in un'espressione, e con il solo `>…<` non veniva mai letto.
JSX_TESTO = re.compile(r"(?<=[>}])\s*([^<>{}]*?)\s*(?=[<{])")
# Fra un `=>` e un `<Generico>` la regex del testo JSX pesca codice: se dentro
# ci sono `;`, `const`, `return`, `??`, `===` non è una scritta, è TypeScript.
# Un `;` in mezzo a una frase è prosa («…in questo browser; l'assistente…»):
# conta come codice solo a fine riga.
CODICE = re.compile(r";\s*$|;\s*\n|\b(const|let|return|import|export|function)\b|=>|\?\?|===|!==|&&|\|\||:\s*(string|number|boolean|Record|unknown|void)\b")
DIALOGO = re.compile(r"(?<![\w.])(?:window\.)?(confirm|alert|prompt)\(\s*([\"'`])")

def normalizza(t):
    return re.sub(r"\s+", " ", t).strip()

# Testo che sta in un file di interfaccia ma è un dato di sviluppo, non una
# scritta: ogni voce col suo perché.
DATI_DI_SVILUPPO = {
    # nomi dei casi di `CASI_FUORI_PAGINA`, tabella duplicata in Rust e letta da
    # check_off_page.sh: cambiarli romperebbe la parità col gemello
    "pageLayout.ts": {"un pixel oltre il bordo", "piu grande della pagina", "pagina fluida"},
    # i nomi dei segnaposti delle cornici, gli stessi di sws-web/src/cornici.rs:
    # tradurli li romperebbe (la fixture tests/fixtures/cornici.json li prova)
    "modello.ts": {"{{pagina.nome}}", "{{pagina.id}}", "{{progetto.nome}}"},
    # i nomi dei casi della tabella fuori-pagina, gemella di quella in Rust (come
    # le tre voci sopra): li legge check_off_page.sh, non li vede nessun utente
    "pageLayout.ts": {"un pixel oltre il bordo", "piu grande della pagina", "pagina fluida",
                      "a filo del bordo destro", "a cavallo del bordo destro", "esattamente sul bordo",
                      "oltre il bordo destro", "oltre il bordo inferiore", "tutto a sinistra",
                      "a cavallo del bordo sinistro", "area zero sul bordo", "area zero fuori"},
    # il testo predefinito di un oggetto «Testo» appena creato: è contenuto del
    # progetto (asse b), nella lingua dei contenuti, non interfaccia dell'IDE
    "rasterizza.ts": {"Testo"},
    "SvgCanvas.tsx": {"Testo"},
    # i nomi CSS delle famiglie di font del progetto: sono nomi propri, gli
    # stessi delle @font-face e del motore LVGL
    "famiglie.ts": {"SWS Segmenti 7", "SWS Segmenti 14", "SWS Matrice"},
    # i due ruoli del cloud come li scrive il server (`ruolo` in /api/amministrazione):
    # sono valori del protocollo, l'interfaccia li traduce dove li mostra
    "client.ts": {"Amministratore", "Sviluppatore"},
    # un nome di tipo TypeScript (`Preso<T>`), non una scritta
    "editor.ts": {"Preso"},
    # il testo che il server mette nell'errore e che il client riconosce: tradurlo
    # romperebbe il confronto
    "AbbinaPannelloCloud.tsx": {"servono utente e password"},
    # il motivo che il runtime scrive a riposo per gli IDE di prima
    # (`ERRORE_RIPOSO` in stato_sorgenti.rs): l'IDE lo riconosce per non
    # ripeterlo accanto al testo tradotto, quindi non si traduce
    "statoSorgenti.ts": {"assenza prevista"},
    # il suffisso del nome del file scaricato dal dispositivo
    "BackupsTab.tsx": {"-remoto.zip"},
    # la firma di una funzione Python del runtime, scritta com'è nel codice
    "FunctionEditor.tsx": {"send_telegram(testo)"},
}

def candidati(percorso):
    src = open(percorso, encoding="utf-8").read()
    letterali, pulito, senza_commenti = scansiona(src)
    fuori = []
    for riga, testo, ctx in letterali:
        if e_italiano(testo) and not esclusa(ctx, testo) and normalizza(testo) not in DATI_DI_SVILUPPO.get(os.path.basename(percorso), ()):
            fuori.append((riga, normalizza(testo)))
    for m in JSX_TESTO.finditer(pulito):
        # Le entità HTML (`&apos;`, `&quot;`) hanno un `;` che non è codice.
        t = re.sub(r"&[a-z]+;", "'", m.group(1))
        if CODICE.search(t):
            continue
        # Un pezzo che tocca un `{…}` è testo solo se ha l'aria di prosa: fra due
        # espressioni JSX ci sono anche `setA(`, `etichetta=`, `, rect:`.
        aperto = pulito[m.start() - 1:m.start()] == "}" or pulito[m.end():m.end() + 1] == "{"
        if aperto and (re.search(r"[=();\[\]|&]", t) or len(t.split()) < 2 or t.startswith(",")):
            continue
        if e_italiano(t) and normalizza(t) not in DATI_DI_SVILUPPO.get(os.path.basename(percorso), ()):
            fuori.append((pulito.count("\n", 0, m.start(1)) + 1, normalizza(t)))
    dialoghi = [(senza_commenti.count("\n", 0, m.start()) + 1, m.group(1))
                for m in DIALOGO.finditer(senza_commenti)]
    return sorted(set(fuori)), dialoghi

# File che CONTENGONO testo in più lingue per mestiere, e che quindi hanno
# italiano dentro per definizione — non è interfaccia cablata, è la tabella.
# Ognuno con il perché; la sua parità la guarda un'altra guardia.
FUORI_PERIMETRO = {
    # il testo di sistema del viewer (asse c): stessa tabella del pannello LVGL,
    # verificata da check_testi_sistema.sh contro tests/fixtures/testi-sistema.json
    "i18n/testiSistema.ts",
    # i nomi di giorni e mesi di «Data e ora» in it/en/es (asse b, la lingua dei
    # contenuti): stessa tabella di sws-core/src/data_ora.rs, verificata dai due
    # test sulla fixture tests/fixtures/data-ora.json
    "canvas/dataOra.ts",
    # i nomi dei gruppi delle unità di misura in it/en (13-12-2026): copia di
    # tests/fixtures/units.json, che legge anche il runtime; la parità la
    # verifica tests/units.test.ts
    "units/list.ts",
}

def file_del_perimetro():
    for base, _, nomi in os.walk(SRC):
        for nome in nomi:
            if not nome.endswith((".ts", ".tsx")):
                continue
            if ".test." in nome or ".spec." in nome:
                continue
            percorso = os.path.join(base, nome)
            if os.path.relpath(percorso, SRC) in FUORI_PERIMETRO:
                continue
            yield percorso

def rel(p):
    return os.path.relpath(p, f"{root}/sws-editor")

# ── Autotest dell'euristica ──────────────────────────────────────────────────
#
# Un frammento con una cosa per caso: chi ritocca l'euristica deve continuare
# a ottenere esattamente 2 stringhe e 1 dialogo, o ha cambiato cosa conta.
FRAMMENTO = r'''
import { x } from "modulo";
// Un commento in italiano che non deve contare: nessun problema qui.
/* Neppure questo: la pagina è vuota. */
const a = t("cfg.salva");
const b = i18n.t("editor.nuovaPagina");
addObject({ type: "text", text: "Testo", label: "Bottone" });
const c = window.confirm(t("welcome.confirmDelete"));
const d = window.confirm("Eliminare la pagina?");
const e = "non-trovato";
if (v === "Allarme") {}
console.warn("Salvataggio fallito");
const f = <div title="Salva le modifiche">{t("x")}</div>;
const g = <span>Nessun dato disponibile</span>;
const h = `Importati ${n} tag. Ricarica la pagina`;
const i = <span>Disabilita TLS</span>;
const j = <p>Nota: l'assistente vive nel runtime; vale per tutti.</p>;
const k = <span>Valore predefinito {x}.</span>;
const l = <b data-testid={`stato-albero-${id}`}>{t("x")}</b>;
'''
ATTESI_STRINGHE = {"Salva le modifiche", "Nessun dato disponibile", "Eliminare la pagina?",
                   "Importati tag. Ricarica la pagina",
                   # dal 25-10-2026: una parola del lessico del catalogo, una frase
                   # con apostrofo e `;`, il testo che finisce in un `{…}`
                   "Disabilita TLS", "Nota: l'assistente vive nel runtime; vale per tutti.", "Valore predefinito"}

if argv[:1] == ["--autotest"]:
    import tempfile
    with tempfile.NamedTemporaryFile("w", suffix=".tsx", delete=False, encoding="utf-8") as f:
        f.write(FRAMMENTO); tmp = f.name
    stringhe, dialoghi = candidati(tmp)
    os.unlink(tmp)
    trovate = {t for _, t in stringhe}
    ok = trovate == ATTESI_STRINGHE and len(dialoghi) == 1
    print(("  \033[32m✓\033[0m" if ok else "  \033[31m✗\033[0m") +
          f" autotest: stringhe {sorted(trovate)} | dialoghi {len(dialoghi)}")
    if not ok:
        print(f"      attese: {sorted(ATTESI_STRINGHE)} e 1 dialogo")
    sys.exit(0 if ok else 1)

if argv[:1] == ["--elenca"]:
    for p in argv[1:]:
        percorso = p if os.path.isabs(p) else f"{root}/sws-editor/{p}"
        stringhe, dialoghi = candidati(percorso)
        print(f"\033[1m{rel(percorso)}\033[0m — {len(stringhe)} stringhe, {len(dialoghi)} dialoghi")
        for riga, t in stringhe:
            print(f"  {riga:5}  {t[:100]!r}")
        for riga, quale in dialoghi:
            print(f"  {riga:5}  window.{quale}( con testo letterale")
    sys.exit(0)

# ── La verifica ──────────────────────────────────────────────────────────────
fail, debiti, note = [], [], []
def problema(m): print(f"  \033[31m✗\033[0m {m}"); fail.append(m)
def debito(m):   print(f"  \033[33m•\033[0m {m}"); debiti.append(m)
def nota(m):     print(f"  \033[36m↓\033[0m {m}"); note.append(m)
def ok(m):       print(f"  \033[32m✓\033[0m {m}")

misure, dialoghi_per_file = {}, {}
for percorso in sorted(file_del_perimetro()):
    stringhe, dialoghi = candidati(percorso)
    r = rel(percorso)
    if stringhe:
        misure[r] = len(stringhe)
    if dialoghi:
        dialoghi_per_file[r] = len(dialoghi)

print("=== 1. stringhe italiane fuori da t(), per file ===")
tot_stringhe = sum(misure.values())
for r in sorted(set(misure) | set(TETTI)):
    n, tetto = misure.get(r, 0), TETTI.get(r)
    if tetto is None:
        if n:
            problema(f"{r}: {n} stringhe italiane fuori dal catalogo e nessun tetto dichiarato")
    elif n > tetto:
        problema(f"{r}: {n} stringhe, il tetto è {tetto} — è CRESCIUTO (--elenca {r} per vederle)")
    elif n == 0:
        problema(f"{r}: è a zero, togli la riga da TETTI")
    elif n < tetto:
        nota(f"{r}: scese a {n} su {tetto} dichiarate, abbassa il tetto")
    else:
        debito(f"{r}: {n} stringhe ancora fuori dal catalogo")
if not misure:
    ok("nessuna stringa italiana fuori dal catalogo, in nessun file")

print("=== 2. confirm/alert/prompt con testo letterale ===")
tot_dialoghi = sum(dialoghi_per_file.values())
for r in sorted(set(dialoghi_per_file) | set(DIALOGHI)):
    n, tetto = dialoghi_per_file.get(r, 0), DIALOGHI.get(r)
    if tetto is None:
        if n:
            problema(f"{r}: {n} dialoghi con testo letterale — un dialogo che non cambia lingua "
                     f"blocca l'utente con una frase che non capisce")
    elif n > tetto:
        problema(f"{r}: {n} dialoghi, il tetto è {tetto} — è CRESCIUTO")
    elif n == 0:
        problema(f"{r}: nessun dialogo letterale, togli la riga da DIALOGHI")
    elif n < tetto:
        nota(f"{r}: scesi a {n} su {tetto}, abbassa il tetto")
    else:
        debito(f"{r}: {n} dialoghi ancora con testo letterale")
if not dialoghi_per_file:
    ok("ogni dialogo passa da t()")

print("=== 3. ogni tipo della palette ha la sua etichetta, in tutte e due le lingue ===")
# Una chiave che manca in ENTRAMBI i cataloghi non la vede nessuno: la parità
# it/en è verde (mancano da tutte e due) e questa guardia cercava solo stringhe
# italiane cablate. Sullo schermo compare il nome della chiave — il 22-09-2026
# la palette mostrava «editor.palette.item.kpi_tile» in mezzo agli oggetti.
import json as _json
sorgente = open(f"{root}/sws-editor/src/editor/LeftPanel.tsx", encoding="utf-8").read()
inizio = sorgente.find("export const PALETTE_GROUPS")
if inizio < 0:
    problema("non trovo PALETTE_GROUPS in LeftPanel.tsx")
else:
    tipi = re.findall(r'\{\s*type:\s*"([a-z0-9_]+)"', sorgente[inizio:])
    mancanti = []
    for lingua in ("it", "en"):
        cat = _json.load(open(f"{root}/sws-editor/src/i18n/{lingua}.json", encoding="utf-8"))
        voci = cat.get("editor", {}).get("palette", {}).get("item", {})
        mancanti += [f"{lingua}: editor.palette.item.{t}" for t in tipi if t not in voci]
    if mancanti:
        problema(f"{len(mancanti)} etichette di palette mancanti — sullo schermo si legge la chiave: "
                 + ", ".join(mancanti))
    else:
        ok(f"tutti i {len(set(tipi))} tipi della palette hanno l'etichetta in it ed en")

print()
if fail:
    print(f"\033[31m{len(fail)} problemi: {tot_stringhe} stringhe e {tot_dialoghi} dialoghi fuori dal catalogo.\033[0m")
    sys.exit(1)
if debiti or note:
    print(f"\033[33m{tot_stringhe} stringhe e {tot_dialoghi} dialoghi ancora fuori dal catalogo, "
          f"tutti dichiarati — devono scendere a zero.\033[0m")
print("\033[32ml'interfaccia dell'IDE non ha perso terreno.\033[0m")
PY
