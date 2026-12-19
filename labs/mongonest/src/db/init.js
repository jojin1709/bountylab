// Seed data for MongoNest (run once by the mongo image).
db = db.getSiblingDB('mongonest');

db.users.insertMany([
  {
    email: 'admin@mongonest.test',
    password: 'random-' + new Date().getTime(),
    role: 'admin',
    name: 'MongoNest Admin'
  },
  { email: 'alice@test.local', password: 'Alice#2026', role: 'user', name: 'Alice' },
  { email: 'bob@test.local', password: 'Bob#2026', role: 'user', name: 'Bob' }
]);

db.notes.insertMany([
  { id: 1, owner: 'alice@test.local', title: 'groceries', body: 'milk, eggs' },
  {
    id: 2,
    owner: 'bob@test.local',
    title: 'tax',
    body: 'receipts in the drawer - internal: FLAG{n0t3_1d0r_4g41n}'
  },
  { id: 3, owner: 'alice@test.local', title: 'deploy', body: 'check staging logs' },
  {
    id: 4,
    owner: 'admin@mongonest.test',
    title: 'staff audit',
    body: 'internal: FLAG{n0sql_s34rch_r3turns_4ll_n0t3s}'
  }
]);
