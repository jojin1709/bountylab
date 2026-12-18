/* PayNest frontend — intentionally vulnerable lab. */
'use strict';

const state = {
  token: localStorage.getItem('paynest_token') || null,
  user: JSON.parse(localStorage.getItem('paynest_user') || 'null'),
};

const $ = (sel) => document.querySelector(sel);

async function api(path, options = {}) {
  const headers = { ...(options.headers || {}) };
  if (state.token) headers.Authorization = `Bearer ${state.token}`;
  if (options.body) headers['Content-Type'] = 'application/json';
  const res = await fetch(path, {
    ...options,
    headers,
    body: options.body ? JSON.stringify(options.body) : undefined,
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data;
}

// ------------------------------------------------------------- session

function showApp() {
  $('#view-login').classList.add('hidden');
  $('#view-app').classList.remove('hidden');
  $('#user-chip').classList.remove('hidden');
  $('#user-chip').textContent = `${state.user.name} · ${state.user.email}`;
  loadInvoices();
}

function showLogin() {
  $('#view-app').classList.add('hidden');
  $('#view-login').classList.remove('hidden');
  $('#user-chip').classList.add('hidden');
}

$('#login-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const errorBox = $('#login-error');
  errorBox.classList.add('hidden');
  try {
    const data = await api('/api/auth/login', {
      method: 'POST',
      body: {
        email: $('#login-email').value.trim(),
        password: $('#login-password').value,
      },
    });
    state.token = data.token;
    state.user = data.user;
    localStorage.setItem('paynest_token', data.token);
    localStorage.setItem('paynest_user', JSON.stringify(data.user));
    showApp();
  } catch (err) {
    errorBox.textContent = err.message;
    errorBox.classList.remove('hidden');
  }
});

$('#logout').addEventListener('click', () => {
  state.token = null;
  state.user = null;
  localStorage.removeItem('paynest_token');
  localStorage.removeItem('paynest_user');
  showLogin();
});

// ---------------------------------------------------------------- tabs

document.querySelectorAll('.tab[data-tab]').forEach((button) => {
  button.addEventListener('click', () => {
    document
      .querySelectorAll('.tab[data-tab]')
      .forEach((b) => b.classList.remove('active'));
    button.classList.add('active');
    document
      .querySelectorAll('.tab-panel')
      .forEach((panel) => panel.classList.add('hidden'));
    $(`#tab-${button.dataset.tab}`).classList.remove('hidden');
    if (button.dataset.tab === 'wallet') loadWallet();
    if (button.dataset.tab === 'tickets') loadTickets();
  });
});

// ----------------------------------------------------------- invoices

async function loadInvoices() {
  const body = $('#invoice-rows');
  body.innerHTML = '<tr><td colspan="5" class="muted">Loading…</td></tr>';
  try {
    const data = await api('/api/invoices');
    body.innerHTML = '';
    for (const invoice of data.invoices) {
      const row = document.createElement('tr');
      row.innerHTML = `
        <td>${invoice.id}</td>
        <td>${invoice.number}</td>
        <td>$${Number(invoice.amount).toFixed(2)}</td>
        <td><span class="badge ${invoice.status}">${invoice.status}</span></td>
        <td><button class="link" data-id="${invoice.id}">View</button></td>`;
      row.querySelector('button').addEventListener('click', () =>
        viewInvoice(invoice.id)
      );
      body.appendChild(row);
    }
  } catch (err) {
    body.innerHTML = `<tr><td colspan="5" class="error">${err.message}</td></tr>`;
  }
}

async function viewInvoice(id) {
  try {
    const data = await api(`/api/invoices/${id}`);
    $('#invoice-detail').classList.remove('hidden');
    $('#invoice-json').textContent = JSON.stringify(data.invoice, null, 2);
  } catch (err) {
    $('#invoice-detail').classList.remove('hidden');
    $('#invoice-json').textContent = err.message;
  }
}

// ------------------------------------------------------------- wallet

async function loadWallet() {
  try {
    const data = await api('/api/wallet/me');
    $('#wallet-balance').textContent = `$${Number(data.wallet.balance).toFixed(2)}`;
    const note = $('#wallet-note');
    if (data.wallet.collections_note) {
      note.textContent = data.wallet.collections_note;
      note.classList.remove('hidden');
    } else {
      note.classList.add('hidden');
    }
  } catch (err) {
    $('#wallet-balance').textContent = err.message;
  }
}

$('#transfer-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const result = $('#transfer-result');
  result.classList.remove('hidden');
  try {
    const data = await api('/api/wallet/transfer', {
      method: 'POST',
      body: {
        to: $('#transfer-to').value.trim(),
        amount: $('#transfer-amount').value,
      },
    });
    result.textContent = `Sent. New balance: $${Number(data.balance).toFixed(2)}`;
    loadWallet();
  } catch (err) {
    result.textContent = err.message;
  }
});

// ----------------------------------------------------------- tickets

async function loadTickets() {
  const list = $('#ticket-list');
  list.innerHTML = '<p class="muted">Loading…</p>';
  try {
    const data = await api('/api/support/tickets');
    if (!data.tickets.length) {
      list.innerHTML = '<p class="muted">No tickets on your account.</p>';
      return;
    }
    list.innerHTML = data.tickets
      .map(
        (t) => `
        <article class="ticket">
          <h3>#${t.id} · ${t.subject}</h3>
          <p>${t.body}</p>
        </article>`
      )
      .join('');
  } catch (err) {
    list.innerHTML = `<p class="error">${err.message}</p>`;
  }
}

// --------------------------------------------------------- boot state

if (state.token && state.user) {
  showApp();
} else {
  showLogin();
}
