import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { resolve, join } from 'node:path';

const root = fileURLToPath(new URL('../', import.meta.url));
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target');
const output = resolve(process.argv[2] || join(target, 'docu-wasm', 'pkg'));
const bindgen = process.env.WASM_BINDGEN || 'wasm-bindgen';
const version = execFileSync(bindgen, ['--version'], { encoding: 'utf8' }).trim();
if (version !== 'wasm-bindgen 0.2.126') {
  throw new Error(`Expected wasm-bindgen 0.2.126, got ${version}`);
}

execFileSync('cargo', [
  'rustc', '-p', 'docu-wasm', '--lib', '--release', '--locked',
  '--target', 'wasm32-unknown-unknown', '--target-dir', target,
  '--', '-C', 'link-arg=--max-memory=268435456',
], { cwd: root, stdio: 'inherit' });
mkdirSync(output, { recursive: true });
execFileSync(bindgen, [
  join(target, 'wasm32-unknown-unknown', 'release', 'docu_wasm.wasm'),
  '--target', 'web', '--out-dir', output, '--out-name', 'docu_wasm',
], { cwd: root, stdio: 'inherit' });
writeFileSync(join(output, 'package.json'), JSON.stringify({
  name: '@docu/wasm', version: '0.1.0', private: true, type: 'module',
  license: 'Apache-2.0',
}, null, 2) + '\n');
console.log(`Browser module: ${output}`);
