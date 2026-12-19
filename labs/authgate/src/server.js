const crypto = require('crypto');
const express = require('express');
const { JSDOM } = require('jsdom');

const PORT = Number(process.env.PORT || 8080);
const BASE = `http://127.0.0.1:${PORT}`;
const FLAG = 'FLAG(pkc3_d0wngr4d3_c0d3_w1th0ut_v3r1f13r)';

const users = {
  1: { id: 1, email: 'alice@test.local', password: 'Alice#2026', role: 'user' },
  2: {
    id: 2,
    email: 'admin@authgate.test',
    password: crypto.randomBytes(24).toString('hex'),
    role: 'admin'
  }
};
const sessions = new Map(); // sid -> user id (browser login)
const codes = new Map(); // code -> { userId, challenge, used }
const tokens = new Map(); // token -> { userId }
const leaked = []; // codes captured by "third-party" scripts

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
function bearerUser(req) {
  const header = req.headers.authorization || '';
  const id = tokens.get(header.slice(7));
  return id !== undefined ? users[id.userId] : null;
}

// ---------------------------------------------------------------- login
app.get('/login', (req, res) => {
  res.type('html').send(
    `<form method="POST" action="/login" style="font-family:system-ui;max-width:340px;margin:60px auto">
       <h2>AuthGate</h2>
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

// -------------------------------------------------------- OAuth provider
app.get('/oauth/authorize', (req, res) => {
  const user = browserUser(req);
  if (!user) return res.redirect('/login');
  const {
    redirect_uri = '',
    response_type = 'code',
    code_challenge = ''
  } = req.query;
  if (redirect_uri !== `${BASE}/callback`) return res.status(400).send('invalid redirect_uri');
  if (response_type !== 'code') return res.status(400).send('unsupported response_type');

  const code = crypto.randomBytes(12).toString('hex');
  codes.set(code, { userId: user.id, challenge: String(code_challenge), used: false });
  res.redirect(`${redirect_uri}?code=${code}`);
});

// The callback page hands the code to "analytics" (third-party scripts).
app.get('/callback', (req, res) => {
  const code = String(req.query.code || '');
  res.type('html').send(`<!doctype html><html><body>
    <h2>Signing you in…</h2>
    <script src="/ads/track.js?ref=${code}"></script>
    <img src="/ads/pixel.gif?ref=${code}" alt="">
  </body></html>`);
});

app.get('/ads/track.js', (req, res) => {
  leaked.push(String(req.query.ref || ''));
  res.type('application/javascript').send('/* analytics */');
});

app.get('/ads/pixel.gif', (req, res) => {
  leaked.push(String(req.query.ref || ''));
  res.status(204).end();
});

// SECURITY: code_verifier is accepted but never checked against the
// challenge stored with the code.
app.post('/oauth/token', (req, res) => {
  const { code = '' } = req.body || {};
  const entry = codes.get(code);
  if (!entry || entry.used) return res.status(400).json({ error: 'invalid_grant' });
  entry.used = true;
  const token = crypto.randomBytes(16).toString('hex');
  tokens.set(token, { userId: entry.userId });
  res.json({ access_token: token, token_type: 'Bearer' });
});

// ------------------------------------------------------------------ API
app.get('/api/me', (req, res) => {
  const user = bearerUser(req);
  if (!user) return res.status(401).json({ error: 'bearer token required' });
  res.json({ user: { id: user.id, email: user.email, role: user.role } });
});

app.get('/api/admin/flag', (req, res) => {
  const user = bearerUser(req);
  if (!user || user.role !== 'admin') return res.status(403).json({ error: 'admin only' });
  res.json({ flag: FLAG });
});

app.get('/api/leaked', (req, res) => {
  res.json({ codes: leaked });
});

// ------------------------------------------------------------- admin bot
const adminSid = crypto.randomUUID();
sessions.set(adminSid, 2);

app.post('/api/report', async (req, res) => {
  const url = String((req.body && req.body.url) || '');
  if (!url.startsWith(`${BASE}/`)) {
    return res.status(400).json({ error: `url must start with ${BASE}/` });
  }
  try {
    // The admin opens the link: the authorize redirect is followed, then
    // the callback page runs its scripts like a real browser.
    const authorize = await fetch(url, {
      headers: { cookie: `sid=${adminSid}` },
      redirect: 'manual'
    });
    const location = authorize.headers.get('location');
    if (!location) return res.json({ visited: url, note: 'no redirect' });
    const target = new URL(location, url).toString();
    const html = await (await fetch(target)).text();
    const dom = new JSDOM(html, {
      url: target,
      runScripts: 'dangerously',
      resources: 'usable'
    });
    await new Promise((resolve) => setTimeout(resolve, 1500));
    dom.window.close();
    res.json({ visited: target });
  } catch (e) {
    res.status(500).json({ error: e.message });
  }
});

app.get('/', (req, res) => {
  res.type('html').send(`<div style="font-family:system-ui;max-width:640px;margin:40px auto">
    <h2>AuthGate</h2>
    <p><a href="/login">Sign in</a> · OAuth: <code>/oauth/authorize</code> → <code>/callback</code> → <code>POST /oauth/token</code></p>
    <p>Report a link to the admin: <code>POST /api/report { url }</code></p>
  </div>`);
});

app.listen(PORT, '0.0.0.0', () => {
  console.log(`authgate on :${PORT}`);
});
