import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { runInNewContext } from 'node:vm';
import ts from 'typescript';

const styles = readFileSync(new URL('../src/index.css', import.meta.url), 'utf8');
const app = readFileSync(new URL('../src/App.tsx', import.meta.url), 'utf8');

test('center content reserves symmetric scrollbar gutters', () => {
  assert.match(
    styles,
    /\.content-scroll\s*\{[^}]*scrollbar-gutter:\s*stable both-edges;/s,
  );
});

test('center content keeps a restrained scrollbar visible between interactions', () => {
  assert.match(app, /const contentScrollRef = useAutoHideScrollbar<HTMLDivElement>\(true, !settingsOpen\);/);
  assert.match(
    styles,
    /\.tier-scrollbar-persistent:not\(\.is-empty\) \.tier-scrollbar-slider\s*\{[^}]*opacity:\s*0\.36;/s,
  );
});

test('content scrollbar rebinds after returning from settings', () => {
  const source = app.slice(app.indexOf('function useAutoHideScrollbar'), app.indexOf('function normalizeMarkdown'));
  const ref = { current: null };
  const bound = new Set();
  let previousDeps;
  let pendingEffect;
  let cleanup;
  const hook = runInNewContext(`${ts.transpile(source)}; useAutoHideScrollbar`, {
    useRef: () => ref,
    useEffect: (effect, deps) => {
      if (!previousDeps || deps.some((value, index) => value !== previousDeps[index])) {
        pendingEffect = effect;
        previousDeps = deps;
      }
    },
    bindAutoHideScrollbar: (element) => {
      bound.add(element);
      return () => bound.delete(element);
    },
  });
  const render = (element, settingsOpen) => {
    hook(true, !settingsOpen);
    ref.current = element;
    if (pendingEffect) {
      cleanup?.();
      cleanup = pendingEffect();
      pendingEffect = undefined;
    }
  };
  const firstContent = {};
  render(firstContent, false);
  assert.ok(bound.has(firstContent));
  render(null, true);
  assert.equal(bound.size, 0, 'settings removes the old scrollbar binding');
  const restoredContent = {};
  render(restoredContent, false);
  assert.ok(bound.has(restoredContent), 'returning binds the new content element');
  cleanup();
  assert.equal(bound.size, 0);
});

test('conversation rail tightens only the edge beside the center scrollbar', () => {
  assert.match(
    styles,
    /\.rail-header\s*\{\s*min-height:\s*0;\s*padding:\s*10px 12px 10px 8px;/s,
  );
  assert.match(
    styles,
    /\.rail-scroll\s*\{\s*padding:\s*0 12px 10px 8px;/s,
  );
});
