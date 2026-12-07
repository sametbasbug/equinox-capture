// Run only on a disposable GitHub runner in dependency-preparation mode.
// Remove platform resource bundling from this temporary checkout, never a release package.
import { readFileSync, writeFileSync } from 'node:fs';
if (process.env.GITHUB_ACTIONS !== 'true') throw Error('Run dependency preparation in a disposable Actions checkout.');
const file = 'src-tauri/tauri.conf.json';
const settings = JSON.parse(readFileSync(file, 'utf8'));
settings.bundle.resources = [];
writeFileSync(file, JSON.stringify(settings));
writeFileSync('src-tauri/src/main.rs', 'fn main() {}\n');
