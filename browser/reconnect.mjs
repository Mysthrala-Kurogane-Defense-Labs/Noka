import {chromium} from "playwright";
import assert from "node:assert/strict";
const browser=await chromium.launch({channel:"chrome"});
try {
await Promise.all([4141,4142].map(async port=>{
 const ctx=await browser.newContext();
 const page=await ctx.newPage();
 await page.goto("http://127.0.0.1:"+port);
 if(port===4142)await page.locator(".phx-connected").waitFor();
 const input=page.getByRole("textbox");
 await input.fill("pump");
 await input.evaluate(el=>el.setSelectionRange(1,3,"backward"));
 await page.waitForFunction(()=>[...document.querySelectorAll("#n-records li")].filter(x=>!x.hidden).length===2);
 const dev=await ctx.newCDPSession(page);
 await dev.send("Network.enable");
 await dev.send("Network.emulateNetworkConditions",{offline:true,latency:0,downloadThroughput:0,uploadThroughput:0});
 if(port===4142)await page.evaluate(()=>live.disconnect());
 await page.waitForTimeout(3400);
 await dev.send("Network.emulateNetworkConditions",{offline:false,latency:150,downloadThroughput:50000,uploadThroughput:50000});
 if(port===4142)await page.evaluate(()=>live.connect());
 await page.getByText(/EV-02 reviewed/).waitFor({timeout:18000});
 assert.equal(await input.inputValue(),"pump");
 assert.deepEqual(await input.evaluate(el=>[document.activeElement===el,el.selectionStart,el.selectionEnd,el.selectionDirection]),[true,1,3,"backward"]);
 assert.equal(await page.locator("#n-records li:visible").count(),2);
 assert.equal(await page.locator("#n-count output").count(),1);
 console.log(port,"retained filter after simulated network loss");
}));
}finally{await browser.close()}
