#!/usr/bin/env bash
#
# Lo stile di progetto degli oggetti: una tabella sola, e solo valori che i due motori disegnano.
#
# PERCHÉ ESISTE
#
# `project.object_style` dà un aspetto a tutti i tipi di oggetto con una tabella,
# `sws-editor/src/objectStyles.json`. L'editor la importa, `sws-core/src/object_style.rs`
# la include: è una copia sola. Il server scrive i valori nella pagina composta, e il
# pannello LVGL li disegna senza una tabella sua. Quindi un valore sbagliato nella tabella
# è un difetto su ogni progetto che usa quello stile, e nessun compilatore lo vede.
# Piano: docs/plans/2026-10-30-stile-grafico-di-progetto.md.
#
# Le regole, senza eseguire niente:
#   1. la tabella è JSON valido, e gli stili sono esattamente quelli di `names`;
#   2. ogni tipo della tabella è un tipo di oggetto, ogni campo è un campo dello schema;
#   3. una regola è un valore, o una coppia con le sole chiavi `dark` e `light`;
#   4. nessuno stile sceglie un valore che esiste solo sul web (`web_only`);
#   5. i due motori leggono lo stesso file;
#   6. un template che dichiara `object_style` usa un nome della tabella;
#   7. `tone_from_surface` e `surfaces` (il tono dalla fascia) nominano tipi veri e campi dello schema.
set -u
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, json, re, sys
import yaml

bad = []
ok = lambda m: print(f"  \033[32m✓\033[0m {m}")
def fail(m):
    bad.append(m); print(f"  \033[31m✗\033[0m {m}")

TABLE = "sws-editor/src/objectStyles.json"
try:
    t = json.load(open(TABLE))
except Exception as e:
    print(f"  \033[31m✗\033[0m {TABLE}: {e}"); sys.exit(1)

names, styles, web_only = t["names"], t["styles"], t.get("web_only", {})
if sorted(styles) == sorted(names) and "classic" in names and len(set(names)) == len(names):
    ok(f"{len(names)} stili, gli stessi in `names` e in `styles`: {', '.join(names)}")
else:
    fail(f"`names` {names} e `styles` {sorted(styles)} non coincidono, o manca classic")

types = {k for k in json.load(open("sws-editor/tests/fixtures/campiPannelloProprieta.json")) if not k.startswith("_")}
fields = set(re.findall(r'Field \{ name: "([a-z0-9_]+)"', open("sws-runtime/crates/sws-web/src/synoptic_schema.rs").read()))
n = 0
for style, table in styles.items():
    for typ, rules in table.items():
        if typ not in types:
            fail(f"{style}.{typ}: non è un tipo di oggetto")
        for field, rule in rules.items():
            n += 1
            where = f"{style}.{typ}.{field}"
            if field not in fields:
                fail(f"{where}: il campo non è nello schema (synoptic_schema.rs)")
            values = [rule]
            if isinstance(rule, dict):
                if not rule or set(rule) - {"dark", "light"}:
                    fail(f"{where}: una coppia ha solo le chiavi dark e light")
                values = list(rule.values())
            for v in values:
                if isinstance(v, (dict, list)):
                    fail(f"{where}: il valore deve essere un numero, un testo o un booleano")
                elif isinstance(v, str) and v.startswith("var("):
                    fail(f"{where}: un progetto contiene hex, non var(--…)")
                elif v in web_only.get(field, []):
                    fail(f"{where} = {v}: il valore esiste solo sul web")
if not bad:
    ok(f"{n} regole: tipi veri, campi dello schema, nessun valore solo web")

tfs, surfaces = t.get("tone_from_surface", []), t.get("surfaces", {})
bad_tone = len(bad)
if not isinstance(tfs, list) or not isinstance(surfaces, dict):
    fail("`tone_from_surface` è una lista e `surfaces` un oggetto tipo → campo")
else:
    for typ in tfs:
        if typ not in types:
            fail(f"tone_from_surface: {typ} non è un tipo di oggetto")
    for typ, field in surfaces.items():
        if typ not in types:
            fail(f"surfaces: {typ} non è un tipo di oggetto")
        if field not in fields:
            fail(f"surfaces.{typ} = {field}: il campo non è nello schema")
if len(bad) == bad_tone:
    ok(f"tono dalla fascia: {', '.join(tfs) or 'nessun tipo'}; {len(surfaces)} tipi fanno da fondo")

rust = open("sws-runtime/crates/sws-core/src/object_style.rs").read()
ts = open("sws-editor/src/objectStyle.ts").read()
if "sws-editor/src/objectStyles.json" in rust and 'from "./objectStyles.json"' in ts:
    ok("i due motori leggono lo stesso file")
else:
    fail("object_style.rs o objectStyle.ts non leggono più sws-editor/src/objectStyles.json")

used = 0
for f in sorted(glob.glob("examples/templates/*/project.yaml")):
    style = (yaml.safe_load(open(f)) or {}).get("object_style")
    if style is None:
        continue
    used += 1
    if not isinstance(style, dict) or style.get("name") not in names:
        fail(f"{f}: object_style {style} non è uno stile della tabella")
if not any("object_style" in b for b in bad):
    ok(f"{used} template dichiarano uno stile, tutti con un nome della tabella")

if bad:
    print(f"\n\033[31mstile degli oggetti: {len(bad)} difetti.\033[0m"); sys.exit(1)
print("\n\033[32mstile degli oggetti: una tabella sola, e i due motori la sanno disegnare.\033[0m")
PY
