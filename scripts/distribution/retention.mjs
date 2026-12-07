import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { assetKey, manifestKey, armManifestKey, isManifestKey, TARGETS, ARM_TARGET, MAX_MANIFEST, MAX_PACKAGE, LIVE, ARM_LIVE, readManifest } from './protocol.mjs';
import { createStore } from './store.mjs';

export const GRACE = 24 * 60 * 60 * 1000;
export const BUDGET = 1024 * 1024 * 1024;
const legacyKeys = sha => [manifestKey(sha), ...TARGETS.map(target => assetKey(sha, target))];
const armKeys = sha => [armManifestKey(sha), assetKey(sha, ARM_TARGET)];
const keysFor = sha => [...legacyKeys(sha), ...armKeys(sha)];
const contains = (group, keys) => !!group && keys.every(key => group.objects.has(key));

export function retentionPlan(objects, { live, arm = null, now = Date.now() }) {
  if (!Array.isArray(objects) || objects.length > 5000 || !Number.isFinite(now)) throw Error('Unbounded inventory.');
  const groups = new Map(), seen = new Set();
  for (const item of objects) {
    const sha = /^snapshots\/([a-f0-9]{40})\//u.exec(item.Key)?.[1];
    const time = Date.parse(item.LastModified);
    if (!sha || !keysFor(sha).includes(item.Key) || seen.has(item.Key) || !Number.isFinite(time) ||
        time > now + 300_000 || !Number.isSafeInteger(item.Size) || item.Size < 1 ||
        item.Size > (isManifestKey(item.Key) ? MAX_MANIFEST : MAX_PACKAGE))
      throw Error('Unknown or invalid R2 object; refusing to prune.');
    seen.add(item.Key);
    const group = groups.get(sha) ?? { sha, objects: new Map(), time: 0 };
    group.objects.set(item.Key, item.Size);
    group.time = Math.max(time, group.time);
    groups.set(sha, group);
  }
  for (const [current, targets, keys] of [[live, TARGETS, legacyKeys], [arm, [ARM_TARGET], armKeys]]) {
    if (!current) continue;
    const active = groups.get(current.sha);
    if (!contains(active, keys(current.sha)) ||
        !targets.every(t => active.objects.get(assetKey(current.sha, t)) === current.assets[t].bytes))
      throw Error('Current signed Capture release is incomplete; refusing to prune.');
  }
  const order = [...groups.values()].sort((a, b) => b.time - a.time || a.sha.localeCompare(b.sha));
  const activeShas = new Set([live?.sha, arm?.sha]);
  const inactive = order.filter(g => !activeShas.has(g.sha));
  const backups = [
    ...inactive.filter(g => contains(g, legacyKeys(g.sha))).slice(0, 2),
    ...inactive.filter(g => contains(g, armKeys(g.sha))).slice(0, 2),
  ];
  const protectedShas = new Set([...activeShas, ...backups.map(g => g.sha)]);
  const remove = order.filter(g => !protectedShas.has(g.sha) && now - g.time >= GRACE)
    .flatMap(g => [...g.objects.keys()]);
  const bytes = objects.reduce((n, x) => n + x.Size, 0);
  return { remove, bytes, keptBytes: bytes - objects.filter(x => remove.includes(x.Key)).reduce((n, x) => n + x.Size, 0) };
}

export async function prune(store, publicKey, { apply = false, now = Date.now() } = {}) {
  const [current, armCurrent] = await Promise.all([LIVE, ARM_LIVE].map(key => store.get(key, MAX_MANIFEST, true)));
  // Before first publication there can be abandoned uploads but no live objects. A genuine 404
  // is different from inaccessible or invalid metadata, which always fails closed.
  const live = current ? readManifest(current.body, publicKey) : null;
  const arm = armCurrent ? readManifest(armCurrent.body, publicKey, 'arm64') : null;
  const plan = retentionPlan(await store.listSnapshots(), { live, arm, now });
  if (!apply || plan.remove.length === 0) return plan;
  const [after, armAfter] = await Promise.all([LIVE, ARM_LIVE].map(key => store.get(key, MAX_MANIFEST, true)));
  if (current?.etag !== after?.etag || current?.hash !== after?.hash ||
      armCurrent?.etag !== armAfter?.etag || armCurrent?.hash !== armAfter?.hash)
    throw Error('Release changed since inventory; retry on the next run.');
  for (const key of plan.remove) await store.delete(key);
  return plan;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const arg = process.argv.slice(2);
  if (arg.length > 1 || (arg.length === 1 && arg[0] !== '--apply')) throw Error('Use [--apply] after reviewing the dry run.');
  const key = await readFile(new URL('./public-key.pem', import.meta.url));
  const plan = await prune(createStore(), key, { apply: arg[0] === '--apply' });
  console.log(JSON.stringify({ ...plan, mode: arg.length ? 'applied' : 'dry-run' }, null, 2));
}
