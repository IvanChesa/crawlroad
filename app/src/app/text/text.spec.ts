import { richPieces, urlPieces } from './text';

it('cuts a URL without losing a character', () => {
  const urls = ['/', '/a/b?c=d&e=f', 'https://a.example//x', '///', 'long', '/a\nb/c', ''];
  for (const url of urls) expect(urlPieces(url).join(''), url).toBe(url);
  expect(urlPieces('/a/b?c=d')).toEqual(['/a/', 'b?', 'c=', 'd']);
});

it('finds the code in our texts', () => {
  expect(richPieces('Add a `lang` to <html> now')).toEqual([
    { text: 'Add a ', isCode: false },
    { text: 'lang', isCode: true },
    { text: ' to ', isCode: false },
    { text: '<html>', isCode: true },
    { text: ' now', isCode: false },
  ]);
});
