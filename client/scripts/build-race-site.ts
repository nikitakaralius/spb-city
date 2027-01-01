// Offline packaging only. Read the local v6 site's identity, never fetch or publish.
import { build } from 'esbuild';
import { gzipSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { mkdirSync, existsSync, cpSync, readFileSync, writeFileSync } from 'node:fs';
import { openRoads } from '../race/road-index.ts';
import assert from 'node:assert/strict';

const [checkout, output] = process.argv.slice(2);
if (!checkout || !output || existsSync(output)) throw Error('Provide the existing Site checkout and a fresh output directory');
const root = fileURLToPath(new URL('../',import.meta.url));
const dir = resolve(output);
const site = join(root,'race/sites');
const dist = join(dir,'dist');
const version = JSON.parse(readFileSync(join(checkout,'.openai/hosting.json'),'utf8'));
assert(version.project_id && version.d1==='DB' && !version.static);
const read = (f:string)=>readFileSync(join(root,'dist',f));
const script = `<script>globalThis.__spbRaceHosted=true;(()=>{const u=new URL(location.href);if(!u.searchParams.has('race')&&!u.searchParams.has('server'))u.searchParams.set('race','SOLO');u.searchParams.set('server','');history.replaceState(null,'',u.href)})();</script>`;
const home=read('index.html').toString('utf8').replace('</head>',script+'</head>');
for (const [,file] of home.matchAll(/((?:app|spb)-[a-f0-9]{10}\.bin)/g)) {
  const digest = createHash('sha256').update(read(file)).digest('hex');
  assert(home.includes(digest) && file.includes(digest.slice(0,10)));
}
const goals=JSON.parse(read('practice.json').toString('utf8'));
const roads=read('race-roads.bin');
const index=openRoads(roads.buffer.slice(roads.byteOffset,roads.byteOffset+roads.length));
assert(goals.length>1 && index.segments>0 && WebAssembly.validate(read('race.wasm')));
for(const p of goals){
  assert(index.surface(p.x,p.y,.15));
  for (const q of p.grid ?? []) assert(index.surface(q.x,q.y,q.height));
}
mkdirSync(join(dist,'server'),{recursive:true});
mkdirSync(join(dist,'.openai'));
cpSync(join(checkout,'.openai/hosting.json'),join(dir,'.openai/hosting.json'));
cpSync(join(dir,'.openai/hosting.json'),join(dist,'.openai/hosting.json'));
cpSync(join(site,'drizzle'),join(dist,'drizzle'),{recursive:true});
cpSync(join(root,'dist'),join(dist,'client'),{recursive:true});
writeFileSync(join(dist,'client/index.html'),home);
writeFileSync(join(dist,'server/race.wasm'),read('race.wasm'));
const banner = {js:`const home=${JSON.stringify(home)},goals=${JSON.stringify(goals)},compressedRoads=${JSON.stringify(gzipSync(roads).toString('base64'))};`};
await build({entryPoints:[join(site,'worker.ts')],outfile:join(dist,'server/index.js'),bundle:true,
  banner,platform:'neutral',format:'esm',target:'es2022',external:['./race.wasm']});
console.log('Verified',goals.length,'destinations and',index.segments,'road segments');
