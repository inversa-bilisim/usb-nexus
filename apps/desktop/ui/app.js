// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

// USB Nexus desktop UI. Talks to the service through two Tauri commands:
//   api({request})   -> forwards a request to the local service API
//   ui_strings({lang}) -> translated message templates
//
// All text coming from the service or remote computers is inserted with
// textContent, never as HTML.

"use strict";

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);

const state = {
  os: "linux",
  lang: null,
  languages: [],
  messages: {},
  view: "this",
  selected: null, // fingerprint of the computer shown on the network page
  status: null,
  attachments: [], // this computer's attachments, from the last refresh
  attachmentsCount: 0,
  serviceDown: false,
  pollTimer: null,
  shownRequests: new Set(), // pairing requests already put on screen
};

// ---------------------------------------------------------------- i18n

function t(id, args = {}) {
  const tpl = state.messages[id];
  if (tpl === undefined) return id;
  return tpl.replace(/\{(\w+)\}/g, (_, k) => (k in args ? String(args[k]) : ""));
}

async function loadStrings(lang) {
  const s = await invoke("ui_strings", { lang: lang || null });
  state.os = s.os;
  state.user = s.user || null;
  state.lang = s.lang;
  state.languages = s.languages;
  state.messages = s.messages;
  document.documentElement.lang = s.lang;
  if (!window.USBNEXUS_WEB) invoke("set_language", { lang: s.lang }).catch(() => {});
}

function errorText(err) {
  const code = (err && err.code) || "other";
  if (code === "pairing_required") return t("err-not-trusted");
  const key = "err-" + code.replace(/_/g, "-");
  if (code !== "other" && key in state.messages) return t(key);
  return t("err-other", { detail: (err && err.message) || String(err) });
}

// ---------------------------------------------------------------- DOM helpers

function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k === "class") el.className = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (v === true) el.setAttribute(k, "");
    else el.setAttribute(k, v);
  }
  for (const c of children.flat()) {
    if (c === null || c === undefined || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

const ICONS = {
  computer: "M4 5h16v10H4zM2 19h20M9 15v4M15 15v4",
  network: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.5 2.7 3.8 5.7 3.8 9s-1.3 6.3-3.8 9c-2.5-2.7-3.8-5.7-3.8-9S9.5 5.7 12 3z",
  plug: "M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4",
  link: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
  usb: "M12 2v14M12 2l-2.5 3h5zM8 9v3l4 3M16 7v4l-4 3M6.5 7h3v2h-3zM16 5.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3zM12 16a2 2 0 1 0 0 4 2 2 0 0 0 0-4z",
  refresh: "M20 11a8 8 0 0 0-14.9-3M4 4v4h4M4 13a8 8 0 0 0 14.9 3M20 20v-4h-4",
  back: "M15 18l-6-6 6-6",
  plus: "M12 5v14M5 12h14",
  chevron: "M9 6l6 6-6 6",
  clock: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  settings: "M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1M15 4v4M9 10v4M17 16v4",
  shield: "M12 3l7 3v5c0 4.5-3 8.3-7 10-4-1.7-7-5.5-7-10V6z",
  download: "M12 4v11M7 10l5 5 5-5M5 20h14",
  pencil: "M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4",
};

function icon(name, cls) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.8");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");
  if (cls) svg.setAttribute("class", cls);
  const p = document.createElementNS(ns, "path");
  p.setAttribute("d", ICONS[name]);
  svg.append(p);
  return svg;
}

const hex4 = (v) => (v === null || v === undefined ? "????" : v.toString(16).padStart(4, "0"));
const shortFp = (fp) => (fp || "").slice(0, 16).match(/.{1,4}/g)?.join("-") || "";

function deviceName(d) {
  const name = [d.manufacturer, d.product].filter(Boolean).join(" ");
  return name || t("gui-unnamed-device");
}

// Remembers remote device names so "Connected devices" can show them.
const names = {
  get(server, device) {
    try {
      return JSON.parse(localStorage.getItem("names") || "{}")[server + "/" + device];
    } catch {
      return undefined;
    }
  },
  put(server, device, name) {
    try {
      const all = JSON.parse(localStorage.getItem("names") || "{}");
      all[server + "/" + device] = name;
      localStorage.setItem("names", JSON.stringify(all));
    } catch {
      /* storage unavailable: names are a convenience only */
    }
  },
};

function toast(text, kind) {
  const el = h("div", { class: "toast" + (kind === "error" ? " error" : "") }, text);
  document.getElementById("toasts").append(el);
  setTimeout(() => el.remove(), kind === "error" ? 7000 : 4000);
}

// ---------------------------------------------------------------- API

class ServiceDown extends Error {}

async function api(cmd, args = {}) {
  try {
    const data = await invoke("api", { request: { cmd, ...args } });
    if (state.serviceDown) {
      state.serviceDown = false;
      render();
    }
    return data;
  } catch (err) {
    if (err && (err.code === "service_unavailable" || err.code === "permission_denied")) {
      if (!state.serviceDown || state.serviceDownReason !== err.code) {
        state.serviceDown = true;
        state.serviceDownReason = err.code;
        render();
      }
      throw new ServiceDown(err.message);
    }
    throw err;
  }
}

/** Runs an action, reporting failures as a toast. */
async function act(fn) {
  try {
    await fn();
  } catch (err) {
    if (!(err instanceof ServiceDown)) toast(errorText(err), "error");
  }
}

// ---------------------------------------------------------------- modal

function openModal(content, { onClose, wide = false } = {}) {
  const backdrop = document.getElementById("modal");
  const box = h("div", { class: "modal" + (wide ? " wide" : ""), role: "dialog", "aria-modal": "true" }, content);
  backdrop.replaceChildren(box);
  backdrop.hidden = false;
  const close = () => {
    backdrop.hidden = true;
    backdrop.replaceChildren();
    document.removeEventListener("keydown", onKey);
    onClose && onClose();
  };
  const onKey = (e) => e.key === "Escape" && close();
  document.addEventListener("keydown", onKey);
  // Returning false from an onclick property would cancel clicks inside the
  // dialog (checkboxes, submit buttons), so nothing is returned.
  backdrop.onclick = (e) => {
    if (e.target === backdrop) close();
  };
  setTimeout(() => (box.querySelector("input, .btn.primary, .btn") || box).focus(), 0);
  return close;
}

// ---------------------------------------------------------------- sidebar

const VIEWS = [
  ["this", "computer", "gui-nav-this-computer"],
  ["network", "network", "gui-nav-network"],
  ["history", "clock", "gui-nav-history"],
  ["settings", "settings", "gui-nav-settings"],
];

/** What this computer is set up for (both until the service says). */
function roles() {
  return (state.status && state.status.roles) || { server: true, client: true };
}

/** The pages; sections of a role this computer does not have are hidden
 * on the pages themselves. */
function visibleViews() {
  return VIEWS;
}

function renderSidebar() {
  const nav = document.getElementById("nav");
  nav.setAttribute("aria-label", t("gui-nav-this-computer"));
  nav.replaceChildren(
    ...visibleViews().map(([id, ic, key]) =>
      h(
        "button",
        {
          class: "nav-item",
          "aria-current": state.view === id ? "page" : null,
          onclick: () => go(id),
        },
        icon(ic),
        h("span", {}, t(key)),
      ),
    ),
  );

  const me = document.getElementById("me");
  me.replaceChildren(
    ...(state.status
      ? [
          h("div", { class: "me-name", title: t("gui-nav-this-computer") }, state.status.name),
          (state.status.addresses || []).length ? h("div", { class: "me-fp" }, state.status.addresses[0]) : null,
        ]
      : []),
  );

  document.getElementById("lang-label").textContent = t("gui-language");
  const sel = document.getElementById("lang");
  sel.replaceChildren(...state.languages.map(([code, name]) => h("option", { value: code, selected: code === state.lang }, name)));
  sel.onchange = async () => {
    try {
      localStorage.setItem("lang", sel.value);
    } catch {
      /* not persisted */
    }
    await loadStrings(sel.value);
    render();
  };
}

function go(view) {
  state.view = view;
  render();
  document.getElementById("main").focus();
}

// ---------------------------------------------------------------- pages

function pageHead(title, subtitle, ...actions) {
  return h(
    "div",
    { class: "page-head" },
    h("div", {}, h("h1", {}, title), subtitle ? h("p", {}, subtitle) : null),
    actions.length ? h("div", { class: "actions" }, actions) : null,
  );
}

function list(rows, emptyText) {
  return h("div", { class: "list" }, rows.length ? rows : h("div", { class: "empty" }, emptyText));
}

function deviceMeta(d, extra = []) {
  return h(
    "div",
    { class: "row-meta" },
    d.busid ? h("span", { class: "mono" }, d.busid) : null,
    h("span", { class: "mono" }, `${hex4(d.vendor_id)}:${hex4(d.product_id)}`),
    d.speed ? h("span", {}, d.speed) : null,
    d.by_port ? h("span", { title: t("gui-tracked-by-port-hint") }, t("gui-tracked-by-port")) : null,
    ...extra,
  );
}

// Short description of who may use a shared device.
function accessLabel(d) {
  if (d.open_to_all) return t("gui-access-everyone");
  const n = (d.access && d.access.allowed && d.access.allowed.length) || 0;
  return n ? t("gui-access-some", { count: n }) : t("gui-access-nobody");
}

// ---------------------------------------------------------------- this computer

/** Address part of `host:port` (brackets of IPv6 removed). */
function hostOf(addr) {
  return (addr || "").replace(/:\d+$/, "").replace(/^\[|\]$/g, "");
}

/** A computer's host name, unless it is just its chosen name again. */
function distinctHost(name, hostname) {
  return hostname && hostname.toLowerCase() !== (name || "").toLowerCase() ? hostname : null;
}

/** Address and host name of a computer, for a meta line. */
function addressParts(address, name, hostname) {
  const host = distinctHost(name, hostname);
  return [address ? h("span", { class: "mono" }, address) : null, host ? h("span", { class: "mono" }, host) : null];
}

/** m:ss */
function mmss(secs) {
  const s = Math.max(0, Math.round(secs));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function sectionHead(title, hint) {
  return h(
    "div",
    { class: "section-head" },
    h("h2", { class: "section-title" }, title),
    hint ? h("span", { class: "muted small-text" }, hint) : null,
  );
}

/** Paired computers (both directions are one pairing), by name. */
function pairedComputers(peers) {
  const all = new Map();
  for (const p of [...peers.servers, ...peers.clients]) {
    const had = all.get(p.fingerprint);
    all.set(p.fingerprint, { ...p, ...(had || {}), last_addr: (had && had.last_addr) || p.last_addr });
  }
  return [...all.values()].sort((a, b) => a.name.localeCompare(b.name));
}

// This computer: its name and address, its USB devices (sharing), and the
// devices of other computers it uses.
async function pageThis() {
  const r = roles();
  const status = state.status || (await api("status"));
  const header = h(
    "section",
    { class: "me-card" },
    h("div", { class: "tile on big" }, icon("computer")),
    h(
      "div",
      { class: "row-body" },
      h(
        "div",
        { class: "name-line" },
        h("h1", {}, status.name),
        h("button", { class: "btn ghost icon-only", title: t("gui-rename"), "aria-label": t("gui-rename"), onclick: () => act(() => renameDialog(status)) }, icon("pencil")),
      ),
      h(
        "div",
        { class: "row-meta" },
        ...(status.addresses || []).slice(0, 2).map((a) => h("span", { class: "mono" }, a)),
        distinctHost(status.name, status.hostname) ? h("span", { class: "mono" }, status.hostname) : null,
      ),
    ),
    h("span", { class: "badge ok" }, t("gui-service-running")),
  );
  const parts = [header];
  if (r.server) parts.push(...(await myDevicesSection()));
  if (r.client) parts.push(...(await attachedSection()));
  return parts;
}

// Changing the name other computers see; warns (but allows it) when another
// computer already uses the name.
async function renameDialog(status) {
  const peers = await api("peers");
  discover(false);
  const others = () => {
    const names = new Map();
    for (const p of [...pairedComputers(peers), ...(lastDiscovery || [])]) {
      if (p.fingerprint !== status.fingerprint) names.set(p.fingerprint, p.name);
    }
    return [...names.values()].map((n) => n.trim().toLowerCase());
  };
  const input = h("input", { type: "text", value: status.name, maxlength: "40", autocomplete: "off", required: true });
  const warn = h("p", { class: "note warn-text", role: "status" });
  const errorEl = h("div", { class: "form-error", role: "alert" });
  const save = h("button", { class: "btn primary", type: "submit" }, t("gui-save"));
  const check = () => {
    const v = input.value.trim();
    save.disabled = !v;
    warn.textContent = v && others().includes(v.toLowerCase()) ? t("gui-name-taken", { name: v }) : "";
    warn.hidden = !warn.textContent;
  };
  input.addEventListener("input", check);
  check();
  const form = h(
    "form",
    {
      onsubmit: async (e) => {
        e.preventDefault();
        errorEl.textContent = "";
        const name = input.value.trim();
        if (name === status.name) return close();
        save.disabled = true;
        try {
          await api("set_name", { name });
        } catch (err) {
          save.disabled = false;
          if (!(err instanceof ServiceDown)) errorEl.textContent = errorText(err);
          return;
        }
        close();
        toast(t("gui-saved"));
        state.status = await api("status");
        await render();
      },
    },
    h("h2", {}, t("gui-rename-title")),
    h("p", {}, t("gui-rename-body")),
    h("label", { class: "field" }, t("gui-computer-name"), input),
    warn,
    distinctHost("", status.hostname) ? h("p", { class: "note muted" }, t("gui-rename-hostname", { hostname: status.hostname })) : null,
    errorEl,
    h("div", { class: "modal-actions" }, h("button", { class: "btn", type: "button", onclick: () => close() }, t("gui-cancel")), save),
  );
  const close = openModal(form);
  input.focus();
  input.select();
}

async function myDevicesSection() {
  const devices = await api("local_devices");
  // Shared devices first.
  devices.sort((a, b) => Number(b.shared) - Number(a.shared));
  const rows = devices.map((d) => {
    names.put("local", d.id, deviceName(d));
    const toggle = h("button", {
      class: "switch",
      role: "switch",
      "aria-checked": String(d.shared),
      "aria-label": t("gui-share") + " " + deviceName(d),
      title: t("gui-share"),
    });
    toggle.addEventListener("click", (e) => {
      e.stopPropagation();
      if (!d.shared) return act(() => shareDialog(d));
      act(async () => {
        toggle.disabled = true;
        await api("set_shared", { device: d.id, shared: false });
        await refresh();
      });
    });
    let use = null;
    if (d.used_by) {
      const waiting = (d.queue || []).length;
      use = h(
        "span",
        { class: "badge ok" },
        waiting ? t("gui-used-by-waiting", { name: d.used_by, count: waiting }) : t("gui-used-by", { name: d.used_by }),
      );
    } else if (!d.present) use = h("span", { class: "badge warn" }, t("gui-not-plugged-in"));
    const n = (d.access && d.access.allowed && d.access.allowed.length) || 0;
    const access = d.shared
      ? h("span", { class: "badge accent plain", title: accessLabel(d) }, d.open_to_all ? t("gui-badge-everyone") : t("gui-badge-computers", { count: n }))
      : null;
    // Shared devices open their details (use, queue, handover, access).
    const open = () => act(() => deviceDialog(d.id));
    return h(
      "div",
      {
        class: "row" + (d.present ? "" : " absent") + (d.shared ? " clickable" : ""),
        role: d.shared ? "button" : null,
        tabindex: d.shared ? "0" : null,
        onclick: d.shared ? open : null,
        onkeydown: d.shared ? (e) => e.key === "Enter" && open() : null,
      },
      toggle,
      h("div", { class: "tile" + (d.shared && d.present ? " on" : "") }, icon("usb")),
      h(
        "div",
        { class: "row-body" },
        h("div", { class: "row-title" }, deviceName(d)),
        deviceMeta(d, [h("span", {}, d.shared ? t("gui-shared") : t("gui-not-shared"))]),
      ),
      h("div", { class: "row-end" }, use, access, d.shared ? icon("chevron") : null),
    );
  });
  return [sectionHead(t("gui-my-devices"), t("gui-my-devices-hint")), list(rows, t("gui-no-local-devices"))];
}

// Sharing a device: who may use it.
async function shareDialog(d) {
  const computers = pairedComputers(await api("peers"));
  const boxes = computers.map((p) =>
    h(
      "label",
      { class: "check" },
      h("input", { type: "checkbox", value: p.fingerprint }),
      h("span", {}, p.name),
      p.last_addr ? h("span", { class: "mono muted" }, hostOf(p.last_addr)) : null,
    ),
  );
  const listBox = h("div", { class: "checks indent" }, boxes.length ? boxes : h("div", { class: "muted" }, t("gui-no-paired-yet")));
  const errorEl = h("div", { class: "form-error", role: "alert" });
  const form = h(
    "form",
    {
      onchange: () => update(),
      onsubmit: async (e) => {
        e.preventDefault();
        errorEl.textContent = "";
        const selected = checkedValue(form, "mode") === "selected";
        try {
          await api("set_shared", {
            device: d.id,
            shared: true,
            access: selected ? "selected" : "open",
            allowed: selected ? [...listBox.querySelectorAll("input:checked")].map((i) => i.value) : null,
          });
          close();
          refresh();
        } catch (err) {
          if (!(err instanceof ServiceDown)) errorEl.textContent = errorText(err);
        }
      },
    },
    h("h2", {}, t("gui-share-title", { name: deviceName(d) })),
    h("p", {}, t("gui-share-body")),
    h(
      "div",
      { class: "choices" },
      choice("mode", "open", true, t("gui-access-mode-open"), t("gui-access-mode-open-body")),
      choice("mode", "selected", false, t("gui-access-mode-selected"), t("gui-access-mode-selected-body")),
    ),
    listBox,
    h("p", { class: "note muted" }, t("gui-share-later")),
    errorEl,
    h(
      "div",
      { class: "modal-actions" },
      h("button", { class: "btn", type: "button", onclick: () => close() }, t("gui-cancel")),
      h("button", { class: "btn primary", type: "submit" }, t("gui-share")),
    ),
  );
  const update = () => {
    listBox.hidden = checkedValue(form, "mode") !== "selected";
  };
  update();
  const close = openModal(form);
}

// Remote devices attached to this computer.
function attachBadge(a) {
  switch (a.state) {
    case "attached":
      return h("span", { class: "badge ok" }, t("gui-state-attached"));
    case "connecting":
      return h("span", { class: "badge busy accent" }, t("gui-state-connecting"));
    case "retrying":
      return h("span", { class: "badge busy warn" }, t("gui-state-retrying", { seconds: a.seconds }));
    case "waiting":
      return a.error && a.error.code === "access_denied"
        ? h("span", { class: "badge danger" }, t("gui-no-permission"))
        : h("span", { class: "badge busy warn" }, t("gui-state-waiting-device"));
    case "queued":
      return h("span", { class: "badge busy warn" }, t("gui-state-queued", { position: a.position }));
    case "paused":
      return h("span", { class: "badge" }, t("gui-state-paused"));
    case "stopped":
      return h("span", { class: "badge" }, t("gui-state-stopped"));
    default:
      return h("span", { class: "badge danger" }, t("gui-state-failed"));
  }
}

async function attachedSection() {
  const items = await api("attachments");
  state.attachments = items;
  state.attachmentsCount = items.filter((a) => a.state === "attached").length;
  const rows = items.map((a) => {
    const title = a.name || names.get(a.server, a.device) || t("gui-unnamed-device");
    const paused = a.state === "paused";
    const ended = a.state === "failed" || a.state === "stopped";
    const call = (cmd, args) => () => act(async () => (await api(cmd, { server: a.server, device: a.device, ...args }), refresh()));
    // Technical detail stays available as a tooltip.
    const detail =
      a.state === "failed"
        ? h("div", { class: "error-line", title: a.error.message }, errorText(a.error))
        : a.state === "retrying" && a.error
          ? h("div", { class: "row-meta", title: a.error.message }, errorText(a.error))
          : null;
    return h(
      "div",
      { class: "row" },
      h("div", { class: "tile" + (a.state === "attached" ? " on" : "") }, icon("plug")),
      h(
        "div",
        { class: "row-body" },
        h("div", { class: "row-title" }, title),
        h("div", { class: "row-meta" }, h("span", {}, t("gui-from-computer", { name: a.server_name || shortFp(a.server) }))),
        detail,
      ),
      h(
        "div",
        { class: "row-end" },
        attachBadge(a),
        ended
          ? h("button", { class: "btn", onclick: call("attach") }, t("gui-reconnect"))
          : h(
              "button",
              { class: "btn" + (paused ? " primary" : ""), onclick: call("set_attachment_paused", { paused: !paused }) },
              paused ? t("gui-resume") : t("gui-pause"),
            ),
        h("button", { class: "btn danger", onclick: call("detach") }, t("gui-delete")),
      ),
    );
  });
  return [sectionHead(t("gui-attached-title"), t("gui-attached-hint")), list(rows, t("gui-attached-empty"))];
}

// Pairing PIN shown on this computer (for computers that cannot ask for
// approval, or when nobody is at this one).
async function showPin() {
  const view = await api("open_pairing", { seconds: 300 });
  const total = view.remaining_secs;
  const before = new Set(pairedComputers(await api("peers")).map((p) => p.fingerprint));
  const pinEl = h("div", { class: "pin", "aria-live": "polite" }, view.pin.replace(/(\d{3})(\d{3})/, "$1 $2"));
  const bar = h("div");
  bar.style.width = "100%";
  const label = h("div", { class: "meter-label" });
  let timer;
  const stop = async () => {
    clearInterval(timer);
    await api("close_pairing").catch(() => {});
  };
  const close = openModal(
    [
      h("h2", {}, t("gui-pin-title")),
      h("p", {}, t("gui-pin-body")),
      pinEl,
      h("div", { class: "meter" }, bar),
      label,
      h("div", { class: "modal-actions" }, h("button", { class: "btn", onclick: () => close() }, t("gui-pin-stop"))),
    ],
    { onClose: stop },
  );
  const tick = async () => {
    const s = await api("status").catch(() => null);
    if (!s) return;
    if (s.pairing) {
      bar.style.width = `${(100 * s.pairing.remaining_secs) / total}%`;
      label.textContent = t("gui-pin-remaining", { seconds: s.pairing.remaining_secs });
      return;
    }
    clearInterval(timer);
    // The window closes after a successful pairing; find who joined.
    const peers = await api("peers").catch(() => null);
    const added = peers && pairedComputers(peers).find((p) => !before.has(p.fingerprint));
    if (added) {
      close();
      toast(t("gui-pair-done", { name: added.name }));
      refresh();
    } else {
      pinEl.textContent = "— — —";
      label.textContent = t("gui-pin-expired");
    }
  };
  label.textContent = t("gui-pin-remaining", { seconds: total });
  timer = setInterval(tick, 1000);
}

// ---------------------------------------------------------------- network

let lastDiscovery = null;
let lastDiscoveryAt = 0;
let discovering = false;
// Devices of paired computers: fingerprint -> { at, devices, error, loading }.
const remoteCache = new Map();

/** Looks for computers on the network (again after 30 s, or when asked). */
async function discover(force) {
  if (discovering || (!force && lastDiscovery && Date.now() - lastDiscoveryAt < 30000)) return;
  discovering = true;
  try {
    lastDiscovery = await api("discover", { seconds: 3 });
  } catch (err) {
    if (!(err instanceof ServiceDown)) toast(errorText(err), "error");
    lastDiscovery = lastDiscovery || [];
  } finally {
    lastDiscoveryAt = Date.now();
    discovering = false;
  }
  if (state.view === "network" && document.getElementById("modal").hidden) render();
}

/** Fetches the devices a paired computer shares, in the background. */
function loadRemote(fp) {
  const c = remoteCache.get(fp) || {};
  if (c.loading || (c.at && Date.now() - c.at < 2000)) return c;
  c.loading = true;
  remoteCache.set(fp, c);
  api("remote_devices", { server: fp })
    .then(
      (devices) => Object.assign(c, { devices, error: null, at: Date.now() }),
      (err) => {
        if (!(err instanceof ServiceDown)) Object.assign(c, { error: err, at: Date.now() });
      },
    )
    .finally(() => {
      c.loading = false;
      if (state.view === "network" && state.selected === fp && document.getElementById("modal").hidden) render();
    });
  return c;
}

function computerRow(p, { selected, end, onclick }) {
  return h(
    "div",
    {
      class: "row compact" + (onclick ? " clickable" : "") + (selected ? " selected" : "") + (p.online === false ? " absent" : ""),
      role: onclick ? "button" : null,
      tabindex: onclick ? "0" : null,
      onclick,
      onkeydown: onclick ? (e) => e.key === "Enter" && onclick() : null,
    },
    h("div", { class: "tile" + (p.online ? " on" : "") }, icon(p.blocked ? "shield" : "computer")),
    h(
      "div",
      { class: "row-body" },
      h("div", { class: "row-title" }, p.name),
      h(
        "div",
        { class: "row-meta" },
        ...(p.online === false
          ? [h("span", {}, t("gui-offline")), ...addressParts(null, p.name, p.hostname)]
          : addressParts(p.address ? hostOf(p.address) : null, p.name, p.hostname)),
      ),
    ),
    h("div", { class: "row-end" }, end),
  );
}

// Computers on the network: paired ones (click to see their devices), the
// others with a "Pair" button, and blocked ones.
async function pageNetwork() {
  const peers = await api("peers");
  discover(false);
  const found = new Map((lastDiscovery || []).map((d) => [d.fingerprint, d]));
  const paired = pairedComputers(peers).map((p) => {
    const d = found.get(p.fingerprint);
    const c = remoteCache.get(p.fingerprint);
    const reachable = c && c.devices && !c.error && Date.now() - c.at < 15000;
    return {
      ...p,
      name: (d && d.name) || p.name,
      hostname: (d && d.hostname) || p.hostname,
      address: (d && d.address) || p.last_addr,
      online: !!d || !!reachable,
    };
  });
  paired.sort((a, b) => Number(b.online) - Number(a.online) || a.name.localeCompare(b.name));
  const known = new Set([...paired, ...peers.blocked].map((p) => p.fingerprint));
  const others = (lastDiscovery || []).filter((d) => !known.has(d.fingerprint));
  if (state.selected && !paired.some((p) => p.fingerprint === state.selected)) state.selected = null;
  if (!state.selected && paired.length) state.selected = (paired.find((p) => p.online) || paired[0]).fingerprint;

  const pairedRows = paired.map((p) =>
    computerRow(p, {
      selected: p.fingerprint === state.selected,
      end: icon("chevron"),
      onclick: () => {
        state.selected = p.fingerprint;
        render();
      },
    }),
  );
  const foundRows = others.map((d) =>
    computerRow(d, {
      end: h("button", { class: "btn primary small", onclick: () => act(() => requestPairing(d.address, d.name)) }, t("gui-pair")),
    }),
  );
  const blockedRows = peers.blocked.map((p) =>
    computerRow(
      { ...p, address: p.last_addr, blocked: true },
      {
        end: h(
          "button",
          { class: "btn small", onclick: () => act(async () => (await api("unblock", { fingerprint: p.fingerprint }), render())) },
          t("gui-unblock"),
        ),
      },
    ),
  );
  const left = h(
    "div",
    { class: "net-list" },
    h("h2", { class: "section-title" }, t("gui-paired-section")),
    list(pairedRows, t("gui-no-paired-yet")),
    h("h2", { class: "section-title" }, t("gui-found-section"), discovering ? h("span", { class: "badge busy" }, t("gui-searching")) : null),
    list(foundRows, lastDiscovery === null ? t("gui-searching") : t("gui-none-found")),
    h(
      "p",
      { class: "note muted" },
      state.status && (state.status.networks || []).length
        ? t("gui-networks-scanned", { networks: state.status.networks.join(", ") })
        : t("gui-networks-hint"),
    ),
    blockedRows.length ? [h("h2", { class: "section-title" }, t("gui-blocked-section")), list(blockedRows, "")] : null,
  );
  const selected = paired.find((p) => p.fingerprint === state.selected);
  const right = selected ? computerPanel(selected) : h("section", { class: "panel empty-panel" }, h("p", { class: "muted" }, t("gui-pick-computer")));
  return [
    pageHead(
      t("gui-network-title"),
      t("gui-network-subtitle"),
      h("button", { class: "btn", onclick: () => addressDialog() }, icon("plus"), t("gui-add-by-address")),
      h("button", { class: "btn", onclick: () => act(showPin) }, t("gui-pin-of-this")),
      h("button", { class: "btn", onclick: () => discover(true) }, icon("refresh"), t("gui-refresh")),
    ),
    h("div", { class: "net-split" }, left, right),
  ];
}

// State of a device of computer `fp` added to this one: the same badge as on
// "This computer" ("Waiting for the device", "Paused", ...), as "added"
// does not mean connected.
function hereBadge(fp, d) {
  const a = (state.attachments || []).find((a) => a.server === fp && (a.device === d.id || (d.busid && a.device === d.busid)));
  return a ? attachBadge(a) : h("span", { class: "badge ok" }, t("gui-added-here"));
}

// One paired computer: the devices it lets this computer use, and its details.
function computerPanel(p) {
  const c = loadRemote(p.fingerprint);
  let body;
  if (!roles().client) body = h("div", { class: "empty small" }, t("gui-panel-no-client"));
  else if (c.devices && !c.error) {
    const rows = c.devices
      .filter((d) => d.allowed)
      .map((d) => {
        names.put(p.fingerprint, d.id, deviceName(d));
        const add = h(
          "button",
          {
            class: "btn small" + (d.in_use ? "" : " primary"),
            title: d.present ? null : t("gui-connect-when-plugged-in"),
            onclick: () =>
              act(async () => {
                await api("attach", { server: p.fingerprint, device: d.id });
                toast(t("gui-state-connecting") + " " + deviceName(d));
                remoteCache.delete(p.fingerprint);
                setTimeout(refresh, 800);
              }),
          },
          icon("plus"),
          t("gui-add"),
        );
        const detach = h(
          "button",
          {
            class: "btn small",
            onclick: () =>
              act(async () => {
                await api("detach", { server: p.fingerprint, device: d.id });
                remoteCache.delete(p.fingerprint);
                await refresh();
              }),
          },
          t("gui-detach"),
        );
        const end = d.attached_here
          ? detach
          : [
              d.in_use ? h("span", { class: "badge warn" }, t("gui-in-use-elsewhere")) : null,
              d.present ? null : h("span", { class: "badge warn" }, t("gui-not-plugged-in")),
              add,
            ];
        return h(
          "div",
          { class: "row" + (d.present ? "" : " absent") },
          h("div", { class: "tile" + (d.attached_here ? " on" : "") }, icon("usb")),
          h(
            "div",
            { class: "row-body" },
            h("div", { class: "row-title" }, deviceName(d), d.attached_here ? hereBadge(p.fingerprint, d) : null),
            deviceMeta(d),
          ),
          h("div", { class: "row-end" }, end),
        );
      });
    body = [list(rows, t("gui-no-remote-devices")), h("p", { class: "note muted" }, t("gui-only-allowed-note"))];
  } else if (c.error) body = h("p", { class: "form-error", title: c.error.message || "" }, errorText(c.error));
  else body = h("p", { class: "muted" }, t("gui-loading"));
  return h(
    "section",
    { class: "panel" },
    h(
      "div",
      { class: "panel-head" },
      h("div", { class: "tile on" }, icon("computer")),
      h(
        "div",
        { class: "row-body" },
        h("div", { class: "name-line" }, h("h2", {}, p.name), h("span", { class: "badge" + (p.online ? " ok" : "") }, p.online ? t("gui-online") : t("gui-offline"))),
        h("div", { class: "row-meta" }, ...addressParts(p.address ? hostOf(p.address) : null, p.name, p.hostname)),
      ),
      h("button", { class: "btn danger", onclick: () => confirmForget(p) }, t("gui-unpair")),
    ),
    h("div", { class: "panel-body" }, h("h3", { class: "section-title" }, t("gui-shared-devices")), body),
    h(
      "div",
      { class: "panel-foot" },
      h(
        "details",
        { class: "details" },
        h("summary", {}, t("gui-details")),
        p.paired_at ? h("div", {}, t("gui-paired-on", { date: new Date(p.paired_at * 1000).toLocaleDateString(state.lang || undefined) })) : null,
        h("div", {}, t("gui-fingerprint"), ": ", h("span", { class: "mono" }, shortFp(p.fingerprint))),
      ),
    ),
  );
}

function confirmForget(p) {
  const close = openModal([
    h("h2", {}, t("gui-unpair")),
    h("p", {}, t("gui-remove-confirm", { name: p.name })),
    h(
      "div",
      { class: "modal-actions" },
      h("button", { class: "btn", onclick: () => close() }, t("gui-cancel")),
      h(
        "button",
        {
          class: "btn primary",
          onclick: () =>
            act(async () => {
              await api("forget", { fingerprint: p.fingerprint });
              remoteCache.delete(p.fingerprint);
              close();
              refresh();
            }),
        },
        t("gui-unpair"),
      ),
    ),
  ]);
}

/** After a pairing: show the new computer's devices. */
function pairedWith(peer) {
  toast(t("gui-pair-done", { name: peer.name }));
  state.view = "network";
  state.selected = peer.fingerprint;
  remoteCache.delete(peer.fingerprint);
  lastDiscoveryAt = 0;
  refresh();
}

// Asks the computer at `address` to accept pairing; shows the code to
// compare while waiting.
async function requestPairing(address, name) {
  const first = await api("request_pairing", { address });
  if (first.state !== "waiting") return pairingDone(first, address, name);
  const host = first.server_name || name;
  const bar = h("div");
  bar.style.width = "100%";
  const label = h("div", { class: "meter-label" });
  let timer;
  let finished = false;
  const close = openModal(
    [
      h("h2", {}, t("gui-request-title", { name: host })),
      h("p", {}, t("gui-request-body", { name: host })),
      h("div", { class: "pin", "aria-label": first.code || "" }, first.code || "— — —"),
      h("div", { class: "meter" }, bar),
      label,
      h(
        "div",
        { class: "modal-actions spread" },
        h("button", { class: "btn ghost", onclick: () => (close(), pairDialog(host, address)) }, t("gui-pair-with-pin")),
        h("button", { class: "btn", onclick: () => close() }, t("gui-cancel")),
      ),
    ],
    {
      onClose: () => {
        clearInterval(timer);
        if (!finished) api("cancel_pairing", { id: first.id }).catch(() => {});
      },
    },
  );
  const tick = async () => {
    let v;
    try {
      v = await api("pairing_progress", { id: first.id });
    } catch {
      return;
    }
    if (v.state === "waiting") {
      bar.style.width = `${(100 * v.remaining_secs) / 120}%`;
      label.textContent = t("gui-request-remaining", { time: mmss(v.remaining_secs) });
      return;
    }
    finished = true;
    close();
    pairingDone(v, address, host);
  };
  label.textContent = t("gui-request-remaining", { time: mmss(first.remaining_secs) });
  timer = setInterval(tick, 1000);
}

function pairingDone(v, address, name) {
  if (v.state === "accepted") return pairedWith(v.peer);
  // Older computers only pair with a PIN.
  if (v.error && v.error.code === "approval_unsupported") return pairDialog(name, address);
  const close = openModal([
    h("h2", {}, t("gui-pair-failed-title")),
    h("p", { title: (v.error && v.error.message) || "" }, errorText(v.error)),
    h(
      "div",
      { class: "modal-actions spread" },
      h("button", { class: "btn ghost", onclick: () => (close(), pairDialog(name, address)) }, t("gui-pair-with-pin")),
      h("button", { class: "btn primary", onclick: () => close() }, t("gui-close")),
    ),
  ]);
}

// Pairing with a computer by its address (when it is not found on the network).
function addressDialog() {
  const addr = h("input", { type: "text", placeholder: t("gui-address-hint"), autocomplete: "off", required: true });
  const form = h(
    "form",
    {
      onsubmit: (e) => {
        e.preventDefault();
        const a = addr.value.trim();
        close();
        act(() => requestPairing(a, a));
      },
    },
    h("h2", {}, t("gui-add-by-address")),
    h("p", {}, t("gui-address-body")),
    h("label", { class: "field" }, t("gui-address"), addr),
    h(
      "div",
      { class: "modal-actions spread" },
      h("button", { class: "btn ghost", type: "button", onclick: () => (close(), pairDialog(null, addr.value.trim())) }, t("gui-pair-with-pin")),
      h("span", {}, h("button", { class: "btn", type: "button", onclick: () => close() }, t("gui-cancel")), " ", h("button", { class: "btn primary", type: "submit" }, t("gui-pair"))),
    ),
  );
  const close = openModal(form);
}

// Pairing with the PIN another computer shows.
function pairDialog(name, address) {
  const addr = h("input", { type: "text", value: address || "", placeholder: t("gui-address-hint"), autocomplete: "off" });
  const pin = h("input", {
    class: "pin-input",
    type: "text",
    inputmode: "numeric",
    maxlength: "7",
    autocomplete: "one-time-code",
    placeholder: "000000",
  });
  const errorEl = h("div", { class: "form-error", role: "alert" });
  const submit = h("button", { class: "btn primary", type: "submit" }, t("gui-pair"));
  const form = h(
    "form",
    {
      onsubmit: async (e) => {
        e.preventDefault();
        errorEl.textContent = "";
        submit.disabled = true;
        try {
          const peer = await api("pair", { address: addr.value.trim(), pin: pin.value.replace(/\D/g, "") });
          close();
          if (peer) pairedWith(peer);
          else refresh();
        } catch (err) {
          if (!(err instanceof ServiceDown)) errorEl.textContent = errorText(err);
          submit.disabled = false;
          pin.select();
        }
      },
    },
    h("h2", {}, name ? t("gui-pair-title", { name }) : t("gui-pair-with-pin")),
    h("p", {}, t("gui-pair-body", { name: name || t("gui-other-computer") })),
    address ? null : h("label", { class: "field" }, t("gui-address"), addr),
    h("label", { class: "field" }, t("gui-pin"), pin),
    errorEl,
    h(
      "div",
      { class: "modal-actions" },
      h("button", { class: "btn", type: "button", onclick: () => close() }, t("gui-cancel")),
      submit,
    ),
  );
  const close = openModal(form);
  if (address) setTimeout(() => pin.focus(), 0);
}

// Another computer asks to pair with this one.
function pairRequestDialog(r) {
  state.shownRequests.add(r.id);
  let left = r.remaining_secs;
  const info = h("div", { class: "meter-label" });
  let timer;
  const answer = (a) =>
    act(async () => {
      await api("answer_pair_request", { id: r.id, answer: a });
      close();
      if (a === "accept") toast(t("gui-pair-done", { name: r.name }));
      refresh();
    });
  const close = openModal(
    [
      h("h2", {}, t("gui-incoming-title")),
      h("p", {}, t("gui-incoming-body")),
      h(
        "div",
        { class: "who" },
        h("div", { class: "tile on" }, icon("computer")),
        h("div", {}, h("strong", {}, r.name), h("div", { class: "row-meta" }, ...addressParts(r.address, r.name, r.hostname))),
      ),
      h("div", { class: "pin" }, r.code),
      info,
      h(
        "div",
        { class: "modal-actions spread" },
        h("button", { class: "btn ghost danger", onclick: () => answer("block") }, t("gui-block")),
        h(
          "span",
          {},
          h("button", { class: "btn", onclick: () => answer("reject") }, t("gui-reject")),
          " ",
          h("button", { class: "btn primary", onclick: () => answer("accept") }, t("gui-accept")),
        ),
      ),
    ],
    { onClose: () => clearInterval(timer) },
  );
  const tick = () => {
    info.textContent = t("gui-incoming-check", { name: r.name, time: mmss(left) });
    if (left-- <= 0) {
      clearInterval(timer);
      close();
    }
  };
  tick();
  timer = setInterval(tick, 1000);
}

// ---------------------------------------------------------------- access control

function choice(name, value, checked, title, body) {
  return h(
    "label",
    { class: "choice" },
    h("input", { type: "radio", name, value, checked }),
    h("span", {}, h("strong", {}, title), body ? h("small", {}, body) : null),
  );
}

function checkedValue(form, name) {
  const el = form.querySelector(`input[name="${name}"]:checked`);
  return el ? el.value : null;
}

// Details of one shared device: who uses it and who waits (with
// "disconnect"), automatic handover, and who may use it. `id` is looked up
// again so the dialog shows the current state.
async function deviceDialog(id) {
  const [devices, peers] = [await api("local_devices"), await api("peers")];
  const d = devices.find((x) => x.id === id);
  if (!d || !d.shared) return;
  const access = d.access || { mode: "open", allowed: [] };
  // Devices shared before 1.0 without a choice of their own are open.
  const mode = access.mode === "selected" ? "selected" : "open";
  const allowed = new Set(access.allowed || []);
  const queuePos = new Map((d.queue || []).map((q, i) => [q.fingerprint, i + 1]));

  // --- permissions column
  const boxes = pairedComputers(peers).map((p) => {
    let mark = null;
    if (d.used_by_fingerprint === p.fingerprint) mark = h("span", { class: "badge accent" }, t("gui-badge-using"));
    else if (queuePos.has(p.fingerprint))
      mark = h("span", { class: "badge" }, t("gui-badge-queued", { position: queuePos.get(p.fingerprint) }));
    return h(
      "label",
      { class: "check" },
      h("input", { type: "checkbox", value: p.fingerprint, checked: allowed.has(p.fingerprint) }),
      h("span", {}, p.name),
      mark,
    );
  });
  const listBox = h(
    "div",
    { class: "checks" },
    h("div", { class: "checks-title" }, t("gui-access-computers")),
    boxes.length ? boxes : h("div", { class: "muted" }, t("gui-paired-empty")),
  );
  const permissions = h(
    "div",
    {},
    h("div", { class: "col-title" }, t("gui-col-permissions")),
    h("div", { class: "detail-section" }, t("gui-access-title")),
    h(
      "div",
      { class: "choices" },
      choice("mode", "open", mode === "open", t("gui-access-mode-open"), t("gui-access-mode-open-body")),
      choice("mode", "selected", mode === "selected", t("gui-access-mode-selected"), t("gui-access-mode-selected-body")),
    ),
    listBox,
    h("p", { class: "note muted" }, t("gui-access-revoke-note")),
  );

  // --- status column
  const disconnect = h("button", { class: "btn small danger", type: "button" }, t("gui-disconnect-user"));
  // The client asks for the device again by itself, so the dialog stays
  // open and says how to keep it away for good (untick it on the left).
  disconnect.onclick = () =>
    act(async () => {
      disconnect.disabled = true;
      await api("disconnect", { device: d.id });
      user.replaceChildren(h("span", { class: "note" }, t("gui-disconnected-note", { name: d.used_by })));
      refresh();
    });
  const user = d.used_by
    ? h(
        "div",
        { class: "user-line" },
        h("span", {}, h("strong", {}, d.used_by), h("br"), h("span", { class: "muted" }, d.used_since ? t("gui-since", { time: formatTime(d.used_since) }) : "")),
        disconnect,
      )
    : h("div", { class: "user-line" }, h("span", { class: "muted" }, t("gui-nobody-using")));
  const queue = (d.queue || []).length
    ? h("ol", { class: "queue" }, (d.queue || []).map((q) => h("li", {}, q.name)))
    : h("p", { class: "muted note" }, t("gui-queue-empty"));

  const defaultOn = d.kind === "dongle" || d.kind === "printer";
  const handover = d.handover || { mode: "default", seconds: null };
  const defaultLabel = defaultOn
    ? t("gui-handover-default-on", { seconds: 30 })
    : t("gui-handover-default-off");
  const modeSel = h(
    "select",
    {},
    h("option", { value: "default", selected: handover.mode === "default" }, defaultLabel),
    h("option", { value: "on", selected: handover.mode === "on" }, t("gui-handover-on")),
    h("option", { value: "off", selected: handover.mode === "off" }, t("gui-handover-off")),
  );
  const seconds = h("input", { type: "number", min: "1", max: "3600", value: String(handover.seconds || 30) });
  const updateHandover = () => {
    seconds.disabled = modeSel.value !== "on";
  };
  modeSel.onchange = updateHandover;
  updateHandover();
  const statusCol = h(
    "div",
    {},
    h("div", { class: "col-title" }, t("gui-col-status")),
    h("div", { class: "detail-section" }, t("gui-in-use-title")),
    user,
    h("div", { class: "detail-section" }, t("gui-queue-title", { count: (d.queue || []).length })),
    queue,
    h("div", { class: "detail-section" }, t("gui-handover-title")),
    h(
      "div",
      { class: "handover" },
      modeSel,
      h("div", { class: "row2" }, h("span", { class: "muted" }, t("gui-handover-before")), seconds, h("span", { class: "muted" }, t("gui-handover-after"))),
    ),
  );

  const errorEl = h("div", { class: "form-error", role: "alert" });
  const form = h(
    "form",
    {
      onchange: () => update(),
      onsubmit: async (e) => {
        e.preventDefault();
        errorEl.textContent = "";
        try {
          await api("set_device_access", {
            device: d.id,
            mode: checkedValue(form, "mode"),
            allowed: [...form.querySelectorAll(".checks input:checked")].map((i) => i.value),
          });
          const mode = modeSel.value;
          if (mode !== handover.mode || (mode === "on" && Number(seconds.value) !== (handover.seconds || 30))) {
            await api("set_device_handover", { device: d.id, mode, seconds: mode === "on" ? Number(seconds.value) : null });
          }
          close();
          refresh();
        } catch (err) {
          if (!(err instanceof ServiceDown)) errorEl.textContent = errorText(err);
        }
      },
    },
    h("h2", {}, deviceName(d)),
    h("div", { class: "meta-line" }, deviceMeta(d, d.kind ? [h("span", {}, t("gui-kind-" + d.kind))] : [])),
    h("div", { class: "cols" }, permissions, statusCol),
    errorEl,
    h(
      "div",
      { class: "modal-actions" },
      h("button", { class: "btn", type: "button", onclick: () => close() }, t("gui-cancel")),
      h("button", { class: "btn primary", type: "submit" }, t("gui-save")),
    ),
  );
  const update = () => {
    listBox.hidden = checkedValue(form, "mode") !== "selected";
  };
  update();
  const close = openModal(form, { wide: true });
}

// ---------------------------------------------------------------- history

const HISTORY_KINDS = {
  paired: "gui-history-paired",
  pairing_failed: "gui-history-pairing-failed",
  attached: "gui-history-attached",
  detached: "gui-history-detached",
  denied: "gui-history-denied",
};

function formatTime(unix) {
  return new Date(unix * 1000).toLocaleString(state.lang || undefined);
}

function formatDuration(secs) {
  if (secs === null || secs === undefined) return "";
  const hh = Math.floor(secs / 3600);
  const mm = Math.floor((secs % 3600) / 60);
  const ss = String(secs % 60).padStart(2, "0");
  return hh ? `${hh}:${String(mm).padStart(2, "0")}:${ss}` : `${mm}:${ss}`;
}

function historyDevice(e) {
  return e.device_name || e.device || "";
}

function csvField(v) {
  let s = v === null || v === undefined ? "" : String(v);
  // Keep spreadsheets from running cell contents as formulas.
  if (/^[=+\-@\t\r]/.test(s)) s = "'" + s;
  return /[",;\r\n]/.test(s) ? '"' + s.replace(/"/g, '""') + '"' : s;
}

async function exportHistory() {
  const view = await api("usage", {});
  const header = [
    "gui-history-time",
    "gui-history-event",
    "gui-history-computer",
    "gui-address",
    "gui-history-device",
    "gui-history-device-id",
    "gui-history-duration",
    "gui-fingerprint",
  ].map((k) => t(k));
  const lines = [header];
  for (const e of view.entries.slice().reverse()) {
    lines.push([
      new Date(e.time * 1000).toISOString(),
      t(HISTORY_KINDS[e.kind] || e.kind),
      e.computer,
      e.address,
      e.device_name,
      e.device,
      e.duration_secs,
      e.fingerprint,
    ]);
  }
  // A byte order mark lets spreadsheet programs detect UTF-8.
  const csv = "\ufeff" + lines.map((l) => l.map(csvField).join(",")).join("\r\n") + "\r\n";
  const name = `usbnexus-history-${new Date().toISOString().slice(0, 10)}.csv`;
  if (!window.USBNEXUS_WEB) {
    // The app's webview cannot download; ask where to save instead.
    if (await invoke("save_file", { name, contents: csv })) toast(t("gui-saved"));
    return;
  }
  const url = URL.createObjectURL(new Blob([csv], { type: "text/csv;charset=utf-8" }));
  const a = h("a", { href: url, download: name });
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function pageHistory() {
  const view = await api("usage", { limit: 500 });
  const rows = view.entries.map((e) => {
    const bad = e.kind === "denied" || e.kind === "pairing_failed";
    return h(
      "tr",
      { class: bad ? "bad" : null },
      h("td", { class: "nowrap" }, formatTime(e.time)),
      h("td", {}, t(HISTORY_KINDS[e.kind] || e.kind)),
      h("td", { title: e.fingerprint ? shortFp(e.fingerprint) : null }, e.computer || "", e.address ? h("div", { class: "muted mono" }, e.address) : null),
      h("td", { title: e.device || null }, historyDevice(e)),
      h("td", { class: "nowrap" }, formatDuration(e.duration_secs)),
    );
  });
  const table = rows.length
    ? h(
        "div",
        { class: "list table-wrap" },
        h(
          "table",
          { class: "table" },
          h(
            "thead",
            {},
            h(
              "tr",
              {},
              ...["gui-history-time", "gui-history-event", "gui-history-computer", "gui-history-device", "gui-history-duration"].map((k) =>
                h("th", {}, t(k)),
              ),
            ),
          ),
          h("tbody", {}, rows),
        ),
      )
    : list([], t("gui-history-empty"));
  return [
    pageHead(
      t("gui-history-title"),
      t("gui-history-subtitle", { days: view.retention_days }),
      h("button", { class: "btn", onclick: () => act(exportHistory), disabled: !rows.length }, icon("download"), t("gui-history-export")),
    ),
    table,
  ];
}

// ---------------------------------------------------------------- settings

async function pageSettings() {
  const [status, usage] = [await api("status"), await api("usage", { limit: 0 })];
  const days = h("input", { type: "number", min: "1", max: "3650", value: String(usage.retention_days), required: true });
  const retentionForm = h(
    "form",
    {
      class: "card",
      onsubmit: (e) => {
        e.preventDefault();
        act(async () => {
          await api("set_usage_retention", { days: Number(days.value) });
          toast(t("gui-saved"));
        });
      },
    },
    h("h2", {}, t("gui-retention-title")),
    h("p", {}, t("gui-retention-body")),
    h("label", { class: "field" }, t("gui-retention-days"), days),
    h("div", { class: "modal-actions" }, h("button", { class: "btn primary", type: "submit" }, t("gui-save"))),
  );
  const r = status.roles || { server: true, client: true };
  const web = await webCard();
  const startup = await startupCard();
  const updates = await updateCard();
  return [pageHead(t("gui-settings-title"), null), h("div", { class: "settings" }, updates, networksCard(status), rolesForm(r), web, startup, retentionForm)];
}

// Address blocks scanned besides the local network (mDNS does not cross
// routers), e.g. a second network behind a firewall.
function networksCard(status) {
  const networks = status.networks || [];
  const errorEl = h("div", { class: "form-error", role: "alert" });
  const save = async (next) => {
    errorEl.textContent = "";
    try {
      await api("set_networks", { networks: next });
    } catch (err) {
      if (!(err instanceof ServiceDown)) errorEl.textContent = errorText(err);
      return;
    }
    lastDiscoveryAt = 0;
    state.status = await api("status");
    await render();
  };
  const input = h("input", { type: "text", placeholder: "192.168.12.0/24", autocomplete: "off", required: true });
  const rows = networks.map((n) =>
    h(
      "div",
      { class: "row compact" },
      h("div", { class: "tile" }, icon("network")),
      h("div", { class: "row-body" }, h("div", { class: "row-title mono" }, n)),
      h("div", { class: "row-end" }, h("button", { class: "btn small danger", onclick: () => save(networks.filter((x) => x !== n)) }, t("gui-remove"))),
    ),
  );
  return h(
    "form",
    {
      class: "card",
      onsubmit: (e) => {
        e.preventDefault();
        save([...networks, input.value.trim()]);
      },
    },
    h("h2", {}, t("gui-networks-title")),
    h("p", {}, t("gui-networks-body")),
    rows.length ? list(rows, "") : null,
    h("div", { class: "inline-add" }, h("label", { class: "field" }, t("gui-networks-block"), input), h("button", { class: "btn primary", type: "submit" }, icon("plus"), t("gui-add"))),
    h("p", { class: "note muted" }, t("gui-networks-note")),
    errorEl,
  );
}

// ---------------------------------------------------------------- updates

/** Opens a page of the project in the browser. */
async function openUrl(url) {
  if (window.USBNEXUS_WEB) window.open(url, "_blank", "noopener");
  else await invoke("open_url", { url });
}

/** Opens an address of the web interface: the browser follows the link
 *  itself in the web interface, the app hands it to the default browser. */
function openWebUrl(event, url) {
  if (window.USBNEXUS_WEB) return;
  event.preventDefault();
  act(() => invoke("open_url", { url }));
}

/** A yes/no question; resolves to the answer. */
function confirmDialog(title, body, yes) {
  return new Promise((resolve) => {
    let answered = false;
    const close = openModal(
      [
        h("h2", {}, title),
        h("p", {}, body),
        h(
          "div",
          { class: "modal-actions" },
          h("button", { class: "btn", onclick: () => close() }, t("gui-cancel")),
          h("button", { class: "btn primary", onclick: () => ((answered = true), close()) }, yes),
        ),
      ],
      { onClose: () => resolve(answered) },
    );
  });
}

async function installUpdate() {
  if (!(await confirmDialog(t("gui-update-install"), t("gui-update-confirm"), t("gui-update-install")))) return;
  await api("install_update");
  toast(t("gui-update-installing"));
  render();
}

async function openReleaseNotes() {
  const v = await api("update_status");
  if (v.latest) await openUrl(v.latest.notes_url);
}

// New versions: current and newest version, checking, installing.
async function updateCard() {
  const v = await api("update_status");
  const setting = (key, checked, label) => {
    const box = h("input", { type: "checkbox", checked });
    box.addEventListener("change", () =>
      act(async () => {
        await api("set_update_settings", { [key]: box.checked });
        toast(t("gui-saved"));
      }),
    );
    return h("label", { class: "check" }, box, h("span", {}, label));
  };
  const check = h("button", { class: "btn" }, icon("refresh"), t("gui-update-check"));
  check.onclick = () =>
    act(async () => {
      check.disabled = true;
      await api("check_updates");
      state.status = await api("status");
      await render();
    });
  const latest = v.latest
    ? h(
        "div",
        { class: "update-line" },
        h("strong", {}, t("gui-update-available", { version: v.latest.version })),
        v.installable && !v.installing
          ? h("button", { class: "btn primary", onclick: () => act(installUpdate) }, icon("download"), t("gui-update-install"))
          : null,
        h("button", { class: "btn", onclick: () => act(openReleaseNotes) }, t("gui-update-notes")),
      )
    : h("p", {}, t("gui-update-latest-none"));
  return h(
    "div",
    { class: "card" },
    h("h2", {}, t("gui-update-title")),
    h("p", {}, t("gui-update-current", { version: v.current })),
    latest,
    v.installing ? h("p", { class: "note" }, t("gui-update-installing")) : null,
    v.latest && !v.installable ? h("p", { class: "note muted" }, t("gui-update-manual")) : null,
    v.error ? h("p", { class: "form-error", title: v.error }, t("gui-update-error")) : null,
    v.checked_at ? h("p", { class: "note muted" }, t("gui-update-checked", { time: formatTime(v.checked_at) })) : null,
    h("div", { class: "checks" }, setting("auto_check", v.auto_check, t("gui-update-auto")), setting("prereleases", v.prereleases, t("gui-update-prereleases"))),
    h("div", { class: "modal-actions" }, check),
  );
}

// Desktop app only: start when the user signs in (the window closes into
// the notification area).
async function startupCard() {
  if (window.USBNEXUS_WEB) return null;
  let enabled;
  try {
    enabled = await invoke("autostart_get");
  } catch {
    return null;
  }
  if (enabled === null || enabled === undefined) return null;
  const box = h("input", { type: "checkbox", checked: enabled });
  box.addEventListener("change", () =>
    act(async () => {
      try {
        await invoke("autostart_set", { enabled: box.checked });
        toast(t("gui-saved"));
      } catch (err) {
        box.checked = !box.checked;
        throw err;
      }
    }),
  );
  return h(
    "div",
    { class: "card" },
    h("h2", {}, t("gui-startup-title")),
    h("p", {}, t("gui-startup-body")),
    h("div", { class: "checks" }, h("label", { class: "check" }, box, h("span", {}, t("gui-startup-enabled")))),
  );
}

// The web interface: on/off, reachable from this computer only or the whole
// network, port and password. Changeable in the app only (the web interface
// cannot reconfigure itself).
async function webCard() {
  const w = await api("web_status");
  const info = h(
    "div",
    {},
    w.enabled && w.fingerprint
      ? h(
          "details",
          { class: "details" },
          h("summary", {}, t("gui-details")),
          h("p", { class: "note muted" }, t(w.trusted_locally ? "gui-web-trusted" : "gui-web-fingerprint", { fp: w.fingerprint })),
        )
      : null,
    w.enabled && w.error ? h("p", { class: "form-error" }, w.error) : null,
  );
  const enabled = h("input", { type: "checkbox", checked: w.enabled });
  const local = h("input", { type: "radio", name: "web-access", value: "local", checked: !w.lan });
  const network = h("input", { type: "radio", name: "web-access", value: "network", checked: w.lan });
  const port = h("input", { type: "number", min: "1", max: "65535", value: String(w.port), required: true });
  const pw1 = h("input", { type: "password", autocomplete: "new-password", placeholder: w.password_set ? "" : "" });
  const pw2 = h("input", { type: "password", autocomplete: "new-password" });
  const errorEl = h("div", { class: "form-error", role: "alert" });
  const fields = h(
    "div",
    { class: "web-fields" },
    h("div", { class: "checks" }, h("label", { class: "check" }, local, h("span", {}, t("gui-web-access-local"))), h("label", { class: "check" }, network, h("span", {}, t("gui-web-access-network")))),
    h("label", { class: "field" }, t("gui-web-port"), port),
    h("label", { class: "field" }, t("gui-web-new-password"), pw1),
    h("label", { class: "field" }, t("gui-web-repeat-password"), pw2),
    h("p", { class: "note muted" }, w.password_set ? t("gui-web-password-keep") : t("gui-web-password-required")),
  );
  // Addresses of the running web interface, beside the settings.
  const addresses =
    w.enabled && w.urls.length
      ? h(
          "div",
          { class: "web-urls" },
          h("div", { class: "web-urls-title" }, t("gui-web-open-at")),
          ...w.urls.map((url) =>
            h("a", { href: url, target: "_blank", rel: "noopener", onclick: (e) => openWebUrl(e, url) }, url),
          ),
        )
      : null;
  const updateFields = () => {
    fields.hidden = !enabled.checked;
    if (addresses) addresses.hidden = !enabled.checked;
  };
  enabled.addEventListener("change", updateFields);
  updateFields();
  const form = h(
    "form",
    {
      class: "card",
      onsubmit: (e) => {
        e.preventDefault();
        errorEl.textContent = "";
        act(async () => {
          if (pw1.value !== pw2.value) {
            errorEl.textContent = t("gui-web-mismatch");
            return;
          }
          const args = { enabled: enabled.checked, lan: network.checked, port: Number(port.value) };
          if (pw1.value) args.password = pw1.value;
          // From the web interface itself: warn when the change would cut
          // this very page off, and follow a port change.
          if (window.USBNEXUS_WEB) {
            const fromNetwork = !["localhost", "127.0.0.1", "[::1]"].includes(location.hostname);
            if (!args.enabled && !confirm(t("gui-web-confirm-off"))) return;
            if (args.enabled && !args.lan && fromNetwork && !confirm(t("gui-web-confirm-local"))) return;
          }
          try {
            await api("web_configure", args);
          } catch (err) {
            if (!(err instanceof ServiceDown)) errorEl.textContent = errorText(err);
            return;
          }
          toast(t("gui-saved"));
          if (window.USBNEXUS_WEB && !args.enabled) {
            form.replaceChildren(h("h2", {}, t("gui-web-title")), h("p", {}, t("gui-web-turned-off")));
            return;
          }
          if (window.USBNEXUS_WEB && String(args.port) !== location.port) {
            location.href = location.protocol + "//" + location.hostname + ":" + args.port + "/";
            return;
          }
          await render();
        });
      },
    },
    h("h2", {}, t("gui-web-title")),
    h("p", {}, t("gui-web-body")),
    h(
      "div",
      { class: "web-layout" },
      h("div", {}, h("div", { class: "checks" }, h("label", { class: "check" }, enabled, h("span", {}, t("gui-web-enabled")))), fields),
      addresses,
    ),
    info,
    errorEl,
    h("div", { class: "modal-actions" }, h("button", { class: "btn primary", type: "submit" }, t("gui-save"))),
  );
  return form;
}

// What this computer is used for; adding a role installs its drivers.
function rolesForm(current) {
  const server = h("input", { type: "checkbox", checked: current.server });
  const client = h("input", { type: "checkbox", checked: current.client });
  const note = h("p", { class: "note" }, t("gui-roles-client-note"));
  const save = h("button", { class: "btn primary", type: "submit" }, t("gui-save"));
  const update = () => {
    save.disabled = !server.checked && !client.checked;
    // Only Windows installs a driver (usbip-win2) for the client role.
    note.hidden = !(state.os === "windows" && client.checked && !current.client);
  };
  server.addEventListener("change", update);
  client.addEventListener("change", update);
  update();
  const form = h(
    "form",
    {
      class: "card",
      onsubmit: (e) => {
        e.preventDefault();
        act(async () => {
          save.disabled = true;
          save.textContent = t("gui-roles-applying");
          try {
            await api("set_roles", { server: server.checked, client: client.checked });
            toast(t("gui-saved"));
            state.status = await api("status");
          } finally {
            save.textContent = t("gui-save");
          }
          await render();
        });
      },
    },
    h("h2", {}, t("gui-roles-title")),
    h("p", {}, t("gui-roles-body")),
    h(
      "div",
      { class: "checks" },
      h("label", { class: "check" }, server, h("span", {}, t("gui-role-server"))),
      h("label", { class: "check" }, client, h("span", {}, t("gui-role-client"))),
    ),
    note,
    h("div", { class: "modal-actions" }, save),
  );
  return form;
}

// This user may not use the service's socket (Linux: not in the usbnexus
// group). On Linux a button fixes it through polkit.
function pageServicePermission() {
  const command = "sudo usbnexus allow-user " + (state.user || t("gui-service-denied-user"));
  const grant = h("button", { class: "btn primary" }, t("gui-grant-access"));
  grant.onclick = () =>
    act(async () => {
      grant.disabled = true;
      try {
        await invoke("grant_access");
        state.serviceDown = false;
        await refresh();
        // Without setfacl the new group membership only counts after the
        // next login.
        toast(state.serviceDown ? t("allow-user-relogin") : t("gui-grant-access-done"));
      } finally {
        grant.disabled = false;
      }
    });
  return h(
    "div",
    { class: "down" },
    h("img", { src: "logo.svg", alt: "" }),
    h("h1", {}, t("gui-service-denied-title")),
    h("p", {}, t("gui-service-denied-body")),
    h("p", {}, t("gui-service-denied-command")),
    h(
      "div",
      { class: "copy-line" },
      h("code", {}, command),
      h("button", { class: "btn", onclick: () => copyText(command) }, t("gui-copy")),
    ),
    h("div", {}, state.os === "linux" ? grant : null, " ", h("button", { class: "btn", onclick: () => refresh() }, t("gui-retry"))),
  );
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    toast(t("gui-copied"));
  } catch (err) {
    toast(errorText(err), "error");
  }
}

function pageServiceDown() {
  if (state.serviceDownReason === "permission_denied") return pageServicePermission();
  return h(
    "div",
    { class: "down" },
    h("img", { src: "logo.svg", alt: "" }),
    h("h1", {}, t("gui-service-down-title")),
    h("p", {}, t("gui-service-down-body")),
    ...(state.os === "windows"
      ? [h("p", {}, t("gui-service-down-windows")), h("code", {}, "usbnexus service install")]
      : state.os === "macos"
        ? [
            h("p", {}, t("gui-service-down-macos")),
            h("code", {}, "sudo launchctl bootstrap system /Library/LaunchDaemons/org.usbnexus.daemon.plist"),
          ]
        : [h("p", {}, t("gui-service-down-linux")), h("code", {}, "sudo systemctl start usbnexus")]),
    h("div", {}, h("button", { class: "btn primary", onclick: () => refresh() }, t("gui-retry"))),
  );
}

// Something a role still needs on this computer (e.g. kernel modules).
function setupBanner(issue) {
  if (issue.code !== "kernel_modules_missing") return null;
  return h(
    "div",
    { class: "banner" },
    t("gui-setup-kernel-modules", { modules: issue.detail }),
    " ",
    issue.command ? h("code", {}, issue.command) : t("gui-setup-kernel-modules-nocmd"),
  );
}

// ---------------------------------------------------------------- render loop

const PAGES = {
  this: pageThis,
  network: pageNetwork,
  history: pageHistory,
  settings: pageSettings,
};

let renderSeq = 0;

async function render() {
  renderSidebar();
  const main = document.getElementById("main");
  if (state.serviceDown) {
    main.replaceChildren(pageServiceDown());
    return;
  }
  // The current view may belong to a role this computer no longer has.
  if (!visibleViews().some(([id]) => id === state.view)) state.view = visibleViews()[0][0];
  const seq = ++renderSeq;
  try {
    const content = await PAGES[state.view]();
    if (seq !== renderSeq) return; // a newer render started meanwhile
    const reboot = state.status && state.status.reboot_required ? h("div", { class: "banner" }, t("gui-reboot-required")) : null;
    const issues = ((state.status && state.status.setup_issues) || []).map(setupBanner);
    main.replaceChildren(h("div", { class: "page" + (state.view === "network" ? " wide" : "") }, updateBanner(), reboot, issues, content));
  } catch (err) {
    if (err instanceof ServiceDown || seq !== renderSeq) return;
    main.replaceChildren(h("div", { class: "page" }, h("div", { class: "list" }, h("div", { class: "empty" }, errorText(err)))));
  }
  renderSidebar();
}

// A newer version was found.
function updateBanner() {
  const version = state.status && state.status.update_available;
  if (!version || state.view === "settings") return null;
  return h(
    "div",
    { class: "banner info" },
    h("span", {}, t("gui-update-banner", { version })),
    h(
      "span",
      { class: "actions" },
      h("button", { class: "btn small primary", onclick: () => act(installUpdate) }, t("gui-update-install")),
      h("button", { class: "btn small", onclick: () => act(openReleaseNotes) }, t("gui-update-notes")),
    ),
  );
}

/** Refreshes status and the current page without losing modal state. */
async function refresh() {
  try {
    state.status = await api("status");
    const items = await api("attachments");
    state.attachments = items;
    state.attachmentsCount = items.filter((a) => a.state === "attached").length;
  } catch {
    /* handled by api() */
  }
  // Another computer asks to pair: answer it whatever page is open.
  const waiting = ((state.status && state.status.pair_requests) || []).find((r) => !state.shownRequests.has(r.id));
  if (waiting && document.getElementById("modal").hidden) pairRequestDialog(waiting);
  // Forms are not redrawn.
  if (state.view === "settings" && !state.serviceDown) {
    renderSidebar();
    return;
  }
  await render();
}

function startPolling() {
  clearInterval(state.pollTimer);
  state.pollTimer = setInterval(() => {
    const modalOpen = !document.getElementById("modal").hidden;
    if (!modalOpen && document.visibilityState === "visible") refresh();
  }, 2500);
}

async function main() {
  let saved = null;
  try {
    saved = localStorage.getItem("lang");
  } catch {
    /* ignore */
  }
  await loadStrings(saved);
  await refresh();
  startPolling();
}

// In the web interface, web.js starts the app after signing in.
window.usbnexusStart = main;
if (!window.USBNEXUS_WEB) main();
