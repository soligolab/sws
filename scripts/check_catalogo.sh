#!/usr/bin/env bash
# check_catalogo.sh — il catalogo dei dispositivi noti si legge e dice il vero.
#
# PERCHÉ ESISTE (04-10-2026, piano docs/archive/2026-10-04-catalogo-dispositivi.md)
#
# Il catalogo è fatto di file JSON letti a caldo dal runtime: apposta, perché
# correggere un registro sia cambiare un file. Il prezzo è che nessun
# compilatore li guarda. Un file sbagliato non rompe il catalogo (il runtime lo
# riporta e va avanti), ma un dispositivo aggiunto da lì porterebbe nel
# progetto un formato che il motore Modbus non conosce, un bit 16, due membri
# con lo stesso nome — e lo si scoprirebbe al collaudo, sul campo.
#
# Controlla i file del **prodotto** (catalogo/dispositivi/): JSON valido, id
# uguale al percorso, include che esistono e non girano in tondo, registri con
# nome, indirizzo e accesso, formato e tipo fra i tipi scalari (la fixture di
# check_tipi_scalari), bit 0-15 senza doppioni, nomi di membro unici dopo gli
# include, descrizioni in italiano e inglese, immagini presenti e leggere, il
# blocco `modbus.messa_in_servizio` (17-12-2026) senza chiavi sconosciute, con
# le posizioni dei dip coerenti (18-12-2026), e
# `history` (18-12-2026): un bool, uguale su tutti i registri di un gruppo.
set -euo pipefail
cd "$(dirname "$0")/.."
# The converter of the inverter maps writes `history` from the recipe
# (18-12-2026): its tests run here, before the checks of the catalog.
if ! out="$(python3 -I tests/python/test_da_solarman.py 2>&1)"; then
    printf '%s\n' "$out"
    printf '  \033[31m✗\033[0m tests/python/test_da_solarman.py failed\n'
    exit 1
fi
exec python3 - "$PWD" <<'PY'
import json, os, re, sys

root = sys.argv[1]
CAT = f"{root}/catalogo/dispositivi"
fx = json.load(open(f"{root}/tests/fixtures/tipi-scalari.json", encoding="utf-8"))
SCALARI = {t["nome"] for t in fx["tipi"]} | {a for t in fx["tipi"] for a in t.get("alias", [])}
NUMERICI = {n for n in SCALARI if n not in ("string", "datetime", "bool")}
AREE = {"holding", "input", "coil", "discrete"}
NOME = re.compile(r"^[a-z_][a-z0-9_]*$")
MAX_IMMAGINE = 100 * 1024

fail = []
def problema(m):
    fail.append(m)
    print(f"  \033[31m✗\033[0m {m}")
def ok(m):
    print(f"  \033[32m✓\033[0m {m}")

file = {}
for marca in sorted(os.listdir(CAT)):
    d = os.path.join(CAT, marca)
    if not os.path.isdir(d):
        continue
    for f in sorted(os.listdir(d)):
        if f.endswith(".json"):
            idf = f"{marca}/{f[:-5]}"
            try:
                file[idf] = json.load(open(os.path.join(d, f), encoding="utf-8"))
            except Exception as e:
                problema(f"{idf}.json non è JSON valido: {e}")

def due_lingue(x, dove):
    if not isinstance(x, dict) or not str(x.get("it", "")).strip() or not str(x.get("en", "")).strip():
        problema(f"{dove}: la descrizione vuole «it» ed «en»")

def risolti(idf, aperti=()):
    if idf in aperti:
        problema(f"include circolare: {' → '.join(aperti + (idf,))}")
        return []
    m = file.get(idf)
    if m is None:
        problema(f"«{idf}» incluso ma non esiste")
        return []
    out = []
    for inc in m.get("includi", []):
        for r in risolti(inc, aperti + (idf,)):
            out = [x for x in out if x.get("nome") != r.get("nome")] + [r]
    for r in m.get("registri", []):
        out = [x for x in out if x.get("nome") != r.get("nome")] + [r]
    return out

print("=== 1. ogni file ha l'id del suo percorso e registri sensati ===")
for idf, m in file.items():
    if m.get("id") != idf:
        problema(f"{idf}.json dice id «{m.get('id')}»")
    if "descrizione" in m:
        due_lingue(m["descrizione"], idf)
    for r in m.get("registri", []):
        dove = f"{idf}: registro «{r.get('nome')}»"
        if not isinstance(r.get("nome"), str) or not NOME.match(r["nome"]):
            problema(f"{dove}: nome mancante o non valido (minuscole, cifre, _)")
        if not isinstance(r.get("indirizzo"), int) or not 0 <= r["indirizzo"] <= 65535:
            problema(f"{dove}: indirizzo mancante o fuori da 0-65535")
        if r.get("accesso") not in ("r", "rw"):
            problema(f"{dove}: accesso vuole «r» o «rw»")
        if r.get("area", "holding") not in AREE:
            problema(f"{dove}: area «{r.get('area')}» sconosciuta")
        if "formato" in r and r["formato"] not in NUMERICI:
            problema(f"{dove}: formato «{r['formato']}» non è un tipo numerico")
        if "tipo" in r and r["tipo"] not in SCALARI:
            problema(f"{dove}: tipo «{r['tipo']}» non è un tipo scalare")
        if "descrizione" in r:
            due_lingue(r["descrizione"], dove)
        # Il configuratore dei moduli (25-10-2026): `valori` è l'enumerazione che
        # l'IDE mostra come tendina, `setup: false` toglie un parametro dal setup
        # (cambiare indirizzo o baud dal progetto spezzerebbe la comunicazione).
        if "valori" in r:
            v = r["valori"]
            if not isinstance(v, dict) or not v:
                problema(f"{dove}: «valori» vuole un oggetto non vuoto")
            else:
                for k, testo in v.items():
                    if not re.fullmatch(r"-?\d+", k) or not -32768 <= int(k) <= 65535:
                        problema(f"{dove}: valore «{k}» non è un intero a 16 bit")
                    due_lingue(testo, f"{dove} valore {k}")
        if "setup" in r and not isinstance(r["setup"], bool):
            problema(f"{dove}: «setup» vuole true o false")
        # Lo storico dal catalogo (18-12-2026, piano
        # docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md, fase P9):
        # `history: true` manda le foglie del registro nello storico della
        # variabile creata con «Dal catalogo». Il gruppo è l'unità della scelta.
        if "history" in r and not isinstance(r["history"], bool):
            problema(f"{dove}: «history» vuole true o false")
        # Il configuratore scrive un registro solo (17-12-2026): un parametro a 32 bit
        # (f32, u32, ...) nel setup romperebbe metà del valore. Fuori con `setup: false`.
        if (r.get("gruppo") == "configurazione" and r.get("accesso") == "rw" and r.get("setup") is not False
                and "bit" not in r and r.get("formato", "u16") not in ("u16", "s16")):
            problema(f"{dove}: parametro del configuratore in «{r.get('formato')}»: il setup scrive un solo registro, metti «setup»: false")
        # Inverter (01-11-2026, piano docs/archive/2026-11-01-inverter-solarman.md):
        # limiti di plausibilità e testi di enumerazioni e maschere di bit.
        for k in ("min", "max"):
            if k in r and not isinstance(r[k], (int, float)):
                problema(f"{dove}: «{k}» vuole un numero")
        if isinstance(r.get("min"), (int, float)) and isinstance(r.get("max"), (int, float)) and r["min"] > r["max"]:
            problema(f"{dove}: min {r['min']} maggiore di max {r['max']}")
        if "testi" in r:
            tx = r["testi"]
            modo = tx.get("modo", "valore") if isinstance(tx, dict) else None
            if modo not in ("valore", "bit") or not isinstance(tx.get("voci"), dict) or not tx["voci"]:
                problema(f"{dove}: «testi» vuole modo valore|bit e voci non vuote")
            else:
                for k, testo in tx["voci"].items():
                    if not re.fullmatch(r"\d+", k) or (modo == "bit" and int(k) > 31):
                        problema(f"{dove}: voce «{k}» non è un {'bit 0-31' if modo == 'bit' else 'valore intero'}")
                    due_lingue(testo, f"{dove} voce {k}")
            if r.get("tipo") != "string":
                problema(f"{dove}: con «testi» il tipo è «string»")
        bits = r.get("bit")
        if bits is not None:
            if r.get("formato", "u16") not in ("u16", "i16"):
                problema(f"{dove}: i bit vogliono un registro a 16 bit")
            visti = set()
            for b in bits:
                n = b.get("bit")
                if not isinstance(n, int) or not 0 <= n <= 15:
                    problema(f"{dove}: bit {n} fuori da 0-15")
                if n in visti:
                    problema(f"{dove}: bit {n} ripetuto")
                visti.add(n)
                if not isinstance(b.get("nome"), str) or not NOME.match(b["nome"]):
                    problema(f"{dove}: un bit senza nome valido")
                due_lingue(b.get("descrizione"), f"{dove} bit {n}")
if not fail:
    ok(f"{len(file)} file, id e registri a posto")

# La messa in servizio (17-12-2026, piano
# docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md, fase 3): il
# blocco `modbus.messa_in_servizio` dice come si scrivono nel modulo indirizzo,
# baud e parità, con i parametri temporanei dei dip. L'IDE compila la ricetta e
# il runtime la esegue senza leggere il catalogo: un nome sbagliato, una codifica
# che non coincide con `valori` o una chiave scritta male scriverebbero il
# registro sbagliato su un modulo vero. Qui si rifiutano.
BPS = {300, 600, 1200, 2400, 4800, 9600, 14400, 19200, 28800, 38400, 57600, 76800, 115200, 230400}
EFFETTI = {"riaccensione", "subito", "automatico"}
CHIAVI_MIS = {"registri", "codifica_baud", "codifica_parita", "salva", "effetto", "identita", "modi", "dopo",
              "dip_dopo", "dip_nomi"}
# Le posizioni dei dip (18-12-2026, fase D5): l'IDE disegna il banco dei dip
# nella posizione che il modo chiede. Un valore per dip, il dip 1 per primo,
# 1 = ON. Il limite è lo stesso di `DIP_MAX` in `messaInServizio.ts`.
DIP_MAX = 12

def posizioni_dip(v, dove):
    if not isinstance(v, list) or not 1 <= len(v) <= DIP_MAX \
            or any(isinstance(x, bool) or x not in (0, 1) for x in v):
        problema(f"{dove}: vuole un elenco di 1-{DIP_MAX} valori 0 o 1 (il dip 1 per primo, 1 = ON)")
        return None
    return len(v)
CODIFICHE = {"baud": "codifica_baud", "parita": "codifica_parita"}

def chiavi_note(x, note, dove):
    if not isinstance(x, dict):
        problema(f"{dove}: vuole un oggetto")
        return False
    ignote = sorted(set(x) - set(note))
    if ignote:
        problema(f"{dove}: chiavi sconosciute {ignote}")
    return True

def intero16(v):
    return isinstance(v, int) and not isinstance(v, bool) and 0 <= v <= 65535

def registro_scrivibile(per_nome, nome, dove):
    # FC06: un registro holding di 16 bit, scrivibile.
    r = per_nome.get(nome) if isinstance(nome, str) else None
    if r is None:
        problema(f"{dove}: il registro «{nome}» non esiste")
    elif r.get("accesso") != "rw" or r.get("area", "holding") != "holding" \
            or r.get("formato", "u16") not in ("u16", "i16") or r.get("bit"):
        problema(f"{dove}: il registro «{nome}» non è un holding a 16 bit «rw»")
    return r

def messa_in_servizio(idf, mb, regs):
    dove = f"{idf}: modbus.messa_in_servizio"
    b = mb["messa_in_servizio"]
    if not chiavi_note(b, CHIAVI_MIS, dove):
        return
    if mb.get("trasporto") not in ("rtu", "entrambi"):
        problema(f"{dove}: vale solo con trasporto «rtu» o «entrambi»")
    per_nome = {r.get("nome"): r for r in regs}
    rg = b.get("registri")
    if chiavi_note(rg, ("indirizzo", "baud", "parita"), f"{dove}.registri"):
        if "indirizzo" not in rg:
            problema(f"{dove}.registri: manca «indirizzo»")
        for ruolo, nome in rg.items():
            registro_scrivibile(per_nome, nome, f"{dove}.registri.{ruolo}")
        for ruolo, cod in CODIFICHE.items():
            if (ruolo in rg) != (cod in b):
                problema(f"{dove}: «registri.{ruolo}» e «{cod}» vanno insieme")
    for ruolo, cod in CODIFICHE.items():
        c = b.get(cod)
        if c is None:
            continue
        if not isinstance(c, dict) or not c:
            problema(f"{dove}.{cod}: vuole un oggetto non vuoto")
            continue
        for k in c:
            if not re.fullmatch(r"\d+", k) or not intero16(int(k)):
                problema(f"{dove}.{cod}: il codice «{k}» non è un intero 0-65535")
        nome = rg.get(ruolo) if isinstance(rg, dict) else None
        r = per_nome.get(nome) if isinstance(nome, str) else None
        if r is not None and "valori" in r and set(c) != set(r["valori"]):
            problema(f"{dove}.{cod}: i codici {sorted(c)} non coincidono con i «valori» di «{r['nome']}» {sorted(r['valori'])}")
        if cod == "codifica_baud":
            for k, v in c.items():
                if v not in BPS:
                    problema(f"{dove}.{cod}: il codice {k} vale {v!r}, non un baud standard")
            visti = list(c.values())
        else:
            visti = []
            for k, v in c.items():
                if chiavi_note(v, ("parity", "stop_bits"), f"{dove}.{cod}.{k}"):
                    if v.get("parity") not in ("N", "O", "E"):
                        problema(f"{dove}.{cod}.{k}: «parity» vuole N, O o E")
                    if v.get("stop_bits", 1) not in (1, 2):
                        problema(f"{dove}.{cod}.{k}: «stop_bits» vuole 1 o 2")
                    visti.append((v.get("parity"), v.get("stop_bits", 1)))
        if len(visti) != len(set(map(str, visti))):
            problema(f"{dove}.{cod}: due codici per la stessa impostazione")
    sv = b.get("salva", [])
    if not isinstance(sv, list):
        problema(f"{dove}.salva: vuole un elenco")
        sv = []
    for j, s in enumerate(sv):
        if chiavi_note(s, ("registro", "valore"), f"{dove}.salva[{j}]"):
            r = registro_scrivibile(per_nome, s.get("registro"), f"{dove}.salva[{j}]")
            if not intero16(s.get("valore")):
                problema(f"{dove}.salva[{j}]: «valore» vuole un intero 0-65535")
            elif r is not None and "valori" in r and str(s["valore"]) not in r["valori"]:
                problema(f"{dove}.salva[{j}]: il valore {s['valore']} non è fra i «valori» di «{r['nome']}»")
    if b.get("effetto") not in EFFETTI:
        problema(f"{dove}.effetto: vuole {', '.join(sorted(EFFETTI))} (trovato {b.get('effetto')!r})")
    idt = b.get("identita")
    if idt is not None and chiavi_note(idt, ("registro", "valore"), f"{dove}.identita"):
        if not isinstance(idt.get("registro"), str) or idt["registro"] not in per_nome:
            problema(f"{dove}.identita: il registro «{idt.get('registro')}» non esiste")
        elif per_nome[idt["registro"]].get("area", "holding") not in ("holding", "input") \
                or per_nome[idt["registro"]].get("bit"):
            # La lettura d'identità confronta una parola: niente coil né bit.
            problema(f"{dove}.identita: il registro «{idt['registro']}» non è un holding o un input")
        if "valore" in idt and not intero16(idt["valore"]):
            problema(f"{dove}.identita: «valore» vuole un intero 0-65535")
    modi = b.get("modi")
    if not isinstance(modi, list) or not modi:
        problema(f"{dove}.modi: vuole un elenco non vuoto")
        modi = []
    ids = []
    lunghezze_dip = []
    for j, mo in enumerate(modi):
        dm = f"{dove}.modi[{j}]"
        if not chiavi_note(mo, ("id", "unit_id", "seriale", "prima", "dip"), dm):
            continue
        ids.append(mo.get("id"))
        if not isinstance(mo.get("id"), str) or not NOME.match(mo["id"]):
            problema(f"{dm}: «id» mancante o non valido (minuscole, cifre, _)")
        if "prima" in mo:
            due_lingue(mo["prima"], f"{dm}.prima")
        if "dip" in mo:
            if mo.get("id") == "attuali":
                problema(f"{dm}: il modo «attuali» non cambia i dip: niente «dip»")
            else:
                lunghezze_dip.append((posizioni_dip(mo["dip"], f"{dm}.dip"), f"modi[{j}].dip"))
        if mo.get("id") == "attuali":
            # Indirizzo e seriale attuali: quelli del dispositivo e del bus.
            if "unit_id" in mo or "seriale" in mo:
                problema(f"{dm}: il modo «attuali» prende indirizzo e seriale dal progetto")
            continue
        u = mo.get("unit_id")
        if not isinstance(u, int) or isinstance(u, bool) or not 1 <= u <= 247:
            problema(f"{dm}: «unit_id» vuole un intero 1-247")
        se = mo.get("seriale")
        if chiavi_note(se, ("baud_rate", "parity", "data_bits", "stop_bits"), f"{dm}.seriale"):
            if se.get("baud_rate") not in BPS:
                problema(f"{dm}.seriale: «baud_rate» {se.get('baud_rate')!r} non è un baud standard")
            if se.get("parity") not in ("N", "O", "E"):
                problema(f"{dm}.seriale: «parity» vuole N, O o E")
            if se.get("data_bits") not in (7, 8):
                problema(f"{dm}.seriale: «data_bits» vuole 7 o 8")
            if se.get("stop_bits") not in (1, 2):
                problema(f"{dm}.seriale: «stop_bits» vuole 1 o 2")
    if len(ids) != len(set(map(str, ids))):
        problema(f"{dove}.modi: «id» ripetuti")
    if "dopo" in b:
        due_lingue(b["dopo"], f"{dove}.dopo")
    if "dip_dopo" in b:
        lunghezze_dip.append((posizioni_dip(b["dip_dopo"], f"{dove}.dip_dopo"), "dip_dopo"))
    # Lo stesso banco di dip in ogni disegno, e un nome per dip.
    numeri = {n for n, _ in lunghezze_dip if n is not None}
    if len(numeri) > 1:
        problema(f"{dove}: i «dip» hanno lunghezze diverse ({', '.join(f'{d}: {n}' for n, d in lunghezze_dip)})")
    if "dip_nomi" in b:
        nomi = b["dip_nomi"]
        if not lunghezze_dip:
            problema(f"{dove}.dip_nomi: senza «dip» nei modi o «dip_dopo» non serve")
        elif not isinstance(nomi, list) or any(not isinstance(x, str) or not x.strip() or len(x) > 12 for x in nomi):
            problema(f"{dove}.dip_nomi: vuole un elenco di nomi non vuoti, al massimo 12 caratteri")
        elif len(numeri) == 1 and len(nomi) != next(iter(numeri)):
            problema(f"{dove}.dip_nomi: {len(nomi)} nomi per {next(iter(numeri))} dip")

print("=== 2. i modelli: include risolti, membri unici, immagine ===")
prima = len(fail)
# Le intestazioni non si ereditano con `includi` (solo i registri): un blocco
# di messa in servizio in un file comune non arriverebbe a nessun modello.
for idf in file:
    if idf.split("/")[1].startswith("_") and "messa_in_servizio" in (file[idf].get("modbus") or {}):
        problema(f"{idf}: modbus.messa_in_servizio in un file comune non si eredita: va nel file del modello")
modelli = [i for i in file if not i.split("/")[1].startswith("_")]
for idf in modelli:
    m = file[idf]
    for k in ("marca", "modello"):
        if not str(m.get(k, "")).strip():
            problema(f"{idf}: manca «{k}»")
    due_lingue(m.get("descrizione"), idf)
    regs = risolti(idf)
    if not regs:
        problema(f"{idf}: nessun registro dopo gli include")
    membri = []
    for r in regs:
        membri += [b["nome"] for b in r["bit"]] if r.get("bit") else [r.get("nome")]
    doppi = sorted({x for x in membri if membri.count(x) > 1})
    if doppi:
        problema(f"{idf}: membri ripetuti dopo gli include: {doppi}")
    # `history` vale per il gruppo (18-12-2026): l'IDE accende lo storico di un
    # gruppo intero. Un gruppo con registri diversi non dice cosa vuole. Senza
    # la chiave vale false.
    storico = {}
    for r in regs:
        storico.setdefault(r.get("gruppo") or "altro", set()).add(r.get("history", False) is True)
    misti = sorted(g for g, v in storico.items() if len(v) > 1)
    if misti:
        problema(f"{idf}: gruppi con «history» diverso fra i registri: {misti} (vale per il gruppo intero)")
    # Il trasporto (25-10-2026, seme «Modbus TCP senza bus»): prima lo si
    # deduceva dall'assenza di `seriale`, e «Dal catalogo» lasciava mettere un
    # MCM280X (solo TCP) su un bus RTU. Dichiarato, e coerente col blocco.
    mb = m.get("modbus") or {}
    tr = mb.get("trasporto")
    if tr not in ("tcp", "rtu", "entrambi"):
        problema(f"{idf}: modbus.trasporto vuole «tcp», «rtu» o «entrambi» (trovato {tr!r})")
    elif tr == "tcp" and "seriale" in mb:
        problema(f"{idf}: trasporto «tcp» ma c'è il blocco «seriale»")
    elif tr in ("rtu", "entrambi") and "seriale" not in mb:
        problema(f"{idf}: trasporto «{tr}» senza il blocco «seriale» (baud, parità…)")
    tt = mb.get("trasporto_tcp")
    if tt is not None and (tt not in ("mbap", "rtu_su_tcp", "solarman_v5") or tr != "tcp"):
        problema(f"{idf}: modbus.trasporto_tcp vuole mbap, rtu_su_tcp o solarman_v5, e trasporto «tcp»")
    for k in ("porta", "intervallo_ms", "pausa_ms", "tentativi"):
        if k in mb and (not isinstance(mb[k], int) or mb[k] < 0):
            problema(f"{idf}: modbus.{k} vuole un intero non negativo")
    for j, b in enumerate(mb.get("blocchi", [])):
        massimo = 2000 if b.get("area") in ("coil", "discrete") else 125
        if not isinstance(b.get("da"), int) or not isinstance(b.get("a"), int) or not 0 <= b["da"] <= b["a"] <= 65535:
            problema(f"{idf}: modbus.blocchi[{j}] vuole 0 ≤ da ≤ a ≤ 65535")
        elif b["a"] - b["da"] + 1 > massimo:
            problema(f"{idf}: modbus.blocchi[{j}] è lungo {b['a'] - b['da'] + 1}, una richiesta ne porta {massimo}")
        if b.get("area", "holding") not in AREE or (b.get("ogni", 1) is not None and (not isinstance(b.get("ogni", 1), int) or b.get("ogni", 1) < 1)):
            problema(f"{idf}: modbus.blocchi[{j}] con area o «ogni» non validi")
    sr = mb.get("setup_ritardato")
    if sr is not None:
        if not all(isinstance(sr.get(k), int) for k in ("da", "a", "scostamento")) or not 0 <= sr["da"] <= sr["a"] <= 65535 \
                or not 0 <= sr["a"] + sr["scostamento"] <= 65535:
            problema(f"{idf}: modbus.setup_ritardato vuole da ≤ a e uno scostamento che resti in 0-65535")
    if "messa_in_servizio" in mb:
        messa_in_servizio(idf, mb, regs)
    img = m.get("immagine")
    if img:
        p = os.path.join(CAT, idf.split("/")[0], img)
        if not os.path.isfile(p):
            problema(f"{idf}: l'immagine «{img}» non c'è")
        elif os.path.getsize(p) > MAX_IMMAGINE:
            problema(f"{idf}: l'immagine pesa {os.path.getsize(p)//1024} KB (massimo {MAX_IMMAGINE//1024})")
if len(fail) == prima:
    ok(f"{len(modelli)} modelli completi")

# ── 3. Gli inverter (01-11-2026): fonte, verifica, e il vocabolario canonico.
#    I punti del gruppo `main` sono quelli su cui lavorano allarmi,
#    sinottici, storico e MQTT: un nome fuori vocabolario, o un'unità diversa,
#    e la stessa pagina non vale più per due marche.
print("=== 3. gli inverter parlano il vocabolario canonico ===")
prima = len(fail)
VOC = json.load(open(f"{root}/catalogo/canonico/inverter.json", encoding="utf-8"))
canonici = [(re.compile("^" + re.escape(p["id"]).replace(r"\{n\}", r"\d+") + "$"), p) for p in VOC["punti"]]
for p in VOC["punti"]:
    due_lingue(p.get("descrizione"), f"vocabolario: «{p.get('id')}»")
inverter = [i for i in modelli if file[i].get("categoria") == "inverter"]
for idf in inverter:
    m = file[idf]
    if (m.get("modbus") or {}).get("blocchi") is None:
        problema(f"{idf}: un inverter senza modbus.blocchi farebbe una richiesta per registro")
    v = m.get("verifica") or {}
    if v.get("stato") not in ("non_verificata", "parziale", "verificata") or not v.get("data"):
        problema(f"{idf}: «verifica» vuole stato (non_verificata|parziale|verificata) e data")
    if "note" in v:
        due_lingue(v["note"], f"{idf}: verifica")
    regs = risolti(idf)
    if not any(r.get("gruppo") == VOC["gruppo"] for r in regs):
        problema(f"{idf}: nessun punto nel gruppo «{VOC['gruppo']}»")
    for r in regs:
        if r.get("gruppo") != VOC["gruppo"]:
            continue
        voce = next((p for rx, p in canonici if rx.match(r.get("nome", ""))), None)
        if voce is None:
            problema(f"{idf}: «{r.get('nome')}» sta in «{VOC['gruppo']}» ma non è nel vocabolario canonico")
        elif voce["unita"] and r.get("unita") != voce["unita"]:
            problema(f"{idf}: «{r['nome']}» in {r.get('unita')!r}, il vocabolario vuole {voce['unita']!r}")
for idf, m in file.items():
    fo = m.get("fonte")
    if fo is not None and not all(str(fo.get(k, "")).strip() for k in ("progetto", "url", "licenza")):
        problema(f"{idf}: una «fonte» vuole progetto, url e licenza")
    for e in m.get("esclusi", []):
        if not str(e.get("perche", "")).strip():
            problema(f"{idf}: escluso «{e.get('nome')}» senza il perché")
if len(fail) == prima:
    ok(f"{len(inverter)} inverter, {len(VOC['punti'])} punti nel vocabolario")

print()
if fail:
    print(f"\033[31mcatalogo: {len(fail)} problemi.\033[0m")
    sys.exit(1)
print("\033[32mil catalogo dei dispositivi si legge e dice il vero.\033[0m")
PY
