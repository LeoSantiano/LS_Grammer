import assert from 'node:assert/strict';
import { test } from 'node:test';
import { checkWindowsUpdate, newerWindowsRelease, windowsReleasePage } from '../src/lib/updates.ts';

const release = {
  tag_name: 'v0.10.0',
  draft: false,
  prerelease: false,
  assets: [{ name: 'Writiq_0.10.0_x64-setup.exe', state: 'uploaded' }],
};

test('offers only a newer stable version with a finished Windows installer', () => {
  assert.equal(newerWindowsRelease('0.9.9', release), '0.10.0');
  assert.equal(newerWindowsRelease('0.10.0', release), null);
  assert.equal(newerWindowsRelease('0.10.1', release), null);
  assert.equal(newerWindowsRelease('0.9.9', { ...release, draft: true }), null);
  assert.equal(newerWindowsRelease('0.9.9', { ...release, prerelease: true }), null);
  assert.equal(newerWindowsRelease('0.9.9', { ...release, tag_name: 'v0.10.0-rc.1' }), null);
  assert.equal(newerWindowsRelease('0.9.9', { ...release, assets: [{ name: 'writiq-android-0.10.0.apk', state: 'uploaded' }] }), null);
  assert.equal(newerWindowsRelease('0.9.9', { ...release, assets: [{ ...release.assets[0], state: 'new' }] }), null);
});

test('checks the public release feed and links to the project release page', async ({ mock }) => {
  const fetch = mock.method(globalThis, 'fetch', async () => Response.json(release));
  assert.equal(await checkWindowsUpdate('0.9.9'), '0.10.0');
  const [url, options] = fetch.mock.calls[0].arguments;
  assert.equal(url, 'https://api.github.com/repos/LeoSantiano/LS_Grammer/releases/latest');
  assert.equal(options.credentials, 'omit');
  assert.equal(windowsReleasePage('0.10.0'), 'https://github.com/LeoSantiano/LS_Grammer/releases/tag/v0.10.0');
});

test('distinguishes a missing stable release from a failed check', async ({ mock }) => {
  const fetch = mock.method(globalThis, 'fetch', async () => new Response(null, { status: 404 }));
  assert.equal(await checkWindowsUpdate('0.9.9'), null);
  fetch.mock.mockImplementation(async () => new Response(null, { status: 503 }));
  await assert.rejects(checkWindowsUpdate('0.9.9'), /503/);
});
