const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const express = require('express');

const KEYS = path.join(__dirname, 'keys');
const UPLOADS = path.join(__dirname, 'uploads');
fs.mkdirSync(UPLOADS, { recursive: true });

const FLAGS = {
  none: 'FLAG{4lg_n0n3_4cc3pt3d_4s_v4l1d}',
  kid: 'FLAG{k1d_p4th_tr4v3rs4l_s3l3cts_th3_k3y}',
  jku: 'FLAG{jku_h34d3r_trusts_4tt4ck3r_jwks}'
};

const users = {
  'alice@test.local': { email: 'alice@test.local', password: 'Alice#2026', role: 'user' },
  'bob@test.local': { email: 'bob@test.local', password: 'Bob#2026', role: 'user' },
  'admin@tokentavern.test': {
    email: 'admin@tokentavern.test',
    password: crypto.randomBytes(24).toString('hex'),
    role: 'admin'
  }
};

const app = express();
app.use(express.json({ limit: '1mb' }));
app.use('/uploads', express.static(UPLOADS));

const b64 = (value) => Buffer.from(value).toString('base64url');

function decode(token) {
  const [header, payload, sig] = String(token || '').split('.');
  return {
    header: JSON.parse(Buffer.from(header, 'base64url').toString()),
    payload: JSON.parse(Buffer.from(payload, 'base64url').toString()),
    data: `${header}.${payload}`,
    sig
  };
}

// ---------------------------------------------------------------- issuing
app.post('/api/login', (req, res) => {
  const { email = '', password = '' } = req.body || {};
  const user = users[email];
  if (!user || user.password !== password) {
    return res.status(401).json({ error: 'invalid credentials' });
  }
  const header = b64(JSON.stringify({ alg: 'HS256', typ: 'JWT', kid: 'hs256.key' }));
  const payload = b64(JSON.stringify({ sub: user.email, role: user.role, iat: Date.now() }));
  const secret = fs.readFileSync(path.join(KEYS, 'hs256.key'));
  const sig = crypto.createHmac('sha256', secret).update(`${header}.${payload}`).digest('base64url');
  res.json({ token: `${header}.${payload}.${sig}` });
});

// -------------------------------------------------------------- verifiers
// 1) Legacy middleware: "none" means unsigned (CWE-347).
function verifyLegacy(token) {
  const { header, payload } = decode(token);
  if (header.alg === 'none') return payload;
  throw new Error('legacy tokens must be alg none');
}

// 2) Standard middleware: the key id selects the HMAC secret file (CWE-22).
function verifyKid(token) {
  const { header, payload, data, sig } = decode(token);
  if (header.alg !== 'HS256') throw new Error('unsupported alg');
  const keyFile = path.join(KEYS, header.kid || 'hs256.key');
  const secret = fs.readFileSync(keyFile);
  const expected = crypto.createHmac('sha256', secret).update(data).digest();
  if (!crypto.timingSafeEqual(expected, Buffer.from(sig, 'base64url'))) {
    throw new Error('bad signature');
  }
  return payload;
}

// 3) SSO middleware: trusts the JWKS URL in the jku header (CWE-918/CWE-347).
async function verifyJku(token) {
  const { header, payload, data, sig } = decode(token);
  if (header.alg !== 'RS256') throw new Error('unsupported alg');
  if (!header.jku) throw new Error('missing jku');
  const jwks = await (await fetch(header.jku)).json();
  const key = (jwks.keys || []).find((k) => k.kid === header.kid);
  if (!key) throw new Error('unknown key id');
  const publicKey = crypto.createPublicKey({
    key: { kty: 'RSA', n: key.n, e: key.e },
    format: 'jwk'
  });
  if (!crypto.verify('sha256', Buffer.from(data), publicKey, Buffer.from(sig, 'base64url'))) {
    throw new Error('bad signature');
  }
  return payload;
}

const requireAdmin = (payload, res) => {
  if (!payload || payload.role !== 'admin') {
    res.status(403).json({ error: 'admin only' });
    return false;
  }
  return true;
};

// ------------------------------------------------------------- endpoints
app.get('/api/admin/users', (req, res) => {
  try {
    if (requireAdmin(verifyLegacy(req.query.token), res)) {
      res.json({ panel: 'users', flag: FLAGS.none });
    }
  } catch (e) {
    res.status(401).json({ error: e.message });
  }
});

app.get('/api/admin/audit', (req, res) => {
  try {
    if (requireAdmin(verifyKid(req.query.token), res)) {
      res.json({ panel: 'audit', flag: FLAGS.kid });
    }
  } catch (e) {
    res.status(401).json({ error: e.message });
  }
});

app.get('/api/admin/billing', async (req, res) => {
  try {
    if (requireAdmin(await verifyJku(req.query.token), res)) {
      res.json({ panel: 'billing', flag: FLAGS.jku });
    }
  } catch (e) {
    res.status(401).json({ error: e.message });
  }
});

// Attacker-controlled content host (avatars are JSON here).
app.post('/api/uploads', (req, res) => {
  const { name = 'file.json', content = {} } = req.body || {};
  const safe = path.basename(String(name));
  fs.writeFileSync(path.join(UPLOADS, safe), JSON.stringify(content, null, 2));
  res.json({ url: `/uploads/${safe}` });
});

app.get('/', (req, res) => {
  res.type('text/html').send(`<!doctype html><html><head><title>TokenTavern</title>
  <style>body{font-family:system-ui;background:#f5f5f7;margin:0}header{background:#fff;border-bottom:1px solid #e5e5ea;padding:14px 24px;font-weight:700}header span{color:#b45309}main{max-width:720px;margin:28px auto;padding:0 16px}.card{background:#fff;border:1px solid #e5e5ea;border-radius:14px;padding:18px;margin-bottom:14px}code{background:#f5f5f7;padding:2px 6px;border-radius:6px}</style>
  </head><body><header>Token<span>Tavern</span></header><main>
  <div class="card"><h2>Session service</h2>
  <p>Log in at <code>POST /api/login</code> with
  <code>alice@test.local / Alice#2026</code> and use the token:
  <code>GET /api/admin/&lt;panel&gt;?token=…</code>.</p>
  <p>Three admin panels: <code>users</code>, <code>audit</code>, <code>billing</code>.</p></div>
  </main></body></html>`);
});

const port = Number(process.env.PORT || 8080);
app.listen(port, '0.0.0.0', () => {
  console.log(`tokentavern on :${port}`);
});
