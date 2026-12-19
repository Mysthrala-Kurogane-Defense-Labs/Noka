import assert from "node:assert/strict";
import {createRequire} from "node:module";
const require=createRequire(import.meta.url);
export const axePath=require.resolve("axe-core/axe.min.js");
export async function inspect(page){
  const issues=await page.evaluate(async()=>{
    const result=await window.axe.run(document);
    return result.violations.map(({id,impact,nodes})=>({id,impact,targets:nodes.map(n=>n.target)}));
  });
  assert.deepEqual(issues,[]);
}
