<script lang="ts">
  import type { Difficulty } from '$lib/api';

  let { difficulty }: { difficulty: Difficulty } = $props();
</script>

<span class="badge {difficulty}">{difficulty}</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid;
  }
  .easy {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 35%, transparent);
    background: color-mix(in srgb, var(--easy) 10%, transparent);
  }
  .medium {
    color: var(--medium);
    border-color: color-mix(in srgb, var(--medium) 35%, transparent);
    background: color-mix(in srgb, var(--medium) 10%, transparent);
  }
  .hard {
    color: var(--hard);
    border-color: color-mix(in srgb, var(--hard) 35%, transparent);
    background: color-mix(in srgb, var(--hard) 10%, transparent);
  }
</style>
