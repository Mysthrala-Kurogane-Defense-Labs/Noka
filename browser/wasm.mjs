import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const module = new WebAssembly.Module(readFileSync("rust/target/wasm32-unknown-unknown/debug/examples/portable.wasm"));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const instance = new WebAssembly.Instance(module);
assert.equal(instance.exports.main(0, 0), 0);
console.log("Portable subset (core + wire + html + gate + pool) WASM assertions passed");
