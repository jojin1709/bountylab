<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { BarChart3, Info, Library, Monitor, Settings } from 'lucide-svelte';
  import { api } from '$lib/api';
  import ToastHost from '$lib/components/ToastHost.svelte';
  import { installDesktopBehavior } from '$lib/desktop';
  import { initSettings, settings } from '$lib/state.svelte';

  let { children } = $props();

  let dockerReady = $state<boolean | null>(null);

  onMount(() => {
    initSettings();
    const cleanup = installDesktopBehavior();
    api
      .engineStatus()
      .then((status) => (dockerReady = status.docker !== null))
      .catch(() => (dockerReady = false));
    return cleanup;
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
    <div class="brand">
      <img class="brand-icon" src="/icon.png" alt="BountyLab" />
      <span class="brand-name">BountyLab</span>
    </div>

    <nav aria-label="Main">
      {#each nav as item (item.href)}
        <a href={item.href} class:active={isActive(item.href)}>
          <item.icon size={17} />
          {item.label}
        </a>
      {/each}
    </nav>

    <div class="sidebar-footer">
      <div class="status">
        <span
          class="dot"
          class:ok={dockerReady === true}
          class:bad={dockerReady === false}
        ></span>
        <div>
          <div class="status-title">
            {dockerReady === null ? 'Checking Docker…' : dockerReady ? 'Docker Ready' : 'Docker Offline'}
          </div>
          <div class="status-sub">
            {dockerReady === false ? 'Start Docker Desktop' : 'All systems OK'}
          </div>
        </div>
      </div>
      <div class="status">
        <span class="monitor"><Monitor size={16} /></span>
        <div>
          <div class="status-title">Local Sandbox</div>
          <div class="status-sub">127.0.0.1</div>
        </div>
      </div>
      <span class="version">v0.1.11</span>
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
    width: 232px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 22px 14px 16px;
    border-right: 1px solid var(--border);
    background: var(--surface);
  }
  .brand {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 4px 0 14px;
    border-bottom: 1px solid var(--border);
  }
  .brand-icon {
    width: 64px;
    height: 64px;
  }
  .brand-name {
    font-weight: 700;
    font-size: 17px;
    letter-spacing: -0.01em;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  nav a {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 10px 12px;
    border-radius: 8px;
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
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .sidebar-footer {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 14px 6px 0;
    border-top: 1px solid var(--border);
  }
  .status {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--text-2);
    margin-top: 5px;
    flex-shrink: 0;
  }
  .dot.ok {
    background: var(--easy);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--easy) 20%, transparent);
  }
  .dot.bad {
    background: var(--hard);
  }
  .monitor {
    color: var(--accent);
    margin-top: 2px;
    flex-shrink: 0;
    display: inline-flex;
  }
  .status-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }
  .status-sub {
    font-size: 11.5px;
    color: var(--text-2);
  }
  .version {
    font-size: 11.5px;
    color: var(--text-2);
  }
  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 26px 30px 48px;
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
