const http = require('node:http');
const names = { first: 'Desk', second: 'Hall', disabled: 'Disabled' };
const requests = [];

http
  .createServer(async (req, res) => {
    res.setHeader('content-type', 'application/json');
    if (req.url === '/requests') {
      res.end(JSON.stringify(requests));
      return;
    }
    let payload = '';
    for await (const chunk of req) payload += chunk;
    requests.push({ method: req.method, path: req.url, body: payload ? JSON.parse(payload) : null });
    const match = /^\/api\/(first|second|disabled)\/lights(?:\/(\d+)\/state)?$/.exec(req.url);
    if (!match) {
      res.writeHead(404).end();
    } else if (req.method === 'GET') {
      const id = match[1] === 'second' ? '2' : '1';
      res.end(JSON.stringify({ [id]: { name: names[match[1]], nested: { local: true }, state: { on: false, xy: [0.1, 0.2] } } }));
    } else {
      res.end('[]');
    }
  })
  .listen(8080, '0.0.0.0');
