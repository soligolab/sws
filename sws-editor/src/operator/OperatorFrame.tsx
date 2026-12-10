import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAppStore } from "@/store";
import { useAlarmStream } from "@/ws/alarmStream";
import { localizePageName, resolveMsg } from "@/i18n/projectI18n";
import type { CustomSymbol, FaceplateDef, SynopticPage } from "@/types";
import { clock, useConnection } from "./connection";
import { ConnectionBanner, ConnectionChip } from "./ConnectionStatus";
import { Stage } from "./Stage";
import { PageValues, missingRoleOf } from "./PageValues";
import { CommandSheet } from "./CommandSheet";
import { AlarmsSection, MoreSection, TrendSection, unackedCount } from "./OperatorSections";
import { pageRows, trendTagsOf, type CommandRow } from "./pageValues";

export type OperatorSection = "pages" | "alarms" | "trend" | "more";

const SECTIONS: OperatorSection[] = ["pages", "alarms", "trend", "more"];

const ICON: Record<OperatorSection, React.ReactNode> = {
  pages: <><rect x="3" y="4" width="18" height="14" rx="2" /><path d="M8 21h8" /></>,
  alarms: <path d="M6 16V11a6 6 0 0 1 12 0v5l2 2H4zM10 20a2 2 0 0 0 4 0" />,
  trend: <path d="M3 17l6-6 4 4 8-8" />,
  more: <><circle cx="5" cy="12" r="1.5" /><circle cx="12" cy="12" r="1.5" /><circle cx="19" cy="12" r="1.5" /></>,
};

function Icon({ s, size = 22 }: { s: OperatorSection; size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8} aria-hidden>
      {ICON[s]}
    </svg>
  );
}

/**
 * The operator frame of the phone (phase 2c, board «Specifiche
 * dell'operatore»). The page of the integrator is drawn in pixels for a
 * screen and does not lay out again: the phone puts a frame around it. A
 * header of 56 px, the stage, «In questa pagina», and four sections.
 * With the phone turned, the page fills the screen and the header is one row
 * of 32 px with the chip of the connection.
 */
export function OperatorFrame({ pages, currentPage, onPage, customSymbols, faceplates, onWriteTag, onLogin, onLogout, landscape }: {
  pages: SynopticPage[];
  currentPage: SynopticPage | undefined;
  onPage: (id: string) => void;
  customSymbols: CustomSymbol[];
  faceplates: FaceplateDef[];
  onWriteTag: (tag: string, value: string | number | boolean) => void;
  onLogin: () => void;
  onLogout: () => void;
  landscape?: boolean;
}) {
  const { t } = useTranslation();
  useAlarmStream();
  const conn = useConnection();
  const project = useAppStore((s) => s.project);
  const alarms = useAppStore((s) => s.alarms);
  const tagValues = useAppStore((s) => s.tagValues);
  const user = useAppStore((s) => s.authUser);
  const role = useAppStore((s) => s.authRole);
  const lang = useAppStore((s) => s.projectLang);
  const languages = project?.languages;
  const [section, setSection] = useState<OperatorSection>("pages");
  const [pageList, setPageList] = useState(false);
  const [command, setCommand] = useState<CommandRow | null>(null);
  const offline = conn.state === "offline";
  // No connection: an open confirmation closes without sending anything.
  useEffect(() => { if (offline) setCommand(null); }, [offline]);

  const text = (s: string) => resolveMsg(s, lang, languages);
  const rows = useMemo(() => pageRows(currentPage?.objects ?? [], project?.tags, text),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [currentPage, project?.tags, lang, languages]);
  const trendTags = useMemo(() => trendTagsOf(pages), [pages]);
  const unacked = unackedCount(alarms);
  const index = currentPage ? pages.findIndex((p) => p.id === currentPage.id) : -1;
  const pageName = currentPage ? localizePageName(currentPage.name, lang, languages) : "";
  const plant = project?.meta?.name ?? "";
  const title = section === "pages" ? pageName : t(`operator.section_${section}`);

  const bell = (
    <button type="button" data-testid="op-bell" aria-label={t("operator.bellLabel", { count: unacked })}
      onClick={() => setSection("alarms")} style={{
        position: "relative", display: "grid", placeItems: "center", width: 44, height: 44, borderRadius: 6,
        border: "none", background: "transparent", color: "inherit", cursor: "pointer", flexShrink: 0,
      }}>
      <Icon s="alarms" />
      {unacked > 0 && (
        <span style={{
          position: "absolute", top: 4, right: 2, minWidth: 18, height: 18, padding: "0 4px", boxSizing: "border-box",
          borderRadius: 4, background: "var(--brand-danger, #dc2626)", color: "var(--brand-on-danger, #fff)", fontSize: 11, fontWeight: 700,
          display: "grid", placeItems: "center",
        }}>{unacked}</span>
      )}
    </button>
  );

  const shell: React.CSSProperties = {
    display: "flex", flexDirection: "column", flex: 1, minHeight: 0, overflow: "hidden",
    background: "var(--brand-bg, #0f172a)", color: "var(--brand-text, #e2e8f0)",
    fontFamily: "'IBM Plex Sans', system-ui, sans-serif", fontSize: 14,
  };

  if (landscape) {
    return (
      <div data-testid="operator-frame" data-layout="landscape" style={shell}>
        <header style={{ height: 32, flexShrink: 0, display: "flex", alignItems: "center", gap: 8, padding: "0 8px 0 12px", background: "var(--brand-surface, #1e293b)", borderBottom: "1px solid var(--brand-surface-2, #334155)" }}>
          <div style={{ flex: 1, minWidth: 0, fontWeight: 600, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{pageName}</div>
          <ConnectionChip conn={conn} compact />
        </header>
        <Stage page={currentPage} customSymbols={customSymbols} faceplates={faceplates} stale={offline} lastDataMs={conn.lastDataMs} fill />
      </div>
    );
  }

  return (
    <div data-testid="operator-frame" data-layout="portrait" style={shell}>
      <header style={{ height: 56, flexShrink: 0, display: "flex", alignItems: "center", gap: 8, padding: "0 8px 0 16px", background: "var(--brand-surface, #1e293b)", borderBottom: "1px solid var(--brand-surface-2, #334155)" }}>
        <button type="button" data-testid="op-title" onClick={() => section === "pages" && setPageList(true)}
          style={{ flex: 1, minWidth: 0, textAlign: "left", border: "none", background: "transparent", color: "inherit", padding: 0, cursor: section === "pages" ? "pointer" : "default" }}>
          <div style={{ fontWeight: 600, fontSize: 16, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
            {section === "pages" ? (plant || pageName) : title}
          </div>
          {section === "pages" && index >= 0 && (
            <div style={{ fontSize: 12, color: "var(--brand-text-muted, #94a3b8)" }}>
              {t("operator.pageOf", { n: index + 1, total: pages.length })}{plant ? ` · ${pageName}` : ""}{pages.length > 1 ? " ▾" : ""}
            </div>
          )}
        </button>
        <ConnectionChip conn={conn} />
        {bell}
      </header>

      <ConnectionBanner conn={conn} />

      <main style={{ flex: 1, minHeight: 0, overflowY: "auto" }}>
        {section === "pages" && (
          <>
            <Stage page={currentPage} customSymbols={customSymbols} faceplates={faceplates} stale={offline}
              lastDataMs={conn.lastDataMs} maxHeight={Math.round(window.innerHeight * 0.45)} />
            <section aria-label={t("operator.inThisPage")} style={{ padding: "8px 16px" }}>
              <div style={{ fontSize: 11, fontWeight: 600, letterSpacing: ".08em", textTransform: "uppercase", color: "var(--brand-text-muted, #94a3b8)", padding: "4px 0 6px" }}>
                {offline && conn.lastDataMs !== null ? t("operator.valuesStoppedAt", { time: clock(conn.lastDataMs) }) : t("operator.inThisPage")}
              </div>
              <PageValues rows={rows} connection={conn.state} onCommand={setCommand} onLogin={onLogin} />
            </section>
          </>
        )}
        {section === "alarms" && <AlarmsSection offline={offline} />}
        {section === "trend" && <TrendSection tags={trendTags} />}
        {section === "more" && <MoreSection onLogin={onLogin} onLogout={onLogout} />}
      </main>

      <nav aria-label={t("operator.sections")} style={{ height: 64, flexShrink: 0, display: "grid", gridTemplateColumns: "repeat(4, minmax(0, 1fr))", background: "var(--brand-surface, #1e293b)", borderTop: "1px solid var(--brand-surface-2, #334155)" }}>
        {SECTIONS.map((s) => {
          const on = section === s;
          return (
            <button key={s} type="button" data-testid={`op-section-${s}`} aria-current={on ? "page" : undefined}
              onClick={() => { if (on && s === "pages") setPageList(true); setSection(s); }}
              style={{
                display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 2,
                border: "none", background: "transparent", cursor: "pointer", fontSize: 12,
                color: on ? "var(--brand-text, #e2e8f0)" : "var(--brand-text-muted, #94a3b8)", fontWeight: on ? 600 : 400,
                boxShadow: on ? "inset 0 2px 0 var(--brand-primary, #c2500f)" : "none",
              }}>
              <Icon s={s} />
              <span>{t(`operator.section_${s}`)}{s === "alarms" && unacked > 0 ? ` ${unacked}` : ""}</span>
            </button>
          );
        })}
      </nav>

      {pageList && (
        <div data-testid="op-page-list" onClick={() => setPageList(false)} style={{ position: "fixed", inset: 0, zIndex: 9400, background: "rgba(0,0,0,0.5)", display: "flex", alignItems: "flex-end" }}>
          <div role="dialog" aria-label={t("operator.section_pages")} onClick={(e) => e.stopPropagation()} style={{
            width: "100%", maxHeight: "70vh", overflowY: "auto", boxSizing: "border-box", padding: "12px 16px 16px",
            borderRadius: "8px 8px 0 0", background: "var(--brand-surface, #1e293b)", borderTop: "1px solid var(--brand-border, #475569)",
          }}>
            <div style={{ fontSize: 11, fontWeight: 600, letterSpacing: ".08em", textTransform: "uppercase", color: "var(--brand-text-muted, #94a3b8)", padding: "4px 0 8px" }}>{t("operator.section_pages")}</div>
            {pages.map((p) => (
              <button key={p.id} type="button" data-testid={`op-page-${p.id}`} aria-current={p.id === currentPage?.id ? "page" : undefined}
                onClick={() => { onPage(p.id); setPageList(false); }}
                style={{
                  display: "block", width: "100%", textAlign: "left", minHeight: 48, padding: "0 12px", marginBottom: 4,
                  borderRadius: 6, cursor: "pointer", color: "inherit", fontSize: 16,
                  border: "1px solid var(--brand-surface-2, #334155)",
                  background: p.id === currentPage?.id ? "var(--brand-surface-2, #334155)" : "transparent",
                  fontWeight: p.id === currentPage?.id ? 600 : 400,
                  boxShadow: p.id === currentPage?.id ? "inset 2px 0 0 var(--brand-primary, #c2500f)" : "none",
                }}>{localizePageName(p.name, lang, languages)}</button>
            ))}
          </div>
        </div>
      )}

      {command && (
        <CommandSheet
          row={command}
          title={plant || pageName}
          current={tagValues[command.stateTag]}
          connection={conn.state}
          user={user}
          role={role}
          missingRole={missingRoleOf(command, role, project?.tags, project?.types)}
          valueLabels={project?.tags?.find((x) => x.id === command.stateTag)?.value_labels}
          onWrite={onWriteTag}
          onClose={() => setCommand(null)}
          onLogin={() => { setCommand(null); onLogin(); }}
        />
      )}
    </div>
  );
}
