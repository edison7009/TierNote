import assert from 'node:assert/strict';
import test from 'node:test';
import {
  DEFAULT_MY_INFO_RETRIEVAL,
  MY_INFO_SECTION_IDS,
  enabledMyInfoSections,
  normalizeMyInfoRetrieval,
  parseMyInfoRetrieval,
} from '../src/myInfoRetrieval.ts';

test('all six My Info sections are enabled by default', () => {
  assert.deepEqual(MY_INFO_SECTION_IDS, [
    'directory',
    'supplements',
    'exercise',
    'experience',
    'lessons',
    'sleep',
  ]);
  assert.deepEqual(enabledMyInfoSections(DEFAULT_MY_INFO_RETRIEVAL), MY_INFO_SECTION_IDS);
});

test('persisted values only disable explicit false section values', () => {
  const state = normalizeMyInfoRetrieval({ exercise: false, lessons: 0, unknown: false });

  assert.equal(state.exercise, false);
  assert.equal(state.lessons, true);
  assert.equal(state.supplements, true);
  assert.deepEqual(enabledMyInfoSections(state), [
    'directory',
    'supplements',
    'experience',
    'lessons',
    'sleep',
  ]);
});

test('malformed persisted values restore all six defaults', () => {
  assert.deepEqual(normalizeMyInfoRetrieval(null), DEFAULT_MY_INFO_RETRIEVAL);
  assert.deepEqual(normalizeMyInfoRetrieval(['exercise']), DEFAULT_MY_INFO_RETRIEVAL);
  assert.deepEqual(parseMyInfoRetrieval('{broken'), DEFAULT_MY_INFO_RETRIEVAL);
  assert.equal(parseMyInfoRetrieval('{"sleep":false}').sleep, false);
});

test('custom contexts default on, persist disabled switches, and exclude removed files', () => {
  const paths = ['plans/写作风格.md', 'plans/偏好.md'];
  assert.ok(enabledMyInfoSections(DEFAULT_MY_INFO_RETRIEVAL, paths).includes('custom:plans/写作风格.md'));
  const restored = parseMyInfoRetrieval(JSON.stringify({ 'custom:plans/写作风格.md': false }));
  assert.equal(restored['custom:plans/写作风格.md'], false);
  const enabled = enabledMyInfoSections(restored, paths);
  assert.ok(!enabled.includes('custom:plans/写作风格.md'));
  assert.ok(enabled.includes('custom:plans/偏好.md'));
  assert.deepEqual(enabledMyInfoSections(restored, []), MY_INFO_SECTION_IDS);
});

test('custom context IDs cannot escape the managed plans directory', () => {
  const paths = ['plans/../secret.md', 'plans/a/b.md', 'plans/a\\b.md', 'plans/C:secret.md', 'plans/a.txt'];
  assert.deepEqual(enabledMyInfoSections(DEFAULT_MY_INFO_RETRIEVAL, paths), MY_INFO_SECTION_IDS);
});
