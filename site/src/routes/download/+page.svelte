<svelte:head>
  <title>Download — BountyLab</title>
</svelte:head>

<script lang="ts">
  // Stable asset names published by the release workflow, so this always
  // points at the newest build: releases/latest/download/<name>.
  const LATEST = 'https://github.com/jojin1709/bountylab/releases/latest/download';
  const SETUP = `${LATEST}/BountyLab_x64-setup.exe`;
  const MSI = `${LATEST}/BountyLab_x64_en-US.msi`;
  const CLI = `${LATEST}/bountylab.exe`;
</script>

<section class="page">
  <div class="wrap">
    <div class="page-head">
      <h1>Download</h1>
      <p class="sub">
        The Windows installer for the desktop app and CLI. Always the latest release.
      </p>
    </div>

    <div class="btn-row">
      <a class="btn btn-dark" href={SETUP}>Download setup.exe<span class="pip"></span></a>
      <a class="btn btn-light" href={MSI}>MSI installer</a>
      <a class="btn btn-light" href={CLI}>CLI only</a>
    </div>

    <div class="cards">
      <a class="option" href={SETUP}>
        <h2>BountyLab for Windows</h2>
        <p>
          Desktop app + CLI + the bundled labs, with the WebView2 bootstrapper. Adds
          <code>bountylab</code> to your PATH.
        </p>
        <span class="go">Download BountyLab_x64-setup.exe</span>
      </a>
      <a class="option" href="https://github.com/jojin1709/bountylab/releases">
        <h2>All releases</h2>
        <p>Every version, the MSI, the CLI and the signed lab index.</p>
        <span class="go">Open GitHub Releases</span>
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

      <h2>Checksums</h2>
      <p>
        Every release publishes <code>SHA256SUMS.txt</code> next to the binaries. Verify with
        <code>Get-FileHash -Algorithm SHA256 &lt;file&gt;</code>.
      </p>
    </div>
  </div>
</section>
