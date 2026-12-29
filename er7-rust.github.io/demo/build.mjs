// Also runs in the standalone GitHub Pages export, without a parent workspace.
import { execFileSync } from 'node:child_process';
import { copyFileSync } from 'node:fs';

// Use the toolchain that owns the installed target, even when a system
// installation of rustc/cargo precedes rustup's proxies on PATH, while
// falling back cleanly when rustup is unavailable.
function whichRustup(tool) {
  try {
    return (
      execFileSync('rustup', ['which', tool], {
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'ignore']
      }).trim() || tool
    );
  } catch {
    return tool;
  }
}

const cargo = whichRustup('cargo');
const rustc = whichRustup('rustc');
execFileSync(
  cargo,
  [
    'build',
    '--locked',
    '--release',
    '--target',
    'wasm32-wasip1',
    '--manifest-path',
    'demo/Cargo.toml',
    '--target-dir',
    'demo/target'
  ],
  {
    stdio: 'inherit',
    env: {
      ...process.env,
      RUSTC: rustc,
      RUSTC_WRAPPER: '',
      RUSTC_WORKSPACE_WRAPPER: '',
      CARGO_BUILD_RUSTC_WRAPPER: '',
      CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER: ''
    }
  }
);

execFileSync(process.execPath, ['--test', 'demo/test.mjs'], { stdio: 'inherit' });
copyFileSync('demo/target/wasm32-wasip1/release/er7-paths.wasm', 'static/assets/er7-paths-v1.wasm');
