#!/usr/bin/env node

import { execSync } from "node:child_process";
import { platform } from "node:os";

const target =
  platform() === "win32"
    ? "x86_64-pc-windows-msvc"
    : "x86_64-unknown-linux-gnu";

const MIN_DOC_TESTS = 11;

console.log(`Running doc tests with target: ${target}\n`);

let output;
try {
  output = execSync(`cargo test --doc --target ${target}`, {
    encoding: "utf8",
    stdio: ["pipe", "pipe", "pipe"],
  });
} catch (error) {
  console.error("ERROR: Doc tests failed to run");
  console.error(error.stderr);
  process.exit(1);
}

// Parse test results from the summary line
// Format: test result: ok. 11 passed; 0 failed; ...
const summaryPattern = /test result: (\w+)\. (\d+) passed; (\d+) failed/;
const summaryMatch = output.match(summaryPattern);

if (!summaryMatch) {
  console.error("ERROR: Could not parse test results summary");
  process.exit(1);
}

const resultStatus = summaryMatch[1];
const passedCount = parseInt(summaryMatch[2]);
const failedCount = parseInt(summaryMatch[3]);

console.log(`Test results: ${resultStatus}`);
console.log(`  Passed: ${passedCount}`);
console.log(`  Failed: ${failedCount}\n`);

// Validate requirements
const hasMinimumTests = passedCount >= MIN_DOC_TESTS;
const allPassed = failedCount === 0 && resultStatus === "ok";

console.log(`Results:`);
console.log(
  `  ${hasMinimumTests ? "PASS" : "FAIL"} Doc test count: ${passedCount} >= ${MIN_DOC_TESTS}`,
);
console.log(
  `  ${allPassed ? "PASS" : "FAIL"} All tests passed: ${failedCount === 0 ? "yes" : "no"}`,
);

if (!hasMinimumTests || !allPassed) {
  console.log(`\nERROR: Doc tests validation failed`);
  process.exit(1);
}

console.log(`\nSUCCESS: Doc tests validation passed`);
process.exit(0);
