const crypto = require('crypto');
const express = require('express');
const { WebSocketServer } = require('ws');

const PORT = Number(process.env.PORT || 8080);

const FLAGS = {
  staff: 'FLAG(w3bs0ck3t_ch4nn3l_n0_4uthz)',
  dm: 'FLAG(dm_1d0r_by_ch4nn3l_1d)'
};

const users = {
  1: { id: 1, name: 'alice', role: 'user' },
  2: { id: 2, name: 'bob', role: 'user' },
  3: { id: 3, name: 'admin', role: 'admin' }
};

// Channel history (what you see when you join).
const history = {
  general: [
    { from: 'alice', text: 'hi all' },
    { from: 'bob', text: 'welcome to SocketChat' }
  ],
  staff: [
    { from: 'admin', text: 'staff only: incident notes' },
    { from: 'admin', text: `internal: ${FLAGS.staff}` }
  ],
  'dm-1-2': [{ from: 'alice', text: 'hey bob' }, { from: 'bob', text: 'yo' }],
  'dm-1-3': [{ from: 'alice', text: 'question for you' }],
  'dm-2-3': [{ from: 'admin', text: `private: ${FLAGS.dm}` }]
};

const app = express();
app.get('/', (req, res) => res.sendFile(`${__dirname}/public/index.html`));
app.use(express.static(`${__dirname}/public`));

const server = app.listen(PORT, '0.0.0.0', () => {
  console.log(`socketchat on :${PORT}`);
});

const wss = new WebSocketServer({ server, path: '/ws' });

wss.on('connection', (socket) => {
  // SECURITY: the client says who it is (no auth at all).
  socket.user = { id: 1, name: 'guest', role: 'user' };
  socket.send(JSON.stringify({ type: 'hello', channels: Object.keys(history) }));

  socket.on('message', (raw) => {
    let message;
    try {
      message = JSON.parse(String(raw));
    } catch {
      return socket.send(JSON.stringify({ type: 'error', error: 'bad json' }));
    }

    if (message.type === 'identify') {
      // SECURITY: trusts the id from the client.
      const user = users[Number(message.userId)];
      if (user) socket.user = user;
      return socket.send(JSON.stringify({ type: 'identified', user: socket.user }));
    }

    if (message.type === 'join') {
      // SECURITY: no authorization on the channel at all.
      const channel = String(message.channel || 'general');
      const messages = history[channel];
      if (!messages) return socket.send(JSON.stringify({ type: 'error', error: 'unknown channel' }));
      socket.channel = channel;
      return socket.send(JSON.stringify({ type: 'history', channel, messages }));
    }

    if (message.type === 'msg') {
      if (!socket.channel) return socket.send(JSON.stringify({ type: 'error', error: 'join first' }));
      const entry = { from: socket.user.name, text: String(message.text || '').slice(0, 500) };
      history[socket.channel].push(entry);
      for (const client of wss.clients) {
        if (client.channel === socket.channel && client.readyState === 1) {
          client.send(JSON.stringify({ type: 'message', channel: socket.channel, message: entry }));
        }
      }
    }
  });
});
