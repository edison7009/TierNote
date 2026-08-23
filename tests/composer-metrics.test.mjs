import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const app = readFileSync(new URL('../src/App.tsx', import.meta.url), 'utf8');
const styles = readFileSync(new URL('../src/index.css', import.meta.url), 'utf8');

test('composer usage centers grouped metrics in equal regions', () => {
  assert.match(app, /composer-metric-token-group/);
  assert.match(app, /formatCompactTokens\(usage\.promptTokens\)/);
  assert.match(app, /formatCompactTokens\(usage\.completionTokens\)/);
  assert.match(
    styles,
    /\.composer-metrics\s*\{[^}]*display:\s*grid;[^}]*grid-template-columns:\s*repeat\(5, minmax\(0, 1fr\)\);/s,
  );
  assert.match(styles, /\.composer-metric-group \+ \.composer-metric-group::before\s*\{[^}]*content:\s*'\|';/s);
  assert.match(
    styles,
    /@container \(max-width:\s*520px\)[\s\S]*grid-template-columns:\s*repeat\(2, minmax\(0, 1fr\)\);/,
  );
  assert.match(styles, /\.composer-metric-token-group::before,[\s\S]*display:\s*none;/);
});
