<script lang="ts">
  import { resolve } from '$app/paths';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  let filter = $state<'all' | 'official' | 'community'>('all');
  const filtered = $derived(
    data.labs.filter((lab) => filter === 'all' || lab.source === filter)
  );
  const communityCount = $derived(data.labs.filter((lab) => lab.source === 'community').length);
</script>

<svelte:head>
  <title>Labs — BountyLab</title>
</svelte:head>

<section class="page">
  <div class="wrap">
    <div class="page-head">
      <h1>Labs</h1>
      <p class="sub">
        Every lab in this repository, generated from its <code>lab.yml</code>. Each one is a
        fictional company with a scope page, vulnerable app, test accounts and bugs.
      </p>
    </div>

    <div class="filters">
      {#each [['all', 'All'], ['official', 'Official'], ['community', 'Community']] as [value, label] (value)}
        <button
          class="filter"
          class:active={filter === value}
          onclick={() => (filter = value as typeof filter)}
        >
          {label}{value === 'community' && communityCount ? ` (${communityCount})` : ''}
        </button>
      {/each}
      <a class="contribute" href="https://github.com/jojin1709/bountylab/blob/main/CONTRIBUTING.md">
        Contribute a lab →
      </a>
    </div>

    {#if filtered.length === 0}
      <p class="muted">No labs here yet.</p>
    {:else}
      <div class="grid">
        {#each filtered as lab (lab.id)}
          <a class="lab" href={resolve('/labs/[id]', { id: lab.id })}>
            <div class="lab-head">
              <div>
                <div class="lab-company">{lab.company}</div>
                <h2>{lab.name}</h2>
              </div>
              <span class="chip {lab.difficulty}">{lab.difficulty}</span>
            </div>
            <p class="summary">{lab.summary}</p>
            <div class="lab-meta">
              <span class="chip">{lab.category}</span>
              <span class="chip">{lab.bugs.length} bugs</span>
              <span class="chip">{lab.points} pts</span>
              {#if lab.source === 'community'}
                <span class="chip community">community{lab.author ? ` · @${lab.author}` : ''}</span>
              {:else}
                <span class="chip official">official</span>
              {/if}
            </div>
          </a>
        {/each}
      </div>
    {/if}
  </div>
</section>

<style>
  .page {
    padding-top: 130px;
    padding-bottom: 100px;
  }
  .page-head {
    margin-bottom: 24px;
  }
  h1 {
    font-size: clamp(34px, 4.2vw, 56px);
    font-weight: 500;
    letter-spacing: -0.02em;
    line-height: 1.05;
    margin: 0;
  }
  .sub {
    color: var(--muted);
    font-size: 16px;
    max-width: 56ch;
    margin-top: 16px;
  }
  .filters {
    display: flex;
    gap: 6px;
    align-items: center;
    flex-wrap: wrap;
    margin-bottom: 24px;
  }
  .filter {
    font: inherit;
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 12px;
    padding: 6px 14px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--muted);
    cursor: pointer;
  }
  .filter.active {
    background: var(--ink);
    border-color: var(--ink);
    color: var(--paper);
  }
  .contribute {
    margin-left: auto;
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 12px;
  }
  .grid {
    display: grid;
    gap: 1px;
    background: var(--line);
    border: 1px solid var(--line);
  }
  @media (min-width: 760px) {
    .grid {
      grid-template-columns: 1fr 1fr;
    }
  }
  .lab {
    background: var(--paper);
    padding: 28px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 210px;
    transition: background 0.2s;
    color: var(--ink);
  }
  .lab:hover {
    background: #eae7df;
    text-decoration: none;
  }
  :root[data-theme='dark'] .lab:hover {
    background: #171717;
  }
  .lab-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
  }
  .lab-company {
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 11px;
    color: var(--muted);
  }
  h2 {
    font-size: 22px;
    font-weight: 500;
    letter-spacing: -0.02em;
    margin: 4px 0 0;
  }
  .summary {
    color: var(--muted);
    font-size: 14px;
    flex: 1;
    margin: 0;
  }
  .lab-meta {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .chip.official {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
  }
  .chip.community {
    color: var(--medium);
    border-color: color-mix(in srgb, var(--medium) 45%, transparent);
  }
</style>
