"use strict";
const csrf = document.querySelector("meta[name='csrf-token']").content;
const live = new LiveView.LiveSocket("/live", Phoenix.Socket, {
  params: () => ({_csrf_token: csrf, rev: Number(document.querySelector("main")?.dataset.rev)}),
  dom: {
    onBeforeElUpdated(from, to) {
      if (from.tagName === "DETAILS" && from.id === to.id) to.open = from.open;
    }
  }
});
live.connect();
