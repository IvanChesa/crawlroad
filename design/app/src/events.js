// ------------------------------------------------------------ what happens when something is pressed
/** `mock`: something that the application would do and a mockup cannot. */
const mock = (text) => toast(_(`Mockup: ${text}.`, `Maqueta: ${text}.`), true);

document.addEventListener('click', (e) => {
  const row = e.target.closest('.g-body .g-row');
  if (row && getSelection().isCollapsed) { F.at = +row.dataset.k; return openSheet(F.rows[F.at].i, 'table'); }
  const strip = e.target.closest('#roadbook') && cellAt(e);
  if (strip) { setCursor(strip.band, strip.k); for (const b of M.bands) b.strip.tabIndex = b === strip.band ? 0 : -1; strip.band.strip.focus({ preventScroll: true }); return openSheet(strip.band.b.cells[strip.k], `band:${strip.band.k}`); }
  if (e.target.id === 'sheet' && e.target.matches(':modal')) return closeSheet();
  if (!e.target.closest('#cols')) $('#cols')?.removeAttribute('open');
  const t = e.target.closest('button');
  if (!t || t.disabled) return;
  const d = t.dataset, C = here();
  if (V.closed && ['again', 'mock', 'quit', 'delete', 'note', 'off', 'stop'].some((k) => k in d)) return toast(_('Crawlroad is closed: open it again to do this.', 'Crawlroad está cerrado: ábrelo otra vez para hacer esto.'));
  if ('mock' in d) return mock(d.mock);
  if (d.page != null) return openSheet(+d.page, d.ctx, t.closest('#sheet') ? { ...S.sheet } : null);
  if (d.box) return openBox(d.box);
  if ('home' in d) return go({ screen: 'home', key: null, first: false });
  if (d.open) return go({ screen: 'crawl', key: d.open, box: 'map', side: 'strip' });
  if (d.since) return go({ screen: 'crawl', key: d.since, box: 'since', side: 'desk' });
  if ('watch' in d) return go({ screen: 'crawl', key: JOBKEY, box: 'map', side: 'desk' });
  if ('result' in d) { const key = JOB.result; JOB = null; return go({ screen: 'crawl', key, box: 'map', side: 'strip' }); }
  if (d.again) return startCrawl(d.again.replace('-stopped', ''));
  if (d.withLimit) return startCrawl('shop-3');
  if (d.withOptions) return go({ screen: 'home', key: null, address: d.withOptions, options: true });
  if ('stop' in d) return askStop();
  if ('strip' in d) { V.side = 'strip'; document.body.dataset.side = 'strip'; return focusHeading(); }
  if (d.liveFilter) { resetFilters({ resp: d.liveFilter }); F.C = C; return go({ box: 'urls', side: 'desk' }); }

  // the sites
  if (d.fold) { openSites.has(d.fold) ? openSites.delete(d.fold) : openSites.add(d.fold); redrawSites(); return $(`[data-fold="${d.fold}"]`)?.focus(); }
  if (d.delete) return askDelete(d.delete);
  if (d.note) return askNote(d.note);
  if ('options' in d) { keepAddress(); V.options = !V.options; render(); return $('[data-options]').focus(); }

  // a problem
  if (d.tick) return tick(d.tick);
  if (d.copyUrls) { const list = [...new Set(C.rules.find((r) => r.code === d.copyUrls).pages)].map((i) => C.pages[i].u); return copy(list.join('\n'), T.copied(list.length)); }
  if (d.copyTask) return copy(taskText(C, C.rules.find((r) => r.code === d.copyTask)), _('Copied: what it is, how to fix it and the URLs.', 'Copiado: qué es, cómo se arregla y las URL.'));
  if (d.inTable) { resetFilters({ issue: `r:${d.inTable}` }); F.C = C; return go({ box: 'urls', side: 'desk' }); }
  if (d.onMap) { go({ box: 'map', side: 'desk' }); setHighlight(`r:${d.onMap}`); $('#map-hl').scrollIntoView({ block: 'center' }); $('#map-hl button').focus({ preventScroll: true }); return; }
  if (d.more) { const r = C.rules.find((x) => x.code === d.more), ul = $('#finds'), at = ul.childElementCount; ul.insertAdjacentHTML('beforeend', findsHtml(C, r, at, MORE)); $('#more').innerHTML = moreHtml(r, ul.childElementCount); return ($('button', ul.children[at]) ?? $('#more button'))?.focus(); }
  if (d.off) return mock(_(`“${C.rules.find((r) => r.code === d.off).title}” would be turned off in the crawlroad.toml of this site, from the next crawl on`, `«${C.rules.find((r) => r.code === d.off).title}» se apagaría en el crawlroad.toml de este sitio, desde el próximo rastreo`));

  // the map
  if (d.group) return setHighlight(M.hlKey === `g:${d.group}` ? null : `g:${d.group}`, true);
  if ('clearHl' in d) { setHighlight(null, true); $$('.layer').forEach((b) => b.setAttribute('aria-pressed', 'false')); return ($('#legend button') ?? $('.layer'))?.focus(); }
  if (d.layer) { const on = M.hlKey !== `r:${d.layer}`; setHighlight(on ? `r:${d.layer}` : null, true); return $$('.layer').forEach((b) => b.setAttribute('aria-pressed', String(on && b === t))); }

  // the table
  if (d.resp) { F.resp = d.resp; return query(); }
  if (d.sort) { const col = COLS.find((c) => c.key === d.sort); F.dir = F.sort === d.sort ? -F.dir : col.first ?? 1; F.sort = d.sort; drawHead(); return query(); }
  if (t.id === 't-clear') { resetFilters(); $('#q').value = ''; $('#f-kind').value = 'all'; if ($('#f-issue')) $('#f-issue').value = 'any'; query(); return $('#q').focus(); }
  if (t.id === 't-news') { query({ stay: true }); return $('#grid').focus(); }

  // what changed
  if (d.leg) { openLegs.has(d.leg) ? openLegs.delete(d.leg) : openLegs.add(d.leg); const y = $('#desk').scrollTop; renderDesk(); $('#desk').scrollTop = y; return $(`[data-leg="${d.leg}"]`).focus({ preventScroll: true }); }

  // the sheet
  if (t.id === 'sheet-close') return closeSheet();
  if (t.id === 'sheet-prev') return stepSheet(-1);
  if (t.id === 'sheet-next') return stepSheet(1);
  if (t.id === 'sheet-copy') return copy(S.sheet.C.pages[S.last].u, T.copied(1));
  if (t.id === 'sheet-back') { S.sheet = S.sheet.back; drawSheet(); return $('#sheet-h').focus(); }

  // the program
  if ('settings' in d) return settings();
  if ('closeAsk' in d) return $('#ask').close('');
  if ('quit' in d) { $('#ask').close(''); return askQuit(); }
  if ('reopen' in d) { V.closed = V.lost = false; render(); focusHeading(); return toast(_('Connected again.', 'Conectado otra vez.')); }
});

function askQuit() {
  const running = JOB?.state === 'running';
  const quit = () => { if (running) { clearTimeout(JOB.timer); JOB = null; } const lost = running; Object.assign(V, { closed: true, lost }); if (V.key === JOBKEY) Object.assign(V, { screen: 'home', key: null }); render(); };
  if (!running) return quit();
  ask(`${lead(_('Quit with a crawl running?', '¿Salir con un rastreo en marcha?'), _(`The crawl of ${esc(JOB.C.host)} is only written when it ends: what it has found until now would be lost.`, `El rastreo de ${esc(JOB.C.host)} solo se escribe al terminar: lo que ha encontrado hasta ahora se perdería.`))}<p class="ask-do"><button class="btn" value="" autofocus>${_('Keep crawling', 'Seguir rastreando')}</button><button class="btn is-main" value="yes">${_('Quit and lose it', 'Salir y perderlo')}</button></p>`, (answer) => { if (answer === 'yes') quit(); });
}

document.addEventListener('submit', (e) => { if (e.target.id === 'start') { e.preventDefault(); submitAddress(); } });
const keepAddress = () => { const a = $('#address'); if (a) V.address = a.value; };
document.addEventListener('input', (e) => {
  const t = e.target;
  if (t.id === 'q') { F.q = t.value; return query(); }
  if (t.closest('#options') && t.name && t.name !== 'pass' && !['checkbox', 'radio'].includes(t.type)) { O[t.name] = t.value; sentence(); }
  if (t.id === 'address') { V.address = t.value; if (oops) { oops = ''; $('#oops').textContent = ''; t.removeAttribute('aria-invalid'); t.closest('.address').classList.remove('is-wrong'); } sentence(); }
});
const sentence = () => { $('#summary').textContent = optionsSentence(); if ($('#command')) $('#command').innerHTML = `<code>${command()}</code>`; };
document.addEventListener('change', (e) => {
  const t = e.target;
  if (t.closest('#options') && ['checkbox', 'radio'].includes(t.type)) {
    O[t.name] = t.type === 'checkbox' ? t.checked : t.value;
    if (['what', 'speed'].includes(t.name)) { keepAddress(); render(); $(`#options [name="${t.name}"][value="${t.value}"]`).focus(); } else sentence();
  }
  if (t.id === 'pick-crawl') go({ key: t.value, box: boxesOf(crawlOf(t.value)).includes(V.box) ? V.box : 'map' }, { focus: false }), $('#pick-crawl').focus();
  if (t.id === 'pick-since') { if (t.value !== sinceOf(V.key)?.from) mock(_('it would be compared with that crawl; the mockup only has the comparison with the one before', 'se compararía con ese rastreo; la maqueta solo tiene la comparación con el anterior')); if (sinceOf(V.key)) t.value = sinceOf(V.key).from; }
  if (t.name === 'lens') { M.lens = t.value; setHighlight(null); }
  if (t.name === 'report-lang') reportLang = t.value;
  if (t.name === 'lang') { setLang(t.value); $('#ask').close(''); settings(); $(`#ask [name="lang"][value="${t.value}"]`).focus(); }
  if (t.name === 'theme') setTheme(t.value);
  if (t.id === 'f-issue') { F.issue = t.value; F.ruleSet = t.value.startsWith('r:') ? new Set(F.C.rules.find((r) => r.code === t.value.slice(2)).pages) : null; query(); }
  if (t.id === 'f-kind') { F.kind = t.value; query(); }
  if (t.dataset.col) { picked ??= new Set(G.cols.map((c) => c.key)); t.checked ? picked.add(t.dataset.col) : picked.delete(t.dataset.col); fitColumns(); }
});
document.addEventListener('toggle', (e) => { if (e.target.id === 'why') { explain = e.target.open; store.set('explain', explain ? 'yes' : 'no'); } }, true);

document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    if (!$('#tip').hidden) { $('#tip').hidden = true; hushed = pointed; return; }
    if ($('#cols')?.open) { $('#cols').open = false; return $('#cols summary').focus(); }
    if ($('#ask').open) return;
    if ($('#sheet').open) { e.preventDefault(); return closeSheet(); }
  }
  mapKey(e); gridKey(e);
  // In the strip, the arrows go from box to box. The Tab key also does.
  const b = e.target.closest?.('button.box');
  if (b && ['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) {
    e.preventDefault();
    const all = $$('#strip button.box'), at = all.indexOf(b);
    all[{ ArrowDown: Math.min(at + 1, all.length - 1), ArrowUp: Math.max(at - 1, 0), Home: 0, End: all.length - 1 }[e.key]].focus();
  }
});
$('#sheet').addEventListener('cancel', (e) => { e.preventDefault(); closeSheet(); });
document.addEventListener('pointermove', (e) => { if (!M.bands.length || !$('#roadbook')) return; const c = e.pointerType === 'touch' || !e.target.closest?.('#roadbook') ? null : cellAt(e); if (c || ringed) point(c?.band ?? null, c?.k); });
document.addEventListener('focusin', (e) => { const s = e.target.closest?.('.band-strip'); if (s?.matches(':focus-visible')) { const band = M.bands[+s.dataset.band]; point(band, band.b.at, true); } });
document.addEventListener('focusout', (e) => { if (e.target.closest?.('.band-strip')) point(null); });
let frame = 0;
new ResizeObserver(() => { cancelAnimationFrame(frame); frame = requestAnimationFrame(() => { if ($('#roadbook')) layoutMap(); }); }).observe($('#stage'));
roomy.addEventListener('change', () => { if ($('#sheet').open) { const s = S.sheet; closeSheet(true); openSheet(s.list[s.pos], s.ctx); } });

function setTheme(value) { if (value) document.documentElement.dataset.theme = value; else delete document.documentElement.dataset.theme; }
function setLang(value) {
  LANG = value; T = TEXTS[value];
  if (JOB?.C) JOB.C.bands = JOB.C.bands.map((b) => ({ ...bandOf(b.key, b.cells), at: b.at }));
  closeSheet(true);
  render();
}
