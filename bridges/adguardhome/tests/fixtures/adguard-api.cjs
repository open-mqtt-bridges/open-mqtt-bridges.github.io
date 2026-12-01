const http = require('node:http');
const fixture = require('./adguard-contract.json');

http
  .createServer(async (req, res) => {
    if (req.headers.authorization !== `Basic ${Buffer.from('fixture:fixture').toString('base64')}`) {
      res.writeHead(401).end();
      return;
    }
    let body = '';
    for await (const chunk of req) body += chunk;
    console.log(JSON.stringify({ method: req.method, path: req.url, ...(body ? { body: JSON.parse(body) } : {}) }));
    switch (`${req.method} ${req.url}`) {
      case 'GET /control/status':
        res.end(JSON.stringify(fixture.status));
        break;
      case 'GET /control/stats':
        res.end(JSON.stringify(fixture.stats));
        break;
      case 'POST /control/protection':
        res.end('{}');
        break;
      default:
        res.writeHead(404).end();
    }
  })
  .listen(8080, '0.0.0.0');
