// Two sites that do not let a crawler in, for the states of the mockup in which
// a crawl gets nowhere. They listen on this computer only.
//
//   node design/app/tools/closed-doors.mjs
//
//   http://localhost:4342  answers 403 to everybody, as a firewall does
//   http://localhost:4343  has a robots.txt that forbids everything

import http from 'node:http';

const serve = (port, answer) => http.createServer(answer).listen(port, 'localhost', () => console.log(`http://localhost:${port}`));

serve(4342, (request, response) => {
  if (request.url === '/robots.txt') return response.writeHead(404).end();
  response.writeHead(403, { 'content-type': 'text/html; charset=utf-8' }).end('<!doctype html><title>403 Forbidden</title><h1>Forbidden</h1>');
});

serve(4343, (request, response) => {
  if (request.url === '/robots.txt') return response.writeHead(200, { 'content-type': 'text/plain' }).end('User-agent: *\nDisallow: /\n');
  response.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end('<!doctype html><html lang="en"><title>A page nobody may read</title><h1>Hello</h1></html>');
});
