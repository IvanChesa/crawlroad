// Every word of the application in English. src/app/words/es.ts has the same ones in Spanish, and
// does not compile if one is missing. What the reports also say comes from the words of the report,
// and the reasons why something cannot be done come from the program.
//
// `backticks` are for code, where the text is shown with appRich.
const num = (n: number): string => n.toLocaleString('en-GB');
const count = (n: number, one: string, many = `${one}s`): string =>
  `${num(n)} ${n === 1 ? one : many}`;
const urls = (n: number): string => count(n, 'URL');

export const en = {
  somethingWrong: 'Something has gone wrong in this page. Reload it.',
  skipToBox: 'Skip to the open box',
  close: 'Close',

  top: {
    sites: 'Sites',
    settings: 'Settings',
    crawlAgain: 'Crawl again',
    pickCrawl: 'Crawl',
    crawlingNow: 'Crawling now',
    notKept: 'Not kept',
    crawlName: (date: string, n: number, cut: 'limit' | 'stopped' | '', note: string) =>
      `${date}, ${urls(n)}${cut ? ` (${cut})` : ''}${note ? `, ${note}` : ''}`,
    closedTitle: 'Crawlroad is closed.',
    closedText:
      'What is on this page can still be read. Open Crawlroad again to go on: this page will notice.',
    closedLost: 'The crawl that was running was lost: it is only written when it ends.',
    lostTitle: 'Crawlroad does not answer.',
    lostText:
      'It may have been closed. What is on this page can still be read, and it keeps trying.',
    outTitle: 'This page is not connected.',
    outText:
      'It is open again, but this page belongs to the one that was closed. Go to the page that it opened, or run `crawlroad ui` again.',
    connect: 'Try to connect',
    connected: 'Connected again.',
    closedFirst: 'Crawlroad is closed: open it again to do this.',
  },

  door: {
    entering: 'Connecting with Crawlroad',
    title: 'This page is not connected to Crawlroad',
    nobody: 'Crawlroad does not answer. It is probably closed.',
    how: 'How to open it',
    steps: [
      'If Crawlroad is closed, open it: in a terminal, `crawlroad ui`.',
      'If it is open, run `crawlroad ui` again: it opens another page of the same program.',
    ],
    safe: 'Your crawls are in their folder, whatever happens to this page.',
    tryAgain: 'Try again',
  },

  home: {
    title: 'Which site?',
    address: 'Address of the site',
    crawl: 'Crawl it',
    change: 'Change this',
    fold: 'Fold the options',
    starting: 'Starting…',
    waits: (site: string) => `It will start when ${site} ends, if this page stays open.`,
    wrongScheme: (scheme: string) =>
      `Crawlroad reads web sites. The address has to start with https:// or http://, not with ${scheme}//.`,
    notAnAddress: (text: string) =>
      `“${text}” is not the address of a site. It should look like example.com or https://example.com/shop/.`,
    wrongLine: (n: number) => `Line ${n}: `,
    between: (least: number, most: number) => ` It goes from ${num(least)} to ${num(most)}.`,
    ahead: 'What will happen',
    aheadSteps: (checks: number) => [
      {
        title: 'It asks for the pages, one by one',
        text: 'It reads robots.txt and the sitemap, and then follows every link. You watch it happen, and you can stop it.',
      },
      {
        title: `It runs ${checks} checks`,
        text: 'Broken links, titles, redirects, what search engines can index. Each problem says what it means, why it matters and how to fix it.',
      },
      {
        title: 'Next time, it says what changed',
        text: 'Crawl the site again after the fixes: what was solved and what is new.',
      },
      {
        title: 'You hand over a report',
        text: 'One file that opens anywhere, in English or in Spanish, and the data for a spreadsheet.',
      },
    ],
    stays: (folder: string) =>
      `Everything stays on this computer, in \`${folder}\`. Crawlroad has no accounts and sends nothing to anybody: it only talks to the site that you crawl.`,
    repeat: {
      list: 'That crawl was of a list of addresses, and the list is not kept. Write it again to repeat it.',
      password: 'That crawl used a user or a password, and they are never kept. Write them again.',
      headers: (names: string) =>
        `That crawl sent these headers, and their values are never kept: ${names}. Write them again.`,
      config:
        'That crawl used a `crawlroad.toml` that is not in the folder of this site. Without it the checks will not be the same.',
    },
  },

  options: {
    summary: {
      what: {
        site: 'The whole site',
        list: 'Only the addresses of a list',
        sitemap: 'Only the addresses of the sitemap',
      },
      upTo: (n: number) => `up to ${urls(n)}`,
      atOnce: (n: number) => `${count(n, 'request')} at once`,
      gentle: 'one request every half second',
      own: (n: number, ms: number) => `${num(n)} at once, ${num(ms)} ms apart`,
      only: (text: string) => `only what contains “${text}”`,
      skip: (text: string) => `leaving out “${text}”`,
      patterns: 'with the exact patterns of that crawl',
      subdomains: 'with its subdomains',
      depth: (n: number) => `down to ${count(n, 'click')}`,
      robots: 'Obeys robots.txt.',
      noRobots: 'Ignores robots.txt.',
      also: (what: string) => ` Also checks ${what}.`,
      resources: 'CSS, scripts and fonts',
      external: 'links to other sites',
      and: ' and ',
    },
    what: 'What to crawl',
    site: 'The whole site',
    siteText: 'From this address, following every link.',
    sitemap: 'Only the sitemap',
    sitemapText: 'What the site says it has, without following links.',
    list: 'A list of addresses',
    listText: 'Paste them, one per line.',
    listLabel: 'Addresses, one per line',
    notWhole: 'The checks that need the whole site do not run.',
    howFar: 'How far',
    maxUrls: 'Stop at this many URLs',
    depth: 'Clicks from the start',
    noLimit: 'no limit',
    only: 'Only addresses that contain',
    skip: 'Leave out addresses that contain',
    patterns: 'Exact patterns of that crawl',
    patternsText: (include: string, exclude: string) =>
      [include && `Only: ${include}`, exclude && `Left out: ${exclude}`].filter(Boolean).join('. '),
    forgetPatterns: 'Do not use them',
    subdomains: 'Include subdomains',
    howFast: 'How fast',
    normal: 'Normal',
    normalText: (n: number) => `${count(n, 'request')} at once.`,
    gentle: 'Gentle',
    gentleText: 'One every half second, for a small server.',
    own: 'Your own',
    atOnce: 'At once',
    pause: 'Pause, in ms',
    timeout: 'Wait for each answer, in seconds',
    whatElse: 'What else to check',
    resources: 'CSS, scripts and fonts',
    resourcesText: 'That they answer, and how they are cached.',
    external: 'Links to other sites',
    externalText: 'One request to each, to see that it answers.',
    robots: 'Obey robots.txt',
    robotsText: 'Turn it off only on your own site.',
    userAgent: 'How it says who it is',
    userAgentText: 'Empty, it says that it is Crawlroad. Some servers only let known names in.',
    private: 'A site that is not public',
    user: 'User name',
    password: 'Password',
    headers: 'Headers, one per line',
    secret:
      'Sent only to this site and never written to the disk: the next crawl asks for them again.',
    file: 'For this site, in a file',
    fileText:
      'Limits of the checks, checks turned off and fields to extract are in a file called `crawlroad.toml`. Every crawl of the site uses it, if it is in this folder:',
    fileRead: 'This site has one, and it will be used.',
    command: 'The same on the command line:',
    commandFile: 'With these settings in `crawlroad.toml`:',
  },

  live: {
    answered: (n: number): string => (n === 1 ? 'URL answered' : 'URLs answered'),
    phase: {
      start: 'Reading robots.txt and the sitemap',
      pages: 'Following the links',
      named: 'Asking for the addresses',
      unlinked: 'Asking for what is only in the sitemap',
      resources: 'Asking for the CSS, the scripts and the fonts',
      checks: 'Running the checks, and keeping the crawl',
      end: 'Finished',
      stopping: 'Stopping',
    },
    atLeast: (n: number) => `at least ${num(n)} to go`,
    nothingLeft: 'nothing left that it knows of',
    soFar: (n: number, left: number) => `${urls(n)} so far, at least ${num(left)} to go.`,
    stop: 'Stop',
    title: (site: string) => `Crawling ${site}`,
    crawling: (site: string) => `Crawling ${site}.`,
    wait: (seconds: number) =>
      `If the server does not answer in ${count(seconds, 'second')}, Crawlroad stops waiting.`,
    mapText: 'One mark is one URL, in the row of the clicks it takes to reach it.',
    mapTextNamed: 'One mark is one URL, in the order in which they answer.',
    lastAnswers: 'Last answers',
    running: 'running',
    soFarOnly: 'the ones so far',
    asItArrives: 'As it arrives',
    whenItEnds: 'When it ends',
    checks: 'checks',
    checksText:
      'They need to see how the pages are linked, so they wait until the crawl ends. The problems will be here.',
    handOver: 'when it ends',
    watch: (site: string) => `Watch the crawl of ${site}`,
    chip: 'crawling',
    oneWaiting: ', one waiting',
    finished: 'finished',
    failed: 'could not be crawled',
    stillRunning:
      'The crawl is still running: the problems of this URL and the links that lead to it come when it ends.',
    done: (errors: string, warnings: string, notices: string) =>
      `Crawl finished: ${errors}, ${warnings}, ${notices}.`,
    thrownAway: 'Crawl stopped. Nothing was kept.',
    lost: 'Crawlroad was closed in the middle of a crawl, and that crawl was lost: it is only written when it ends.',
    waitingFor: (site: string) => `Waiting for its turn: ${site}.`,
    doNotWait: 'Do not crawl it',
    watchIt: 'Watch it',
    now: 'Crawling now',
  },

  stop: {
    title: 'Stop the crawl?',
    text: 'Crawlroad runs the checks on what it has asked for so far, and keeps the crawl.',
    more: 'It cannot go on later from where it stopped. The checks that need the whole site, such as pages that nobody links to, do not run.',
    goOn: 'Keep crawling',
    keep: 'Stop and keep it',
    throwAway: 'Stop and throw it away',
  },

  shut: {
    strip: 'it did not start',
    nothing: 'There is nothing here because no page was read.',
    whatToTry: 'What to try',
    again: 'Try again',
    change: 'Change the address or the options',
    exact: 'The exact error',
    notKept: 'This attempt is not kept with the crawls.',
    failed: (site: string) => `The crawl of ${site} could not be finished`,
    failedNotKept: 'Nothing of it was kept.',
    openInBrowser:
      'Open the address in the browser: if it does not open there either, the site is down.',
    no_such_domain: {
      title: (site: string) => `There is no site at ${site}`,
      text: 'The name does not lead to any server.',
      todo: [
        'Look at how the address is written.',
        'If the domain is new, it can take a few hours to work everywhere.',
        'Check that this computer is connected to the internet.',
      ],
    },
    refused: {
      title: (site: string) => `${site} does not answer`,
      text: 'There is a computer at that address, but no web server takes the call.',
      todo: ['If it is a test site on your computer, start it, and check the number of the port.'],
    },
    timed_out: {
      title: (site: string) => `${site} takes too long to answer`,
      text: (seconds: number) =>
        `Crawlroad waited for ${count(seconds, 'second')} and nothing came.`,
      todo: [
        'Try again in a few minutes: the server may be busy.',
        'If the site is slow, give it more time in the options, under “How fast”.',
        'Some protections leave robots without an answer. Whoever runs the server can let Crawlroad in.',
      ],
    },
    cut: {
      title: (site: string) => `${site} cut the answer in the middle`,
      text: 'The first page started to come and did not get to the end.',
      todo: ['Try again: it may have been a moment of the connection.'],
    },
    no_answer: {
      title: (site: string) => `${site} does not answer`,
      text: 'The connection failed before the first page came.',
      todo: ['Check that this computer is connected to the internet.'],
    },
    certificate: {
      title: (site: string) => `The certificate of ${site} is not valid`,
      text: 'It is expired, or of another site, or nobody trusts it. Browsers stop their visitors too, and that is the first thing to fix.',
      todo: [
        'Open the address in the browser: the padlock says what is wrong with the certificate.',
        'If it is a test site, try with http:// at the start of the address.',
      ],
    },
    status: {
      title: (site: string) => `${site} does not let Crawlroad in`,
      text: (status: string) =>
        `It answers ${status} to the first page. Many sites do that with every robot that they do not know.`,
      todo: [
        'Ask whoever runs the server or its protection (Cloudflare, for example) to let this name in:',
        'If the site asks for a password, write it in the options.',
      ],
      note: 'Crawlroad always says who it is and does not look for ways around a block.',
    },
    error: {
      title: (site: string) => `The first page of ${site} does not work`,
      text: (status: string) => `It answers ${status}, and without it there is nothing to follow.`,
      todo: [
        'Look at how the address is written.',
        'If the site is down, try again when it works.',
      ],
    },
    robots: {
      title: (site: string) => `${site} asks robots not to crawl it`,
      text: 'Its robots.txt forbids this page, and Crawlroad obeys it. If this is the real site, search engines cannot read it either, and that is the first thing to fix.',
      todo: [
        'If the line is there by mistake, take it out of robots.txt: `Disallow: /`',
        'If it is your site and it is closed on purpose, a test copy for example, turn off “Obey robots.txt” in the options.',
      ],
    },
    elsewhere: {
      title: (site: string) => `${site} sends to another site`,
      text: (to: string) => `The first page redirects to ${to}, and a crawl is of one site.`,
      todo: ['If that is the site that you want, crawl it instead.'],
      crawl: (site: string) => `Crawl ${site}`,
    },
    not_a_page: {
      title: 'There is no web page at this address',
      text: 'It answers, but with a file or with something that is not HTML, and there are no links to follow.',
      todo: ['Start from the first page of the site.'],
    },
  },

  strip: {
    label: 'The crawl, box by box',
    crawl: 'The crawl',
    map: 'depth map',
    namedMap: 'map of the URLs',
    onUrls: (n: number, pages: number) => (pages ? `${num(n)} on ${urls(pages)}` : num(n)),
    lookedAt: 'looked at',
    none: 'No problems on this road.',
    otherChecks: 'The other checks',
    quiet: 'Found nothing',
    notRun: 'Did not run',
    notRunText: 'they need the whole site',
    notRunOther: 'nothing here for them to look at',
    back: 'The strip',
    boxOf: (n: number, total: number) => `Box ${num(n)} of ${num(total)}`,
  },

  crawl: {
    reading: 'Reading the crawl',
    gone: 'This crawl is not here',
    cannotRead: 'This crawl cannot be read',
    toSites: 'Go to the sites',
    limitTitle: (n: number) => `It stopped at its limit of ${urls(n)}.`,
    limitText: 'The site has more, and nobody has looked at them.',
    higherLimit: 'Crawl again with a higher limit',
    stoppedTitle: (n: number) => `You stopped it at ${urls(n)}.`,
    stoppedText: 'What is here is right, but it is not the whole site.',
    crawlWhole: 'Crawl it whole',
    clean:
      'The checks found nothing. What is left is to hand over the report, or to crawl it again after the next change.',
    seeChecks: (n: number) => `See the ${num(n)} checks`,
    first: 'Start with the first problem',
    next: 'Go on with the next problem',
    answers: 'Answers',
    problems: 'Problems',
    made: 'How this crawl was made',
  },

  problem: {
    on: (n: number) => (n ? `On ${urls(n)}.` : 'On the site as a whole.'),
    explain: 'What it is and how to fix it',
    copyTask: 'Copy as a task',
    taskCopied: 'Copied: what it is, how to fix it and the URLs.',
    onMap: 'See on the map',
    previousBox: 'Previous box',
    nextBox: 'Next box',
    looked: 'Looked at, next one',
    lookAgain: 'Look at it again later',
    left: (n: number) => (n ? `${num(n)} to go.` : 'That was the last one.'),
    leftAgain: 'Left to look at again.',
    gone: 'This crawl does not have this problem',
    quietText: 'They ran on every URL of this crawl and everything was in order.',
    notRunTitle: (n: number) => `${count(n, 'check')} did not run`,
    notRunCut:
      'They can only be right with the whole site in front of them, and this crawl was cut short.',
    notRunNamed:
      'They can only be right with the whole site in front of them, and this crawl only asked for some addresses.',
    notRunOther:
      'What they look at was not in this crawl, such as a sitemap, or it was not asked for, such as the links to other sites.',
    notRunOff: 'Some of them are turned off in the `crawlroad.toml` of this site.',
  },

  sites: {
    title: 'Your sites',
    sites: (n: number) => count(n, 'site'),
    crawls: (n: number) => count(n, 'crawl'),
    cutShort: ', cut short',
    lookedAt: (n: number, total: number) => `${num(n)} of ${count(total, 'problem')} looked at`,
    crawlAgain: (site: string) => `Crawl ${site} again`,
  },

  settings: {
    title: 'Settings',
    language: 'Language',
    languageText: 'Of the application. Each report asks for its own.',
    appearance: 'Appearance',
    likeComputer: 'Like the computer',
    light: 'Light',
    dark: 'Dark',
    done: 'Done',
  },
};
