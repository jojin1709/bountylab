<script lang="ts">
  import { goto } from '$app/navigation';
  import {
    Bug,
    CreditCard,
    FileText,
    FlaskConical,
    Play,
    ShoppingCart,
    Square,
    Star
  } from 'lucide-svelte';
  import { api, type LabSummary } from '$lib/api';
  import { errorText, settings, toast } from '$lib/state.svelte';
  import DifficultyBadge from './DifficultyBadge.svelte';

  let {
    lab,
    labState = 'unknown',
    onchange
  }: { lab: LabSummary; labState?: string; onchange?: () => void } = $props();

  let busy = $state(false);
  const running = $derived(labState === 'running');
  const Icon = $derived(
    lab.category === 'fintech'
      ? CreditCard
      : lab.category === 'ecommerce'
        ? ShoppingCart
        : lab.category === 'web'
          ? FileText
          : FlaskConical
  );

  function open() {
    goto(`/lab/${lab.id}`);
  }

  async function toggle(event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    busy = true;
    try {
      if (running) {
        toast('ok', await api.stopLab(lab.id));
      } else {
        await api.startLab(settings.labsDir, lab.id);
        toast('ok', `'${lab.name}' started`);
      }
      onchange?.();
    } catch (error) {
      toast('error', errorText(error));
    } finally {
      busy = false;
    }
  }
</script>

<div
  class="lab-card {lab.difficulty}"
  role="link"
  tabindex="0"
  onclick={open}
  onkeydown={(event) => {
    if (event.key === 'Enter') open();
  }}
>
  <div class="top">
    <span class="lab-icon"><Icon size={18} /></span>
    <DifficultyBadge difficulty={lab.difficulty} />
  </div>

  <h3>{lab.name}</h3>
  <p class="summary">{lab.summary}</p>

  <div class="divider"></div>

  <div class="stats">
    <span><Bug size={14} /> {lab.found} / {lab.bugs} bugs</span>
    <span class="sep"></span>
    <span><Star size={14} class="star" /> {lab.points} pts</span>
  </div>

  <div class="bottom">
    <span class="chip">{lab.category}</span>
    <button class="btn btn-primary start" onclick={toggle} disabled={busy}>
      {#if running}
        <Square size={12} /> Stop
      {:else}
        <Play size={12} /> Start Lab
      {/if}
    </button>
  </div>
</div>

<style>
  .lab-card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-left: 3px solid var(--accent);
    border-radius: var(--radius);
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    cursor: pointer;
    transition: border-color 150ms ease-out, transform 150ms ease-out;
    min-height: 230px;
  }
  .lab-card:hover {
    transform: translateY(-1px);
  }
  .lab-card.easy {
    border-left-color: var(--easy);
  }
  .lab-card.medium {
    border-left-color: var(--medium);
  }
  .lab-card.hard {
    border-left-color: var(--hard);
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
  }
  .lab-icon {
    width: 40px;
    height: 40px;
    border-radius: 10px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text);
  }
  h3 {
    margin: 4px 0 0;
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }
  .summary {
    margin: 0;
    font-size: 13px;
    color: var(--text-2);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    flex: 1;
    min-height: 39px;
  }
  .divider {
    border-top: 1px solid var(--border);
    margin: 2px 0;
  }
  .stats {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 13px;
    color: var(--text);
  }
  .stats span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .sep {
    width: 1px;
    height: 14px;
    background: var(--border);
  }
  .star {
    color: var(--accent);
  }
  .bottom {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
  }
  .start {
    padding: 8px 16px;
  }
</style>
