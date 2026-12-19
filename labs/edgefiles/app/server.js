const express = require('express');

const app = express();

// A small "download helper": lets the site hand big files to nginx.
// SECURITY: the requested name goes straight into X-Accel-Redirect, and the
// /private/ location trusts whatever nginx is told to serve.
app.get('/fetch', (req, res) => {
  const file = String(req.query.file || '');
  if (!file) return res.status(400).json({ error: 'file required' });
  res.setHeader('X-Accel-Redirect', `/private/${file}`);
  res.end();
});

app.get('/health', (req, res) => {
  res.json({ status: 'ok' });
});

app.listen(3000, '0.0.0.0', () => {
  console.log('edgefiles app on :3000');
});
