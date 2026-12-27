import { readAddress } from './address';

it('adds what people do not write', () => {
  expect(readAddress(' example.com ')).toEqual({ address: 'https://example.com' });
  expect(readAddress('localhost:8080/shop')).toEqual({ address: 'http://localhost:8080/shop' });
  expect(readAddress('127.0.0.1')).toEqual({ address: 'http://127.0.0.1' });
  expect(readAddress('http://example.com')).toEqual({ address: 'http://example.com' });
  expect(readAddress('camión.es')).toEqual({ address: 'https://camión.es' });
});

it('says why something is not an address', () => {
  expect(readAddress('  ')).toEqual({ why: 'empty' });
  expect(readAddress('ftp://example.com')).toEqual({ why: 'scheme', text: 'ftp:' });
  for (const text of ['my site', 'example', 'javascript:alert(1)', 'https://']) {
    expect(readAddress(text), text).toEqual({ why: 'shape', text });
  }
});
