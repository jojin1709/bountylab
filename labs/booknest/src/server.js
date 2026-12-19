const crypto = require('crypto');
const express = require('express');
const path = require('path');
const { Pool } = require('pg');

const pool = new Pool({
  connectionString:
    process.env.DATABASE_URL || 'postgres://booknest:booknest-dev-pw@db:5432/booknest'
});

const app = express();
app.use(express.json());
app.use(express.static(path.join(__dirname, 'public')));

// In-memory sessions (cookie: sid).
const sessions = new Map();

function parseCookies(header) {
  const out = {};
  for (const part of (header || '').split(';')) {
    const [key, ...rest] = part.trim().split('=');
    if (key) out[key] = rest.join('=');
  }
  return out;
}

function currentUser(req) {
  const sid = parseCookies(req.headers.cookie).sid;
  return sid ? sessions.get(sid) : null;
}

// ---------------------------------------------------------------- books
// SECURITY: the search term is pasted straight into the query.
app.get('/api/books', async (req, res) => {
  const q = String(req.query.q || '');
  try {
    const result = await pool.query(
      `SELECT id, title, author, price FROM books
        WHERE title ILIKE '%${q}%' OR author ILIKE '%${q}%'
        ORDER BY id`
    );
    res.json({ books: result.rows });
  } catch (e) {
    // Verbose errors - realistic and helpful for the player.
    res.status(500).json({ error: e.message });
  }
});

// ---------------------------------------------------------------- auth
app.post('/api/login', async (req, res) => {
  const { email = '', password = '' } = req.body || {};
  try {
    // SECURITY: string interpolation again (and plaintext passwords).
    const result = await pool.query(
      `SELECT id, email, role, name FROM users
        WHERE email = '${email}' AND password = '${password}'`
    );
    const user = result.rows[0];
    if (!user) return res.status(401).json({ error: 'invalid credentials' });
    const sid = crypto.randomUUID();
    sessions.set(sid, user);
    res.setHeader('Set-Cookie', `sid=${sid}; HttpOnly; Path=/`);
    res.json({ user });
  } catch (e) {
    res.status(500).json({ error: e.message });
  }
});

app.get('/api/me', (req, res) => {
  res.json({ user: currentUser(req) });
});

// --------------------------------------------------------------- orders
app.get('/api/orders', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  pool
    .query('SELECT id, item, note FROM orders WHERE user_id = $1 ORDER BY id', [user.id])
    .then((r) => res.json({ orders: r.rows }))
    .catch((e) => res.status(500).json({ error: e.message }));
});

app.get('/api/orders/:id', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  // SECURITY: no ownership check (IDOR).
  pool
    .query('SELECT id, user_id, item, note FROM orders WHERE id = $1', [req.params.id])
    .then((r) =>
      r.rows[0] ? res.json({ order: r.rows[0] }) : res.status(404).json({ error: 'not found' })
    )
    .catch((e) => res.status(500).json({ error: e.message }));
});

// ---------------------------------------------------------------- admin
app.get('/api/admin/panel', (req, res) => {
  const user = currentUser(req);
  if (!user || user.role !== 'admin') {
    return res.status(403).json({ error: 'admin only' });
  }
  res.json({
    staff: 'BookNest admin panel',
    flag: 'FLAG{l0g1n_byp4ss_w1th0ut_p4ssw0rd}'
  });
});

const port = Number(process.env.PORT || 3000);
app.listen(port, '0.0.0.0', () => {
  console.log(`booknest listening on :${port}`);
});
