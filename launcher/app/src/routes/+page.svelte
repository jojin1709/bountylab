<script lang="ts">
  import { onMount } from 'svelte';
  import { FolderOpen, FlaskConical, RefreshCw, Search } from 'lucide-svelte';
  import { api, type LabSummary } from '$lib/api';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import LabCard from '$lib/components/LabCard.svelte';
  import { errorText, settings, setLabsDir, toast } from '$lib/state.svelte';

  let labs = $state<LabSummary[]>([]);
  let states = $state<Record<string, string>>({});
  let loading = $state(true);
  let loadError = $state<string | null>(null);
  let query = $state('');
  let difficulty = $state<'all' | 'easy' | 'medium' | 'hard'>('all');
  let category = $state('all');
  let dirInput = $state('');

  const categories = $derived([...new Set(labs.map((l) => l.category))].sort());
  const filtered = $derived(
    labs.filter(
      (l) =>
        (difficulty === 'all' || l.difficulty === difficulty) &&
        (category === 'all' || l.category === category) &&
        (query.trim() === '' ||
          `${l.name} ${l.company} ${l.category} ${l.summary}`
            .toLowerCase()
            .includes(query.trim().toLowerCase()))
    )
  );
  const totalFound = $derived(labs.reduce((n, l) => n + l.found, 0));
  const totalBugs = $derived(labs.reduce((n, l) => n + l.bugs, 0));
  const totalPoints = $derived(labs.reduce((n, l) => n + l.earned, 0));

  async function load() {
    if (!settings.labsDir) return;
    loading = true;
    loadError = null;
    try {
      const list = await api.listLabs(settings.labsDir);
      labs = list;
      // Per-lab container state (shown on the cards).
      const entries = await Promise.all(
        list.map(async (lab) => [lab.id, await api.labState(lab.id).catch(() => 'unknown')] as const)
      );
      states = Object.fromEntries(entries);
    } catch (error) {
      loadError = errorText(error);
      labs = [];
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    // Re-load whenever the labs folder changes.
    const dir = settings.labsDir;
    if (settings.loaded && dir) {
      dirInput = dir;
      load();
    }
  });

  function saveDir(event: SubmitEvent) {
    event.preventDefault();
    if (dirInput.trim()) {
      setLabsDir(dirInput.trim());
      toast('ok', 'labs folder updated');
    }
  }

  onMount(() => {
    // nothing: the effect above loads once settings are ready
  });
</script>

<header class="page-head">
  <div>
    <h1>Library</h1>
    <p class="muted sub">
      {labs.length} lab(s) · {totalFound}/{totalBugs} bugs found · {totalPoints} points earned
    </p>
  </div>
  <button class="btn" onclick={load} disabled={loading}>
    <RefreshCw size={14} />
    Refresh
  </button>
</header>

<div class="toolbar">
  <div class="search">
    <span class="search-icon"><Search size={15} /></span>
    <input
      class="input"
      placeholder="Search labs, companies, categories…"
      bind:value={query}
    />
  </div>
  <div class="filters">
    {#each ['all', 'easy', 'medium', 'hard'] as level (level)}
      <button
        class="filter"
        class:active={difficulty === level}
        onclick={() => (difficulty = level as typeof difficulty)}
      >
        {level}
      </button>
    {/each}
    {#if categories.length > 1}
      <select class="input category" bind:value={category}>
        <option value="all">all categories</option>
        {#each categories as c (c)}
          <option value={c}>{c}</option>
        {/each}
      </select>
    {/if}
  </div>
</div>

{#if loading}
  <div class="grid">
    {#each [1, 2, 3] as n (n)}
      <div class="card skeleton-card"></div>
    {/each}
  </div>
{:else if loadError}
  <EmptyState
    icon="folder"
    title="Could not read the labs folder"
    text={loadError}
  >
    <form class="dir-form" onsubmit={saveDir}>
      <input class="input" bind:value={dirInput} placeholder="Path to the labs folder" />
      <button class="btn btn-primary" type="submit">Use this folder</button>
    </form>
  </EmptyState>
{:else if labs.length === 0}
  <EmptyState
    icon="flask"
    title="No labs in this folder"
    text="Point BountyLab at a folder containing lab directories, or update to download the published labs."
  >
    <form class="dir-form" onsubmit={saveDir}>
      <input class="input" bind:value={dirInput} placeholder="Path to the labs folder" />
      <button class="btn btn-primary" type="submit">Use this folder</button>
    </form>
  </EmptyState>
{:else if filtered.length === 0}
  <EmptyState
    icon="search"
    title="No labs match"
    text="Try a different search or filter."
  />
{:else}
  <div class="grid">
    {#each filtered as lab (lab.id)}
      <LabCard {lab} state={states[lab.id] ?? 'unknown'} />
    {/each}
  </div>
{/if}

<style>
  .page-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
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
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    margin-bottom: 18px;
  }
  .search {
    position: relative;
    flex: 1;
    min-width: 220px;
    max-width: 380px;
  }
  .search-icon {
    position: absolute;
    left: 11px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--text-2);
    pointer-events: none;
  }
  .search :global(.input) {
    padding-left: 32px;
  }
  .filters {
    display: flex;
    gap: 4px;
    align-items: center;
  }
  .filter {
    font: inherit;
    font-size: 12.5px;
    text-transform: capitalize;
    padding: 6px 12px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-2);
    cursor: pointer;
  }
  .filter.active {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .category {
    width: auto;
    margin-left: 6px;
    padding: 6px 10px;
    font-size: 12.5px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 14px;
  }
  .skeleton-card {
    height: 170px;
    animation: pulse 1.4s infinite ease-in-out;
  }
  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
  .dir-form {
    display: flex;
    gap: 8px;
    width: min(520px, 80vw);
  }
</style>
