// ------------------------------------------------------------ the sheet of one URL
// On a wide screen it stays beside the desk, so one can go through a list with it open.
// On the rest it covers the desk, and closing it goes back to the same place.
const S = { sheet: null, from: null };
const roomy = matchMedia('(min-width: 75rem)');

function openSheet(i, ctx = '', back = null) {
  point(null);
  const C = here(), box_ = V.box;
  let list = ctx === 'table' ? F.rows.map((p) => p.i) : ctx.startsWith('rule:') ? [...new Set(C.rules.find((r) => r.code === ctx.slice(5)).pages)] : ctx.startsWith('band:') ? M.bands[+ctx.slice(5)].b.cells : [i];
  if (!list.includes(i)) list = [i];
  const where = list.length < 2 ? '' : ctx === 'table' ? T.sheet.inTable : ctx.startsWith('rule:') ? T.sheet.withFinding : T.sheet.inRow;
  const d = $('#sheet');
  if (!d.open) S.from = document.activeElement;
  S.sheet = { list, pos: list.indexOf(i), where, back, ctx, C, box: box_ };
  if (!d.open) {
    // Beside the desk it is one more part of the page; over it, everything else waits.
    if (roomy.matches) { ($('#dock') ?? $('#stage')).append(d); d.show(); document.body.classList.add('has-sheet'); } else { document.body.append(d); d.showModal(); }
  }
  drawSheet();
  $('#sheet-h').focus({ preventScroll: true });
}
function closeSheet(quiet) {
  const d = $('#sheet');
  if (!d.open) { if (d.parentElement !== document.body) document.body.append(d); return; }
  d.close();
  document.body.append(d);
  document.body.classList.remove('has-sheet');
  S.sheet = null;
  if (V.box === 'urls') drawRows(true);
  if (!quiet) { const back = S.from?.isConnected && S.from !== document.body ? S.from : $(`[data-page="${S.last}"]`) ?? $('#desk h1'); back?.focus({ preventScroll: true }); }
}

function hops(C, p) {
  const out = [], seen = new Set([p.i]);
  let cur = p, loop = false;
  while (cur?.r != null && out.length < 12) {
    out.push(cur.r);
    if (typeof cur.r !== 'number') break;
    if (seen.has(cur.r)) { loop = true; break; }
    seen.add(cur.r);
    cur = C.pages[cur.r];
  }
  return `<ol class="trail">${out.map((to, k) => `<li><span>${k + 1}</span><span>${typeof to === 'number' ? `${urlButton(C, to)} <span class="detail">${esc(statusShort(C.pages[to]))}</span>` : `<span class="u">${esc(to)}</span>`}</span></li>`).join('')}</ol>${loop ? `<p>${T.sheet.loop}</p>` : ''}`;
}

function sheetBody(C, p) {
  const h = unreadable(p) ? null : p.h, W = T.sheet, aside = (text) => ` <span class="detail">${text}</span>`;
  const quoted = (text, length, tags) => `${said(p, text)}${aside(W.characters(length ?? [...text].length))}${tags ? aside(tags) : ''}`;
  const at = (to) => (typeof to === 'number' ? urlButton(C, to) : `<span class="u">${esc(to)}</span>`);
  const out = [];
  if (C.live) out.push(`<p class="aside">${_('The crawl is still running: the problems of this URL and the links that lead to it come when it ends.', 'El rastreo sigue en marcha: los problemas de esta URL y los enlaces que llevan a ella saldrán cuando termine.')}</p>`);
  else {
    const D = sinceOf(C.key), then = D?.urls.find((u) => u.u === p.u && u.k);
    out.push(`<h2>${p.iss.length ? W.findings(p.iss.length) : W.nothing}</h2>`);
    if (p.iss.length) out.push(`<ul class="sheet-issues">${p.iss.map((row) => { const r = C.rules[row[0]], detail = detailHtml(C, row); return `<li>${sign(SEV_SIGN[r.sev])}<div><p><b>${titleHtml(r.title)}</b><span class="vh"> (${T.severity[r.sev].noun(1)})</span></p>${detail ? `<p class="detail">${detail}</p>` : ''}<p>${rich(r.explain[2])}</p>${r.rows.length > 1 && V.box !== ruleId(r) && V.screen === 'crawl' ? `<p><button type="button" class="linkbtn" data-box="${ruleId(r)}">${W.seeAll(r.rows.length)}</button></p>` : ''}</div></li>`; }).join('')}</ul>`);
    if (then && then.was && then.now) out.push(`<h2>${_('What changed', 'Qué cambió')}</h2>${pairsHtml(D, then)}`);
  }
  out.push(`<h2>${W.answer}</h2>`, factsHtml([
    [W.status, esc(statusText(p))], p.e && [W.error, esc(p.e)], [W.contentType, esc(p.ct ?? '')], [W.responseTime, p.ms == null ? '' : T.ms(p.ms)], [W.size, p.b == null ? '' : T.bytes(p.b)],
    (p.z || isPage(p) || p.lo) && p.cls === 'ok' && [W.compression, p.z ? W.compressionValue(esc(p.z), p.zb == null ? '' : T.bytes(p.zb)) : T.none],
    p.s && [W.cache, esc(p.cc ?? T.none)],
    h?.rf && [W.refresh, h.rf[1] === p.i ? W.reloads(h.rf[0]) : W.refreshHtml(h.rf[0], at(h.rf[1]))],
  ]));
  if (p.r != null) out.push(`<p>${W.redirectsTo}</p>`, hops(C, p));
  if (!p.x) {
    const canonical = (c) => (c === 1 ? W.thisUrl : C.index.has(c) ? urlButton(C, C.index.get(c)) : `<span class="u">${esc(c)}</span>`);
    const canonicals = [h?.c != null && canonical(h.c) + (h.cn ? aside(W.canonicalTags(h.cn)) : ''), ...(p.ch ?? []).filter((c) => c !== h?.c).map((c) => canonical(c) + aside(W.canonicalHeader))].filter(Boolean);
    out.push(`<h2>${W.indexing}</h2>`, factsHtml([
      [W.indexable, !notForSearch(p) ? (p.ix ? T.yes : W.notBecause(esc(whyNot(p)))) : W.notAPage], [W.robots, p.rb ? W.robotsForbids : W.robotsAllows], [W.inSitemap, p.sm ? T.yes : T.no],
      (h || canonicals.length) && [W.canonical, canonicals.join('<br>') || T.none], h && [W.metaRobots, esc(h.mr ?? T.none)], p.s && [W.robotsHeader, esc(p.xr ?? T.none)],
    ]));
  }
  if (p.hl && !C.live) out.push(`<h2>${W.versions}</h2>`, factsHtml(p.hl.map(([code, to, places]) => { const known = C.pages[to]; return [`<code>${code ? esc(code) : W.noCode}</code>`, `${known === p ? W.thisUrl : known ? urlButton(C, to) : `<span class="u">${brk(shortOf(C, to))}</span>`}<span class="detail">${W.namedIn(places)}</span>`]; })));
  if (h) out.push(`<h2>${W.content}</h2>`, factsHtml([
    [W.title, h.t ? quoted(h.t, h.tl, h.tn > 1 && W.titleTags(h.tn)) : T.none], [W.description, h.ds ? quoted(h.ds, h.dl, h.dn > 1 && W.descriptionTags(h.dn)) : T.none],
    [W.heading, h.h1?.length ? h.h1.map((t) => said(p, t)).join('<br>') : T.none], [W.subheadings, W.subheadingsValue(h.h2 ?? 0)], [W.language, esc(h.lang ?? W.notDeclared)], [W.viewport, h.vp === 0 ? W.notSet : W.set],
    [W.words, num(h.w ?? 0)], [W.images, h.img ? W.imagesValue(h.img, h.alt) : T.none], [W.structuredData, h.ld ? W.jsonLd(h.ld, h.lx, h.lu) : T.none], h.lt && [W.structuredTypes, h.lt.map((type) => `<code>${esc(type)}</code>`).join(', ')],
    [W.openGraph, h.og ? W.present : W.missing], h.mx && [W.insecure, num(h.mx)],
  ]));
  if (p.xt && C.m.settings.extract) out.push(`<h2>${W.extracted}</h2>`, factsHtml(p.xt.map((got, k) => [esc(C.m.settings.extract[k].name), !got ? W.tookTooLong : !got[1] ? T.none : got[0].map((v) => said(p, v)).join('<br>')])));
  if (p.lo) {
    out.push(`<h2>${W.use}</h2>`, factsHtml([[W.usedBy, W.pages(p.lo.n)], p.lo.eg != null && [p.lo.n > 1 ? W.usedByExample : W.usedByOne, at(p.lo.eg)], p.lo.css != null && [W.namedInSheet, at(p.lo.css)]]));
    if (onlyLoaded(p)) return out.join('');
  }
  if (!C.live) out.push(`<h2>${W.links}</h2>`, factsHtml([!p.x && [W.clicks, p.d ?? W.notLinked], [W.linkedFrom, W.pages(p.n ?? 0)], p.ls != null && [W.linkScore, W.linkScoreValue(p.ls)], h && [W.linksOut, W.linksOutValue(h.li ?? 0, h.le ?? 0)]]));
  const way = [];
  for (let cur = p, guard = 0; cur.via != null && guard < 40; guard++) { cur = C.pages[cur.via]; way.unshift(cur); }
  if (way.length) out.push(`<p>${W.way}</p><ol class="trail">${[...way, p].map((q) => `<li><span>${q.d ?? ''}</span>${q === p ? `<b class="u">${esc(p.path)}</b>` : urlButton(C, q.i)}</li>`).join('')}</ol>`);
  if (p.in?.length && !C.live) out.push(`<p>${W.linking(p.in.length, p.n)}</p><ul class="sheet-list">${p.in.map(([from, text, image, nofollow]) => `<li>${urlButton(C, from)}<span class="detail">${image ? W.asImage : text ? W.withTextHtml(said(C.pages[from], text)) : W.withNoText}${nofollow ? `, ${W.nofollow}` : ''}</span></li>`).join('')}</ul>`);
  return out.join('');
}

function drawSheet(stepped) {
  const { list, pos, where, back, C } = S.sheet, p = C.pages[list[pos]], kind = kindOf(p);
  S.last = p.i;
  $('#sheet').innerHTML = `<div class="sheet-in"><header class="sheet-head"><p class="sheet-status">${sign(markOf(p, 'response'))}<b>${esc(statusText(p))}</b>${kind === T.kinds.url ? '' : `<span>${esc(kind)}</span>`}</p><button type="button" class="btn is-small" id="sheet-close">${T.pageHtml.close}</button>
    <h1 id="sheet-h" tabindex="-1" aria-label="${esc(p.u)}">${brk(p.u)}</h1><p class="sheet-links"><a href="${esc(/^https?:/i.test(p.u) ? p.u : '#')}" target="_blank" rel="noreferrer noopener">${T.pageHtml.openUrl}</a><button type="button" class="linkbtn" id="sheet-copy">${T.pageHtml.copyUrl}</button></p></header>
    <div class="sheet-body" tabindex="0" role="region" aria-labelledby="sheet-h">${sheetBody(C, p)}</div>
    ${list.length > 1 || back ? `<footer class="sheet-foot">${list.length > 1 ? `<button type="button" class="btn is-small" id="sheet-prev" ${pos ? '' : 'disabled'}>${T.pageHtml.previous}</button>` : ''}<div class="sheet-mid">${back ? `<button type="button" class="linkbtn" id="sheet-back">${esc(T.sheet.backTo(C.pages[back.list[back.pos]].path))}</button>` : ''}${list.length > 1 ? `<p>${T.sheet.position(pos + 1, list.length, where)}</p>` : ''}</div>${list.length > 1 ? `<button type="button" class="btn is-small" id="sheet-next" ${pos < list.length - 1 ? '' : 'disabled'}>${T.pageHtml.next}</button>` : ''}</footer>` : ''}
    <p class="vh" id="sheet-live" aria-live="polite">${stepped ? esc(p.path) : ''}</p></div>`;
  if (S.sheet.ctx === 'table' && $('#grid')) { const k = F.rows.indexOf(p); if (k >= 0) moveRow(k); }
  for (const li of $$('.finds li')) li.classList.toggle('is-shown', !!$(`[data-page="${p.i}"][data-ctx^="rule"]`, li));
}
function stepSheet(by) {
  const s = S.sheet;
  if (!s || s.pos + by < 0 || s.pos + by >= s.list.length) return;
  s.pos += by;
  drawSheet(true);
  const b = $(by > 0 ? '#sheet-next' : '#sheet-prev');
  (b.disabled ? $(by > 0 ? '#sheet-prev' : '#sheet-next') : b).focus();
}
