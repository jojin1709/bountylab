<script lang="ts">
  import '../app.css';
  import { base } from '$app/paths';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();

  const nav = [
    { href: '/', label: 'Home' },
    { href: '/labs', label: 'Labs' },
    { href: '/docs', label: 'Docs' },
    { href: '/download', label: 'Download' }
  ];

  let path = $derived(typeof window !== 'undefined' ? window.location.pathname : '/');
</script>

<header class="site-header">
  <div class="wrap header-inner">
    <a class="brand" href="{base}/">
      <span class="mark">B</span>
      BountyLab
    </a>
    <nav>
      {#each nav as item (item.href)}
        <a
          href="{base}{item.href}"
          class:active={path === `${base}${item.href}` ||
            (item.href !== '/' && path.startsWith(`${base}${item.href}`))}
        >
          {item.label}
        </a>
      {/each}
      <a class="github" href="https://github.com/jojin1709/bountylab">GitHub</a>
    </nav>
  </div>
</header>

<main>
  {@render children()}
</main>

<footer class="site-footer">
  <div class="wrap footer-inner">
    <span class="muted">BountyLab · MIT-licensed launcher · labs for educational use</span>
    <span class="muted">All labs run on 127.0.0.1 only.</span>
  </div>
</footer>

<style>
  .site-header {
    position: sticky;
    top: 0;
    z-index: 10;
    background: color-mix(in srgb, var(--bg) 85%, transparent);
    backdrop-filter: blur(12px);
    border-bottom: 1px solid var(--border);
  }
  .header-inner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 56px;
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    font-weight: 650;
    font-size: 15px;
    color: var(--text);
  }
  .brand:hover {
    text-decoration: none;
  }
  .mark {
    width: 26px;
    height: 26px;
    border-radius: 7px;
    background: var(--accent);
    color: #fff;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 14px;
    font-weight: 700;
  }
  nav {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  nav a {
    font-size: 13.5px;
    color: var(--text-2);
    padding: 6px 12px;
    border-radius: 8px;
  }
  nav a:hover {
    color: var(--text);
    background: var(--surface-2);
    text-decoration: none;
  }
  nav a.active {
    color: var(--accent);
  }
  nav a.github {
    margin-left: 6px;
    border: 1px solid var(--border);
  }
  main {
    min-height: calc(100vh - 160px);
  }
  .site-footer {
    border-top: 1px solid var(--border);
    padding: 20px 0;
    margin-top: 48px;
  }
  .footer-inner {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    font-size: 12.5px;
  }
</style>
