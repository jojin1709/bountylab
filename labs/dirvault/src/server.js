const crypto = require('crypto');
const express = require('express');
const ldap = require('ldapjs');

const PORT = Number(process.env.PORT || 8080);
const LDAP_PORT = 1389;

// ---------------------------------------------------------------- data
// Fictional directory entries (LDAP attributes are multi-valued strings).
const entries = [
  {
    dn: 'uid=admin,ou=people,dc=bountylab,dc=local',
    objectClass: ['top', 'person', 'inetOrgPerson'],
    uid: 'admin',
    cn: 'Directory Admin',
    userPassword: 'Adm1n-S3cret-Pw!',
    description: 'FLAG(ld4p_s34rch_w1ldc4rd_l34ks_4ttr1but3s)'
  },
  {
    dn: 'uid=alice,ou=people,dc=bountylab,dc=local',
    objectClass: ['top', 'person', 'inetOrgPerson'],
    uid: 'alice',
    cn: 'Alice',
    userPassword: 'Alice#2026',
    description: 'standard user'
  },
  {
    dn: 'uid=bob,ou=people,dc=bountylab,dc=local',
    objectClass: ['top', 'person', 'inetOrgPerson'],
    uid: 'bob',
    cn: 'Bob',
    userPassword: 'Bob#2026',
    description: 'standard user'
  }
];

// ------------------------------------------------------- LDAP server
const ldapServer = ldap.createServer();

ldapServer.bind('dc=bountylab,dc=local', (req, res, next) => {
  // The app binds anonymously; accept it.
  res.end();
  return next();
});

ldapServer.search('dc=bountylab,dc=local', (req, res, next) => {
  for (const entry of entries) {
    // ldapjs matches the parsed filter against each entry's attributes.
    if (req.filter.matches(entry)) {
      res.send({ dn: entry.dn, attributes: entry });
    }
  }
  res.end();
  return next();
});

ldapServer.listen(LDAP_PORT, '127.0.0.1', () => {
  console.log(`ldap on 127.0.0.1:${LDAP_PORT}`);
});

const client = ldap.createClient({ url: `ldap://127.0.0.1:${LDAP_PORT}` });

// ldapjs returns attributes as an array of { type, values }: read one value.
function attr(entry, name) {
  const found = (entry.attributes || []).find((a) => a.type === name);
  if (!found) return '';
  const values = found.values || found.vals || [];
  return String(values[0] ?? '');
}

// Run one search with a raw filter string (the injection point).
function search(filter) {
  return new Promise((resolve, reject) => {
    const results = [];
    client.search('dc=bountylab,dc=local', { filter }, (error, response) => {
      if (error) return reject(error);
      response.on('searchEntry', (entry) => results.push(entry.pojo));
      response.on('error', reject);
      response.on('end', () => resolve(results));
    });
  });
}

// ---------------------------------------------------------------- app
const app = express();
app.use(express.json());
app.use(express.urlencoded({ extended: true }));

const sessions = new Map(); // token -> uid

app.post('/api/login', async (req, res) => {
  const { username = '', password = '' } = req.body || {};
  try {
    // SECURITY: raw values are concatenated into the LDAP filter.
    const results = await search(`(&(uid=${username})(userPassword=${password}))`);
    if (!results.length) return res.status(401).json({ error: 'invalid credentials' });
    const uid = attr(results[0], 'uid');
    const token = crypto.randomUUID();
    sessions.set(token, uid);
    res.json({ token, user: { uid } });
  } catch (e) {
    res.status(400).json({ error: e.message });
  }
});

// SECURITY: same concatenation in the people search.
app.get('/api/people', async (req, res) => {
  const q = String(req.query.q || '');
  try {
    const results = await search(`(&(objectClass=*)(uid=*${q}*))`);
    res.json({
      people: results.map((entry) => ({
        uid: attr(entry, 'uid'),
        cn: attr(entry, 'cn'),
        description: attr(entry, 'description')
      }))
    });
  } catch (e) {
    res.status(400).json({ error: e.message });
  }
});

app.get('/api/admin/panel', (req, res) => {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  if (sessions.get(token) !== 'admin') {
    return res.status(403).json({ error: 'admin only' });
  }
  res.json({ panel: 'directory', flag: 'FLAG(ld4p_l0g1n_byp4ss_w1th_4_f1lt3r)' });
});

app.get('/', (req, res) => {
  res.type('html').send(`<!doctype html><html><head><title>DirVault</title>
  <style>body{font-family:system-ui;background:#f5f5f7;margin:0}header{background:#fff;border-bottom:1px solid #e5e5ea;padding:14px 24px;font-weight:700}header span{color:#0071e3}main{max-width:720px;margin:28px auto;padding:0 16px}.card{background:#fff;border:1px solid #e5e5ea;border-radius:14px;padding:18px;margin-bottom:14px}code{background:#f5f5f7;padding:2px 6px;border-radius:6px}</style>
  </head><body><header>Dir<span>Vault</span></header><main>
  <div class="card"><h2>LDAP directory portal</h2>
  <p>Endpoints: <code>POST /api/login</code> { username, password },
  <code>GET /api/people?q=</code>, <code>GET /api/admin/panel</code> (Bearer).</p>
  <p>Known accounts: <code>alice / Alice#2026</code>, <code>bob / Bob#2026</code>.</p></div>
  </main></body></html>`);
});

app.listen(PORT, '0.0.0.0', () => {
  console.log(`dirvault on :${PORT}`);
});
