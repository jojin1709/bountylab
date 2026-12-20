<script lang="ts">
  import { asset, resolve } from '$app/paths';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
  const lab = $derived(data.lab);
</script>

<svelte:head>
  <title>{lab.name} — BountyLab</title>
  <meta name="description" content={lab.summary} />
</svelte:head>

<section class="page">
  <div class="wrap">
    <a class="back" href={resolve('/labs')}>← All labs</a>

    <header class="lab-head">
      <div>
        <div class="company mono">{lab.company}</div>
        <h1>{lab.name}</h1>
        <p class="sub">{lab.summary}</p>
        <div class="chips">
          <span class="chip {lab.difficulty}">{lab.difficulty}</span>
          <span class="chip">{lab.category}</span>
          <span class="chip">{lab.bugs.length} bugs · {lab.points} pts</span>
          {#if lab.source === 'community'}
            <span class="chip community">community · @{lab.author}</span>
          {:else}
            <span class="chip official">official</span>
          {/if}
        </div>
      </div>
      <img class="logo" src={asset('icon-512.png')} alt="" />
    </header>

    <div class="cols">
      <div>
        <h2>In scope</h2>
        <ul class="scope">
          {#each lab.scopeIn as url (url)}<li><code>{url}</code></li>{/each}
        </ul>

        {#if lab.scopeOut.length}
          <h2>Out of scope</h2>
          <ul class="scope out">
            {#each lab.scopeOut as entry (entry)}<li><code>{entry}</code></li>{/each}
          </ul>
        {/if}

        <h2>Hostnames</h2>
        <ul class="scope">
          {#each lab.hosts as host (host)}<li><code>{host}</code></li>{/each}
        </ul>

        <h2>Bug classes</h2>
        <table class="bugs">
          <thead><tr><th>CWE</th><th>Severity</th><th>Points</th></tr></thead>
          <tbody>
            {#each lab.bugs as bug (bug.id)}
              <tr><td><code>{bug.cwe}</code></td><td>{bug.severity}</td><td>{bug.points}</td></tr>
            {/each}
          </tbody>
        </table>
        <p class="muted note">Titles, flags and writeups stay hidden - find them in the app.</p>
      </div>

      <aside>
        <h2>Run it</h2>
        <div class="term">
          <div class="term-top">PowerShell</div>
          <pre>bountylab start {lab.id}
bountylab info {lab.id}
bountylab hint {lab.id}</pre>
        </div>

        {#if lab.accounts.length}
          <h2>Test accounts</h2>
          <ul class="scope">
            {#each lab.accounts as account (account.email)}
              <li><code>{account.email}</code> <span class="muted">{account.role}</span></li>
            {/each}
          </ul>
        {/if}

        <h2>Services</h2>
        <table class="bugs">
          <thead><tr><th>Service</th><th>Loopback</th></tr></thead>
          <tbody>
            {#each lab.services as service (service.name)}
              <tr>
                <td><code>{service.name}</code></td>
                <td>{service.port ? `127.0.0.1:${service.port}` : 'internal only'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </aside>
    </div>
  </div>
</section>

<style>
  .back {
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 12.5px;
    color: var(--muted);
  }
  .lab-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 24px;
    margin: 18px 0 40px;
  }
  .company {
    font-size: 12px;
    color: var(--muted);
    text-transform: uppercase;
  }
  h1 {
    font-size: clamp(34px, 4.2vw, 56px);
    font-weight: 500;
    letter-spacing: -0.02em;
    margin: 6px 0 10px;
    line-height: 1.05;
  }
  .sub {
    color: var(--muted);
    font-size: 16px;
    max-width: 52ch;
    margin: 0 0 14px;
  }
  .chips {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .chip.official {
    color: var(--easy);
    border-color: color-mix(in srgb, var(--easy) 40%, transparent);
  }
  .chip.community {
    color: var(--medium);
    border-color: color-mix(in srgb, var(--medium) 45%, transparent);
  }
  .logo {
    width: 110px;
    height: 110px;
    flex-shrink: 0;
  }
  .cols {
    display: grid;
    gap: 48px;
  }
  @media (min-width: 900px) {
    .cols {
      grid-template-columns: 1.2fr 1fr;
      align-items: start;
    }
  }
  h2 {
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 13px;
    font-weight: 500;
    color: var(--muted);
    margin: 28px 0 10px;
  }
  h2:first-child {
    margin-top: 0;
  }
  .scope {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .scope code {
    font-family: var(--mono);
    font-size: 12.5px;
    background: var(--chip);
    border-radius: 4px;
    padding: 2px 8px;
  }
  .scope.out code {
    color: var(--muted);
  }
  .bugs {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  .bugs th,
  .bugs td {
    border: 1px solid var(--line);
    padding: 6px 10px;
    text-align: left;
  }
  .bugs th {
    font-family: var(--mono);
    font-size: 11px;
    text-transform: uppercase;
    color: var(--muted);
    font-weight: 500;
  }
  .note {
    font-size: 12.5px;
    margin-top: 8px;
  }
  .term {
    background: var(--ink-2);
    border: 1px solid #000;
    border-radius: 6px;
    overflow: hidden;
  }
  .term-top {
    padding: 6px 12px;
    border-bottom: 1px solid #2c2c2c;
    color: #8a8884;
    font-family: var(--mono);
    text-transform: uppercase;
    font-size: 11px;
  }
  .term pre {
    margin: 0;
    padding: 12px 14px;
    color: #d9d6cf;
    font-family: var(--mono);
    font-size: 12.5px;
    line-height: 1.7;
    overflow-x: auto;
  }
</style>
