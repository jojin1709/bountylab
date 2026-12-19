<script lang="ts">
  import { page } from '$app/state';
  import { ArrowLeft, Copy } from 'lucide-svelte';
  import { api } from '$lib/api';
  import { copy, errorText, toast } from '$lib/state.svelte';

  const kind = $derived(page.params.kind ?? 'privacy');
  const title = $derived(kind === 'terms' ? 'Terms of use' : 'Privacy policy');
  let text = $state('');

  $effect(() => {
    const load = kind === 'terms' ? api.termsOfUse : api.privacyPolicy;
    load()
      .then((value) => (text = value))
      .catch((error: unknown) => toast('error', errorText(error)));
  });
</script>

<a class="back" href="/about"><ArrowLeft size={14} /> About</a>

<header class="page-head">
  <h1>{title}</h1>
  <button class="btn" onclick={() => copy(text)} disabled={!text}>
    <Copy size={13} /> Copy
  </button>
</header>

<pre class="policy">{text}</pre>

<style>
  .back {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    color: var(--text-2);
    margin-bottom: 14px;
  }
  .page-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    margin-bottom: 14px;
  }
  h1 {
    font-size: 26px;
    letter-spacing: -0.02em;
    margin: 0;
  }
  .policy {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 22px;
    font-size: 12.5px;
    line-height: 1.7;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    max-width: 860px;
    margin: 0;
  }
</style>
