import { renderRepoMarkdown } from '$lib/repo-doc';

export function load() {
  return { html: renderRepoMarkdown('PRIVACY.md') };
}
