const crypto = require('crypto');
const express = require('express');

const app = express();
app.use(express.urlencoded({ extended: true }));
app.use(express.json());

// ---------------------------------------------------------------- data
const users = {
  'alice@test.local': {
    email: 'alice@test.local',
    password: 'Alice#2026',
    balance: 100
  }
};
const sessions = new Map(); // sid -> email
const carts = new Map(); // sid -> Map(productId -> qty)
const orders = []; // { id, email, items, total, paid, note }
const coupons = new Map([
  ['WELCOME10', { code: 'WELCOME10', percent: 10, usesLeft: 1 }]
]);
const appliedCoupons = new Map(); // sid -> [{ code, percent }]

const products = [
  { id: 1, name: 'Sticker Pack', price: 5 },
  { id: 2, name: 'Mug', price: 12 },
  { id: 3, name: 'Hoodie', price: 45 },
  { id: 4, name: 'Golden Widget', price: 500, premium: true },
  { id: 5, name: 'Silver Doohickey', price: 650, premium: true },
  { id: 6, name: 'Bronze Thingamajig', price: 800, premium: true }
];

const product = (id) => products.find((p) => p.id === Number(id));

// ------------------------------------------------------------- helpers
function cookieSid(req) {
  for (const part of (req.headers.cookie || '').split(';')) {
    const [key, ...rest] = part.trim().split('=');
    if (key === 'sid') return rest.join('=');
  }
  return '';
}
const currentUser = (req) => users[sessions.get(cookieSid(req))];
const cartOf = (req) => {
  const sid = cookieSid(req);
  if (!carts.has(sid)) carts.set(sid, new Map());
  return carts.get(sid);
};
function cartTotal(req) {
  let total = 0;
  for (const [id, qty] of cartOf(req)) total += product(id).price * qty;
  return total;
}
function discount(req) {
  return (appliedCoupons.get(cookieSid(req)) || []).reduce((sum, c) => sum + c.percent, 0);
}

function page(req, body) {
  const user = currentUser(req);
  const cart = [...cartOf(req).entries()]
    .map(([id, qty]) => {
      const p = product(id);
      return `<tr><td>${p.name}</td><td>${qty}</td><td>$${(p.price * qty).toFixed(2)}</td></tr>`;
    })
    .join('');
  const total = cartTotal(req);
  const off = discount(req);
  const payable = total * (1 - off / 100);
  const couponList = (appliedCoupons.get(cookieSid(req)) || [])
    .map((c) => `<span class="tag">${c.code} -${c.percent}%</span>`)
    .join(' ');
  const orderList = orders
    .filter((o) => user && o.email === user.email)
    .map(
      (o) =>
        `<li>#${o.id} paid $${o.paid.toFixed(2)} (list $${o.total.toFixed(2)}) ${o.note ? `<em>${o.note}</em>` : ''}</li>`
    )
    .join('');

  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>CouponKart</title>
  <style>
    body { font-family: -apple-system, 'Segoe UI', system-ui, sans-serif; margin: 0; background: #f5f5f7; color: #1d1d1f; }
    header { background: #fff; border-bottom: 1px solid #e5e5ea; padding: 14px 24px; display: flex; justify-content: space-between; }
    header .brand { font-weight: 700; } header .brand span { color: #ff8a1f; }
    main { max-width: 900px; margin: 28px auto; padding: 0 16px; display: grid; grid-template-columns: 1fr 340px; gap: 16px; align-items: start; }
    @media (max-width: 800px) { main { grid-template-columns: 1fr; } }
    .card { background: #fff; border: 1px solid #e5e5ea; border-radius: 14px; padding: 18px; margin-bottom: 14px; }
    h2 { font-size: 15px; margin: 0 0 10px; }
    table { width: 100%; border-collapse: collapse; font-size: 13.5px; }
    th, td { text-align: left; padding: 6px 4px; border-bottom: 1px solid #e5e5ea; }
    th { color: #6e6e73; font-size: 11px; text-transform: uppercase; }
    input, button { font: inherit; }
    input { padding: 7px 10px; border: 1px solid #e5e5ea; border-radius: 9px; background: #f5f5f7; width: 70px; }
    button { padding: 7px 14px; border: 0; border-radius: 9px; background: #ff8a1f; color: #1b1b1b; font-weight: 600; cursor: pointer; }
    button.ghost { background: none; border: 1px solid #e5e5ea; color: #6e6e73; font-weight: 500; }
    .row { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
    .muted { color: #6e6e73; font-size: 13px; }
    .tag { display: inline-block; font-size: 11px; padding: 2px 8px; border: 1px solid #e5e5ea; border-radius: 999px; color: #6e6e73; margin-right: 4px; }
    .price { font-weight: 600; }
  </style></head><body>
  <header><span class="brand">Coupon<span>Kart</span></span>
    <span class="muted">${user ? `${user.email} · balance $${user.balance.toFixed(2)}` : 'not signed in'}</span></header>
  <main>
    <div>
      <div class="card"><h2>Products</h2>
        ${products
          .map(
            (p) => `<div class="row" style="justify-content: space-between; border-bottom: 1px solid #e5e5ea; padding: 8px 0">
            <div><b>${p.name}</b> <span class="muted">$${p.price.toFixed(2)}${p.premium ? ' · premium' : ''}</span></div>
            <form method="POST" action="/cart/add" class="row">
              <input type="hidden" name="productId" value="${p.id}">
              <input name="qty" value="1" style="width: 64px">
              <button>Add</button>
            </form>
          </div>`
          )
          .join('')}
      </div>
      <div class="card"><h2>Your orders</h2>
        ${orderList ? `<ul class="muted">${orderList}</ul>` : '<p class="muted">No orders yet.</p>'}
      </div>
      ${body}
    </div>

    <div>
      <div class="card"><h2>Cart</h2>
        <table><thead><tr><th>Item</th><th>Qty</th><th>Price</th></tr></thead><tbody>${cart || '<tr><td colspan="3" class="muted">Empty</td></tr>'}</tbody></table>
        <p class="muted" style="margin-top: 10px">Subtotal $${total.toFixed(2)} · discount ${off}% ${couponList}</p>
        <p class="price">Payable $${payable.toFixed(2)}</p>
        <form method="POST" action="/cart/coupon" class="row" style="margin: 10px 0">
          <input name="code" value="WELCOME10" style="width: 130px">
          <button class="ghost">Apply coupon</button>
        </form>
        <form method="POST" action="/checkout" class="row">
          <input type="hidden" name="price" value="${payable.toFixed(2)}">
          <button>Checkout</button>
        </form>
      </div>
      <div class="card"><h2>Session</h2>
        ${user ? '' : `<form method="POST" action="/login" class="row">
          <input name="email" value="alice@test.local" style="width: 170px">
          <input name="password" type="password" value="Alice#2026" style="width: 130px">
          <button>Sign in</button></form>`}
        <p class="muted">alice@test.local / Alice#2026</p>
      </div>
    </div>
  </main></body></html>`;
}

// ---------------------------------------------------------------- routes
app.post('/login', (req, res) => {
  const { email = '', password = '' } = req.body || {};
  const user = users[email];
  if (!user || user.password !== password) return res.redirect('/');
  const sid = crypto.randomUUID();
  sessions.set(sid, email);
  res.setHeader('Set-Cookie', `sid=${sid}; Path=/`);
  res.redirect('/');
});

app.get('/', (req, res) => {
  res.type('html').send(page(req, ''));
});

app.post('/cart/add', (req, res) => {
  const { productId = '', qty = '1' } = req.body || {};
  const p = product(productId);
  const amount = Number(qty);
  if (!p || !Number.isFinite(amount)) return res.redirect('/');
  // SECURITY: no check for negative quantities.
  const cart = cartOf(req);
  cart.set(p.id, (cart.get(p.id) || 0) + amount);
  res.redirect('/');
});

// SECURITY: check-then-write across an async gap (race condition).
app.post('/cart/coupon', (req, res) => {
  const code = String((req.body && req.body.code) || '').toUpperCase();
  const coupon = coupons.get(code);
  if (!coupon || coupon.usesLeft <= 0) {
    return res.redirect('/');
  }
  const sid = cookieSid(req);
  setTimeout(() => {
    coupon.usesLeft -= 1;
    const list = appliedCoupons.get(sid) || [];
    list.push({ code: coupon.code, percent: coupon.percent });
    appliedCoupons.set(sid, list);
  }, 100);
  res.redirect('/');
});

app.post('/checkout', (req, res) => {
  const user = currentUser(req);
  if (!user) return res.redirect('/');

  const total = cartTotal(req);
  const off = discount(req);
  const expected = total * (1 - off / 100);
  // SECURITY: the client sends the price it is going to pay.
  const paid = Number(req.body && req.body.price);
  if (!Number.isFinite(paid)) return res.redirect('/');

  if (user.balance < paid) {
    return res.type('html').send(page(req, '<div class="card"><h2>Checkout failed</h2><p class="muted">Not enough balance.</p></div>'));
  }

  user.balance -= paid;
  const items = [...cartOf(req).entries()].map(([id, qty]) => ({ id, qty }));
  cartOf(req).clear();
  appliedCoupons.delete(cookieSid(req));

  let note = '';
  if (paid < 0) {
    note = 'FLAG{n3g4t1v3_qu4nt1ty_cr3d1ts_y0ur_b4l4nc3}';
  } else if (paid < expected * 0.5 && expected > 0) {
    note = 'FLAG{cl13nt_s3nt_pr1c3_1s_trust3d}';
  } else if (items.some((i) => i.qty < 0)) {
    note = 'FLAG{n3g4t1v3_qu4nt1ty_cr3d1ts_y0ur_b4l4nc3}';
  }
  orders.push({ id: orders.length + 1, email: user.email, items, total, paid, note });
  res.redirect('/');
});

// SECURITY: a stacked coupon is reported with its internal note.
app.get('/api/coupons', (req, res) => {
  const coupon = coupons.get('WELCOME10');
  const stacked = (appliedCoupons.get(cookieSid(req)) || []).length > 1;
  res.json({
    coupons: [...coupons.values()].map((c) => ({ code: c.code, percent: c.percent, usesLeft: c.usesLeft })),
    note: stacked ? 'FLAG{c0up0n_r4c3_st4cks_th3_d1sc0unt}' : undefined
  });
});

const port = Number(process.env.PORT || 8080);
app.listen(port, '0.0.0.0', () => {
  console.log(`couponkart on :${port}`);
});
