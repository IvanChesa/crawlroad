// `npm start` serves the application, and everything else comes from a program
// that is running: `cargo run -- ui --no-browser --port 4351 --folder some/folder`.
// CRAWLROAD is its address, if it is another one.
//
// The program only listens to its own page, and from here the browser is at
// another address: the headers that say so are changed on the way.
const target = process.env.CRAWLROAD ?? 'http://127.0.0.1:4351';

const asItsOwnPage = (proxy) => {
  proxy.on('proxyReq', (request) => {
    request.setHeader('Origin', target);
    request.removeHeader('Sec-Fetch-Site');
  });
};

export default Object.fromEntries(
  ['/api', '/files', '/fonts'].map((path) => [
    path,
    { target, changeOrigin: true, configure: asItsOwnPage },
  ]),
);
