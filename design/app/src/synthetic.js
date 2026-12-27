// MOCKUP ONLY. The generator of the crawl of 10,000 URLs. Not part of the application.
/**
 * A made-up shop of `total` URLs in the same shape as the real data, to see
 * how the application holds a large crawl. Seeded, so it is the same on every load.
 * It is not a crawl, and the application says so wherever it is shown. It comes from
 * the mockup of the crawl report, design/report/mockup.html.
 */
function synthetic(total) {
  let seed = 20261223;
  const rnd = () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const int = (lo, hi) => lo + Math.floor(rnd() * (hi - lo + 1));
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const cap = (s) => s[0].toUpperCase() + s.slice(1);
  const origin = 'https://shop.example', BRAND = 'Example Store';
  const rules = Object.keys(DATA.rules);
  const ruleAt = Object.fromEntries(rules.map((code, i) => [code, i]));
  const found = rules.map(() => []);
  const issue = (code, page, en = '', es = en) => { if (code in ruleAt) found[ruleAt[code]].push([ruleAt[code], page, en ? { '§': [[en], [es]] } : []]); };

  const SECTIONS = ['women', 'men', 'kids', 'shoes', 'bags', 'sport', 'home', 'garden', 'beauty', 'outlet', 'brands', 'journal'];
  const SUBS = ['new-in', 'jackets', 'knitwear', 'shirts', 'trousers', 'dresses', 'trainers', 'boots', 'sandals', 'backpacks', 'lighting', 'textiles', 'storage', 'tableware', 'skincare', 'gifts'];
  const STATIC = ['about', 'contact', 'delivery', 'returns', 'size-guide', 'stores', 'careers', 'press', 'sustainability', 'gift-cards', 'help', 'privacy', 'terms', 'cookies'];
  const ADJ = ['linen', 'wool', 'quilted', 'relaxed', 'slim', 'oversized', 'recycled', 'waxed', 'ribbed', 'striped', 'canvas', 'leather', 'waterproof', 'cropped', 'padded', 'organic'];
  const NOUN = ['jacket', 'shirt', 'trousers', 'dress', 'trainer', 'boot', 'tote', 'backpack', 'lamp', 'throw', 'basket', 'plate', 'serum', 'scarf', 'cardigan', 'coat'];
  const DEFAULT_DESC = `${BRAND}: clothing, shoes and homeware with free delivery and thirty-day returns on every order.`;

  // How many URLs sit at each depth, then a few that only the sitemap knows.
  const orphans = Math.round(total * 0.0063);
  const plan = [1, 46, 520, 2900, 3550, 1750, 640, 260, 90, 30].map((n) => Math.max(1, Math.round((n * total) / 10000)));
  plan[0] = 1;
  plan[4] += total - orphans - plan.reduce((sum, n) => sum + n, 0);

  const pages = [], meta = [], parents = [], redirects = [], gone = [];
  const body = (p, info) => {
    const { name, kind } = info;
    const h = { lang: 'en', og: 1 };
    const t = rnd();
    if (t < 0.0015) { /* no title at all */ }
    else if (t < 0.012 && kind === 'product') h.t = name.split(' ').slice(0, 2).join(' ');
    else if (t < 0.12) h.t = `${name}: free delivery and thirty-day returns on every order | ${BRAND}`;
    else h.t = kind === 'home' ? `${BRAND}: clothing, shoes and homeware` : `${name} | ${BRAND}`;
    const ds = rnd();
    if (ds < 0.09) { /* no description */ }
    else if (ds < 0.135) h.ds = DEFAULT_DESC;
    else if (ds < 0.195) h.ds = `Buy the ${name.toLowerCase()} at ${BRAND}, with free delivery on orders over sixty euros, free returns within thirty days, a two-year guarantee and help from our team seven days a week.`;
    else if (ds < 0.225) h.ds = `${name}. In stock now.`;
    else h.ds = `Buy the ${name.toLowerCase()} at ${BRAND}. Free delivery over sixty euros, free returns within thirty days and a two-year guarantee.`;
    const hh = rnd();
    if (hh >= 0.01) h.h1 = hh < 0.03 ? [name, 'You may also like'] : [name];
    h.h2 = int(0, 8);
    if (kind === 'paged') { h.c = pages[info.list].u; if (rnd() < 0.6) h.mr = 'noindex, follow'; }
    else if (rnd() >= 0.04) h.c = 1;
    if (rnd() < 0.002) h.vp = 0;
    h.w = int(120, 1400);
    h.img = int(1, 14);
    if (rnd() < 0.14) h.alt = int(1, Math.min(3, h.img));
    if (kind === 'product' || rnd() < 0.3) h.ld = 1;
    h.li = int(40, 160);
    if (rnd() < 0.3) h.le = int(1, 6);
    if (rnd() < 0.003) h.mx = int(1, 4);
    Object.assign(p, { s: 200, ct: 'text/html', ms: rnd() < 0.008 ? int(2050, 6200) : int(60, 900), b: int(18, 260) * 1024, sm: rnd() < 0.92, h });
  };

  for (let d = 0; d < plan.length; d++) {
    parents[d] = [];
    for (let k = 0; k < plan[d]; k++) {
      const via = d ? pick(parents[d - 1]) : undefined, up = d ? meta[via] : null;
      const info = { sec: up?.sec ?? '', kind: 'product', name: '' };
      const i = pages.length;
      let u;
      if (d === 0) { u = `${origin}/`; info.kind = 'home'; info.name = BRAND; }
      else if (d === 1 && k < SECTIONS.length) { info.sec = SECTIONS[k]; info.kind = 'list'; info.name = cap(info.sec); u = `${origin}/${info.sec}/`; }
      else if (d === 1) { const s = STATIC[k - SECTIONS.length] ?? `help/topic-${k}`; info.kind = 'static'; info.name = cap(s.split('/').pop().replace(/-/g, ' ')); u = `${origin}/${s}/`; }
      else {
        const r = rnd(), base = info.sec ? `${origin}/${info.sec}` : origin;
        if (r < 0.17) { info.kind = 'image'; u = `${origin}/media/${info.sec || 'site'}/${i.toString(36)}.webp`; }
        else if (d === 2 && up.kind === 'list') {
          const j = (up.subs = (up.subs ?? 0) + 1) - 1;
          info.sub = SUBS[j % SUBS.length] + (j >= SUBS.length ? `-${1 + Math.floor(j / SUBS.length)}` : '');
          info.kind = 'list';
          info.name = `${cap(info.sec)} ${info.sub.replace(/-/g, ' ')}`;
          u = `${base}/${info.sub}/`;
        } else if (r < 0.26 && (up.kind === 'list' || up.kind === 'paged')) {
          info.kind = 'paged';
          info.list = up.kind === 'paged' ? up.list : via;
          const owner = meta[info.list];
          owner.pg = (owner.pg ?? 1) + 1;
          info.name = `${owner.name}, page ${owner.pg}`;
          u = `${pages[info.list].u}?page=${owner.pg}`;
        } else {
          const a = pick(ADJ), n = pick(NOUN), id = i.toString(36);
          info.sub = up.sub ?? pick(SUBS);
          info.name = `${cap(a)} ${n} ${id.toUpperCase()}`;
          u = `${base}/${info.sub}/${a}-${n}-${id}/`;
        }
      }
      const p = { u, d, n: 0 };
      if (via !== undefined) p.via = via;
      pages.push(p);
      meta.push(info);
      const r = d > 1 ? rnd() : 1;
      if (info.kind === 'image') {
        if (r < 0.007) { p.s = 404; gone.push(i); }
        else Object.assign(p, { s: 200, ct: 'image/webp', ms: int(20, 300), b: int(8, 400) * 1024 });
      } else if (r < 0.012) { p.s = r < 0.011 ? 404 : 410; p.ct = 'text/html'; gone.push(i); }
      else if (r < 0.014) { p.s = pick([500, 503]); p.ct = 'text/html'; }
      else if (r < 0.0145) p.e = 'request failed: operation timed out';
      else if (r < 0.033) {
        p.s = pick([301, 301, 302]);
        p.r = redirects.length && rnd() < 0.08 ? pick(redirects) : pick(parents[int(1, d - 1)]);
        redirects.push(i);
      } else if (r < 0.036) p.rb = true;
      else { body(p, info); parents[d].push(i); }
    }
  }
  for (let k = 0; k < orphans; k++) {
    const info = { sec: '', kind: 'static', name: `${cap(pick(ADJ))} ${pick(NOUN)} offer ${k + 1}` };
    const p = { u: `${origin}/landing/${info.name.toLowerCase().replace(/ /g, '-')}/`, n: 0 };
    body(p, info);
    p.sm = true;
    pages.push(p);
    meta.push(info);
  }

  // Planted on purpose: a redirect loop, repeated titles and text, canonicals to deleted pages.
  const [loopA, loopB] = redirects.slice(-2);
  pages[loopA].r = loopB;
  pages[loopB].r = loopA;
  const products = pages.map((p, i) => i).filter((i) => pages[i].h && meta[i].kind === 'product');
  const sameTitle = new Map(), sameText = new Map();
  for (let k = 1; k < products.length; k++) {
    const p = pages[products[k]], prev = pages[products[k - 1]], r = rnd();
    if (r < 0.012 && prev.h.t) p.h.t = prev.h.t;
    else if (r < 0.018) { const key = prev.dup ?? products[k - 1]; p.dup = prev.dup = key; }
    else if (r < 0.0195 && gone.length) p.h.c = pages[pick(gone)].u;
  }

  const noindex = (p) => /noindex/.test(`${p.h?.mr ?? ''} ${p.xr ?? ''}`);
  const htmlCount = pages.filter((p) => p.h).length;
  pages.forEach((p, i) => {
    const why = p.rb ? 'blocked by robots.txt' : p.r != null ? 'redirect' : !p.s ? 'request failed' : p.s !== 200 ? 'non-200 status'
      : noindex(p) ? 'noindex' : typeof p.h?.c === 'string' ? 'canonicalised' : '';
    if (why) p.why = why; else p.ix = true;
    if (!p.h) { if (rnd() < 0.3 && p.s >= 300 && meta[i].kind !== 'image') p.sm = true; }
    else if (!p.ix && p.d != null) p.sm = rnd() < 0.05;
    if (p.via === undefined) return;
    const info = meta[i], image = info.kind === 'image' ? 1 : 0;
    p.n = p.d === 1 ? htmlCount - 1 : p.d === 2 ? int(12, 240) : image ? int(1, 3) : int(1, 9);
    const from = new Set([p.via]);
    for (let k = 1; k < Math.min(p.n, p.d === 1 ? 12 : 3); k++) from.add(pick(parents[p.d === 1 ? int(1, 2) : p.d - 1]));
    from.delete(i);
    p.in = [...from].map((source) => [source, info.name, image, 0]);
  });
  pages[0].n = htmlCount - 1;
  pages[0].in = parents[1].slice(0, 12).map((i) => [i, BRAND, 0, 0]);

  pages.forEach((p, i) => {
    const h = p.h, linked = p.via === undefined ? '' : `linked from ${p.n === 1 ? '1 page' : `${p.n} pages`}, e.g. ${pages[p.via].u}`,
      linkedEs = p.via === undefined ? '' : `enlazada desde ${p.n === 1 ? '1 página' : `${p.n} páginas`}, por ejemplo ${pages[p.via].u}`;
    if (p.rb) return issue('blocked-by-robots', i, linked, linkedEs);
    if (p.e) return issue('fetch-error', i, `${p.e}; ${linked}`);
    if (p.s >= 400) { issue('broken-page', i, `${p.s}; ${linked}`, `responde ${p.s}; ${linkedEs}`); if (p.sm) issue('sitemap-non-200', i, String(p.s)); return; }
    if (p.r != null) {
      const chain = [p.u];
      for (let cur = p; cur.r != null && chain.length < 6; cur = pages[cur.r]) { chain.push(pages[cur.r].u); if (chain.indexOf(pages[cur.r].u) < chain.length - 1) break; }
      if (chain.at(-1) === chain[0] || chain.indexOf(chain.at(-1)) < chain.length - 1) issue('redirect-loop', i, chain.join(' -> '));
      else if (chain.length > 2) issue('redirect-chain', i, `${chain.length - 1} hops: ${chain.join(' -> ')}`, `${chain.length - 1} saltos: ${chain.join(' -> ')}`);
      issue('internal-redirect-link', i, `${p.s} to ${pages[p.r].u}; ${linked}`, `${p.s} a ${pages[p.r].u}; ${linkedEs}`);
      if (p.sm) issue('sitemap-non-200', i, `${p.s} to ${pages[p.r].u}`);
      return;
    }
    if (!h) return;
    if (!h.t) issue('missing-title', i);
    else {
      const len = [...h.t].length;
      if (len > 60) issue('title-too-long', i, `${len} characters: ${h.t}`, `${len} caracteres: ${h.t}`);
      else if (len < 20) issue('title-too-short', i, `${len} characters: ${h.t}`, `${len} caracteres: ${h.t}`);
      if (p.ix) sameTitle.set(h.t, [...(sameTitle.get(h.t) ?? []), i]);
    }
    if (!h.ds) issue('missing-description', i);
    else {
      const len = [...h.ds].length;
      if (len > 160) issue('description-too-long', i, `${len} characters`, `${len} caracteres`);
      else if (len < 70) issue('description-too-short', i, `${len} characters`, `${len} caracteres`);
    }
    if (p.dup != null && p.ix) sameText.set(p.dup, [...(sameText.get(p.dup) ?? []), i]);
    if (!h.h1) issue('missing-h1', i);
    else if (h.h1.length > 1) issue('multiple-h1', i, `${h.h1.length} <h1> tags`, `${h.h1.length} etiquetas <h1>`);
    if (h.c == null) issue('missing-canonical', i);
    else if (typeof h.c === 'string') {
      issue('canonicalised', i, `canonical is ${h.c}`, `la canónica es ${h.c}`);
      if (meta[i].kind === 'product') issue('canonical-broken', i, `canonical ${h.c} answers 404`, `la canónica ${h.c} responde 404`);
    }
    if (noindex(p)) { issue('noindex', i); if (p.sm) issue('noindex-in-sitemap', i); }
    if (p.ix && !p.sm && p.d != null) issue('not-in-sitemap', i);
    if (h.alt) issue('image-missing-alt', i, `${h.alt} of ${h.img === 1 ? '1 image' : `${h.img} images`}`, `${h.alt} de ${h.img === 1 ? '1 imagen' : `${h.img} imágenes`}`);
    if (h.vp === 0) issue('missing-viewport', i);
    if (h.mx) issue('mixed-content', i, `${h.mx} insecure ${h.mx === 1 ? 'resource' : 'resources'}`, `${h.mx} ${h.mx === 1 ? 'recurso inseguro' : 'recursos inseguros'}`);
    if (p.ms > 2000) issue('slow-response', i, `${p.ms} ms`);
    if (p.d > 4) issue('deep-page', i, `${p.d} clicks from the start page`, `a ${p.d} clics del inicio`);
    if (p.d == null) issue('orphan-page', i);
    delete p.dup;
  });
  const shared = (groups, code) => {
    for (const group of groups.values()) {
      if (group.length < 2) continue;
      for (const i of group) issue(code, i, `shared with ${group.length === 2 ? '1 other page' : `${group.length - 1} other pages`}, e.g. ${pages[group.find((other) => other !== i)].u}`, `igual en ${group.length === 2 ? 'otra página' : `otras ${group.length - 1} páginas`}, por ejemplo ${pages[group.find((other) => other !== i)].u}`);
    }
  };
  shared(sameTitle, 'duplicate-title');
  shared(sameText, 'duplicate-content');
  const defaults = new Map([['', pages.map((p, i) => i).filter((i) => pages[i].ix && pages[i].h?.ds === DEFAULT_DESC)]]);
  shared(defaults, 'duplicate-description');
  for (const rows of found) rows.sort((a, b) => (pages[a[1]].u < pages[b[1]].u ? -1 : 1));

  const tally = (sev) => found.reduce((sum, rows, k) => sum + (DATA.rules[rules[k]][0] === sev ? rows.length : 0), 0);
  const inSitemap = pages.filter((p) => p.sm).length;
  return {
    v: 1, synthetic: true, tool: 'Crawlroad', version: '0.1.0', seed: `${origin}/`, started: '2026-12-27T16:05:10+01:00',
    command: 'crawlroad https://shop.example/ --output report',
    settings: {
      concurrency: 5, delay_ms: 0, max_pages: total, max_depth: null, timeout_secs: 20, user_agent: 'crawlroad/0.1.0 (+https://github.com/IvanChesa/crawlroad)',
      respect_robots: true, use_sitemaps: true, check_external: false, check_resources: true, include_subdomains: false, include: [], exclude: [], credentials: false,
    },
    limits: { title: [20, 60], description: [70, 160], slow_ms: 2000, deep_clicks: 4 },
    duration: 3610, truncated: true, interrupted: false, not_run: [...WHOLE], files: null,
    robots: { url: `${origin}/robots.txt`, status: 200, crawl_delay_secs: null },
    sitemaps: [
      { url: `${origin}/sitemap.xml`, status: 200, is_index: true, entries: 2, error: null },
      { url: `${origin}/sitemap-pages.xml`, status: 200, is_index: false, entries: Math.round(inSitemap * 0.12), error: null },
      { url: `${origin}/sitemap-products.xml`, status: 200, is_index: false, entries: inSitemap - Math.round(inSitemap * 0.12), error: null },
    ],
    sitemap_urls: inSitemap,
    summary: {
      urls: pages.length, internal_urls: pages.length,
      html_pages: htmlCount, indexable_pages: pages.filter((p) => p.h && p.ix).length,
      redirects: redirects.length,
      client_errors: pages.filter((p) => p.s >= 400 && p.s < 500).length,
      server_errors: pages.filter((p) => p.s >= 500).length,
      failed_requests: pages.filter((p) => p.e).length,
      blocked_by_robots: pages.filter((p) => p.rb).length,
      external_urls_checked: 0,
      errors: tally('error'), warnings: tally('warning'), notices: tally('notice'),
    },
    rules, pages, issues: found.flat(),
  };
}

