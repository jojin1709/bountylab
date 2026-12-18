<script lang="ts">
  import { CheckCircle2, X, XCircle } from 'lucide-svelte';
  import { toasts } from '$lib/state.svelte';

  function dismiss(id: number) {
    const index = toasts.findIndex((t) => t.id === id);
    if (index >= 0) toasts.splice(index, 1);
  }
</script>

<div class="toast-host" aria-live="polite">
  {#each toasts as t (t.id)}
    <div class="toast {t.kind}">
      {#if t.kind === 'ok'}
        <CheckCircle2 size={16} class="icon ok" />
      {:else}
        <XCircle size={16} class="icon error" />
      {/if}
      <span class="text">{t.text}</span>
      <button class="close" aria-label="Dismiss" onclick={() => dismiss(t.id)}>
        <X size={14} />
      </button>
    </div>
  {/each}
</div>

<style>
  .toast-host {
    position: fixed;
    right: 20px;
    bottom: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 100;
    max-width: 380px;
  }
  .toast {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--surface);
    border: 1px solid var(--border);
    box-shadow: var(--shadow);
    font-size: 13px;
    animation: slide-in 200ms ease-out;
  }
  .icon {
    flex-shrink: 0;
    margin-top: 2px;
  }
  .icon.ok {
    color: var(--easy);
  }
  .icon.error {
    color: var(--hard);
  }
  .text {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .close {
    background: none;
    border: none;
    color: var(--text-2);
    cursor: pointer;
    padding: 2px;
    border-radius: 4px;
  }
  .close:hover {
    color: var(--text);
  }
  @keyframes slide-in {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
