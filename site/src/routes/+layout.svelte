<script lang="ts">
  import '../app.css';
  import { resolve } from '$app/paths';

  // Base path of the deployment ("" or "/bountylab").
  const BASE = resolve('/').replace(/\/$/, '');
  import { page } from '$app/state';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();

  // Literal route types so resolve() accepts them.
  const nav: { href: '/' | '/labs' | '/docs' | '/download'; label: string; dot?: boolean }[] = [
    { href: '/', label: 'Home' },
    { href: '/labs', label: 'Labs', dot: true },
    { href: '/docs', label: 'Docs' },
    { href: '/download', label: 'Download' }
  ];

  const path = $derived(page.url.pathname);

  function active(href: string): boolean {
    if (href === '/') {
      return path === `${BASE}/` || path === BASE || path === `${BASE}/labs`;
    }
    return path.startsWith(`${BASE}${href}`);
  }

  const tickerText =
    'BountyLab · intentionally vulnerable labs · 127.0.0.1 only · Docker · Rust + Tauri 2 + Svelte 5 · free & open source · ';
</script>

<header class="nav">
  <div class="nav-row">
    <a class="nav-brand" href="{resolve('/')}">
      <span class="nav-mark">B</span>
      BountyLab
    </a>
    <nav class="nav-links" aria-label="Primary">
      {#each nav as item (item.href)}
        <a href="{resolve(item.href)}" class:active={active(item.href)} class:dot={item.dot}>
          {item.label}
        </a>
      {/each}
      <a href="https://github.com/jojin1709/bountylab">GitHub</a>
    </nav>
  </div>
  <div class="ticker" aria-hidden="true">
    <div class="ticker-track">
      <span>{tickerText}</span><span>{tickerText}</span>
    </div>
  </div>
</header>

<main>
  {@render children()}
</main>

<footer class="footer">
  <div class="wrap">
    <div class="footer-cta">
      <h2 class="h2">Start hunting on your own machine.</h2>
      <a class="btn btn-light" href="{resolve('/download')}">Get BountyLab<span class="pip"></span></a>
    </div>
    <div class="footer-bottom">
      <span>© 2026 BountyLab</span>
      <nav aria-label="Footer">
        <a href="{resolve('/labs')}">Labs</a>
        <a href="{resolve('/docs')}">Docs</a>
        <a href="{resolve('/download')}">Download</a>
        <a href="{resolve('/privacy')}">Privacy</a>
        <a href="{resolve('/terms')}">Terms</a>
        <a href="https://github.com/jojin1709/bountylab">GitHub</a>
      </nav>
    </div>
    <div class="footer-credit">
      Made in India by <strong>JOJIN JOHN</strong>
      <span class="accent">·</span> <a href="https://www.linkedin.com/in/jojin-john/">LinkedIn</a>
      <span class="accent">·</span> fictional companies only
      <span class="accent">·</span> MIT-licensed launcher, labs for educational use
    </div>
  </div>
</footer>
