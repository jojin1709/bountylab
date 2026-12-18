<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { Check, Copy, Download, ExternalLink, RefreshCw, ShieldCheck, X } from 'lucide-svelte';
  import { api, type EngineStatus, type LabSummary, type SystemStatus } from '$lib/api';
  import { copy, errorText, settings, toast } from '$lib/state.svelte';

  let engine = $state<EngineStatus | null>(null);
  let sys = $state<SystemStatus | null>(null);
  let labs = $state<LabSummary[] | null>(null);
  let labsError = $state<string | null>(null);
  let checking = $state(false);
  let dockerArmed = $state(false);
  let installingDocker = $state(false);
  let wslconfigBusy = $state(false);

  async function check() {
    checking = true;
    engine = null;
    sys = null;
    labs = null;
    labsError = null;
    try {
      engine = await api.engineStatus();
      sys = await api.systemStatus().catch(() => null);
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

  async function installDocker() {
    if (!dockerArmed) {
      dockerArmed = true;
      setTimeout(() => (dockerArmed = false), 4000);
      return;
    }
    dockerArmed = false;
    installingDocker = true;
    try {
      toast('ok', await api.installDocker());
      await check();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      installingDocker = false;
    }
  }

  async function createWslconfig() {
    wslconfigBusy = true;
    try {
      toast('ok', await api.writeWslconfig());
      await check();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      wslconfigBusy = false;
    }
  }

  function openDocs(url: string) {
    openUrl(url).catch((e: unknown) => toast('error', errorText(e)));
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
    <!-- Docker engine -->
    <div class="check {engine.docker !== null ? 'ok' : 'bad'}">
      {#if engine.docker !== null}<Check size={16} />{:else}<X size={16} />{/if}
      <div class="check-main">
        <h3>Docker engine</h3>
        <p class="muted">
          {engine.docker !== null
            ? `Docker ${engine.docker} is reachable.`
            : engine.error ?? 'Docker is not running.'}
        </p>
        {#if engine.docker === null}
          <div class="actions">
            <button class="btn" onclick={installDocker} disabled={installingDocker}>
              <Download size={13} />
              {installingDocker
                ? 'Installing…'
                : dockerArmed
                  ? 'Click again to confirm (winget)'
                  : 'Install Docker Desktop'}
            </button>
            <button class="btn" onclick={() => openDocs('https://www.docker.com/products/docker-desktop/')}>
              <ExternalLink size={13} /> docker.com
            </button>
          </div>
        {/if}
      </div>
    </div>

    <!-- docker compose -->
    <div class="check {engine.compose !== null ? 'ok' : 'bad'}">
      {#if engine.compose !== null}<Check size={16} />{:else}<X size={16} />{/if}
      <div class="check-main">
        <h3>docker compose</h3>
        <p class="muted">
          {engine.compose !== null ? engine.compose : 'The compose plugin was not found.'}
        </p>
      </div>
    </div>

    <!-- WSL2 -->
    {#if sys}
      <div class="check {sys.wsl_available ? 'ok' : 'warn'}">
        {#if sys.wsl_available}<Check size={16} />{:else}<span class="warn-dot">!</span>{/if}
        <div class="check-main">
          <h3>WSL2</h3>
          <p class="muted">
            {sys.wsl_available
              ? sys.wsl_detail || 'available'
              : sys.wsl_detail || 'not available'}
          </p>
          {#if !sys.wsl_available}
            <div class="actions">
              <button class="btn" onclick={() => copy('wsl --install')}>
                <Copy size={13} /> Copy `wsl --install`
              </button>
              <button
                class="btn"
                onclick={() => openDocs('https://learn.microsoft.com/windows/wsl/install')}
              >
                <ExternalLink size={13} /> WSL docs
              </button>
            </div>
            <p class="muted small">
              Run it in an administrator terminal, then reboot. Docker Desktop needs WSL2 (or
              Hyper-V).
            </p>
          {/if}
        </div>
      </div>

      <!-- .wslconfig -->
      <div class="check {sys.wslconfig_memory ? 'ok' : 'warn'}">
        {#if sys.wslconfig_memory}<Check size={16} />{:else}<span class="warn-dot">!</span>{/if}
        <div class="check-main">
          <h3>.wslconfig memory limit</h3>
          <p class="muted">
            {sys.wslconfig_memory
              ? `memory=${sys.wslconfig_memory}${sys.wslconfig_processors
                  ? ` · processors=${sys.wslconfig_processors}`
                  : ''} (${sys.wslconfig_path})`
              : `${sys.wslconfig_exists ? 'No memory limit in' : 'No file at'} ${sys.wslconfig_path}`}
          </p>
          {#if !sys.wslconfig_memory}
            <div class="actions">
              <button class="btn" onclick={createWslconfig} disabled={wslconfigBusy}>
                <ShieldCheck size={13} />
                {wslconfigBusy ? 'Writing…' : 'Create recommended .wslconfig'}
              </button>
            </div>
            <p class="muted small">
              Limits the WSL2 VM (memory=8GB, processors=4 by default). Run `wsl --shutdown`
              afterwards.
            </p>
          {/if}
        </div>
      </div>
    {/if}

    <!-- Labs folder -->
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

    <!-- Port 80 -->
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

    <!-- Hosts entries -->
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
  <a class="btn" href="/settings"><ShieldCheck size={14} /> Open settings</a>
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
    max-width: 760px;
    padding: 8px 20px;
  }
  .skeleton {
    height: 320px;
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
  .check-main {
    flex: 1;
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
  .actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin-top: 8px;
  }
  .small {
    font-size: 12px;
    margin-top: 6px;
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
    flex-shrink: 0;
  }
  .footer-links {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 16px;
  }
  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
