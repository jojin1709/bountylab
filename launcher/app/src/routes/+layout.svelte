<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { BarChart3, Info, Library, Settings, ShieldCheck } from 'lucide-svelte';
  import ToastHost from '$lib/components/ToastHost.svelte';
  import { installDesktopBehavior } from '$lib/desktop';
  import { initSettings, settings } from '$lib/state.svelte';

  let { children } = $props();

  onMount(() => {
    initSettings();
    return installDesktopBehavior();
  });

  const nav = [
    { href: '/', label: 'Library', icon: Library },
    { href: '/progress', label: 'Progress', icon: BarChart3 },
    { href: '/settings', label: 'Settings', icon: Settings },
    { href: '/about', label: 'About', icon: Info }
  ];

  function isActive(href: string): boolean {
    const path = page.url.pathname;
    return href === '/' ? path === '/' || path.startsWith('/lab/') : path.startsWith(href);
  }
</script>

<div class="app">
  <aside class="sidebar">
    <a class="brand" href="/">
      <span class="mark">B</span>
      <span class="brand-text">BountyLab</span>
    </a>

    <nav>
      {#each nav as item (item.href)}
        <a href={item.href} class:active={isActive(item.href)}>
          <item.icon size={16} />
          {item.label}
        </a>
      {/each}
    </nav>

    <div class="sidebar-footer">
      <a href="/setup" class="setup-link" class:active={isActive('/setup')}>
        <ShieldCheck size={14} />
        Setup check
      </a>
      <span class="muted version">v0.1.3</span>
    </div>
  </aside>

  <main class="content">
    {#if settings.loaded}
      {@render children()}
    {:else}
      <div class="loading">
        <div class="skeleton wide"></div>
        <div class="skeleton"></div>
      </div>
    {/if}
  </main>
</div>

<ToastHost />

<style>
  .app {
    display: flex;
    height: 100vh;
    overflow: hidden;
  }
  .sidebar {
    width: 220px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 20px 14px;
    border-right: 1px solid var(--border);
    background: var(--surface);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 8px;
    color: var(--text);
    text-decoration: none;
  }
  .brand:hover {
    text-decoration: none;
  }
  .mark {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--accent);
    color: #fff;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    font-size: 15px;
  }
  .brand-text {
    font-weight: 650;
    font-size: 15px;
    letter-spacing: -0.01em;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  nav a {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    color: var(--text-2);
    font-size: 13.5px;
    font-weight: 500;
  }
  nav a:hover {
    background: var(--surface-2);
    color: var(--text);
    text-decoration: none;
  }
  nav a.active {
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    color: var(--accent);
  }
  .sidebar-footer {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 8px;
  }
  .setup-link {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .setup-link.active {
    color: var(--accent);
  }
  .version {
    font-size: 11px;
  }
  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 28px 32px 48px;
  }
  .loading {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 8px;
  }
  .skeleton {
    height: 16px;
    width: 240px;
    border-radius: 6px;
    background: linear-gradient(90deg, var(--surface-2), var(--border), var(--surface-2));
    background-size: 200% 100%;
    animation: shimmer 1.2s infinite linear;
  }
  .skeleton.wide {
    height: 24px;
    width: 320px;
  }
  @keyframes shimmer {
    from {
      background-position: 200% 0;
    }
    to {
      background-position: -200% 0;
    }
  }
</style>
