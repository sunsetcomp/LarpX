import { describe, expect, it } from "vitest";
import { filterServers, newServersState, renderServers, serverIsFull, serversListHtml, type Server } from "./servers";

const server = (patch: Partial<Server>): Server => ({ id: "cta:" + "a".repeat(32), name: "Name", about: "", tags: [], players: 0, max: 64, whitelist: false, ...patch });
const loaded = (list: Server[], patch = {}) => ({ ...newServersState(), at: 1, list, ...patch });

describe("servers page", () => {
  it("finds servers by every word in name, tags and description", () => {
    const list = [server({ name: "Leonida RP", tags: ["german"] }), server({ name: "Drift", about: "Rp friendly" })];
    expect(filterServers(list, "rp").length).toBe(2);
    expect(filterServers(list, "  GERMAN rp ").map((s) => s.name)).toEqual(["Leonida RP"]);
    expect(filterServers(list, "").length).toBe(2);
    expect(filterServers(list, "none").length).toBe(0);
  });

  it("knows a full server and one without a limit", () => {
    expect(serverIsFull(server({ players: 64 }))).toBe(true);
    expect(serverIsFull(server({ players: 5, max: 0 }))).toBe(false);
  });

  it("shows what servers say as text, never as markup", () => {
    const evil = `<img src=x onerror="alert(1)">`;
    const html = renderServers(loaded([server({ name: evil, about: evil, tags: [evil], id: `"><b>` })], { query: `"><b>`, error: evil }));
    expect(html).not.toContain("<img");
    expect(html).not.toContain("<b>\"");
    expect(serversListHtml(loaded([server({ name: evil })]))).toContain("&lt;img");
  });

  it("offers AmericasM and no join without it", () => {
    const html = renderServers(loaded([server({})], { installed: false }));
    expect(html).toContain('id="svGet"');
    expect(html).toMatch(/data-sv-join="[^"]+" disabled/);
    expect(renderServers(loaded([server({})]))).not.toContain('id="svGet"');
  });

  it("tells loading, a failure, an empty list and no match apart", () => {
    const texts = [newServersState(), { ...newServersState(), error: "x" }, loaded([]), loaded([server({})], { query: "zzz" })].map(serversListHtml);
    expect(new Set(texts).size).toBe(4);
  });
});
