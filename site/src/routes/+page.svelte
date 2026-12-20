<script lang="ts">
  import { resolve } from '$app/paths';
</script>

<svelte:head>
  <title>BountyLab — practice bug bounties locally</title>
  <meta
    name="description"
    content="Bug bounty practice labs: hands-on security labs, scoped and scored like a real program. Free, open-source desktop app and CLI, running locally in Docker."
  />
</svelte:head>

<section class="hero">
  <div class="hero-copy">
    <p class="eyebrow">Hands-on security labs, scoped and scored like a real program.</p>
    <h1>Practice bug bounties <span class="accent">without the internet.</span></h1>
    <p class="lead">
      BountyLab runs realistic bug bounty practice labs on your own machine: intentionally
      vulnerable apps with scope pages, test accounts, hints, flags and writeups. Everything binds
      <code>127.0.0.1</code> only.
    </p>
    <div class="btn-row">
      <a class="btn btn-dark" href="{resolve('/labs')}">Browse labs<span class="pip"></span></a>
      <a class="btn btn-light" href="{resolve('/download')}">Get BountyLab</a>
    </div>
  </div>
  <div class="hero-art">
    <div class="hero-term">
      <div class="hero-term-top"><span class="dot"></span><span class="dot"></span><span class="dot"></span>&nbsp; bountylab</div>
      <div class="hero-term-body"><span class="prompt">~ $</span> bountylab list
ID       NAME       CATEGORY  DIFFICULTY  BUGS  POINTS
hello    Hello Lab  web       easy        0/1   10
paynest  PayNest    fintech   medium      0/4   1700

<span class="prompt">~ $</span> bountylab start paynest
[ok] starting 'PayNest' (first run may pull images)…
<span class="ok">[ok] 'PayNest' is running</span>
  http://127.0.0.1:18081
  http://127.0.0.1:18082

<span class="prompt">~ $</span> bountylab hint paynest
[ok] hint 1 of 4 for 'PayNest'
  Invoice ids are sequential…</div>
    </div>
  </div>
</section>

<section class="interlude dark">
  <div class="moon">
    <div>
      <h2>Scope pages, hints, flags, writeups. Just like the real thing.</h2>
      <small class="mono">© BountyLab · fictional companies only</small>
    </div>
  </div>
</section>

<section class="features dark">
  <div class="wrap">
    <div class="features-intro">
      <h2 class="h2">Built like a real program. Safe like a sandbox.</h2>
      <p class="sub">
        Every lab is a fake company with a real attack surface: web apps, APIs, databases and
        subtle, chainable bugs. The launcher keeps it all on loopback.
      </p>
    </div>
    <ol class="feat-list">
      <li class="feat">
        <h3>01 · Realistic programs</h3>
        <p>
          In/out of scope, rules, severity tables, test accounts, and bugs rebuilt from scratch:
          IDOR, JWT confusion, race conditions, account takeover chains.
        </p>
      </li>
      <li class="feat">
        <h3>02 · Learn by doing</h3>
        <p>
          Hints revealed one at a time, SHA-256 verified flags, points and progress tracking, and
          a writeup that unlocks only when you finish (or give up).
        </p>
      </li>
      <li class="feat">
        <h3>03 · Your real toolchain</h3>
        <p>
          Labs run in Docker, so you practice with Burp Suite or curl exactly like on a live
          engagement. Hostnames like paynest.bountylab.local are routed for you.
        </p>
      </li>
      <li class="feat">
        <h3>04 · Safe by construction</h3>
        <p>
          Ports are forced to 127.0.0.1, compose files are sandbox-checked, and lab.yml may never
          contain a plain flag. Nothing leaves your machine.
        </p>
      </li>
    </ol>
  </div>
</section>

<section class="page why">
  <div class="wrap">
    <p class="eyebrow mono">Why BountyLab exists</p>
    <h2 class="h2">Practice is expensive and gated. So I made it free and local.</h2>
    <p class="sub">
      Real bug bounty workflows are hard to practice: you need a program that lets you in, a
      target you are allowed to attack, and a safe place to make mistakes. BountyLab is a local
      sandbox with the same shape as a real program (scope, accounts, hints, flags, reports) so
      anyone can practice the whole loop on their own machine.
    </p>
    <p class="byline mono">
      JOJIN JOHN · maker ·
      <a href="https://www.linkedin.com/in/jojin-john/">LinkedIn</a>
    </p>
  </div>
</section>

<section class="page">
  <div class="wrap">
    <p class="eyebrow mono">Watch</p>
    <h2 class="h2">See it in action.</h2>
    <div class="video-frame">
      <iframe
        src="https://www.youtube.com/embed/LcvTwNUdfDI?autoplay=1&mute=1&loop=1&playlist=LcvTwNUdfDI&modestbranding=1&rel=0"
        title="BountyLab demo"
        allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
        allowfullscreen
      ></iframe>
    </div>
    <p class="video-note mono">
      <a href="https://www.youtube.com/watch?v=LcvTwNUdfDI">Open on YouTube ↗</a>
    </p>
  </div>
</section>

<section class="page">
  <div class="wrap">
    <h2 class="h2">Run it in a minute.</h2>
    <p class="sub">Clone, build, start a lab. Docker Desktop is the only real requirement.</p>
    <div class="term">
      <div class="term-top">PowerShell</div>
      <pre><span class="comment"># build the CLI</span>
git clone https://github.com/jojin1709/bountylab
cd bountylab\launcher
cargo build --release

<span class="comment"># check everything, then start a lab</span>
.\target\release\bountylab doctor
.\target\release\bountylab start paynest

<span class="comment"># hunt at http://127.0.0.1:18081 with Burp, then</span>
.\target\release\bountylab submit paynest "FLAG&#123;...&#125;"</pre>
    </div>
  </div>
</section>
