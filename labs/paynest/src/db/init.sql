-- PayNest seed data — intentionally vulnerable lab, educational use only.
-- Plain flags live ONLY here (the database), never in lab.yml.

CREATE TABLE accounts (
    id                    SERIAL PRIMARY KEY,
    email                 TEXT UNIQUE NOT NULL,
    password_hash         TEXT NOT NULL, -- scrypt: salt-hex:hash-hex
    role                  TEXT NOT NULL DEFAULT 'user',
    display_name          TEXT NOT NULL,
    balance               NUMERIC(12, 2) NOT NULL DEFAULT 0,
    password_reset_disabled BOOLEAN NOT NULL DEFAULT FALSE,
    collections_note      TEXT
);

CREATE TABLE invoices (
    id          SERIAL PRIMARY KEY,
    account_id  INTEGER NOT NULL REFERENCES accounts(id),
    number      TEXT NOT NULL,
    amount      NUMERIC(12, 2) NOT NULL,
    status      TEXT NOT NULL,
    issued_on   DATE NOT NULL,
    notes       TEXT
);

CREATE TABLE ledger (
    id          SERIAL PRIMARY KEY,
    from_account INTEGER REFERENCES accounts(id),
    to_account   INTEGER REFERENCES accounts(id),
    amount       NUMERIC(12, 2) NOT NULL,
    memo         TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE reset_requests (
    id          SERIAL PRIMARY KEY,
    account_id  INTEGER NOT NULL REFERENCES accounts(id),
    token       TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    used        BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE support_tickets (
    id          SERIAL PRIMARY KEY,
    account_id  INTEGER NOT NULL REFERENCES accounts(id),
    subject     TEXT NOT NULL,
    body        TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE audit_log (
    id          SERIAL PRIMARY KEY,
    actor       TEXT NOT NULL,
    action      TEXT NOT NULL,
    detail      TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Accounts -------------------------------------------------------------
INSERT INTO accounts (id, email, password_hash, role, display_name, balance, password_reset_disabled, collections_note) VALUES
    (1, 'alice@test.local',
        '78862eb0ceff820888dcf357cb72c1de:ead7d2f5aee9f9994712bf61bdd15b45bb5a31b8c75c2c85107a8677be8e576fb26ab2ae8467e477275d69559a4bd3d16881899b407b4ccb7d52b4483ed3fa7d',
        'user', 'Alice Tester', 1250.00, FALSE,
        'FLAG{r4c3_tr4nsf3r_0v3rdr4ft_4ud1t_c0d3}'),
    (2, 'bob@test.local',
        '4dc3e7ea74c51dfa9eb40eb453d658b8:766d04de5bbcd8e132c536d09634e899c00d735a5c9790b7cae0926f927d287da566ed340b424dddd57f188c89ac65e4b269a14d35c1deefdc1c5b13ae7bd392',
        'user', 'Bob Tester', 8420.50, FALSE, NULL),
    (3, 'admin@paynest.test',
        'c5696609d1e52357c3749edab856b36e:232e9a909f05ce67b73bd872c9db80dc3b32e44458343ff9009304b65b18bd1f9529feb8d835169e4cbff4ee607cf37c881a3ae1d6f7e1a872e4385aba44a2b1',
        'admin', 'PayNest Admin', 0.00, TRUE, NULL);

SELECT setval('accounts_id_seq', 3);

-- Invoices -------------------------------------------------------------
INSERT INTO invoices (id, account_id, number, amount, status, issued_on, notes) VALUES
    (1, 1, 'PN-1001', 49.99, 'paid', '2026-11-02', NULL),
    (2, 1, 'PN-1002', 120.00, 'open', '2026-12-01', NULL),
    (3, 2, 'PN-1003', 15750.00, 'paid', '2026-11-20',
        'Vendor settlement — internal memo: FLAG{3d0r_1nvo1c3s_l34k_1nt3rn4l_n0t3s}'),
    (4, 2, 'PN-1004', 320.00, 'open', '2026-12-10', NULL);

SELECT setval('invoices_id_seq', 4);

-- Ledger ----------------------------------------------------------------
INSERT INTO ledger (from_account, to_account, amount, memo) VALUES
    (NULL, 1, 1300.00, 'opening balance'),
    (NULL, 2, 8500.00, 'opening balance'),
    (1, 2, 50.00, 'lunch split');

-- Support tickets --------------------------------------------------------
INSERT INTO support_tickets (id, account_id, subject, body) VALUES
    (1, 2, 'Card statement mismatch',
        'Hi, my November statement does not add up. Please do not share this with anyone outside support — internal ref: FLAG{r3s3t_r3qu3st_1d0r_t4k30v3r_t1ck3t}');

SELECT setval('support_tickets_id_seq', 1);

-- Audit log --------------------------------------------------------------
INSERT INTO audit_log (actor, action, detail, created_at) VALUES
    ('system', 'security.review',
        'Quarterly review complete, finding ref: FLAG{jw7_hs_c0nfus10n_f0rg3s_4dm1n_4ud1t}',
        now() - interval '3 days'),
    ('alice@test.local', 'login.success', 'User login from ::ffff:127.0.0.1', now() - interval '1 day'),
    ('bob@test.local', 'login.success', 'User login from ::ffff:127.0.0.1', now() - interval '5 hours');
