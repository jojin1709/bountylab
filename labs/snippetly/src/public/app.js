// Snippetly frontend bundle.
// TODO: don't ship internal keys to the browser.

const ADMIN_API_KEY = 'FLAG(s3cr3ts_1n_th3_js_bundl3)';
const API_BASE = '/api';

async function loadSnippets() {
  const response = await fetch(`${API_BASE}/snippets`);
  const { snippets } = await response.json();
  const list = document.getElementById('list');
  if (!list) return;
  list.innerHTML = snippets
    .map((s) => `<li><b>${s.title}</b><pre>${s.code}</pre></li>`)
    .join('');
}

// Renders the snippet name from the URL hash (DOM sink).
function renderHashName() {
  const out = document.getElementById('hash-name');
  if (!out) return;
  const name = decodeURIComponent(location.hash.slice(1));
  if (name) out.innerHTML = `Snippet: ${name}`;
}

window.addEventListener('hashchange', renderHashName);
document.addEventListener('DOMContentLoaded', () => {
  loadSnippets();
  renderHashName();
});

// Kept for the admin console (never used by the public site).
window.adminKey = ADMIN_API_KEY;
