// Builds the Writiq engine to WebAssembly and generates the JS bindings into
// packages/engine-wasm/pkg. Requires: rustup target wasm32-unknown-unknown and
// wasm-bindgen-cli matching crates/writiq-wasm's wasm-bindgen version.
import { execSync } from 'node:child_process';
import { existsSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const run = (cmd) => execSync(cmd, { cwd: root, stdio: 'inherit' });

run('cargo build --release -p writiq-wasm --target wasm32-unknown-unknown');
const wasm = path.join(root, 'target/wasm32-unknown-unknown/release/writiq_wasm.wasm');
run(`wasm-bindgen --target web --out-dir packages/engine-wasm/pkg "${wasm}"`);
const out = path.join(root, 'packages/engine-wasm/pkg/writiq_wasm_bg.wasm');
try {
  execSync('wasm-opt --version', { stdio: 'ignore' });
  run(`wasm-opt -O2 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals "${out}" -o "${out}"`);
} catch {
  console.warn('wasm-opt not found; skipping size optimisation');
}
if (existsSync(out)) console.log(`engine wasm: ${(statSync(out).size / 1e6).toFixed(2)} MB`);
