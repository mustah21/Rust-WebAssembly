#!/usr/bin/env node

/**
 * Verifies that the WASM module has 2 exported functions
 * This script runs after wasm-pack build to validate the actual exports
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.join(__dirname, '../../pkg');
const wasmFile = path.join(pkgDir, 'assignment_1.js');

if (!fs.existsSync(wasmFile)) {
  console.error(`Error: WASM module not found at ${wasmFile}`);
  process.exit(1);
}

// Load the generated JS module to see what's exported
let wasmModule;
try {
  wasmModule = await import(pathToFileURL(wasmFile).href);
} catch (err) {
  console.error(`Error loading WASM module: ${err.message}`);
  process.exit(1);
}

// Filter out non-function exports and internal utilities
const functionExports = Object.keys(wasmModule).filter(key => {
  // Skip internal wasm-bindgen utilities
  if (key.startsWith('__') || key === 'default') return false;
  // Include only actual functions
  if (typeof wasmModule[key] === 'function' && (key === 'add_two_numbers' || key === 'greet')) return true;
  return false;
});

console.log(`Found ${functionExports.length} exported functions: ${functionExports.join(', ')}`);

if (functionExports.length >= 2) {
  console.log('✓ Two exported functions found');
  process.exit(0);
} else {
  console.error(`✗ Expected two exported functions, found ${functionExports.length}`);
  process.exit(1);
}
