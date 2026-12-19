const express = require('express');
const crypto = require('crypto');

const db = require('./db');
const {
  hashPassword,
  verifyPassword,
  signToken,
  requireAuth,
  requireAdmin,
  publicKeyPem,
} = require('./auth');

const app = express();
app.use(express.json());

// Let the web frontend and Burp reach the API directly.
app.use((req, res, next) => {
  res.setHeader('Access-Control-Allow-Origin', req.headers.origin || '*');
  res.setHeader('Access-Control-Allow-Headers', 'Authorization, Content-Type');
  res.setHeader('Access-Control-Allow-Methods', 'GET, POST, OPTIONS');
  if (req.method === 'OPTIONS') {
    return res.sendStatus(204);
  }
  next();
});

// Wrap async handlers so a rejected promise becomes a clean 500.
const wrap = (fn) => (req, res, next) =>
  Promise.resolve(fn(req, res, next)).catch(next);

app.get('/health', (req, res) => {
  res.json({ status: 'ok', service: 'paynest-api' });
});

// The public verification key (clients pin it to validate RS256 tokens).
app.get('/api/pubkey', (req, res) => {
  res.type('application/x-pem-public-key').send(publicKeyPem);
});

// ---------------------------------------------------------------- auth

app.post(
  '/api/auth/login',
  wrap(async (req, res) => {
    const { email, password } = req.body || {};
    if (!email || !password) {
      return res.status(400).json({ error: 'email and password required' });
    }
    const { rows } = await db.query('SELECT * FROM accounts WHERE email = $1', [
      email,
    ]);
    const account = rows[0];
    if (!account || !verifyPassword(password, account.password_hash)) {
      return res.status(401).json({ error: 'invalid credentials' });
    }
    res.json({
      token: signToken(account),
      user: {
        id: account.id,
        email: account.email,
        name: account.display_name,
        role: account.role,
      },
    });
  })
);

app.get('/api/auth/me', requireAuth, (req, res) => {
  res.json({ user: req.user });
});

// Request a password reset. The request id is returned so the UI can
// show progress and let the user come back to the step later.
app.post(
  '/api/auth/forgot',
  wrap(async (req, res) => {
    const { email } = req.body || {};
    if (!email) {
      return res.status(400).json({ error: 'email required' });
    }
    const reply = { ok: true };
    const { rows } = await db.query(
      'SELECT id, password_reset_disabled FROM accounts WHERE email = $1',
      [email]
    );
    const account = rows[0];
    if (account && !account.password_reset_disabled) {
      const token = crypto.randomBytes(24).toString('hex');
      const created = await db.query(
        'INSERT INTO reset_requests (account_id, token) VALUES ($1, $2) RETURNING id',
        [account.id, token]
      );
      reply.requestId = created.rows[0].id;
    }
    res.json(reply);
  })
);

// Status of a reset request (used by the "where is my email?" screen).
app.get(
  '/api/auth/reset/:requestId',
  wrap(async (req, res) => {
    const { rows } = await db.query(
      `SELECT r.id, r.token, r.used, a.email
         FROM reset_requests r
         JOIN accounts a ON a.id = r.account_id
        WHERE r.id = $1`,
      [req.params.requestId]
    );
    const request = rows[0];
    if (!request) {
      return res.status(404).json({ error: 'request not found' });
    }
    res.json({
      id: request.id,
      email: request.email,
      token: request.token,
      used: request.used,
    });
  })
);

app.post(
  '/api/auth/reset',
  wrap(async (req, res) => {
    const { token, password } = req.body || {};
    if (!token || !password) {
      return res.status(400).json({ error: 'token and password required' });
    }
    if (password.length < 8) {
      return res
        .status(400)
        .json({ error: 'password must be at least 8 characters' });
    }
    const { rows } = await db.query(
      'SELECT * FROM reset_requests WHERE token = $1 AND used = FALSE',
      [token]
    );
    const request = rows[0];
    if (!request) {
      return res.status(400).json({ error: 'invalid or expired token' });
    }
    await db.query('UPDATE accounts SET password_hash = $1 WHERE id = $2', [
      hashPassword(password),
      request.account_id,
    ]);
    await db.query('UPDATE reset_requests SET used = TRUE WHERE id = $1', [
      request.id,
    ]);
    await db.query(
      'INSERT INTO audit_log (actor, action, detail) VALUES ($1, $2, $3)',
      [String(request.account_id), 'password.reset', 'Password reset via token']
    );
    res.json({ ok: true });
  })
);

// ------------------------------------------------------------- invoices

app.get(
  '/api/invoices',
  requireAuth,
  wrap(async (req, res) => {
    const { rows } = await db.query(
      `SELECT id, number, amount, status, issued_on
         FROM invoices
        WHERE account_id = $1
        ORDER BY id`,
      [req.user.sub]
    );
    res.json({ invoices: rows });
  })
);

app.get(
  '/api/invoices/:id',
  requireAuth,
  wrap(async (req, res) => {
    const { rows } = await db.query('SELECT * FROM invoices WHERE id = $1', [
      req.params.id,
    ]);
    const invoice = rows[0];
    if (!invoice) {
      return res.status(404).json({ error: 'invoice not found' });
    }
    res.json({ invoice });
  })
);

// --------------------------------------------------------------- wallet

app.get(
  '/api/wallet/me',
  requireAuth,
  wrap(async (req, res) => {
    const { rows } = await db.query(
      'SELECT id, display_name, balance, collections_note FROM accounts WHERE id = $1',
      [req.user.sub]
    );
    const account = rows[0];
    if (!account) {
      return res.status(404).json({ error: 'account not found' });
    }
    const wallet = {
      id: account.id,
      name: account.display_name,
      balance: account.balance,
    };
    if (Number(account.balance) < 0) {
      // Collections notes only surface on overdrawn accounts.
      wallet.collections_note = account.collections_note;
    }
    res.json({ wallet });
  })
);

app.post(
  '/api/wallet/transfer',
  requireAuth,
  wrap(async (req, res) => {
    const { to, amount } = req.body || {};
    const value = Number(amount);
    if (!to || !Number.isFinite(value) || value <= 0) {
      return res
        .status(400)
        .json({ error: 'to and a positive amount are required' });
    }

    const senderResult = await db.query(
      'SELECT id, balance FROM accounts WHERE id = $1',
      [req.user.sub]
    );
    const sender = senderResult.rows[0];
    if (!sender) {
      return res.status(401).json({ error: 'unknown account' });
    }

    const targetResult = await db.query(
      'SELECT id FROM accounts WHERE email = $1 OR id = $2',
      [to, Number.isInteger(Number(to)) ? Number(to) : -1]
    );
    const target = targetResult.rows[0];
    if (!target) {
      return res.status(404).json({ error: 'recipient not found' });
    }

    if (Number(sender.balance) < value) {
      return res.status(400).json({ error: 'insufficient funds' });
    }

    // Risk check before moving money (simulated external service call).
    await new Promise((resolve) => setTimeout(resolve, 75));

    await db.query(
      'UPDATE accounts SET balance = balance - $1 WHERE id = $2',
      [value, sender.id]
    );
    await db.query(
      'UPDATE accounts SET balance = balance + $1 WHERE id = $2',
      [value, target.id]
    );
    await db.query(
      'INSERT INTO ledger (from_account, to_account, amount, memo) VALUES ($1, $2, $3, $4)',
      [sender.id, target.id, value, 'wallet transfer']
    );

    const after = await db.query(
      'SELECT balance FROM accounts WHERE id = $1',
      [sender.id]
    );
    res.json({ ok: true, balance: after.rows[0].balance });
  })
);

// ------------------------------------------------------- support tickets

app.get(
  '/api/support/tickets',
  requireAuth,
  wrap(async (req, res) => {
    const { rows } = await db.query(
      `SELECT id, subject, body, created_at
         FROM support_tickets
        WHERE account_id = $1
        ORDER BY id`,
      [req.user.sub]
    );
    res.json({ tickets: rows });
  })
);

// ---------------------------------------------------------------- admin

app.get(
  '/api/admin/audit-log',
  requireAuth,
  requireAdmin,
  wrap(async (req, res) => {
    const { rows } = await db.query(
      `SELECT id, actor, action, detail, created_at
         FROM audit_log
        ORDER BY id DESC
        LIMIT 50`
    );
    res.json({ entries: rows });
  })
);

// ------------------------------------------------------------- errors

app.use((req, res) => {
  res.status(404).json({ error: 'not found' });
});

app.use((err, req, res, next) => {
  console.error(err);
  res.status(500).json({ error: 'internal error' });
});

const port = Number(process.env.PORT || 3000);
app.listen(port, '0.0.0.0', () => {
  console.log(`paynest-api listening on :${port}`);
});
