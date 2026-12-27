# The local server: what the application can ask for

`crawlroad ui` serves an application to the browser of the same computer. This is
everything that the application can ask for, and what it receives. With this and the
mockup in [`design/app/`](../design/app/README.md) it can be written.

The examples are checked by `tests/server.rs`: the requests are sent as they are here, and the
answers have the same fields, of the same kinds, as the real ones. In the examples the site is
`https://example.com`, `19d3c5e07ab2f864` is an earlier crawl of it and `7c0f2a9be41d5386` the last one.

- [Coming in](#coming-in)
- [Errors](#errors)
- [The program](#the-program)
- [A new crawl](#a-new-crawl)
- [The stream](#the-stream)
- [The kept crawls](#the-kept-crawls)
- [The data of a crawl](#the-data-of-a-crawl)
- [What has changed](#what-has-changed)
- [Reports and tables](#reports-and-tables)
- [The folder](#the-folder)
- [What it does, and why](#what-it-does-and-why)
- [Writing the application](#writing-the-application)

| Route | What it does |
|---|---|
| `POST /api/enter` | Change the ticket of the address for a key |
| `GET /api/about` | The program, the folder, the options to start with |
| `GET /api/stream` | What is happening, as it happens |
| `POST /api/check` | What a crawl with these options would be, or why it cannot be |
| `POST /api/job` | Start it |
| `POST /api/job/stop` | Stop it, to keep it or to throw it away |
| `GET /api/crawls` | The kept crawls |
| `POST /api/crawls` | Add one made on the command line |
| `PATCH /api/crawls/{id}` | The note, and what has been looked at |
| `DELETE /api/crawls/{id}` | To the Recycle Bin |
| `GET /api/crawls/{id}/data` | A crawl, as its report has it |
| `GET /api/crawls/{id}/changes` | What changed since another one |
| `POST /api/files` | An address for a report, a table or a sitemap |
| `POST /api/open-folder` | Show the folder of the crawls in the window of the system |
| `POST /api/ticket` | A ticket for another page |
| `POST /api/quit` | Close the program |

Whatever is not in `/api/` nor `/files/`, and does not have a dot in its last part, answers with the page of
the application: its addresses are its own business.

## Coming in

The program opens the browser at `http://127.0.0.1:7623/#ticket`. The port may be another one. The first
thing that the page does is to take the ticket out of the address, so that it is not left in the
history, and to change it for a key:

```js
const ticket = location.hash.slice(1);
history.replaceState(null, '', location.pathname);
```

`POST /api/enter`

<!-- example: enter.asked -->
```json
{ "ticket": "ml-jBqfFSSdrr6cjQQmeCp_l_p2NVyAtnHnUkv8SG4o" }
```

<!-- example: enter -->
```json
{ "key": "ZjAdcJByjOkWnWUYy6XMBMO6Brnz2orTGqRj1Ob7Q2Q" }
```

The key goes in every other request to `/api/`:

```
Authorization: Bearer ZjAdcJByjOkWnWUYy6XMBMO6Brnz2orTGqRj1Ob7Q2Q
```

It is good until the program closes. It can be kept in `localStorage`, for the page to be reloaded or opened in
another tab: only pages of this address can read it, and the reports are not (see
[why](#what-it-does-and-why)). It must not go in a URL.

```js
localStorage.setItem('crawlroad-key', key);
```

Use `setItem` and `getItem`, with a name that is not `key`: `localStorage.key` is a method, and `localStorage.key = key`
keeps nothing and says nothing. It seems to work until the page is reloaded.

The key of a program that was closed stays there, and the next program answers `no_key` to it. The page then looks
at what is kept. If it is another key than the one it used, another page has come in since: use that one. If it is the same,
remove it, and show the text of the error: the page has to be opened from the program.

A ticket works once, and for ten minutes. If a page asks again with the same ticket and with the key that it got, it
gets the same key. If it comes without that key, somebody else has read the address: the answer is
`ticket_used`, and the key that had been given stops working too.

`POST /api/ticket` gives a ticket for one more page. The application does not need it: it is how a second `crawlroad ui` opens
a page of the first one.

<!-- example: ticket -->
```json
{ "ticket": "ml-jBqfFSSdrr6cjQQmeCp_l_p2NVyAtnHnUkv8SG4o" }
```

## Requests

- What is sent is JSON, with `Content-Type: application/json`. When there is nothing to say, `{}`.
  The exceptions are `DELETE`, that sends nothing, `POST /api/ticket`, that does not look at it, and `POST /api/crawls`, that sends a file.
- A field that is `null` is the same as one that is not there. One that is not known is an error.
- `lang` is `en` or `es`. Without it, `en`.
- Dates are of the time zone of the computer that crawled: `2026-12-27T20:35:05+01:00`.

## Errors

An error has a status and says the same in the two languages. `message` can be shown as it is.

<!-- example: error.asked -->
```json
{ "address": "https://example.com", "headers": "X-Preview: yes\nHost: a" }
```

<!-- example: error -->
```json
{
  "error": {
    "code": "bad_header",
    "field": "headers",
    "line": 2,
    "message": {
      "en": "This line is not a header that can be added. It is written as Name: value, once each, and Crawlroad sets by itself the ones that say how the request is made, such as Host or Accept.",
      "es": "Esta línea no es una cabecera que se pueda añadir. Se escribe Nombre: valor, cada una una vez, y Crawlroad pone por su cuenta las que dicen cómo se hace la petición, como Host o Accept."
    }
  }
}
```

Some have something else, when there is something to add:

| | What it is | In |
|---|---|---|
| `field` | The field of the request that is wrong | Every 422 about a field |
| `line` | Which line of it, or which one of its patterns, from 1 | `bad_header`, `bad_list`, `list_elsewhere`, `bad_pattern` |
| `least`, `most` | Between which numbers it can be | `bad_value` |
| `job` | The crawl that is running | `crawling` |
| `crawl` | The one that is already there | `already_kept` |
| `detail` | What the system or the file says. Only in English, or in the language of the system | `failed`, `unreadable`, `not_recycled`, `bad_config` |

What was sent is never repeated: an address can have a password in it.

<!-- errors -->
| Code | Status | In English | In Spanish |
|---|---|---|---|
| `bad_request` | 400 | The application and the program do not understand each other. Close Crawlroad and open it again. | La aplicación y el programa no se entienden. Cierra Crawlroad y vuelve a abrirlo. |
| `no_key` | 401 | This page is not connected to Crawlroad. Open it again from the program. | Esta página no está conectada con Crawlroad. Vuelve a abrirla desde el programa. |
| `ticket_unknown` | 401 | This address is not of the Crawlroad that is open now. Open it again from the program. | Esta dirección no es del Crawlroad que está abierto ahora. Vuelve a abrirla desde el programa. |
| `ticket_too_old` | 401 | This address was not used in time. Open it again from the program. | Esta dirección no se usó a tiempo. Vuelve a abrirla desde el programa. |
| `ticket_used` | 401 | This address had already been used, and it only works once. If it was not you, somebody else on this computer has tried to come in: that page has been disconnected. Open it again from the program. | Esta dirección ya se había usado, y solo sirve una vez. Si no fuiste tú, alguien más en este ordenador ha intentado entrar: esa página ha quedado desconectada. Vuelve a abrirla desde el programa. |
| `foreign_page` | 403 | Another page has tried to use Crawlroad, and it cannot. | Otra página ha intentado usar Crawlroad, y no puede. |
| `not_found` | 404 | There is nothing at this address. | No hay nada en esta dirección. |
| `no_crawl` | 404 | This crawl is not in the folder any more. | Este rastreo ya no está en la carpeta. |
| `wrong_method` | 405 | The application and the program do not understand each other. Close Crawlroad and open it again. | La aplicación y el programa no se entienden. Cierra Crawlroad y vuelve a abrirlo. |
| `crawling` | 409 | There is a crawl running. Wait for it to finish, or stop it. | Hay un rastreo en marcha. Espera a que termine o páralo. |
| `not_crawling` | 409 | That crawl is not running any more. | Ese rastreo ya no está en marcha. |
| `already_kept` | 409 | This crawl is already in the folder. | Este rastreo ya está en la carpeta. |
| `not_recycled` | 409 | It could not be moved to the Recycle Bin, and nothing has been deleted. It can be deleted for ever, without a way back. | No se ha podido mover a la papelera, y no se ha borrado nada. Se puede borrar para siempre, sin vuelta atrás. |
| `too_large` | 413 | It is too large. | Es demasiado grande. |
| `wrong_type` | 415 | The application and the program do not understand each other. Close Crawlroad and open it again. | La aplicación y el programa no se entienden. Cierra Crawlroad y vuelve a abrirlo. |
| `wrong_address` | 421 | Crawlroad only answers at its own address. Open it from the program. | Crawlroad solo contesta en su propia dirección. Ábrelo desde el programa. |
| `bad_value` | 422 | This value is not valid. | Este valor no es válido. |
| `no_address` | 422 | The address of the site is missing. | Falta la dirección del sitio. |
| `bad_address` | 422 | This is not the address of a site. It is written like this: example.com | Esto no es la dirección de un sitio. Se escribe así: example.com |
| `two_passwords` | 422 | There is a user or a password and also an Authorization header, and only one of them can be sent. | Hay un usuario o una contraseña y también una cabecera Authorization, y solo se puede enviar una de las dos cosas. |
| `bad_pattern` | 422 | This pattern is not a valid regular expression. | Este patrón no es una expresión regular válida. |
| `bad_header` | 422 | This line is not a header that can be added. It is written as Name: value, once each, and Crawlroad sets by itself the ones that say how the request is made, such as Host or Accept. | Esta línea no es una cabecera que se pueda añadir. Se escribe Nombre: valor, cada una una vez, y Crawlroad pone por su cuenta las que dicen cómo se hace la petición, como Host o Accept. |
| `bad_list` | 422 | This line of the list is not a URL such as https://example.com/about, nor a path such as /about. | Esta línea de la lista no es una URL como https://example.com/sobre, ni una ruta como /sobre. |
| `list_elsewhere` | 422 | This line of the list is of another site. A list is for one site. | Esta línea de la lista es de otro sitio. Una lista es para un solo sitio. |
| `empty_list` | 422 | There is no URL in the list. | No hay ninguna URL en la lista. |
| `not_with_this` | 422 | This option is only for crawling the whole site. | Esta opción solo sirve para rastrear el sitio entero. |
| `bad_config` | 422 | The file crawlroad.toml of this site has something that is not understood. | El archivo crawlroad.toml de este sitio tiene algo que no se entiende. |
| `unreadable` | 422 | This is not a crawl that can be read. | Esto no es un rastreo que se pueda leer. |
| `unknown_rule` | 422 | This crawl has no problem of that kind. | Este rastreo no tiene ningún problema de ese tipo. |
| `nothing_before` | 422 | There is no earlier crawl of this site to compare with. | No hay ningún rastreo anterior de este sitio con el que comparar. |
| `other_site` | 422 | They are crawls of two different sites, and only two of the same one can be compared. | Son rastreos de dos sitios distintos, y solo se pueden comparar dos del mismo. |
| `nothing_extracted` | 422 | This crawl did not take any field from the pages. | Este rastreo no sacó ningún campo de las páginas. |
| `no_sitemap` | 422 | A sitemap only comes from a crawl of the whole site, that found pages that can be indexed, and 50,000 at most. | Un sitemap solo sale de un rastreo del sitio entero que haya encontrado páginas que se pueden indexar, y como mucho 50.000. |
| `no_folder` | 500 | The folder could not be opened. | No se ha podido abrir la carpeta. |
| `failed` | 500 | Something has gone wrong. | Algo ha ido mal. |
| `closing` | 503 | Crawlroad is closing. | Crawlroad se está cerrando. |

## The program

`GET /api/about`

<!-- example: about -->
```json
{
  "version": "0.3.0",
  "folder": "C:\\Users\\ana\\Crawlroad",
  "checks": 68,
  "defaults": {
    "what": "site",
    "list": "",
    "max_urls": 10000,
    "max_depth": null,
    "only": [],
    "skip": [],
    "include": [],
    "exclude": [],
    "subdomains": false,
    "at_once": 5,
    "pause_ms": 0,
    "timeout_secs": 20,
    "sitemaps": true,
    "resources": true,
    "external": false,
    "robots": true,
    "user": "",
    "password": "",
    "headers": "",
    "user_agent": "crawlroad/0.3.0 (+https://github.com/IvanChesa/crawlroad)"
  },
  "limits": { "at_once": 50, "note": 200, "crawl_bytes": 1073741824 }
}
```

`checks` is how many there are. `defaults` are the options of a crawl when nothing is said. `limits` has the most requests at once, the
characters of a note and the bytes of a crawl that is added.

`POST /api/quit` closes the program. If there is a crawl running, it has to say what to do with it, `keep` or `throw_away`:
otherwise the answer is `crawling`. The program closes when the crawl has been kept, and the stream says `closing`.

<!-- example: quit.asked -->
```json
{ "crawl": "keep" }
```

<!-- example: quit -->
```json
{ "closing": true }
```

## A new crawl

`POST /api/check` says what a crawl would be, without asking the site for anything. It is for the sentence
under the address, while the options change. `POST /api/job` receives the same and starts it.

<!-- example: check.asked -->
```json
{
  "address": "https://example.com",
  "what": "site",
  "max_urls": 500,
  "max_depth": 3,
  "only": [],
  "skip": ["/tag/"],
  "include": [],
  "exclude": ["\\?page=\\d+$"],
  "subdomains": false,
  "at_once": 5,
  "pause_ms": 0,
  "timeout_secs": 20,
  "sitemaps": true,
  "resources": true,
  "external": true,
  "robots": true,
  "user": "ana",
  "password": "a password",
  "headers": "X-Preview: yes",
  "user_agent": ""
}
```

Only `address` is required. The rest is as in `defaults`, except for what the file `crawlroad.toml` of the site says.

| Field | What it is |
|---|---|
| `address` | Where to start. It can go without `https://` |
| `what` | `site` follows the links, `sitemap` only asks for the URLs of the sitemaps, and `list` for the ones of `list` |
| `list` | One URL or path for each line, all of the same site. Empty lines and the ones that start with `#` do not count |
| `max_urls` | From 1 |
| `max_depth` | Clicks from the start. `null` is without a limit |
| `only`, `skip` | Texts. Only the URLs with one of them, or none of the ones that have it |
| `include`, `exclude` | The same with regular expressions |
| `subdomains` | They are part of the site |
| `at_once` | Requests at the same time, from 1 to 50 |
| `pause_ms` | Between one request and the next, up to 600000 |
| `timeout_secs` | From 1 to 600 |
| `sitemaps` | Read them |
| `resources` | Check the style sheets, the scripts and the fonts |
| `external` | Check the links to other sites |
| `robots` | Obey `robots.txt` |
| `user`, `password` | Of the site, if it asks for them |
| `headers` | One for each line: `Name: value` |
| `user_agent` | If it is empty, the usual one |

With `sitemap` and `list` nobody follows links, so `max_depth` and `external` are refused (`not_with_this`), and with `list`
`only` and `include` too. `skip` and `exclude` do nothing with `list`.

`user`, `password` and `headers` are not written anywhere, nor said again.

The page can say "normal" and "gentle", as the mockup does: it is `at_once` and `pause_ms`.

<!-- example: check -->
```json
{
  "address": "https://example.com/",
  "site": "example.com",
  "config_path": "C:\\Users\\ana\\Crawlroad\\example.com\\crawlroad.toml",
  "command": "crawlroad https://example.com/ --max-pages 500 --max-depth 3 --check-external --exclude /tag/ --exclude '\\?page=\\d+$' --header '@headers.txt' --config crawlroad.toml --output report",
  "config": "[rules]\nnoindex = false\n\n[extract]\nprice = { css = \".price\" }\n",
  "settings": {
    "concurrency": 5,
    "delay_ms": 0,
    "max_pages": 500,
    "max_depth": 3,
    "timeout_secs": 20,
    "user_agent": "crawlroad/0.3.0 (+https://github.com/IvanChesa/crawlroad)",
    "respect_robots": true,
    "use_sitemaps": true,
    "check_external": true,
    "check_resources": true,
    "include_subdomains": false,
    "include": [],
    "exclude": ["/tag/", "\\?page=\\d+$"],
    "credentials": true,
    "headers": ["X-Preview"],
    "config_file": true,
    "disabled_rules": ["noindex"],
    "extract": [{ "name": "price", "css": ".price" }]
  }
}
```

- `address` is how the program understood it, without the password.
- `command` does the same on the command line. `config` is what the `crawlroad.toml` that it names has to say, or `null`.
- `settings` are the ones that `crawl.json` keeps. `config_file` says that a `crawlroad.toml` was read, and what it changed is in
  `disabled_rules`, `limits` and `extract`. `mode`, `list_urls`, `headers`, `extract`, `config_file`, `limits` and
  `disabled_rules` are only there when they have something to say.

That file is `crawlroad.toml` in the folder of the site, inside `folder`: `config_path` says where, whether it is there or not.
It is of the user, and the program only reads it.

<!-- example: job.asked -->
```json
{
  "address": "https://example.com",
  "external": true,
  "user": "ana",
  "password": "a password",
  "headers": "X-Preview: yes"
}
```

<!-- example: job -->
```json
{ "job": "k3JQv0xWb9aZ" }
```

There is one crawl at a time. A second one is refused with the first one's `job`:

<!-- example: error.crawling -->
```json
{
  "error": {
    "code": "crawling",
    "job": "k3JQv0xWb9aZ",
    "message": {
      "en": "There is a crawl running. Wait for it to finish, or stop it.",
      "es": "Hay un rastreo en marcha. Espera a que termine o páralo."
    }
  }
}
```

`POST /api/job/stop` stops it. With `keep`, the checks run on what there is and it is kept as stopped. If nothing had
been answered yet there is nothing to keep, and it is thrown away.

<!-- example: stop.asked -->
```json
{ "job": "k3JQv0xWb9aZ", "keep": false }
```

<!-- example: stop -->
```json
{ "stopping": true }
```

It ends when the stream says so. After asking to keep it, it can still be thrown away.

## The stream

`GET /api/stream?job=k3JQv0xWb9aZ&from=17` is an answer that does not end: one JSON message for each line
(`application/x-ndjson`). It is read with `fetch`, because an `EventSource` cannot send the key.

`from` is how many URLs of the crawl `job` the page already has. The first time, neither of them. If the crawl
is another one, or the page has more than there are, the first message says from where it goes on.

<!-- example: stream -->
```ndjson
{"type":"now","crawls":2,"job":{"id":"k3JQv0xWb9aZ","started":"2026-12-27T20:35:04+01:00","from":0,"address":"https://example.com/","site":"example.com","command":"crawlroad https://example.com/ --check-external --output report","config":"[rules]\nnoindex = false\n\n[extract]\nprice = { css = \".price\" }\n","settings":{"concurrency":5,"delay_ms":0,"max_pages":10000,"max_depth":null,"timeout_secs":20,"user_agent":"crawlroad/0.3.0 (+https://github.com/IvanChesa/crawlroad)","respect_robots":true,"use_sitemaps":true,"check_external":true,"check_resources":true,"include_subdomains":false,"include":[],"exclude":[],"credentials":true,"headers":["X-Preview"],"config_file":true,"disabled_rules":["noindex"],"extract":[{"name":"price","css":".price"}]}}}
{"type":"progress","phase":"start","stopping":false,"done":0,"queued":0,"broken":0,"redirects":0,"blocked":0,"seconds":0.0}
{"type":"urls","from":0,"rows":[{"u":"https://example.com/","s":200,"ct":"text/html","d":0,"ms":9,"b":949,"t":"Fruit and vegetables to your door"},{"u":"https://example.com/private","rb":true,"d":1,"by":0}]}
{"type":"progress","phase":"pages","stopping":false,"done":2,"queued":3,"broken":0,"redirects":0,"blocked":1,"seconds":0.4}
{"type":"urls","from":2,"rows":[{"u":"https://example.com/old","s":301,"r":"https://example.com/about","d":1,"ms":7,"b":0,"by":0},{"u":"https://example.com/slow","e":{"en":"timed out","es":"se agotó el tiempo de espera"},"d":1,"by":0},{"u":"https://example.org/","x":true,"s":200,"ct":"text/html","d":1,"ms":12,"b":427,"t":"Start","by":0}]}
{"type":"progress","phase":"checks","stopping":false,"done":5,"queued":0,"broken":1,"redirects":1,"blocked":1,"seconds":1.2}
{"type":"ended","outcome":{"kind":"kept","crawl":"7c0f2a9be41d5386"}}
{"type":"crawls","crawls":3}
{"type":"beat"}
{"type":"ended","outcome":{"kind":"thrown_away"}}
{"type":"ended","outcome":{"kind":"shut","why":"refused","url":"https://example.com/","status":null,"to":null,"error":{"en":"connection failed: (os error 10061)","es":"el servidor rechazó la conexión"}}}
{"type":"again"}
{"type":"closing"}
```

| Message | What it says | What the page does |
|---|---|---|
| `now` | Always the first one, and again when another crawl starts. `job` is the crawl that is running or, if there is none, the last one since the program was opened. It can be `null`. `from` is the position of the next URL | Drop the URLs that it has from `from` on, or all of them if the `id` is another one. Ask for the list |
| `urls` | Answers, in the order that they came. `from` is the position of the first one | Add them |
| `progress` | How it goes | Show it |
| `ended` | How it ended | See below |
| `crawls` | The list of crawls has changed: another page wrote a note, a comparison is ready | Ask for it again |
| `beat` | Nothing. The program is there | |
| `again` | It has been a minute, and it ends here | Ask for it again at once, with `job` and `from` |
| `closing` | The program closes | Say so, and do not ask again |

While there is a crawl there is a message each second, and without one, one every five. If ten seconds go by without any, or it ends
without `again` or `closing`, the program has been killed or the page has been asleep: say it, and try again every
few seconds. If the answer then is `no_key`, it is another program: see [Coming in](#coming-in).

`again` is there because a browser only has six connections for each address, whatever the tabs that are open. A page that
is hidden (`visibilitychange`) can close its stream, and open it when it is seen again.

**A row** has the same keys as a URL of [the data](#the-data-of-a-crawl): `u` its URL, `x` it is of another site, `s` status, `e` why it failed, `rb`
closed by `robots.txt`, `r` where it redirects, `ct` content type, `d` clicks from the start, `ms` how long it
took, `b` bytes. It also has `t`, the title, cut to 200 characters, and `by`, the position of the URL where it was found.
What has nothing to say is not there. `r` is a URL here, and `e` is in both languages.

**`progress`**: `done` answered, `queued` waiting, `broken` with an error, `redirects`, `blocked` by `robots.txt`. `queued` grows while there are links to
discover: it is "at least", never a percentage. `stopping` is that somebody has asked to stop. The phases:

| `phase` | |
|---|---|
| `start` | `robots.txt` and the sitemaps. Nothing has been answered yet |
| `pages` | What the links lead to |
| `unlinked` | What is only in the sitemaps |
| `resources` | Style sheets, scripts and fonts, and at the end a page that should not exist, to see what the site says |
| `checks` | The checks, and keeping it |
| `end` | It has ended |

**`outcome`**, by its `kind`:

| `kind` | |
|---|---|
| `kept` | `crawl` is its identifier. It can have been stopped, or have run into its limit: the list says it |
| `thrown_away` | Somebody asked for it, or it was stopped before there was anything |
| `shut` | The site did not let the crawl in, and nothing is kept. `why` says how, `url` which one, and `status`, `to` and `error` what is known |
| `failed` | `error` is as [an error](#errors): the disk is full, the sitemap that was asked for is not there |

| `why` | |
|---|---|
| `no_such_domain` | The name does not exist |
| `refused` | There is a computer, and no web server |
| `timed_out`, `cut`, `no_answer` | It does not answer, or not to the end |
| `certificate` | It is expired, or of another site, or nobody trusts it |
| `status` | It answered with the error of `status`. A 401, a 403 or a 429 are usually a site that blocks crawlers, or that wants a password |
| `robots` | `robots.txt` closes the start |
| `elsewhere` | It sends to `to`, that is another site |
| `not_a_page` | It answered, and it is not a web page |

## The kept crawls

`GET /api/crawls` does not open the crawls: it takes as long with large ones as with small ones.

<!-- example: crawls -->
```json
{
  "bytes": 12425,
  "crawls": [
    {
      "id": "7c0f2a9be41d5386",
      "site": "example.com",
      "folder": "example.com/2026-12-27 20.35.05",
      "address": "https://example.com/",
      "started": "2026-12-27T20:35:05+01:00",
      "duration_ms": 13900,
      "version": "0.3.0",
      "truncated": false,
      "interrupted": false,
      "bytes": 6273,
      "summary": {
        "urls": 17,
        "internal_urls": 16,
        "html_pages": 10,
        "indexable_pages": 8,
        "redirects": 1,
        "client_errors": 4,
        "server_errors": 0,
        "failed_requests": 0,
        "blocked_by_robots": 1,
        "external_urls_checked": 1,
        "errors": 7,
        "warnings": 3,
        "notices": 30
      },
      "problems": [
        { "code": "broken-page", "severity": "error", "count": 4 },
        { "code": "title-too-short", "severity": "notice", "count": 8 }
      ],
      "note": "After the move",
      "looked_at": ["broken-page"],
      "previous": "19d3c5e07ab2f864",
      "change": {
        "since": "19d3c5e07ab2f864",
        "verdict": "worse",
        "says": { "en": "Worse than before.", "es": "Peor que antes." }
      },
      "again": {
        "options": {
          "address": "https://example.com/",
          "what": "site",
          "max_urls": 10000,
          "max_depth": null,
          "include": [],
          "exclude": [],
          "subdomains": false,
          "at_once": 5,
          "pause_ms": 0,
          "timeout_secs": 20,
          "sitemaps": true,
          "resources": true,
          "external": true,
          "robots": true
        },
        "missing": ["password", "headers"],
        "headers": ["X-Preview"]
      }
    }
  ],
  "unreadable": [
    {
      "folder": "example.com/2026-12-01 10.00.00",
      "bytes": 6,
      "why": "EOF while parsing a string at line 1 column 6"
    }
  ],
  "pending": 0
}
```

- They come by site, and the last one first.
- `truncated` ran into its limit of URLs, and `interrupted` was stopped.
- `problems` are the checks that found something, the worst first. How much has been looked at is how many of them are in `looked_at`.
- `previous` is the crawl to compare with, if there is one, and `change` how it went. While they are being compared `change` is `null`, and `crawls` comes in the
  stream when it is known. `verdict` is `same`, `calm`, `better`, `mixed` or `worse`.
- `again.options` can be sent to `/api/job` as it is. `missing` is what somebody has to write again, because it is not kept: `password`,
  `headers` (their names are in `headers`), `list`, and `config` when the crawl had a `crawlroad.toml` that is not in the folder of the site.
- `unreadable` are folders with a `crawl.json` that cannot be read. Nobody touches them.
- `pending` is how many crawls nobody has opened yet, for example because they were copied there by hand.

`PATCH /api/crawls/{id}` changes the note, or what has been looked at, or both. What is not sent stays as it was, so two pages can write at the same time. A rule
that found nothing in this crawl is `unknown_rule`. The answer is how it is now.

<!-- example: notes.asked -->
```json
{ "note": "After the move", "looked_at": { "broken-page": true, "title-too-short": false } }
```

<!-- example: notes -->
```json
{ "note": "After the move", "looked_at": ["broken-page"] }
```

`DELETE /api/crawls/{id}` moves its folder to the Recycle Bin. If that cannot be done the answer is `not_recycled`, and
nothing has been deleted. Then, and only if the person says yes to it: `DELETE /api/crawls/{id}?forever=yes`.

<!-- example: deleted -->
```json
{ "deleted": true }
```

`POST /api/crawls` adds a crawl made on the command line. The body is its `crawl.json` or its `crawl.json.gz`, as it is, with
`Content-Type: application/octet-stream`: `fetch(url, { method: 'POST', body: file })`. The answer is `{"crawl": "7c0f2a9be41d5386"}`. Look first at
`limits.crawl_bytes`: a larger file is refused before reading it, and some browsers then only say that the connection was lost.

## The data of a crawl

`GET /api/crawls/{id}/data?lang=es`

It is what [`report.html`](../src/report/html.rs) has inside: the page draws everything from it. A
crawl of 10,000 URLs is a few megabytes, so that it is read once and filtered and sorted in the browser. The keys are short, and
**what has nothing to say is not there**: no `x` is that it is of this site, no `n` that nobody links to it.

A URL of the crawl is named by its position in `pages`. Another one, as itself.

<!-- keys: data -->
| Key | What it is |
|---|---|
| `v` | 1. It goes up if the meaning of something changes |
| `tool`, `version` | Which program crawled |
| `seed`, `started`, `duration` | Where from, when, and how many seconds |
| `command`, `config`, `list_file`, `headers_file` | What repeats it, and the files that it needs. `config` is a name and what it says |
| `settings` | As in [`/api/check`](#a-new-crawl) |
| `truncated`, `interrupted` | It ran into its limit, it was stopped |
| `robots`, `robots.url`, `robots.status`, `robots.crawl_delay_secs` | `robots.txt`, or `null` |
| `sitemaps`, `sitemaps[].url`, `sitemaps[].status`, `sitemaps[].is_index`, `sitemaps[].entries`, `sitemaps[].error` | The files that were read |
| `sitemap_urls` | Different URLs in all of them |
| `summary` | As in [the list](#the-kept-crawls) |
| `limits`, `limits.title`, `limits.description`, `limits.slow_ms`, `limits.deep_clicks` | The limits that the report explains apart. `title` and `description` are the shortest and the longest |
| `rules`, `rules[]` | `[code, severity, title, what it means, why it matters, how to fix it]`, the worst first. Only the ones that looked, also if they found nothing. `` ` `` marks what is code |
| `not_run`, `not_run[]` | `[code, severity, title]` of the ones that could not look, because the crawl is not whole or they are turned off |
| `issues`, `issues[]`, `issues[][]`, `issues[][][]` | `[rule, page, detail]`, or `[rule, -1, detail, url]` when it is not about one of `pages`. `rule` is its position in `rules`. `detail` is a list of [pieces](#pieces) |
| `pages`, `pages[].u` | The URLs, in the order that they were answered |
| `pages[].x` | It is of another site |
| `pages[].s`, `pages[].e` | Status, and why it failed |
| `pages[].ct`, `pages[].b`, `pages[].z`, `pages[].zb` | Content type, bytes, how it was compressed and the bytes that travelled |
| `pages[].ms`, `pages[].cc`, `pages[].xr` | Milliseconds, `Cache-Control`, `X-Robots-Tag` |
| `pages[].r` | Where it redirects: a position or a URL |
| `pages[].d` | Clicks from the start |
| `pages[].rb`, `pages[].sm` | Closed by `robots.txt`, in the sitemap |
| `pages[].ix`, `pages[].why` | It can be indexed, and why not (in English: `noindex`, `redirect`, `non-200 status`…) |
| `pages[].n`, `pages[].in`, `pages[].in[]` | How many pages link to it, and the first ones: `[page, text, 1 if it is an image, 1 if it is nofollow]` |
| `pages[].ls` | Link score |
| `pages[].via` | A page one click closer to the start: following it gives the way to get here |
| `pages[].ch` | Canonicals of the HTTP header, as `c` |
| `pages[].hl`, `pages[].hl[]`, `pages[].hln` | Versions in other languages: `[code, page or URL, where it says it]` (1 the HTML, 2 the header, 4 the sitemap, or their sum), and how many when they are cut |
| `pages[].hb`, `pages[].hbn` | Who names it as one of its versions, and how many when they are cut |
| `pages[].lo`, `pages[].lo.kind`, `pages[].lo.n`, `pages[].lo.eg`, `pages[].lo.css` | A style sheet, a script or a font: what it is, how many pages load it, one of them, and the style sheet that names it |
| `pages[].xt`, `pages[].xt[]`, `pages[].xt[][]` | What each field of `settings.extract` found: `[values, how many]`, or `null` if it took too long |
| `pages[].h` | Only if it was read as a page. What follows is inside |
| `pages[].h.t`, `pages[].h.tl`, `pages[].h.tn` | Title, its length when it comes cut, and how many when there are several |
| `pages[].h.ds`, `pages[].h.dl`, `pages[].h.dn` | The same of the description |
| `pages[].h.h1`, `pages[].h.hn`, `pages[].h.h2` | The main headings, how many when they are cut, and how many `<h2>` |
| `pages[].h.mr`, `pages[].h.rf`, `pages[].h.vp` | Meta robots, meta refresh `[seconds, page or URL]`, 0 if it has no viewport |
| `pages[].h.c`, `pages[].h.cn` | Canonical, 1 when it is itself, and how many when there are several |
| `pages[].h.lang`, `pages[].h.w` | Language, words |
| `pages[].h.img`, `pages[].h.alt` | Images, and the ones without `alt` |
| `pages[].h.ld`, `pages[].h.lx`, `pages[].h.lu`, `pages[].h.lt` | JSON-LD: blocks, the ones that cannot be read, the ones that were not checked, and their types |
| `pages[].h.og`, `pages[].h.mx` | It has Open Graph, how many resources are loaded without HTTPS |
| `pages[].h.li`, `pages[].h.le` | Links to this site and to others |

### Pieces

A detail is a list of pieces that go one after another, so that each URL can be a link and nothing of the site is taken for ours:

| Piece | What it is |
|---|---|
| `"404; linked from 1 page, e.g. "` | Words of the program, in the language that was asked for |
| `0` | A URL, by its position |
| `["https://example.com/a"]` | Another URL |
| `{"q": "Start"}` | Words of the site: they go between quotes |

**Whatever comes from the site is put as text, never as HTML.**

## What has changed

`GET /api/crawls/{id}/changes?since=19d3c5e07ab2f864&lang=es`

Without `since`, the one before (`previous`): if there is none, `nothing_before`. It is what
[`changes.html`](../src/report/changes/html.rs) has inside. Here a URL is named by its position in `urls`, where there are only the ones that changed or that have something to tell.

<!-- keys: changes -->
| Key | What it is |
|---|---|
| `v`, `tool`, `version`, `seed` | As in a crawl. `version` is the one that compares |
| `verdict`, `says`, `facts` | `same`, `calm`, `better`, `mixed` or `worse`, how it is said, and the figures in a sentence |
| `was`, `now` | The two crawls. What follows is in both |
| `was.version`, `was.started`, `was.duration`, `was.command`, `was.cut`, `was.limit` | How it was made, whether it is not whole, and the limit that cut it |
| `was.urls`, `was.external`, `was.pages`, `was.sitemap`, `was.checks`, `was.found` | How many of each, and `[errors, warnings, notices]` |
| `now.version`, `now.started`, `now.duration`, `now.command`, `now.cut`, `now.limit`, `now.urls`, `now.external`, `now.pages`, `now.sitemap`, `now.checks`, `now.found` | |
| `apart`, `differs`, `differs[].k`, `differs[].what`, `differs[].so`, `differs[].row` | The heading for how the crawls were not made alike, what is different and what it means |
| `counts`, `counts.start`, `counts.end`, `counts.straight`, `counts.compared`, `counts.same` | Pages that could be indexed, that can now and that go on without a change. URLs that both have, and the ones without a change |
| `steps`, `steps[].k`, `steps[].t`, `steps[].why`, `steps[].list` | The stretches of the road: what happened, how it is said, what to do and to which `urls` |
| `changed`, `beside` | Pages that can still be indexed with something changed, and other URLs that changed |
| `urls`, `urls[].u`, `urls[].x`, `urls[].o` | The URL, that it is of another site, and that no crawl asked for it |
| `urls[].k`, `urls[].un`, `urls[].ch` | What happened to it, 1 if a crawl did not get there or 2 if it did not check it, and the fields that changed |
| `urls[].was`, `urls[].now` | How it was and how it is. What follows is in both |
| `urls[].was.s`, `urls[].was.e`, `urls[].was.rb`, `urls[].was.pg`, `urls[].was.r`, `urls[].was.ix`, `urls[].was.why`, `urls[].was.c`, `urls[].was.t`, `urls[].was.ds`, `urls[].was.h1`, `urls[].was.lang`, `urls[].was.d`, `urls[].was.n`, `urls[].was.w`, `urls[].was.ms`, `urls[].was.sm` | As in a crawl. `pg` is that it was read as a page |
| `urls[].now.s`, `urls[].now.e`, `urls[].now.rb`, `urls[].now.pg`, `urls[].now.r`, `urls[].now.ix`, `urls[].now.why`, `urls[].now.c`, `urls[].now.t`, `urls[].now.ds`, `urls[].now.h1`, `urls[].now.lang`, `urls[].now.d`, `urls[].now.n`, `urls[].now.w`, `urls[].now.ms`, `urls[].now.sm` | |
| `rules`, `rules[]` | As in a crawl. The texts are missing if this version does not know the rule |
| `problems`, `problems.new`, `problems.solved`, `problems.left` | Problems that are new, that were solved and that went with their page: `[rule, url, detail]` each |
| `problems.unsure` | The ones that cannot be known: `[problem, position in doubts, which crawl has it: 0 or 1]` |
| `problems.still` | The ones that go on: `[rule, how many, the first ones]` |
| `doubts`, `doubts[].t`, `doubts[].why` | Why they cannot be known |
| `again` | The command that makes this comparison |

## Reports and tables

They are opened by the browser, in another tab or to save them, and there it cannot send the key. So the page asks first for an address, that is only good for that file and until the
program closes:

`POST /api/files`

<!-- example: files.asked -->
```json
{ "crawl": "7c0f2a9be41d5386", "file": "changes", "lang": "es", "since": "19d3c5e07ab2f864" }
```

<!-- example: files -->
```json
{
  "url": "/files/rQxRPxb-sB3KFwwgWfgz1p1EylhrP_qBKLLbd8efW5A/changes.html",
  "save": "/files/rQxRPxb-sB3KFwwgWfgz1p1EylhrP_qBKLLbd8efW5A/changes.html?save=yes",
  "name": "example.com 2026-12-27 20.35.05 changes.html"
}
```

| `file` | |
|---|---|
| `report`, `changes` | The two reports, in `lang`. `url` shows them and `save` saves them |
| `pages`, `links`, `issues`, `extracted`, `changes_table` | The CSV files. They are always saved |
| `crawl` | `crawl.json` |
| `sitemap` | A sitemap with the pages that can be indexed, as `--save-sitemap` writes it. Only from a crawl of the whole site: not cut short, without a limit of depth, nor of a list. If not, `no_sitemap`, and also if it does not fit in one file |

`since` is only for the changes, and it can be left out. `extracted` only exists if the crawl took fields from the pages (`settings.extract`).

They are made when they are opened, from the crawl: nothing is written in the folder. To open one in another tab, open the tab in the click and then give it the address, or
the browser takes it for a window that nobody asked for:

```js
const tab = window.open('about:blank');
const { url } = await ask('POST', '/api/files', asked);
(tab ?? window).location = url; // `null` if the browser did not let it open
```

An address can stop being good, for example if the crawl is deleted meanwhile. To save one, use a link with `download`: then the browser says that it could not, and the page stays where it is.

## The folder

`POST /api/open-folder`, with `{}`, opens the folder of the crawls (`folder` in `/api/about`) in the window of the system for files. The answer is `{"opened": true}`, or `no_folder`.

It takes nothing else, and anything in the body is `bad_request`: the folder is the one that was chosen when the program was started. To use another one, the program is closed and opened
with `--folder`. There is no route for it: it would need a path from the page, and there is no check of a path that is worth trusting.

## What it does, and why

**Closing the page does not stop anything.** The crawl is of the program. A crawl of an hour does not
depend on a tab, and the page finds it again when it comes back. The program does not close by itself either: from the page, with `POST /api/quit`, or with
Ctrl+C where it was started, which stops the crawl and keeps it.

**A second `crawlroad ui`** with the same folder opens another page of the first one, and ends. With another folder it is another program, in another port. Two programs never write in
the same folder.

**If the program is killed** while it crawls, that crawl is lost. The ones in the folder are not: a crawl takes its name when it is whole.

**Who can come in.** Any page open in the browser can send requests to this computer. So:

- It only listens on `127.0.0.1`.
- The `Host` has to be exactly the one of the address (`wrong_address`). This is what stops a site whose name turns into the one of this computer.
- `Origin` and `Sec-Fetch-Site`, if they are there, have to be its own (`foreign_page`). Nobody is given permission with CORS. The only thing that can come from elsewhere is a link that opens a tab, and what is served then is the page without a key, or a file to whoever has its address.
- Everything in `/api/` wants the key. It goes in a header and not in a cookie: cookies are shared by every port of the computer and the browser sends them by itself.
- `GET` changes nothing.
- No route takes a path, nor the one that opens the folder: there is only one, and the page cannot say another. A crawl is named by its identifier, and that is looked for among the ones that there are.
- What is kept for the second program is only good to ask for a ticket, and is in a folder of the user.

A program of the same user can read their files, and so also the crawls: there is no defence against that here. Another
user of the computer who manages to read the address before the browser uses it gets in once, and the page of the user then says `ticket_used`, and that closes the door to both.

**The reports are pages of the same address, with words of the crawled site.** They write them as text and their own policy only lets their own script run. If all that failed, they are served with
`Content-Security-Policy: sandbox` without `allow-same-origin`: for the browser they are of no address, so that they cannot read the key, nor ask the program for anything. That is why a report cannot be put in a frame, and the application must not do it another way: no
`blob:` nor `srcdoc` with a report inside.

## Writing the application

- The page of the application is served with `script-src 'self'; style-src 'self'; connect-src 'self'`. Angular puts styles in the page: it will need a nonce, or `'unsafe-inline'` only for the styles. That is changed in `src/server/guard.rs`.
- With the development server of Angular the browser is at another address, and the program refuses it, as it has to. Its proxy has to change `Host` and
  `Origin` for the ones of the program, and to take away `Sec-Fetch-Site`. It is a setting of the proxy, not of the program.
- To have a program to try things with: `crawlroad ui --no-browser --port 4351 --folder some/other/folder` prints the address with its ticket. Each time that it is run again
  it prints another ticket, of the same program.
