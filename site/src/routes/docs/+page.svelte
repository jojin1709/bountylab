<svelte:head>
  <title>Docs — BountyLab</title>
</svelte:head>

<section class="wrap page">
  <h1>Docs</h1>
  <p class="muted lead">
    The essentials. Full documents live in the
    <a href="https://github.com/jojin1709/bountylab/tree/main/docs">docs folder</a>.
  </p>

  <h2>Requirements</h2>
  <ul class="muted">
    <li>Windows 10/11 (main target), Docker Desktop with the WSL2 backend</li>
    <li>Rust stable (MSVC toolchain) for building the launcher</li>
    <li>Node 20+ and pnpm for the desktop app and website</li>
    <li>Burp Suite Community (or any proxy) to test the labs</li>
  </ul>

  <h2>Commands</h2>
  <pre><code>bountylab doctor              check Docker, ports and the labs folder
bountylab list                show all labs (+ progress)
bountylab info &lt;lab&gt;          scope, rules, accounts, bugs
bountylab start &lt;lab&gt;         build and start a lab (loopback only)
bountylab stop &lt;lab&gt;          stop its containers (data kept)
bountylab reset &lt;lab&gt;         wipe its data and restart fresh
bountylab logs &lt;lab&gt;          recent container logs
bountylab hint &lt;lab&gt;          reveal the next hint
bountylab submit &lt;lab&gt; &lt;flag&gt; verify a flag and award points
bountylab solution &lt;lab&gt;      the writeup (after finishing or giving up)
bountylab hosts add|remove|status   *.bountylab.local entries + proxy
bountylab update              download new labs from the signed index</code></pre>

  <h2>Where things are stored</h2>
  <ul class="muted">
    <li><code>~/.bountylab/progress.json</code> — your found bugs, hints and points (never sent anywhere)</li>
    <li><code>~/.bountylab/bountylab.key</code> — only maintainers have a signing key</li>
    <li>Labs live in the <code>labs/</code> folder you point the launcher at</li>
  </ul>

  <h2>Writing a lab</h2>
  <p class="muted">
    Copy <code>labs/_template</code>, fill in <code>lab.yml</code> and
    <code>docker-compose.yml</code>, and follow the
    <a href="https://github.com/jojin1709/bountylab/blob/main/docs/lab-format.md">lab format</a>.
    Policies are enforced by the loader: hashed flags only, unique ids, loopback ports.
  </p>

  <h2>Safety</h2>
  <p class="muted">
    The labs are intentionally vulnerable and must stay on your machine. Every published port
    must bind <code>127.0.0.1</code>; the launcher refuses anything else.
  </p>
</section>

<style>
  .page {
    padding-top: 40px;
    max-width: 760px;
  }
  h1 {
    font-size: 30px;
    margin: 0 0 4px;
  }
  .lead {
    margin: 0 0 20px;
    font-size: 14px;
  }
  h2 {
    font-size: 17px;
    margin: 28px 0 8px;
  }
  ul {
    font-size: 14px;
    padding-left: 20px;
  }
  li {
    margin-bottom: 4px;
  }
  p {
    font-size: 14px;
  }
</style>
