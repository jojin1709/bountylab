<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import DOMPurify from 'dompurify';
  import {
    ArrowLeft,
    Copy,
    ExternalLink,
    FileText,
    Flag,
    Lightbulb,
    Lock,
    Play,
    RotateCcw,
    Square,
    Terminal,
    Users
  } from 'lucide-svelte';
  import { marked } from 'marked';
  import { page } from '$app/state';
  import { api, type LabDetail, type SubmitResult } from '$lib/api';
  import DifficultyBadge from '$lib/components/DifficultyBadge.svelte';
  import { copy, errorText, settings, toast } from '$lib/state.svelte';

  type Tab = 'scope' | 'accounts' | 'hints' | 'flags' | 'report' | 'solution';

  const id = $derived(page.params.id ?? '');
  let detail = $state<LabDetail | null>(null);
  let tab = $state<Tab>('scope');
  let labState = $state('unknown');
  let busy = $state<string | null>(null);
  let progressMsg = $state('');
  let flagInput = $state('');
  let submitResult = $state<SubmitResult | null>(null);
  let solution = $state<string | null>(null);
  let report = $state<string | null>(null);
  let resetArmed = $state(false);
  let giveUpArmed = $state(false);
  let logs = $state<string | null>(null);

  // Markdown rendering (sanitized: community lab docs are not trusted).
  const solutionHtml = $derived(solution ? DOMPurify.sanitize(marked.parse(solution, { async: false }) as string) : '');
  const reportHtml = $derived(report ? DOMPurify.sanitize(marked.parse(report, { async: false }) as string) : '');

  const stateLabel = $derived(
    labState === 'running'
      ? 'Running'
      : labState === 'stopped'
        ? 'Stopped'
        : labState === 'degraded'
          ? 'Degraded'
          : labState === 'not started'
            ? 'Not started'
            : 'Unknown'
  );

  async function load() {
    if (!settings.labsDir || !id) return;
    try {
      detail = await api.labDetail(settings.labsDir, id);
      labState = await api.labState(id).catch(() => 'unknown');
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  $effect(() => {
    if (settings.loaded && settings.labsDir && id) load();
  });

  $effect(() => {
    let unlisten: (() => void) | undefined;
    listen<{ action: string; stage: string }>('lab-progress', (event) => {
      progressMsg = event.payload.stage;
    }).then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });

  async function start() {
    busy = 'start';
    progressMsg = 'starting…';
    try {
      await api.startLab(settings.labsDir, id);
      toast('ok', 'lab is running');
      await load();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      busy = null;
      progressMsg = '';
    }
  }

  async function stop() {
    busy = 'stop';
    try {
      toast('ok', await api.stopLab(id));
      await load();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      busy = null;
    }
  }

  async function reset() {
    if (!resetArmed) {
      // two-step confirm for a destructive action
      resetArmed = true;
      setTimeout(() => (resetArmed = false), 4000);
      return;
    }
    resetArmed = false;
    busy = 'reset';
    progressMsg = 'resetting…';
    try {
      await api.resetLab(settings.labsDir, id);
      toast('ok', 'lab reset');
      await load();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      busy = null;
      progressMsg = '';
    }
  }

  async function showLogs() {
    try {
      logs = await api.labLogs(id, 120);
      if (!logs) logs = '(no logs yet)';
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  async function revealHint() {
    try {
      const hint = await api.revealHint(settings.labsDir, id);
      if (hint) {
        toast('ok', `hint ${hint.index + 1}/${hint.total} revealed`);
        await load();
      } else {
        toast('ok', 'no more hints');
      }
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  async function submit() {
    if (!flagInput.trim()) return;
    try {
      submitResult = await api.submitFlag(settings.labsDir, id, flagInput.trim());
      if (submitResult.ok) {
        toast('ok', submitResult.message);
        flagInput = '';
        await load();
      } else {
        toast('error', submitResult.message);
      }
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  async function showReport() {
    try {
      report = await api.reportTemplate(settings.labsDir, id);
      tab = 'report';
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  async function showSolution(giveUp: boolean) {
    try {
      solution = await api.labSolution(settings.labsDir, id, giveUp);
      await load();
    } catch (error) {
      toast('error', errorText(error));
    }
  }

  function confirmGiveUp() {
    if (!giveUpArmed) {
      giveUpArmed = true;
      setTimeout(() => (giveUpArmed = false), 4000);
      return;
    }
    giveUpArmed = false;
    showSolution(true);
  }

  function severityColor(severity: string): string {
    return severity === 'critical'
      ? 'var(--hard)'
      : severity === 'high'
        ? 'var(--medium)'
        : severity === 'medium'
          ? 'var(--medium)'
          : 'var(--easy)';
  }
  function onSubmitFlag(event: SubmitEvent) {
    event.preventDefault();
    submit();
  }
</script>

<a class="back" href="/"><ArrowLeft size={14} /> Library</a>

{#if detail}
  <header class="lab-head">
    <div class="title">
      <div class="muted company">{detail.company}</div>
      <h1>{detail.name}</h1>
      <div class="badges">
        <DifficultyBadge difficulty={detail.difficulty} />
        <span class="chip">{detail.category}</span>
        <span class="chip">{detail.bugs} {detail.bugs === 1 ? 'bug' : 'bugs'} · {detail.points} pts</span>
        {#if detail.source === 'community'}
          <span class="chip community">
            Community{detail.author ? ` (@${detail.author})` : ''}
          </span>
        {:else}
          <span class="chip official">Official</span>
        {/if}
      </div>
    </div>
    <div class="head-right">
      <div class="progress-chip" title="Bugs found">
        <span class="progress-text">{detail.found}/{detail.bugs}</span>
        <div class="mini-bar">
          <div class="mini-fill" style="width: {(detail.found / Math.max(1, detail.bugs)) * 100}%"></div>
        </div>
      </div>
      <div class="state">
        <span class="state-pill {labState.replace(' ', '-')}">{stateLabel}</span>
        <div class="actions">
          {#if labState === 'running'}
            <button class="btn" onclick={stop} disabled={busy !== null}>
              <Square size={13} /> Stop
            </button>
          {:else}
            <button class="btn btn-primary" onclick={start} disabled={busy !== null}>
              <Play size={13} /> Start
            </button>
          {/if}
          <button class="btn" class:danger-armed={resetArmed} onclick={reset} disabled={busy !== null}>
            <RotateCcw size={13} /> {resetArmed ? 'Confirm reset' : 'Reset'}
          </button>
        </div>
      </div>
    </div>
  </header>

  <div class="how-to" aria-label="How to play">
    <span><b>1</b> Start</span>
    <span><b>2</b> Open a scope URL</span>
    <span><b>3</b> Find bugs</span>
    <span><b>4</b> Submit flags</span>
  </div>

  {#if progressMsg}
    <div class="progress-note">
      <span class="spinner"></span>
      {progressMsg}
    </div>
  {/if}

  {#if detail.trust_warning}
    <div class="trust-warning" role="alert">
      {detail.trust_warning}
    </div>
  {/if}

  <nav class="tabs">
    {#each [
      ['scope', 'Scope'],
      ['accounts', 'Accounts'],
      ['hints', 'Hints'],
      ['flags', 'Flags'],
      ['report', 'Report'],
      ['solution', 'Solution']
    ] as [key, label] (key)}
      <button class="tab" class:active={tab === key} onclick={() => (tab = key as Tab)}>
        {label}
      </button>
    {/each}
    <button class="tab ghost" onclick={showLogs}><Terminal size={13} /> Logs</button>
  </nav>

  <section class="panel card">
    {#if tab === 'scope'}
      <h2>In scope</h2>
      <ul class="scope">
        {#each detail.scope_in as url (url)}
          <li>
            <code>{url}</code>
            <button class="btn icon" title="Copy" onclick={() => copy(url)}><Copy size={13} /></button>
            {#if url.startsWith('http')}
              <button
                class="btn icon"
                title="Open in browser"
                onclick={() => openUrl(url).catch((e: unknown) => toast('error', errorText(e)))}
              >
                <ExternalLink size={13} />
              </button>
            {/if}
          </li>
        {/each}
      </ul>

      {#if detail.scope_out.length}
        <h2>Out of scope</h2>
        <ul class="scope out">
          {#each detail.scope_out as entry (entry)}
            <li><code>{entry}</code></li>
          {/each}
        </ul>
      {/if}

      <h2>Hostnames</h2>
      <ul class="scope">
        {#each detail.hosts as host (host)}
          <li><code>{host}</code><span class="muted small">via the hosts file / proxy</span></li>
        {/each}
      </ul>

      <h2>Summary</h2>
      <p class="muted">{detail.summary}</p>
    {:else if tab === 'accounts'}
      <h2><Users size={16} /> Test accounts</h2>
      {#if detail.accounts.length === 0}
        <p class="muted">This lab has no test accounts.</p>
      {:else}
        <table class="accounts">
          <thead><tr><th>Email</th><th>Password</th><th>Role</th><th></th></tr></thead>
          <tbody>
            {#each detail.accounts as account (account.email)}
              <tr>
                <td><code>{account.email}</code></td>
                <td><code>{account.password}</code></td>
                <td><span class="chip">{account.role}</span></td>
                <td>
                  <button
                    class="btn icon"
                    title="Copy credentials"
                    onclick={() => copy(`${account.email} / ${account.password}`)}
                  >
                    <Copy size={13} />
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if tab === 'hints'}
      <h2><Lightbulb size={16} /> Hints</h2>
      <p class="muted">
        {detail.hints_revealed}/{detail.hints} revealed. Hints are revealed one at a time and stay
        revealed.
      </p>
      <div class="hint-list">
        {#each detail.hints_detail as slot (slot.index)}
          {#if slot.revealed}
            <div class="hint revealed">
              <div class="hint-head">
                <span class="chip">hint {slot.index + 1}</span>
                <span class="muted small">bug: {slot.bug}</span>
              </div>
              <p>{slot.text}</p>
            </div>
          {:else}
            <div class="hint locked">
              <Lock size={14} />
              <span class="muted">hint {slot.index + 1} · locked</span>
            </div>
          {/if}
        {/each}
      </div>
      <button class="btn btn-primary" onclick={revealHint} disabled={detail.hints_revealed >= detail.hints}>
        Reveal next hint
      </button>
      {#if detail.hints === 0}
        <p class="muted">This lab has no hints.</p>
      {/if}
    {:else if tab === 'flags'}
      <h2><Flag size={16} /> Submit a flag</h2>
      <form class="flag-form" onsubmit={onSubmitFlag}>
        <input class="input mono" placeholder={"FLAG{...}"} bind:value={flagInput} />
        <button class="btn btn-primary" type="submit">Submit</button>
      </form>
      {#if submitResult}
        <p class="submit {submitResult.ok ? 'ok' : 'bad'}">{submitResult.message}</p>
      {/if}

      <h2>Bugs</h2>
      <ul class="bugs">
        {#each detail.bugs_detail as bug (bug.id)}
          <li class:found={bug.found}>
            <span class="dot" style="background: {severityColor(bug.severity)}"></span>
            <div class="bug-main">
              <div class="bug-title">
                {bug.title}
                {#if bug.found}<span class="chip ok-chip">found</span>{/if}
              </div>
              <div class="muted small">{bug.id} · {bug.cwe} · {bug.points} pts</div>
            </div>
          </li>
        {/each}
      </ul>
    {:else if tab === 'report'}
      <h2><FileText size={16} /> Report template</h2>
      {#if report === null}
        <p class="muted">Load the lab's report template to learn the expected report structure.</p>
        <button class="btn" onclick={showReport}>Load template</button>
      {:else}
        <button class="btn icon-wide" onclick={() => copy(report ?? '')}>
          <Copy size={13} /> Copy template
        </button>
        <div class="markdown">{@html reportHtml}</div>
      {/if}
    {:else if tab === 'solution'}
      <h2><Lock size={16} /> Solution</h2>
      {#if solution === null}
        {#if detail.found >= detail.bugs}
          <p>The lab is complete. The writeup is ready.</p>
          <button class="btn btn-primary" onclick={() => showSolution(false)}>Show writeup</button>
        {:else if detail.solution_unlocked}
          <p class="muted">The solution was unlocked earlier.</p>
          <button class="btn" onclick={() => showSolution(false)}>Show writeup</button>
        {:else}
          <p class="muted">
            Locked until every bug is found ({detail.found}/{detail.bugs}). You can give up and
            reveal it early.
          </p>
          <button class="btn btn-danger" onclick={confirmGiveUp}>
            {giveUpArmed ? 'Click again to confirm' : 'Give up and show the solution'}
          </button>
        {/if}
      {:else}
        <div class="markdown">{@html solutionHtml}</div>
      {/if}
    {/if}
  </section>

  {#if logs !== null}
    <section class="card logs">
      <div class="logs-head">
        <h2>Container logs</h2>
        <button class="btn" onclick={() => (logs = null)}>Close</button>
      </div>
      <pre>{logs}</pre>
    </section>
  {/if}
{:else}
  <div class="detail-skeleton">
    <div class="bar w1"></div>
    <div class="bar w2"></div>
    <div class="card block"></div>
  </div>
{/if}

<style>
  .back {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    color: var(--text-2);
    margin-bottom: 14px;
  }
  .lab-head {
    display: flex;
    justify-content: space-between;
    gap: 24px;
    align-items: flex-start;
    margin-bottom: 18px;
  }
  .company {
    font-size: 12px;
  }
  h1 {
    margin: 0 0 6px;
    font-size: 26px;
    letter-spacing: -0.02em;
  }
  .badges {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    align-items: center;
  }
  .head-right {
    display: flex;
    gap: 14px;
    align-items: center;
  }
  .progress-chip {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 90px;
    padding: 7px 12px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--surface);
  }
  .progress-text {
    font-family: "JetBrains Mono", ui-monospace, monospace;
    font-size: 11.5px;
    color: var(--text-2);
    text-align: center;
  }
  .mini-bar {
    height: 5px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    overflow: hidden;
  }
  .mini-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 999px;
    transition: width 250ms ease-out;
  }
  .state {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-end;
  }
  .state-pill {
    font-size: 12px;
    font-weight: 600;
    padding: 3px 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    color: var(--text-2);
    background: var(--surface-2);
  }
  .state-pill.running {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
    background: color-mix(in srgb, var(--easy) 10%, transparent);
  }
  .state-pill.degraded {
    color: var(--medium);
    border-color: color-mix(in srgb, var(--medium) 40%, transparent);
    background: color-mix(in srgb, var(--medium) 10%, transparent);
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  .progress-note {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text-2);
    margin-bottom: 12px;
  }
  .how-to {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 18px;
    margin: 0 0 14px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .how-to span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .how-to b {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-ink);
    font-size: 10px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .trust-warning {
    font-size: 13px;
    padding: 10px 14px;
    border-radius: var(--radius-sm);
    border: 1px solid color-mix(in srgb, var(--medium) 45%, transparent);
    background: color-mix(in srgb, var(--medium) 10%, transparent);
    color: var(--medium);
    margin-bottom: 12px;
  }
  .official {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
  }
  .community {
    color: var(--medium);
    border-color: color-mix(in srgb, var(--medium) 45%, transparent);
  }
  .spinner {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .tabs {
    display: flex;
    gap: 4px;
    margin-bottom: 12px;
    flex-wrap: wrap;
  }
  .tab {
    font: inherit;
    font-size: 13px;
    font-weight: 500;
    padding: 7px 14px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: none;
    color: var(--text-2);
    cursor: pointer;
  }
  .tab:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .tab.active {
    background: var(--surface);
    border-color: var(--border);
    color: var(--text);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
  }
  .tab.ghost {
    margin-left: auto;
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .panel {
    padding: 22px;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 14px;
    font-weight: 650;
    margin: 0 0 10px;
  }
  h2:not(:first-child) {
    margin-top: 22px;
  }
  .scope {
    list-style: none;
    padding: 0;
    margin: 0 0 4px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .scope li {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .scope code {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 2px 8px;
    overflow-wrap: anywhere;
  }
  .scope.out code {
    color: var(--text-2);
  }
  .small {
    font-size: 12px;
  }
  .btn.icon {
    padding: 4px 6px;
  }
  .btn.icon-wide {
    margin-bottom: 10px;
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .accounts {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  .accounts th {
    text-align: left;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-2);
    font-weight: 500;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
  }
  .accounts td {
    padding: 8px;
    border-bottom: 1px solid var(--border);
  }
  .hint-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 12px 0 16px;
  }
  .hint {
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 12px 14px;
    background: var(--surface-2);
  }
  .hint.revealed p {
    margin: 6px 0 0;
    font-size: 13.5px;
  }
  .hint.locked {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    border-style: dashed;
    background: none;
  }
  .hint-head {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .flag-form {
    display: flex;
    gap: 8px;
    margin-bottom: 8px;
    max-width: 560px;
  }
  .submit {
    font-size: 13px;
    margin: 4px 0 0;
  }
  .submit.ok {
    color: var(--easy);
  }
  .submit.bad {
    color: var(--hard);
  }
  .bugs {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .bugs li {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  .bugs li.found {
    border-color: color-mix(in srgb, var(--easy) 35%, var(--border));
    background: color-mix(in srgb, var(--easy) 5%, transparent);
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    margin-top: 6px;
    flex-shrink: 0;
  }
  .bug-title {
    font-size: 13.5px;
    font-weight: 550;
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .ok-chip {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
  }
  pre {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 14px;
    font-size: 12.5px;
    overflow: auto;
    white-space: pre-wrap;
    max-height: 420px;
    margin: 0;
  }

  /* Rendered markdown for the solution / report tabs. */
  .markdown {
    font-size: 13.5px;
    line-height: 1.6;
    overflow-wrap: anywhere;
  }
  .markdown :global(h1) {
    font-size: 20px;
    margin: 0 0 10px;
  }
  .markdown :global(h2) {
    font-size: 16px;
    margin: 22px 0 8px;
    padding-bottom: 4px;
    border-bottom: 1px solid var(--border);
  }
  .markdown :global(h3) {
    font-size: 14px;
    margin: 16px 0 6px;
  }
  .markdown :global(p) {
    margin: 8px 0;
  }
  .markdown :global(ul),
  .markdown :global(ol) {
    padding-left: 22px;
    margin: 8px 0;
  }
  .markdown :global(li) {
    margin-bottom: 4px;
  }
  .markdown :global(code) {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 1px 5px;
    font-size: 0.92em;
  }
  .markdown :global(pre) {
    max-height: none;
    margin: 10px 0;
  }
  .markdown :global(pre code) {
    background: none;
    border: 0;
    padding: 0;
  }
  .markdown :global(blockquote) {
    margin: 10px 0;
    padding: 6px 14px;
    border-left: 3px solid var(--accent);
    color: var(--text-2);
    background: var(--surface-2);
    border-radius: 0 8px 8px 0;
  }
  .markdown :global(a) {
    color: var(--accent);
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .markdown :global(table) {
    border-collapse: collapse;
    margin: 10px 0;
    font-size: 12.5px;
  }
  .markdown :global(th),
  .markdown :global(td) {
    border: 1px solid var(--border);
    padding: 5px 9px;
    text-align: left;
  }
  .markdown :global(hr) {
    border: 0;
    border-top: 1px solid var(--border);
    margin: 18px 0;
  }
  .logs {
    margin-top: 14px;
    padding: 18px;
  }
  .logs-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }
  .detail-skeleton {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .bar {
    height: 18px;
    border-radius: 6px;
    background: var(--surface-2);
    animation: pulse 1.4s infinite ease-in-out;
  }
  .w1 {
    width: 260px;
    height: 26px;
  }
  .w2 {
    width: 180px;
  }
  .block {
    height: 320px;
    animation: pulse 1.4s infinite ease-in-out;
  }
  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
