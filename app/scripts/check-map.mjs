import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..', '..');

const ROOT_MAP = path.join(repoRoot, 'APP_MAP.md');
const CHILD_MAP_DIR = path.join(repoRoot, 'docs', 'app_map');

const ROOT_MAX_LINES = 120;
const ROOT_MAX_BYTES = 12 * 1024;
const CHILD_MAX_LINES = 150;
const CHILD_MAX_BYTES = 30 * 1024;

const errors = [];

function normalizeRel(p) {
  return path.relative(repoRoot, p).replaceAll('\\', '/');
}

function collectSourceFiles(dir, exts, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (['node_modules', 'target', 'dist', '.git', 'gen'].includes(entry.name)) {
        continue;
      }
      collectSourceFiles(full, exts, out);
    } else if (exts.some((ext) => entry.name.endsWith(ext))) {
      out.push(normalizeRel(full));
    }
  }
  return out;
}

function extractMarkdownLinks(mdText) {
  const regex = /\[[^\]]*\]\(([^)]+)\)/g;
  const links = [];
  let m;
  while ((m = regex.exec(mdText)) !== null) {
    links.push(m[1].trim());
  }
  return links;
}

function resolveLinkTarget(rawLink, baseDir) {
  const clean = rawLink.split('#')[0];
  if (clean.startsWith('http://') || clean.startsWith('https://')) return null;
  if (clean.startsWith('file:///')) {
    return path.normalize(decodeURIComponent(clean.slice('file:///'.length)));
  }
  return path.resolve(baseDir, clean);
}

// 1. Check root APP_MAP.md size & links
if (!fs.existsSync(ROOT_MAP)) {
  errors.push('Missing root APP_MAP.md');
} else {
  const rootBuf = fs.readFileSync(ROOT_MAP);
  const rootText = rootBuf.toString('utf8');
  const rootLines = rootText.split(/\r?\n/).length;
  if (rootLines > ROOT_MAX_LINES) {
    errors.push(`APP_MAP.md exceeds line limit: ${rootLines} > ${ROOT_MAX_LINES}`);
  }
  if (rootBuf.length > ROOT_MAX_BYTES) {
    errors.push(`APP_MAP.md exceeds byte limit: ${rootBuf.length} > ${ROOT_MAX_BYTES}`);
  }
  for (const link of extractMarkdownLinks(rootText)) {
    const target = resolveLinkTarget(link, repoRoot);
    if (target && !fs.existsSync(target)) {
      errors.push(`Broken link in APP_MAP.md: ${link} -> ${target}`);
    }
  }
}

// 2. Check child maps under docs/app_map/*.md
const childMaps = fs.existsSync(CHILD_MAP_DIR)
  ? fs
      .readdirSync(CHILD_MAP_DIR)
      .filter((f) => f.endsWith('.md'))
      .map((f) => path.join(CHILD_MAP_DIR, f))
  : [];

if (childMaps.length === 0) {
  errors.push('No child maps found in docs/app_map/*.md');
}

const mappedSources = new Map(); // relPath -> childMapName

for (const childPath of childMaps) {
  const childRel = normalizeRel(childPath);
  const buf = fs.readFileSync(childPath);
  const text = buf.toString('utf8');
  const lines = text.split(/\r?\n/).length;
  if (lines > CHILD_MAX_LINES) {
    errors.push(`${childRel} exceeds line limit: ${lines} > ${CHILD_MAX_LINES}`);
  }
  if (buf.length > CHILD_MAX_BYTES) {
    errors.push(`${childRel} exceeds byte limit: ${buf.length} > ${CHILD_MAX_BYTES}`);
  }

  for (const link of extractMarkdownLinks(text)) {
    const target = resolveLinkTarget(link, path.dirname(childPath));
    if (!target) continue;
    if (!fs.existsSync(target)) {
      errors.push(`Broken/Ghost link in ${childRel}: ${link}`);
      continue;
    }
    const rel = normalizeRel(target);
    if (
      (rel.startsWith('app/src/') || rel.startsWith('app/src-tauri/src/')) &&
      (rel.endsWith('.ts') || rel.endsWith('.tsx') || rel.endsWith('.rs'))
    ) {
      if (mappedSources.has(rel) && mappedSources.get(rel) !== childRel) {
        errors.push(
          `Duplicate source file mapping: ${rel} in both ${mappedSources.get(rel)} and ${childRel}`
        );
      } else {
        mappedSources.set(rel, childRel);
      }
    }
  }
}

// 3. Check every source file under app/src and app/src-tauri/src is mapped
const allSources = [
  ...collectSourceFiles(path.join(repoRoot, 'app', 'src'), ['.ts', '.tsx']),
  ...collectSourceFiles(path.join(repoRoot, 'app', 'src-tauri', 'src'), ['.rs']),
].sort();

for (const src of allSources) {
  if (!mappedSources.has(src)) {
    errors.push(`Missing source file in docs/app_map/*.md: ${src}`);
  }
}

if (errors.length > 0) {
  console.error('❌ check:map FAILED:');
  for (const e of errors) console.error('  -', e);
  process.exit(1);
}

console.log(
  `✅ check:map PASSED: root hub + ${childMaps.length} domain maps covering ${allSources.length} source files (0 broken, 0 missing, 0 ghost, 0 duplicate).`
);
