const express = require('express');
const fs = require('fs');
const path = require('path');

const app = express();
app.use(express.json());
app.use(express.static(path.join(__dirname, 'public')));

// ---------------------------------------------------------------- data
// Everything is fictional and in memory.
const users = {
  1: { id: 1, email: 'alice@test.local', password: 'Alice#2026', role: 'user' },
  2: { id: 2, email: 'bob@test.local', password: 'Bob#2026', role: 'user' }
};
const orders = [
  { id: 1, user_id: 1, item: 'Widget', total: 9.99, note: 'delivered' },
  {
    id: 2,
    user_id: 2,
    item: 'Gadget',
    total: 49.99,
    // Internal refund memo - never meant to be public.
    note: 'refund pending - internal ref: FLAG{1d0r_0rd3rs_l34k_0th3r_us3rs_n0t3s}'
  }
];
const sessions = new Map();

function currentUser(req) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  const userId = sessions.get(token);
  return userId ? users[userId] : null;
}

// ---------------------------------------------------------------- auth
app.post('/api/login', (req, res) => {
  const { email, password } = req.body || {};
  const user = Object.values(users).find((u) => u.email === email);
  if (!user || user.password !== password) {
    return res.status(401).json({ error: 'invalid credentials' });
  }
  const token = `sk-${Buffer.from(String(user.id)).toString('base64')}-${Date.now()}`;
  sessions.set(token, user.id);
  res.json({ token, user: { id: user.id, email: user.email, role: user.role } });
});

// ------------------------------------------------------------ storefront
app.get('/api/products', (req, res) => {
  res.json({
    products: [
      { id: 1, name: 'Widget', price: 9.99 },
      { id: 2, name: 'Gadget', price: 49.99 },
      { id: 3, name: 'Doohickey', price: 19.5 }
    ]
  });
});

// ---------------------------------------------------------------- orders
app.get('/api/orders', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  res.json({ orders: orders.filter((o) => o.user_id === user.id) });
});

app.get('/api/orders/:id', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  // Looks up by id only - whose order is it? (IDOR)
  const order = orders.find((o) => o.id === Number(req.params.id));
  if (!order) return res.status(404).json({ error: 'order not found' });
  res.json({ order });
});

// ------------------------------------------------------------ file proxy
// Serves order receipts from ./files.
app.get('/api/files', (req, res) => {
  const name = String(req.query.name || '');
  if (!name) return res.status(400).json({ error: 'name required' });
  const file = path.join(__dirname, 'files', name);
  fs.readFile(file, 'utf8', (err, data) => {
    if (err) return res.status(404).json({ error: 'file not found' });
    res.type('text/plain').send(data);
  });
});

// ----------------------------------------------------------- image fetch
// Product image proxy: "fetch this URL and return it".
app.get('/api/fetch', async (req, res) => {
  const url = String(req.query.url || '');
  if (!/^https?:\/\//i.test(url)) {
    return res.status(400).json({ error: 'url must start with http(s)://' });
  }
  try {
    const response = await fetch(url);
    const text = await response.text();
    res.type('text/plain').send(text);
  } catch (e) {
    res.status(502).json({ error: `fetch failed: ${e.message}` });
  }
});

// ------------------------------------------------------------- profile
// Deep-merges the submitted preferences into the profile.
function merge(target, source) {
  for (const key of Object.keys(source)) {
    const value = source[key];
    if (value && typeof value === 'object' && !Array.isArray(value)) {
      if (!target[key]) target[key] = {};
      merge(target[key], value);
    } else {
      target[key] = value;
    }
  }
  return target;
}

const profile = { theme: 'light', newsletter: false };

app.get('/api/profile', (req, res) => {
  res.json({ profile });
});

app.post('/api/profile', (req, res) => {
  merge(profile, req.body || {});
  res.json({ profile });
});

// ---------------------------------------------------------------- admin
app.get('/api/admin/flag', (req, res) => {
  // A fresh options object: only admins (flag set on the object) pass.
  const options = {};
  if (options.admin === true) {
    res.json({ flag: 'FLAG{pr0t0typ3_p0llut10n_3sc4l4t3s_t0_4dm1n}' });
  } else {
    res.status(403).json({ error: 'admin only' });
  }
});

// ------------------------------------------------------ internal service
// A "metrics" service that is only supposed to be reachable from inside
// the container. It listens on loopback.
const internal = express();
internal.get('/internal/flag', (req, res) => {
  res.json({ service: 'shopkart-metrics', flag: 'FLAG{ssrf_r34ch3s_th3_1nt3rn4l_s3rv1c3}' });
});
internal.get('/internal/metrics', (req, res) => {
  res.json({ orders: orders.length, users: Object.keys(users).length });
});
internal.listen(9000, '127.0.0.1', () => {
  console.log('internal metrics on 127.0.0.1:9000');
});

const port = Number(process.env.PORT || 8080);
app.listen(port, '0.0.0.0', () => {
  console.log(`shopkart listening on :${port}`);
});
