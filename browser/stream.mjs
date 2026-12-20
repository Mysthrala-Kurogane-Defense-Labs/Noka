import {chromium} from "playwright";
import assert from "node:assert/strict";

const browser = await chromium.launch({channel:"chrome"});
try {
  const page = await browser.newPage();
  const base = "http://127.0.0.1:4141";
  const resume = id => page.request.get(base+"/events", {headers:{"Last-Event-ID":id}});
  assert.equal((await resume("3")).status(),204);
  assert.equal((await resume("4")).status(),400);
  const last = await (await resume("2")).text();
  assert.match(last,/^id: 3$/m);
  assert.doesNotMatch(last,/^id: 2$/m);

  await page.addInitScript(() => {
    window.EventSource = class {
      constructor() { window.stream = this; }
      close() {}
    };
  });
  await page.goto(base);
  const form = value => '<form><details id="tab-a"><summary>A</summary>' +
    '<section id="n-a"><input name="a" value="'+value+'"></section>' +
    '<section id="n-b"><input type="checkbox" name="b"></section>' +
    '<section id="n-c"><select name="c"><option>x</option><option>y</option></select></section>' +
    '</details><output>'+value+'</output></form>';
  const patch = (rev,html) => page.evaluate(([rev,html]) =>
    window.stream.onmessage({lastEventId:String(rev),data:JSON.stringify(html)}),[rev,html]);
  await patch(2,form("old"));
  await page.locator("summary").click();
  await page.locator("select").selectOption("y");
  await page.getByRole("checkbox").check();
  const field = page.getByRole("textbox");
  await field.fill("draft");
  await field.evaluate(el => el.setSelectionRange(1,4,"backward"));
  await patch(3,form("new"));
  await patch(2,form("stale"));
  assert.equal(await page.locator("output").innerText(),"new");
  assert.equal(await page.locator("select").inputValue(),"y");
  assert(await page.getByRole("checkbox").isChecked());
  assert.deepEqual(await field.evaluate(el => [el===document.activeElement,el.value,el.selectionStart,el.selectionEnd,el.selectionDirection]),[true,"draft",1,4,"backward"]);
  await patch(4,'<form data-live="a b c"><p role="status">loading</p></form>');
  await patch(5,form("after"));
  assert.equal(await field.inputValue(),"draft");
  assert.deepEqual(await field.evaluate(el => [el===document.activeElement,el.selectionStart,el.selectionEnd,el.selectionDirection]),[true,1,4,"backward"]);
  assert(await page.locator("details").evaluate(el=>el.open));
  await patch(6,'<form data-live="other"></form>');
  assert.equal(await page.evaluate(()=>edits.size+expanded.size),0);
  console.log("PASS SSE resumption, stale update and nested controls");
} finally { await browser.close(); }
