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
    const esterni = [...html.matchAll(/(?:src|href)="(https?:)?\/\/[^"]+"/g)].map((m) => m[0]);
    expect(esterni).toEqual([]);
    expect(js).not.toMatch(/https?:\/\//);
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
