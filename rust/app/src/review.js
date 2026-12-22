"use strict";
const main = document.querySelector("main");
const edits = new Map();
const expanded = new Map();
let retainedFocus;
document.addEventListener("focusin", () => { retainedFocus = undefined; });
document.addEventListener("pointerdown", () => { retainedFocus = undefined; });

function applyFilters(scope = main) {
  const filters = [];
  for (const field of scope.querySelectorAll("input[data-filter-target],select[data-filter-target]")) {
    const q = (field.value || "").trim().toLowerCase();
    filters.push([field.dataset.filterTarget || "*", q]);
  }
  for (const list of scope.querySelectorAll(".evidence")) {
    const id = list.id.slice(2);
    const active = filters.filter(([target]) => target === "*" || target === id);
    const needle = active.map(([, q]) => q).find(Boolean) || "";
    for (const row of list.querySelectorAll("li")) {
      row.hidden = needle !== "" && !row.textContent.toLowerCase().includes(needle);
    }
  }
  for (const tbl of scope.querySelectorAll(".table")) {
    const id = tbl.id.slice(2);
    const active = filters.filter(([target]) => target === id);
    if (!active.length) continue;
    const needle = active.map(([, q]) => q).find(Boolean) || "";
    for (const row of tbl.querySelectorAll("tbody tr")) {
      row.hidden = needle !== "" && !row.textContent.toLowerCase().includes(needle);
    }
  }
}

main.addEventListener("input", ({target}) => {
  if (!target.matches("input,select")) return;
  edits.set(target.name, target.type === "checkbox" ? target.checked : target.value);
  applyFilters();
});

// Only parse the same-origin renderer's escaped HTML, never protocol messages.
function reconcile(html) {
  const parsed = new DOMParser().parseFromString(html, "text/html");
  const next = parsed.querySelector("form, .noka-view");
  const current = main.querySelector("form, .noka-view");
  if (!next || !current) return;
  const active = document.activeElement;
  const selection = active && active.selectionStart != null ?
    [active.selectionStart, active.selectionEnd, active.selectionDirection] : null;
  for (const tab of current.querySelectorAll("details[id]")) expanded.set(tab.id, tab.open);
  for (const tab of next.querySelectorAll("details[id]")) {
    if (expanded.has(tab.id)) tab.open = expanded.get(tab.id);
  }
  for (const field of next.querySelectorAll("input,select")) {
    if (!edits.has(field.name)) continue;
    const value = edits.get(field.name);
    if (field.type === "checkbox") field.checked = value;
    else {
      if (field.tagName === "SELECT" && !Array.from(field.options).some(o => o.value === value)) {
        field.add(new Option(value, value));
      }
      field.value = value;
    }
  }
  const live = new Set(Element.prototype.getAttribute.call(next, "data-live")?.split(" ").filter(Boolean) ??
    Array.from(next.querySelectorAll("section[id]"), node => node.id.slice(2)));
  for (const name of edits.keys()) if (!live.has(name)) edits.delete(name);
  for (const id of expanded.keys()) if (!live.has(id.slice(4))) expanded.delete(id);
  if (current.contains(active)) {
    const key = active.closest("[id]")?.id;
    retainedFocus = key ? {key, selection} : undefined;
  }
  if (retainedFocus && !live.has(retainedFocus.key.replace(/^(n-|tab-|field-)/, ""))) {
    retainedFocus = undefined;
  }
  const restore = retainedFocus;
  current.replaceWith(next);
  applyFilters();
  if (restore) {
    const node = document.getElementById(restore.key);
    const field = node?.matches("input,select,summary") ? node : node?.querySelector("input,select,summary");
    field?.focus({preventScroll: true});
    if (restore.selection && field?.setSelectionRange) field.setSelectionRange(...restore.selection);
  } else if (active && active.matches("button,a")) {
    next.querySelector(".noka-form-actions " + active.localName)?.focus({preventScroll: true});
  }
}

function connect() {
  const total = Number(main.dataset.total || 0);
  if (total > 0 && Number(main.dataset.rev) >= total) return;
  const source = new EventSource("/events");
  source.onmessage = event => {
    const rev = Number(event.lastEventId);
    if (rev <= Number(main.dataset.rev)) return;
    reconcile(JSON.parse(event.data));
    main.dataset.rev = String(rev);
    if (total > 0 && rev === total) source.close();
  };
  window.addEventListener("pagehide", () => source.close(), {once: true});
}
window.addEventListener("pageshow", connect);
