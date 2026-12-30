import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const appDir = path.resolve(__dirname, '..');

const newVersion = process.argv[2]?.trim();
const semverRe = /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/;

if (!newVersion || !semverRe.test(newVersion)) {
  console.error('Usage: node scripts/bump-version.mjs <X.Y.Z>');
  process.exit(1);
}

// 1. app/package.json
const pkgPath = path.join(appDir, 'package.json');
const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'));
pkg.version = newVersion;
fs.writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + '\n', 'utf8');

// 2. app/src-tauri/tauri.conf.json
const tauriConfPath = path.join(appDir, 'src-tauri', 'tauri.conf.json');
const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, 'utf8'));
tauriConf.version = newVersion;
fs.writeFileSync(tauriConfPath, JSON.stringify(tauriConf, null, 2) + '\n', 'utf8');

// 3. app/src-tauri/Cargo.toml (only [package] version)
const cargoPath = path.join(appDir, 'src-tauri', 'Cargo.toml');
const cargoRaw = fs.readFileSync(cargoPath, 'utf8');
let replaced = false;
const cargoNext = cargoRaw.replace(
  /(\[package\][\s\S]*?\r?\nversion\s*=\s*")([^"]+)(")/,
  (_, prefix, _old, suffix) => {
    replaced = true;
    return `${prefix}${newVersion}${suffix}`;
  }
);
if (!replaced) {
  console.error('Failed to locate [package] version in Cargo.toml');
  process.exit(1);
}
fs.writeFileSync(cargoPath, cargoNext, 'utf8');

console.log(
  `✅ Synchronized version to ${newVersion} in package.json, tauri.conf.json, and Cargo.toml.`
);
console.log(
  `Next: cd app/src-tauri && cargo test && git tag -a v${newVersion} -m "Release v${newVersion}" && git push origin main --follow-tags`
);
