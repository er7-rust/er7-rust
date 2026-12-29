// Also runs in the standalone GitHub Pages export, without a parent workspace.
import { execFileSync } from 'node:child_process';
import { copyFileSync } from 'node:fs';

// Use the compiler that owns the installed target, even when a system
// installation of rustc precedes rustup's proxies on PATH.
const rustc = execFileSync('rustup', ['which', 'rustc'], { encoding: 'utf8' }).trim();
execFileSync('cargo', [
  'build', '--locked', '--release', '--target', 'wasm32-wasip1',
  '--manifest-path', 'demo/Cargo.toml', '--target-dir', 'demo/target'
], { stdio: 'inherit', env: { ...process.env, RUSTC: rustc } });

execFileSync(process.execPath, ['--test', 'demo/test.mjs'], { stdio: 'inherit' });
copyFileSync('demo/target/wasm32-wasip1/release/er7-paths.wasm', 'static/assets/er7-paths-v1.wasm');
