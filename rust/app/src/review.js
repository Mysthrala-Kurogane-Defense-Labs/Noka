"use strict";
const filter = document.querySelector("#n-filter input");
filter.addEventListener("input", () => {
  for (const item of document.querySelectorAll("#n-records li")) {
    item.hidden = !item.textContent.toLowerCase().includes(filter.value.toLowerCase());
  }
});
const source = new EventSource("/events");
source.onmessage = event => {
  const {children} = JSON.parse(event.data);
  document.querySelector("#n-count output").textContent = children.find(x => x.id === "count").value;
  const note = children.find(x => x.id === "note");
  if (note) {
    if (!document.getElementById("n-note")) {
      const row = document.createElement("p");
      row.id = "n-note";
      row.textContent = note.label;
      document.getElementById("n-root").append(row);
    }
    source.close();
  }
};
window.addEventListener("pagehide", () => source.close());
