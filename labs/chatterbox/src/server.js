const crypto = require('crypto');
const express = require('express');
const { CookieJar, JSDOM, ResourceLoader } = require('jsdom');

const PORT = Number(process.env.PORT || 8080);
const BASE = `http://127.0.0.1:${PORT}`;
const SECRET_FLAG = 'FLAG{st0r3d_xss_runs_1n_th3_4dm1n_b0t}';
const CSRF_FLAG = 'FLAG{csrf_g3t_prom0t3s_th3_4tt4ck3r}';

// ---------------------------------------------------------------- data
const users = {
  'alice@test.local': { email: 'alice@test.local', password: 'Alice#2026', role: 'user' },
  'bob@test.local': { email: 'bob@test.local', password: 'Bob#2026', role: 'user' },
  'admin@chatterbox.test': {
    email: 'admin@chatterbox.test',
    password: crypto.randomBytes(24).toString('hex'), // never shared
    role: 'admin'
  }
};
const sessions = new Map(); // sid -> email
const comments = [];
const exfil = [];

function cookieOf(req) {
  const raw = req.headers.cookie || '';
  for (const part of raw.split(';')) {
    const [key, ...rest] = part.trim().split('=');
    if (key === 'sid') return rest.join('=');
  }
  return '';
}

function currentUser(req) {
  const email = sessions.get(cookieOf(req));
  return email ? users[email] : null;
}

// Admin session used by the bot (not exposed anywhere).
const adminSid = crypto.randomUUID();
sessions.set(adminSid, 'admin@chatterbox.test');

const app = express();
app.use(express.urlencoded({ extended: true }));
app.use(express.json());
app.use(express.text({ type: '*/*', limit: '1mb' }));

const page = (title, body) => `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>${title} · ChatterBox</title>
<style>
  body { font-family: -apple-system, 'Segoe UI', system-ui, sans-serif; background: #f5f5f7; color: #1d1d1f; margin: 0; }
  header { background: #fff; border-bottom: 1px solid #e5e5ea; padding: 14px 24px; font-weight: 700; }
  header span { color: #0071e3; }
  main { max-width: 720px; margin: 28px auto; padding: 0 16px; }
  .card { background: #fff; border: 1px solid #e5e5ea; border-radius: 14px; padding: 18px; margin-bottom: 14px; }
  .comment { border-bottom: 1px solid #e5e5ea; padding: 10px 0; }
  .comment:last-child { border-bottom: 0; }
  .comment b { font-size: 13px; }
  .comment p { margin: 4px 0 0; font-size: 14px; }
  textarea { width: 100%; min-height: 60px; font: inherit; padding: 8px; border-radius: 10px; border: 1px solid #e5e5ea; box-sizing: border-box; }
  button { font: inherit; padding: 8px 16px; border: 0; border-radius: 10px; background: #0071e3; color: #fff; cursor: pointer; margin-top: 8px; }
  .muted { color: #6e6e73; font-size: 13px; }
  code { background: #f5f5f7; padding: 2px 6px; border-radius: 6px; }
</style></head>
<body><header>Chatter<span>Box</span></header><main>${body}</main></body></html>`;

// ---------------------------------------------------------------- pages
app.get('/', (req, res) => {
  const user = currentUser(req);
  const list = comments
    .map((c) => `<div class="comment"><b>${c.author}</b><p>${c.text}</p></div>`)
    .join('');
  res.send(
    page(
      'Feed',
      `<div class="card">
         <p class="muted">${user ? `Signed in as <b>${user.email}</b> (${user.role})` : 'Not signed in - <a href="/login">sign in</a>'}</p>
       </div>
       ${user
         ? `<div class="card"><form method="POST" action="/comments"><textarea name="text" placeholder="Say something…"></textarea><button>Post</button></form></div>`
         : ''}
       <div class="card"><h3>Feed</h3>${list || '<p class="muted">No comments yet.</p>'}</div>
       <div class="card"><h3>Report to the moderator</h3>
         <p class="muted">The admin reviews reported comments in a real browser.</p>
         <form method="POST" action="/api/report"><button>Ask the admin to review the feed</button></form>
       </div>`
    )
  );
});

app.get('/login', (req, res) => {
  res.send(
    page(
      'Sign in',
      `<div class="card"><form method="POST" action="/login">
         <p><input name="email" placeholder="email" style="padding:8px;width:60%"></p>
         <p><input name="password" type="password" placeholder="password" style="padding:8px;width:60%"></p>
         <button>Sign in</button></form>
         <p class="muted">alice@test.local / Alice#2026 · bob@test.local / Bob#2026</p></div>`
    )
  );
});

app.post('/login', (req, res) => {
  const { email = '', password = '' } = req.body || {};
  const user = users[email];
  if (!user || user.password !== password) return res.redirect('/login');
  const sid = crypto.randomUUID();
  sessions.set(sid, email);
  // SECURITY: not HttpOnly (and the page has stored XSS).
  res.setHeader('Set-Cookie', `sid=${sid}; Path=/`);
  res.redirect('/');
});

app.post('/comments', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.redirect('/login');
  // SECURITY: stored raw and rendered unescaped (stored XSS).
  comments.push({ id: comments.length + 1, author: user.email, text: req.body.text || '' });
  res.redirect('/');
});

// ---------------------------------------------------------------- admin
function requireAdmin(req, res, next) {
  const user = currentUser(req);
  if (!user || user.role !== 'admin') return res.status(403).json({ error: 'admin only' });
  next();
}

app.get('/admin', requireAdmin, (req, res) => {
  res.send(
    page(
      'Admin',
      `<div class="card"><h3>Moderator panel</h3>
        <p class="muted">Session secret: <code>${SECRET_FLAG}</code></p>
        <p class="muted">Flags: <code>${CSRF_FLAG}</code></p>
        <p class="muted">Promote a user: <code>/api/admin/promote?email=…</code></p></div>`
    )
  );
});

app.get('/api/admin/secret', requireAdmin, (req, res) => {
  res.type('text/plain').send(SECRET_FLAG);
});

app.get('/api/admin/flags', requireAdmin, (req, res) => {
  res.json({ flag: CSRF_FLAG });
});

// SECURITY: state-changing GET, no CSRF token (CSRF).
app.get('/api/admin/promote', requireAdmin, (req, res) => {
  const email = String(req.query.email || '');
  const user = users[email];
  if (!user) return res.status(404).json({ error: 'unknown user' });
  user.role = 'admin';
  res.json({ promoted: email, role: user.role });
});

// ----------------------------------------------------------- exfil sink
app.post('/api/exfil', (req, res) => {
  exfil.push(String(req.body).slice(0, 2000));
  res.json({ ok: true });
});

app.get('/api/exfil', (req, res) => {
  res.json({ data: exfil });
});

// Attacker-controlled page the moderator might open.
app.get('/attacker.html', (req, res) => {
  res.type('text/html').send(
    `<!doctype html><html><body>
       <h3>Totally safe page</h3>
       <img src="/api/admin/promote?email=alice@test.local" style="display:none" alt="">
       <script src="/api/admin/promote?email=alice@test.local"></script>
     </body></html>`
  );
});

// ------------------------------------------------------------ admin bot
// A real (headless) browser: jsdom executes the comments' scripts and
// loads their resources with the admin's session cookie.
class LabLoader extends ResourceLoader {
  constructor(cookie) {
    super();
    this.cookie = cookie;
  }

  fetch(url, options) {
    return super.fetch(url, {
      ...options,
      headers: { ...(options && options.headers), cookie: this.cookie }
    });
  }
}

async function visit(target, cookie, jar) {
  const url = `${BASE}${target}`;
  const html = await (await fetch(url, { headers: { cookie } })).text();
  const dom = new JSDOM(html, {
    url,
    runScripts: 'dangerously',
    resources: new LabLoader(cookie),
    cookieJar: jar,
    beforeParse(window) {
      // Browsers have fetch; jsdom does not. Give it one that carries
      // the browser's cookies, like a real browser would.
      window.fetch = (input, init = {}) => {
        const absolute = new URL(input, url).toString();
        const headers = { ...(init.headers || {}), cookie };
        return fetch(absolute, { ...init, headers });
      };
    }
  });
  await new Promise((resolve) => setTimeout(resolve, 2000));
  dom.window.close();
}

async function runBot() {
  const cookie = `sid=${adminSid}`;
  const jar = new CookieJar();
  await jar.setCookie(cookie, BASE);
  await visit('/', cookie, jar);
  await visit('/attacker.html', cookie, jar);
}

app.post('/api/report', async (req, res) => {
  try {
    await runBot();
    res.json({ visited: true, note: 'the admin reviewed the feed and the reported page' });
  } catch (e) {
    res.status(500).json({ error: e.message });
  }
});

app.listen(PORT, '0.0.0.0', () => {
  console.log(`chatterbox on :${PORT}`);
});
