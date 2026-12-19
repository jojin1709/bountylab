<script lang="ts">
  import { RefreshCw, Search } from 'lucide-svelte';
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
</script>

<header class="page-head">
  <div>
    <h1>Library{#if settings.theme === 'xmas'} <span class="xmas-deco" aria-hidden="true">🎅🛷</span>{/if}</h1>
    <p class="muted sub">Hands-on security labs, scoped and scored like a real program.</p>
  </div>
  <button class="btn btn-pill" onclick={load} disabled={loading}>
    <RefreshCw size={14} />
    Refresh
  </button>
</header>

<div class="toolbar">
  <div class="search">
    <span class="search-icon"><Search size={16} /></span>
    <input class="input" placeholder="Search labs, companies, categories…" bind:value={query} />
  </div>
  <div class="filters">
    {#each ['all', 'easy', 'medium', 'hard'] as level (level)}
      <button
        class="filter"
        class:active={difficulty === level}
        onclick={() => (difficulty = level as typeof difficulty)}
      >
        {level === 'all' ? 'All' : level}
      </button>
    {/each}
    {#if categories.length > 1}
      <span class="filter-sep"></span>
      <select class="input category" bind:value={category} aria-label="Category">
        <option value="all">All Categories</option>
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
  <EmptyState icon="folder" title="Could not read the labs folder" text={loadError}>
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
  <EmptyState icon="search" title="No labs match" text="Try a different search or filter." />
{:else}
  <div class="grid">
    {#each filtered as lab (lab.id)}
      <LabCard {lab} labState={states[lab.id] ?? 'unknown'} onchange={load} />
    {/each}
  </div>
{/if}

<section class="card about-strip">
  <span class="about-icon">i</span>
  <div class="about-copy">
    <h3>About BountyLab</h3>
    <p class="muted">A free, open-source platform for ethical bug bounty practice.</p>
  </div>
  <a class="btn btn-pill" href="/about">Learn More →</a>
</section>

<style>
  .page-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 18px;
  }
  h1 {
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: 0;
  }
  .xmas-deco {
    font-size: 22px;
    vertical-align: middle;
    margin-left: 6px;
  }
  .sub {
    font-size: 14px;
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
    padding-left: 34px;
    border-radius: 999px;
  }
  .filters {
    display: flex;
    gap: 6px;
    align-items: center;
    flex-wrap: wrap;
  }
  .filter {
    font: inherit;
    font-size: 12.5px;
    text-transform: capitalize;
    padding: 7px 14px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-2);
    cursor: pointer;
  }
  .filter:hover {
    color: var(--text);
  }
  .filter.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .filter-sep {
    width: 1px;
    height: 18px;
    background: var(--border);
    margin: 0 4px;
  }
  .category {
    width: auto;
    padding: 7px 12px;
    font-size: 12.5px;
    border-radius: 999px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 14px;
  }
  .skeleton-card {
    height: 230px;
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
  .about-strip {
    margin-top: 18px;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px 18px;
  }
  .about-icon {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-ink);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    font-family: Georgia, serif;
    font-style: italic;
    flex-shrink: 0;
  }
  .about-copy {
    flex: 1;
  }
  .about-copy h3 {
    margin: 0;
    font-size: 14px;
  }
  .about-copy p {
    margin: 0;
    font-size: 13px;
  }
</style>
