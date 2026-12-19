const crypto = require('crypto');
const express = require('express');

const app = express();
app.use(express.json());

// Fictional users. Internal fields are never meant to leave the server.
const users = {
  1: {
    id: 1,
    email: 'alice@test.local',
    password: 'Alice#2026',
    role: 'user',
    api_key: 'sk_live_alice_7f3a',
    internal_note: 'standard account'
  },
  2: {
    id: 2,
    email: 'bob@test.local',
    password: 'Bob#2026',
    role: 'user',
    api_key: 'sk_live_bob_9c21',
    internal_note: 'billing dispute - internal: FLAG{b0l4_0n_us3r_0bj3cts_l34ks_4p1_k3ys}'
  },
  3: {
    id: 3,
    email: 'admin@userfirst.test',
    password: crypto.randomBytes(24).toString('hex'),
    role: 'admin',
    api_key: 'sk_live_admin_1d0e',
    internal_note: 'FLAG{3xc3ss1v3_d4t4_3xp0sur3_l34ks_s3cr3ts}'
  }
};

const sessions = new Map(); // token -> user id

function currentUser(req) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  return users[sessions.get(token)];
}

app.post('/api/login', (req, res) => {
  const { email = '', password = '' } = req.body || {};
  const user = Object.values(users).find((u) => u.email === email);
  if (!user || user.password !== password) {
    return res.status(401).json({ error: 'invalid credentials' });
  }
  const token = crypto.randomUUID();
  sessions.set(token, user.id);
  res.json({ token });
});

app.get('/api/users/me', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  res.json({ user });
});

// SECURITY: the whole request body is merged into the user record
// (mass assignment: role, api_key, id... anything).
app.put('/api/users/me', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  Object.assign(user, req.body);
  res.json({ user });
});

// SECURITY: no ownership check (BOLA/IDOR).
app.get('/api/users/:id', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  const target = users[req.params.id];
  if (!target) return res.status(404).json({ error: 'not found' });
  res.json({ user: target });
});

// SECURITY: returns every user with all internal fields
// (excessive data exposure).
app.get('/api/users', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  res.json({ users: Object.values(users) });
});

app.get('/api/admin/flag', (req, res) => {
  const user = currentUser(req);
  if (!user || user.role !== 'admin') {
    return res.status(403).json({ error: 'admin only' });
  }
  res.json({ flag: 'FLAG{m4ss_4ss1gnm3nt_s3ts_th3_r0l3}' });
});

app.get('/', (req, res) => {
  res.type('text/html').send(`<!doctype html><html><head><title>UserFirst</title>
  <style>body{font-family:system-ui;background:#f5f5f7;margin:0}header{background:#fff;border-bottom:1px solid #e5e5ea;padding:14px 24px;font-weight:700}header span{color:#0071e3}main{max-width:720px;margin:28px auto;padding:0 16px}.card{background:#fff;border:1px solid #e5e5ea;border-radius:14px;padding:18px;margin-bottom:14px}code{background:#f5f5f7;padding:2px 6px;border-radius:6px}</style>
  </head><body><header>User<span>First</span></header><main>
  <div class="card"><h2>User API</h2>
  <p>Endpoints: <code>POST /api/login</code>, <code>GET /api/users/me</code>,
  <code>PUT /api/users/me</code>, <code>GET /api/users/:id</code>,
  <code>GET /api/users</code>, <code>GET /api/admin/flag</code>.</p>
  <p>Test accounts: <code>alice@test.local / Alice#2026</code>,
  <code>bob@test.local / Bob#2026</code>.</p></div>
  </main></body></html>`);
});

const port = Number(process.env.PORT || 8080);
app.listen(port, '0.0.0.0', () => {
  console.log(`userfirst on :${port}`);
});
