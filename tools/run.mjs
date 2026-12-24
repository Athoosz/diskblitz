// Roda `tauri` ou `cargo` garantindo que o Rust seja encontrado.
// O instalador do Rust nem sempre deixa %USERPROFILE%\.cargo\bin no PATH do terminal aberto,
// e aí `tauri dev` falha com "program not found".
// Uso: node tools/run.mjs <tauri|cargo> [argumentos...]
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { delimiter, join } from 'node:path';

const [tool, ...args] = process.argv.slice(2);
const env = { ...process.env };
const key = Object.keys(env).find((k) => k.toLowerCase() === 'path') ?? 'PATH';
const cargoBin = join(env.CARGO_HOME ?? join(homedir(), '.cargo'), 'bin');
const dirs = [cargoBin, ...(env[key] ?? '').split(delimiter)].filter(Boolean);
const cargo = process.platform === 'win32' ? 'cargo.exe' : 'cargo';
const cargoDir = dirs.find((dir) => existsSync(join(dir, cargo)));

if (!cargoDir) {
  console.error('\nRust não encontrado. Instale em https://rustup.rs e abra um terminal novo.\n');
  process.exit(1);
}
env[key] = dirs.join(delimiter);

const run =
  tool === 'tauri'
    ? spawnSync(process.execPath, [createRequire(import.meta.url).resolve('@tauri-apps/cli/tauri.js'), ...args], { stdio: 'inherit', env })
    : spawnSync(join(cargoDir, cargo), args, { stdio: 'inherit', env });
process.exit(run.status ?? 1);
