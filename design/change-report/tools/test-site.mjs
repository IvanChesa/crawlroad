// The fictional bike shop of ../../report/tools/test-site.mjs ("Cadence Cycles"),
// in two versions: as it was, and as it is after a release that fixed some
// things, broke others, moved a few pages and opened a new section. Crawling
// one after the other gives the real data of the change report mockup.
//
//   node design/change-report/tools/test-site.mjs before [port] [external-port]
//   node design/change-report/tools/test-site.mjs after  [port] [external-port]
//   node design/change-report/tools/test-site.mjs --list        what changes, one line each
//
// Both versions are served at the same address, one at a time: a comparison
// is between two crawls of the same site. `design/change-report/tools/crawl.mjs`
// does it all.
//
// Everything that changes hangs from `AFTER`. No dependencies. Both servers
// answer on this computer only.

import http from 'node:http';

const VERSION = process.argv[2];
if (!['before', 'after', '--list'].includes(VERSION)) {
  console.error('Say which version: before or after.');
  process.exit(1);
}
/** Whether this is the site after the release. */
const AFTER = VERSION === 'after';
const PORT = Number(process.argv[3]) || 4321;
const EXT_PORT = Number(process.argv[4]) || PORT + 1;
const ORIGIN = `http://localhost:${PORT}`;
const EXTERNAL = `http://127.0.0.1:${EXT_PORT}`;
const BRAND = 'Cadence Cycles';

// ---------------------------------------------------------------- content

const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

/** Small deterministic hash, so the site is identical on every run. */
function hash(text) {
  let h = 2166136261;
  for (const ch of text) h = Math.imul(h ^ ch.codePointAt(0), 16777619);
  return h >>> 0;
}

const FILLER = [
  'Every bike leaves our workshop fully assembled, tuned and test ridden by a mechanic.',
  'We size each frame from your height and inseam, and swap the stem free of charge if the reach is not right.',
  'Orders placed before two in the afternoon are dispatched the same working day.',
  'You can return any unused item within thirty days, and we cover the courier.',
  'The first service is on us: bring the bike back after three hundred kilometres and we re-tension cables and spokes.',
  'Spare parts for every model we sell stay in stock for at least seven years.',
  'Our stores in Berlin, Madrid and Lyon hold demo bikes in the most common sizes.',
  'Financing is available in twelve or twenty-four instalments with no opening fee.',
  'All prices include tax, and delivery is free on orders above ninety euros.',
  'If you are between two sizes, tell us how you ride and we will recommend one.',
  'Tubeless-ready rims and tyres are fitted as standard, with valves and sealant in the box.',
  'Hydraulic disc brakes are bled and bedded in before the bike is boxed.',
  'The frame carries a lifetime warranty for the first owner, and five years for paint.',
  'We photograph every bike before packing so you know exactly what is on its way.',
  'Questions about gearing, tyre clearance or luggage mounts are answered by riders, not scripts.',
  'Trade in your old bike and we take its value off the new one at the till.',
];

function filler(key, sentences) {
  const out = [];
  let h = hash(key);
  for (let i = 0; i < sentences; i++) {
    out.push(FILLER[h % FILLER.length]);
    h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
  }
  return out.join(' ');
}

const CATEGORIES = [
  { path: '/bikes/', name: 'Bikes', blurb: 'Road, gravel, mountain and city bikes, built up and tuned in our own workshop.' },
  { path: '/bikes/road/', name: 'Road bikes', parent: '/bikes/', blurb: 'Aero, endurance and climbing bikes for tarmac, from first sportive to race day.' },
  { path: '/bikes/gravel/', name: 'Gravel bikes', parent: '/bikes/', blurb: 'Drop-bar bikes with room for wide tyres and mounts for everything you want to carry.' },
  { path: '/bikes/mountain/', name: 'Mountain bikes', parent: '/bikes/', blurb: 'Cross-country, trail and enduro bikes with modern geometry and dropper posts.' },
  { path: '/bikes/city/', name: 'City bikes', parent: '/bikes/', blurb: 'Upright, low-maintenance bikes for commuting, shopping and carrying children.' },
  { path: '/components/', name: 'Components', blurb: 'Wheels, tyres, handlebars, pedals and saddles we fit to our own bikes.' },
  { path: '/clothing/', name: 'Clothing', blurb: 'Jerseys, shorts, jackets and gloves for every season on the bike.' },
  { path: '/accessories/', name: 'Accessories', blurb: 'Lights, pumps, bags and tools that earn their place on every ride.' },
  // The new section.
  ...(AFTER ? [{ path: '/bikes/electric/', name: 'Electric bikes', parent: '/bikes/', blurb: 'Motors, batteries and frames chosen together, for hills, cargo and longer commutes.' }] : []),
];

const PRODUCT_NAMES = {
  '/bikes/road/': ['Aero R1', 'Aero R2', 'Endurance E1', 'Endurance E2', 'Climber C1', 'Sprint S1'],
  '/bikes/gravel/': ['Terra X', 'Terra XL', 'Drift G1', 'Drift G2', 'Nomad', 'Nomad Plus'],
  '/bikes/mountain/': ['Ridge 29', 'Ridge 275', 'Canyon Trail', 'Canyon Enduro', 'Summit XC', 'Summit Pro'],
  '/bikes/city/': ['Metro 3', 'Metro 7', 'Loft', 'Loft Step-Through', 'Cargo One', 'Cargo Duo'],
  '/components/': ['Carbon wheelset 45', 'Alloy wheelset 30', 'Compact handlebar', 'Gravel tyre 40c', 'Clipless pedals', 'Comfort saddle'],
  '/clothing/': ['Thermal jacket', 'Summer jersey', 'Bib shorts', 'Rain shell', 'Merino base layer', 'Winter gloves'],
  '/accessories/': ['Mini pump', 'Saddle bag', 'Front light 800', 'Rear light', 'Bottle cage', 'Multi-tool 16'],
  ...(AFTER ? { '/bikes/electric/': ['Volt City', 'Volt Cargo', 'Volt Trail', 'Volt Gravel'] } : {}),
};

const KIND = {
  '/bikes/road/': 'road bike', '/bikes/gravel/': 'gravel bike', '/bikes/mountain/': 'mountain bike',
  '/bikes/city/': 'city bike', '/components/': 'component', '/clothing/': 'cycling clothing', '/accessories/': 'accessory',
  '/bikes/electric/': 'electric bike',
};

const PRODUCTS = [];
for (const [cat, names] of Object.entries(PRODUCT_NAMES)) {
  for (const name of names) {
    PRODUCTS.push({ cat, name, slug: slug(name), path: `${cat}${slug(name)}/`, kind: KIND[cat] });
  }
}
/** The products both versions have: what the blog links to does not depend on the new ones. */
const OLD_PRODUCTS = PRODUCTS.filter((p) => p.cat !== '/bikes/electric/');
/** Titles that the release rewrote. */
const NEW_TITLES = {
  '/': `${BRAND}: road, gravel, mountain, city and electric bikes`,
  '/bikes/': `Bikes built in our workshop | ${BRAND}`,
  '/bikes/road/': `Road bikes for sportives and racing | ${BRAND}`,
  '/bikes/mountain/': `Mountain bikes: trail and enduro | ${BRAND}`,
  '/clothing/': `Cycling clothing | ${BRAND}`,
};
const product = (name) => PRODUCTS.find((p) => p.name === name);

const POST_TITLES = [
  'How to choose your first gravel bike',
  'Tubeless tyres: are they worth the mess?',
  'A weekend bikepacking checklist',
  'Five signs your chain needs replacing',
  'Road or gravel: which one should you buy?',
  'How to set your saddle height at home',
  'Winter riding: what to wear from five degrees down',
  'The honest guide to carbon versus aluminium frames, wheels, handlebars and seatposts for riders on a budget',
  'Commuting by bike: a first month survival guide',
  'What tyre pressure should you run?',
  'Our favourite climbs within an hour of Madrid',
  'Cargo bikes for families: the questions we get asked every single week in the shop',
  'How often should you service a bike?',
  'Flat pedals or clipless?',
  'Bike fit basics: reach, stack and why they matter',
  'Lights for commuting: lumens explained',
  'How to wash a bike without ruining the bearings',
  'Electronic shifting, three years on',
  'Riding in the rain without hating it',
  'The Cadence Cycles guide to buying a second-hand bike without getting burned, with a checklist you can print',
  'What to carry on every ride',
  'Disc brake squeal: causes and fixes',
  'Training with a heart rate monitor',
  'Gravel routes near Lyon for a long weekend',
  'How to pack a bike for a flight',
  'Kids on bikes: balance bike to pedals',
  'Suspension setup for beginners',
  'Why wider tyres are faster',
  'Night riding: a beginner checklist',
  'Year in review: what we learned in the workshop',
];
const POSTS = POST_TITLES.map((title, i) => ({ title, i, slug: slug(title).slice(0, 48).replace(/-$/, ''), path: `/blog/${slug(title).slice(0, 48).replace(/-$/, '')}/` }));
// The release brings two posts, which push the others down the list.
const NEW_POSTS = ['Which electric bike motor suits you?', 'How far does an electric bike really go?']
  .map((title, k) => ({ title, i: 200 + k * 2, slug: slug(title), path: `/blog/${slug(title)}/` }));
const LISTED = AFTER ? [...NEW_POSTS, ...POSTS] : POSTS;
const POSTS_PER_PAGE = 5;
const BLOG_PAGES = Math.ceil(LISTED.length / POSTS_PER_PAGE);
const blogPagePath = (n) => (n === 1 ? '/blog/' : `/blog/page/${n}/`);

const DEFAULT_POST_DESCRIPTION = 'News, guides and workshop notes from the Cadence Cycles team. Read the latest article on our blog today.';

// ---------------------------------------------------------------- template

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

const NAV = [
  ['/bikes/', 'Bikes'], ['/components/', 'Components'], ['/clothing/', 'Clothing'], ['/accessories/', 'Accessories'],
  ['/workshop/', 'Workshop'], ['/blog/', 'Blog'], ['/stores/', 'Stores'], ['/account/login/', 'Sign in'], ['/cart/', 'Basket'],
];
const FOOTER = [
  ['/about/', 'About us'], ['/contact/', 'Contact'], ['/legal/privacy/', 'Privacy'], ['/legal/terms/', 'Terms'],
  ['/legal/cookies/', 'Cookies'], ['/shop/', 'All products'],
];

/**
 * Build an HTML page. Options that plant faults:
 *   titles: []            more or fewer than one <title>
 *   descriptions: []      more or fewer than one meta description
 *   canonical: null       no canonical; a string points elsewhere; an array emits several
 *   robots: 'noindex'     meta robots
 *   lang: null            no lang attribute
 *   viewport: false       no viewport meta
 *   h1: [] | [a, b]       no <h1> or several
 */
function page(path, o) {
  const titles = o.titles ?? [o.title];
  const descriptions = o.descriptions ?? (o.description === undefined ? [] : [o.description]);
  const canonicals = o.canonical === null ? [] : [].concat(o.canonical ?? ORIGIN + path);
  const h1s = o.h1 === undefined ? [o.title.split(' | ')[0]] : [].concat(o.h1);
  const head = [
    '<meta charset="utf-8">',
    ...titles.map((t) => `<title>${esc(t)}</title>`),
    ...descriptions.map((d) => `<meta name="description" content="${esc(d)}">`),
    o.viewport === false ? '' : '<meta name="viewport" content="width=device-width, initial-scale=1">',
    o.robots ? `<meta name="robots" content="${esc(o.robots)}">` : '',
    ...canonicals.map((c) => `<link rel="canonical" href="${esc(c.startsWith('http') ? c : ORIGIN + c)}">`),
    o.og === false ? '' : `<meta property="og:title" content="${esc(titles[0] ?? BRAND)}">`,
    o.head ?? '',
  ].filter(Boolean).join('\n');
  const nav = NAV.map(([href, label]) => `<a href="${href}">${label}</a>`).join(' ');
  const footer = FOOTER.map(([href, label]) => `<a href="${href}">${label}</a>`).join(' ');
  return `<!doctype html>
<html${o.lang === null ? '' : ` lang="${o.lang ?? 'en'}"`}>
<head>
${head}
</head>
<body>
<header><a href="/">${BRAND}</a> <nav>${nav}</nav></header>
<main>
${h1s.map((h) => `<h1>${esc(h)}</h1>`).join('\n')}
${o.body ?? ''}
</main>
<footer><nav>${footer}</nav>
<p>Parts supplied by <a href="${EXTERNAL}/">Northgate Parts</a>. ${BRAND} is a fictional shop used to test Crawlroad.</p></footer>
</body>
</html>`;
}

const html = (path, o) => ({ status: 200, type: 'text/html; charset=utf-8', body: page(path, o), ...(o.reply ?? {}) });
const redirect = (status, location) => ({ status, location });

// A 1x1 transparent PNG.
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==', 'base64');

// ---------------------------------------------------------------- routes

const routes = new Map();
const sitemap = { pages: [], products: [], blog: [] };
const put = (path, reply, inSitemap) => {
  routes.set(path, reply);
  if (inSitemap) sitemap[inSitemap].push(path);
};

// Home
put('/', html('/', {
  title: AFTER ? NEW_TITLES['/'] : `${BRAND}: bikes built and tuned in our workshop`,
  description: 'Road, gravel, mountain and city bikes assembled and tuned by our own mechanics, with free first service and thirty-day returns.',
  h1: 'Bikes built, tuned and backed by our own workshop',
  head: `<script type="application/ld+json">{"@context":"https://schema.org","@type":"BikeStore","name":"${BRAND}"}</script>`,
  body: `<p>${filler('home', 6)}</p>
<h2>Shop by category</h2>
<ul>${CATEGORIES.map((c) => `<li><a href="${c.path}">${c.name}</a></li>`).join('')}</ul>
<h2>Riders are buying</h2>
<ul>${['Aero R1', 'Terra X', 'Ridge 29', 'Metro 7', 'Front light 800'].map((n) => `<li><a href="${product(n).path}">${n}</a></li>`).join('')}</ul>
<h2>From the blog</h2>
<ul>${LISTED.slice(0, 3).map((p) => `<li><a href="${p.path}">${esc(p.title)}</a></li>`).join('')}</ul>
<p><a href="/sale/">End of season sale</a> · <a href="/promo/">Summer promotion</a> · <a href="/downloads/size-guide.pdf">Size guide (PDF)</a></p>
<p><img src="/img/home-workshop.png" alt="A mechanic truing a wheel in the ${BRAND} workshop"></p>`,
}), 'pages');

// Categories
for (const cat of CATEGORIES) {
  const children = CATEGORIES.filter((c) => c.parent === cat.path);
  const items = PRODUCTS.filter((p) => p.cat === cat.path);
  const o = {
    title: (AFTER && NEW_TITLES[cat.path]) || `${cat.name} | ${BRAND}`,
    description: `${cat.blurb} Free first service and thirty-day returns on every order.`,
    body: `<p>${cat.blurb} ${filler(cat.path, 4)}</p>
${children.length ? `<ul>${children.map((c) => `<li><a href="${c.path}">${c.name}</a></li>`).join('')}</ul>` : ''}
<ul>${items.map((p) => `<li><a href="${p.path}"><img src="/img/${p.slug}.png" alt="${esc(p.name)}"> ${esc(p.name)}</a></li>`).join('')}</ul>
${cat.parent ? `<p><a href="${cat.parent}">Back to ${CATEGORIES.find((c) => c.path === cat.parent).name.toLowerCase()}</a></p>` : ''}`,
  };
  // The gravel section went live with the noindex of the staging copy.
  if (AFTER && cat.path === '/bikes/gravel/') o.robots = 'noindex, nofollow';
  if (cat.path === '/accessories/') {
    // multiple-canonicals
    o.canonical = [ORIGIN + '/accessories/', ORIGIN + '/accessories'];
  }
  if (cat.path === '/bikes/city/') {
    o.body += '<p>Sort by: <a href="/bikes/city/?sort=price">price</a></p>';
  }
  if (cat.path === '/bikes/road/') {
    // broken-page: last year's model was deleted but is still linked.
    o.body += '<p>Looking for last year\'s model? <a href="/bikes/road/aero-r1-2024/">Aero R1 2024</a></p>';
  }
  if (cat.path === '/clothing/') {
    o.body += '<p><a href="/clothing/outlet/">Outlet: last sizes</a></p>';
  }
  put(cat.path, html(cat.path, o), 'pages');
}

// canonicalised: a sorted listing that points at the plain one.
put('/bikes/city/?sort=price', html('/bikes/city/?sort=price', {
  title: `City bikes | ${BRAND}`,
  description: `${CATEGORIES[4].blurb} Free first service and thirty-day returns on every order.`,
  canonical: '/bikes/city/',
  body: `<p>${CATEGORIES[4].blurb} Sorted by price, lowest first.</p>
<ul>${PRODUCTS.filter((p) => p.cat === '/bikes/city/').reverse().map((p) => `<li><a href="${p.path}">${esc(p.name)}</a></li>`).join('')}</ul>`,
}));

// Products
/** Renamed or withdrawn: their old address redirects. */
const MOVED = AFTER ? { 'Rain shell': '/clothing/storm-shell/', Loft: '/bikes/city/loft-step-through/' } : {};
const NOINDEX = new Set(AFTER ? ['Nomad', 'Nomad Plus', 'Drift G1'] : []);
const NOT_IN_SITEMAP = new Set(['Nomad Plus', 'Cargo Duo', 'Summit Pro', 'Multi-tool 16', 'Winter gloves']);
const NO_DESCRIPTION = new Set(['Drift G2', 'Loft', 'Bottle cage', 'Rain shell', 'Compact handlebar', 'Endurance E2']);
const SHORT_DESCRIPTION = new Set(['Metro 3', 'Mini pump', 'Bib shorts']);
const LONG_DESCRIPTION = new Set(['Canyon Enduro', 'Carbon wheelset 45']);
const NO_ALT = new Set(AFTER ? ['Sprint S1', 'Rear light'] : ['Sprint S1', 'Nomad', 'Saddle bag', 'Summer jersey', 'Rear light', 'Cargo One', 'Alloy wheelset 30']);

for (const p of PRODUCTS) {
  const related = PRODUCTS.filter((q) => q.cat === p.cat && q !== p).slice(hash(p.slug) % 3, (hash(p.slug) % 3) + 2);
  const base = `The ${p.name} is a ${p.kind} we build and check in our own workshop before it ships.`;
  const o = {
    title: `${p.name} ${p.kind} | ${BRAND}`,
    description: `${base} Free first service and thirty-day returns.`,
    h1: p.name,
    head: `<script type="application/ld+json">{"@context":"https://schema.org","@type":"Product","name":"${p.name}"}</script>`,
    body: `<p><img src="/img/${p.slug}.png"${NO_ALT.has(p.name) ? '' : ` alt="${esc(p.name)} ${p.kind}"`}></p>
<p>${base} ${filler(p.slug, 5 + (hash(p.slug) % 9))}</p>
<h2>Details</h2><p>${filler(p.slug + '-details', 3 + (hash(p.name) % 5))}</p>
<h2>You may also like</h2><ul>${related.map((q) => `<li><a href="${q.path}">${esc(q.name)}</a></li>`).join('')}</ul>
<p><a href="${p.cat}">Back to ${CATEGORIES.find((c) => c.path === p.cat).name.toLowerCase()}</a></p>`,
  };
  if (NOINDEX.has(p.name)) o.robots = 'noindex, nofollow';
  // Two sizes of the same bike, one title.
  if (AFTER && (p.name === 'Metro 3' || p.name === 'Metro 7')) o.title = `Metro city bike | ${BRAND}`;
  // The canonical was copied from the page of another bike.
  if (AFTER && p.name === 'Aero R2') o.canonical = '/bikes/road/aero-r1/';
  if (NO_DESCRIPTION.has(p.name) || p.name === 'Volt Gravel') delete o.description;
  if (SHORT_DESCRIPTION.has(p.name)) o.description = `${p.name}, in stock now.`;
  if (LONG_DESCRIPTION.has(p.name)) {
    o.description = `${base} It comes with free first service, thirty-day returns, delivery in two working days, a lifetime frame warranty for the first owner and a fit check with one of our mechanics.`;
  }
  // duplicate-title: two wheel sizes of the same bike share one title.
  if (p.name === 'Ridge 29' || p.name === 'Ridge 275') o.title = `Ridge mountain bike | ${BRAND}`;
  // canonical-broken: the canonical still points at the URL the page had before a rename.
  if (!AFTER && p.name === 'Terra X') o.canonical = '/bikes/gravel/terra-x-old/';
  // internal-redirect-link and fetch-error, from a few product pages.
  if (p.cat.startsWith('/bikes/')) o.body += '<p><a href="/downloads/size-guide.pdf">Size guide (PDF)</a> · <a href="/shop/">See everything we sell</a></p>';
  // broken-external-link
  if (p.name === 'Carbon wheelset 45') o.body += `<p>Awarded <a href="${EXTERNAL}/press/2019-award">wheelset of the year</a>. <a href="${EXTERNAL}/catalogue" rel="nofollow">Supplier catalogue</a></p>`;
  if (p.name === 'Gravel tyre 40c') o.body += `<p>Stock levels come from our supplier: <a href="${EXTERNAL}/api/status">live status</a>.</p>`;
  if (MOVED[p.name]) {
    // The sitemap still lists the old address.
    put(p.path, redirect(301, MOVED[p.name]), 'products');
    if (p.name === 'Rain shell') {
      put(MOVED[p.name], html(MOVED[p.name], { ...o, title: `Storm shell ${p.kind} | ${BRAND}`, h1: 'Storm shell', description: 'The Storm shell replaces the Rain shell: the same cut, with taped seams and a longer back. Thirty-day returns.' }), 'products');
    }
  } else put(p.path, html(p.path, o), NOT_IN_SITEMAP.has(p.name) ? undefined : 'products');
  routes.set(`/img/${p.slug}.png`, { status: 200, type: 'image/png', body: PNG });
}
routes.set('/img/home-workshop.png', { status: 200, type: 'image/png', body: PNG });

// noindex-in-sitemap: the outlet is noindex but still listed in the sitemap.
put('/clothing/outlet/', html('/clothing/outlet/', {
  title: `Clothing outlet: last sizes | ${BRAND}`,
  description: 'Last sizes of jerseys, shorts and jackets from previous seasons, at reduced prices while stock lasts.',
  robots: 'noindex, follow',
  body: `<p>${filler('outlet', 5)}</p><ul>${PRODUCTS.filter((p) => p.cat === '/clothing/').slice(0, 3).map((p) => `<li><a href="${p.path}">${esc(p.name)}</a></li>`).join('')}</ul>`,
}), 'products');

// orphan-page: in the sitemap, linked from nowhere.
put('/clothing/jerseys/retro-team/', html('/clothing/jerseys/retro-team/', {
  title: `Retro team jersey, limited edition | ${BRAND}`,
  description: 'A limited run of our first team jersey from 2009, remade in modern fabric. Two hundred pieces, numbered.',
  body: `<p>${filler('retro', 6)}</p>`,
}), 'products');
if (!AFTER) put('/landing/black-friday/', html('/landing/black-friday/', {
  title: `Black Friday bike deals | ${BRAND}`,
  description: 'Black Friday prices on road, gravel and city bikes, with the same free first service and thirty-day returns.',
  body: `<p>${filler('black-friday', 7)}</p><p><a href="/bikes/">See all bikes</a></p>`,
}), 'pages');

// Blog
for (let n = 1; n <= BLOG_PAGES; n++) {
  const path = blogPagePath(n);
  const posts = LISTED.slice((n - 1) * POSTS_PER_PAGE, n * POSTS_PER_PAGE);
  const o = {
    title: n === 1 ? `The ${BRAND} blog: guides and workshop notes` : `Blog, page ${n} | ${BRAND}`,
    description: n === 1 ? 'Buying guides, maintenance how-tos and route ideas written by the mechanics and riders of Cadence Cycles.' : undefined,
    body: `<ul>${posts.map((p) => `<li><a href="${p.path}">${esc(p.title)}</a></li>`).join('')}</ul>
<p>${n > 1 ? `<a href="${blogPagePath(n - 1)}">Newer posts</a> ` : ''}${n < BLOG_PAGES ? `<a href="${blogPagePath(n + 1)}">Older posts</a>` : ''}</p>`,
  };
  if (n === 1) o.h1 = ['Blog', 'Guides and workshop notes']; // multiple-h1
  if (n > 1) { o.robots = 'noindex, follow'; o.canonical = null; } // noindex + missing-canonical
  put(path, html(path, o), n === 1 ? 'blog' : undefined);
}

for (const post of LISTED) {
  const i = post.i;
  const o = {
    title: post.title.length > 40 ? post.title : `${post.title} | ${BRAND}`,
    description: `${post.title}. A practical guide from the ${BRAND} workshop, with what we have learned fitting and fixing bikes every day.`,
    h1: post.title,
    body: `<p>${filler(post.slug, 8 + (hash(post.slug) % 14))}</p>
<h2>What we tell customers</h2><p>${filler(post.slug + '-2', 6 + (hash(post.title) % 10))}</p>
<p>Related: <a href="${OLD_PRODUCTS[(i * 7) % OLD_PRODUCTS.length].path}">${esc(OLD_PRODUCTS[(i * 7) % OLD_PRODUCTS.length].name)}</a> and <a href="${OLD_PRODUCTS[(i * 11 + 3) % OLD_PRODUCTS.length].path}">${esc(OLD_PRODUCTS[(i * 11 + 3) % OLD_PRODUCTS.length].name)}</a>.</p>
<p><a href="/blog/">Back to the blog</a></p>`,
  };
  // duplicate-description: the theme's default text was never replaced.
  if ((AFTER ? [9, 21] : [2, 6, 9, 13, 17, 21, 26]).includes(i)) o.description = DEFAULT_POST_DESCRIPTION;
  if ([4, 15, 23].includes(i)) delete o.description; // missing-description
  if ([11, 18].includes(i)) o.description = 'Read more on our blog.'; // description-too-short
  // image-missing-alt
  if (i % 4 === 1) o.body += `<p><img src="/img/blog-${i}.png"></p>`;
  if (i % 4 === 3) o.body += `<p><img src="/img/blog-${i}.png" alt="${esc(post.title)}"></p>`;
  if (i % 4 === 1 || i % 4 === 3) routes.set(`/img/blog-${i}.png`, { status: 200, type: 'image/png', body: PNG });
  // Links to URLs that redirect, to a deleted page and to the pre-rename URL.
  if (i === 0) o.body += '<p>Start with the <a href="/bikes/gravel/terra-x-old/">Terra X</a>, or see what is in the <a href="/sale/">sale</a>.</p>';
  if (i === 4) o.body += '<p>We covered this in <a href="/blog/winter-sale/">our winter sale post</a> too.</p>';
  if (i === 7) o.body += '<p>Compare frames in <a href="/shop/">the shop</a> or the <a href="/bikes/road/aero-r1-2024/">2024 Aero R1</a>.</p>';
  if (i === 12) o.body += '<p><a href="/workshop/booking/">Book a service online</a>.</p>';
  if (i === 5) o.body += `<p>Torque values come from the <a href="${EXTERNAL}/catalogue">supplier catalogue</a>.</p>`;
  // A post was deleted, but the list still links to it, and so does the sitemap.
  if (AFTER && i === 9) sitemap.blog.push(post.path);
  else put(post.path, html(post.path, o), i < 22 || i >= 200 ? 'blog' : undefined);
}

// Static pages
put('/about/', html('/about/', {
  title: AFTER ? `About ${BRAND}, workshop and stores` : 'About', // title-too-short
  description: 'Cadence Cycles started in 2009 as a two-person workshop. Today we build and service bikes in three cities.',
  h1: 'About Cadence Cycles',
  body: `<p>${filler('about', 9)}</p><p><a href="/about/print/">Printer-friendly version</a></p>`,
}), 'pages');
// duplicate-content: the print version repeats the page word for word and is indexable.
put('/about/print/', html('/about/print/', {
  title: `About ${BRAND} (print version)`,
  description: 'Printer-friendly version of the page about Cadence Cycles, the workshop, the team and the three stores.',
  h1: 'About Cadence Cycles',
  body: `<p>${filler('about', 9)}</p><p><a href="/about/print/">Printer-friendly version</a></p>`,
}));
put('/contact/', html('/contact/', {
  titles: AFTER ? undefined : [`Contact | ${BRAND}`, 'Contact us'], // multiple-titles
  title: `Contact | ${BRAND}`,
  description: 'Write, call or visit: contact details and opening hours for the Cadence Cycles workshop and its three stores.',
  body: `<p>${filler('contact', 4)}</p>`,
}), 'pages');
// After the release robots.txt blocks it: see below.
put('/workshop/', html('/workshop/', {
  title: `Workshop and servicing | ${BRAND}`,
  // multiple-descriptions
  descriptions: [
    'Servicing, repairs and custom builds by certified mechanics, with a fixed price list and a forty-eight hour turnaround.',
    'Bike servicing and repairs.',
  ],
  body: `<p>${filler('workshop', 7)}</p><p><a href="/workshop/booking/">Book a service</a> · <a href="/print/workshop/">Price list to print</a></p>`,
}), 'pages');
// noindex through the X-Robots-Tag header.
put('/print/workshop/', html('/print/workshop/', {
  title: `Workshop price list to print | ${BRAND}`,
  description: 'The Cadence Cycles workshop price list in a plain layout for printing: servicing, repairs and custom builds.',
  body: `<p>${filler('print-workshop', 5)}</p>`,
  reply: { headers: { 'X-Robots-Tag': 'noindex' } },
}));
// slow-response + missing-h1
put('/stores/', html('/stores/', {
  title: `Our stores in Berlin, Madrid and Lyon | ${BRAND}`,
  description: 'Addresses, opening hours and demo fleets of the three Cadence Cycles stores, in Berlin, Madrid and Lyon.',
  h1: [],
  body: `<p>${filler('stores', 5)}</p><ul><li><a href="/stores/berlin/">Berlin</a></li><li><a href="/stores/madrid/">Madrid</a></li><li><a href="/stores/lyon/">Lyon</a></li></ul>`,
  reply: { delay: 2400 },
}), 'pages');
for (const city of ['Berlin', 'Madrid', 'Lyon']) {
  const path = `/stores/${city.toLowerCase()}/`;
  put(path, html(path, {
    title: `${BRAND} ${city}: store and workshop`,
    titles: !AFTER && city === 'Berlin' ? [] : undefined, // missing-title
    description: `Opening hours, address and demo bikes at ${BRAND} ${city}. Book a fitting or a service online or by phone.`,
    h1: `${BRAND} ${city}`,
    canonical: null, // missing-canonical
    body: `<p>${filler(city, 6)}</p><p><a href="/stores/">All stores</a></p>`,
  }), 'pages');
}
// The booking form of Madrid takes its page down.
if (AFTER) routes.set('/stores/madrid/', { status: 500, type: 'text/html; charset=utf-8', body: '<!doctype html><title>Error</title><h1>Internal server error</h1>' });
put('/legal/privacy/', html('/legal/privacy/', {
  title: `Privacy policy | ${BRAND}`,
  description: 'How Cadence Cycles collects, uses and protects your personal data when you browse, buy or book a service.',
  body: `<p>${filler('privacy', 12)}</p>`,
}), 'pages');
put('/legal/terms/', html('/legal/terms/', {
  title: `Terms and conditions | ${BRAND}`,
  description: 'The terms that apply to orders, deliveries, returns and workshop services at Cadence Cycles.',
  h1: 'Terms and conditions',
  body: `<p>${filler('terms', 14)}</p>${AFTER ? '' : '<p>Previous version: <a href="/legal/terms-2023/">terms in force until 2023</a>.</p>'}`,
}), 'pages');
// missing-viewport
put('/legal/terms-2023/', html('/legal/terms-2023/', {
  title: `Terms and conditions until 2023 | ${BRAND}`,
  description: 'The previous version of the Cadence Cycles terms, kept for orders placed before January 2024.',
  viewport: false,
  body: `<p>${filler('terms-2023', 13)}</p>`,
}));
// missing-lang
put('/legal/cookies/', html('/legal/cookies/', {
  title: `Cookie policy | ${BRAND}`,
  description: 'Which cookies the Cadence Cycles site sets, what each one is for and how to switch them off.',
  lang: null,
  body: `<p>${filler('cookies', 8)}</p>`,
}), 'pages');

// Redirects
routes.set('/shop/', redirect(301, '/bikes/'));
// redirect-chain: /sale/ -> /offers/ -> /clothing/outlet/
routes.set('/sale/', redirect(301, '/offers/'));
routes.set('/offers/', redirect(302, '/clothing/outlet/'));
// redirect-loop
// After the release, it goes to the clothing.
routes.set('/promo/', redirect(302, AFTER ? '/clothing/' : '/promo/summer/'));
if (!AFTER) {
  routes.set('/promo/summer/', redirect(302, '/promo/autumn/'));
  routes.set('/promo/autumn/', redirect(302, '/promo/summer/'));
}
// sitemap-non-200: a redirect and a deleted page are still listed.
sitemap.pages.push('/sale/');
sitemap.products.push('/bikes/road/aero-r1-2024/');

// Errors
routes.set('/blog/winter-sale/', { status: 410, type: 'text/html; charset=utf-8', body: '<!doctype html><title>Gone</title><h1>Gone</h1>' });
if (AFTER) {
  put('/workshop/booking/', html('/workshop/booking/', {
    title: `Book a service | ${BRAND}`,
    description: 'Choose a day and one of our three stores, tell us what the bike needs and leave it with a mechanic.',
    body: `<p>${filler('booking', 6)}</p>`,
  }), 'pages');
} else {
  routes.set('/workshop/booking/', { status: 500, type: 'text/html; charset=utf-8', body: '<!doctype html><title>Error</title><h1>Internal server error</h1>' });
}
routes.set('/downloads/size-guide.pdf', { drop: true }); // fetch-error: the connection is cut

// Blocked by robots.txt (never requested by a polite crawler).
routes.set('/cart/', html('/cart/', { title: `Basket | ${BRAND}`, body: '<p>Your basket is empty.</p>' }));
routes.set('/account/login/', html('/account/login/', { title: `Sign in | ${BRAND}`, body: '<p>Sign in to see your orders.</p>' }));

routes.set('/robots.txt', {
  status: 200, type: 'text/plain; charset=utf-8',
  body: `User-agent: *\nDisallow: /cart/\nDisallow: /account/\nDisallow: /search\n${AFTER ? 'Disallow: /workshop/$\n' : ''}\nSitemap: ${ORIGIN}/sitemap.xml\n`,
});
const urlset = (paths) => `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${paths.map((p) => `  <url><loc>${esc(ORIGIN + p)}</loc></url>`).join('\n')}\n</urlset>\n`;
routes.set('/sitemap.xml', {
  status: 200, type: 'application/xml',
  body: `<?xml version="1.0" encoding="UTF-8"?>\n<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${Object.keys(sitemap).map((k) => `  <sitemap><loc>${ORIGIN}/sitemap-${k}.xml</loc></sitemap>`).join('\n')}\n</sitemapindex>\n`,
});
for (const [name, paths] of Object.entries(sitemap)) {
  routes.set(`/sitemap-${name}.xml`, { status: 200, type: 'application/xml', body: urlset(paths) });
}

const NOT_FOUND = { status: 404, type: 'text/html; charset=utf-8', body: `<!doctype html><html lang="en"><head><title>Page not found | ${BRAND}</title></head><body><h1>Page not found</h1><p><a href="/">Home</a></p></body></html>` };

/** What the release changes, for checking the comparison against it. */
const CHANGES = {
  'can no longer be indexed': [
    '/stores/madrid/ answers 500; /blog/what-tyre-pressure-should-you-run/ was deleted (404) and is still linked',
    '/bikes/gravel/ and three of its bikes (Nomad, Nomad Plus, Drift G1) carry a noindex',
    '/workshop/ is blocked by robots.txt',
    '/bikes/road/aero-r2/ has the canonical of the Aero R1',
    '/clothing/rain-shell/ redirects to its new name, /bikes/city/loft/ to another model',
    '/landing/black-friday/ (only in the sitemap) and /legal/terms-2023/ are not found any more',
  ],
  'can be indexed now': [
    '/bikes/electric/, its four bikes, /clothing/storm-shell/ and two blog posts are new',
    '/workshop/booking/ answered 500',
    '/bikes/gravel/terra-x/ had the canonical of a deleted page',
  ],
  'other problems': [
    'new: Metro 3 and Metro 7 share a title; a new bike has no description; older posts are one page further down the blog',
    'solved: the title of /stores/berlin/, the redirect loop of /promo/, the two titles of /contact/, five images without alt, five repeated descriptions',
  ],
  'titles rewritten': [...Object.keys(NEW_TITLES), '/about/', 'Metro 3', 'Metro 7'],
};

if (VERSION === '--list') {
  for (const [what, where] of Object.entries(CHANGES)) console.log(`${what}\n  ${where.join('\n  ')}`);
  console.log(`\n${routes.size} routes`);
  process.exit(0);
}

// ---------------------------------------------------------------- servers

function send(res, reply, method) {
  if (reply.location) {
    res.writeHead(reply.status, { Location: reply.location, 'Content-Length': 0 });
    return res.end();
  }
  const body = Buffer.isBuffer(reply.body) ? reply.body : Buffer.from(reply.body);
  res.writeHead(reply.status, { 'Content-Type': reply.type, 'Content-Length': body.length, ...(reply.headers ?? {}) });
  res.end(method === 'HEAD' ? undefined : body);
}

/** Listens on one loopback address. Nothing outside this computer can connect. */
function listenLocally(handler, port, address, { optional = false, ready } = {}) {
  const server = http.createServer(handler);
  server.on('error', (err) => {
    // A computer without IPv6 has no ::1 to listen on; 127.0.0.1 is enough there.
    if (optional && (err.code === 'EADDRNOTAVAIL' || err.code === 'EAFNOSUPPORT')) return;
    console.error(`Cannot listen on ${address} port ${port}: ${err.message}`);
    process.exit(1);
  });
  server.listen(port, address, ready);
}

function shop(req, res) {
  const reply = routes.get(req.url) ?? NOT_FOUND;
  if (reply.drop) return req.socket.destroy();
  // A little latency, the same for a given path on every run.
  const delay = reply.delay ?? 15 + (hash(req.url) % 120);
  setTimeout(() => send(res, reply, req.method), delay);
}

// "localhost" is ::1 for some clients and 127.0.0.1 for others, so the shop
// listens on both. It does not listen on the network.
listenLocally(shop, PORT, '127.0.0.1', { ready: () => console.log(`Cadence Cycles test site on ${ORIGIN}/ (${routes.size} routes), this computer only`) });
listenLocally(shop, PORT, '::1', { optional: true });

listenLocally((req, res) => {
  const ok = (body) => ({ status: 200, type: 'text/html; charset=utf-8', body: `<!doctype html><html lang="en"><head><title>${body} | Northgate Parts</title></head><body><h1>${body}</h1></body></html>` });
  const table = {
    '/': ok('Northgate Parts'),
    '/catalogue': ok('Catalogue'),
    '/api/status': { status: 503, type: 'text/plain', body: 'maintenance' },
  };
  send(res, table[req.url] ?? { status: 404, type: 'text/plain', body: 'not found' }, req.method);
}, EXT_PORT, '127.0.0.1', { ready: () => console.log(`External site on ${EXTERNAL}/`) });
