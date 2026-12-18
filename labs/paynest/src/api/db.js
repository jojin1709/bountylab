const { Pool } = require('pg');

const pool = new Pool({
  connectionString:
    process.env.DATABASE_URL ||
    'postgres://paynest:paynest-dev-pw@db:5432/paynest',
});

module.exports = {
  query: (text, params) => pool.query(text, params),
};
