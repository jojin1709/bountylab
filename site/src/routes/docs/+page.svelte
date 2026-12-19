<script lang="ts">
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<svelte:head>
  <title>Docs — BountyLab</title>
</svelte:head>

<section class="page">
  <div class="wrap">
    <div class="page-head">
      <h1>Docs</h1>
      <p class="sub">
        Rendered straight from the repository's <code>docs/</code> folder, so it always
        matches the source.
      </p>
    </div>

    <nav class="doc-index">
      {#each data.docs as doc (doc.slug)}
        <a class="chip" href="#{doc.slug}">{doc.title}</a>
      {/each}
      <a class="chip" href="https://github.com/jojin1709/bountylab/tree/main/docs">all docs on GitHub</a>
    </nav>

    {#each data.docs as doc (doc.slug)}
      <article class="doc" id={doc.slug}>
        <div class="doc-body prose">
          <!-- docs/ is our own trusted markdown -->
          {@html doc.html}
        </div>
      </article>
    {/each}
  </div>
</section>

<style>
  .page {
    padding-top: 130px;
    padding-bottom: 80px;
  }
  .page-head {
    margin-bottom: 28px;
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
    font-size: 17px;
    margin-top: 18px;
    max-width: 52ch;
  }
  .doc-index {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 48px;
  }
  .doc {
    border-top: 1px solid var(--line);
    padding: 40px 0;
  }
  .doc-body {
    max-width: 760px;
  }
  .doc-body :global(h1) {
    font-size: 28px;
    font-weight: 500;
    letter-spacing: -0.02em;
    margin: 0 0 16px;
  }
  .doc-body :global(h2) {
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 14px;
    font-weight: 500;
    color: var(--muted);
    margin: 32px 0 10px;
  }
  .doc-body :global(h3) {
    font-size: 15px;
    margin: 22px 0 6px;
  }
  .doc-body :global(p),
  .doc-body :global(li) {
    font-size: 14.5px;
  }
  .doc-body :global(ul),
  .doc-body :global(ol) {
    padding-left: 22px;
  }
  .doc-body :global(table) {
    border-collapse: collapse;
    font-size: 13.5px;
    margin: 12px 0;
  }
  .doc-body :global(th),
  .doc-body :global(td) {
    border: 1px solid var(--line);
    padding: 6px 10px;
    text-align: left;
  }
  .doc-body :global(pre) {
    background: var(--ink-2);
    color: #d9d6cf;
    border: 1px solid #000;
    border-radius: 6px;
    padding: 14px 16px;
    overflow-x: auto;
    font-size: 12.5px;
  }
  .doc-body :global(code) {
    font-family: var(--mono);
    font-size: 0.92em;
  }
  .doc-body :global(:not(pre) > code) {
    background: var(--chip);
    border-radius: 4px;
    padding: 1px 6px;
  }
  .doc-body :global(a) {
    text-decoration: underline;
    text-underline-offset: 2px;
  }
</style>
