const crypto = require('crypto');
const express = require('express');
const fs = require('fs');
const multer = require('multer');
const path = require('path');

const APP = __dirname;
const UPLOADS = path.join(APP, 'uploads');
const PLUGINS = path.join(APP, 'plugins');
const SECRET = path.join(APP, 'secret');
for (const dir of [UPLOADS, PLUGINS, SECRET]) fs.mkdirSync(dir, { recursive: true });

const app = express();
app.use(express.json());
app.use(express.static(path.join(APP, 'public')));
app.use('/uploads', express.static(UPLOADS));

// In-memory users and file metadata.
const users = {
  1: { id: 1, email: 'alice@test.local', password: 'Alice#2026' },
  2: { id: 2, email: 'bob@test.local', password: 'Bob#2026' }
};
const sessions = new Map();
// A file Bob uploaded earlier (seeded so the lab is complete from the start).
const files = [
  {
    id: 1,
    owner: 2,
    name: 'refund-policy.pdf',
    size: 10240,
    note: 'internal: FLAG{1d0r_f1l3_m3t4d4t4_l34ks_n0t3s}'
  }
];

function currentUser(req) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  const id = sessions.get(token);
  return id ? users[id] : null;
}

app.post('/api/login', (req, res) => {
  const { email, password } = req.body || {};
  const user = Object.values(users).find((u) => u.email === email);
  if (!user || user.password !== password) {
    return res.status(401).json({ error: 'invalid credentials' });
  }
  const token = crypto.randomUUID();
  sessions.set(token, user.id);
  res.json({ token, user: { id: user.id, email: user.email } });
});

// ---------------------------------------------------------------- uploads
// SECURITY: any file type, and the client's filename is kept as-is.
const storage = multer.diskStorage({
  destination: (req, file, cb) => cb(null, UPLOADS),
  filename: (req, file, cb) => cb(null, file.originalname)
});
const upload = multer({
  storage,
  // Nested upload paths are supported (subfolders per client).
  preservePath: true
});

app.post('/api/files', upload.single('file'), (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  if (!req.file) return res.status(400).json({ error: 'file field required' });
  const entry = {
    id: files.length + 1,
    owner: user.id,
    name: req.file.originalname,
    size: req.file.size,
    note: 'shared with the team'
  };
  files.push(entry);
  res.json({ file: entry, url: `/uploads/${req.file.originalname}` });
});

app.get('/api/files', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  res.json({ files: files.filter((f) => f.owner === user.id) });
});

// SECURITY: no ownership check (IDOR).
app.get('/api/files/:id', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  const file = files.find((f) => f.id === Number(req.params.id));
  if (!file) return res.status(404).json({ error: 'not found' });
  res.json({ file });
});

// SECURITY: joins the requested name onto a base folder (path traversal).
app.get('/api/download', (req, res) => {
  const name = String(req.query.name || '');
  if (!name) return res.status(400).json({ error: 'name required' });
  const file = path.join(UPLOADS, name);
  fs.readFile(file, 'utf8', (err, data) => {
    if (err) return res.status(404).json({ error: 'file not found' });
    res.type('text/plain').send(data);
  });
});

// ------------------------------------------------------- preview plugins
// The thumbnail pipeline loads every .js file dropped in plugins/.
app.post('/api/preview/run', (req, res) => {
  const results = [];
  for (const name of fs.readdirSync(PLUGINS)) {
    if (!name.endsWith('.js')) continue;
    try {
      delete require.cache[require.resolve(path.join(PLUGINS, name))];
      require(path.join(PLUGINS, name));
      results.push({ plugin: name, status: 'ok' });
    } catch (e) {
      results.push({ plugin: name, status: `error: ${e.message}` });
    }
  }
  res.json({ results });
});

const port = Number(process.env.PORT || 8080);
app.listen(port, '0.0.0.0', () => {
  console.log(`docdrop listening on :${port}`);
});
