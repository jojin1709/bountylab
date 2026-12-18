<script lang="ts">
  import { Check, ExternalLink, RefreshCw, ShieldCheck, X } from 'lucide-svelte';
  import { api, type EngineStatus, type LabSummary } from '$lib/api';
  import { errorText, settings, toast } from '$lib/state.svelte';

  let engine = $state<EngineStatus | null>(null);
  let labs = $state<LabSummary[] | null>(null);
  let labsError = $state<string | null>(null);
  let checking = $state(false);

  async function check() {
    checking = true;
    engine = null;
    labs = null;
    labsError = null;
    try {
      engine = await api.engineStatus();
      try {
        labs = await api.listLabs(settings.labsDir);
      } catch (error) {
        labsError = errorText(error);
      }
    } finally {
      checking = false;
    }
  }

  $effect(() => {
    if (settings.loaded) check();
  });

  function openSettings() {
    window.location.href = '/settings';
  }
</script>

<header class="page-head">
  <div>
    <h1>Setup check</h1>
    <p class="muted sub">Everything BountyLab needs, checked on this machine.</p>
  </div>
  <button class="btn" onclick={check} disabled={checking}>
    <RefreshCw size={14} /> {checking ? 'Checking…' : 'Run checks'}
  </button>
</header>

{#if engine === null}
  <div class="card section skeleton"></div>
{:else}
  <section class="card section">
    <div class="check {engine.docker !== null ? 'ok' : 'bad'}">
      {#if engine.docker !== null}<Check size={16} />{:else}<X size={16} />{/if}
      <div class="check-main">
        <h3>Docker engine</h3>
        <p class="muted">
          {engine.docker !== null
            ? `Docker ${engine.docker} is reachable.`
            : engine.error ?? 'Docker is not running.'}
        </p>
      </div>
    </div>

    <div class="check {engine.compose !== null ? 'ok' : 'bad'}">
      {#if engine.compose !== null}<Check size={16} />{:else}<X size={16} />{/if}
      <div class="check-main">
        <h3>docker compose</h3>
        <p class="muted">
          {engine.compose !== null ? engine.compose : 'The compose plugin was not found.'}
        </p>
      </div>
    </div>

    <div class="check {labs !== null ? 'ok' : 'bad'}">
      {#if labs !== null}<Check size={16} />{:else}<X size={16} />{/if}
      <div class="check-main">
        <h3>Labs folder</h3>
        <p class="muted">
          {labs !== null
            ? `${labs.length} lab(s) in ${settings.labsDir}`
            : (labsError ?? 'The labs folder could not be read.')}
        </p>
      </div>
    </div>

    <div class="check {engine.port_80_free || engine.proxy_running ? 'ok' : 'bad'}">
      {#if engine.port_80_free || engine.proxy_running}<Check size={16} />{:else}<X size={16} />{/if}
      <div class="check-main">
        <h3>Port 80 (hostname proxy)</h3>
        <p class="muted">
          {engine.proxy_running
            ? 'The BountyLab proxy is running.'
            : engine.port_80_free
              ? '127.0.0.1:80 is free for the proxy.'
              : 'Port 80 is in use by another program.'}
        </p>
      </div>
    </div>

    <div class="check {engine.hosts_block ? 'ok' : 'warn'}">
      {#if engine.hosts_block}<Check size={16} />{:else}<span class="warn-dot">!</span>{/if}
      <div class="check-main">
        <h3>Hostnames (*.bountylab.local)</h3>
        <p class="muted">
          {engine.hosts_block
            ? 'Hosts entries are present.'
            : 'Optional: add them in Settings to use hostname URLs.'}
        </p>
      </div>
    </div>
  </section>
{/if}

<div class="footer-links">
  <button class="btn" onclick={openSettings}>
    <ShieldCheck size={14} /> Open settings
  </button>
  <span class="muted small">
    Docker Desktop must be installed and running. <ExternalLink size={12} />
    <a href="https://www.docker.com/products/docker-desktop/">docker.com</a>
  </span>
</div>

<style>
  .page-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    margin-bottom: 18px;
  }
  h1 {
    font-size: 24px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: 0;
  }
  .sub {
    font-size: 13px;
    margin: 2px 0 0;
  }
  .section {
    max-width: 720px;
    padding: 8px 20px;
  }
  .skeleton {
    height: 280px;
    animation: pulse 1.4s infinite ease-in-out;
  }
  .check {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    padding: 14px 0;
    border-bottom: 1px solid var(--border);
    color: var(--hard);
  }
  .check:last-child {
    border-bottom: none;
  }
  .check.ok {
    color: var(--easy);
  }
  .check.warn {
    color: var(--medium);
  }
  .check-main h3 {
    margin: 0 0 2px;
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text);
  }
  .check-main p {
    margin: 0;
    font-size: 12.5px;
    overflow-wrap: anywhere;
  }
  .warn-dot {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 1.5px solid currentColor;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 11px;
    font-weight: 700;
  }
  .footer-links {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 16px;
  }
  .small {
    font-size: 12.5px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
