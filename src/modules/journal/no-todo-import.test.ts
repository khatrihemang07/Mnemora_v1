/** ADR 0002: the Journal never imports Todo. It sees Todo's Comments only through the shell's contribution. */
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const here = __dirname;

describe('the Journal stays apart from Todo', () => {
  it('imports nothing from the Todo Module', () => {
    const offenders = readdirSync(here)
      .filter((f) => /\.(ts|svelte)$/.test(f))
      .filter((f) =>
        /from ['"][^'"]*(modules\/todo|\.\.\/todo\/)/.test(readFileSync(join(here, f), 'utf8')),
      );
    expect(offenders).toEqual([]);
  });
});
