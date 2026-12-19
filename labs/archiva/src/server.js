const AdmZip = require('adm-zip');
const express = require('express');
const fs = require('fs');
const multer = require('multer');
const path = require('path');

const APP = __dirname;
const DOCS = path.join(APP, 'docs');
const JOBS = path.join(APP, 'jobs');
const SECRET = path.join(APP, 'secret');
const TMP = path.join(APP, 'tmp');
for (const dir of [DOCS, JOBS, SECRET, TMP]) fs.mkdirSync(dir, { recursive: true });

const app = express();
app.use(express.json());
app.use('/docs', express.static(DOCS));
app.use(express.static(path.join(APP, 'public')));

const upload = multer({ dest: TMP });

// Import a zip of documents.
app.post('/api/import', upload.single('archive'), (req, res) => {
  if (!req.file) return res.status(400).json({ error: 'archive field required' });
  const batch = Date.now().toString(36);
  const dest = path.join(DOCS, batch);

  try {
    const zip = new AdmZip(req.file.path);
    const written = [];
    // SECURITY: the entry name is joined onto the destination without
    // checking that the result stays inside it.
    for (const entry of zip.getEntries()) {
      if (entry.isDirectory) continue;
      const target = path.join(dest, entry.entryName);
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, entry.getData());
      written.push(entry.entryName);
    }
    res.json({ batch, url: `/docs/${batch}/`, entries: written });
  } catch (e) {
    res.status(400).json({ error: e.message });
  } finally {
    fs.rmSync(req.file.path, { force: true });
  }
});

// The preview worker loads every job script.
app.post('/api/jobs/run', (req, res) => {
  const results = [];
  for (const name of fs.readdirSync(JOBS)) {
    if (!name.endsWith('.js')) continue;
    try {
      delete require.cache[require.resolve(path.join(JOBS, name))];
      require(path.join(JOBS, name));
      results.push({ job: name, status: 'ok' });
    } catch (e) {
      results.push({ job: name, status: `error: ${e.message}` });
    }
  }
  res.json({ results });
});

const port = Number(process.env.PORT || 8080);
app.listen(port, '0.0.0.0', () => {
  console.log(`archiva on :${port}`);
});
