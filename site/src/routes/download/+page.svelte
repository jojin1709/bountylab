<svelte:head>
  <title>Download — BountyLab</title>
</svelte:head>

<section class="page">
  <div class="wrap">
    <div class="page-head">
      <h1>Download</h1>
      <p class="sub">
        BountyLab is open source. Grab the launcher from GitHub, or pull the published labs from
        the signed index.
      </p>
    </div>

    <div class="cards">
      <a class="option" href="https://github.com/jojin1709/bountylab/releases">
        <h2>Binaries & labs</h2>
        <p>GitHub Releases: the Windows installer, the CLI and the signed lab index.</p>
        <span class="go">Open releases</span>
      </a>
      <a class="option" href="https://github.com/jojin1709/bountylab">
        <h2>Source</h2>
        <p>Clone the repository and build with cargo / pnpm.</p>
        <span class="go">github.com/jojin1709/bountylab</span>
      </a>
    </div>

    <div class="prose">
      <h2>Get the latest labs</h2>
      <p>The CLI and app download labs from the signed index (the signature is verified first):</p>
      <div class="term">
        <div class="term-top">PowerShell</div>
        <pre>bountylab update</pre>
      </div>

      <h2>Build from source</h2>
      <div class="term">
        <div class="term-top">PowerShell</div>
        <pre>git clone https://github.com/jojin1709/bountylab
cd bountylab\launcher
cargo build --release        <span class="comment"># CLI: target\release\bountylab.exe</span>

cd app
pnpm install
pnpm tauri build            <span class="comment"># desktop app installer</span></pre>
      </div>
    </div>
  </div>
</section>
