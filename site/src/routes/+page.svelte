<script lang="ts">
  import { base } from '$app/paths';
</script>

<svelte:head>
  <title>BountyLab — practice bug bounties locally</title>
  <meta
    name="description"
    content="BountyLab runs realistic, intentionally vulnerable fake bug bounty programs on your own machine in Docker."
  />
</svelte:head>

<section class="hero">
  <div class="wrap">
    <span class="chip">open-source · local-first · Docker</span>
    <h1>Practice bug bounties<br /><span class="accent">without the internet.</span></h1>
    <p class="lead">
      BountyLab runs realistic, intentionally vulnerable fake bug bounty programs on your own
      machine. Each lab is a fictional company with a scope page, a vulnerable web app and API,
      test accounts, hints, flags and a writeup. Everything binds <code>127.0.0.1</code> only.
    </p>
    <div class="cta">
      <a class="btn btn-primary" href="{base}/labs">Browse labs</a>
      <a class="btn" href="{base}/download">Get started</a>
    </div>
  </div>
</section>

<section class="wrap features">
  <div class="card feature">
    <h3>Realistic programs</h3>
    <p class="muted">
      Scope pages, severity tables, test accounts and subtle, chainable bugs (IDOR, JWT confusion,
      race conditions, account takeover) built from scratch.
    </p>
  </div>
  <div class="card feature">
    <h3>Learn by doing</h3>
    <p class="muted">
      Hints revealed one at a time, SHA-256 verified flags, points and progress tracking, and a
      writeup that unlocks when you finish.
    </p>
  </div>
  <div class="card feature">
    <h3>Safe by design</h3>
    <p class="muted">
      Every port is forced to loopback. The launcher refuses compose files that publish on
      <code>0.0.0.0</code> and never runs arbitrary shell from lab files.
    </p>
  </div>
</section>

<section class="wrap quickstart">
  <h2>Quick start</h2>
  <pre><code>git clone https://github.com/jojin1709/bountylab
cd bountylab
cd launcher && cargo build --release

./target/release/bountylab doctor     # check Docker + ports
./target/release/bountylab list       # see the labs
./target/release/bountylab start paynest
./target/release/bountylab info paynest</code></pre>
  <p class="muted">
    Open the printed URL in Burp Suite or a browser and start hunting. The desktop app lives in
    <code>launcher/app</code>.
  </p>
</section>

<style>
  .hero {
    padding: 72px 0 40px;
    text-align: center;
  }
  .hero h1 {
    font-size: clamp(36px, 6vw, 56px);
    line-height: 1.08;
    margin: 18px auto 16px;
    max-width: 720px;
    font-weight: 700;
  }
  .accent {
    color: var(--accent);
  }
  .lead {
    max-width: 640px;
    margin: 0 auto;
    color: var(--text-2);
    font-size: 16px;
  }
  .cta {
    display: flex;
    gap: 10px;
    justify-content: center;
    margin-top: 26px;
  }
  .features {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 14px;
    padding-top: 20px;
  }
  .feature {
    padding: 20px;
  }
  .feature h3 {
    margin: 0 0 6px;
    font-size: 15px;
  }
  .feature p {
    margin: 0;
    font-size: 13.5px;
  }
  .quickstart {
    padding-top: 40px;
    max-width: 760px;
  }
  .quickstart h2 {
    font-size: 20px;
    margin: 0 0 12px;
  }
</style>
