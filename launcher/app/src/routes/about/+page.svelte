<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { ExternalLink, FileText, Folder, Info, Link, User } from 'lucide-svelte';
  import { errorText, toast } from '$lib/state.svelte';

  function open(url: string) {
    openUrl(url).catch((e: unknown) => toast('error', errorText(e)));
  }
</script>

<header class="page-head">
  <div>
    <h1>About</h1>
    <p class="muted sub">BountyLab v0.1.11 — Hands-on security labs, scoped and scored like a real program.</p>
  </div>
</header>

<div class="about">
  <section class="card section intro">
    <img class="logo" src="/icon.png" alt="BountyLab" />
    <div>
      <h2><Info size={15} /> What this is</h2>
      <p class="muted">
        BountyLab runs realistic, intentionally vulnerable bug bounty programs on your own machine
        in Docker. Each lab is a fictional company with a scope, test accounts, bugs, hints and a
        writeup. Everything runs on <code>127.0.0.1</code> only.
      </p>
    </div>
  </section>

  <section class="card section">
    <h2><User size={15} /> Developer</h2>
    <p class="muted">
      Built by <strong>JOJIN JOHN</strong>.
    </p>
    <p class="muted why">
      Why: practicing real bug bounty workflows is expensive and gated. You need a program that
      lets you in, a target you are allowed to attack, and a safe place to make mistakes. BountyLab
      is a free, local sandbox with the same shape as a real program (scope, accounts, hints,
      flags, reports), so anyone can practice the whole loop on their own machine.
    </p>
    <div class="row">
      <button class="btn" onclick={() => open('https://www.linkedin.com/in/jojin-john/')}>
        LinkedIn <ExternalLink size={12} />
      </button>
      <button class="btn" onclick={() => open('https://github.com/jojin1709')}>
        GitHub <ExternalLink size={12} />
      </button>
    </div>
  </section>

  <section class="card section">
    <h2><Folder size={15} /> Local first</h2>
    <p class="muted">
      Your progress lives in <code>~/.bountylab/progress.json</code>. Nothing is sent anywhere: no
      accounts, no telemetry, no analytics.
    </p>
  </section>

  <section class="card section">
    <h2><FileText size={15} /> Privacy &amp; terms</h2>
    <ul class="legal">
      <li><a href="/policy/privacy">Privacy policy</a><span class="muted">what is (not) collected</span></li>
      <li><a href="/policy/terms">Terms of use</a><span class="muted">warranty, liability, acceptable use</span></li>
      <li>
        <a href="https://github.com/jojin1709/bountylab/blob/main/DISCLAIMER.md">Disclaimer</a>
        <span class="muted">no warranty, no liability</span>
      </li>
    </ul>
  </section>

  <section class="card section">
    <h2><Link size={15} /> Open source</h2>
    <p class="muted">
      The launcher is MIT licensed; the labs are for educational use.
      <a href="https://github.com/jojin1709/bountylab">github.com/jojin1709/bountylab</a>
    </p>
  </section>
</div>

<style>
  .page-head {
    margin-bottom: 18px;
  }
  h1 {
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: 0;
  }
  .sub {
    font-size: 14px;
    margin: 2px 0 0;
  }
  .about {
    max-width: 760px;
  }
  .section {
    padding: 20px;
    margin-bottom: 14px;
  }
  .intro {
    display: flex;
    gap: 20px;
    align-items: flex-start;
  }
  .logo {
    width: 96px;
    height: 96px;
    flex-shrink: 0;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 14px;
    font-weight: 650;
    margin: 0 0 8px;
  }
  p {
    margin: 0;
    font-size: 13.5px;
  }
  .why {
    margin-top: 8px;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-top: 12px;
    flex-wrap: wrap;
  }
  .legal {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .legal li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    font-size: 13.5px;
  }
  .legal .muted {
    font-size: 12.5px;
  }
  code {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 1px 6px;
    font-size: 12.5px;
    color: var(--accent);
  }
</style>
