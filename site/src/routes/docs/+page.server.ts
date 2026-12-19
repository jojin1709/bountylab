// The docs page renders the real markdown files from the repo's docs/
// folder at build time, so the website always matches the repository.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { marked } from 'marked';

const DOCS = [
  { file: 'playing-a-lab.md', title: 'Playing a lab' },
  { file: 'lab-format.md', title: 'Lab format' },
  { file: 'writing-a-lab.md', title: 'Writing a lab' },
  { file: 'publishing-labs.md', title: 'Publishing & updates' },
  { file: 'security-review.md', title: 'Security review' }
];

export function load() {
  const docsDir = join(process.cwd(), '..', 'docs');
  const docs = DOCS.filter((doc) => existsSync(join(docsDir, doc.file))).map((doc) => ({
    title: doc.title,
    slug: doc.file.replace(/\.md$/, ''),
    html: rewriteLinks(
      marked.parse(readFileSync(join(docsDir, doc.file), 'utf8'), { async: false }) as string
    )
  }));
  return { docs };
}

/// Relative links in the markdown point at other repo files: send them to
/// GitHub instead of the (nonexistent) local routes.
function rewriteLinks(html: string): string {
  const repo = 'https://github.com/jojin1709/bountylab';
  return html.replace(/href="([^"]+)"/g, (match, href: string) => {
    if (/^https?:\/\//.test(href) || href.startsWith('#')) return match;
    const [path, ...rest] = href.split('#');
    const suffix = rest.length ? `#${rest.join('#')}` : '';
    const target = path.endsWith('.md')
      ? `${repo}/blob/main/docs/${path}`
      : `${repo}/tree/main/docs/${path}`;
    return `href="${target}${suffix}"`;
  });
}
