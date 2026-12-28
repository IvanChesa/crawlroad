# The application of `crawlroad ui`

What `crawlroad ui` opens in the browser, in Angular. It talks to the local
server of the program (`src/server/`), and to nobody else. What is seen is in
`design/app/README.md`; what is asked for, in `docs/API.md`.

## Working on it

Node 24. In one terminal, the program, always with a folder that is not yours:

```sh
cargo run -- ui --no-browser --port 4351 --folder some/folder
```

In another one, here:

```sh
npm ci
npm start
```

The program says an address that ends in `#` and a ticket. Open it with 4200
instead of 4351: `http://localhost:4200/#…`.

Before calling something finished: `npm run lint`, `npm test` and
`npm run build`.

`npm test` also opens the HTML report of the program (`tools/report.test.mjs`),
that says some of the same things with its own script.

## How it gets into the program

`npm run build` leaves the application in `src/server/page/`, and `cargo build`
embeds it. Those files are committed, so that Rust is enough to build the whole
program. They are not edited by hand.

## Where things are

| Folder in `src/app/`             | What is in it                                                                                                      |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `core`                           | The key, the API, the stream of a crawl, what is open                                                              |
| `model`                          | A crawl, as the screens need it: rows, problems, counts                                                            |
| `home`, `live`, `crawl`, `sheet` | The screens                                                                                                        |
| `table`, `changes`, `finish`     | The table of URLs, what has changed, handing it over                                                               |
| `map`                            | The depth map: `marks.ts` draws and moves, without Angular                                                         |
| `shell`, `text`, `dialogs`       | The pieces that they share                                                                                         |
| `words`                          | Every text, in English and Spanish. The ones of the reports are copied from them when building (`tools/words.mjs`) |

The styles are in `src/styles/`, and not in the components: the policy of the
page only takes styles from files.

## What bites

- Everything that comes from a crawl is hostile: it is put as text. The lint
  does not let `innerHTML` nor `bypassSecurityTrust…` through.
- A crawl does not go through signals URL by URL. `Live` changes one object and
  a signal says how many there are.
- `[appUrl]` and `[appRich]` have their templates in one line on purpose: a
  space there would be a space in the URL that somebody copies.
