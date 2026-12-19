const crypto = require('crypto');
const express = require('express');

const app = express();
app.use(express.json());
app.use(express.urlencoded({ extended: true }));
app.use(express.static(`${__dirname}/public`));

const FLAG = 'FLAG{h0st_h34d3r_p01s0ns_th3_r3s3t_l1nk}';
const PORT = Number(process.env.PORT || 8080);

const users = {
  'admin@inboxly.test': { email: 'admin@inboxly.test', password: crypto.randomBytes(24).toString('hex'), role: 'admin' },
  'alice@test.local': { email: 'alice@test.local', password: 'Alice#2026', role: 'user' }
};
const sessions = new Map(); // token -> email
const resetTokens = new Map(); // token -> email
const mails = []; // { to, subject, body, link, read }
const leaked = []; // tokens captured by the attacker's page

function currentUser(req) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  const email = sessions.get(token);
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

// ------------------------------------------------------ password reset
// SECURITY: the link is built from the Host header (or X-Forwarded-Host),
// so whoever controls that header controls where the token goes.
app.post('/api/forgot', (req, res) => {
  const email = String((req.body && req.body.email) || '');
  const user = users[email];
  if (!user) return res.json({ ok: true }); // no user enumeration

  const token = crypto.randomBytes(16).toString('hex');
  resetTokens.set(token, email);
  const host = req.headers['x-forwarded-host'] || req.headers.host;
  const link = `http://${host}/reset?token=${token}`;
  const mail = { to: email, subject: 'Reset your password', body: `Click here: ${link}`, link, read: false };
  mails.push(mail);

  // The admin's mail client opens the link (the victim clicking).
  if (user.role === 'admin') {
    setTimeout(() => {
      fetch(mail.link).catch(() => {});
    }, 1200);
  }
  res.json({ ok: true, note: 'mail sent' });
});

// The attacker's page: any request under /leak/ records the token.
app.get('/leak/reset', (req, res) => {
  if (req.query.token) leaked.push(String(req.query.token));
  res.type('html').send('<h2>session expired</h2><p>please log in again</p>');
});

app.get('/leak/tokens', (req, res) => {
  res.json({ tokens: leaked });
});

app.post('/api/reset', (req, res) => {
  const { token = '', password = '' } = req.body || {};
  const email = resetTokens.get(String(token));
  if (!email) return res.status(400).json({ error: 'invalid token' });
  // SECURITY: the token is not invalidated after use.
  users[email].password = String(password);
  res.json({ ok: true, email });
});

// The mailbox is readable by its owner (a dev convenience).
app.get('/api/mailbox', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.status(401).json({ error: 'login required' });
  res.json({ mails: mails.filter((m) => m.to === user.email) });
});

app.get('/api/admin/panel', (req, res) => {
  const user = currentUser(req);
  if (!user || user.role !== 'admin') return res.status(403).json({ error: 'admin only' });
  res.json({ panel: 'admin', flag: FLAG });
});

app.listen(PORT, '0.0.0.0', () => {
  console.log(`inboxly on :${PORT}`);
});
