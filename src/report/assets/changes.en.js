// The words of the change report in English. What is also said on screen (the
// verdict, how the crawls differ, what happens at each step of the road) comes
// with the data, from src/report/changes/words.rs; so do the texts of the rules
// and the details of the findings.
//
// Another language is another file like this one, with the same keys (a test
// in ../changes/html.rs checks it).
const TEXT = (() => {
  'use strict';
  const whole = new Intl.NumberFormat('en-GB');
  const oneDecimal = new Intl.NumberFormat('en-GB', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const num = (x) => whole.format(x);
  const count = (x, one, many) => `${num(x)} ${x === 1 ? one : many ?? one + 's'}`;
  const pages = (n) => count(n, 'page');
  const urls = (n) => count(n, 'URL');
  const list = (parts) => (parts.length < 2 ? parts.join('') : `${parts.slice(0, -1).join(', ')} and ${parts.at(-1)}`);
  const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

  return {
    lang: 'en',
    num,
    urls,
    pages,
    list,
    ms: (v) => (v >= 1000 ? `${oneDecimal.format(v / 1000)}\u00a0s` : `${v}\u00a0ms`),
    duration: (s) =>
      s < 60 ? `${s < 10 ? oneDecimal.format(s) : Math.round(s)}\u00a0s`
      : s < 3600 ? `${Math.floor(s / 60)}\u00a0min ${Math.floor(s % 60)}\u00a0s`
      : `${Math.floor(s / 3600)}\u00a0h ${Math.floor((s % 3600) / 60)}\u00a0min`,
    date: (d) => `${d.day} ${MONTHS[d.month - 1]} ${d.year}, ${d.time}${d.zone ? ` (${d.zone})` : ''}`,
    fromTo: (from, to) => `From ${from} to ${to}`,

    // What the page says before any data: the elements with data-t (their
    // content), data-t-label (aria-label) and data-t-hint (placeholder).
    // {tool} is the name of the program.
    pageHtml: {
      skip: 'Skip to the report',
      brand: '<b>{tool}</b> change report',
      titlePrefix: 'What has changed on ',
      navPages: 'Pages',
      navProblems: 'Problems',
      navChanges: 'Every change',
      navAbout: 'About',
      pagesTitle: 'Pages that can be indexed',
      problemsTitle: 'Problems',
      changesTitle: 'Every change',
      search: 'Search',
      show: 'Show',
      fieldFilter: 'What changed',
      empty: 'No URL matches these filters.',
      clear: 'Clear the filters',
      onPaper: 'This table is not printed. It is in the file, with search and filters, and in <code>changes.csv</code>.',
      previous: 'Previous',
      next: 'Next',
      aboutTitle: 'About this comparison',
      aboutLede: 'Which two crawls these are, how they were made and what counts as a change.',
      footTool: 'is an open-source SEO crawler for the command line:',
      footOffline: 'This report is a single file. It works offline and loads nothing from the network.',
      close: 'Close',
      openUrl: 'Open this URL in a new tab',
      copyUrl: 'Copy the URL',
    },
    pageLabels: {
      sections: 'Sections of this report',
      tablePages: 'Pages of the table of changes',
      searchHint: 'Part of a URL or of a title',
    },
    documentTitle: (host) => `${host}: what has changed`,

    // ---------------------------------------------------------- masthead
    firstTitle: 'Look first at',
    farTitle: 'The two crawls did not look at the site in the same way',
    scoreCaption: 'Problems found, by severity',
    scoreHeads: ['New', 'Solved', 'Still there'],
    /** What the number of a cell says to those who hear it on its own. */
    scoreCell: (n, sev, column) => ` ${n === 1 ? sev : `${sev}s`} ${['new', 'solved', 'still there'][column]}`,
    severity: {
      error: { one: 'error', title: 'Errors' },
      warning: { one: 'warning', title: 'Warnings' },
      notice: { one: 'notice', title: 'Notices' },
    },
    sev: (n, sev) => count(n, sev),

    // ---------------------------------------------------------- the road
    roadLede: 'Read it downwards, from the first crawl to the second. A page leaves the road when search engines can no longer index it, and joins it when they can.',
    roadLedeStill: 'No page has left the road and none has joined it.',
    total: (n) => `total ${num(n)}`,
    startCount: (n) => (n === 1 ? 'page' : 'pages'),
    startText: (n, side) => `${urls(n)} found by the first crawl.${side}`,
    endText: (n, side) => `${urls(n)} found by the second crawl.${side}`,
    cutNote: (limit) => (limit ? ` It stopped at its limit of ${urls(limit)}.` : ' It was interrupted.'),
    startTitle: (n) => `${pages(n)} could be indexed`,
    endTitle: (n) => `${pages(n)} can be indexed`,
    changedTitle: (n) => `${pages(n)} still there, with something changed`,
    changedParts: (parts) => `Changed: ${list(parts)}.`,
    straightTitle: (n) => `${pages(n)} went straight on`,
    straightText: 'The same answer, title, description, main heading and canonical as before.',
    fields: {
      status: (n) => count(n, 'answer'),
      redirect: (n) => count(n, 'redirect'),
      index: (n) => count(n, 'reason for not being indexed', 'reasons for not being indexed'),
      canonical: (n) => count(n, 'canonical'),
      title: (n) => count(n, 'title'),
      description: (n) => count(n, 'description'),
      heading: (n) => count(n, 'main heading'),
    },
    stays: (n) => (n === 1 ? 'stays' : 'stay'),
    besideTitle: (n) => `Beside the road: ${urls(n)}`,
    besideLede: 'Redirects, images, files and pages that could not be indexed in either crawl. They changed too, but the count above is not about them.',
    besideLedeFar: 'Redirects, images, files and pages that could not be indexed, and that only one of the crawls looked at. They cannot be compared.',
    besideFar: (n) => `${n === 1 ? 'Another one was' : `${num(n)} more were`} looked at by only one of the crawls and cannot be compared.`,
    showMore: (n) => `Show ${num(n)} more`,
    listInTable: (n) => `See ${n === 1 ? 'it' : `the ${num(n)}`} in the table`,
    before: 'Before',
    now: 'Now',
    state: {
      absent: 'Not found by the crawl',
      unreached: 'Not reached by this crawl',
      unchecked: 'Not checked by this crawl',
      robots: 'Blocked by robots.txt',
      noAnswer: 'No answer',
      indexable: 'can be indexed',
      noindex: 'with a noindex',
      canonicalTo: 'canonical to',
      noCanonical: 'No canonical',
      to: 'to',
      unreadable: 'cannot be read to the end',
      refresh: 'a meta refresh sends it on',
      ownCanonical: 'This same URL',
      none: 'None',
    },
    reasons: {
      200: 'OK', 301: 'Moved Permanently', 302: 'Found', 307: 'Temporary Redirect', 308: 'Permanent Redirect', 400: 'Bad Request', 401: 'Unauthorized', 403: 'Forbidden',
      404: 'Not Found', 410: 'Gone', 429: 'Too Many Requests', 500: 'Internal Server Error', 502: 'Bad Gateway', 503: 'Service Unavailable', 504: 'Gateway Timeout',
    },
    what: { status: 'Answer', canonical: 'Canonical', title: 'Title', description: 'Description', heading: 'Main heading' },

    // ---------------------------------------------------------- problems
    problemsLede: (f) => {
      const unsure = (n) => n && `${num(n)} that cannot be compared`;
      if (f.still === f.was && f.still === f.now) return `Both crawls found the same ${count(f.was, 'problem')}.`;
      const added = [f.new && `${num(f.new)} new ${f.new === 1 ? 'one' : 'ones'}`, unsure(f.unsureNow)].filter(Boolean);
      if (!f.was) return `The first crawl found no problems. The second one found ${num(f.now)}: ${list(added)}.`;
      const parts = [
        f.solved && `${num(f.solved)} ${f.solved === 1 ? 'was' : 'were'} solved`,
        f.left && `${num(f.left)} went away with ${f.left === 1 ? 'its' : 'their'} page`,
        f.unsureWas && `${num(f.unsureWas)} cannot be compared`,
        `${f.still ? num(f.still) : 'none'} ${f.still === 1 || !f.still ? 'is' : 'are'} still there`,
      ].filter(Boolean);
      return `The first crawl found ${count(f.was, 'problem')}: ${list(parts)}. ${added.length ? `With ${list(added)}, there ${f.now === 1 ? 'is' : 'are'} ${num(f.now)} now.` : 'There are no new ones.'}`;
    },
    noProblems: 'Neither crawl found any problem.',
    fate: {
      new: { title: 'New problems', none: 'None. Nothing is wrong now that was fine before.' },
      solved: { title: 'Solved', none: 'None.' },
      left: { title: (parts) => `Went away with their page: ${parts}`, text: 'These were not solved. Their page is gone or can no longer be indexed, so the checks do not look at it any more.' },
      unsure: { title: 'Cannot be compared', text: 'Not new and not solved: the two crawls did not look at this in the same way.' },
      still: { title: (parts) => `Still there, as before: ${parts}`, text: 'Found by both crawls. The report of the second one explains each of them and lists every URL.' },
    },
    side: ['only in the first crawl', 'only in the second crawl'],
    meaning: 'What it means',
    whyItMatters: 'Why it matters',
    howToFix: 'How to fix it',
    whatItMeant: 'What it was',
    tagNew: 'new page',
    tagBack: 'can be indexed now',
    tagGone: 'page gone',
    tagLost: 'no longer indexed',
    copyUrls: (n) => `Copy ${n === 1 ? 'the URL' : `the ${num(n)} URLs`}`,
    copied: (n) => (n === 1 ? 'Copied' : `Copied ${num(n)} URLs`),
    cannotCopy: 'Copying is not available here',
    shownOf: (n, total) => `${num(n)} of ${num(total)} shown.`,

    // ---------------------------------------------------------- every change
    changesLede: (n, same) => `${urls(n)} with something different, the most serious first.${same ? ` The other ${num(same)} ${same === 1 ? 'is' : 'are'} the same as before and ${same === 1 ? 'is' : 'are'} not listed.` : ''}`,
    noChanges: (n) => `None. The ${urls(n)} of both crawls are the same.`,
    kinds: {
      all: 'All',
      lost: 'No longer indexable',
      back: 'Indexable now',
      added: 'New pages',
      changed: 'Still there, changed',
      beside: 'Other URLs',
      far: 'Cannot be compared',
    },
    change: {
      broken: 'Gives an error now',
      noindex: 'Has a noindex now',
      blocked: 'Blocked by robots.txt now',
      canonical: 'Names another page as the original',
      unreadable: 'Can no longer be read',
      refresh: 'Sends people elsewhere now',
      notapage: 'No longer a web page',
      redirect: 'Redirects now',
      gone: 'Not found any more',
      away: 'Not reached this time',
      outunknown: 'Perhaps it was already like this',
      back: 'Can be indexed now',
      added: 'New page',
      appeared: 'Not reached the first time',
      inunknown: 'Perhaps it is still as before',
      changed: 'Still there, changed',
      besideNew: 'New',
      besideGone: 'Not found any more',
      besideChanged: 'Changed',
      besideFar: 'Only one crawl looked',
    },
    columns: { url: 'URL', what: 'What happened', pair: 'Before and now', found: 'Problems' },
    sortable: 'Sortable',
    orders: { url: ['by URL, A to Z', 'by URL, Z to A'], what: ['with the most serious first', 'with the least serious first'], found: ['with the fewest new problems first', 'with the most new problems first'] },
    anyField: 'Anything',
    tableStatus: (n, total, from, to, order) => `${n === total ? urls(n) : `${num(n)} of ${urls(total)} match`}.${from ? ` Showing ${num(from)} to ${num(to)}.` : ''} Sorted ${order}.`,
    pageOf: (n, total) => `Page ${num(n)} of ${num(total)}`,
    plusNew: (n) => `${num(n)} new`,
    minusSolved: (n) => `${num(n)} solved`,
    alsoChanged: (parts) => `Also: ${list(parts)}`,
    fieldNames: { status: 'answer', redirect: 'redirect', index: 'indexing', canonical: 'canonical', title: 'title', description: 'description', heading: 'main heading' },

    // ---------------------------------------------------------- about
    twin: {
      first: 'First crawl',
      second: 'Second crawl',
      started: 'Started',
      took: 'Took',
      urls: 'URLs on the site',
      pages: 'Pages',
      indexable: 'Can be indexed',
      sitemap: 'URLs in sitemaps',
      checks: 'Checks that ran',
      end: 'Ran to the end',
      yes: 'Yes',
      cut: (limit) => (limit ? `No: limit of ${urls(limit)}` : 'No: interrupted'),
      found: 'Problems found',
      different: 'different',
    },
    aboutRead: 'How to read it',
    notes: [
      'What is compared of each URL: what the server answers, where it redirects, whether it can be indexed and why not, its canonical, title, description and main heading. Response times, sizes and the rest of the text change from one crawl to the next and are not counted.',
      'A URL is the same in both crawls when its address is exactly the same.',
      'A problem is the same when the same check finds it on the same URL or, if it is about something larger, such as a server or a group of pages, about the same thing.',
      '“Worse” means that pages can no longer be indexed or that there are new errors. “Better”, that pages can be indexed again or that errors were solved. Warnings, notices, redirects and new pages do not decide it.',
      'A page that is not found any more may still exist. This report compares two crawls; it does not ask the site again.',
    ],
    aboutAgain: 'Do it again',
    againDiff: 'The command that makes this report, from the folders of the two crawls:',
    againCrawl: 'To compare again later, repeat the second crawl with the same settings:',
    againKeep: 'With other settings, part of the comparison is lost: this report will say which.',

    // ---------------------------------------------------------- sheet
    sheet: {
      changed: 'What changed',
      nothing: 'Nothing changed on this URL',
      all: 'Everything else',
      fact: 'Fact',
      facts: { state: 'Answer', canonical: 'Canonical', title: 'Title', description: 'Description', heading: 'Main heading', sitemap: 'In the sitemap', clicks: 'Clicks from the start', linked: 'Linked from', words: 'Words', time: 'Response time' },
      yes: 'Yes',
      no: 'No',
      newP: (n) => `${count(n, 'new problem')} on this URL`,
      solvedP: (n) => `${num(n)} solved`,
      leftP: (n) => `${num(n)} went away with the page`,
      unsureP: (n) => `${num(n)} that cannot be compared`,
      stillP: (n) => `${num(n)} still there`,
      position: (n, total) => `${num(n)} of ${num(total)}`,
    },
  };
})();
