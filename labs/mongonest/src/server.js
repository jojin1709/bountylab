const crypto = require('crypto');
const express = require('express');
const { MongoClient } = require('mongodb');

const app = express();
app.use(express.json());
// Extended query parsing: ?title[$ne]=x becomes { title: { $ne: 'x' } }.
app.set('query parser', 'extended');
app.use(express.static(`${__dirname}/public`));

const sessions = new Map(); // token -> user document

function currentUser(req) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  return sessions.get(token) || null;
}

async function main() {
  const client = await MongoClient.connect(process.env.MONGO_URL || 'mongodb://db:27017');
  const db = client.db('mongonest');

  app.post('/api/login', async (req, res) => {
    const { email = '', password = '' } = req.body || {};
    try {
      // SECURITY: the raw body values go into the query, so an object like
      // {"$ne": null} becomes a Mongo operator.
      const user = await db.collection('users').findOne({ email, password });
      if (!user) return res.status(401).json({ error: 'invalid credentials' });
      const token = crypto.randomUUID();
      sessions.set(token, user);
      res.json({ token, user: { email: user.email, role: user.role } });
    } catch (e) {
      res.status(500).json({ error: e.message });
    }
  });

  app.get('/api/notes', async (req, res) => {
    const user = currentUser(req);
    if (!user) return res.status(401).json({ error: 'login required' });
    // SECURITY: the whole query object comes from the query string and
    // there is no owner filter.
    const query = {};
    if (req.query.title) query.title = req.query.title;
    const notes = await db.collection('notes').find(query).toArray();
    res.json({ notes: notes.map(({ _id, ...note }) => note) });
  });

  app.get('/api/notes/:id', async (req, res) => {
    const user = currentUser(req);
    if (!user) return res.status(401).json({ error: 'login required' });
    // SECURITY: no ownership check.
    const note = await db.collection('notes').findOne({ id: Number(req.params.id) });
    if (!note) return res.status(404).json({ error: 'not found' });
    const { _id, ...clean } = note;
    res.json({ note: clean });
  });

  app.get('/api/admin/panel', (req, res) => {
    const user = currentUser(req);
    if (!user || user.role !== 'admin') return res.status(403).json({ error: 'admin only' });
    res.json({ panel: 'staff', flag: 'FLAG{n0sql_l0g1n_byp4ss_0p3r4t0r}' });
  });

  const port = Number(process.env.PORT || 8080);
  app.listen(port, '0.0.0.0', () => console.log(`mongonest on :${port}`));
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
