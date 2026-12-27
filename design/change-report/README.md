# The change report: design mockup

Block 4.3 of [the plan](../../docs/PLAN.md). `mockup.html` is a proposal for
the report that `crawlroad diff previous current` will write in block 4.2. It
answers one question: what has changed? It is waiting for Iván's approval.

Open `mockup.html` in a browser. It is a single file, it loads nothing from
the network and it works from `file://`.

![The top of the change report, light scheme: the site, the verdict "Worse in some things, better in others", the count of new, solved and remaining problems, three things to look at first, and the start of the road, with pages leaving it](screenshots/desktop-light.png)

| Two crawls that cannot be fully compared, dark scheme | Nothing has changed |
|---|---|
| ![A dashed box in the masthead says how the two crawls differ and what is not counted because of it](screenshots/desktop-dark-not-comparable.png) | ![A road of three boxes: 27 pages, 27 went straight on, 27 pages](screenshots/desktop-light-nothing-changed.png) |

| New problems, one of them open | Thousands of changes (synthetic data) |
|---|---|
| ![New problems by check, errors first, with their first URLs; one is open with its explanation and its four URLs](screenshots/desktop-light-problems.png) | ![341 new pages join the road and 2,914 stay with something changed, four of each shown](screenshots/desktop-dark-synthetic.png) |

<p>
  <img src="screenshots/phone-light.png" width="280" alt="The road on a phone, light scheme: the count over the drawing, the words beside them">
  <img src="screenshots/phone-dark-sheet.png" width="280" alt="The sheet of one URL on a phone, dark scheme: its title and main heading before and now, then everything else">
</p>

## What is in this folder

| Path | What it is |
|---|---|
| `mockup.html` | The mockup. The report and the aids for reviewing it are kept apart inside it (see [For block 4.2](#for-block-42)). |
| `data/*.crawl.json` | The crawls that are compared, as Crawlroad wrote them but without `edges`, which this report does not use. |
| `data/*.meta.json` | What goes with each one and `crawl.json` does not carry: the checks that ran, with their texts, and how many pages link to each URL. |
| `tools/test-site.mjs` | The test shop in two versions, `before` and `after`. It listens on this computer only. `--list` prints the changes that are planted. |
| `tools/crawl.mjs` | Makes the crawls and leaves them in `data/`. |
| `tools/compare.mjs` | Compares two crawls. It is the reference for block 4.2: what counts as new, solved, gone or not comparable is decided here. |
| `tools/build.mjs` | Writes the fonts, the CSS of the crawl report and the comparisons into `mockup.html`. |
| `screenshots/` | The images on this page. |

The tools are plain Node scripts with no dependencies (run here with Node 24).

## Looking at it

The striped bar at the top is not part of the report. It switches the data and
the colour scheme. The address can ask for the same, in the query string or in
the hash (`mockup.html#data=partial&theme=dark`):

| Parameter | Values | Effect |
|---|---|---|
| `data` | `shop` (default), `same`, `release`, `partial`, `synthetic` | Which comparison is drawn |
| `theme` | `light`, `dark` | Forces a colour scheme. Without it the report follows the system |
| `open` | ids separated by commas: `new-` and a rule code, `left`, `still` | Opens what is folded |
| `sheet` | a path, such as `/bikes/` | Opens the sheet of that URL |
| `at` | an element id, such as `leg-noindex` or `problems` | Scrolls there |

In an artifact on claude.ai only a plain name in the hash arrives (`#partial`).

## The five comparisons

| Key | What it is | What it shows |
|---|---|---|
| `shop` | Two real crawls of the test shop, before and after the planted changes. 179 and 186 URLs, 4 of each on another host | The usual case with some of everything: 95 pages could be indexed and 93 can now |
| `same` | Two real crawls of https://ivanchesa.com on 27 December 2026 | Nothing has changed. The commonest result |
| `release` | Two real crawls of https://ivanchesa.com, on 23 and 27 December 2026. In between the site was published again and Crawlroad went from 38 checks to 68 | One description changed on the site; the rest is a different way of looking |
| `partial` | Two real crawls of the test shop: the first with Crawlroad 0.1.0, the second with today's `main`, `--max-pages 130` and `title_max = 70` | Two crawls that cannot be fully compared |
| `synthetic` | **Not a crawl.** Made up in the browser by a seeded generator: about 10,000 URLs and 4,213 changes | How the report holds thousands of changes |

The synthetic one says what it is in the switch and in a notice under the
masthead. Its site (`shop.example`), dates and commands are made up.

### Producing the data again

```sh
cargo build --release
node design/change-report/tools/crawl.mjs shop
node design/change-report/tools/crawl.mjs ivanchesa
node design/change-report/tools/crawl.mjs partial <path to a crawlroad 0.1.0 program>
node design/change-report/tools/build.mjs
```

The 0.1.0 program was built from the tag `v0.1.0`. The first crawl of `release`
is the one in `design/report/data/ivanchesa.com/`.

## The design

### The idea: every change is a junction

The crawl report is a rally roadbook: a journey written down so that somebody
else can drive it. The change report drives the same road a second time. In a
roadbook each box is a junction, a place where you can leave the road or join
it, and that is what a change between two crawls is for a page.

So the centre of the report is a road read downwards. It starts with the pages
that search engines could index in the first crawl. Each box is an exit (pages
that now give an error, have a noindex, are blocked, name another page as the
original, redirect or are not found any more) or a road that joins (pages that can be indexed
now, new pages). It ends with the pages that can be indexed today. On the left,
where a roadbook has the partial and the total distance, each box has how many
pages and how many are left. The sum can be checked by hand: 95 − 2 − 4 − 1 − 1
− 2 − 2 + 2 + 8 = 93.

- **What matters most is what is drawn.** A page that can no longer be indexed
  is an exit. A title with two words changed is a note at the side of a road
  that goes on.
- **A dashed line is road nobody surveyed.** Everything the two crawls cannot
  say is dashed: the branch of the pages one of them did not reach, the box in
  the masthead, the group of problems that cannot be compared.
- **A road with nothing on it is a result.** With no changes it is three boxes:
  27 pages, 27 went straight on, 27 pages.
- **No score and no percentages.** The verdict follows a rule that the report
  itself explains.

Only one direction is presented. The alternative considered was two columns,
before and now, like a ledger. It was set aside because it gives a changed
title the same weight as a lost page.

### The report, section by section

1. **Masthead.** The site, the two dates, a verdict in one sentence and the
   facts behind it. The table counts new, solved and remaining problems by
   severity, and each number is a link. "Look first at" has up to three links.
   If the crawls differ in the way of looking, a dashed box says how and what is
   not counted because of it.
2. **Pages that can be indexed.** The road. Each box says what happened, what to
   do and the first four URLs, with only what the box does not say by itself: what
   they answer now, what kept them out before, or their title. The box of the
   pages that stay shows the old and the new text of what changed, with the
   words that went struck through and the ones that came underlined. Under it,
   "Beside the road": what changed on URLs that are not part of the count.
3. **Problems.** An account that adds up: the ones there were, less the solved,
   less the ones that went away with their page, plus the new ones. New ones first, by
   check, with their explanation. Then solved, then the ones that cannot be
   compared, by reason. What went away with its page and what is still there are
   folded with their count in sight.
4. **Every change.** A table with search, a filter by what changed and one by
   what happened. 50 rows a page, 20 on a phone. The most serious first.
5. **About this comparison.** The two crawls side by side, with a "different"
   tag on what changes the way of looking; how to read the report; the commands
   to repeat it.
6. **The sheet of one URL.** Before and now, first what changed, then its
   problems with how to fix the new ones, then everything else.

### What the words mean

| Word | Meaning |
|---|---|
| New problem | The same check did not find it on the same URL before, and it could have |
| Solved | It was there, it is not, and the page is still there to prove it |
| Went away with its page | It is not there because the page is gone or can no longer be indexed. **Not solved** |
| Cannot be compared | Only one crawl looked: a check that did not run in the other, another limit, a URL that was not reached, or a check that needs the whole site when one crawl was cut |
| Not found any more | The second crawl finished and did not find it. It may still answer |
| Not reached | The crawl did not get that far. Neither gone nor new |

The verdict looks at two things only: pages lost or recovered for search
engines, and errors new or solved. Redirects, new pages, warnings and notices
are told, but do not make the site better or worse. Whenever the crawls differ,
the sentence ends with "in what both crawls looked at".

"Look first at" takes, in this order: pages lost while still linked, new errors
on URLs that those do not already cover, pages not found any more, new warnings.

### Marks, colour and type

The marks, the colours and the typeface are those of
[the crawl report](../report/README.md#marks), with the same meaning and no new
colour. Its stylesheet goes into the mockup word for word and
`#change-css` only adds to it. One token is new:

| Token | Light | Dark | Used for |
|---|---|---|---|
| `--road` | `#161b1e` | `#aab4b2` | The road and its junctions. It is ink, not data |

Every colour goes with a shape and with words. The validator of the `dataviz`
skill, all pairs: light, no failures and one warning (amber on the three
grounds, 1.69 to 2.05 : 1, answered by its dark outline, its shape and its
word); dark, everything passes.

### Motion

One moment: when the report opens, the road is drawn from the first crawl to
the second, 0.11 seconds a box. With reduced motion there is none.

### Paper

New and solved problems print open and the rest keeps its titles. The road
prints up to 24 URLs a box. The table is not printed, and the page says so. The
colours are always the light ones. In A4: `same` 3 pages, `partial` 18, `shop`
20, `synthetic` 33.

### The main phrases in Spanish

All the words are in one object, `TEXT`, in `#change-text`. For `--lang es`:

| English | Spanish |
|---|---|
| Nothing has changed. | No ha cambiado nada. |
| Worse than before. | Peor que antes. |
| Better than before. | Mejor que antes. |
| Worse in some things, better in others. | Peor en unas cosas y mejor en otras. |
| Something has changed, but nothing broke. | Algo ha cambiado, pero no se ha roto nada. |
| …, in what both crawls looked at. | …, en lo que miraron los dos rastreos. |
| Look first at | Mira primero |
| New / Solved / Still there | Nuevos / Resueltos / Siguen ahí |
| The two crawls did not look at the site in the same way | Los dos rastreos no miraron la web de la misma manera |
| 30 checks ran only in the second crawl. What they found (42) is not counted as new: it may have been there for a long time. | 30 comprobaciones solo se hicieron en el segundo rastreo. Lo que encontraron (42) no cuenta como nuevo: puede llevar ahí mucho tiempo. |
| Pages that can be indexed | Páginas que se pueden indexar |
| 2 pages now give an error | 2 páginas dan error ahora |
| 4 pages now have a noindex | 4 páginas tienen ahora un noindex |
| 1 page is now blocked by robots.txt | robots.txt bloquea ahora 1 página |
| 1 page now names another page as the original | 1 página señala ahora otra como la original |
| 2 pages now redirect | 2 páginas redirigen ahora |
| 2 pages are not found any more | 2 páginas ya no se encuentran |
| 30 pages were not reached this time | Esta vez no se llegó a 30 páginas |
| 2 pages can be indexed now | 2 páginas ya se pueden indexar |
| 8 pages are new | 8 páginas son nuevas |
| 14 pages still there, with something changed | 14 páginas siguen ahí, con algo cambiado |
| 69 pages went straight on | 69 páginas siguieron recto |
| Went away with their page | Desaparecieron con su página |
| Cannot be compared | No se puede comparar |
| Before / Now | Antes / Ahora |

## Checks

Done with Chrome without a window, waiting at least two seconds before each
screenshot, and looked at in light, dark and phone.

| What | Result |
|---|---|
| Text contrast, all five comparisons, everything open, and the sheet | Lowest 4.60 : 1 in light and 6.05 : 1 in dark (4.5 needed) |
| Width 320, 375, 700, 900 and 1280 px | Nothing overflows |
| Touch targets with a touch screen | None under 44 px high |
| Keyboard | Skip link, links, folds, table and sheet work; 117 controls take the focus. The sheet keeps the focus, closes with Escape and gives it back |
| "Show more", "See them in the table", "Clear the filters" | The focus goes to the first new URL, the filter that was set and the search |
| Heading levels, repeated ids, controls without a name | None wrong |
| Reduced motion | No animation runs |
| Forced colours | The road and the marks stay visible |
| `file://` | Works, with its fonts and with no request to the network |
| The sums | In the five comparisons the road and the account of problems add up to the figures of the two crawls |
| 4,213 changes | Drawn in 102 ms, filtered in 18 ms, on this computer |

What the review found, now corrected:

| Issue | WCAG | Severity |
|---|---|---|
| The numbers of the masthead were links that only said "9" | 2.4.4 Link purpose | Major |
| "Main heading" was cut in the middle of a word in its narrow column | 1.4.10 Reflow | Minor |
| Every exit repeated "Before: 200 OK, can be indexed" | (reading) | Minor |

Not checked: a screen reader, Firefox, Safari, a real phone and a real printer.

## For block 4.2

Inside `mockup.html`, what goes to the program and what does not:

| Block | What it is |
|---|---|
| `#report-fonts`, `#report-css` | The ones the program already has. Do not copy them |
| `#change-css` | What the change report adds |
| `#change-text` | Every word, in one object |
| `#change-js` | The report. Draws one object, described in `tools/compare.mjs` |
| `#mockup-css`, `#mockup-js`, the `<aside class="review">`, `#m-flag`, `data-*` | Only for reviewing. They do not go to the program |

`#change-js` repeats some helpers of `src/report/assets/report.js` (escaping,
marks, dates, the sheet). In the program they should be shared.

### What each part needs from the data

| Part | Needs |
|---|---|
| Dates, commands and settings | `started`, `duration`, `command`, `settings`, `truncated`, `interrupted` of each crawl |
| The road, the table and the sheet | For each URL: status, redirect target, indexability and its reason, canonical, title, description, main heading |
| "Not found any more" and "not reached" | `truncated` and `interrupted`, and the settings that decide which URLs are asked for |
| New and solved problems | The findings (rule, URL, detail), **which checks ran** and **with which limits** |
| "Linked from" in the sheet | How many pages link to each URL |

### What `crawl.json` does not carry

To be decided in blocks 4.1 and 4.2; nothing in `src/` has been touched.

1. **Which checks ran.** Without the list, a check that found nothing looks the
   same as one that did not exist. The version does not say it either: 0.1.0 has
   38 checks and `main`, which still says 0.1.0, has 68.
2. **The limits that were not changed.** `settings` saves the ones that were. If
   a default changes in a later version, nobody will notice.
3. **Which limit each check uses, and which checks need the whole site.** Today
   they are two lists inside `tools/compare.mjs`. Their place is beside each rule.
4. **The edges only serve here to count links.** If they are large, a count for
   each page is enough.

### Limits of the comparison

- A URL is the same only if its address is the same. After moving to HTTPS or
  to another domain everything would be gone and new. A page that moved without
  a redirect is one gone and one new.
- A problem is the same if the check and the URL are. "3 images without alt" to
  "1 image" counts as still there.

## Decisions for Iván

1. Whether the idea of the road goes ahead.
2. Whether a verdict is wanted ("Worse than before"), or only the facts.
3. Whether redirects should count as lost pages. Here they do not: they leave
   the road but do not make the verdict worse.

## Skills used

`frontend-design` (the idea and the review of it), `dataviz` (form, marks and
the colour validator), `design:accessibility-review`, `design:ux-copy` and
`modern-web-guidance` (the table on narrow screens).
