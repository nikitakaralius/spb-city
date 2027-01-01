import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';

import { cargoEnv } from './cargo.ts';

const cwd = fileURLToPath(new URL('../../server/',import.meta.url));
process.env.CARGO_TARGET_DIR = resolve(cwd,process.env.CARGO_TARGET_DIR || 'target');
const build = spawnSync('cargo',['build','-p','race-core','--locked','--target','wasm32-unknown-unknown','--profile','wasm'],{cwd,env:cargoEnv(),stdio:'inherit',windowsHide:true});
if (build.status !== 0) throw build.error ?? Error('Cannot compile race-core. Install Rust and the wasm32-unknown-unknown target.');
