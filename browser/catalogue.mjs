import {inspect,axePath} from "./accessibility.mjs";
import {chromium} from "playwright";
import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const browser=await chromium.launch({channel:"chrome"});
try{
for(const stack of ["rust","elixir"]){
const html=readFileSync("artifacts/"+stack+".html","utf8");
const page=await browser.newPage({viewport:{width:360,height:800}});
await page.setContent(`<!doctype html><html lang="en"><title>Catalogue</title><body><main><h1>Noka</h1>${html}</main></body></html>`);

await page.addStyleTag({path:"design/tokens.css"});
assert.equal(await page.locator("script").count(),0);
assert.equal(await page.locator("summary").count(),12);
for(let index=0;index<12;index++){
 const summary=page.locator("summary").nth(index);
 await summary.focus();await page.keyboard.press("Enter");
 assert(await summary.evaluate(x=>x.parentElement.open));
}
assert.equal(await page.getByRole("table").count(),3);
assert.equal(await page.getByRole("heading",{level:2}).count(),1);
assert.equal(await page.locator("svg[aria-hidden=true]").count(),2);
assert(await page.locator("button[disabled]").isDisabled());
const box=page.getByRole("checkbox");
await box.focus();await page.keyboard.press("Space");assert.equal(await box.isChecked(),false);
const select=page.getByRole("combobox");
await select.focus();await page.keyboard.press("ArrowUp");assert.equal(await select.inputValue(),"a");
const field=page.getByRole("textbox");await field.focus();await page.keyboard.press("End");await page.keyboard.type("x");assert((await field.inputValue()).endsWith("x"));
assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
await page.addScriptTag({path:axePath});
for(const width of [360,768,1440]){
 await page.setViewportSize({width,height:800});
 for(const colorScheme of ["dark","light"]){
  await page.emulateMedia({colorScheme,reducedMotion:"reduce"});
  assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  await inspect(page);
 }
}
console.log(stack,"catalogue interaction passed");
await page.close();
}
}finally{await browser.close()}
