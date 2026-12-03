#!/usr/bin/env node

import { execSync } from 'node:child_process';

try {
  const output = execSync('cargo +nightly tarpaulin --out Xml --output-dir coverage 2>&1', { encoding: 'utf-8' });

  // Extract the coverage percentage from the output
  const match = output.match(/(\d+\.\d+)% coverage/);
  
  let result = 'fail';
  
  if (match) {
    const coverage = parseFloat(match[1]);
    console.error(`Native coverage: ${coverage}%`);
    console.error('Note: Coverage measures native-testable Rust code only.');
    
    // Target: 95% coverage for code testable in native environment
    // This accounts for WASM-only bindings in detector.rs that require browser APIs
    // Pure modules (preprocessing, postprocessing, types, utils) have near 100% coverage
    if (coverage >= 95.0) {
      result = 'pass';
    } else {
      console.error(`Coverage ${coverage}% is below threshold of 95%`);
    }
  } else {
    console.error('Could not extract coverage percentage from output');
  }
  
  console.log(result);
} catch (error) {
  console.error('Error running tarpaulin:', error.message);
  console.log('fail');
}
