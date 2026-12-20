import {inspect,axePath} from "./accessibility.mjs";
import {chromium} from "playwright";
import assert from "node:assert/strict";
const browser = await chromium.launch({channel:process.env.CHROME_CHANNEL || "chrome"});
console.log(browser.version());
async function check(port,width,js) {
 const base = "http://127.0.0.1:"+port;
 const page = await browser.newPage({viewport:{width,height:800},javaScriptEnabled:js});
 const errors=[];
 page.on("pageerror", e=>errors.push(e.message));
 page.on("response", r=>{if(r.status()>=400)errors.push([r.status(),r.url()])});
 await page.route("**/*",route=>{
   if(new URL(route.request().url()).origin===base)return route.continue();
   errors.push(route.request().url());return route.abort();
 });
 const head = await page.request.head(base);
 assert.equal(head.status(),200);
 assert.equal((await head.body()).length,0);
 assert.match(head.headers()["content-security-policy"],/frame-ancestors 'none'/);
 const missing = await page.request.get(base+"/missing");
 assert.equal(missing.status(),404);
 const denied = await page.request.get(base,{headers:{Origin:"https://example.invalid"}});
 assert.equal(denied.status(),403);
 const deniedWrite = await page.request.post(base+"/event",{headers:{Origin:"https://example.invalid"},data:{}});
 assert([403,404,405].includes(deniedWrite.status()));
 if(js)await page.addInitScript({path:axePath});
 const response = await page.goto(base);
 assert.equal(response.status(),200);
 assert.equal(response.headers()["content-security-policy"],head.headers()["content-security-policy"]);
 const input=page.getByRole("textbox",{name:"Filter evidence"});
 await input.waitFor({timeout:5000});
 if(port===4142 && js)await page.locator(".phx-connected").waitFor({timeout:5000});
 await page.keyboard.press("Tab");
 assert(await input.evaluate(el=>el===document.activeElement));
 await page.keyboard.type("pump");
 if(js){
 await page.getByText(/EV-02 reviewed/).waitFor({timeout:8000});
 assert(await input.evaluate(el=>el===document.activeElement && el.selectionStart===4));
 assert.match(await page.locator("output").innerText(),/2/);
 }else{
 await Promise.all([page.waitForURL(/filter=pump/),page.keyboard.press("Enter")]);
 }
 assert.equal(await page.locator("main").getAttribute("data-rev"),"3");
 assert.match(await page.locator("output").innerText(),/2/);
 assert.equal(await input.inputValue(),"pump");
 assert.equal(await page.locator("li:visible").count(),2);
 assert.equal(await page.getByRole("table").count(),1);
 assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
 if(js)await inspect(page);
 assert.deepEqual(errors,[]);
 console.log("PASS",port,width,js);
 await page.close();
}
try{
const results=await Promise.allSettled([4141,4142].flatMap(port=>[360,768,1440].flatMap(width=>[true,false].map(js=>check(port,width,js)))));
for(const result of results)if(result.status==="rejected"){console.error(result.reason);process.exitCode=1}
}finally{await browser.close()}
