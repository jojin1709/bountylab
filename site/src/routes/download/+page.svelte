<svelte:head>
  <title>Download — BountyLab</title>
</svelte:head>

<section class="wrap page">
  <h1>Download</h1>
  <p class="muted lead">
    BountyLab is open source. Grab the launcher from GitHub, or get the published labs from the
    signed index.
  </p>

  <div class="cards">
    <a class="card option" href="https://github.com/jojin1709/bountylab/releases">
      <h2>Binaries & labs</h2>
      <p class="muted">GitHub Releases (launcher builds and the signed lab index).</p>
      <span class="go">Open releases →</span>
    </a>
    <a class="card option" href="https://github.com/jojin1709/bountylab">
      <h2>Source</h2>
      <p class="muted">Clone the repository and build with cargo / pnpm.</p>
      <span class="go">github.com/jojin1709/bountylab →</span>
    </a>
  </div>

  <h2>Get the latest labs</h2>
  <p class="muted">
    The CLI and app download labs from the signed index (the signature is verified first):
  </p>
  <pre><code>bountylab update</code></pre>

  <h2>Build from source</h2>
  <pre><code>git clone https://github.com/jojin1709/bountylab
cd bountylab/launcher
cargo build --release        # CLI: target/release/bountylab

cd app
pnpm install
pnpm tauri build            # desktop app installer</code></pre>
</section>

<style>
  .page {
    padding-top: 40px;
    max-width: 820px;
  }
  h1 {
    font-size: 30px;
    margin: 0 0 4px;
  }
  .lead {
    margin: 0 0 24px;
    font-size: 14px;
  }
  h2 {
    font-size: 17px;
    margin: 28px 0 8px;
  }
  p {
    font-size: 14px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 14px;
  }
  .option {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--text);
  }
  .option:hover {
    text-decoration: none;
    border-color: var(--accent);
  }
  .option h2 {
    margin: 0;
    font-size: 16px;
  }
  .option p {
    margin: 0;
    flex: 1;
    font-size: 13px;
  }
  .go {
    color: var(--accent);
    font-size: 13px;
    font-weight: 500;
  }
</style>
