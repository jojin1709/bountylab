<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import {
    Check,
    Copy,
    Download,
    ExternalLink,
    Globe,
    Moon,
    RefreshCw,
    Snowflake,
    Sun,
    SunMoon,
    X
  } from 'lucide-svelte';
  import { api, type AppUpdate, type EngineStatus, type HostsStatus } from '$lib/api';
  import {
    copy,
    errorText,
    setLabsDir,
    setStopLabsOnExit,
    setTheme,
    settings,
    toast,
    type Theme
  } from '$lib/state.svelte';

  let dirInput = $state('');
  let engine = $state<EngineStatus | null>(null);
  let hostsInfo = $state<HostsStatus | null>(null);
  let hostsArmed = $state<'add' | 'remove' | null>(null);
  let updating = $state(false);
  let updateStage = $state('');
  let appUpdate = $state<AppUpdate | null>(null);
  let appUpdateError = $state<string | null>(null);
  let checkingUpdate = $state(false);

  const themes: { value: Theme; label: string; icon: typeof Sun }[] = [
    { value: 'auto', label: 'System', icon: SunMoon },
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'xmas', label: 'Christmas', icon: Snowflake }
  ];

  $effect(() => {
    if (settings.loaded) {
      dirInput = settings.labsDir;
      refresh();
    }
  });

  $effect(() => {
    let unlisten: (() => void) | undefined;
    listen<{ action: string; stage: string }>('lab-progress', (event) => {
      updateStage = event.payload.stage;
    }).then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });

  async function refresh() {
    engine = await api.engineStatus().catch(() => null);
    if (settings.labsDir) {
      hostsInfo = await api.hostsStatus(settings.labsDir).catch(() => null);
    }
  }

  function saveDir(event: SubmitEvent) {
    event.preventDefault();
    if (!dirInput.trim()) return;
    setLabsDir(dirInput.trim());
    toast('ok', 'labs folder updated');
    refresh();
  }

  async function hostsAction(kind: 'add' | 'remove') {
    if (hostsArmed !== kind) {
      hostsArmed = kind;
      setTimeout(() => (hostsArmed = null), 4000);
      return;
    }
    hostsArmed = null;
    try {
      const message =
        kind === 'add'
          ? await api.hostsAdd(settings.labsDir)
          : await api.hostsRemove(settings.labsDir);
      toast('ok', message);
      await refresh();
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  async function updateLabs() {
    updating = true;
    updateStage = 'checking the signed index…';
    try {
      const report = await api.updateLabs(settings.labsDir);
      toast(
        'ok',
        report.updated.length
          ? `updated: ${report.updated.join(', ')}`
          : `everything is up to date (${report.unchanged.length} labs)`
      );
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      updating = false;
      updateStage = '';
    }
  }

  async function checkAppUpdate() {
    checkingUpdate = true;
    appUpdate = null;
    appUpdateError = null;
    try {
      appUpdate = await api.checkAppUpdate();
    } catch (error) {
      appUpdateError = errorText(error);
    } finally {
      checkingUpdate = false;
    }
  }

  async function stopAll() {
    try {
      toast('ok', await api.stopAllLabs(settings.labsDir));
    } catch (error) {
      toast('error', errorText(error));
    }
  }
</script>

<header class="page-head">
  <div>
    <h1>Settings</h1>
    <p class="muted sub">Everything is stored locally on this machine.</p>
  </div>
</header>

<section class="card section">
  <h2>Labs folder</h2>
  <form class="row" onsubmit={saveDir}>
    <input class="input" bind:value={dirInput} placeholder="C:\path\to\labs" />
    <button class="btn btn-primary" type="submit">Save</button>
  </form>
  <p class="muted small">Where your lab folders live. The CLI and the app share the same folder.</p>
</section>

<section class="card section">
  <h2>Appearance</h2>
  <div class="theme-row">
    {#each themes as theme (theme.value)}
      <button
        class="theme"
        class:active={settings.theme === theme.value}
        onclick={() => setTheme(theme.value)}
      >
        <theme.icon size={15} />
        {theme.label}
      </button>
    {/each}
  </div>
</section>

<section class="card section">
  <h2>Docker & setup</h2>
  {#if engine}
    <ul class="checks">
      <li class:ok={engine.docker !== null}>
        {#if engine.docker !== null}<Check size={14} />{:else}<X size={14} />{/if}
        Docker engine {engine.docker ? `(${engine.docker})` : 'not reachable'}
      </li>
      <li class:ok={engine.compose !== null}>
        {#if engine.compose !== null}<Check size={14} />{:else}<X size={14} />{/if}
        docker compose {engine.compose ? `(${engine.compose})` : 'not available'}
      </li>
      <li class:ok={engine.port_80_free || engine.proxy_running}>
        {#if engine.port_80_free || engine.proxy_running}<Check size={14} />{:else}<X size={14} />{/if}
        port 80 on 127.0.0.1 {engine.proxy_running ? '(used by the BountyLab proxy)' : engine.port_80_free ? 'free' : 'in use'}
      </li>
      <li class:ok={engine.hosts_block}>
        {#if engine.hosts_block}<Check size={14} />{:else}<X size={14} />{/if}
        hosts entries for *.bountylab.local
      </li>
    </ul>
    {#if engine.error}
      <p class="muted small">{engine.error}</p>
    {/if}
  {:else}
    <p class="muted">Could not read the Docker status.</p>
  {/if}
  <button class="btn" onclick={refresh}><RefreshCw size={13} /> Refresh</button>

  <div class="exit-row">
    <label class="check-label">
      <input
        type="checkbox"
        checked={settings.stopLabsOnExit}
        onchange={(e) => setStopLabsOnExit(e.currentTarget.checked)}
      />
      Stop running labs when the app quits
    </label>
    <button class="btn" onclick={stopAll}>Stop all labs now</button>
  </div>
</section>

<section class="card section">
  <h2><Globe size={15} /> Hostnames & proxy</h2>
  <p class="muted small">
    Adds <code>127.0.0.1 *.bountylab.local</code> entries to the hosts file (Windows asks for
    administrator approval) and runs a Caddy proxy so labs answer on their hostnames. Always
    reversible.
  </p>
  {#if hostsInfo}
    <ul class="checks">
      <li class:ok={hostsInfo.block_present}>
        {#if hostsInfo.block_present}<Check size={14} />{:else}<X size={14} />{/if}
        hosts entries {hostsInfo.block_present ? 'present' : 'not added'}
      </li>
      <li class:ok={hostsInfo.proxy_running}>
        {#if hostsInfo.proxy_running}<Check size={14} />{:else}<X size={14} />{/if}
        proxy {hostsInfo.proxy_running ? 'running' : 'stopped'}
      </li>
    </ul>
    {#if hostsInfo.routes.length}
      <ul class="routes">
        {#each hostsInfo.routes as route (route.host)}
          <li><code>http://{route.host}</code> <span class="muted small">→ 127.0.0.1:{route.port} ({route.service})</span></li>
        {/each}
      </ul>
    {/if}
    {#each hostsInfo.warnings as warning (warning)}
      <p class="muted small">⚠ {warning}</p>
    {/each}
  {/if}
  <div class="row-buttons">
    <button class="btn btn-primary" onclick={() => hostsAction('add')}>
      {hostsArmed === 'add' ? 'Click again to confirm (asks for admin)' : 'Add hosts entries'}
    </button>
    <button class="btn" onclick={() => hostsAction('remove')}>
      {hostsArmed === 'remove' ? 'Click again to confirm' : 'Remove hosts entries'}
    </button>
  </div>

  <h3>Burp Suite</h3>
  <div class="burp">
    <div class="burp-line"><span class="muted">Proxy listener</span><code>127.0.0.1:8080</code><button class="btn icon" onclick={() => copy('127.0.0.1:8080')}><Copy size={12} /></button></div>
    <div class="burp-line"><span class="muted">Target scope regex</span><code>.*\.bountylab\.local</code><button class="btn icon" onclick={() => copy('.*\\.bountylab\\.local')}><Copy size={12} /></button></div>
    <p class="muted small">Set the proxy listener in Burp → Proxy → Settings, then add the scope regex under Target → Scope.</p>
  </div>
</section>

<section class="card section">
  <h2><Download size={15} /> Lab updates</h2>
  <p class="muted small">
    Downloads new or changed labs from the signed GitHub index (the signature is verified before
    anything is installed).
  </p>
  <div class="row-buttons">
    <button class="btn btn-primary" onclick={updateLabs} disabled={updating}>
      {updating ? 'Updating…' : 'Check for lab updates'}
    </button>
    {#if updateStage}<span class="muted small">{updateStage}</span>{/if}
  </div>
</section>

<section class="card section">
  <h2><Download size={15} /> App updates</h2>
  <p class="muted small">
    Checks GitHub for a newer BountyLab release. You are on v{appUpdate?.current ?? '…'}.
  </p>
  <div class="row-buttons">
    <button class="btn btn-primary" onclick={checkAppUpdate} disabled={checkingUpdate}>
      {checkingUpdate ? 'Checking…' : 'Check for app updates'}
    </button>
    {#if appUpdate}
      {#if appUpdate.up_to_date}
        <span class="muted small">✓ you are on the latest version (v{appUpdate.latest})</span>
      {:else}
        <span class="small">v{appUpdate.latest} is available</span>
        <button
          class="btn"
          onclick={() => openUrl(appUpdate!.url).catch((e: unknown) => toast('error', errorText(e)))}
        >
          <ExternalLink size={13} /> Open release page
        </button>
      {/if}
    {:else if appUpdateError}
      <span class="update-error small">{appUpdateError}</span>
    {/if}
    {#if !appUpdate || !appUpdate.up_to_date}
      <button
        class="btn"
        onclick={() =>
          openUrl('https://github.com/jojin1709/bountylab/releases')
            .catch((e: unknown) => toast('error', errorText(e)))}
      >
        <ExternalLink size={13} /> All releases
      </button>
    {/if}
  </div>
</section>

<style>
  .page-head {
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
    padding: 20px;
    margin-bottom: 14px;
    max-width: 760px;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 14px;
    font-weight: 650;
    margin: 0 0 12px;
  }
  h3 {
    font-size: 13px;
    font-weight: 650;
    margin: 18px 0 8px;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-bottom: 8px;
  }
  .row-buttons {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
    margin-top: 10px;
  }
  .small {
    font-size: 12.5px;
  }
  .checks {
    list-style: none;
    padding: 0;
    margin: 0 0 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
  }
  .checks li {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--hard);
  }
  .checks li.ok {
    color: var(--easy);
  }
  .routes {
    list-style: none;
    padding: 0;
    margin: 0 0 10px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 13px;
  }
  .theme-row {
    display: flex;
    gap: 6px;
  }
  .exit-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    margin-top: 14px;
    padding-top: 14px;
    border-top: 1px solid var(--border);
  }
  .check-label {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text);
    cursor: pointer;
  }
  .check-label input {
    accent-color: var(--accent);
    width: 15px;
    height: 15px;
  }
  .update-error {
    color: var(--hard);
    max-width: 420px;
  }
  .theme {
    font: inherit;
    font-size: 13px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 7px 14px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-2);
    cursor: pointer;
  }
  .theme.active {
    border-color: var(--accent);
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 8%, transparent);
  }
  .burp {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .burp-line {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
  }
  .burp-line code {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 2px 8px;
  }
  .btn.icon {
    padding: 3px 5px;
  }
</style>
