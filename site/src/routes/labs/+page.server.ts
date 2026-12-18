// Lab index, built at build time from every labs/<id>/lab.yml in the repo.
import { readdirSync, readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { parse } from 'yaml';

export interface LabEntry {
  id: string;
  name: string;
  company: string;
  category: string;
  difficulty: string;
  summary: string;
  bugs: number;
  points: number;
}

export function load() {
  // `pnpm build` runs in site/, next to the repo's labs/ folder.
  const labsDir = join(process.cwd(), '..', 'labs');
  const labs: LabEntry[] = [];

  if (existsSync(labsDir)) {
    for (const entry of readdirSync(labsDir, { withFileTypes: true })) {
      if (!entry.isDirectory() || entry.name.startsWith('_') || entry.name.startsWith('.')) {
        continue;
      }
      const file = join(labsDir, entry.name, 'lab.yml');
      if (!existsSync(file)) continue;
      try {
        const lab = parse(readFileSync(file, 'utf8'));
        labs.push({
          id: lab.id,
          name: lab.name,
          company: lab.company,
          category: lab.category,
          difficulty: lab.difficulty,
          summary: lab.summary,
          bugs: Array.isArray(lab.bugs) ? lab.bugs.length : 0,
          points: Array.isArray(lab.bugs)
            ? lab.bugs.reduce((n: number, b: { points?: number }) => n + (b.points ?? 0), 0)
            : 0
        });
      } catch {
        // A broken lab.yml is skipped; the CLI reports it in detail.
      }
    }
  }
  labs.sort((a, b) => a.name.localeCompare(b.name));
  return { labs };
}
