import { Reply, Routes } from './site';

// A small shop with a few things wrong, and the same one after somebody has worked on it: one page
// is fixed, a broken link is taken away, and a page that was fine is closed to search engines.

interface Written {
  title?: string;
  head?: string;
  links?: string[];
}

function page(origin: string, path: string, { title, head = '', links = [] }: Written): Reply {
  const name = path === '/' ? 'the shop' : path.slice(1).replaceAll('/', ', ');
  const list = links.map(
    (to) => `<li><a href="${to}">Go to ${to.slice(1) || 'the start'}</a></li>`,
  );
  return {
    body: `<!doctype html><html lang="en"><head>
${title ? `<title>${title}</title>` : ''}
<meta name="description" content="Everything about ${name}: what it costs, where it grows and how it gets to your door on the same day.">
<meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="canonical" href="${origin}${path}">
<link rel="stylesheet" href="/style.css">
${head}
</head><body><h1>About ${name}</h1><ul>${list.join('')}</ul></body></html>`,
  };
}

const PAGES = ['/', '/fruit', '/fruit/apples', '/fruit/pears', '/vegetables', '/about'];

function shop(origin: string, isFixed: boolean): Routes {
  const sitemap = PAGES.map((path) => `<url><loc>${origin}${path}</loc></url>`).join('');
  return {
    '/robots.txt': {
      type: 'text/plain',
      body: `User-agent: *\nDisallow: /private\nSitemap: ${origin}/sitemap.xml\n`,
    },
    '/sitemap.xml': {
      type: 'application/xml',
      body: `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${sitemap}</urlset>`,
    },
    '/style.css': { type: 'text/css', body: 'body { color: black }' },
    '/': page(origin, '/', {
      title: 'Fruit and vegetables to your door',
      links: [
        '/fruit',
        '/vegetables',
        '/about',
        '/old-offer',
        '/private',
        ...(isFixed ? [] : ['/missing']),
      ],
    }),
    '/fruit': page(origin, '/fruit', {
      title: 'Fruit of this season, by the kilo',
      links: ['/', '/fruit/apples', '/fruit/pears'],
    }),
    '/fruit/apples': page(origin, '/fruit/apples', {
      title: 'Apples from the mountains, by the kilo',
      links: ['/fruit', '/fruit/pears'],
    }),
    '/fruit/pears': page(origin, '/fruit/pears', {
      title: isFixed ? 'Pears from the valley, by the kilo' : undefined,
      links: ['/fruit', '/fruit/apples'],
    }),
    '/vegetables': page(origin, '/vegetables', {
      title: 'Vegetables of this season, by the kilo',
      head: isFixed ? '<meta name="robots" content="noindex">' : '',
      links: ['/', '/fruit'],
    }),
    '/about': page(origin, '/about', {
      title: 'Who we are and where we are',
      links: ['/', '/vegetables'],
    }),
    '/old-offer': { status: 301, headers: { Location: '/fruit' } },
  };
}

/** With `/missing` broken and `/fruit/pears` without a title. */
export const shopBefore = (origin: string): Routes => shop(origin, false);
/** Both are fixed, and `/vegetables` has a `noindex`. */
export const shopAfter = (origin: string): Routes => shop(origin, true);
