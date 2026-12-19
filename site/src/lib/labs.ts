// Build-time access to the repository's labs/ folder (server only).
// Used by the lab index and the per-lab pages.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parse } from 'yaml';

export interface LabBug {
  id: string;
  title: string;
  severity: string;
  cwe: string;
  points: number;
}

export interface LabService {
  name: string;
  port?: number;
}

export interface LabEntry {
  id: string;
  name: string;
  company: string;
  category: string;
  difficulty: string;
  summary: string;
  source: string;
  author: string | null;
  points: number;
  bugs: LabBug[];
  scopeIn: string[];
  scopeOut: string[];
  hosts: string[];
  accounts: { email: string; role: string }[];
  services: LabService[];
}

export function labsDir(): string {
  return join(process.cwd(), '..', 'labs');
}

function firstPort(ports: unknown): number | undefined {
  if (!Array.isArray(ports)) return undefined;
  for (const entry of ports) {
    if (typeof entry !== 'string') continue;
    // "127.0.0.1:18081:80" → 18081
    const match = entry.match(/^127\.0\.0\.1:(\d+):/);
    if (match) return Number(match[1]);
  }
  return undefined;
}

export function allLabs(): LabEntry[] {
  const dir = labsDir();
  if (!existsSync(dir)) return [];
  const labs: LabEntry[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (!entry.isDirectory() || entry.name.startsWith('_') || entry.name.startsWith('.')) continue;
    const labDir = join(dir, entry.name);
    const file = join(labDir, 'lab.yml');
    if (!existsSync(file)) continue;
    try {
      const lab = parse(readFileSync(file, 'utf8'));
      let services: LabService[] = [];
      const composeFile = join(labDir, 'docker-compose.yml');
      if (existsSync(composeFile)) {
        const compose = parse(readFileSync(composeFile, 'utf8'));
        const serviceMap = (compose?.services ?? {}) as Record<string, { ports?: unknown }>;
        services = Object.entries(serviceMap).map(([name, cfg]) => ({
          name,
          port: firstPort(cfg?.ports)
        }));
      }
      const bugs: LabBug[] = (lab.bugs ?? []).map((bug: LabBug) => ({
        id: bug.id,
        title: bug.title,
        severity: bug.severity,
        cwe: bug.cwe,
        points: bug.points
      }));
      labs.push({
        id: lab.id,
        name: lab.name,
        company: lab.company,
        category: lab.category,
        difficulty: lab.difficulty,
        summary: lab.summary,
        source: lab.source ?? 'official',
        author: lab.author ?? null,
        points: bugs.reduce((sum, bug) => sum + (bug.points ?? 0), 0),
        bugs,
        scopeIn: lab.scope?.in ?? [],
        scopeOut: lab.scope?.out ?? [],
        hosts: lab.hosts ?? [],
        accounts: (lab.accounts ?? []).map((account: { email: string; role: string }) => ({
          email: account.email,
          role: account.role
        })),
        services
      });
    } catch {
      // A broken lab.yml is skipped; the CLI reports it in detail.
    }
  }
  labs.sort((a, b) => a.name.localeCompare(b.name));
  return labs;
}

export function labById(id: string): LabEntry | undefined {
  return allLabs().find((lab) => lab.id === id);
}
