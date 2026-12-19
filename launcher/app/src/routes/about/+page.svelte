<script lang="ts">
  import { BookOpen, Heart, Shield } from 'lucide-svelte';
</script>

<header class="page-head">
  <div>
    <h1>About</h1>
    <p class="muted sub">BountyLab v0.1.5</p>
  </div>
</header>

<div class="about">
  <section class="card section">
    <h2><Shield size={15} /> What this is</h2>
    <p>
      BountyLab runs realistic, intentionally vulnerable bug bounty programs on your own machine in
      Docker. Each lab is a fictional company with a scope, test accounts, bugs, hints and a
      writeup. Everything binds <code>127.0.0.1</code> only.
    </p>
  </section>

  <section class="card section">
    <h2><Heart size={15} /> Local-first</h2>
    <p class="muted">
      Your progress lives in <code>~/.bountylab/progress.json</code>. Nothing is sent anywhere:
      no accounts, no telemetry, no analytics.
    </p>
  </section>

  <section class="card section">
    <h2><BookOpen size={15} /> Open source</h2>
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
    font-size: 24px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: 0;
  }
  .sub {
    font-size: 13px;
    margin: 2px 0 0;
  }
  .about {
    max-width: 720px;
  }
  .section {
    padding: 20px;
    margin-bottom: 14px;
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
  code {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 1px 6px;
    font-size: 12.5px;
  }
</style>
