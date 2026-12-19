const crypto = require('crypto');
const express = require('express');
const { JSDOM } = require('jsdom');

const PORT = Number(process.env.PORT || 8080);
const BASE = `http://127.0.0.1:${PORT}`;
const REGISTERED_REDIRECT = `${BASE}/callback`;

const FLAGS = {
  redirect: 'FLAG{oauth_r3d1r3ct_ur1_pr3f1x_byp4ss}',
  scope: 'FLAG{sc0p3_3sc4l4t10n_t0_4dm1n}',
  idor: 'FLAG{1nv01c3_1d0r_4g41n}'
};

const users = {
  1: { id: 1, email: 'alice@test.local', password: 'Alice#2026', role: 'user' },
  2: {
    id: 2,
    email: 'admin@cloudcorp.test',
    password: crypto.randomBytes(24).toString('hex'),
    role: 'admin'
  }
};
const sessions = new Map(); // sid -> user id (browser login)
const codes = new Map(); // code -> { userId, scope, used }
const tokens = new Map(); // token -> { userId, scope }
const invoices = [
  { id: 1, userId: 1, amount: 12.0, note: 'paid' },
  { id: 2, userId: 2, amount: 99.0, note: 'internal: FLAG{1nv01c3_1d0r_4g41n}' }
];
const captured = [];

const app = express();
app.use(express.urlencoded({ extended: true }));
app.use(express.json());

function cookieSid(req) {
  for (const part of (req.headers.cookie || '').split(';')) {
    const [key, ...rest] = part.trim().split('=');
    if (key === 'sid') return rest.join('=');
  }
  return '';
}
const browserUser = (req) => users[sessions.get(cookieSid(req))];
function bearer(req) {
  const header = req.headers.authorization || '';
  return header.startsWith('Bearer ') ? tokens.get(header.slice(7)) : null;
}

// ------------------------------------------------------------- login
app.get('/login', (req, res) => {
  res.type('html').send(
    `<form method="POST" action="/login" style="font-family:system-ui;max-width:340px;margin:60px auto">
       <h2>CloudCorp</h2>
       <p><input name="email" placeholder="email" style="width:100%;padding:8px"></p>
       <p><input name="password" type="password" placeholder="password" style="width:100%;padding:8px"></p>
       <button>Sign in</button>
       <p style="color:#666;font-size:13px">alice@test.local / Alice#2026</p>
     </form>`
  );
});

app.post('/login', (req, res) => {
  const { email = '', password = '' } = req.body || {};
  const user = Object.values(users).find((u) => u.email === email);
  if (!user || user.password !== password) return res.redirect('/login');
  const sid = crypto.randomUUID();
  sessions.set(sid, user.id);
  res.setHeader('Set-Cookie', `sid=${sid}; Path=/`);
  res.redirect('/');
});

// ----------------------------------------------------- OAuth provider
app.get('/oauth/authorize', (req, res) => {
  const user = browserUser(req);
  if (!user) return res.redirect('/login');
  const {
    client_id = '',
    redirect_uri = '',
    response_type = 'code',
    scope = 'read'
  } = req.query;

  // SECURITY: prefix check (http://127.0.0.1:PORT/callback/../attacker.html passes).
  if (!String(redirect_uri).startsWith(REGISTERED_REDIRECT)) {
    return res.status(400).send('invalid redirect_uri');
  }
  if (response_type !== 'code') return res.status(400).send('unsupported response_type');

  const code = crypto.randomBytes(12).toString('hex');
  codes.set(code, { userId: user.id, scope: String(scope), used: false });
  const location = new URL(String(redirect_uri));
  location.searchParams.set('code', code);
  res.redirect(location.toString());
});

app.get('/callback', (req, res) => {
  res.type('html').send(
    `<p style="font-family:system-ui">Code received: <code>${req.query.code || ''}</code></p>
     <p style="font-family:system-ui">Exchange it: <code>POST /oauth/token</code> with <code>code</code>.</p>`
  );
});

// SECURITY: no client authentication and codes are not bound to a client.
app.post('/oauth/token', (req, res) => {
  const { code = '' } = req.body || {};
  const entry = codes.get(code);
  if (!entry || entry.used) return res.status(400).json({ error: 'invalid_grant' });
  entry.used = true;
  const token = crypto.randomBytes(16).toString('hex');
  tokens.set(token, { userId: entry.userId, scope: entry.scope });
  res.json({ access_token: token, token_type: 'Bearer', scope: entry.scope });
});

// ---------------------------------------------------------------- API
app.get('/api/me', (req, res) => {
  const auth = bearer(req);
  if (!auth) return res.status(401).json({ error: 'bearer token required' });
  const user = users[auth.userId];
  res.json({ user: { id: user.id, email: user.email, role: user.role }, scope: auth.scope });
});

app.get('/api/admin/flag', (req, res) => {
  const auth = bearer(req);
  if (!auth || users[auth.userId].role !== 'admin') {
    return res.status(403).json({ error: 'admin only' });
  }
  res.json({ flag: FLAGS.redirect });
});

// SECURITY: the token's claimed scope is trusted.
app.get('/api/admin/billing', (req, res) => {
  const auth = bearer(req);
  if (!auth || auth.scope !== 'admin') {
    return res.status(403).json({ error: 'admin scope required' });
  }
  res.json({ plan: 'enterprise', flag: FLAGS.scope });
});

// SECURITY: invoice detail has no ownership check.
app.get('/api/invoices/:id', (req, res) => {
  const auth = bearer(req);
  if (!auth) return res.status(401).json({ error: 'bearer token required' });
  const invoice = invoices.find((i) => i.id === Number(req.params.id));
  if (!invoice) return res.status(404).json({ error: 'not found' });
  res.json({ invoice });
});

// ------------------------------------------------------- attacker side
app.get('/attacker.html', (req, res) => {
  res.type('html').send(
    `<h3>gotcha</h3><script>
       const code = new URLSearchParams(location.search).get('code') || '';
       fetch('/api/capture?code=' + encodeURIComponent(code));
     </script>`
  );
});

app.get('/api/capture', (req, res) => {
  captured.push(String(req.query.code || ''));
  res.json({ ok: true });
});

app.get('/api/captured', (req, res) => {
  res.json({ codes: captured });
});

// --------------------------------------------------------- admin bot
const adminSid = crypto.randomUUID();
sessions.set(adminSid, 2);

app.post('/api/report', async (req, res) => {
  const url = String((req.body && req.body.url) || '');
  if (!url.startsWith(`${BASE}/`)) {
    return res.status(400).json({ error: `url must start with ${BASE}/` });
  }
  try {
    // The admin opens the link with an admin session (a real browser would
    // follow the redirect and run the page).
    const response = await fetch(url, {
      headers: { cookie: `sid=${adminSid}` },
      redirect: 'manual'
    });
    const location = response.headers.get('location');
    if (!location) return res.json({ visited: url, note: 'the admin saw no redirect' });
    const target = new URL(location, url).toString();
    const html = await (await fetch(target)).text();
    const dom = new JSDOM(html, {
      url: target,
      runScripts: 'dangerously',
      beforeParse(window) {
        window.fetch = (input, init = {}) =>
          fetch(new URL(input, target).toString(), { ...init, headers: init.headers });
      }
    });
    await new Promise((resolve) => setTimeout(resolve, 1200));
    dom.window.close();
    res.json({ visited: target });
  } catch (e) {
    res.status(500).json({ error: e.message });
  }
});

app.get('/', (req, res) => {
  res.type('html').send(
    `<div style="font-family:system-ui;max-width:640px;margin:40px auto">
       <h2>CloudCorp</h2>
       <p><a href="/login">Sign in</a> · OAuth: <code>/oauth/authorize</code> → <code>/callback</code> → <code>POST /oauth/token</code></p>
       <p>Registered redirect: <code>${REGISTERED_REDIRECT}</code></p>
       <p>Report a link to the admin: <code>POST /api/report { url }</code></p>
     </div>`
  );
});

app.listen(PORT, '0.0.0.0', () => {
  console.log(`cloudcorp on :${PORT}`);
});
