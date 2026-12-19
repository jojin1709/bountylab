<script lang="ts">
  import '../app.css';
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();

  const nav = [
    { href: '/', label: 'Home' },
    { href: '/labs', label: 'Labs', dot: true },
    { href: '/docs', label: 'Docs' },
    { href: '/download', label: 'Download' }
  ];

  const path = $derived(page.url.pathname);

  function active(href: string): boolean {
    if (href === '/') {
      return path === `${base}/` || path === base || path === `${base}/labs`;
    }
    return path.startsWith(`${base}${href}`);
  }

  const tickerText =
    'BountyLab · intentionally vulnerable labs · 127.0.0.1 only · Docker · Rust + Tauri 2 + Svelte 5 · free & open source · ';
</script>

<header class="nav">
  <div class="nav-row">
    <a class="nav-brand" href="{base}/">
      <span class="nav-mark">B</span>
      BountyLab
    </a>
    <nav class="nav-links" aria-label="Primary">
      {#each nav as item (item.href)}
        <a href="{base}{item.href}" class:active={active(item.href)} class:dot={item.dot}>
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
      <a class="btn btn-light" href="{base}/download">Get BountyLab<span class="pip"></span></a>
    </div>
    <div class="footer-bottom">
      <span>© 2026 BountyLab</span>
      <nav aria-label="Footer">
        <a href="{base}/labs">Labs</a>
        <a href="{base}/docs">Docs</a>
        <a href="{base}/download">Download</a>
        <a href="{base}/privacy">Privacy</a>
        <a href="{base}/terms">Terms</a>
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
