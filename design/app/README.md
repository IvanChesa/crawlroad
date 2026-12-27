# The application: `crawlroad ui`

## The idea

**The roadbook in its holder.** The two reports are a road already driven,
printed. The application is what a rally rider has on the handlebars while
driving: a black instrument that counts, and under it a paper strip that rolls,
with one box for each thing to deal with.

A rider reads one box, deals with it and rolls on to the next one. That is also
the work of an SEO audit: a list of junctions, one at a time, until the finish,
where the result is handed over.

So the application has three pieces, always the same ones:

- **The instrument**, black, on top. It says which site and which crawl this is,
  and it counts. While a crawl runs it grows, and its counter is the biggest thing on
  the screen.
- **The strip**, on the left. It is the crawl as a roadbook: the crawl itself, all its
  URLs, what changed since the last one, then a box for each problem, the most
  serious first, and the finish at the end. The road that crosses the boxes is **dashed where
  nobody has looked yet and solid where somebody has**. In the change report a dashed
  line is already road that nobody surveyed.
- **The desk**, on the right: whatever the open box holds.

It is not a sidebar with sections of a program. Every box of the strip comes from
this crawl, and a crawl with two problems has a short strip.

The first drawing had numbers on the strip, a "step 1, 2, 3" row and a dial for speed.
They went: the strip already has an order, and nobody works with the speed of a crawl.

Everything is in [`mockup.html`](mockup.html): one file, it opens from the disk, asks nothing of the network.
The striped bar on top is not part of the design. It goes to every screen and state, and turns
off the "not yet" marks, which are on whatever the program cannot do today.

## What was set aside

- **The map is the desk.** The other way of organising it: the depth map always on
  screen, and the problems as layers that light up on it. It is in the mockup as
  *The other way of organising it*. It is better at showing where a problem lives.
  It is worse at the daily work: the list of what is left is off to one side, a problem that touches one
  URL is a dot in ten thousand, and on a phone there is no room for both. The map stays, as the first box.
- **Sections in a sidebar** (Dashboard, Issues, URLs, Settings). It is what every tool has, and it
  says nothing about this crawl.
- **Tabs with a table each.** It is how desktop crawlers are organised. It suits somebody who already
  knows what to look for.
- **Figures in cards** on the first screen. The verdict is a sentence, as in the report, and the button under
  it opens the first problem.

## The screens

| In the bar | What it is for |
|---|---|
| The first time | An address, one button, and what will happen, drawn as a strip that is still dashed |
| The sites and their crawls | Every site with its last crawl, what changed in it and how much has been looked at. Unfold it for its older crawls |
| New crawl, options open | One sentence says what will be done. *Change this* opens the options |
| A crawl running | The counter, the map filling, the last answers. The URL table can be used meanwhile. Stop asks once |
| The crawl, when it ends | The verdict, the map, how the crawl was made |
| A problem | What it means, why it matters, how to fix it, its URLs. *Looked at, next one* turns its stretch of road solid. *Copy as a task* takes the explanation and the URLs to wherever the work is assigned |
| All the URLs | Search, filters, columns, sorting. Only the rows in sight are drawn |
| The sheet of a URL | Beside the desk on a wide screen, over it on a narrow one. Previous and next stay inside the list it was opened from |
| What has changed | Against any earlier crawl of the site: problems new and solved, and the road of the pages that can be indexed |
| Handing it over | The two reports in either language, the CSV files, and what is for machines |

The states: a mistake in the address, a domain that does not exist, a site that does not answer, one that blocks the
crawl, one closed by robots.txt, no problems, the limit of URLs, stopped, one running while another is looked at, the program closed,
deleting, settings. Two seconds and one hour use the same screen: a short crawl is over before
anybody reads the counter, and a long one leaves its counter in the band on every other screen.

**Stopping.** The checks run on what there is and the crawl is kept, marked *stopped*. The five
checks that need the whole site do not run. It cannot go on later from there: it says so before stopping.

**One crawl at a time.** A second one waits for the first. Two at once would mix their speed, and the user would not know
which site is being asked for what.

## Which options are in sight

| Where | What |
|---|---|
| In sight | The address, the button, and one sentence with what will be done |
| One step away | Whole site, sitemap or list. URL limit, depth, only or without addresses that contain a text, subdomains. Normal, gentle or your own speed. CSS, scripts and fonts. Links to other sites. robots.txt. User, password and headers, which are never saved |
| Only in `crawlroad.toml` | Limits of the checks, checks turned off, extraction, exact patterns, user agent |

The step away also shows the same crawl as a command, for whoever wants to repeat it in a terminal.

## The words

A *problem* is always a problem (never also a finding or an issue), and a *crawl* is always a crawl. The rules, their explanations and the
verdicts are the ones of the report, in both languages. Spanish runs up to a third longer, and was tried at every width.

| English | Spanish |
|---|---|
| Which site? / Crawl it | ¿Qué sitio? / Rastrear |
| Change this / Fold the options | Cambiar esto / Plegar las opciones |
| URLs answered / at least 60 to go | URL respondidas / quedan al menos 60 |
| Stop / Keep crawling / Stop and keep it | Parar / Seguir rastreando / Parar y guardarlo |
| Start with the first problem | Empezar por el primer problema |
| What it is and how to fix it | Qué es y cómo se arregla |
| Copy as a task | Copiar como tarea |
| Looked at, next one | Visto, siguiente |
| What has changed / Hand it over | Qué ha cambiado / Entregarlo |
| Crawl again / Crawl it whole | Rastrear otra vez / Rastrearlo entero |
| It stopped at its limit of 130 URLs. The site has more, and nobody has looked at them. | Paró en su límite de 130 URL. El sitio tiene más, y nadie las ha mirado. |
| Crawlroad is closed. What is on this page can still be read. | Crawlroad está cerrado. Lo que hay en esta página se puede seguir leyendo. |

## What each screen needs from the local server

| Screen | Needs |
|---|---|
| Sites | The list of crawls with their totals, from a small index, not by opening every `crawl.json`. Rename the note, delete, how much disk each one takes |
| New crawl | Start one with these options, or say why not. The defaults, and what `crawlroad.toml` changes |
| Running | A stream of answers: URL, status, time, depth, who linked to it. Asked, waiting, phase, seconds. Stop |
| The crawl, problems, sheet | The crawl as the report embeds it: pages, problems, rules in a language |
| All the URLs | The same data, filtered and sorted in the browser: 10,000 rows do not need the server |
| What has changed | The comparison of two saved crawls, as the change report embeds it |
| Hand it over | Write a report or a CSV from a saved crawl, in a language, and send it to the browser |
| Every screen | A heartbeat, to know that the program was closed. The page is only served to this computer, and other pages in the browser must not be able to call it |

In Angular each box of the strip would be a route, so the back button and a bookmark work.

## What does not exist today

Marked *not yet* in the mockup:

- What has been looked at, and the notes on a crawl.
- The phase of a crawl, while it runs.
- A folder with every crawl, changing it, and adding a crawl made on the command line.
- Stopping without keeping, and not keeping a failed attempt.
- *Stop checking it here*, and opening `crawlroad.toml` from the application.
- Saving the filtered table as CSV, and a sitemap from a crawl that is already saved.

And under them, without a mark because nothing is seen:

- The server itself, the live stream, the index of crawls, and making the reports and CSV files from a saved `crawl.json`.
- A crawl is written only when it ends. If the program is closed in the middle, it is lost. The mockup says so instead of promising to go on.
- `crawl.json` can be big: the README of the project measures 300 MB for 10,000 pages with 100 links each, and 8 MB compressed. It should be compressed before keeping many.

## What Iván has to decide

1. **The idea.** The strip with one box per problem, or the map as the desk. *Recommended: the strip.*
2. **Where the crawls are.** *Recommended:* `C:\Users\<you>\Crawlroad\<site>\<date and time>\`, a folder that can be seen and copied, and not
   Documents, which OneDrive often uploads. Named by site and date, with a note if wanted. Nothing is deleted on its own: deleting asks, says how much it
   takes, and sends it to the Recycle Bin.
3. **The options in sight.** *Recommended:* only the address and the sentence.
4. **Looked at.** It needs the program to remember something about each crawl, and the dashed road depends on it. *Recommended: yes*, in a small file beside the
   crawl.
5. **The name of the agency on the report.** Not drawn. For somebody who sends reports to clients it may matter more than anything here. *Recommended: decide it now and do it in a block of its
   own*, because it changes the report and not the application.

## The data

Real crawls, made with the program of this branch by [`tools/crawl.mjs`](tools/crawl.mjs): https://ivanchesa.com (57 URLs) and the test shop of the change report
(175, 133 and 182 URLs). The sites that do not let it in are local servers that behave that way, and a domain that does not exist.

The mockup simulates three things, and two of them say so on screen:

- The live crawl replays a real one. The order, the answers and their times are the real ones; when each arrives is worked out from its response time, five at a time, stretched to what the crawl really took.
- The crawl of 10,000 URLs and 24 of the 26 sites of the agency are made up, and marked.
- A stopped crawl is the first answers of a whole one, so its problems are close to what the program would say, not the same.

## Checks

Chrome without a window, from the scripts in [`tools/`](tools/):

- `check.mjs`: 28 scenes in seven set-ups (1440, 1024 and 375 px, light and dark, both languages, and 320×256, which is 1280×1024 at 400 %), 236 screens.
  Text contrast below AA, controls without a name, things that do not fit, targets under 24 px (44 with fingers), console errors, requests to the network: none left.
  Whether the focus is seen, on the first 14 stops of the Tab key of each scene, in two of the set-ups.
- `flows.mjs`: with the keyboard only, from the address to a problem and its sheet, stopping, the map and the table. With clicks, deleting and the program closed. Reduced motion.
- The table with 10,000 rows, on Iván's computer, three times: 15 ms or less in the middle and 29 at most for each key of the search, 30 at most to sort.
  From end to end in 180 frames, none, one and two were late (over 34 ms). With `cargo test` compiling at the same time, six.
- The colours of the marks, with the validator of the data visualisation skill, in both modes. Amber on white does not reach 3:1 alone, so it has a dark edge; every mark also has its own shape.
- Forced colours, by eye, in three screens.
- As a private artifact, in Chrome: it loads, a crawl runs, the large table opens from its address.

Not checked: a real screen reader, a real phone, Firefox and Safari. No one who does SEO audits has used it yet.

Skills used: frontend-design, ux-copy, accessibility-review, dataviz and modern-web-guidance.

## The files

`src/` is what is written by hand; `node design/app/tools/build.mjs` puts it together in `mockup.html` with the data, the typefaces and the texts of the report.
`node design/app/tools/shoot.mjs` takes the [screenshots](screenshots/) again. Scenes have an address: `mockup.html#running`, or `mockup.html#scene=running&lang=es&theme=dark` from the disk.
