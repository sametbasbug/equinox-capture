import { createHash, createPublicKey, sign, verify } from 'node:crypto';
import { createReadStream } from 'node:fs';

export const TARGETS = Object.freeze(['darwin-arm64', 'darwin-x64', 'win32-x64']);
export const ARM_TARGET = 'win32-arm64';
export const RELEASE_TARGETS = Object.freeze([...TARGETS, ARM_TARGET]);
export const SHA = /^[a-f0-9]{40}$/u;
export const HASH = /^[a-f0-9]{64}$/u;
export const VERSION = /^\d{1,5}\.\d{1,5}\.\d{1,5}$/u;
export const MAX_PACKAGE = 256 * 1024 * 1024;
export const MAX_MANIFEST = 4096;
export const LIVE = 'latest/capture.txt';
export const ARM_LIVE = 'latest/capture-arm64.txt';
export const ZIP_LIVE = 'latest/capture-zip.txt';
export const installerKeys = Object.freeze(['install/install-equinox-capture.sh', 'install/install-equinox-capture.ps1']);
export const manifestKey = sha => 'snapshots/' + sha + '/capture.txt';
export const armManifestKey = sha => 'snapshots/' + sha + '/capture-arm64.txt';
export const assetKey = (sha, target) => 'snapshots/' + sha + '/capture-' + target + (target.startsWith('win32-') ? '.exe' : '.zip');
export const zipManifestKey = sha => 'snapshots/' + sha + '/capture-zip.txt';
export const zipAssetKey = (sha, target) => 'snapshots/' + sha + '/capture-' + target + '.zip';
export const isManifestKey = key => key.endsWith('/capture.txt') || key.endsWith('/capture-arm64.txt') || key.endsWith('/capture-zip.txt');
const channelShape = channel => {
  if (channel === 'standard') return ['equinox-capture-v1', TARGETS];
  if (channel === 'arm64') return ['equinox-capture-arm64-v1', [ARM_TARGET]];
  if (channel === 'zip') return ['equinox-capture-zip-v2', RELEASE_TARGETS];
  throw Error('Unknown Capture channel.');
};
const boundedSize = n => Number.isSafeInteger(n) && n > 0 && n <= MAX_PACKAGE;
const b64 = /^[A-Za-z0-9+/]+={0,2}$/u;

export function packageNames(version) {
  if (!VERSION.test(version)) throw Error('Invalid version.');
  const stem = 'equinox-capture-' + version;
  return {
    'darwin-arm64': stem + '-macos-arm64.zip',
    'darwin-x64': stem + '-macos-x64.zip',
    'win32-x64': stem + '-windows-x64.zip',
    [ARM_TARGET]: stem + '-windows-arm64.zip',
  };
}

function serialize({ sha, version, assets }, channel) {
  const [protocol, targets] = channelShape(channel);
  if (!SHA.test(sha) || !VERSION.test(version) || Object.keys(assets).length !== targets.length)
    throw Error('Invalid Capture snapshot identity.');
  return Buffer.from([
    protocol + ' ' + sha + ' ' + version,
    ...targets.map(target => {
      const asset = assets[target];
      if (!asset || !HASH.test(asset.hash) || !boundedSize(asset.bytes)) throw Error('Invalid asset for ' + target);
      return target + ' ' + asset.bytes + ' ' + asset.hash;
    }),
    '',
  ].join('\n'), 'ascii');
}

export function signedManifest(snapshot, privateKey, publicKey, channel = 'standard') {
  const data = serialize(snapshot, channel);
  const signature = sign('sha256', data, privateKey);
  const body = Buffer.from(data.toString('base64') + '.' + signature.toString('base64') + '\n', 'ascii');
  readManifest(body, publicKey, channel);
  return body;
}

export function readManifest(body, publicKey, channel = 'standard') {
  const [expectedProtocol, targets] = channelShape(channel);
  if (!Buffer.isBuffer(body) || body.length < 500 || body.length > MAX_MANIFEST) throw Error('Invalid manifest size.');
  const match = /^([A-Za-z0-9+/=]+)\.([A-Za-z0-9+/=]+)\n$/u.exec(body.toString('latin1'));
  if (!match || match[0].length !== body.length || !match.slice(1).every(x => b64.test(x)))
    throw Error('Invalid manifest envelope.');
  const data = Buffer.from(match[1], 'base64');
  const signature = Buffer.from(match[2], 'base64');
  const key = createPublicKey(publicKey);
  if (key.asymmetricKeyType !== 'rsa' || key.asymmetricKeyDetails.modulusLength !== 3072 ||
      signature.length !== 384 || data.toString('base64') !== match[1] ||
      signature.toString('base64') !== match[2] || !verify('sha256', data, key, signature))
    throw Error('Untrusted Capture manifest.');
  const [identity, ...entries] = data.toString('ascii').split('\n');
  const [protocol, sha, version] = identity.split(' ');
  if (protocol !== expectedProtocol || entries.length !== targets.length + 1) throw Error('Invalid signed manifest.');

  const assets = Object.fromEntries(entries.slice(0, targets.length).map(entry => {
    const [target, bytes, hash] = entry.split(' ');
    return [target, { bytes: Number(bytes), hash }];
  }));
  const snapshot = { sha, version, assets };
  if (!serialize(snapshot, channel).equals(data)) throw Error('Noncanonical signed manifest.');
  return snapshot;
}

export async function fileFingerprint(path, cap = MAX_PACKAGE) {
  const sha = createHash('sha256');
  let bytes = 0;
  for await (const chunk of createReadStream(path)) {
    bytes += chunk.length;
    if (bytes > cap) throw Error('Package exceeds size limit.');
    sha.update(chunk);
  }
  if (bytes === 0) throw Error('Empty object.');
  return { bytes, hash: sha.digest('hex') };
}
