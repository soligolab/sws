#!/usr/bin/env python3
"""Known vulnerabilities of one release tag of SWS (skill cra-vulnerabilita).

Reads the tag with `git show` only: it never checks out, so it is safe in a
checkout where another session works. Writes into OUT (default
tmp/cra-scan/<tag>/):

  findings.json   every finding, one shape for all the scanners
  raw/            the raw output of each scanner, for the record

The scanners, all read-only:
  rust   cargo audit on the Cargo.lock of the tag, with and without the
         exceptions of sws-runtime/.cargo/audit.toml of the same tag
  js     pnpm audit --prod on the package.json + pnpm-lock.yaml of the tag
         (only what goes into the bundle, not the devDependencies)
  image  Trivy (as a podman container) on ghcr.io/soligolab/sws-runtime:
         <commit>-amd64 and -arm64: Ubuntu packages and Python packages
  clib   the C libraries built into the binaries (SQLite of libsqlite3-sys,
         LVGL of lvgl-sys) against the NVD, version ranges compared here
  kev    every CVE found, against the CISA list of the vulnerabilities
         exploited in the wild: a hit there is a case for the art. 14
         procedure (docs/sicurezza/procedura-art14.md)

Usage: scan.py <tag> [--out DIR] [--repo DIR] [--skip image,clib,...]
"""
import argparse
import glob
import json
import os
import re
import subprocess
import sys
import time
import urllib.parse
import urllib.request

TRIVY = "docker.io/aquasec/trivy:0.77.0"
IMAGE = "ghcr.io/soligolab/sws-runtime"
NVD = "https://services.nvd.nist.gov/rest/json/cves/2.0"
KEV = "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json"
LVGL_JSON = "sws-runtime/crates/sws-lvgl-viewer/vendor/lvgl-sys-0.6.2/vendor/lvgl/library.json"
SEVERITY = ["critical", "high", "medium", "moderate", "low", "unknown", "informational"]


def run(cmd, cwd=None, env=None, timeout=1800):
    p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout, p.stderr


def git_show(repo, tag, path):
    code, out, _ = run(["git", "-C", repo, "show", f"{tag}:{path}"])
    return out if code == 0 else None


def http_json(url, data=None, timeout=60):
    req = urllib.request.Request(url, data=data, headers={"User-Agent": "sws-cra-scan"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.load(r)


def version_tuple(v):
    return tuple(int(x) for x in re.findall(r"\d+", v or "")[:4])


def finding(component, package, version, vid, severity, title, fixed="", aliases=(), source="", note=""):
    return {"component": component, "package": package, "version": version, "id": vid,
            "aliases": sorted(set(a for a in aliases if a and a != vid)), "severity": (severity or "unknown").lower(),
            "title": title, "fixed": fixed, "source": source, "note": note, "kev": False}


def scan_rust(repo, tag, raw):
    lock = git_show(repo, tag, "sws-runtime/Cargo.lock")
    audit_toml = git_show(repo, tag, "sws-runtime/.cargo/audit.toml") or ""
    out, info = [], []
    results = {}
    for mode in ("applied", "all"):
        d = os.path.join(raw, f"rust-{mode}")
        os.makedirs(os.path.join(d, ".cargo"), exist_ok=True)
        open(os.path.join(d, "Cargo.lock"), "w").write(lock)
        if mode == "applied":
            open(os.path.join(d, ".cargo", "audit.toml"), "w").write(audit_toml)
        args = ["cargo", "audit", "--file", "Cargo.lock", "--json"] + ([] if mode == "applied" else ["--no-fetch"])
        code, so, se = run(args, cwd=d)
        open(os.path.join(d, "audit.json"), "w").write(so)
        if not so.strip():
            raise SystemExit(f"cargo audit failed ({mode}): {se[-500:]}")
        results[mode] = json.loads(so)
    applied = {x["advisory"]["id"] for x in results["applied"]["vulnerabilities"]["list"]}
    for x in results["all"]["vulnerabilities"]["list"]:
        ad, pk = x["advisory"], x["package"]
        f = finding("rust", pk["name"], pk["version"], ad["id"], "unknown",
                    ad["title"], ", ".join(x["versions"].get("patched") or []) or "nessuna",
                    ad.get("aliases") or [], "RustSec")
        f["cvss"] = ad.get("cvss") or ""  # RustSec gives the vector only: the assessor reads it
        if ad["id"] not in applied:
            f["note"] = "accettata in sws-runtime/.cargo/audit.toml"
        out.append(f)
    for kind, lst in (results["applied"].get("warnings") or {}).items():
        for w in lst:
            ad = w.get("advisory") or {}
            info.append(finding("rust", w["package"]["name"], w["package"]["version"], ad.get("id") or kind,
                                "informational", ad.get("title") or kind, source="RustSec", note=kind))
    db = results["applied"].get("database", {})
    return out, info, {"tool": "cargo audit", "db_commit": db.get("last-commit"), "db_date": db.get("last-updated")}


def scan_js(repo, tag, raw):
    d = os.path.join(raw, "js")
    os.makedirs(d, exist_ok=True)
    for name in ("package.json", "pnpm-lock.yaml"):
        open(os.path.join(d, name), "w").write(git_show(repo, tag, f"sws-editor/{name}") or "")
    code, so, se = run(["pnpm", "audit", "--prod", "--json"], cwd=d)
    open(os.path.join(d, "audit.json"), "w").write(so)
    a = json.loads(so)
    out = []
    for adv in (a.get("advisories") or {}).values():
        versions = sorted({f["version"] for f in adv.get("findings", [])})
        out.append(finding("js", adv["module_name"], ", ".join(versions), adv.get("github_advisory_id") or str(adv["id"]),
                           adv["severity"], adv["title"], adv.get("patched_versions") or "",
                           adv.get("cves") or [], "GitHub Advisory (npm)"))
    return out, {"tool": "pnpm audit --prod"}


def scan_image(repo, tag, raw, commit):
    out, meta = [], {"tool": TRIVY, "images": {}}
    env = dict(os.environ, SUPPRESS_BOLTDB_WARNING="1")
    for arch in ("amd64", "arm64"):
        ref = f"{IMAGE}:{commit}-{arch}"
        dest = os.path.join(raw, f"trivy-{arch}.json")
        code, so, se = run(["podman", "run", "--rm", "-v", "sws-trivy-cache:/root/.cache", TRIVY, "image", "--quiet",
                            "--scanners", "vuln", "--format", "json", "--output", "/dev/stdout", ref], env=env)
        if code != 0 or not so.strip():
            meta["images"][ref] = "non scansionata: " + (se.strip().splitlines() or ["?"])[-1][:200]
            continue
        open(dest, "w").write(so)
        t = json.loads(so)
        meta["images"][ref] = f"{(t.get('Metadata') or {}).get('OS', {}).get('Name', '?')}"
        for r in t.get("Results") or []:
            for v in r.get("Vulnerabilities") or []:
                f = finding(f"image-{arch}", v["PkgName"], v.get("InstalledVersion", ""), v["VulnerabilityID"],
                            v.get("Severity"), v.get("Title") or v.get("Description", "")[:120],
                            v.get("FixedVersion") or "", [], f"Trivy ({r.get('Type')})")
                out.append(f)
    return out, meta


def nvd_ranges(cpe_product):
    d = http_json(f"{NVD}?virtualMatchString=cpe:2.3:a:{cpe_product}&resultsPerPage=2000")
    for v in d.get("vulnerabilities", []):
        c = v["cve"]
        metrics = c.get("metrics", {})
        sev = "unknown"
        for k in ("cvssMetricV40", "cvssMetricV31", "cvssMetricV30"):
            if metrics.get(k):
                sev = metrics[k][0]["cvssData"].get("baseSeverity", "unknown")
                break
        for cfg in c.get("configurations", []):
            for n in cfg["nodes"]:
                for m in n["cpeMatch"]:
                    if cpe_product in m["criteria"] and m.get("vulnerable"):
                        yield c["id"], sev, (c.get("descriptions") or [{}])[0].get("value", "")[:140], m


def affected(version, m):
    exact = m["criteria"].split(":")[5]
    v = version_tuple(version)
    if exact not in ("*", "-"):
        return version_tuple(exact) == v
    if m.get("versionStartIncluding") and v < version_tuple(m["versionStartIncluding"]):
        return False
    if m.get("versionStartExcluding") and v <= version_tuple(m["versionStartExcluding"]):
        return False
    if m.get("versionEndExcluding") and v >= version_tuple(m["versionEndExcluding"]):
        return False
    if m.get("versionEndIncluding") and v > version_tuple(m["versionEndIncluding"]):
        return False
    return True


def scan_clib(repo, tag, raw):
    out, meta = [], {"tool": "NVD (virtualMatchString)", "libraries": {}}
    lock = git_show(repo, tag, "sws-runtime/Cargo.lock") or ""
    m = re.search(r'name = "libsqlite3-sys"\nversion = "([^"]+)"', lock)
    sqlite = None
    if m:
        for h in glob.glob(os.path.expanduser(f"~/.cargo/registry/src/*/libsqlite3-sys-{m.group(1)}/sqlite3/sqlite3.h")):
            s = re.search(r'#define SQLITE_VERSION\s+"([^"]+)"', open(h, errors="replace").read())
            sqlite = s and s.group(1)
    lvgl = None
    lj = git_show(repo, tag, LVGL_JSON)
    if lj:
        lvgl = json.loads(lj).get("version")
    for name, cpe, ver in (("SQLite (libsqlite3-sys)", "sqlite:sqlite", sqlite), ("LVGL (lvgl-sys)", "lvgl:lvgl", lvgl)):
        if not ver:
            meta["libraries"][name] = "versione non ricavata: da verificare a mano"
            continue
        n = 0
        for cve, sev, desc, match in nvd_ranges(cpe):
            n += 1
            if affected(ver, match):
                out.append(finding("clib", name, ver, cve, sev, desc, "vedi NVD", [], "NVD"))
        meta["libraries"][name] = f"{ver}, {n} CVE nel NVD per il prodotto"
        time.sleep(7)  # NVD without a key: 5 requests in 30 s
    return out, meta


def mark_kev(findings, raw):
    try:
        kev = http_json(KEV)
    except Exception as e:  # the list is a help, not a gate: say it was not read
        return f"elenco CISA KEV non letto: {e}"
    json.dump(kev, open(os.path.join(raw, "kev.json"), "w"))
    known = {v["cveID"]: v for v in kev.get("vulnerabilities", [])}
    for f in findings:
        for cve in [f["id"]] + f["aliases"]:
            if cve in known:
                f["kev"] = True
                f["note"] = (f["note"] + "; " if f["note"] else "") + f"CISA KEV dal {known[cve].get('dateAdded')}"
    return f"elenco CISA KEV del {kev.get('dateReleased', '?')[:10]}, {len(known)} voci"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("tag")
    ap.add_argument("--repo", default=os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../..")))
    ap.add_argument("--out")
    ap.add_argument("--skip", default="")
    a = ap.parse_args()
    skip = set(filter(None, a.skip.split(",")))
    code, commit, _ = run(["git", "-C", a.repo, "rev-parse", "--short=8", f"{a.tag}^{{commit}}"])
    if code != 0:
        raise SystemExit(f"tag {a.tag} non trovato")
    commit = commit.strip()
    out_dir = a.out or os.path.join(a.repo, "tmp", "cra-scan", a.tag)
    raw = os.path.join(out_dir, "raw")
    os.makedirs(raw, exist_ok=True)
    report = {"tag": a.tag, "commit": commit, "scanned_at": time.strftime("%Y-%m-%d %H:%M %Z"), "scanners": {},
              "findings": [], "informational": []}
    steps = [("rust", lambda: scan_rust(a.repo, a.tag, raw)), ("js", lambda: scan_js(a.repo, a.tag, raw)),
             ("image", lambda: scan_image(a.repo, a.tag, raw, commit)), ("clib", lambda: scan_clib(a.repo, a.tag, raw))]
    for name, fn in steps:
        if name in skip:
            report["scanners"][name] = "saltato (--skip)"
            continue
        print(f"[{name}] ...", file=sys.stderr, flush=True)
        try:
            res = fn()
        except Exception as e:
            report["scanners"][name] = f"ERRORE: {e}"
            continue
        if name == "rust":
            report["findings"] += res[0]
            report["informational"] += res[1]
            report["scanners"][name] = res[2]
        else:
            report["findings"] += res[0]
            report["scanners"][name] = res[1]
    report["scanners"]["kev"] = "saltato (--skip)" if "kev" in skip else mark_kev(report["findings"], raw)
    report["findings"].sort(key=lambda f: (f["component"], SEVERITY.index(f["severity"]) if f["severity"] in SEVERITY else 9, f["package"]))
    json.dump(report, open(os.path.join(out_dir, "findings.json"), "w"), indent=1, ensure_ascii=False)
    by = {}
    for f in report["findings"]:
        by.setdefault(f["component"], {}).setdefault(f["severity"], 0)
        by[f["component"]][f["severity"]] += 1
    print(json.dumps({"tag": a.tag, "commit": commit, "per_component": by,
                      "kev": [f["id"] for f in report["findings"] if f["kev"]],
                      "scanners": report["scanners"], "out": out_dir}, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
