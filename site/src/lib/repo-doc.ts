// Render a markdown file from the repository at build time.
// Relative links are pointed at GitHub (the site only has a few routes).
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { marked } from 'marked';

const REPO = 'https://github.com/jojin1709/bountylab';

export function renderRepoMarkdown(relative: string): string {
  const file = join(process.cwd(), '..', relative);
  const html = marked.parse(readFileSync(file, 'utf8'), { async: false }) as string;
  const dir = relative.split('/').slice(0, -1).join('/');

  return html.replace(/href="([^"]+)"/g, (match, href: string) => {
    if (/^https?:\/\//.test(href) || href.startsWith('#')) return match;
    const [path, ...rest] = href.split('#');
    const suffix = rest.length ? `#${rest.join('#')}` : '';
    const base = dir ? `${dir}/` : '';
    const target = path.endsWith('.md')
      ? `${REPO}/blob/main/${base}${path}`
      : `${REPO}/tree/main/${base}${path}`;
    return `href="${target}${suffix}"`;
  });
}
