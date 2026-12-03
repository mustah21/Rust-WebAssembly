#!/usr/bin/env node

/**
 * WASI Module tests with Wasmtime
 *
 * https://docs.wasmtime.dev/cli-options.html
 */
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { cwd } from "node:process";

const testCases = [
  { count: 1, expected: 1, description: "Fibonacci count: 1" },
  { count: 2, expected: 1, description: "Fibonacci count: 2" },
  { count: 5, expected: 5, description: "Fibonacci count: 5" },
  { count: 10, expected: 55, description: "Fibonacci count: 10" },
  { count: 20, expected: 6765, description: "Fibonacci count: 20" },
];

const errorCases = [
  { count: 0, description: "Invalid input (count: 0, too low)" },
  { count: 101, description: "Invalid input (count: 101, too high)" },
  { count: 95, description: "Overflow case (count: 95)" },
];

const validationErrorCases = [
  { input: "{}", description: "Missing count property" },
  {
    input: '{"count": "10"}',
    description: "Count as string instead of number",
  },
  { input: '{"count": true}', description: "Count as boolean" },
  { input: '{"count": null}', description: "Count as null" },
  { input: '{"count": 10.5}', description: "Count as float" },
  { input: '{"count": -5}', description: "Negative count" },
  { input: '{"other": 10}', description: "Wrong property name" },
];

// Path to the WASI preview1 binary that students must build
const wasmPath = join(
  cwd(),
  "target",
  "wasm32-wasip1",
  "release",
  "fibonacci_api.wasm",
);

async function runWasmTest(testData, isError = false) {
  return new Promise((resolve) => {
    // Run wasmtime with input
    const wasmtime = spawn("wasmtime", [wasmPath], {
      stdio: ["pipe", "pipe", "pipe"],
    });

    let stdout = "";
    let stderr = "";

    wasmtime.stdout.on("data", (data) => {
      stdout += data.toString();
    });

    wasmtime.stderr.on("data", (data) => {
      stderr += data.toString();
    });

    // Send JSON input to the WASM module
    // For validation error cases, use the raw input, otherwise create JSON from count
    const jsonInput = testData.input
      ? testData.input
      : JSON.stringify({ count: testData.count });
    wasmtime.stdin.write(jsonInput + "\n");
    wasmtime.stdin.end();

    wasmtime.on("close", (code) => {
      const result = stdout.trim();

      try {
        const response = JSON.parse(result);

        if (isError) {
          // Error cases should return a valid JSON response with error field
          if (response.error) {
            console.log(
              `PASS: ${testData.description} (error: ${response.error})`,
            );
            resolve({ passed: true });
          } else {
            console.log(
              `FAIL: ${testData.description} (expected error, got result: ${response.result})`,
            );
            resolve({ passed: false });
          }
        } else {
          // Success cases should return result matching expected
          if (response.result === testData.expected) {
            console.log(
              `PASS: ${testData.description} (result: ${response.result})`,
            );
            resolve({ passed: true });
          } else {
            console.log(
              `FAIL: ${testData.description} (expected: ${testData.expected}, got: ${response.result})`,
            );
            resolve({ passed: false });
          }
        }
      } catch (parseError) {
        console.log(
          `FAIL: ${testData.description} (invalid JSON response: ${result})`,
        );
        resolve({ passed: false });
      }
    });

    wasmtime.on("error", (error) => {
      console.log(`FAIL: ${testData.description} (${error.message})`);
      resolve({ passed: false });
    });
  });
}

async function main() {
  console.log("Fibonacci WASI Test Suite with Wasmtime\n");

  // Verify WASM binary exists once at the start
  try {
    readFileSync(wasmPath);
  } catch (err) {
    console.log(`ERROR: Cannot load WASM module at ${wasmPath}`);
    process.exit(1);
  }

  let totalTests = 0;
  let passedTests = 0;

  // Run success cases
  console.log("Success Cases:");
  for (const testCase of testCases) {
    const result = await runWasmTest(testCase);
    totalTests++;
    if (result.passed) passedTests++;
  }

  // Run range validation error cases
  console.log("\nRange Validation Error Cases:");
  for (const testCase of errorCases) {
    const result = await runWasmTest(testCase, true);
    totalTests++;
    if (result.passed) passedTests++;
  }

  // Run JSON/type validation error cases
  console.log("\nJSON/Type Validation Error Cases:");
  for (const testCase of validationErrorCases) {
    const result = await runWasmTest(testCase, true);
    totalTests++;
    if (result.passed) passedTests++;
  }

  console.log(`\nResults: ${passedTests}/${totalTests} tests passed`);

  if (passedTests === totalTests) {
    console.log("SUCCESS: All tests passed");
    process.exit(0);
  } else {
    console.log("FAILURE: Some tests failed");
    process.exit(1);
  }
}

main().catch((error) => {
  console.error("Fatal error:", error);
  process.exit(1);
});
