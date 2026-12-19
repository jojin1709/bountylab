const net = require('net');

const FRONT_PORT = Number(process.env.PORT || 18103);
const BACKEND_PORT = 8081;
const FLAG = 'FLAG(r3qu3st_smuggl1ng_byp4ss3s_th3_pr0xy_ch3ck)';

// ------------------------------------------------------------- backend
// The "legacy internal app": a small hand-written HTTP parser. It honours
// Transfer-Encoding: chunked and ignores Content-Length (the classic
// disagreement with the proxy).

function handleRequest(socket, method, target) {
  let status = '200 OK';
  let body;
  let type = 'text/plain';
  if (target.startsWith('/admin/secret')) {
    body = FLAG;
  } else if (target === '/' || target.startsWith('/?')) {
    type = 'text/html';
    body = `<!doctype html><html><head><title>ProxyHop</title>
    <style>body{font-family:-apple-system,'Segoe UI',system-ui,sans-serif;background:#f5f5f7;color:#1d1d1f;margin:0}
    header{background:#fff;border-bottom:1px solid #e5e5ea;padding:14px 24px;font-weight:700}header span{color:#0071e3}
    main{max-width:720px;margin:28px auto;padding:0 16px}.card{background:#fff;border:1px solid #e5e5ea;border-radius:14px;padding:18px;margin-bottom:14px}
    code{background:#f5f5f7;padding:2px 6px;border-radius:6px}</style></head>
    <body><header>Proxy<span>Hop</span></header><main>
    <div class="card"><h2>The edge proxy in front of an internal app.</h2>
    <p>The proxy blocks <code>/admin/*</code> from the outside. The backend listens on
    <code>127.0.0.1:${BACKEND_PORT}</code> and trusts the proxy completely.</p></div>
    </main></body></html>`;
  } else {
    status = '404 Not Found';
    body = 'not found';
  }
  socket.write(
    `HTTP/1.1 ${status}\r\nContent-Type: ${type}\r\nContent-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`
  );
}

const backend = net.createServer((socket) => {
  let buffer = Buffer.alloc(0);

  const parse = (chunk) => {
    buffer = Buffer.concat([buffer, chunk]);
    for (;;) {
      const headerEnd = buffer.indexOf('\r\n\r\n');
      if (headerEnd < 0) return;
      const lines = buffer.slice(0, headerEnd).toString().split('\r\n');
      const [method, target] = lines[0].split(' ');
      const headers = {};
      for (const line of lines.slice(1)) {
        const colon = line.indexOf(':');
        if (colon > 0) headers[line.slice(0, colon).trim().toLowerCase()] = line.slice(colon + 1).trim();
      }

      let bodyEnd;
      if (/chunked/i.test(headers['transfer-encoding'] || '')) {
        const terminator = buffer.indexOf('0\r\n\r\n', headerEnd + 4);
        if (terminator < 0) return; // wait for more chunks
        bodyEnd = terminator + 5;
      } else if (headers['content-length']) {
        bodyEnd = headerEnd + 4 + Number(headers['content-length']);
        if (buffer.length < bodyEnd) return;
      } else {
        bodyEnd = headerEnd + 4;
      }

      buffer = buffer.slice(bodyEnd);
      handleRequest(socket, method, target);
    }
  };

  socket.on('data', parse);
  socket.on('error', () => socket.destroy());
});
backend.listen(BACKEND_PORT, '127.0.0.1', () => {
  console.log(`backend on 127.0.0.1:${BACKEND_PORT}`);
});

// --------------------------------------------------------------- front
// SECURITY: it checks the first request line, then pipes everything
// else - including whatever else the client sent - to the backend.
const front = net.createServer((client) => {
  const upstream = net.connect(BACKEND_PORT, '127.0.0.1');
  let buffer = Buffer.alloc(0);
  let checked = false;

  client.on('data', (chunk) => {
    buffer = Buffer.concat([buffer, chunk]);
    if (!checked) {
      const headerEnd = buffer.indexOf('\r\n\r\n');
      if (headerEnd < 0 && buffer.length < 64 * 1024) return; // wait for the head
      const head = buffer.slice(0, Math.max(headerEnd, 0)).toString();
      const requestLine = head.split('\r\n')[0] || '';
      const target = requestLine.split(' ')[1] || '/';
      if (target.startsWith('/admin')) {
        client.end('HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n');
        upstream.destroy();
        return;
      }
      checked = true;
      upstream.write(buffer); // forward everything as-is
      buffer = Buffer.alloc(0);
    } else {
      upstream.write(chunk);
    }
  });

  upstream.on('data', (data) => client.write(data));
  upstream.on('end', () => client.end());
  client.on('end', () => upstream.end());
  client.on('error', () => upstream.destroy());
  upstream.on('error', () => client.destroy());
});

front.listen(FRONT_PORT, '0.0.0.0', () => {
  console.log(`proxyhop front on :${FRONT_PORT}`);
});
