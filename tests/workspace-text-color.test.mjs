import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

const css = await readFile(new URL('../src/index.css', import.meta.url), 'utf8');
const cartoonCss = await readFile(new URL('../src/cartoon.css', import.meta.url), 'utf8');

test('conversation content stays inside the resized center pane', () => {
  assert.match(
    css,
    /\.message-list\s*\{[^}]*grid-template-columns:\s*minmax\(0, 1fr\);[^}]*min-width:\s*0;/s,
  );
  assert.match(css, /\.message\s*\{[^}]*min-width:\s*0;[^}]*max-width:\s*100%;/s);
  assert.match(
    css,
    /\.message-content\s*\{[^}]*max-width:\s*100%;[^}]*overflow-wrap:\s*anywhere;/s,
  );
  assert.match(
    css,
    /\.message-content pre\s*\{[^}]*max-width:\s*100%;[^}]*overflow-wrap:\s*anywhere;[^}]*white-space:\s*pre-wrap;/s,
  );
});

test('composer metrics center each group in an equal invisible region', () => {
  assert.match(
    css,
    /\.composer-metrics\s*\{[^}]*display:\s*grid;[^}]*grid-template-columns:\s*repeat\(5, minmax\(0, 1fr\)\);[^}]*column-gap:\s*0;/s,
  );
  assert.match(
    css,
    /\.composer-metric-group\s*\{[^}]*justify-content:\s*center;[^}]*min-width:\s*0;[^}]*white-space:\s*nowrap;/s,
  );
});

test('conversation rail uses optically even gaps around its divider', () => {
  assert.match(cartoonCss, /\.rail-header\s*\{[^}]*padding:\s*13px 14px 16px;/s);
  assert.match(cartoonCss, /\.rail-scroll\s*\{[^}]*padding:\s*12px 14px 16px;/s);
  assert.match(cartoonCss, /\.conversation-history-list\s*\{[^}]*gap:\s*11px;/s);
});

test('library search dialog uses one visible edge without a hard depth line', () => {
  assert.match(
    cartoonCss,
    /\.library-search-dialog,\s*\[data-theme='dark'\] \.library-search-dialog\s*\{[^}]*box-shadow:\s*var\(--cartoon-shadow\);/s,
  );
});

test('cartoon theme keeps secondary text readable in every surface scheme', () => {
  assert.match(
    cartoonCss,
    /--muted:\s*color-mix\(in srgb, #59555d 90%, var\(--canvas\)\);/,
  );
  assert.match(
    cartoonCss,
    /\[data-theme='dark'\]\s*\{[^}]*--muted:\s*color-mix\(in srgb, #aaa7b0 80%, var\(--canvas\)\);/s,
  );
});

test('normal text uses one primary color per theme across the desktop shell', () => {
  assert.match(
    cartoonCss,
    /:root\s*\{[^}]*--text-primary:\s*#3a3b3d;[^}]*--ink:\s*var\(--text-primary\);[^}]*--body-ink:\s*var\(--text-primary\);[^}]*--strong-ink:\s*var\(--text-primary\);/s,
  );
  assert.match(
    cartoonCss,
    /:root\[data-theme='dark'\]\s*\{[^}]*--text-primary:\s*#c7c7c7;[^}]*--ink:\s*var\(--text-primary\);[^}]*--body-ink:\s*var\(--text-primary\);[^}]*--strong-ink:\s*var\(--text-primary\);/s,
  );
  assert.match(cartoonCss, /--nav-text:\s*var\(--text-primary\);/);
  assert.match(
    cartoonCss,
    /\.main-pane,\s*\.right-rail\s*\{\s*--ink:\s*var\(--text-primary\);/s,
  );
  assert.doesNotMatch(css, /--content-ink:/);
  assert.match(css, /\.tier-items button\s*\{[^}]*color:\s*var\(--ink\);/s);
  assert.match(css, /\[data-theme='dark'\] \.tier-items button\s*\{\s*color:\s*var\(--ink\);/s);
  assert.match(css, /\.message-content\s*\{[^}]*color:\s*var\(--ink\);/s);
  assert.match(css, /\[data-theme='dark'\] \.message-content,[\s\S]*?color:\s*var\(--ink\);/s);
});

test('sidebar and settings selections use a flat background without an edge or shadow', () => {
  assert.match(
    cartoonCss,
    /\.nav-button\.active,[\s\S]*?\.nav-chat-row\.active:has\(button:focus-visible\)\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--accent\) 8%, var\(--secondary-surface\)\);[^}]*border:\s*0;[^}]*box-shadow:\s*none;/s,
  );
  assert.match(
    cartoonCss,
    /\.settings-page \.settings-nav button\.active,\s*\[data-theme='dark'\] \.settings-page \.settings-nav button\.active\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--accent\) 8%, var\(--secondary-surface\)\);[^}]*border:\s*0;[^}]*box-shadow:\s*none;/s,
  );
});

test('conversation selection follows the chosen surface scheme with regular text', () => {
  assert.match(
    css,
    /\.conversation-history-item:hover,[\s\S]*?\.conversation-history-item\.unread\s*\{\s*background:\s*color-mix\(in srgb, var\(--sidebar-surface\) 38%, var\(--canvas\)\);/s,
  );
  assert.match(
    css,
    /\[data-theme='dark'\] \.conversation-history-item:hover,[\s\S]*?\[data-theme='dark'\] \.conversation-history-item\.unread\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--sidebar-surface\) 38%, var\(--canvas\)\);/s,
  );
  assert.doesNotMatch(
    css,
    /\[data-theme='dark'\] \.conversation-history-item(?:\.active)?\s*>\s*button:first-child(?:\:hover[^,\s]*)?\s*\{[^}]*background:\s*var\(--accent-soft\);/s,
  );
  assert.match(
    css,
    /\.conversation-history-item strong\s*\{[^}]*font-size:\s*14px;[^}]*font-weight:\s*400;/s,
  );
  assert.match(
    css,
    /\.conversation-history-item small\s*\{[^}]*font-size:\s*13px;[^}]*font-weight:\s*400;/s,
  );
});

test('tier list dark surfaces remain transparent to the selected color scheme', () => {
  assert.match(
    css,
    /\.tier-map,\s*\[data-theme='dark'\] \.tier-map\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--secondary-surface\) 88%, transparent\);[^}]*border:\s*0;/s,
  );
  assert.match(
    css,
    /\.tier-items,\s*\[data-theme='dark'\] \.tier-items\s*\{[^}]*background:\s*transparent;/s,
  );
  assert.match(
    css,
    /\[data-theme='dark'\] \.tier-label\s*\{[^}]*var\(--tier-color\) 17%, var\(--paper\)/s,
  );
  assert.doesNotMatch(css, /\[data-theme='dark'\] \.tier-(?:map|row|label|items)\s*\{[^}]*(?:#1c1e1d|#252725|#363937|#383b39|rgba\(31, 33, 32)/s);
});

test('tier dragging uses the shared day and night interaction color', () => {
  assert.match(
    css,
    /\.tier-drag-placeholder\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--switch-on\) 28%, var\(--tertiary-surface\)\);/s,
  );
  assert.match(
    css,
    /\.tier-item-ghost\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--switch-on\) 28%, var\(--tertiary-surface\)\);/s,
  );
});

test('home entry cards and tier list use borderless color-block surfaces', () => {
  assert.match(css, /\.start-cards\s*\{[^}]*gap:\s*16px;/s);
  assert.match(
    css,
    /\.action-card,\s*\[data-theme='dark'\] \.action-card\s*\{[^}]*background:\s*color-mix\(in srgb, var\(--shape-color\) 10%, var\(--paper\)\);[^}]*border:\s*0;[^}]*box-shadow:\s*none;/s,
  );
  assert.match(
    css,
    /\.tier-row,\s*\[data-theme='dark'\] \.tier-row\s*\{[^}]*border-bottom:\s*0;/s,
  );
});
