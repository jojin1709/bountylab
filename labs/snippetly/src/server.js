const crypto = require('crypto');
const express = require('express');
const { JSDOM } = require('jsdom');

const PORT = Number(process.env.PORT || 8080);
const BASE = `http://127.0.0.1:${PORT}`;

const FLAGS = {
  xss: 'FLAG{r3fl3ct3d_xss_1n_th3_s34rch}',
  js: 'FLAG(s3cr3ts_1n_th3_js_bundl3)'
};

const users = {
  'admin@snippetly.test': { email: 'admin@snippetly.test', password: crypto.randomBytes(24).toString('hex'), role: 'admin' },
  'alice@test.local': { email: 'alice@test.local', password: 'Alice#2026', role: 'user' }
};
const sessions = new Map();
const snippets = [
  { id: 1, title: 'hello world', code: 'console.log("hi")' },
  { id: 2, title: 'fetch example', code: 'await fetch("/api/snippets")' }
];
const exfil = [];

const app = express();
app.use(express.json());
app.use(express.urlencoded({ extended: true }));

function cookieSid(req) {
  for (const part of (req.headers.cookie || '').split(';')) {
    const [key, ...rest] = part.trim().split('=');
    if (key === 'sid') return rest.join('=');
  }
  return '';
}
function currentUser(req) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  const email = sessions.get(token) || sessions.get(cookieSid(req));
  return email ? users[email] : null;
}

app.post('/api/login', (req, res) => {
  const { email = '', password = '' } = req.body || {};
  const user = users[email];
  if (!user || user.password !== password) return res.status(401).json({ error: 'invalid credentials' });
  const token = crypto.randomUUID();
  sessions.set(token, email);
  res.json({ token, user: { email: user.email, role: user.role } });
});

app.get('/api/snippets', (req, res) => {
  res.json({ snippets });
});

// SECURITY: the search term is reflected into the HTML unescaped.
app.get('/search', (req, res) => {
  const q = String(req.query.q || '');
  res.type('html').send(`<!doctype html><html><head><title>Search</title>
  <link rel="stylesheet" href="/static/style.css"></head><body>
  <header><a href="/">Snippet<span>ly</span></a></header>
  <main>
    <h2>Results for: ${q}</h2>
    <p>No snippets matched.</p>
    <p><a href="/">back</a></p>
  </main></body></html>`);
});

// The admin area (the bot has the cookie, you don't).
app.get('/api/admin/secret', (req, res) => {
  const user = currentUser(req);
  if (!user || user.role !== 'admin') return res.status(403).json({ error: 'admin only' });
  res.json({ secret: FLAGS.xss });
});

// The attacker page the bot may visit.
app.get('/attacker', (req, res) => {
  res.type('html').send('<h3>nothing to see</h3>');
});

app.post('/api/exfil', express.text({ type: '*/*' }), (req, res) => {
  exfil.push(String(req.body || '').slice(0, 500));
  res.json({ ok: true });
});

app.get('/api/exfil', (req, res) => {
  res.json({ data: exfil });
});

// --------------------------------------------------------- admin bot
const adminSid = crypto.randomUUID();
sessions.set(adminSid, 'admin@snippetly.test');

app.post('/api/report', async (req, res) => {
  const url = String((req.body && req.body.url) || '');
  if (!url.startsWith(`${BASE}/`)) {
    return res.status(400).json({ error: `url must start with ${BASE}/` });
  }
  try {
    const html = await (await fetch(url, { headers: { cookie: `sid=${adminSid}` } })).text();
    const dom = new JSDOM(html, {
      url,
      runScripts: 'dangerously',
      beforeParse(window) {
        window.fetch = (input, init = {}) =>
          fetch(new URL(input, url).toString(), {
            ...init,
            headers: { ...(init.headers || {}), cookie: `sid=${adminSid}` }
          });
      }
    });
    await new Promise((resolve) => setTimeout(resolve, 1500));
    dom.window.close();
    res.json({ visited: url });
  } catch (e) {
    res.status(500).json({ error: e.message });
  }
});

app.use('/static', express.static(`${__dirname}/public`));
app.get('/', (req, res) => res.sendFile(`${__dirname}/public/index.html`));

app.listen(PORT, '0.0.0.0', () => {
  console.log(`snippetly on :${PORT}`);
});
