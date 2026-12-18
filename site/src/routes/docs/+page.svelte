<svelte:head>
  <title>Docs — BountyLab</title>
</svelte:head>

<section class="page">
  <div class="wrap">
    <div class="page-head">
      <h1>Docs</h1>
      <p class="sub">
        The essentials. Full documents live in the
        <a href="https://github.com/jojin1709/bountylab/tree/main/docs">docs folder</a>.
      </p>
    </div>

    <div class="prose">
      <h2>Requirements</h2>
      <ul>
        <li>Windows 10/11 (main target), Docker Desktop with the WSL2 backend</li>
        <li>Rust stable (MSVC toolchain) for building the launcher</li>
        <li>Node 20+ and pnpm for the desktop app and website</li>
        <li>Burp Suite Community (or any proxy) to test the labs</li>
      </ul>

      <h2>Commands</h2>
      <div class="term">
        <div class="term-top">bountylab --help</div>
        <pre>doctor              check Docker, ports and the labs folder
list                show all labs (+ progress)
info &lt;lab&gt;          scope, rules, accounts, bugs
start &lt;lab&gt;         build and start a lab (loopback only)
stop &lt;lab&gt;          stop its containers (data kept)
reset &lt;lab&gt;         wipe its data and restart fresh
logs &lt;lab&gt;          recent container logs
hint &lt;lab&gt;          reveal the next hint
submit &lt;lab&gt; &lt;flag&gt; verify a flag and award points
solution &lt;lab&gt;      the writeup (after finishing or giving up)
hosts add|remove|status   *.bountylab.local entries + proxy
update              download new labs from the signed index</pre>
      </div>

      <h2>Where things are stored</h2>
      <ul>
        <li><code>~/.bountylab/progress.json</code> — found bugs, hints and points (never sent anywhere)</li>
        <li><code>~/.wslconfig</code> — optional WSL2 memory limit (the Setup check can create it)</li>
        <li>Labs live in the <code>labs/</code> folder you point the launcher at</li>
      </ul>

      <h2>Writing a lab</h2>
      <p>
        Copy <code>labs/_template</code>, fill in <code>lab.yml</code> and
        <code>docker-compose.yml</code>, and follow the
        <a href="https://github.com/jojin1709/bountylab/blob/main/docs/lab-format.md">lab format</a>.
        The loader enforces the contract: hashed flags only, unique ids, loopback ports.
      </p>

      <h2>Safety</h2>
      <p>
        The labs are intentionally vulnerable and must stay on your machine. Every published port
        must bind <code>127.0.0.1</code>; the launcher refuses anything else.
      </p>
    </div>
  </div>
</section>
