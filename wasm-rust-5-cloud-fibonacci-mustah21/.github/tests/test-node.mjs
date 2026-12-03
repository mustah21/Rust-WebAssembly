#!/usr/bin/env node

/**
 * Node.js WASI Binary Load Test
 * https://nodejs.org/api/wasi.html
 */

import { WASI } from "node:wasi";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { cwd } from "node:process";

const wasmPath = join(
  cwd(),
  "target",
  "wasm32-wasip1",
  "release",
  "fibonacci_api.wasm",
);

async function main() {
  console.log(`Fibonacci WASI Binary Load Test`);

  try {
    // Verify WASM binary exists
    readFileSync(wasmPath);
    console.log("PASS: WASM binary found");

    // Create WASI instance
    const wasi = new WASI({
      returnOnExit: true,
      version: "preview1",
    });
    console.log("PASS: WASI instance created");

    // Create WebAssembly module and instance
    const wasmModule = new WebAssembly.Module(readFileSync(wasmPath));
    console.log("PASS: WebAssembly module created");

    const instance = new WebAssembly.Instance(
      wasmModule,
      wasi.getImportObject(),
    );
    console.log("PASS: WASI module instance created");

    const wasmExports = instance.exports;

    // Check for exported WASI entry points
    const hasStart = typeof wasmExports._start === "function";
    const hasMainVoid = typeof wasmExports.__main_void === "function";

    if (!hasStart && !hasMainVoid) {
      console.log("FAIL: No _start or __main_void function found");
      process.exit(1);
    }

    console.log("PASS: WASI entry points found");
    console.log("\nSUCCESS: WASM binary loaded successfully");
    process.exit(0);
  } catch (error) {
    console.error(`FAIL: ${error.message}`);
    process.exit(1);
  }
}

main();
