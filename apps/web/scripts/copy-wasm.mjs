#!/usr/bin/env node
import { copyFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const src = join(here, "../../../target/wasm32-unknown-unknown/release/tonight_ffi.wasm");
const dst = join(here, "../src/engine/tonight_ffi.wasm");
copyFileSync(src, dst);
console.log(`copied tonight_ffi.wasm (${(statSync(dst).size / 1024).toFixed(0)}KB)`);
