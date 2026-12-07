import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash, createPublicKey, generateKeyPairSync } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { assetKey, manifestKey, armManifestKey, signedManifest, readManifest, TARGETS, ARM_TARGET, ARM_LIVE, MAX_PACKAGE } from './protocol.mjs';
import { GRACE, retentionPlan, prune } from './retention.mjs';

const pair = generateKeyPairSync('rsa', { modulusLength: 3072, publicKeyEncoding: { format:'pem', type:'spki' },
  privateKeyEncoding: { format:'pem', type:'pkcs8' } });
const fake = (hex = 'a', fp = { bytes: 10, hash: 'd'.repeat(64) }) => ({
  sha: hex.repeat(40), version: '0.1.0', assets: Object.fromEntries(TARGETS.map(t => [t, { ...fp }])),
});
const make = snapshot => signedManifest(snapshot, pair.privateKey, pair.publicKey);
const now = Date.parse('2026-12-07T00:00:00Z');
const key = (name, bytes, stamp) => ({ Key:name, Size:bytes, LastModified:new Date(stamp).toISOString() });
const group = (hex, age) => [key(manifestKey(fake(hex).sha),800,now-age),
  ...TARGETS.map(t => key(assetKey(fake(hex).sha,t),10,now-age))];

test('manifest round trip and verification rejects wrong key, tampering, oversize, wrong targets', () => {
  const original = make(fake());
  assert.deepEqual(readManifest(original,pair.publicKey),fake());
  const tampered = Buffer.from(original);
  tampered[0] = tampered[0] === 0x41 ? 0x42 : 0x41;
  assert.throws(() => readManifest(tampered,pair.publicKey));
  assert.throws(() => readManifest(original, readFileSync(new URL('./public-key.pem',import.meta.url))));
  assert.throws(() => readManifest(Buffer.concat([original,Buffer.from('\n')]),pair.publicKey));
  assert.throws(() => make(fake('a',{bytes:MAX_PACKAGE+1,hash:'b'.repeat(64)})));
  const wrong = fake();
  delete wrong.assets['win32-x64'];
  wrong.assets['win32-arm64'] = {bytes:10,hash:'b'.repeat(64)};
  assert.throws(() => make(wrong));
});

test('separate ARM64 selector preserves the exact legacy manifest contract', () => {
  const arm={sha:fake().sha,version:'0.2.1',assets:{[ARM_TARGET]:{bytes:10,hash:'d'.repeat(64)}}};
  const wire=signedManifest(arm,pair.privateKey,pair.publicKey,'arm64');
  assert.deepEqual(readManifest(wire,pair.publicKey,'arm64'),arm);
  assert.throws(()=>readManifest(wire,pair.publicKey),/manifest/i);
  assert.throws(()=>readManifest(make(fake()),pair.publicKey,'arm64'),/manifest/i);
});

test('native updater pins the same RSA public key as the standalone installer', () => {
  const pem = readFileSync(new URL('./public-key.pem',import.meta.url));
  const der = readFileSync(new URL('./public-key-rsa.der',import.meta.url));
  assert.deepEqual(der,createPublicKey(pem).export({type:'pkcs1',format:'der'}));
});

test('retention preserves live, two backups and in-flight packages, cleans only expired recognized objects', () => {
  const old = group('d',GRACE*3);
  const live = group('a',GRACE*8);
  const recent = group('b',GRACE*2).concat(group('c',GRACE*2+1));
  const oldPartial = group('e',GRACE*2)[1], pending = group('f',GRACE/2)[1];
  const plan=retentionPlan([...old,...live,...recent,oldPartial,pending],{live:fake(),now});
  assert.deepEqual(new Set(plan.remove),new Set([...old.map(x=>x.Key),oldPartial.Key]));
  assert.equal(plan.bytes-plan.keptBytes,840);
});

test('retention protects the last two ARM backups and both live pointers during a split publish', () => {
  const armGroup=(hex,age)=>[key(armManifestKey(fake(hex).sha),700,now-age),
    key(assetKey(fake(hex).sha,ARM_TARGET),10,now-age)];
  const arm={sha:fake('a').sha,version:'0.2.1',assets:{[ARM_TARGET]:{bytes:10,hash:'d'.repeat(64)}}};
  const old=armGroup('f',GRACE*4);
  const objects=[...group('b',4*GRACE),...armGroup('a',4*GRACE),...armGroup('c',2*GRACE),...armGroup('d',3*GRACE),...old];
  const plan=retentionPlan(objects,{live:fake('b'),arm,now});
  assert.deepEqual(plan.remove,old.map(x=>x.Key));
  assert.throws(()=>retentionPlan(objects.filter(x=>x.Key!==armManifestKey(arm.sha)),{live:fake('b'),arm,now}),/incomplete/i);
});

test('retention refuses unfamiliar inventory, incomplete live and pointer changes', async () => {
  assert.throws(() => retentionPlan([key('snapshots/trash',1,now)],{now}),/unknown/i);
  assert.throws(() => retentionPlan(group('a',GRACE).slice(1),{live:fake(),now}),/incomplete/i);
  let n=0;
  const store = {
    get: async key => key===ARM_LIVE?null:({body:make(fake()),etag:'etag'+n++}),
    listSnapshots: async () => ['a','b','c','d'].flatMap(s=>group(s,GRACE*2)),
    delete: async () => assert.fail('Should not delete after live manifest changed.'),
  };
  await assert.rejects(prune(store,pair.publicKey,{apply:true,now}),/changed/i);
  const bad = { ...store,get:async()=>({body:Buffer.alloc(600),etag:'bad'}) };
  await assert.rejects(prune(bad,pair.publicKey,{apply:true,now}),/manifest/i);
});

test('dry run never deletes; an orphaned partial snapshot expires', async () => {
  const item = group('a',GRACE*2)[1];
  const deleted = [];
  const store = {get:async()=>null,listSnapshots:async()=>[item],delete:async key=>deleted.push(key)};
  assert.deepEqual((await prune(store,pair.publicKey,{now})).remove,[item.Key]);
  assert.deepEqual(deleted,[]);
  await prune(store,pair.publicKey,{apply:true,now});
  assert.deepEqual(deleted,[item.Key]);
});

function run(command,args,options={}) {
  const r = spawnSync(command,args,{encoding:'utf8',...options});
  if (r.error) throw r.error;
  return r;
}
function good(r) { assert.equal(r.status,0,r.stderr+'\n'+r.stdout); }

test('native bootstrap trusts correct package and refuses a tampered one', {skip:!['darwin','win32'].includes(process.platform)}, () => {
  const dir = mkdtempSync(join(tmpdir(),'capture-bootstrap-test-'));
  try {
    const isMac=process.platform==='darwin', bytes=Buffer.from('fixture bytes');
    const fixture=join(dir,'package');
    if (isMac) {
      const app=join(dir,'Equinox Capture.app','Contents');
      mkdirSync(join(app,'MacOS'),{recursive:true});
      writeFileSync(join(app,'Info.plist'),'<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>dev.sametbasbug.equinox-capture</string><key>CFBundleExecutable</key><string>equinox-capture</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>');
      // Use a system Mach-O as a local fixture. It is never launched or shipped.
      good(run('/bin/cp',['/usr/bin/true',join(app,'MacOS','equinox-capture')]));
      good(run('/usr/bin/codesign',['--force','--sign','-',join(dir,'Equinox Capture.app')]));
      good(run('/usr/bin/ditto',['-c','-k','--keepParent',join(dir,'Equinox Capture.app'),fixture]));
    } else writeFileSync(fixture,bytes);
    const buf=readFileSync(fixture);
    const manifest=join(dir,'manifest');
    const fp={bytes:buf.length,hash:createHash('sha256').update(buf).digest('hex')};
    const arm=process.platform==='win32' && (process.arch==='arm64'||process.env.RUNNER_ARCH==='ARM64');
    writeFileSync(manifest,arm?signedManifest({sha:fake().sha,version:'0.1.0',assets:{[ARM_TARGET]:fp}},pair.privateKey,pair.publicKey,'arm64'):make(fake('a',fp)));
    const name=isMac?'install-equinox-capture.sh':'install-equinox-capture.ps1';
    let script=readFileSync(new URL('./'+name+'.in',import.meta.url),'utf8');
    const env={...process.env,CAPTURE_TEST_MANIFEST:manifest,CAPTURE_TEST_FIXTURE:fixture};
    if (isMac) {
      script=script.replace('@PUBLIC_PEM@',pair.publicKey.trim());
      script=script.replace('fetch() {','fetch() {\n  if [ "$1" = latest/capture.txt ]; then /bin/cp "$CAPTURE_TEST_MANIFEST" "$2"; else /bin/cp "$CAPTURE_TEST_FIXTURE" "$2"; fi\n  return 0');
    } else {
      const pemBody=pair.publicKey;
      const {n,e}=createPublicKey(pemBody).export({format:"jwk"});
      script=script.replace('@RSA_MODULUS@',Buffer.from(n,'base64url').toString('base64')).replace('@RSA_EXPONENT@',Buffer.from(e,'base64url').toString('base64'));
      const sentinel='    $request = [Net.HttpWebRequest]::Create';
      assert.ok(script.includes(sentinel));
      script=script.replace(sentinel,'    if ($Object -like "latest/*") { [IO.File]::Copy($env:CAPTURE_TEST_MANIFEST,$Path) } else { [IO.File]::Copy($env:CAPTURE_TEST_FIXTURE,$Path) }; return\n'+sentinel);
    }
    const path=join(dir,name);
    writeFileSync(path,script);
    const invoke=()=>isMac?run('/bin/bash',[path,'--verify-only'],{env}):
      run('powershell.exe',['-NoProfile','-Command','& ([scriptblock]::Create([IO.File]::ReadAllText($env:CAPTURE_TEST_SCRIPT))) -VerifyOnly'],{env:{...env,CAPTURE_TEST_SCRIPT:path}});
    const ok=invoke();
    good(ok);
    assert.match(ok.stdout,/No app was installed/);
    const damaged=Buffer.from(buf); damaged[0]^=1; writeFileSync(fixture,damaged);
    const fail=invoke();
    assert.notEqual(fail.status,0);
    assert.match(fail.stderr,/SHA-256/);
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
