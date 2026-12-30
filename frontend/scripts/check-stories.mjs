import { readFileSync } from 'node:fs';

// Storybook reports accessibility warnings separately from failed interactions.
const { result } = JSON.parse(readFileSync(0, 'utf8'));
const checks = [...result.componentTestStatuses, ...result.a11yStatuses];
const failures = checks.filter(check => check.value !== 'status-value:success');
console.log(result.componentTestCount, result.a11yCount);
if (failures.length || !result.a11yCount.success ||
    result.a11yCount.success !== result.componentTestCount.success || result.unhandledErrors.length) {
  console.error(failures, result.unhandledErrors);
  process.exitCode = 1;
}
