import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

// A release number change must not invalidate third-party object files.
const files = [['Cargo.lock', /(\[\[package\]\]\nname = "equinox-capture"\nversion = )"[^"]+"/g],
               ['Cargo.toml', /(\[package\]\nname = "equinox-capture"\nversion = )"[^"]+"/g]];
const digest = createHash('sha256');
for (const [file, appVersion] of files) {
  const content = readFileSync('src-tauri/' + file, 'utf8').replaceAll('\r\n', '\n');
  if ([...content.matchAll(appVersion)].length !== 1) throw new Error('Ambiguous app version in ' + file);
  digest.update(content.replace(appVersion, '$1"release"')).update('\0');
}
console.log(digest.digest('hex').slice(0, 24));
