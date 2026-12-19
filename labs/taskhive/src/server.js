const crypto = require('crypto');
const express = require('express');
const { graphqlHTTP } = require('express-graphql');
const { buildSchema, graphql } = require('graphql');

// ---------------------------------------------------------------- data
// Fictional users, tasks and secrets (in memory).
const users = {
  1: { id: 1, email: 'alice@test.local', password: 'Alice#2026', name: 'Alice', role: 'user' },
  2: { id: 2, email: 'bob@test.local', password: 'Bob#2026', name: 'Bob', role: 'user' },
  3: {
    id: 3,
    email: 'admin@taskhive.test',
    password: crypto.randomBytes(32).toString('hex'), // not shared
    name: 'Admin',
    role: 'admin',
    pin: '4821'
  }
};

const tasks = [
  { id: 1, title: 'Onboarding checklist', notes: 'done', done: true, owner: 1 },
  { id: 2, title: 'Q4 tax prep', notes: 'internal: FLAG{t4sk_1d0r_4ny_0bj3ct_by_1d}', done: false, owner: 2 },
  { id: 3, title: 'Fix the login page', notes: 'in progress', done: false, owner: 1 },
  { id: 4, title: 'Update dependencies', notes: 'low priority', done: false, owner: 2 }
];

const sessions = new Map(); // token -> user id

// -------------------------------------------------------------- schema
const schema = buildSchema(`
  type User {
    id: ID!
    email: String!
    name: String!
    role: String!
  }

  type Task {
    id: ID!
    title: String!
    notes: String
    done: Boolean!
    owner: User
  }

  type AdminStats {
    totalTasks: Int!
    totalUsers: Int!
    flag: String
  }

  type Query {
    "The current user for a session token."
    me(token: String!): User
    "Your tasks."
    tasks(token: String!): [Task]
    "A task by id."
    task(id: ID!): Task
    "Search your tasks by title."
    search(term: String!): [Task]
    "Admin dashboard (admin only)."
    adminStats(token: String!): AdminStats
    "Internal diagnostics. Not used by the frontend."
    debugDump: String
  }

  type Mutation {
    "Log in and get a session token."
    login(email: String!, password: String!): String
    "Admin panel, protected by the staff PIN."
    adminPanel(pin: String!): String
  }
`);

// ------------------------------------------------------------ resolvers
function userView(user) {
  return user
    ? { id: user.id, email: user.email, name: user.name, role: user.role }
    : null;
}

function taskView(task) {
  return {
    id: task.id,
    title: task.title,
    notes: task.notes,
    done: task.done,
    owner: () => userView(users[task.owner])
  };
}

function requireUser(token) {
  const id = sessions.get(token);
  const user = users[id];
  if (!user) throw new Error('invalid token');
  return user;
}

const root = {
  me: ({ token }) => userView(requireUser(token)),
  tasks: ({ token }) => {
    const user = requireUser(token);
    return tasks.filter((t) => t.owner === user.id).map(taskView);
  },
  // SECURITY: no token, no ownership check (IDOR).
  task: ({ id }) => {
    const task = tasks.find((t) => t.id === Number(id));
    return task ? taskView(task) : null;
  },
  search: ({ term }) =>
    tasks.filter((t) => t.title.toLowerCase().includes(term.toLowerCase())).map(taskView),
  adminStats: ({ token }) => {
    const user = requireUser(token);
    if (user.role !== 'admin') throw new Error('admin only');
    return {
      totalTasks: tasks.length,
      totalUsers: Object.keys(users).length,
      flag: 'FLAG{b4tch1ng_brut3_f0rc3s_th3_4dm1n_p1n}'
    };
  },
  // SECURITY: "hidden" from the docs, but introspection still lists it,
  // and it needs no auth (CWE-200).
  debugDump: () =>
    JSON.stringify({
      version: '1.4.2',
      node: process.version,
      featureFlags: ['beta_ui', 'legacy_auth', 'graphql_introspection'],
      internalNote: 'FLAG{gr4phql_1ntr0sp3ct10n_l34ks_d3bug_f13lds}'
    }),
  login: ({ email, password }) => {
    const user = Object.values(users).find((u) => u.email === email);
    if (!user || user.password !== password) throw new Error('invalid credentials');
    const token = crypto.randomUUID();
    sessions.set(token, user.id);
    return token;
  },
  // SECURITY: 4-digit PIN, no rate limit -> brute force it (batching
  // makes it one request).
  adminPanel: ({ pin }) => {
    if (pin !== users[3].pin) throw new Error('wrong pin');
    return 'Welcome, admin. The flag is FLAG{b4tch1ng_brut3_f0rc3s_th3_4dm1n_p1n}';
  }
};

// ---------------------------------------------------------------- http
const app = express();
app.use(express.json({ limit: '10mb' }));
app.use(express.static(`${__dirname}/public`));

// Batched GraphQL: an array of operations in one HTTP request.
app.use('/graphql', (req, res, next) => {
  if (!Array.isArray(req.body)) return next();
  Promise.all(
    req.body.map((operation) =>
      graphql({
        schema,
        rootValue: root,
        source: operation.query,
        variableValues: operation.variables
      })
    )
  )
    .then((results) => res.json(results))
    .catch(next);
});

// GraphiQL is enabled: the IDE is the frontend.
app.use(
  '/graphql',
  graphqlHTTP({ schema, rootValue: root, graphiql: true })
);

const port = Number(process.env.PORT || 4000);
app.listen(port, '0.0.0.0', () => {
  console.log(`taskhive graphql on :${port}/graphql`);
});
