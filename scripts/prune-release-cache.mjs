import { existsSync, readdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';

const target = process.argv[2];
if (process.argv.length !== 3 || !/^(aarch64|x86_64)-(apple-darwin|pc-windows-msvc)$/.test(target ?? '')) {
  throw new Error('Pass one supported Rust release target.');
}

// Cache registry dependencies and their fingerprints, not the app crate, bundles,
// resource staging, binaries, or installers. A new source checkout always relinks.
const root = 'src-tauri/target';
for (const profile of [join(root, 'release'), join(root, target, 'release')]) {
  for (const sub of ['.fingerprint', 'build', 'deps']) {
    const dir = join(profile, sub);
    if (!existsSync(dir)) continue;
    for (const name of readdirSync(dir)) {
      if (/^(?:lib)?equinox[-_]capture(?:[-.]|$)/.test(name)) rmSync(join(dir, name), { recursive: true, force: true });
    }
  }
}
