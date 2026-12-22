import test from 'node:test';
import assert from 'node:assert/strict';
import { buildReleasePlan, filterRustModules, RUST_MODULES } from './releaseHelpers';

test('buildReleasePlan handles arbitrary version tags and sanitizes filenames', () => {
  const semver = buildReleasePlan('v2.4.0');
  assert.equal(semver.rawTag, 'v2.4.0');
  assert.equal(semver.displayVersion, '2.4.0');
  assert.equal(semver.appImageFilename, 'arXivLab-2.4.0-x86_64.AppImage');
  assert.equal(semver.isStrictSemver, true);

  const custom = buildReleasePlan('2026.12/phys-rc1', true);
  assert.equal(custom.rawTag, '2026.12/phys-rc1');
  assert.equal(custom.appImageFilename, 'arXivLab-2026.12-phys-rc1-x86_64.AppImage');
  assert.equal(custom.isStrictSemver, false);
  assert.ok(custom.dispatchCommand.includes('-f prerelease=true'));
});

test('filterRustModules matches crate names and descriptions', () => {
  const pdf = filterRustModules(RUST_MODULES, 'hayro');
  assert.equal(pdf.length, 1);
  assert.equal(pdf[0].id, 'pdf');

  const all = filterRustModules(RUST_MODULES, '');
  assert.equal(all.length, RUST_MODULES.length);
});
