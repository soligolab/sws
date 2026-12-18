/** The presentation page of the cloud (07-12-2026): a page outside the React
 *  app. Since 10-12-2026 a Vite entry, only for its typeface. These rules keep it honest: it sends nothing to a third party,
 *  every way in leads to `/accedi`, and every text has its Italian version. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const html = readFileSync(join(process.cwd(), "presentazione.html"), "utf8");
const js = readFileSync(join(process.cwd(), "public/presentazione.js"), "utf8");

describe("presentazione.html", () => {
  it("loads nothing from another site", () => {
    // Resources: every `src` and every `href` that is not a link a visitor
    // clicks (`<link>`, …). Those load on their own, and must be local.
    const risorse = [...html.matchAll(/<(?!a\s)[a-z]+\s[^>]*\b(?:src|href)="(?:https?:)?\/\/[^"]+"/g)].map((m) => m[0]);
    expect(risorse).toEqual([]);
    expect(html).not.toMatch(/\bsrc="(?:https?:)?\/\//);
    // Resources that the attribute check above does not see.
    expect(html).not.toMatch(/\bsrcset="[^"]*(?:https?:)?\/\//);
    expect(html).not.toMatch(/url\(\s*['"]?(?:https?:)?\/\//);
    expect(html).not.toMatch(/@import\s+['"]?(?:url\()?\s*['"]?(?:https?:)?\/\//);
    // A link to another site loads nothing until a visitor clicks it: only the
    // source code on GitHub is allowed (17-12-2026).
    const link = [...html.matchAll(/<a\s[^>]*\bhref="((?:https?:)?\/\/[^"]+)"/g)].map((m) => m[1]);
    expect(link.length).toBeGreaterThan(0);
    for (const l of link) expect(l).toMatch(/^https:\/\/github\.com\/soligolab\/sws(\/|$)/);
    expect(js).not.toMatch(/https?:\/\//);
  });

  it("never puts `data-it` on an element with children: the script would erase them", () => {
    const voci = [...html.matchAll(/<([a-z0-9]+)\b[^>]*\bdata-it="[^"]*"[^>]*>([\s\S]*?)<\/\1>/g)];
    expect(voci.length).toBeGreaterThan(10);
    for (const v of voci) expect(v[2]).not.toMatch(/</);
  });

  it("says who offers the service, with the links to the legal texts (17-12-2026)", () => {
    const piede = html.slice(html.indexOf("<footer>"), html.indexOf("</footer>"));
    expect(piede).toContain('data-it="Un progetto di Mauro Soligo (Soligonet)"');
    expect(piede).toContain("Camposampiero (PD)");
    expect(piede).toContain('href="mailto:info@soligo.net"');
    expect(piede).toMatch(/<a href="\/privacy" data-it="Privacy">/);
    expect(piede).toMatch(/<a href="\/condizioni" data-it="Condizioni d'uso">/);
    expect(piede).toContain('<span class="solo-en">(in Italian; the Italian text prevails)</span>');
  });

  it("warns under the profiles that the service is in development, with the terms", () => {
    const profili = html.slice(html.indexOf('id="profili"'), html.indexOf('id="licenze"'));
    const avviso = profili.slice(profili.indexOf('id="avviso-sviluppo"'));
    const p = avviso.slice(0, avviso.indexOf("</p>"));
    expect(p).toContain("Il servizio cloud è in fase di sviluppo e test");
    expect(p).toContain("l'account si attiva dopo la nostra approvazione.");
    expect(p).toContain('href="/condizioni"');
    expect(p).toContain('class="solo-en"');
    expect(profili).toContain('data-it="Per provarlo nella tua attività di impresa o professionale."');
  });

  it("hides the English note on the legal texts from Italian visitors", () => {
    expect(html).toMatch(/html\[lang="it"\] \.solo-en \{ display: none; \}/);
    // The note itself never has `data-it`: it exists only in English.
    expect(html).not.toMatch(/class="solo-en"[^>]*data-it/);
  });

  it("links the source code and LICENSING.md from the licence section", () => {
    const licenze = html.slice(html.indexOf('id="licenze"'), html.indexOf('class="chiusura"'));
    expect(licenze).toContain('href="https://github.com/soligolab/sws"');
    expect(licenze).toContain('href="https://github.com/soligolab/sws/blob/main/LICENSING.md"');
  });

  it("has no inline script: the server allows only scripts from its own origin", () => {
    const inline = [...html.matchAll(/<script(?![^>]*\bsrc=)[^>]*>[\s\S]*?<\/script>/g)];
    expect(inline).toEqual([]);
    expect(html).toContain('<script src="/presentazione.js"></script>');
  });

  it("sends every login button to /accedi", () => {
    for (const id of ["accedi", "accedi2", "accedi3"]) {
      expect(html).toMatch(new RegExp(`id="${id}"[^>]*href="/accedi"|href="/accedi"[^>]*id="${id}"`));
    }
  });

  it("gives every translatable text an Italian version that is not empty", () => {
    const voci = [...html.matchAll(/data-it="([^"]*)"/g)].map((m) => m[1]);
    expect(voci.length).toBeGreaterThan(10);
    expect(voci.every((v) => v.trim().length > 0)).toBe(true);
  });

  it("links the third-party notices from the licence card and from the footer (17-12-2026)", () => {
    const link = /<a [^>]*href="\/THIRD-PARTY-NOTICES\.txt"[^>]*data-it="[^"]+"[^>]*>[^<]+<\/a>/g;
    expect([...html.matchAll(link)].length).toBe(2);
    const carta = html.slice(html.indexOf("E i componenti di terze parti?"));
    expect(carta.slice(0, carta.indexOf("</div>"))).toContain('href="/THIRD-PARTY-NOTICES.txt"');
    const piede = html.slice(html.indexOf("<footer>"), html.indexOf("</footer>"));
    expect(piede).toContain('href="/THIRD-PARTY-NOTICES.txt"');
  });

  it("forwards an old panel QR link (#pair=) to the IDE", () => {
    expect(js).toContain('"#pair="');
    expect(js).toContain('"/accedi"');
  });

  it("names no price: the paid profiles are «coming soon» (decision of 07-12-2026)", () => {
    expect(html).not.toMatch(/€|\$\s?\d|per month|al mese/);
    expect(html).toContain("Coming soon");
  });

  it("collects no data: «Notify me» and «Contact us» are links that write an email to info@", () => {
    const mail = [...html.matchAll(/href="mailto:([^"?]+)/g)].map((m) => m[1]);
    expect(mail.length).toBeGreaterThanOrEqual(4);
    // Every generic contact goes to info@ (maintainer, 17-12-2026); privacy@ is for privacy only.
    expect(new Set(mail)).toEqual(new Set(["info@soligo.net"]));
    expect(html).toContain('href="mailto:info@soligo.net?subject=Licenza%20commerciale%20SWS"');
    expect(html).not.toMatch(/<form|<input/);
  });
});
