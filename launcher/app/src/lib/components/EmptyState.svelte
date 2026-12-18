<script lang="ts">
  import { ChartColumn, FlaskConical, FolderOpen, Lock, Search } from 'lucide-svelte';
  import type { Snippet } from 'svelte';

  export type EmptyIcon = 'folder' | 'flask' | 'search' | 'chart' | 'lock';

  let {
    icon,
    title,
    text,
    children
  }: {
    icon?: EmptyIcon;
    title: string;
    text?: string;
    children?: Snippet;
  } = $props();

  const icons = {
    folder: FolderOpen,
    flask: FlaskConical,
    search: Search,
    chart: ChartColumn,
    lock: Lock
  };
</script>

<div class="empty">
  {#if icon}
    {@const Icon = icons[icon]}
    <div class="icon">
      <Icon size={28} />
    </div>
  {/if}
  <h3>{title}</h3>
  {#if text}<p class="muted">{text}</p>{/if}
  {#if children}
    <div class="actions">{@render children()}</div>
  {/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 48px 24px;
    border: 1px dashed var(--border);
    border-radius: var(--radius);
    color: var(--text);
  }
  .icon {
    color: var(--text-2);
    margin-bottom: 8px;
  }
  h3 {
    font-size: 15px;
    margin: 0 0 4px;
  }
  p {
    font-size: 13px;
    margin: 0;
    max-width: 460px;
    overflow-wrap: anywhere;
  }
  .actions {
    margin-top: 16px;
  }
</style>
