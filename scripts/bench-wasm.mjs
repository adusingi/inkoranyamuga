// Runs the ink-core benchmark as Wasm in Node.js (V8, the engine of
// Cloudflare Workers). Build it first:
//   cargo build --release -p ink-core --example bench --target wasm32-wasip1
import { readFileSync } from "node:fs";
import { WASI } from "node:wasi";

const path = new URL("../target/wasm32-wasip1/release/examples/bench.wasm", import.meta.url);
const wasi = new WASI({ version: "preview1", args: ["bench"], env: {} });
const wasm = await WebAssembly.compile(readFileSync(path));
const instance = await WebAssembly.instantiate(wasm, wasi.getImportObject());
console.log(`Wasm ${process.version}, ${readFileSync(path).length} bytes`);
process.exitCode = wasi.start(instance);
