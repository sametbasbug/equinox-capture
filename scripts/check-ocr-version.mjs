// Verify that the staged native engine actually contains the selected releases.
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';

const manifest = JSON.parse(readFileSync(new URL('../vcpkg.json', import.meta.url), 'utf8'));
function versionOf(name) {
    const value = manifest.dependencies.find(entry => entry.name === name)?.['version>='];
    if (!/^[0-9]+\.[0-9]+\.[0-9]+(?:#[0-9]+)?$/.test(value ?? '')) throw Error(`Missing selected OCR version: ${name}`);
    return value.split('#')[0];
}
const engine = process.argv[2];
if (!engine || process.argv.length !== 3) throw Error('Usage: check-ocr-version.mjs <engine>');
const env = process.platform === 'win32'
    ? { SystemRoot: process.env.SystemRoot, Path: `${process.env.SystemRoot}\\System32;${process.env.SystemRoot}` }
    : { PATH: '/usr/bin:/bin' };
const result = spawnSync(engine, ['--version'], { encoding: 'utf8', env, windowsHide: true, timeout: 10_000 });
if (result.error) throw result.error;
const lines = (result.stdout + '\n' + result.stderr).trim().split(/\r?\n/);
console.log(lines.join('\n'));
const reports = lines[0]?.split(/\s+/) ?? [];
if (result.status !== 0 || reports[0] !== 'tesseract' || reports[1] !== versionOf('tesseract')
    || !lines.some(line => line.trim().split(/\s+/)[0] === `leptonica-${versionOf('leptonica')}`)) {
    throw Error('Bundled OCR versions do not match the selected vcpkg dependencies.');
}
