<script lang="ts">
  import type { LabSummary } from '$lib/api';
  import DifficultyBadge from './DifficultyBadge.svelte';
  import ProgressRing from './ProgressRing.svelte';

  let { lab, state = 'unknown' }: { lab: LabSummary; state?: string } = $props();
</script>

<a class="card lab-card" href="/lab/{lab.id}">
  <div class="top">
    <div class="names">
      <div class="company muted">{lab.company}</div>
      <h3>{lab.name}</h3>
    </div>
    <div class="right">
      {#if state === 'running'}
        <span class="chip running">● running</span>
      {:else if state === 'stopped' || state === 'degraded'}
        <span class="chip">{state}</span>
      {/if}
      <ProgressRing
        value={lab.found}
        max={lab.bugs}
        label="{lab.found}/{lab.bugs} bugs found"
      />
    </div>
  </div>
  <p class="summary">{lab.summary}</p>
  <div class="meta">
    <DifficultyBadge difficulty={lab.difficulty} />
    <span class="chip">{lab.category}</span>
    <span class="chip">{lab.bugs} {lab.bugs === 1 ? 'bug' : 'bugs'} · {lab.points} pts</span>
    {#if lab.source === 'community'}
      <span class="chip community" title="Community-contributed lab">
        community{lab.author ? ` · @${lab.author}` : ''}
      </span>
    {:else}
      <span class="chip official">official</span>
    {/if}
  </div>
</a>

<style>
  .lab-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px;
    color: var(--text);
    text-decoration: none;
    transition:
      transform 150ms ease-out,
      box-shadow 150ms ease-out;
  }
  .lab-card:hover {
    text-decoration: none;
    transform: translateY(-1px);
    box-shadow:
      0 1px 2px rgba(0, 0, 0, 0.06),
      0 12px 28px rgba(0, 0, 0, 0.1);
  }
  .top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }
  .company {
    font-size: 11.5px;
    margin-bottom: 2px;
  }
  .right {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .running {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
  }
  h3 {
    margin: 0;
    font-size: 17px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }
  .summary {
    margin: 0;
    font-size: 13px;
    color: var(--text-2);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    min-height: 39px;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }
  .official {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
  }
  .community {
    color: var(--medium);
    border-color: color-mix(in srgb, var(--medium) 45%, transparent);
  }
</style>
