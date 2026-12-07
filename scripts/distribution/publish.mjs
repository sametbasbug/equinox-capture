import { createPublicKey } from 'node:crypto';
import { lstat, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { assetKey, manifestKey, TARGETS, SHA, MAX_MANIFEST, MAX_PACKAGE, LIVE, installerKeys, packageNames,
  signedManifest, readManifest, fileFingerprint } from './protocol.mjs';
import { createStore, ORIGIN } from './store.mjs';
import { prune, BUDGET } from './retention.mjs';

const sha = process.env.GITHUB_SHA;
if (process.env.GITHUB_REF !== 'refs/heads/main' || process.env.GITHUB_REPOSITORY !== 'sametbasbug/equinox-capture' || !SHA.test(sha ?? ''))
  throw Error('Only the canonical Capture main workflow can publish.');
const root = process.argv[2];
if (!root || process.argv.length !== 3) throw Error('Specify the artifact directory.');
const key = await readFile(new URL('./public-key.pem', import.meta.url));
const privateKey = process.env.CAPTURE_MANIFEST_KEY;
if (!privateKey) throw Error('Missing private Capture release key.');
const signingPublicKey = createPublicKey(privateKey).export({ type: 'spki', format: 'der' });
if (!signingPublicKey.equals(createPublicKey(key).export({ type: 'spki', format: 'der' })))
  throw Error('Release private key does not match the pinned key.');

const version = JSON.parse(await readFile(new URL('../../src-tauri/tauri.conf.json', import.meta.url), 'utf8')).version;
const store = createStore();
const current = await store.get(LIVE, MAX_MANIFEST, true);
if (current) readManifest(current.body, key);
const names = packageNames(version);
const files = {};
const assets = {};
for (const target of TARGETS) {
  const platform = { 'darwin-arm64': 'release-macos-arm64', 'darwin-x64': 'release-macos-x64', 'win32-x64': 'release-windows-x64' }[target];
  const file = join(root, platform, names[target]);
  const stat = await lstat(file);
  if (!stat.isFile() || stat.isSymbolicLink() || stat.nlink !== 1) throw Error('Candidate is not a normal file.');
  files[target] = file;
  assets[target] = await fileFingerprint(file);
}
const storage = await prune(store, key);
const existing = new Set((await store.listSnapshots()).map(x => x.Key));
const projected = TARGETS.reduce((n, t) => n + (existing.has(assetKey(sha, t)) ? 0 : assets[t].bytes), storage.bytes) + MAX_MANIFEST;
if (projected > BUDGET) throw Error('Capture R2 1 GiB budget reached; run retention before publishing.');

const work = await mkdtemp(join(tmpdir(), 'capture-publish-'));
const cache = 'public, max-age=86400, immutable';
try {
  const body = signedManifest({ sha, version, assets }, privateKey, key);
  const manifest = join(work, 'capture.txt');
  await writeFile(manifest, body, { mode: 0o600 });
  for (const target of TARGETS) {
    await store.put(assetKey(sha, target), files[target], { immutable: true, cache, type: target === 'win32-x64' ? 'application/octet-stream' : 'application/zip' });
  }
  await store.put(manifestKey(sha), manifest, { immutable: true, cache, type: 'text/plain; charset=utf-8' });
  const jwk = createPublicKey(key).export({ format: 'jwk' });
  for (const object of installerKeys) {
    const basename = object.split('/').at(-1);
    const template = await readFile(new URL('./' + basename + '.in', import.meta.url), 'utf8');
    const script = template.replaceAll('@ORIGIN@', ORIGIN)
      .replace('@PUBLIC_PEM@', key.toString().trim())
      .replace('@RSA_MODULUS@', Buffer.from(jwk.n, 'base64url').toString('base64'))
      .replace('@RSA_EXPONENT@', Buffer.from(jwk.e, 'base64url').toString('base64'));
    const path = join(work, basename);
    await writeFile(path, script);
    const old = await store.get(object, MAX_PACKAGE, true);
    await store.put(object, path, { expected: old?.etag, cache: 'no-store', type: 'text/plain; charset=utf-8' });
  }
  // Last write is the atomic public switch. No current manifest is changed until all immutable
  // binaries were read back and verified. Same-repo publisher/retention workflows share a lock.
  await store.put(LIVE, manifest, { expected: current?.etag ?? null, cache: 'no-store', type: 'text/plain; charset=utf-8' });
  console.log('Capture ' + version + ' published from ' + sha);
} finally { await rm(work, { recursive: true, force: true }); }
