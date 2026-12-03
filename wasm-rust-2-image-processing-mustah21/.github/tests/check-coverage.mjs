#!/usr/bin/env node

import { execSync } from 'node:child_process';

try {
  const output = execSync('cargo +nightly tarpaulin 2>&1', { encoding: 'utf-8' });
  
  // Extract the coverage percentage from the output
  const match = output.match(/(\d+\.\d+)% coverage/);
  
  let result = 'fail';
  
  if (match) {
    const coverage = parseFloat(match[1]);
    
    if (coverage >= 88.0) {
      result = 'pass';
    }
  }
  
  console.log(result);
} catch (error) {
  console.log('fail');
}
