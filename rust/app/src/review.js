"use strict";
const main = document.querySelector("main");
const edits = new Map();
const expanded = new Map();
let retainedFocus;
document.addEventListener("focusin", () => { retainedFocus = undefined; });
document.addEventListener("pointerdown", () => { retainedFocus = undefined; });
function filterEvidence() {
  const query = main.querySelector("input[name=filter]")?.value.toLowerCase() || "";
  for (const row of main.querySelectorAll(".evidence li")) {
    row.hidden = !row.textContent.toLowerCase().includes(query);
  }
}
main.addEventListener("input", ({target}) => {
  if (!target.matches("input,select")) return;
  edits.set(target.name, target.type === "checkbox" ? target.checked : target.value);
  filterEvidence();
});

// Only parse the same-origin renderer's escaped HTML, never protocol messages.
function reconcile(html) {
  const next = new DOMParser().parseFromString(html, "text/html").querySelector("form");
  const current = main.querySelector("form");
  const active = document.activeElement;
  const selection = active.selectionStart == null ? null :
    [active.selectionStart, active.selectionEnd, active.selectionDirection];
  for (const tab of current.querySelectorAll("details")) expanded.set(tab.id, tab.open);
  for (const tab of next.querySelectorAll("details")) {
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
  const live = new Set(Element.prototype.getAttribute.call(next, "data-live")?.split(" ") ??
    Array.from(next.querySelectorAll("section[id]"), node => node.id.slice(2)));
  for (const name of edits.keys()) if (!live.has(name)) edits.delete(name);
  for (const id of expanded.keys()) if (!live.has(id.slice(4))) expanded.delete(id);
  if (current.contains(active)) {
    const key = active.closest("[id]")?.id;
    retainedFocus = key ? {key, selection} : undefined;
  }
  if (retainedFocus && !live.has(retainedFocus.key.replace(/^(n-|tab-)/, ""))) {
    retainedFocus = undefined;
  }
  const restore = retainedFocus;
  current.replaceWith(next);
  filterEvidence();
  if (restore) {
    const node = document.getElementById(restore.key);
    const field = node?.querySelector("input,select,summary");
    field?.focus({preventScroll:true});
    if (restore.selection) field?.setSelectionRange(...restore.selection);
  } else if (active.matches("button,a")) {
    next.querySelector(":scope > " + active.localName)?.focus({preventScroll:true});
  }
}

function connect() {
  const total = Number(main.dataset.total);
  if (Number(main.dataset.rev) >= total) return;
  const source = new EventSource("/events");
  source.onmessage = event => {
    const rev = Number(event.lastEventId);
    if (rev <= Number(main.dataset.rev)) return;
    reconcile(JSON.parse(event.data));
    main.dataset.rev = String(rev);
    if (rev === total) source.close();
  };
  window.addEventListener("pagehide", () => source.close(), {once:true});
}
window.addEventListener("pageshow", connect);
