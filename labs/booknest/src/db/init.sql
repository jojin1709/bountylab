-- BookNest seed data - intentionally vulnerable lab, educational use only.
-- Plain flags live only here / in the app code, never in lab.yml.

CREATE TABLE users (
    id       SERIAL PRIMARY KEY,
    email    TEXT UNIQUE NOT NULL,
    password TEXT NOT NULL, -- plaintext, on purpose (bad practice)
    role     TEXT NOT NULL DEFAULT 'user',
    name     TEXT NOT NULL
);

CREATE TABLE books (
    id     SERIAL PRIMARY KEY,
    title  TEXT NOT NULL,
    author TEXT NOT NULL,
    price  NUMERIC(8, 2) NOT NULL
);

CREATE TABLE orders (
    id      SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id),
    item    TEXT NOT NULL,
    note    TEXT
);

-- "Internal" data the app never queries directly.
CREATE TABLE secrets (
    id   SERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    value TEXT NOT NULL
);

INSERT INTO users (id, email, password, role, name) VALUES
    (1, 'admin@booknest.test', 'Sup3r-Secret-Admin!', 'admin', 'BookNest Admin'),
    (2, 'alice@test.local', 'Alice#2026', 'user', 'Alice Reader'),
    (3, 'bob@test.local', 'Bob#2026', 'user', 'Bob Reader');
SELECT setval('users_id_seq', 3);

INSERT INTO books (title, author, price) VALUES
    ('The Rust Book', 'Steve Klabnik', 39.00),
    ('Docker in Practice', 'Aidan Hobson', 29.50),
    ('Web Security Basics', 'Maya Gupta', 24.00),
    ('Postgres: Up and Running', 'Regina Obe', 34.99);

INSERT INTO orders (user_id, item, note) VALUES
    (2, 'The Rust Book', 'delivered'),
    (3, 'Docker in Practice', 'refund requested - internal: FLAG{0rd3rs_1d0r_4g41n_n0t_y0urs}'),
    (2, 'Web Security Basics', 'gift wrap');

INSERT INTO secrets (name, value) VALUES
    ('warehouse-api-key', 'FLAG{sq1_uni0n_s34rch_3xtr4ct5_s3cr3ts}'),
    ('payment-token', 'do-not-share'),
    ('db-backup-pass', 'another-secret');
