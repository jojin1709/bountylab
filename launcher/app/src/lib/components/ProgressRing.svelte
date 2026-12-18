<script lang="ts">
  let {
    value,
    max = 100,
    size = 44,
    label = ''
  }: { value: number; max?: number; size?: number; label?: string } = $props();

  const radius = $derived((size - 8) / 2);
  const circumference = $derived(2 * Math.PI * radius);
  const fraction = $derived(max > 0 ? Math.min(1, value / max) : 0);
  const offset = $derived(circumference * (1 - fraction));
</script>

<div class="ring" style="width: {size}px; height: {size}px" title={label}>
  <svg width={size} height={size} viewBox="0 0 {size} {size}">
    <circle
      class="track"
      cx={size / 2}
      cy={size / 2}
      r={radius}
      fill="none"
      stroke-width="4"
    />
    <circle
      class="fill"
      cx={size / 2}
      cy={size / 2}
      r={radius}
      fill="none"
      stroke-width="4"
      stroke-linecap="round"
      stroke-dasharray={circumference}
      stroke-dashoffset={offset}
      transform="rotate(-90 {size / 2} {size / 2})"
    />
  </svg>
  <span class="label">{Math.round(fraction * 100)}%</span>
</div>

<style>
  .ring {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  svg {
    position: absolute;
    inset: 0;
  }
  .track {
    stroke: var(--border);
  }
  .fill {
    stroke: var(--accent);
    transition: stroke-dashoffset 250ms ease-out;
  }
  .label {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-2);
  }
</style>
