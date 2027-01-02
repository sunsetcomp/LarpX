// Page "Servers": public AmericasM servers. Pure rendering and search; main.ts loads and binds it.
import { esc } from "./helpers";
import { t } from "./i18n";

export type Server = { id: string; name: string; about: string; tags: string[]; players: number; max: number; whitelist: boolean };
export type ServersState = { list: Server[]; installed: boolean; loading: boolean; error: string; at: number; query: string };

export const SERVERS_SITE = "https://americasm.tech/download";
export const SERVERS_MAX_AGE_MS = 60_000;

export function newServersState(): ServersState {
  return { list: [], installed: true, loading: false, error: "", at: 0, query: "" };
}

export function serverIsFull(s: Server): boolean {
  return s.max > 0 && s.players >= s.max;
}

/** Servers that contain every typed word in the name, tags or description. */
export function filterServers(list: Server[], query: string): Server[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return list.filter((s) => {
    const hay = `${s.name} ${s.tags.join(" ")} ${s.about}`.toLowerCase();
    return words.every((w) => hay.includes(w));
  });
}

export function serversSummary(st: ServersState): string {
  if (st.loading) return t("sv.loading");
  if (!st.at) return t("sv.sub");
  return t("sv.count", { n: st.list.length, p: st.list.reduce((sum, s) => sum + s.players, 0) });
}

function serverRow(s: Server, installed: boolean): string {
  const badge = serverIsFull(s) ? `<span class="chip">${esc(t("sv.full"))}</span>`
    : s.whitelist ? `<span class="chip warn" title="${esc(t("sv.whitelist_hint"))}">${esc(t("sv.whitelist"))}</span>` : "";
  return `<div class="runner-row sv-row">
    <div class="sv-players${s.players ? " on" : ""}"><b>${s.players}</b><span>/ ${s.max || "?"}</span></div>
    <div class="rr-main">
      <div class="rr-name"><span class="sv-name" title="${esc(s.name)}">${esc(s.name)}</span>${badge}</div>
      ${s.tags.length ? `<div class="rr-kind">${esc(s.tags.join(" · "))}</div>` : ""}
      ${s.about ? `<div class="rr-path sv-about" title="${esc(s.about)}">${esc(s.about)}</div>` : ""}
    </div>
    <button class="btn primary" data-sv-join="${esc(s.id)}"${installed ? "" : ` disabled title="${esc(t("sv.need"))}"`}>${esc(t("sv.join"))}</button>
  </div>`;
}

export function serversListHtml(st: ServersState): string {
  const empty = (text: string) => `<div class="card empty">${esc(text)}</div>`;
  if (!st.at) return empty(st.error ? t("sv.error", { e: st.error }) : t("sv.loading"));
  const shown = filterServers(st.list, st.query);
  if (!shown.length) return empty(t(st.list.length ? "nothing_found" : "sv.none"));
  return `<div class="runners-list">${shown.map((s) => serverRow(s, st.installed)).join("")}</div>`;
}

export function renderServers(st: ServersState): string {
  return `<section class="page servers-page">
    <div class="page-head">
      <div>
        <h1 class="page-title">${esc(t("nav.servers"))}</h1>
        <div class="page-sub">${esc(serversSummary(st))}</div>
      </div>
      <div class="head-actions">
        <input class="input sv-search" id="svSearch" maxlength="60" autocomplete="off" spellcheck="false" value="${esc(st.query)}" placeholder="${esc(t("sv.search"))}" aria-label="${esc(t("sv.search"))}" />
        <button class="btn ghost" id="svRefresh"${st.loading ? " disabled" : ""}>${esc(t("refresh"))}</button>
      </div>
    </div>
    ${st.installed ? "" : `<div class="card sv-get"><div><h3>${esc(t("sv.need"))}</h3><div class="hint">${esc(t("sv.need_hint"))}</div></div><button class="btn primary" id="svGet">${esc(t("sv.get"))}</button></div>`}
    <div id="svList">${serversListHtml(st)}</div>
    <div class="hint sv-note">${esc(st.at && st.error ? t("sv.error", { e: st.error }) : t("sv.note"))}</div>
  </section>`;
}
