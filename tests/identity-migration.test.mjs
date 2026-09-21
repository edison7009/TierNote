import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

const storage = await readFile(new URL('../src/storage.ts', import.meta.url), 'utf8');
const main = await readFile(new URL('../src/main.tsx', import.meta.url), 'utf8');
const app = await readFile(new URL('../src/App.tsx', import.meta.url), 'utf8');
const config = JSON.parse(
  await readFile(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'),
);

test('TierNote is the only current desktop and browser-storage identity', () => {
  assert.equal(config.identifier, 'app.tiernote.desktop');
  assert.deepEqual(config.bundle.externalBin, ['binaries/tiernote-video-ffmpeg']);
  assert.match(storage, /const STORAGE_PREFIX = 'tiernote:'/);
  assert.match(storage, /const LEGACY_STORAGE_PREFIX = 'coffee-note:'/);
});

test('legacy browser storage migrates before startup reads current settings', () => {
  assert.match(storage, /if \(value !== null && window\.localStorage\.getItem\(nextKey\) === null\)/);
  assert.match(storage, /window\.localStorage\.removeItem\(legacyKey\)/);
  assert.ok(
    main.indexOf('migrateLegacyStorage();') < main.indexOf('applyStartupTheme();'),
    'legacy storage must migrate before the startup theme is read',
  );
});

test('previous managed library selections yield to the localized life guide', () => {
  assert.match(storage, /life-guide-migration:v2/);
  assert.match(storage, /\/\.tiernote\/我的笔记\(演示\)/);
  assert.match(storage, /\/\.tiernote\/演示笔记/);
  assert.match(storage, /\/\.tiernote\/My Notes \(Demo\)/);
  assert.match(storage, /\/\.tiernote\/Better Me/);
  assert.match(storage, /\/\.tiernote\/高价值人生指南/);
  assert.match(storage, /removeItem\(knowledgeRootKey\)/);
});

test('first launch follows the system language while saved locale still wins', () => {
  assert.match(app, /navigator\.language\.toLowerCase\(\)\.startsWith\('zh'\)/);
  assert.match(
    app,
    /useStoredState<Locale>\(storageKey\('locale'\), systemLocale\(\)\)/,
  );
});
