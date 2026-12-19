<script lang="ts">
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<svelte:head>
  <title>Privacy policy — BountyLab</title>
</svelte:head>

<section class="page">
  <div class="wrap">
    <div class="prose policy">
      {@html data.html}
    </div>
  </div>
</section>

<style>
  .page {
    padding: 130px 0 80px;
  }
  .policy {
    max-width: 760px;
  }
  .policy :global(h1) {
    font-size: clamp(30px, 3.5vw, 44px);
    font-weight: 500;
    letter-spacing: -0.02em;
    margin: 0 0 20px;
  }
  .policy :global(h2) {
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 14px;
    font-weight: 500;
    color: var(--muted);
    margin: 30px 0 10px;
  }
  .policy :global(p),
  .policy :global(li) {
    font-size: 14.5px;
  }
  .policy :global(ul) {
    padding-left: 22px;
  }
  .policy :global(table) {
    border-collapse: collapse;
    font-size: 13.5px;
    margin: 12px 0;
  }
  .policy :global(th),
  .policy :global(td) {
    border: 1px solid var(--line);
    padding: 6px 10px;
    text-align: left;
  }
  .policy :global(code) {
    font-family: var(--mono);
    font-size: 0.9em;
    background: var(--chip);
    border-radius: 4px;
    padding: 1px 6px;
  }
  .policy :global(a) {
    text-decoration: underline;
    text-underline-offset: 2px;
  }
</style>
