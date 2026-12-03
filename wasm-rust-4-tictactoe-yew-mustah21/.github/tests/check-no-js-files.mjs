#!/usr/bin/env node

/**
 * Verifies that there are no JavaScript files in the root of the project and in the src directory.
 */

import fs from "node:fs";
import path from "node:path";
import { cwd } from "node:process";

const rootDir = cwd();
const srcDir = path.join(rootDir, "src");

// Find JavaScript files in a directory, optionally recursive
function findJsFiles(dir, recursive = false) {
  const files = [];
  const entries = fs.readdirSync(dir, { withFileTypes: true });

  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory() && recursive) {
      files.push(...findJsFiles(fullPath, recursive));
    } else if (
      entry.isFile() &&
      (entry.name.endsWith(".js") || entry.name.endsWith(".mjs"))
    ) {
      files.push(fullPath);
    }
  }

  return files;
}

// Check for JavaScript files in root directory (non-recursive)
console.log("Checking for JavaScript files in root directory...");
const rootJsFiles = findJsFiles(rootDir, false);

if (rootJsFiles.length > 0) {
  console.error(`Found ${rootJsFiles.length} JavaScript file(s) in root/:`);
  rootJsFiles.forEach((file) => {
    console.error(`  - ${path.basename(file)}`);
  });
  console.error(
    "The minimax logic should be implemented in Rust, not JavaScript",
  );
  process.exit(1);
}
console.log("No JavaScript files in root directory");

// Check that there are no JavaScript files in src directory (recursive)
console.log("Checking for JavaScript files in src directory...");
const jsFiles = findJsFiles(srcDir, true);

if (jsFiles.length > 0) {
  console.error(`Found ${jsFiles.length} JavaScript file(s) in src/:`);
  jsFiles.forEach((file) => {
    console.error(`  - ${path.relative(srcDir, file)}`);
  });
  console.error(
    "The minimax logic should be implemented in Rust, not JavaScript",
  );
  process.exit(1);
}
console.log("No JavaScript files in src directory");

process.exit(0);
