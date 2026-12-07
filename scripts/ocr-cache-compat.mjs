// Compatibility keys for native OCR binaries previously verified on main.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const entries = {
  "arm64-osx": [
    "266ab100fa9c41a129594d76089637b4db86d5662a6802c802a1b681fea65837",
    "capture-staged-ocr-macos-15-armhost-arm64-osx-1d5437c8ca5e73fba780b8ae9825808891e9e2aed015d36e18b9681602cc4d44-v1"
  ],
  "x64-osx": [
    "19b00433fc1fa1b117bd5cafb049ff30b6bf671c06bf079ffbca3f611798eb55",
    "capture-staged-ocr-macos-15-armhost-x64-osx-1d5437c8ca5e73fba780b8ae9825808891e9e2aed015d36e18b9681602cc4d44-v1"
  ],
  "x64-windows-static": [
    "902b3db0331914d1fb9bcc79d002ae26cd6ecb9de0cde95f17fedc526f4d4114",
    "capture-staged-ocr-win-x64-dbd9ceb720ebf65ca7d6be04198d277a4b973b9615404211c0db7e11fba34a37-v1"
  ],
  "arm64-windows-static": [
    "07811ef9cc6b41b918e2f5e98a2512708305d5ea758d7aa8ca3474956591bd14",
    "capture-staged-ocr-win-arm64-574c8a935d057cd724c89abf0461b74df8d198fff1fb50c8a60530ead6a792fa-v1"
  ]
};
const target = process.argv[2];
if (!Object.hasOwn(entries, target)) throw Error('Unsupported OCR architecture.');
const fingerprint = path => createHash('sha256').update(readFileSync(path, 'utf8').replaceAll('\r\n', '\n')).digest('hex');
const [expected, key] = entries[target];
if (fingerprint('vcpkg.json') === 'fc0183f59ebd55549241a241458f605ba7220d2fa9b76cdb0bd89c6a12160cf8' &&
    fingerprint('scripts/vcpkg-triplets/' + target + '.cmake') === expected) console.log(key);
