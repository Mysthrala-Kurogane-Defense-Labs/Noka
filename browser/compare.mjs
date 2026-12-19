import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
const [a,b]=process.argv.slice(2).map(file=>JSON.parse(readFileSync(file,"utf8")));
assert.deepStrictEqual(a,b);
console.log("Equal models at revision",a.rev);
