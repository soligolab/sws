/** The presentation page of the cloud (07-12-2026): a static file, outside the
 *  React bundle. These rules keep it honest: it sends nothing to a third party,
 *  every way in leads to `/accedi`, and every text has its Italian version. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const html = readFileSync(join(process.cwd(), "public/presentazione.html"), "utf8");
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

  it("forwards an old panel QR link (#pair=) to the IDE", () => {
    expect(js).toContain('"#pair="');
    expect(js).toContain('"/accedi"');
  });

  it("does not name any price or profile (the business model is not decided)", () => {
    expect(html.toLowerCase()).not.toMatch(/€|\$\d|per month|al mese|enterprise/);
  });
});
