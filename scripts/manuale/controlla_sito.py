"""The guard of the public manual: it loads nothing from another host (phase S1, 18-12-2026).

sws.soligo.net/manuale/ is a static site that mkdocs-material builds from docs/manual (genera_sito.sh).
With its default settings Material asks Google Fonts for Roboto on every page and downloads Mermaid
from unpkg.com on the pages with a diagram: the IP address of every visitor went to Google and to
unpkg, and the privacy notice says that there are no other providers. This script keeps it from
coming back.

Usage:
  controlla_sito.py <site> --nginx <nginx.conf>   the built site (genera_sito.sh runs it):
        no resource from another host in HTML, CSS and JavaScript; footer with /privacy and
        /condizioni on every page; Mermaid and the licence texts next to their files; every inline
        script of Material has its sha256 in the CSP of nginx.conf, and the CSP has no other hash.
  controlla_sito.py <site> --hash                 prints the `script-src` value for nginx.conf.
  controlla_sito.py --configurazione <work dir>   the output of prepara.py (static guard, no build):
        `font: false`, the theme override, the footer, no external image in the chapters.
  controlla_sito.py --csp <nginx.conf>            the CSP of /manuale/ without the site: default-src
        'self', no 'unsafe-inline' or 'unsafe-eval' in script-src, no other host.

Exit status 0 when everything is in order, 1 otherwise. Standard library only: run it with python3 -I.
"""

import argparse
import base64
import hashlib
import html.parser
import re
import sys
from pathlib import Path

# Host names that never belong on the manual, wherever they appear in HTML or CSS.
FORBIDDEN = ("fonts.googleapis", "fonts.gstatic", "unpkg", "jsdelivr", "cdnjs")
FORBIDDEN_RE = re.compile("|".join(re.escape(f) for f in FORBIDDEN), re.I)

# Strings in the JavaScript bundle of Material 9.5.39 that name a CDN but load nothing on this site.
# Each one is an exception by name, with its reason; any other CDN string in a script is an error.
JS_EXCEPTIONS = {
    "https://unpkg.com/mermaid@11/dist/mermaid.min.js": (
        "the bundle loads it only when no global `mermaid` exists; scripts/manuale/tema/main.html "
        "gives the local copy to every page with a diagram, and this script checks it"
    ),
    "https://unpkg.com/resize-observer-polyfill": (
        "only for browsers without ResizeObserver (before 2020); the CSP of nginx.conf blocks it"
    ),
}
JS_EXCEPTION_FILES = re.compile(r"^assets/javascripts/bundle\.[0-9a-f]+\.min\.js$")

# <link rel=...> values that make the browser fetch or connect. Others (canonical, alternate, prev,
# next) are addresses, not loads.
LOADING_RELS = {
    "stylesheet", "preconnect", "dns-prefetch", "preload", "modulepreload", "prefetch", "prerender",
    "icon", "apple-touch-icon", "manifest", "mask-icon",
}
# Tags whose href is an address to follow (or, for <link>, checked by its rel above), not a load.
NAVIGATION_TAGS = {"a", "area", "link"}
# Attributes that load a resource or send data.
URL_ATTRS = {"src", "poster", "data", "background", "action", "formaction"}
SRCSET_ATTRS = {"srcset", "imagesrcset"}
EXECUTABLE_SCRIPT_TYPES = {"", "text/javascript", "application/javascript", "module"}

MERMAID_FILE = "assets/sws/mermaid.min.js"
LICENCE_FILES = {
    "assets/sws/mermaid.min.js": ["assets/sws/mermaid-LICENSE.txt"],
    "assets/sws/ibm-plex-sans-": ["assets/sws/IBMPlexSans-OFL.txt"],
    "assets/sws/ibm-plex-mono-": ["assets/sws/IBMPlexMono-OFL.txt"],
}
FOOTER_LINKS = ("/privacy", "/condizioni")

SCHEME_RE = re.compile(r"^[a-zA-Z][a-zA-Z0-9+.-]*:")
CSS_URL_RE = re.compile(r"""url\(\s*(['"]?)([^'")]*)\1\s*\)""", re.I)
CSS_IMPORT_RE = re.compile(r"""@import\s+(?:url\()?\s*['"]?([^'");\s]+)""", re.I)


def is_external(url: str) -> bool:
    """True when the browser would fetch the URL from another host (or run it as script)."""
    url = url.strip()
    if url.startswith("//"):
        return True
    scheme = SCHEME_RE.match(url)
    if not scheme:
        return False  # relative or absolute path: the same site
    return scheme.group(0).lower() not in ("data:", "blob:")


def script_hash(text: str) -> str:
    return "sha256-" + base64.b64encode(hashlib.sha256(text.encode("utf-8")).digest()).decode()


def line_of(text: str, pos: int) -> int:
    return text.count("\n", 0, pos) + 1


class PageParser(html.parser.HTMLParser):
    """Collects what the CSP and the privacy notice care about in one HTML page."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.problems: list[str] = []
        self.inline_scripts: list[str] = []
        self.script_srcs: list[str] = []
        self.links: set[str] = set()
        self.has_mermaid = False
        self._script: list[str] | None = None
        self._style: list[str] | None = None

    def _where(self) -> str:
        return f"line {self.getpos()[0]}"

    def handle_starttag(self, tag, attrs):
        values = {k.lower(): (v or "") for k, v in attrs}
        for name, value in values.items():
            if name.startswith("on"):
                self.problems.append(f"{self._where()}: <{tag} {name}=…> is an inline event handler")
            if name in URL_ATTRS and is_external(value):
                self.problems.append(f"{self._where()}: <{tag} {name}=\"{value}\"> loads from another host")
            if name in SRCSET_ATTRS:
                for candidate in value.split(","):
                    url = candidate.strip().split(" ")[0]
                    if url and is_external(url):
                        self.problems.append(f"{self._where()}: <{tag} {name}> loads {url} from another host")
            if name == "style":
                for problem in css_problems(value):
                    self.problems.append(f"{self._where()}: style attribute: {problem}")
        if "mermaid" in values.get("class", "").split():
            self.has_mermaid = True
        href = values.get("href", values.get("xlink:href"))
        if href is not None:
            if href.strip().lower().startswith("javascript:"):
                self.problems.append(f"{self._where()}: <{tag} href=\"javascript:…\">")
            if tag == "a":
                self.links.add(href)
            elif tag not in NAVIGATION_TAGS and is_external(href):
                # <base href> moves every relative address of the page to that host; SVG <image> and
                # <use> load what href names.
                self.problems.append(f"{self._where()}: <{tag} href=\"{href}\"> loads from another host")
            if tag == "link":
                rels = set(values.get("rel", "").lower().split())
                if rels & LOADING_RELS and is_external(href):
                    self.problems.append(f"{self._where()}: <link rel=\"{values.get('rel')}\" href=\"{href}\"> "
                                         "loads from another host")
        if tag == "script":
            if "src" in values:
                self.script_srcs.append(values["src"])
            elif values.get("type", "").strip().lower() in EXECUTABLE_SCRIPT_TYPES:
                self._script = []
        if tag == "style":
            self._style = []

    def handle_data(self, data):
        if self._script is not None:
            self._script.append(data)
        if self._style is not None:
            self._style.append(data)

    def handle_endtag(self, tag):
        if tag == "script" and self._script is not None:
            self.inline_scripts.append("".join(self._script))
            self._script = None
        if tag == "style" and self._style is not None:
            for problem in css_problems("".join(self._style)):
                self.problems.append(f"{self._where()}: <style>: {problem}")
            self._style = None


def css_problems(css: str) -> list[str]:
    problems = []
    for match in CSS_URL_RE.finditer(css):
        if is_external(match.group(2)):
            problems.append(f"url({match.group(2)}) loads from another host")
    for match in CSS_IMPORT_RE.finditer(css):
        if is_external(match.group(1)):
            problems.append(f"@import {match.group(1)} loads from another host")
    return problems


def forbidden_names(text: str) -> list[str]:
    return [f"line {line_of(text, m.start())}: «{m.group(0)}»" for m in FORBIDDEN_RE.finditer(text)]


def check_js(rel: str, text: str) -> list[str]:
    """A CDN name in a script is an error, except the named strings of the bundle of Material."""
    rest = text
    if JS_EXCEPTION_FILES.match(rel):
        for url in JS_EXCEPTIONS:
            rest = rest.replace(url, "")
    return [f"{rel}: {p} names a CDN (not one of JS_EXCEPTIONS)" for p in forbidden_names(rest)]


def site_pages(site: Path) -> list[Path]:
    return sorted(p for p in site.rglob("*.html") if p.is_file())


def check_site(site: Path) -> tuple[list[str], set[str]]:
    """Every problem of the built site, and the sha256 of its inline scripts."""
    problems: list[str] = []
    hashes: set[str] = set()
    pages = site_pages(site)
    if not pages:
        return [f"{site}: no HTML page: build the site first (scripts/manuale/genera_sito.sh)"], hashes
    for page in pages:
        rel = page.relative_to(site).as_posix()
        text = page.read_text(encoding="utf-8")
        parser = PageParser()
        parser.feed(text)
        parser.close()
        problems += [f"{rel}: {p}" for p in parser.problems]
        problems += [f"{rel}: {p}" for p in forbidden_names(text)]
        hashes |= {script_hash(s) for s in parser.inline_scripts}
        for link in FOOTER_LINKS:
            if link not in parser.links:
                problems.append(f"{rel}: no link to {link} (the footer of prepara.py)")
        mermaid_srcs = [s for s in parser.script_srcs if s.split("?")[0].endswith(MERMAID_FILE)]
        if parser.has_mermaid and not mermaid_srcs:
            problems.append(f"{rel}: the page has a Mermaid diagram but does not load {MERMAID_FILE}: "
                            "Material would download it from unpkg.com")
        for src in mermaid_srcs:
            if not (page.parent / src.split("?")[0]).resolve().is_file():
                problems.append(f"{rel}: {src} does not exist in the site")
    for css in sorted(site.rglob("*.css")):
        rel = css.relative_to(site).as_posix()
        text = css.read_text(encoding="utf-8")
        problems += [f"{rel}: {p}" for p in css_problems(text)]
        problems += [f"{rel}: {p}" for p in forbidden_names(text)]
        for match in CSS_URL_RE.finditer(text):
            url = match.group(2).split("?")[0].split("#")[0]
            if url and not is_external(match.group(2)) and not url.startswith("/"):
                if not (css.parent / url).resolve().is_file():
                    problems.append(f"{rel}: url({match.group(2)}) does not exist in the site")
    for js in sorted(site.rglob("*.js")):
        rel = js.relative_to(site).as_posix()
        problems += check_js(rel, js.read_text(encoding="utf-8", errors="replace"))
    files = {p.relative_to(site).as_posix() for p in site.rglob("*") if p.is_file()}
    for prefix, licences in LICENCE_FILES.items():
        if any(f.startswith(prefix) for f in files):
            for licence in licences:
                if licence not in files:
                    problems.append(f"{licence} is missing: {prefix}* travels without its licence text")
    return problems, hashes


def manual_csp(nginx_conf: Path) -> str | None:
    """The Content-Security-Policy header of `location /manuale/` in nginx.conf."""
    text = nginx_conf.read_text(encoding="utf-8")
    block = re.search(r"location\s+/manuale/\s*\{(.*?)\n\s*\}", text, re.S)
    if not block:
        return None
    header = re.search(r'add_header\s+Content-Security-Policy\s+"([^"]*)"', block.group(1))
    return header.group(1) if header else None


def csp_directives(csp: str) -> dict[str, list[str]]:
    directives = {}
    for part in csp.split(";"):
        tokens = part.split()
        if tokens:
            directives[tokens[0].lower()] = tokens[1:]
    return directives


ALLOWED_SOURCES = {"'self'", "'none'", "'unsafe-inline'", "data:"}


def check_csp(nginx_conf: Path) -> tuple[list[str], set[str]]:
    """The shape of the CSP of /manuale/, and the sha256 hashes of its script-src."""
    csp = manual_csp(nginx_conf)
    if csp is None:
        return [f"{nginx_conf}: no add_header Content-Security-Policy in location /manuale/"], set()
    directives = csp_directives(csp)
    problems = []
    if directives.get("default-src") != ["'self'"]:
        problems.append(f"{nginx_conf}: default-src is not 'self'")
    script_src = directives.get("script-src")
    if not script_src:
        problems.append(f"{nginx_conf}: no script-src")
        script_src = []
    for bad in ("'unsafe-inline'", "'unsafe-eval'", "'strict-dynamic'"):
        if bad in script_src:
            problems.append(f"{nginx_conf}: script-src has {bad}: the inline scripts go by their sha256")
    for name in ("object-src", "base-uri", "frame-ancestors"):
        if name not in directives:
            problems.append(f"{nginx_conf}: no {name}")
    for name, sources in directives.items():
        for source in sources:
            if source in ALLOWED_SOURCES or source.startswith("'sha256-"):
                continue
            problems.append(f"{nginx_conf}: {name} allows {source}: only the same site")
    hashes = {s.strip("'") for s in script_src if s.startswith("'sha256-")}
    return problems, hashes


def check_configuration(work: Path) -> list[str]:
    """The output of prepara.py, before the build: the settings that keep the site on its own host."""
    problems = []
    config_path = work / "mkdocs.yml"
    if not config_path.is_file():
        return [f"{config_path} does not exist: run prepara.py first"]
    config = config_path.read_text(encoding="utf-8")
    theme = re.search(r"^theme:\n((?:  .*\n)+)", config, re.M)
    theme_text = theme.group(1) if theme else ""
    if not re.search(r"^  font: false$", theme_text, re.M):
        problems.append("mkdocs.yml: the theme has no `font: false`: Material would ask Google Fonts")
    custom = re.search(r"^  custom_dir: (\S+)$", theme_text, re.M)
    if not custom:
        problems.append("mkdocs.yml: the theme has no custom_dir: Mermaid would come from unpkg.com")
    else:
        main = work / custom.group(1) / "main.html"
        if not main.is_file() or MERMAID_FILE not in main.read_text(encoding="utf-8"):
            problems.append(f"{main}: it does not load {MERMAID_FILE}")
    copyright_line = re.search(r"^copyright: (.*)$", config, re.M)
    for link in FOOTER_LINKS:
        if not copyright_line or not re.search(rf'href=\\?"{re.escape(link)}\\?"', copyright_line.group(1)):
            problems.append(f"mkdocs.yml: the footer (copyright) has no link to {link}")
    for key in ("extra_css", "extra_javascript"):
        block = re.search(rf"^{key}:\n((?:  - .*\n)+)", config, re.M)
        for item in block.group(1).splitlines() if block else []:
            url = item.strip()[2:].strip().strip("'\"")
            if is_external(url):
                problems.append(f"mkdocs.yml: {key} {url} loads from another host")
    # The chapters: an image or an HTML element with an external source would load from another host.
    image = re.compile(r"!\[[^\]]*\]\(\s*<?([^)\s>]+)")
    html_src = re.compile(r"""\b(?:src|srcset|poster)\s*=\s*['"]?([^'"\s>]+)""", re.I)
    for chapter in sorted((work / "docs").rglob("*.md")):
        text = chapter.read_text(encoding="utf-8")
        for match in list(image.finditer(text)) + list(html_src.finditer(text)):
            if is_external(match.group(1)):
                problems.append(f"{chapter.name}: line {line_of(text, match.start())}: "
                                f"{match.group(1)} loads from another host")
    return problems


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("site", nargs="?", type=Path)
    parser.add_argument("--nginx", type=Path)
    parser.add_argument("--hash", action="store_true")
    parser.add_argument("--configurazione", type=Path)
    parser.add_argument("--csp", type=Path)
    args = parser.parse_args(argv)
    problems: list[str] = []
    if args.configurazione:
        problems += check_configuration(args.configurazione)
    if args.csp:
        problems += check_csp(args.csp)[0]
    if args.site and args.hash:
        site_problems, hashes = check_site(args.site)
        print("script-src 'self' " + " ".join(f"'{h}'" for h in sorted(hashes)))
        problems += site_problems
    elif args.site:
        if not args.nginx:
            parser.error("the site needs --nginx <nginx.conf> (or --hash)")
        site_problems, page_hashes = check_site(args.site)
        csp_problems, csp_hashes = check_csp(args.nginx)
        problems += site_problems + csp_problems
        for missing in sorted(page_hashes - csp_hashes):
            problems.append(f"{args.nginx}: script-src lacks '{missing}': an inline script of Material changed "
                            f"or is new (update of the image or of `features`?). Run: "
                            f"python3 -I scripts/manuale/controlla_sito.py {args.site} --hash")
        for unused in sorted(csp_hashes - page_hashes):
            problems.append(f"{args.nginx}: script-src has '{unused}', which no page uses: remove it")
        if not problems:
            print(f"the manual loads nothing from other hosts: {len(site_pages(args.site))} pages, "
                  f"{len(page_hashes)} inline scripts in the CSP")
    elif not (args.configurazione or args.csp):
        parser.error("nothing to check")
    for problem in problems:
        print(f"ERROR: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
