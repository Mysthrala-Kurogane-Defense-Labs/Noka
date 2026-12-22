"use strict";
const $ = id => document.getElementById(id);
const stage = $("stage");
const edits = new Map();
const expanded = new Map();
let state = { sid: "", rev: 0, view: "studio", root: null, live: [], retired: [] };
let seq = 0;
let lastEvent = null;

function setStatus(msg) {
  $("studio-status").textContent = msg;
}

function applyFilters() {
  const filters = [];
  for (const field of stage.querySelectorAll("input[data-filter-target],select[data-filter-target]")) {
    filters.push([field.dataset.filterTarget || "*", (field.value || "").trim().toLowerCase()]);
  }
  for (const list of stage.querySelectorAll(".evidence")) {
    const id = list.id.slice(2);
    const needle = filters.filter(([t]) => t === "*" || t === id).map(([, q]) => q).find(Boolean) || "";
    for (const row of list.querySelectorAll("li")) {
      row.hidden = needle !== "" && !row.textContent.toLowerCase().includes(needle);
    }
  }
  for (const tbl of stage.querySelectorAll(".table")) {
    const id = tbl.id.slice(2);
    const active = filters.filter(([t]) => t === id);
    if (!active.length) continue;
    const needle = active.map(([, q]) => q).find(Boolean) || "";
    for (const row of tbl.querySelectorAll("tbody tr")) {
      row.hidden = needle !== "" && !row.textContent.toLowerCase().includes(needle);
    }
  }
}

function reconcile(html) {
  const parsed = new DOMParser().parseFromString(html, "text/html");
  const next = parsed.querySelector(".noka-view, form");
  if (!next) return;
  const active = document.activeElement;
  const inside = stage.contains(active);
  const focusKey = inside ? active.closest("[id]")?.id : null;
  const selection = inside && active.selectionStart != null
    ? [active.selectionStart, active.selectionEnd, active.selectionDirection]
    : null;

  for (const tab of stage.querySelectorAll("details[id]")) expanded.set(tab.id, tab.open);
  for (const tab of next.querySelectorAll("details[id]")) {
    if (expanded.has(tab.id)) tab.open = expanded.get(tab.id);
  }
  for (const field of next.querySelectorAll("input,select")) {
    if (!edits.has(field.name)) continue;
    const val = edits.get(field.name);
    if (field.type === "checkbox") field.checked = val;
    else {
      if (field.tagName === "SELECT" && !Array.from(field.options).some(o => o.value === val)) {
        field.add(new Option(val, val));
      }
      field.value = val;
    }
  }
  const live = new Set(next.dataset.live?.split(" ").filter(Boolean) || []);
  for (const name of edits.keys()) if (!live.has(name)) edits.delete(name);
  for (const id of expanded.keys()) if (!live.has(id.slice(4))) expanded.delete(id);

  stage.replaceChildren(next);
  applyFilters();

  if (focusKey && live.has(focusKey.replace(/^(n-|tab-|field-)/, ""))) {
    const el = document.getElementById(focusKey);
    const field = el?.matches("input,select,summary") ? el : el?.querySelector("input,select,summary");
    field?.focus({ preventScroll: true });
    if (selection && field?.setSelectionRange) field.setSelectionRange(...selection);
  }
}

function walkContainers(node, out = []) {
  if (!node) return out;
  if (["stack", "grid", "tabs"].includes(node.type)) out.push(node.id);
  for (const child of node.children || []) walkContainers(child, out);
  return out;
}

function updateInspector(data) {
  state = data;
  $("stage-rev").textContent = `view ${data.view} · rev ${data.rev}`;
  $("retired-ids").textContent = data.retired.length ? data.retired.join(", ") : "none";

  const containers = walkContainers(data.root);
  const parentSel = $("add-parent");
  const prevParent = parentSel.value;
  parentSel.replaceChildren(...containers.map(id => new Option(id, id)));
  if (containers.includes(prevParent)) parentSel.value = prevParent;

  const targetSel = $("target-node");
  const prevTarget = targetSel.value;
  const nonRoot = data.live.filter(id => id !== data.root?.id);
  targetSel.replaceChildren(...data.live.map(id => new Option(id, id)));
  if (data.live.includes(prevTarget)) targetSel.value = prevTarget;
  else if (nonRoot.length) targetSel.value = nonRoot[0];

  const log = $("audit-log");
  log.replaceChildren(...data.audit.map(entry => {
    const li = document.createElement("li");
    li.textContent = `#${entry.seq} [${entry.kind}:${entry.code}] rev ${entry.rev} — ${entry.detail}`;
    return li;
  }));

  reconcile(data.html);
  const last = data.results[data.results.length - 1];
  if (last) setStatus(`Result: ${last.status} (rev ${data.rev})`);
}

async function postJson(url, payload) {
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

async function openTemplate(template) {
  edits.clear();
  expanded.clear();
  lastEvent = null;
  $("btn-retry-event").disabled = true;
  setStatus("Loading template…");
  const data = await postJson("/studio/session", { template });
  updateInspector(data);
  $("ndjson").value = JSON.stringify({
    v: 1, view: data.view, rev: data.rev + 1, op: "append",
    parent: data.root.id,
    node: { id: "custom_note", type: "text", label: "Streamed incremental note" }
  });
}

async function sendFrames(ndjson, { atomic = true, recovery = false } = {}) {
  const data = await postJson("/studio/frame", {
    sid: state.sid, ndjson, atomic, recovery
  });
  updateInspector(data);
}

function sampleNode(type, label) {
  const id = `${type}_${++seq}`;
  switch (type) {
    case "stack":
    case "grid":
    case "tabs":
      return { id, type, label, children: [{ id: `item_${++seq}`, type: "text", label: "Child item" }] };
    case "metric":
      return { id, type, label, value: 42, unit: "units" };
    case "input":
      return { id, type, label, value: "", placeholder: "Enter value" };
    case "checkbox":
      return { id, type, label, value: false };
    case "select":
      return { id, type, label, items: ["Alpha", "Beta", "Gamma"], value: "Alpha" };
    case "button":
      return { id, type, label, action: "increment_metric", object: state.live.find(k => k !== state.root?.id) || id };
    case "table":
      return { id, type, label, columns: ["Asset", "Reading", "State"], rows: [["Unit 1", "98%", "OK"], ["Unit 2", "74%", "Check"]] };
    case "line":
    case "bar":
      return { id, type, label, unit: "kPa", labels: ["T1", "T2", "T3", "T4"], items: [12, 28, 21, 35] };
    case "diff":
      return { id, type, label, items: ["- old: 10", "+ new: 14"] };
    case "evidence":
      return { id, type, label, items: ["EV-10 · Pump D · nominal", "EV-11 · Valve E · checked"] };
    default:
      return { id, type, label };
  }
}

stage.addEventListener("input", ({ target }) => {
  if (!target.matches("input,select")) return;
  edits.set(target.name, target.type === "checkbox" ? target.checked : target.value);
  applyFilters();
});

stage.addEventListener("click", async ({ target }) => {
  const btn = target.closest("button[data-noka-action]");
  if (!btn || btn.disabled) return;
  const inputs = Array.from(stage.querySelectorAll("input,select"))
    .filter(f => !f.dataset.filterTarget)
    .map(f => f.type === "checkbox" ? `${f.name}=${f.checked}` : f.value.trim())
    .filter(Boolean);
  const payload = {
    sid: state.sid,
    id: `ev_${++seq}`,
    action: btn.dataset.nokaAction,
    object: btn.dataset.nokaObject,
    rev: state.rev,
    input: inputs.join(" · "),
    confirmed: $("confirm-sensitive").checked,
  };
  lastEvent = payload;
  $("btn-retry-event").disabled = false;
  const data = await postJson("/studio/event", payload);
  updateInspector(data);
});

$("tpl").addEventListener("change", e => openTemplate(e.target.value));
$("palette").addEventListener("change", e => {
  if (e.target.value) stage.dataset.palette = e.target.value;
  else delete stage.dataset.palette;
});
$("density").addEventListener("change", e => {
  if (e.target.value) stage.dataset.density = e.target.value;
  else delete stage.dataset.density;
});

$("btn-append").addEventListener("click", () => {
  const frame = {
    v: 1, view: state.view, rev: state.rev + 1, op: "append",
    parent: $("add-parent").value,
    node: sampleNode($("add-type").value, $("add-label").value.trim() || "Component"),
  };
  sendFrames(JSON.stringify(frame));
});

$("btn-set-state").addEventListener("click", () => {
  const frame = {
    v: 1, view: state.view, rev: state.rev + 1, op: "set",
    id: $("target-node").value,
    props: { state: $("target-state").value },
  };
  sendFrames(JSON.stringify(frame));
});

$("btn-remove").addEventListener("click", () => {
  const frame = {
    v: 1, view: state.view, rev: state.rev + 1, op: "remove",
    id: $("target-node").value,
  };
  sendFrames(JSON.stringify(frame));
});

$("btn-send-ndjson").addEventListener("click", () => {
  sendFrames($("ndjson").value, {
    atomic: $("chk-atomic").checked,
    recovery: $("chk-recovery").checked,
  });
});

$("btn-gap").addEventListener("click", () => {
  const frame = {
    v: 1, view: state.view, rev: state.rev + 5, op: "set",
    id: state.live[0] || "root",
    props: { state: "ready" },
  };
  sendFrames(JSON.stringify(frame), { atomic: false, recovery: false });
});

$("btn-snapshot").addEventListener("click", () => {
  const frame = {
    v: 1, view: state.view, rev: state.rev + 5, op: "snapshot",
    root: state.root,
    retired: state.retired,
  };
  sendFrames(JSON.stringify(frame), { atomic: false, recovery: true });
});

$("btn-retry-event").addEventListener("click", async () => {
  if (!lastEvent) return;
  const data = await postJson("/studio/event", lastEvent);
  updateInspector(data);
});

openTemplate("review").catch(err => setStatus(`Error: ${err.message}`));
