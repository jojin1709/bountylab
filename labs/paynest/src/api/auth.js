const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const jwt = require('jsonwebtoken');

// Keys live next to this file in the image (see Dockerfile: COPY keys ./keys).
const KEYS_DIR = process.env.JWT_KEYS_DIR || path.join(__dirname, 'keys');
const PRIVATE_KEY = fs.readFileSync(
  process.env.JWT_PRIVATE_KEY_PATH || path.join(KEYS_DIR, 'private.pem'),
  'utf8'
);
const PUBLIC_KEY = fs.readFileSync(
  process.env.JWT_PUBLIC_KEY_PATH || path.join(KEYS_DIR, 'public.pem'),
  'utf8'
);

/// Hash a password with scrypt; stored as `<salt-hex>:<hash-hex>`.
function hashPassword(password) {
  const salt = crypto.randomBytes(16);
  const hash = crypto.scryptSync(password, salt, 64);
  return `${salt.toString('hex')}:${hash.toString('hex')}`;
}

function verifyPassword(password, stored) {
  const [saltHex, hashHex] = (stored || '').split(':');
  if (!saltHex || !hashHex) return false;
  const salt = Buffer.from(saltHex, 'hex');
  const expected = Buffer.from(hashHex, 'hex');
  const actual = crypto.scryptSync(password, salt, expected.length);
  return crypto.timingSafeEqual(actual, expected);
}

function signToken(user) {
  return jwt.sign(
    {
      sub: user.id,
      email: user.email,
      role: user.role,
      name: user.display_name,
    },
    PRIVATE_KEY,
    { algorithm: 'RS256', expiresIn: '2h' }
  );
}

// Hand-rolled verification (the kind you find in "we don't need a library"
// code): parses the token, then checks the signature according to the
// algorithm *the token itself* claims.
function verifyToken(token) {
  const parts = (token || '').split('.');
  if (parts.length !== 3) throw new Error('malformed token');
  const [headerB64, payloadB64, signatureB64] = parts;
  const header = JSON.parse(Buffer.from(headerB64, 'base64url').toString());
  const data = `${headerB64}.${payloadB64}`;
  const signature = Buffer.from(signatureB64, 'base64url');

  let valid = false;
  if (header.alg === 'RS256') {
    valid = crypto.verify('sha256', Buffer.from(data), PUBLIC_KEY, signature);
  } else if (header.alg === 'HS256') {
    // "legacy partners sign with the key they were given"
    const expected = crypto.createHmac('sha256', PUBLIC_KEY).update(data).digest();
    valid =
      expected.length === signature.length &&
      crypto.timingSafeEqual(expected, signature);
  }
  if (!valid) throw new Error('bad signature');
  return JSON.parse(Buffer.from(payloadB64, 'base64url').toString());
}

function requireAuth(req, res, next) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : null;
  if (!token) {
    return res.status(401).json({ error: 'missing bearer token' });
  }
  try {
    req.user = verifyToken(token);
    next();
  } catch {
    return res.status(401).json({ error: 'invalid token' });
  }
}

function requireAdmin(req, res, next) {
  if (req.user && req.user.role === 'admin') {
    return next();
  }
  return res.status(403).json({ error: 'admin privileges required' });
}

module.exports = {
  hashPassword,
  verifyPassword,
  signToken,
  requireAuth,
  requireAdmin,
  publicKeyPem: PUBLIC_KEY,
};
