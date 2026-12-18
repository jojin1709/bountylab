<script lang="ts">
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<svelte:head>
  <title>Labs — BountyLab</title>
</svelte:head>

<section class="page">
  <div class="wrap">
    <div class="page-head">
      <h1>Labs</h1>
      <p class="sub">
        Every lab in this repository, generated from its <code>lab.yml</code>. Each one is a fake
        company with a scope page, vulnerable app, test accounts and bugs.
      </p>
    </div>

    {#if data.labs.length === 0}
      <p class="muted">No labs found.</p>
    {:else}
      <div class="grid">
        {#each data.labs as lab (lab.id)}
          <article class="lab">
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
              <span class="chip">{lab.bugs} bugs</span>
              <span class="chip">{lab.points} pts</span>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </div>
</section>
