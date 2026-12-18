"""Tests of scripts/manuale/controlla_sito.py (the public manual loads nothing from other hosts).

Run: python3 -I tests/python/test_manuale_controlla_sito.py
They build small fake sites in temporary folders; no podman, no mkdocs. scripts/check_manuale_privacy.sh
runs them.
"""

import contextlib
import importlib.util
import io
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("controlla_sito", REPO / "scripts" / "manuale" / "controlla_sito.py")
cs = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = cs
SPEC.loader.exec_module(cs)

INLINE = '__md_scope=new URL(".",location)'
FOOTER = '<a href="/privacy">Privacy</a> · <a href="/condizioni">Condizioni d\'uso</a>'


def page(head="", body="", footer=FOOTER, inline=INLINE):
    return (f"<!doctype html><html><head>{head}<script>{inline}</script></head>"
            f"<body>{body}<footer>{footer}</footer>"
            '<script id="__config" type="application/json">{"base": "."}</script>'
            '<script src="assets/javascripts/bundle.525ec568.min.js"></script></body></html>')


def nginx(hashes, extra=""):
    sources = " ".join(f"'{h}'" for h in hashes)
    return ("server {\n    location /manuale/ {\n"
            f"        add_header Content-Security-Policy \"default-src 'self'; script-src 'self' {sources}{extra}; "
            "style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'self'; "
            "frame-ancestors 'self'\" always;\n    }\n}\n")


class SiteTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.site = Path(self.tmp.name) / "sito"
        (self.site / "assets/javascripts").mkdir(parents=True)
        (self.site / "assets/javascripts/bundle.525ec568.min.js").write_text(
            'typeof mermaid=="undefined"?Tt("https://unpkg.com/mermaid@11/dist/mermaid.min.js"):I(void 0);'
            'Tt("https://unpkg.com/resize-observer-polyfill")', encoding="utf-8")
        self.conf = Path(self.tmp.name) / "nginx.conf"
        self.conf.write_text(nginx([cs.script_hash(INLINE)]), encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, name, text):
        path = self.site / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def run_main(self, *args):
        err = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            status = cs.main([str(a) for a in args])
        return status, err.getvalue()

    def check(self):
        return self.run_main(self.site, "--nginx", self.conf)

    def test_a_clean_site_is_green(self):
        self.write("index.html", page(body='<a href="https://github.com/soligolab/sws">GitHub</a>'
                                           '<link rel="canonical" href="https://sws.soligo.net/manuale/">'))
        status, err = self.check()
        self.assertEqual(status, 0, err)

    def test_google_fonts_is_red(self):
        self.write("index.html", page(head='<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>'
                                           '<link rel="stylesheet" href="https://fonts.googleapis.com/css?family=Roboto">'))
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("fonts.googleapis", err)
        self.assertIn('rel="preconnect"', err)

    def test_an_external_script_is_red(self):
        self.write("index.html", page(body='<script src="https://cdn.example.org/x.js"></script>'))
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("cdn.example.org/x.js", err)

    def test_a_protocol_relative_image_is_red(self):
        self.write("index.html", page(body='<img src="//images.example.org/a.png">'))
        self.assertEqual(self.check()[0], 1)

    def test_data_images_and_relative_paths_are_green(self):
        self.write("index.html", page(body='<img src="data:image/png;base64,AAAA"><img src="screenshots/a.png">'))
        self.assertEqual(self.check()[0], 0)

    def test_an_external_css_url_is_red(self):
        self.write("index.html", page())
        self.write("assets/stylesheets/main.css", '@font-face{src:url("https://example.org/f.woff2")}')
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("example.org/f.woff2", err)

    def test_a_missing_local_font_is_red(self):
        self.write("index.html", page())
        self.write("assets/sws/sws.css", '@font-face{src:url("ibm-plex-sans-latin-400-normal.woff2")}')
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("does not exist", err)

    def test_a_font_without_its_licence_is_red(self):
        self.write("index.html", page())
        self.write("assets/sws/ibm-plex-sans-latin-400-normal.woff2", "x")
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("IBMPlexSans-OFL.txt", err)

    def test_a_cdn_in_a_script_is_red_unless_named(self):
        self.write("index.html", page())
        self.assertEqual(self.check()[0], 0)  # the two named strings of the bundle
        self.write("assets/javascripts/other.js", 'load("https://cdn.jsdelivr.net/npm/x")')
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("jsdelivr", err)

    def test_the_named_strings_count_only_in_the_bundle(self):
        self.write("index.html", page())
        self.write("assets/javascripts/other.js", 'Tt("https://unpkg.com/mermaid@11/dist/mermaid.min.js")')
        self.assertEqual(self.check()[0], 1)

    def test_a_page_without_the_footer_is_red(self):
        self.write("index.html", page(footer=""))
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("/privacy", err)
        self.assertIn("/condizioni", err)

    def test_a_diagram_without_the_local_mermaid_is_red(self):
        self.write("index.html", page(body='<pre class="mermaid"><code>graph LR; A--&gt;B</code></pre>'))
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("unpkg.com", err)

    def test_a_diagram_with_the_local_mermaid_is_green(self):
        self.write("index.html", page(body='<pre class="mermaid"><code>graph LR</code></pre>'
                                           '<script src="assets/sws/mermaid.min.js"></script>'))
        self.write("assets/sws/mermaid.min.js", "var mermaid={}")
        self.write("assets/sws/mermaid-LICENSE.txt", "MIT")
        status, err = self.check()
        self.assertEqual(status, 0, err)

    def test_a_changed_inline_script_is_red_and_hash_prints_the_line(self):
        self.write("index.html", page(inline=INLINE + ";changed()"))
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("script-src lacks", err)
        self.assertIn("which no page uses", err)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(cs.main([str(self.site), "--hash"]), 0)
        self.assertIn(cs.script_hash(INLINE + ";changed()"), out.getvalue())

    def test_an_external_base_or_svg_href_is_red(self):
        for markup in ('<base href="https://example.com/">',
                       '<svg><image href="//example.com/x.png"/></svg>',
                       '<svg><use xlink:href="https://example.com/s.svg#i"/></svg>'):
            with self.subTest(markup=markup):
                self.write("index.html", page(body=markup))
                status, err = self.check()
                self.assertEqual(status, 1)
                self.assertIn("example.com", err)

    def test_a_local_svg_href_is_green(self):
        self.write("index.html", page(body='<svg><use href="#icona"/></svg>'))
        self.assertEqual(self.check()[0], 0)

    def test_json_scripts_need_no_hash(self):
        self.write("index.html", page())
        self.assertEqual(self.check()[0], 0)  # the page has a type="application/json" script

    def test_an_inline_event_handler_is_red(self):
        self.write("index.html", page(body='<button onclick="go()">x</button>'))
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn("onclick", err)


class CspTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.conf = Path(self.tmp.name) / "nginx.conf"

    def tearDown(self):
        self.tmp.cleanup()

    def problems(self, text):
        self.conf.write_text(text, encoding="utf-8")
        return cs.check_csp(self.conf)[0]

    def test_the_real_configuration_is_green(self):
        problems, hashes = cs.check_csp(REPO / "deploy" / "vps" / "manuale" / "nginx.conf")
        self.assertEqual(problems, [])
        self.assertTrue(hashes)

    def test_unsafe_inline_in_script_src_is_red(self):
        self.assertTrue(any("'unsafe-inline'" in p for p in self.problems(nginx([], " 'unsafe-inline'"))))

    def test_another_host_is_red(self):
        self.assertTrue(any("unpkg.com" in p for p in self.problems(nginx([], " https://unpkg.com"))))

    def test_no_csp_is_red(self):
        self.assertTrue(self.problems("server {\n    location /manuale/ {\n        index index.html;\n    }\n}\n"))


class ConfigurationTest(unittest.TestCase):
    """The output of the real prepara.py, in a temporary folder."""

    def test_prepara_writes_a_configuration_that_stays_on_the_site(self):
        import subprocess
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "lavoro"
            subprocess.run(
                [sys.executable, "-I", str(REPO / "scripts/manuale/prepara.py"), str(REPO / "docs/manual"),
                 str(REPO / "scripts/manuale/capitoli_pubblici.txt"), str(work)],
                check=True, capture_output=True)
            self.assertEqual(cs.check_configuration(work), [])
            config = (work / "mkdocs.yml").read_text(encoding="utf-8")
            (work / "mkdocs.yml").write_text(config.replace("  font: false\n", ""), encoding="utf-8")
            self.assertTrue(any("font: false" in p for p in cs.check_configuration(work)))
            (work / "docs" / "index.md").write_text("![x](https://example.org/a.png)\n", encoding="utf-8")
            self.assertTrue(any("example.org/a.png" in p for p in cs.check_configuration(work)))


if __name__ == "__main__":
    unittest.main()
