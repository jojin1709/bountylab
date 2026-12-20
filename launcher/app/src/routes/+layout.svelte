<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { BarChart3, Info, Library, Monitor, Settings } from 'lucide-svelte';
  import { api } from '$lib/api';
  import ToastHost from '$lib/components/ToastHost.svelte';
  import Snow from '$lib/components/Snow.svelte';
  import { installDesktopBehavior } from '$lib/desktop';
  import { initSettings, settings, toast, errorText } from '$lib/state.svelte';

  let { children } = $props();

  let dockerReady = $state<boolean | null>(null);
  let startingDocker = $state(false);

  async function refreshDocker(): Promise<void> {
    dockerReady = await api
      .engineStatus()
      .then((status) => status.docker !== null)
      .catch(() => false);
  }

  async function startDocker(): Promise<void> {
    startingDocker = true;
    try {
      const version = await api.startDockerEngine();
      toast('ok', `Docker ${version} is ready`);
      await refreshDocker();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      startingDocker = false;
    }
  }

  onMount(() => {
    initSettings();
    const cleanup = installDesktopBehavior();
    refreshDocker();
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
      <span class="brand-icon-wrap">
        <img class="brand-icon" src="/icon.png" alt="BountyLab" />
        {#if settings.theme === 'xmas'}
          <svg class="santa-hat" viewBox="0 0 64 48" aria-hidden="true">
            <path d="M12 40 C 16 18, 34 6, 50 10 C 56 12, 58 18, 52 22 C 40 28, 26 32, 20 40 Z" fill="#e5484d" />
            <path d="M12 40 C 10 43, 10 45, 12 46 L 52 46 C 56 45, 57 42, 54 40 Z" fill="#f5f5f7" />
            <circle cx="52" cy="14" r="7" fill="#f5f5f7" />
          </svg>
        {/if}
      </span>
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
      <span class="version">v0.1.14</span>
    </div>
  </aside>

  <main class="content">
    {#if dockerReady === false}
      <div class="docker-banner" role="status">
        <span>Docker Desktop is not running - labs can't start until it is.</span>
        <button class="btn btn-primary" onclick={startDocker} disabled={startingDocker}>
          {startingDocker ? 'Starting Docker…' : 'Start Docker Desktop'}
        </button>
      </div>
    {/if}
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
{#if settings.theme === 'xmas'}
  <Snow />
{/if}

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
  .brand-icon-wrap {
    position: relative;
    display: inline-flex;
  }
  .santa-hat {
    position: absolute;
    width: 44px;
    height: 33px;
    top: -14px;
    right: -12px;
    transform: rotate(12deg);
    pointer-events: none;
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
  .docker-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
    padding: 10px 14px;
    margin-bottom: 16px;
    border-radius: var(--radius-sm);
    border: 1px solid color-mix(in srgb, var(--medium) 45%, transparent);
    background: color-mix(in srgb, var(--medium) 10%, transparent);
    color: var(--medium);
    font-size: 13px;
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
