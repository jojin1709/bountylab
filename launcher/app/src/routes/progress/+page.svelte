<script lang="ts">
  import {
    Bug,
    CreditCard,
    FileText,
    Flag,
    FlaskConical,
    ShoppingCart,
    Trophy
  } from 'lucide-svelte';
  import { api, type LabDetail, type LabSummary } from '$lib/api';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import { errorText, settings, toast } from '$lib/state.svelte';

  let labs = $state<LabSummary[]>([]);
  let details = $state<LabDetail[]>([]);
  let loading = $state(true);

  const totalPoints = $derived(labs.reduce((n, l) => n + l.points, 0));
  const earnedPoints = $derived(labs.reduce((n, l) => n + l.earned, 0));
  const totalBugs = $derived(labs.reduce((n, l) => n + l.bugs, 0));
  const foundBugs = $derived(labs.reduce((n, l) => n + l.found, 0));

  const CWE_NAMES: Record<string, string> = {
    'CWE-639': 'IDOR',
    'CWE-347': 'JWT Confusion',
    'CWE-362': 'Race Condition',
    'CWE-918': 'SSRF',
    'CWE-22': 'Path Traversal',
    'CWE-1321': 'Prototype Pollution',
    'CWE-89': 'SQL Injection',
    'CWE-79': 'XSS',
    'CWE-200': 'Information Disclosure',
    'CWE-434': 'File Upload',
    'CWE-284': 'Access Control',
    'CWE-798': 'Hardcoded Credentials',
    'CWE-601': 'Open Redirect'
  };

  const byClass = $derived.by(() => {
    const counts = new Map<string, { found: number; total: number }>();
    for (const detail of details) {
      for (const bug of detail.bugs_detail) {
        const entry = counts.get(bug.cwe) ?? { found: 0, total: 0 };
        entry.total += 1;
        if (bug.found) entry.found += 1;
        counts.set(bug.cwe, entry);
      }
    }
    return [...counts.entries()].sort((a, b) => b[1].total - a[1].total);
  });

  function cweName(cwe: string): string {
    return CWE_NAMES[cwe] ?? 'Vulnerability';
  }

  function labIcon(category: string) {
    return category === 'fintech'
      ? CreditCard
      : category === 'ecommerce'
        ? ShoppingCart
        : category === 'web'
          ? FileText
          : FlaskConical;
  }

  $effect(() => {
    if (!settings.loaded || !settings.labsDir) return;
    (async () => {
      loading = true;
      try {
        labs = await api.listLabs(settings.labsDir);
        details = await Promise.all(
          labs.map((lab) => api.labDetail(settings.labsDir, lab.id))
        );
      } catch (error) {
        toast('error', errorText(error));
      } finally {
        loading = false;
      }
    })();
  });
</script>

<header class="page-head">
  <div>
    <h1>Progress</h1>
    <p class="muted sub">Your practice record, stored locally in ~/.bountylab/progress.json</p>
  </div>
</header>

{#if loading}
  <div class="card block"></div>
{:else if labs.length === 0}
  <EmptyState icon="chart" title="Nothing to show yet" text="Find some labs first." />
{:else}
  <div class="stats">
    <div class="card stat">
      <span class="stat-icon"><Flag size={26} /></span>
      <div>
        <span class="value">{earnedPoints}</span>
        <span class="muted label">points earned of {totalPoints}</span>
      </div>
    </div>
    <div class="card stat">
      <span class="stat-icon"><Bug size={26} /></span>
      <div>
        <span class="value">{foundBugs}/{totalBugs}</span>
        <span class="muted label">bugs found</span>
      </div>
    </div>
    <div class="card stat">
      <span class="stat-icon"><Trophy size={26} /></span>
      <div>
        <span class="value">{labs.length}</span>
        <span class="muted label">labs available</span>
      </div>
    </div>
  </div>

  <section class="card section accent-card">
    <h2>Bugs found by class (CWE)</h2>
    {#if byClass.length === 0}
      <p class="muted">No bugs recorded yet.</p>
    {:else}
      <div class="chart">
        {#each byClass as [cwe, counts] (cwe)}
          <div class="row">
            <span class="cwe"><code>{cwe}</code> – {cweName(cwe)}</span>
            <div class="bar-track">
              <div class="bar-fill" style="width: {(counts.total / Math.max(1, ...byClass.map(([, c]) => c.total))) * 100}%"></div>
              {#if counts.found > 0}
                <div class="bar-found" style="width: {(counts.found / Math.max(1, ...byClass.map(([, c]) => c.total))) * 100}%"></div>
              {/if}
            </div>
            <span class="count muted">{counts.found}/{counts.total}</span>
          </div>
        {/each}
      </div>
      <p class="legend muted">
        <span class="swatch found"></span> Found
        <span class="swatch"></span> Available
      </p>
    {/if}
  </section>

  <section class="card section accent-card">
    <h2>Per Lab</h2>
    <div class="labs">
      {#each labs as lab (lab.id)}
        {@const Icon = labIcon(lab.category)}
        <a class="lab-row" href="/lab/{lab.id}">
          <span class="lab-icon"><Icon size={16} /></span>
          <span class="lab-name">{lab.name}</span>
          <div class="bar-track slim">
            <div class="bar-found" style="width: {(lab.found / Math.max(1, lab.bugs)) * 100}%"></div>
          </div>
          <span class="count muted">{lab.found}/{lab.bugs} · {lab.earned} pts</span>
        </a>
      {/each}
    </div>
  </section>
{/if}

<style>
  .page-head {
    margin-bottom: 18px;
  }
  h1 {
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: 0;
  }
  .sub {
    font-size: 14px;
    margin: 2px 0 0;
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 12px;
    margin-bottom: 14px;
  }
  .stat {
    padding: 18px;
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .stat-icon {
    color: var(--accent);
    flex-shrink: 0;
  }
  .stat > div {
    display: flex;
    flex-direction: column;
  }
  .value {
    font-size: 24px;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.1;
  }
  .label {
    font-size: 12px;
  }
  .section {
    padding: 20px;
    margin-bottom: 14px;
  }
  .accent-card {
    border-left: 3px solid var(--accent);
  }
  h2 {
    font-size: 15px;
    font-weight: 650;
    margin: 0 0 16px;
  }
  .chart {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .row {
    display: grid;
    grid-template-columns: 210px 1fr 44px;
    gap: 12px;
    align-items: center;
  }
  .cwe {
    font-size: 12.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .bar-track {
    position: relative;
    height: 8px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    overflow: hidden;
  }
  .bar-track.slim {
    height: 6px;
  }
  .bar-fill {
    position: absolute;
    inset: 0 auto 0 0;
    background: var(--border);
    border-radius: 999px;
  }
  .bar-found {
    position: absolute;
    inset: 0 auto 0 0;
    background: var(--accent);
    border-radius: 999px;
  }
  .count {
    font-size: 12px;
    text-align: right;
  }
  .legend {
    font-size: 11.5px;
    margin: 14px 0 0;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .swatch {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--border);
    margin-left: 8px;
  }
  .swatch.found {
    background: var(--accent);
    margin-left: 0;
  }
  .labs {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .lab-row {
    display: grid;
    grid-template-columns: 30px 150px 1fr 120px;
    gap: 12px;
    align-items: center;
    color: var(--text);
    font-size: 13px;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
  }
  .lab-row:hover {
    background: var(--surface-2);
    text-decoration: none;
  }
  .lab-icon {
    width: 26px;
    height: 26px;
    border-radius: 7px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--accent);
  }
  .lab-name {
    font-weight: 550;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .block {
    height: 240px;
    animation: pulse 1.4s infinite ease-in-out;
  }
  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
