"use strict";
const csrf = document.querySelector("meta[name='csrf-token']").content;
const panels = new Map();
let focus;
document.addEventListener("pointerdown", () => { focus = undefined; });
document.addEventListener("focusin", ({target}) => {
  if (target.id !== focus?.id) focus = undefined;
});
const live = new LiveView.LiveSocket("/live", Phoenix.Socket, {
  params: () => ({_csrf_token: csrf, rev: Number(document.querySelector("main")?.dataset.rev)}),
  dom: {
    onPatchStart() {
      const field = document.activeElement;
      if (field.id.startsWith("field-")) {
        const range = field.selectionStart == null ? null :
          [field.selectionStart, field.selectionEnd, field.selectionDirection];
        focus = {id: field.id, range};
      }
      for (const panel of document.querySelectorAll("main details[id]")) {
        panels.set(panel.id, panel.open);
      }
    },
    onPatchEnd() {
      const main = document.querySelector("main");
      if (!main) return;
      const ids = new Set(main.dataset.live?.split(" ") ??
        Array.from(main.querySelectorAll("section[id]"), el => el.id.slice(2)));
      for (const [id, open] of panels) {
        if (!ids.has(id.slice(4))) panels.delete(id);
        else {
          const panel = document.getElementById(id);
          if (panel) panel.open = open;
        }
      }
      if (!focus) return;
      if (!ids.has(focus.id.slice(6))) {
        focus = undefined;
        return;
      }
      const field = document.getElementById(focus.id);
      if (field && (document.activeElement === document.body || document.activeElement === field)) {
        const {range} = focus;
        field.focus({preventScroll:true});
        if (range) field.setSelectionRange(...range);
      }
    }
  }
});
live.connect();
