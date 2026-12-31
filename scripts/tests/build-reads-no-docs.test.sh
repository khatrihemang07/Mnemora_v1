#!/usr/bin/env bash
# scripts/release.sh lets uncommitted changes under docs/ and codewiki-docs/ pass, which is only
# safe while no build reads them. Tailwind reads every file that is not ignored unless src/app.css
# says otherwise, so this asks Tailwind's own scanner what it reads.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

node --input-type=module <<'JS'
import { readFileSync, realpathSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, relative, resolve } from 'node:path';

// The compiler and scanner that the Vite plugin itself uses.
const plugin = createRequire(realpathSync('node_modules/@tailwindcss/vite/package.json'));
const { compile } = plugin('@tailwindcss/node');
const { Scanner } = plugin('@tailwindcss/oxide');

const root = process.cwd();
const sheet = resolve('src/app.css');
const compiler = await compile(readFileSync(sheet, 'utf8'), {
  base: dirname(sheet),
  onDependency: () => {},
});
const automatic =
  compiler.root === 'none'
    ? []
    : [{ base: compiler.root?.base ?? root, pattern: compiler.root?.pattern ?? '**/*', negated: false }];
const scanner = new Scanner({ sources: [...automatic, ...compiler.sources] });
scanner.scan();
const read = scanner.files.map((file) => relative(root, file));
const wrong = read.filter((file) => /^(docs|codewiki-docs)\//.test(file));
if (!read.some((file) => file.startsWith('src/'))) {
  console.error('FAIL the scanner read nothing under src/');
  process.exit(1);
}
if (wrong.length > 0) {
  console.error(`FAIL Tailwind reads ${wrong.length} files of the documents, such as ${wrong.slice(0, 3).join(', ')}`);
  process.exit(1);
}
console.log(`build-reads-no-docs: 1 test, 0 failed (${read.length} files read)`);
JS
