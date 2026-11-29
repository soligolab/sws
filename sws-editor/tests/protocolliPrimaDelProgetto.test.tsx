/** The Protocols tab opened before the project arrives (29-11-2026, collaudo
 *  of the dev.9): a direct link `#config/protocols/…` — also the address after
 *  a rename in the cloud — mounted the tab with no project, and it said «not
 *  saved». The store then counted as dirty, and `loadAllPages` kept the empty
 *  default page in place of the real ones. */
import { act, render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "../src/i18n";

vi.mock("@/api/client", async () => {
  const actual = await vi.importActual<typeof import("@/api/client")>("@/api/client");
  return { ...actual, api: { ...actual.api, statoSorgenti: vi.fn().mockResolvedValue({}) } };
});

import { ProtocolsTab } from "../src/config/schede/ProtocolsTab";
import { selectIsDirty, useAppStore } from "../src/store";

describe("the Protocols tab before the project", () => {
  it("is not dirty before the project arrives, nor after", async () => {
    useAppStore.setState({ project: null as never, pendingSections: {}, configTab: "protocols", configFocus: null, elenchiConfig: {} });
    render(<ProtocolsTab />);
    expect(selectIsDirty(useAppStore.getState())).toBe(false);
    await act(async () => {
      useAppStore.setState({
        project: {
          meta: { name: "p", version: "0.1.0" }, tags: [], types: [], alarms: [], functions: [],
          sources: [{ kind: "opcua", id: "sim", endpoint_url: "opc.tcp://localhost:4840", nodes: [] }],
        } as never,
      });
    });
    expect(selectIsDirty(useAppStore.getState())).toBe(false);
  });

  it("a project with no sources is not dirty either", async () => {
    useAppStore.setState({
      project: { meta: { name: "q", version: "0.1.0" }, tags: [], types: [], alarms: [], functions: [] } as never,
      pendingSections: {}, configTab: "protocols", configFocus: null, elenchiConfig: {},
    });
    render(<ProtocolsTab />);
    expect(selectIsDirty(useAppStore.getState())).toBe(false);
  });
});
