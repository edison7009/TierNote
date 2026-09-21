import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const app = readFileSync(new URL('../src/App.tsx', import.meta.url), 'utf8');
const styles = readFileSync(new URL('../src/index.css', import.meta.url), 'utf8');

test('composer omits the persistent usage footer', () => {
  assert.doesNotMatch(app, /composer-metrics|composer-metric-group/);
  assert.doesNotMatch(styles, /composer-metrics|composer-metric-group/);
  assert.match(app, /<form className="composer" onSubmit=\{submit\}>/);
});
