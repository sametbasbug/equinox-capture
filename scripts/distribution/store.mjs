import { execFile } from 'node:child_process';
import { mkdtemp, rm, readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { fileFingerprint, LIVE, MAX_MANIFEST, MAX_PACKAGE } from './protocol.mjs';

export const BUCKET = 'equinox-capture-main';
export const ORIGIN = 'https://capture.sametbasbug.dev';
const run = promisify(execFile);
const etag = /^"[0-9a-f]{32}(?:-[1-9]\d*)?"$/u;
const RETRY_CONDITION = /PreconditionFailed|status code: 412|\(412\)|ConditionalRequestConflict/u;
const notFound = /NoSuchKey|Not Found: \(404\)|\(404\)/u;
const details = error => String(error.stderr ?? error.message);

export function createStore(account = process.env.CAPTURE_R2_ACCOUNT) {
  if (!/^[a-f0-9]{32}$/u.test(account ?? '')) throw Error('Missing valid Capture R2 account ID.');
  if (!process.env.AWS_ACCESS_KEY_ID || !process.env.AWS_SECRET_ACCESS_KEY) throw Error('Missing bucket-scoped Capture credentials.');
  const cli = async (command, args) => {
    const output = await run('aws', ['s3api', command, '--bucket', BUCKET, ...args, '--endpoint-url',
      'https://' + account + '.r2.cloudflarestorage.com', '--region', 'auto', '--output', 'json', '--no-cli-pager'], {
      timeout: 180_000, maxBuffer: 8 * 1024 * 1024, env: { PATH: process.env.PATH, HOME: process.env.HOME, AWS_ACCESS_KEY_ID: process.env.AWS_ACCESS_KEY_ID,
        AWS_SECRET_ACCESS_KEY: process.env.AWS_SECRET_ACCESS_KEY, AWS_EC2_METADATA_DISABLED: 'true',
        AWS_RETRY_MODE: 'standard', AWS_MAX_ATTEMPTS: '4', AWS_PAGER: '' },
    });
    return output.stdout ? JSON.parse(output.stdout) : {};
  };
  return {
    async get(key, cap = MAX_PACKAGE, missingOK = false) {
      const dir = await mkdtemp(join(tmpdir(), 'capture-r2-'));
      const path = join(dir, 'object');
      try {
        let head;
        try { head = await cli('head-object', ['--key', key]); }
        catch (e) { if (missingOK && notFound.test(details(e))) return null; throw e; }
        if (!etag.test(head.ETag) || !Number.isSafeInteger(head.ContentLength) || head.ContentLength < 1 || head.ContentLength > cap)
          throw Error('Invalid R2 object size or identity: ' + key);
        await cli('get-object', ['--key', key, '--if-match', head.ETag, path]);
        const fp = await fileFingerprint(path, cap);
        if (fp.bytes !== head.ContentLength || fp.hash !== head.Metadata?.sha256)
          throw Error('R2 body/metadata verification failed: ' + key);
        return { ...fp, etag: head.ETag, ...(cap === MAX_MANIFEST ? { body: await readFile(path) } : {}) };
      } finally { await rm(dir, { recursive: true, force: true }); }
    },
    async put(key, path, { type, cache, expected, immutable = false }) {
      if (expected !== null && expected !== undefined && !etag.test(expected)) throw Error('Invalid prior ETag.');
      const fp = await fileFingerprint(path);
      try {
        await cli('put-object', ['--key', key, '--body', path, '--content-type', type, '--cache-control', cache,
          '--metadata', 'sha256=' + fp.hash, ...(expected ? ['--if-match', expected] : ['--if-none-match', '*'])]);
      } catch (e) { if (!immutable || !RETRY_CONDITION.test(details(e))) throw e; }
      const remote = await this.get(key, key === LIVE || key.endsWith('/capture.txt') ? MAX_MANIFEST : MAX_PACKAGE);
      if (remote.bytes !== fp.bytes || remote.hash !== fp.hash) throw Error('Existing object mismatch: ' + key);
      return remote;
    },
    async listSnapshots() {
      const result = [], cursors = new Set();
      let cursor;
      for (let i = 0; i < 20; i++) {
        const r = await cli('list-objects-v2', ['--prefix', 'snapshots/', '--no-paginate', '--max-keys', '1000',
          ...(cursor ? ['--continuation-token', cursor] : [])]);
        if (!Array.isArray(r.Contents ?? []) || typeof r.IsTruncated !== 'boolean') throw Error('Invalid inventory.');
        result.push(...(r.Contents ?? []));
        if (result.length > 5000) throw Error('Inventory exceeds safe bound.');
        if (!r.IsTruncated) return result;
        cursor = r.NextContinuationToken;
        if (!cursor || cursors.has(cursor)) throw Error('Invalid inventory pagination.');
        cursors.add(cursor);
      }
      throw Error('Inventory pagination exceeded.');
    },
    async delete(key) {
      await cli('delete-object', ['--key', key]);
    },
  };
}
