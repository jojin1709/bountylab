<script lang="ts">
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<svelte:head>
  <title>Labs — BountyLab</title>
</svelte:head>

<section class="wrap page">
  <h1>Labs</h1>
  <p class="muted lead">
    Every lab in this repository. Each one is a fake company with a scope page, vulnerable app,
    test accounts and bugs.
  </p>

  {#if data.labs.length === 0}
    <p class="muted">No labs found.</p>
  {:else}
    <div class="grid">
      {#each data.labs as lab (lab.id)}
        <article class="card lab">
          <div class="lab-head">
            <div>
              <div class="muted company">{lab.company}</div>
              <h2>{lab.name}</h2>
            </div>
            <span class="chip {lab.difficulty}">{lab.difficulty}</span>
          </div>
          <p class="summary muted">{lab.summary}</p>
          <div class="meta">
            <span class="chip">{lab.category}</span>
            <span class="chip">{lab.bugs} bugs · {lab.points} pts</span>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .page {
    padding-top: 40px;
    max-width: 980px;
  }
  h1 {
    font-size: 30px;
    margin: 0 0 4px;
  }
  .lead {
    margin: 0 0 24px;
    font-size: 14px;
    max-width: 560px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 14px;
  }
  .lab {
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .lab-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
  }
  .company {
    font-size: 11.5px;
  }
  h2 {
    margin: 2px 0 0;
    font-size: 17px;
  }
  .summary {
    margin: 0;
    font-size: 13px;
    flex: 1;
  }
  .meta {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
</style>
