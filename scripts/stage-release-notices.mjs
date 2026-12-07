import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const target = process.argv[2];
if (!['aarch64-apple-darwin', 'x86_64-apple-darwin', 'x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc'].includes(target)) {
 throw new Error('Specify the supported Rust target being packaged.');
}
const output = 'src-tauri/third-party';
mkdirSync(output, {recursive:true});
const cargo = JSON.parse(execFileSync('cargo', [
 'metadata', '--locked', '--format-version', '1', '--filter-platform', target,
 '--manifest-path', 'src-tauri/Cargo.toml',
], {encoding:'utf8',maxBuffer:32*1024*1024,windowsHide:true}));
const reachable = new Set(cargo.resolve.nodes.map(node=>node.id));
const dependencies = [
 ...cargo.packages.filter(pkg=>pkg.source && reachable.has(pkg.id)).map(pkg=>({
  ecosystem:'rust',name:pkg.name,version:pkg.version,license:pkg.license,homepage:pkg.repository,
  dir:dirname(pkg.manifest_path),licenseFile:pkg.license_file,
 })),
 ...Object.entries(JSON.parse(readFileSync('package-lock.json','utf8')).packages)
  .filter(([dir,pkg])=>dir.startsWith('node_modules/') && !pkg.dev && existsSync(join(dir,'package.json')))
  .map(([dir,pkg])=>({
   ecosystem:'npm',name:dir.split('node_modules/').at(-1),version:pkg.version,license:pkg.license,dir,
   homepage:JSON.parse(readFileSync(join(dir,'package.json'),'utf8')).homepage,
  })),
];
const legalName = /^(license|licence|copyright|notice|copying|unlicense|patents|authors|contributors)([_.-].*)?$/i;
const safeName = value => value.replaceAll(/[^a-z0-9._-]/gi,'_');
const index = ['# Third-party dependency licenses', '', 'Target: '+target, '',
 'Notices for the locked Rust and JavaScript dependencies resolved on this target. The OCR engine and data carry separate notices under ocr/.', ''];
for (const pkg of dependencies.sort((a,b)=>(a.ecosystem+a.name).localeCompare(b.ecosystem+b.name))) {
 const key = safeName([pkg.ecosystem,pkg.name,pkg.version].join('-'));
 const dest = join(output,key);
 const files = readdirSync(pkg.dir,{withFileTypes:true}).filter(file=>file.isFile()&&legalName.test(file.name)).map(file=>join(pkg.dir,file.name));
 if(pkg.licenseFile){
  const file=resolve(pkg.dir,pkg.licenseFile);
  if(existsSync(file) && !files.some(name=>resolve(name)===file))files.push(file);
 }
 const copies=[];
 if(files.length){
  mkdirSync(dest,{recursive:true});
  for(const file of files){
   const name = file.split(/[\\/]/).at(-1);
   copyFileSync(file,join(dest,name)); copies.push(name);
  }
 }
 index.push('- '+pkg.name+' '+pkg.version+' ('+(pkg.license||'see upstream notice')+')'+
  (pkg.homepage?' · '+pkg.homepage:'')+(copies.length?' · '+key+'/'+copies.join(', '):''));
}
writeFileSync(join(output,'INDEX.md'),index.join('\n')+'\n');
