const express = require('express');
const ejs = require('ejs');
const serialize = require('node-serialize');
const fs = require('fs');
const path = require('path');

const app = express();
app.use(express.json());
app.use(express.urlencoded({ extended: true }));
app.use(express.static(`${__dirname}/public`));

const UPLOADS = path.join(__dirname, 'uploads');
fs.mkdirSync(UPLOADS, { recursive: true });
app.use('/uploads', express.static(UPLOADS));

const FLAGS = {
  ssti: 'FLAG(3js_sst1_t0_c0d3_3x3cut10n)',
  deser: 'FLAG(n0d3_s3r14l1z3_c00k13_rce)',
  idor: 'FLAG(t3mpl4t3_1d0r_l34ks_dr4fts)'
};

// Saved email templates (Alice's and Bob's drafts).
const templates = [
  { id: 1, owner: 'alice@test.local', name: 'welcome', html: '<h1>Welcome {{ user }}!</h1>' },
  { id: 2, owner: 'bob@test.local', name: 'invoice', html: '<p>Invoice #42</p>', note: `internal: ${FLAGS.idor}` },
  { id: 3, owner: 'alice@test.local', name: 'reset', html: '<p>Reset your password</p>' }
];

function cookies(req) {
  const out = {};
  for (const part of (req.headers.cookie || '').split(';')) {
    const [key, ...rest] = part.trim().split('=');
    if (key) out[key] = rest.join('=');
  }
  return out;
}

// Preferences cookie: serialize()d object, read back on every request.
app.use((req, res, next) => {
  const raw = cookies(req).prefs;
  if (raw && !req.prefs) {
    try {
      // SECURITY: node-serialize runs functions embedded in the data.
      req.prefs = serialize.unserialize(decodeURIComponent(raw));
    } catch {
      req.prefs = {};
    }
  }
  next();
});

app.get('/api/templates', (req, res) => {
  res.json({ templates });
});

app.get('/api/templates/:id', (req, res) => {
  // SECURITY: no ownership check.
  const template = templates.find((t) => t.id === Number(req.params.id));
  if (!template) return res.status(404).json({ error: 'not found' });
  res.json({ template });
});

// Render a preview of an email template.
app.post('/api/preview', (req, res) => {
  const { template = '<p>Hello <%= user %></p>', data = { user: 'friend' } } = req.body || {};
  try {
    // SECURITY: EJS evaluates <%= ... %> as JavaScript.
    const html = ejs.render(template, data);
    res.json({ html });
  } catch (e) {
    res.status(400).json({ error: e.message });
  }
});

// Save the current preferences back into the cookie.
app.post('/api/prefs', (req, res) => {
  const value = serialize.serialize(req.body || {});
  res.setHeader('Set-Cookie', `prefs=${encodeURIComponent(value)}; Path=/`);
  res.json({ prefs: req.body || {} });
});

app.get('/api/me', (req, res) => {
  res.json({ prefs: req.prefs || {} });
});

// A "debug" endpoint that confirms a file the exploit wrote.
app.get('/api/debug/file', (req, res) => {
  const name = String(req.query.name || '');
  const file = path.join(UPLOADS, path.basename(name));
  if (!fs.existsSync(file)) return res.status(404).json({ error: 'no such file' });
  res.type('text/plain').send(fs.readFileSync(file, 'utf8'));
});

app.listen(Number(process.env.PORT || 8080), '0.0.0.0', () => {
  console.log('mailforge on :8080');
});
