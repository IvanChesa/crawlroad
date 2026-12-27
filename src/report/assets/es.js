// Every word of the report in Spanish, except the explanations of the rules
// (src/explanations/) and the details of the findings (src/detail.rs), which
// come with the data.
//
// The same keys as en.js; a test checks it. Values are plain text unless the
// key ends in "Html"; in those, whatever comes in as an argument has already
// been escaped.
//
// "URL" is feminine and does not change in the plural: 1 URL, 40 URL.
const TEXT = (() => {
  'use strict';
  const whole = new Intl.NumberFormat('es-ES');
  const oneDecimal = new Intl.NumberFormat('es-ES', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const twoDecimals = new Intl.NumberFormat('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const num = (x) => whole.format(x);
  const count = (x, one, many) => `${num(x)} ${x === 1 ? one : many}`;
  const urls = (n) => `${num(n)} URL`;
  const list = (parts) => (parts.length < 2 ? parts.join('') : `${parts.slice(0, -1).join(', ')} y ${parts.at(-1)}`);
  const MONTHS = ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'];

  // A number and its unit stay on one line: the space between them does not break.
  const ms = (v) => (v >= 1000 ? `${oneDecimal.format(v / 1000)}\u00a0s` : `${v}\u00a0ms`);

  return {
    lang: 'es',
    num,
    ms,
    bytes: (v) => (v >= 1048576 ? `${oneDecimal.format(v / 1048576)}\u00a0MB` : v >= 1024 ? `${oneDecimal.format(v / 1024)}\u00a0KB` : `${v}\u00a0B`),
    duration: (s) =>
      s < 60 ? `${s < 10 ? oneDecimal.format(s) : Math.round(s)}\u00a0s`
      : s < 3600 ? `${Math.floor(s / 60)}\u00a0min ${Math.floor(s % 60)}\u00a0s`
      : `${Math.floor(s / 3600)}\u00a0h ${Math.floor((s % 3600) / 60)}\u00a0min`,
    /** "23 de diciembre de 2026, 12:10 (UTC+1)" */
    date: (d) => `${d.day} de ${MONTHS[d.month - 1]} de ${d.year}, ${d.time}${d.zone ? ` (${d.zone})` : ''}`,

    // What the page says before any data: the elements with data-t (their
    // content), data-t-label (aria-label) and data-t-hint (placeholder).
    // {tool} is the name of the program.
    pageHtml: {
      skip: 'Saltar al informe',
      brand: 'Informe de <b>{tool}</b>',
      titlePrefix: 'Informe del rastreo de ',
      navMap: 'Mapa<span class="wide"> de profundidad</span>',
      navFix: 'Qué arreglar',
      navUrls: '<span class="wide">Todas las </span>URL',
      navAbout: 'El rastreo',
      mapTitle: 'Mapa de profundidad',
      mapLede: 'Todas las URL que encontró el rastreador, en filas según los clics que hacen falta para llegar a ellas desde la página de inicio. Cada marca es una URL<span class="no-print">: señálala para ver cuál es y púlsala para abrir todo lo que se sabe de ella</span>.',
      lens: 'Marcar cada URL según',
      lensResponse: 'qué respondió el servidor',
      lensIssues: 'qué hay que arreglar',
      mapHelp: 'Las flechas mueven de una URL a otra; Re Pág y Av Pág, de una fila a otra. Intro abre la ficha de la URL.',
      fixTitle: 'Qué arreglar',
      urlsTitle: 'Todas las URL',
      urlsLede: 'Todas las URL del rastreo<span class="no-print">. Abre una para ver qué anotó el rastreador y qué páginas la enlazan</span>.<span class="print-only"> En papel solo salen las filas que se veían en pantalla: en <code>pages.csv</code> están todas.</span>',
      search: 'Buscar',
      answers: 'Respuesta del servidor',
      issues: 'Hallazgos',
      kinds: 'Tipo de URL',
      empty: 'Ninguna URL cumple estos filtros.',
      clear: 'Quitar los filtros',
      previous: 'Anterior',
      next: 'Siguiente',
      aboutTitle: 'El rastreo',
      aboutLede: 'De dónde salen los datos de este informe, para poder repetir el rastreo y comparar.',
      footTool: 'es un rastreador SEO de código abierto para la línea de comandos:',
      footOffline: 'Este informe es un solo archivo. Funciona sin conexión y no carga nada de la red.',
      close: 'Cerrar',
      openUrl: 'Abrir esta URL en otra pestaña',
      copyUrl: 'Copiar la URL',
    },
    /// What changes of it when only the URLs of a list or of the sitemaps were
    /// asked for: there are no clicks to order them by.
    namedHtml: {
      navMap: 'Mapa',
      mapTitle: 'Mapa de las URL',
      mapLede: 'Todas las URL que se han pedido, por orden de dirección. Cada marca es una URL<span class="no-print">: señálala para ver cuál es y púlsala para abrir todo lo que se sabe de ella</span>.',
      urlsLede: 'Todas las URL del rastreo<span class="no-print">. Abre una para ver qué anotó el rastreador</span>.<span class="print-only"> En papel solo salen las filas que se veían en pantalla: en <code>pages.csv</code> están todas.</span>',
    },
    pageLabels: {
      tally: 'Qué han encontrado las comprobaciones',
      sections: 'Apartados del informe',
      legend: 'Leyenda. Pulsa una marca para ver solo esas URL en el mapa',
      searchHint: 'Parte de una URL o de un title',
      tablePages: 'Páginas de la tabla de URL',
    },
    documentTitle: (host, tool) => `${host}: informe de ${tool}`,

    // ---------------------------------------------------------- vocabulary
    severity: {
      error: { title: 'Errores', about: 'Algo está roto para las personas o para los buscadores. Empieza por aquí.', count: (n) => count(n, 'error', 'errores'), noun: (n) => (n === 1 ? 'error' : 'errores') },
      warning: { title: 'Avisos', about: 'Es probable que perjudiquen. Merece la pena revisarlos.', count: (n) => count(n, 'aviso', 'avisos'), noun: (n) => (n === 1 ? 'aviso' : 'avisos') },
      notice: { title: 'Notas', about: 'Conviene saberlo. A menudo es intencionado.', count: (n) => count(n, 'nota', 'notas'), noun: (n) => (n === 1 ? 'nota' : 'notas') },
    },
    reasons: {
      200: 'OK', 201: 'Creada', 204: 'Sin contenido', 301: 'Redirección permanente', 302: 'Redirección temporal', 303: 'Redirección a otra URL',
      307: 'Redirección temporal', 308: 'Redirección permanente', 400: 'Petición incorrecta', 401: 'Pide identificarse', 403: 'Acceso prohibido',
      404: 'No encontrada', 410: 'Eliminada', 429: 'Demasiadas peticiones', 500: 'Error interno del servidor', 502: 'Puerta de enlace incorrecta',
      503: 'Servicio no disponible', 504: 'La puerta de enlace no responde',
    },
    blocked: 'Bloqueada por robots.txt',
    blockedShort: 'bloqueada',
    noAnswer: 'Sin respuesta',
    noAnswerShort: 'sin respuesta',
    notRequested: 'No se ha pedido',
    notRequestedShort: 'no pedida',
    errorAnswer: 'Error',
    kinds: { external: 'En otra web', page: 'Página', redirect: 'Redirección', url: 'URL', image: 'Imagen', stylesheet: 'Hoja CSS', script: 'Script', font: 'Fuente', pdf: 'PDF', file: 'Archivo' },
    kindAndType: (kind, type) => `${kind} (${type})`,
    redirectsTo: (target) => `Redirige a ${target}`,
    /** Why a URL cannot be indexed, by the value in the data. */
    why: {
      'blocked by robots.txt': 'bloqueada por robots.txt',
      redirect: 'redirige',
      'request failed': 'sin respuesta',
      'non-200 status': 'no responde 200',
      noindex: 'noindex',
      'unreadable answer': 'no se puede leer',
      canonicalised: 'canonical a otra URL',
      'meta refresh': 'meta refresh a otra URL',
    },
    yes: 'Sí',
    no: 'No',
    none: 'No hay',
    noTitle: 'Sin title',

    // ---------------------------------------------------------- masthead
    verdictErrors: (n, total) => `${num(n)} de ${urls(total)} ${n === 1 ? 'tiene' : 'tienen'} errores: empieza por ahí.`,
    verdictWarnings: (n, total) => `Sin errores. ${num(n)} de ${urls(total)} ${n === 1 ? 'tiene' : 'tienen'} avisos que conviene revisar.`,
    verdictClean: (total) => `Ni errores ni avisos en ${urls(total)}.`,
    verdictEmpty: 'No se ha rastreado ninguna URL.',
    lede: (tool, seed, s, broken, files, duration, named) => {
      const parts = [`${count(s.html_pages, 'página', 'páginas')} (${count(s.indexable_pages, 'indexable', 'indexables')})`];
      if (files > 0) parts.push(count(files, 'imagen u otro archivo', 'imágenes y otros archivos'));
      if (s.redirects) parts.push(count(s.redirects, 'redirección', 'redirecciones'));
      if (broken) parts.push(count(broken, 'URL rota', 'URL rotas'));
      if (s.blocked_by_robots) parts.push(`${count(s.blocked_by_robots, 'bloqueada', 'bloqueadas')} por robots.txt`);
      return (named
        ? `${tool} pidió solo las URL de ${named === 'list' ? 'una lista' : 'los sitemaps'}, sin seguir enlaces. Con sus redirecciones, ${urls(s.internal_urls)}: ${list(parts)}.`
        : `${tool} empezó en ${seed}, siguió todos los enlaces y encontró ${urls(s.internal_urls)}: ${list(parts)}.`)
        + (s.external_urls_checked ? ` También comprobó ${urls(s.external_urls_checked)} de otras webs.` : '')
        + ` El rastreo duró ${duration}.`;
    },
    truncated: (limit, named) => `El rastreo se detuvo al llegar a su límite de ${urls(limit)}. ${named === 'list' ? 'La lista tiene' : named ? 'Los sitemaps tienen' : 'La web tiene'} más URL de las que recoge este informe.`,
    interrupted: 'El rastreo se interrumpió antes de terminar. Este informe solo recoge las URL a las que había llegado.',
    onUrls: (n) => `en ${urls(n)}`,
    ofChecks: (n) => `de ${num(n)} comprobaciones`,
    foundNothing: 'sin hallazgos',

    // ---------------------------------------------------------- the map
    lenses: {
      response: {
        note: 'OK es una respuesta 200. Rota es un error 4xx o 5xx, o ninguna respuesta. Los cuadrados pequeños son imágenes y otros archivos.',
        quiet: 'todo OK',
        groups: {
          ok: { label: 'OK' },
          redirect: { label: 'Redirección', say: (n) => count(n, 'redirección', 'redirecciones') },
          broken: { label: 'Rota', say: (n) => count(n, 'rota', 'rotas') },
          blocked: { label: 'No pedida', say: (n) => count(n, 'no pedida', 'no pedidas') },
        },
      },
      issues: {
        note: 'Cada URL muestra lo más grave que se ha encontrado en ella. Los cuadrados pequeños son imágenes y otros archivos.',
        quiet: 'nada que arreglar',
        groups: {
          err: { label: 'Errores', say: (n) => `${num(n)} con errores` },
          warn: { label: 'Avisos', say: (n) => `${num(n)} con avisos` },
          note: { label: 'Solo notas', say: (n) => `${num(n)} solo con notas` },
          none: { label: 'Sin hallazgos' },
        },
      },
    },
    startPage: 'La página de inicio',
    startPageShort: 'Página de inicio',
    clicksFromStart: (n) => `A ${count(n, 'clic', 'clics')} de la página de inicio`,
    clicksUnit: (n) => (n === 1 ? 'clic' : 'clics'),
    unlinked: { name: 'En el sitemap, pero ninguna página las enlaza', short: 'Sin enlaces', unit: 'solo en el sitemap' },
    unlinkedVersions: { name: 'En el sitemap o en hreflang, pero ninguna página las enlaza', short: 'Sin enlaces', unit: 'sitemap o hreflang' },
    list: { name: 'Las URL de la lista y adonde redirigen', short: 'Lista', unit: 'sin seguir enlaces' },
    sitemap: { name: 'Las URL de los sitemaps y adonde redirigen', short: 'Sitemap', unit: 'sin seguir enlaces' },
    external: { name: 'En otras webs', short: 'Fuera', unit: 'otras webs' },
    rowLabel: (name, n) => `${name}: ${urls(n)}`,
    deeper: (clicks) => `A más de ${count(clicks, 'clic', 'clics')}. Los buscadores visitan menos las páginas tan alejadas.`,
    urls,
    shown: (n) => count(n, 'a la vista', 'a la vista'),
    onlyGroup: (label, n) => `Solo se ven las URL de «${label}»: ${num(n)}.`,
    onlyRule: (n, title) => `Solo se ${n === 1 ? 've la URL' : `ven las ${urls(n)}`} con este hallazgo: ${title}.`,
    showAll: 'Ver todas las URL',
    showingAll: 'Se vuelven a ver todas las URL.',

    // ---------------------------------------------------------- what to fix
    fixLede: (checks, found) => (found
      ? `Cada URL ha pasado por ${num(checks)} comprobaciones, y ${num(found)} de ellas ${found === 1 ? 'ha' : 'han'} encontrado algo. En cada una verás qué significa, por qué importa, cómo se arregla y en qué URL está.`
      : `Cada URL ha pasado por ${num(checks)} comprobaciones y ninguna ha encontrado nada.`),
    notRun: 'No se ha comprobado lo que necesita la web entera: páginas huérfanas, clics desde el inicio, pocos enlaces entrantes, páginas que faltan en el sitemap, páginas parecidas o con poco texto, qué responde una página que no existe, imágenes y archivos.',
    rulesOff: (n) => `${n === 1 ? 'Se desactivó' : 'Se desactivaron'} ${count(n, 'comprobación', 'comprobaciones')} para este rastreo: mira «El rastreo».`,
    findingsOn: (finds, n) => `${count(finds, 'hallazgo', 'hallazgos')}${n ? ` en ${urls(n)}` : ''}.`,
    allClean: { error: (n) => `Ninguno. Las ${num(n)} comprobaciones de errores no han encontrado nada.`, warning: (n) => `Ninguno. Las ${num(n)} comprobaciones de avisos no han encontrado nada.`, notice: (n) => `Ninguna. Las ${num(n)} comprobaciones de notas no han encontrado nada.` },
    allOff: 'Sin comprobar: todas las reglas de este tipo estaban desactivadas.',
    quietChecks: (n) => `${count(n, 'comprobación', 'comprobaciones')} sin hallazgos`,
    meaning: 'Qué significa',
    whyItMatters: 'Por qué importa',
    howToFix: 'Cómo se arregla',
    widespread: (n, pages) => `Está en ${n >= pages ? 'todas las páginas' : `${num(n)} de las ${num(pages)} páginas`}. Cuando algo se repite tanto suele tener una sola causa, en una plantilla o en la configuración del servidor: arréglalo ahí una vez.`,
    showOnMap: 'Ver en el mapa',
    listInTable: 'Ver en la tabla de URL',
    copyUrls: (n) => `Copiar ${n === 1 ? 'la URL' : `las ${urls(n)}`}`,
    showMore: (n) => `Ver ${num(n)} más`,
    shownOf: (n, total) => `Se ven ${num(n)} de ${num(total)}.`,
    allInCsvHtml: 'Están todas en <code>issues.csv</code>.',

    // ---------------------------------------------------------- all URLs
    columns: {
      url: { label: 'URL', asc: 'de la A a la Z', desc: 'de la Z a la A' },
      status: { label: 'Respuesta', asc: 'primero los códigos más bajos', desc: 'primero los códigos más altos' },
      depth: { label: 'Clics', asc: 'primero las más cercanas al inicio', desc: 'primero las más alejadas' },
      index: { label: 'Indexable', asc: 'primero las indexables', desc: 'primero las no indexables' },
      title: { label: 'Title', asc: 'de la A a la Z', desc: 'de la Z a la A' },
      issues: { label: 'Hallazgos', asc: 'primero las que menos tienen', desc: 'primero los más graves' },
      ms: { label: 'Tiempo', asc: 'primero las más rápidas', desc: 'primero las más lentas' },
      inl: { label: 'Enlaces entrantes', asc: 'primero las que menos tienen', desc: 'primero las que más tienen' },
    },
    sortable: 'Se puede ordenar',
    all: 'Todas',
    issueFilter: { any: 'Cualquiera', err: 'Con errores', warn: 'Con avisos', note: 'Con notas', none: 'Sin hallazgos', oneCheck: 'Una comprobación' },
    kindFilter: { all: 'Todas', page: 'Páginas', file: 'Imágenes y otros archivos', ext: 'En otras webs' },
    tableStatus: (n, total, from, to, column, order) =>
      `${n === total ? urls(n) : `${num(n)} de ${urls(total)} ${n === 1 ? 'cumple' : 'cumplen'} los filtros`}.`
      + (from ? ` Se ven de la ${num(from)} a la ${num(to)}.` : '')
      + ` Orden: ${column === 'URL' ? column : column.toLowerCase()}, ${order}.`,
    pageOf: (n, total) => `Página ${num(n)} de ${num(total)}`,

    // ---------------------------------------------------------- about this crawl
    about: {
      crawl: 'Datos del rastreo',
      startUrl: 'URL de inicio',
      started: 'Empezó',
      took: 'Duró',
      urlsFound: 'URL encontradas',
      urlsFoundValue: (inside, outside) => `${num(inside)} de esta web${outside ? `, y ${count(outside, 'comprobada', 'comprobadas')} en otras webs` : ''}`,
      ranToTheEnd: 'Llegó al final',
      stoppedAtLimit: (limit) => `No: se detuvo en el límite de ${urls(limit)}`,
      wasInterrupted: 'No: se interrumpió',
      settings: 'Ajustes',
      mode: 'Se pidieron',
      modes: { list: (n) => `Una lista de ${urls(n)}, sin seguir enlaces`, sitemap: () => 'Solo las URL de los sitemaps, sin seguir enlaces' },
      concurrency: 'Peticiones a la vez',
      delay: 'Pausa entre peticiones',
      maxPages: 'Límite de URL',
      maxDepth: 'Límite de profundidad',
      maxDepthValue: (n) => count(n, 'clic', 'clics'),
      timeout: 'Tiempo de espera',
      timeoutValue: (s) => `${num(s)}\u00a0s por petición`,
      robots: 'robots.txt',
      obeyed: 'Se obedece',
      ignored: 'Se ignora',
      sitemaps: 'Sitemaps',
      read: 'Se leen',
      notRead: 'No se leen',
      resources: 'CSS, scripts y fuentes',
      external: 'Otras webs',
      checked: 'Se comprueban',
      notChecked: 'No se comprueban',
      subdomains: 'Subdominios',
      crawled: 'Se rastrean',
      notCrawled: 'No se rastrean',
      include: 'Solo las URL que cumplan',
      exclude: 'Sin las URL que cumplan',
      noFilter: 'Sin filtro',
      userAgent: 'Se identificó como',
      access: 'Acceso',
      credentials: 'Con usuario y contraseña, que no se guardan aquí',
      headers: 'Cabeceras añadidas',
      headersOnlyHtml: (origin) => `Solo se envían a ${origin}; sus valores no se guardan aquí`,
      extract: 'Campos extraídos',
      limits: 'Límites cambiados',
      rulesOff: 'Comprobaciones desactivadas',
      files: 'robots.txt y sitemaps',
      noAnswer: 'sin respuesta',
      crawlDelay: (s) => `pide ${s} s entre peticiones`,
      sitemapIndex: (n) => `índice de ${count(n, 'sitemap', 'sitemaps')}`,
      urlsInSitemaps: 'URL en los sitemaps',
      howToRead: 'Cómo leer este informe',
      notes: (limits, named) => [
        'Las páginas se leen tal como las envía el servidor. No se ejecutan los scripts, así que no se ven los enlaces ni los textos que solo aparecen con JavaScript.',
        named ? 'Solo se han pedido las URL indicadas y aquellas a las que redirigen. Lo que dice este informe de los enlaces entre páginas cuenta solo las páginas que recoge, y no se ha comprobado lo que necesita la web entera.' : 'La profundidad de una URL es el menor número de clics desde la URL de inicio. Seguir una redirección no cuenta como clic.',
        !named && 'Las imágenes, las hojas CSS, los scripts y los demás archivos se piden para ver si responden. Solo se lee el contenido de las páginas HTML, y el de las hojas CSS para encontrar sus fuentes.',
        `Límites: un title debería tener entre ${limits.title[0]} y ${limits.title[1]} caracteres, y una meta description, entre ${limits.description[0]} y ${limits.description[1]}. Una respuesta es lenta a partir de ${count(limits.slow_ms / 1000, 'segundo', 'segundos')}${named ? '' : `, y una página está muy alejada a más de ${count(limits.deep_clicks, 'clic', 'clics')}`}.`,
        !named && 'La puntuación de enlace de una página dice cuánto apuntan a ella los enlaces de esta web. Sale solo de los enlaces de links.csv que cuentan para ella, con el método de PageRank: 1 es la página media de esta web y 2, el doble. No dice nada de los enlaces de otras webs ni de la posición en un buscador.',
        'No hay una puntuación global. Los errores son cosas rotas, los avisos es probable que perjudiquen y las notas a menudo son intencionadas: lo que cuenta es cuáles importan en esta web.',
      ].filter(Boolean),
      again: 'Repetir el rastreo',
      command: 'Este comando repite el rastreo:',
      needsListHtml: (file) => `Necesita la lista de URL en un archivo llamado <code>${file}</code>, una por línea, en la carpeta donde lo ejecutes.`,
      needsHeadersHtml: (file) => `Necesita las cabeceras en un archivo llamado <code>${file}</code>, una por línea y con sus valores, en la carpeta donde lo ejecutes.`,
      needsFileHtml: (file) => `El comando solo no basta. Necesita un archivo llamado <code>${file}</code> en la carpeta donde lo ejecutes, con estos ajustes:`,
      madeWithHtml: (tool, version, extracted) => `Hecho con ${tool} ${version}. Junto a este archivo, <code>pages.csv</code>, <code>links.csv</code>, ${extracted ? '<code>extracted.csv</code>, ' : ''}<code>issues.csv</code> y <code>crawl.json</code> tienen los mismos datos al completo, con los textos en inglés.`,
    },

    // ---------------------------------------------------------- the sheet of one URL
    sheet: {
      inTable: 'en la tabla',
      withFinding: 'con este hallazgo',
      inRow: 'en esta fila del mapa',
      position: (n, total, where) => `${num(n)} de ${num(total)} ${where}`,
      backTo: (path) => `Volver a ${path}`,
      findings: (n) => `${count(n, 'hallazgo', 'hallazgos')} en esta URL`,
      nothing: 'Nada que arreglar en esta URL',
      seeAll: (n) => `Ver las ${urls(n)} con este hallazgo`,
      answer: 'Respuesta',
      status: 'Estado',
      error: 'Error',
      contentType: 'Tipo de contenido',
      responseTime: 'Tiempo de respuesta',
      size: 'Tamaño',
      compression: 'Compresión',
      compressionValue: (how, size) => (size ? `${how}, ${size} por la red` : how),
      cache: 'Cache-Control',
      refresh: 'Meta refresh',
      refreshHtml: (seconds, to) => `${seconds ? `A los ${num(seconds)}\u00a0s` : 'Al momento'}, a ${to}`,
      reloads: (seconds) => (seconds ? `Se recarga cada ${num(seconds)}\u00a0s` : 'Se recarga sin parar'),
      redirectsTo: 'Redirige a:',
      loop: 'Vuelve a una URL ya visitada: es un bucle de redirecciones.',
      indexing: 'Indexación',
      indexable: 'Se puede indexar',
      notBecause: (why) => `No: ${why}`,
      notAPage: 'No es una página',
      robots: 'robots.txt',
      robotsForbids: 'No permite rastrear esta URL',
      robotsAllows: 'Permite rastrear esta URL',
      inSitemap: 'En el sitemap',
      canonical: 'Canonical',
      thisUrl: 'Esta URL',
      canonicalTags: (n) => `(${num(n)} etiquetas canonical)`,
      canonicalHeader: '(en la cabecera HTTP)',
      metaRobots: 'Meta robots',
      robotsHeader: 'X-Robots-Tag',
      versions: 'Versiones por idioma (hreflang)',
      firstVersions: (shown, total) => `Las ${num(shown)} primeras de ${num(total)} (están todas en crawl.json):`,
      noCode: 'sin código',
      notInCrawl: 'no está en este rastreo',
      /** 1 es el HTML, 2 la cabecera HTTP y 4 el sitemap: esto es su suma. */
      namedIn: (places) => `indicada en ${list(['el HTML', 'la cabecera HTTP', 'el sitemap'].filter((_, i) => places & (1 << i)))}`,
      namedBy: (shown, total) => (total > shown
        ? `Las ${num(shown)} primeras de las ${num(total)} páginas que la indican como versión (están todas en crawl.json):`
        : shown === 1 ? 'La página que la indica como versión:' : 'Las páginas que la indican como versión:'),
      content: 'Contenido',
      title: 'Title',
      titleTags: (n) => `(${num(n)} etiquetas title)`,
      description: 'Meta description',
      descriptionTags: (n) => `(${num(n)} meta descriptions)`,
      characters: (n) => `(${count(n, 'carácter', 'caracteres')})`,
      heading: 'Encabezado principal',
      headings: (n) => `(${num(n)} encabezados principales)`,
      subheadings: 'Subencabezados',
      subheadingsValue: (n) => count(n, 'encabezado de segundo nivel', 'encabezados de segundo nivel'),
      language: 'Idioma',
      notDeclared: 'Sin declarar',
      viewport: 'Viewport',
      set: 'Sí',
      notSet: 'Falta',
      words: 'Palabras',
      images: 'Imágenes',
      imagesValue: (n, missing) => `${num(n)}, ${missing ? `${num(missing)} sin atributo alt` : 'todas con atributo alt'}`,
      structuredData: 'Datos estructurados',
      jsonLd: (n, unreadable, unchecked) => [
        count(n, 'bloque JSON-LD', 'bloques JSON-LD'),
        unreadable && `${num(unreadable)} no se ${unreadable === 1 ? 'puede' : 'pueden'} leer`,
        unchecked && `${num(unchecked)} sin comprobar por su tamaño`,
      ].filter(Boolean).join(', '),
      structuredTypes: 'Tipos que contiene',
      openGraph: 'Open Graph',
      present: 'Sí',
      missing: 'Falta',
      insecure: 'Recursos por HTTP',
      extracted: 'Campos extraídos',
      tookTooLong: 'No se ha buscado: tardaba demasiado',
      valuesOf: (shown, total) => `(los ${num(shown)} primeros de ${num(total)}; están todos en extracted.csv)`,
      use: 'Uso',
      usedBy: 'Lo cargan',
      usedByOne: 'La página',
      usedByExample: 'Por ejemplo',
      namedInSheet: 'Lo pide',
      links: 'Enlaces',
      clicks: 'Clics desde el inicio',
      notLinked: 'Ninguna página la enlaza',
      linkedFrom: 'Enlazada desde',
      pages: (n) => count(n, 'página', 'páginas'),
      pagesHere: (n) => `${n ? count(n, 'página', 'páginas') : 'Ninguna página'} de este rastreo`,
      onlyRedirected: 'Ninguna página: se llega por una redirección',
      linkScore: 'Puntuación de enlace',
      linkScoreValue: (score) => `${twoDecimals.format(score)} (la página media tiene 1)`,
      linksOut: 'Enlaces salientes',
      linksOutValue: (inside, outside) => `${num(inside)} a esta web, ${num(outside)} a otras webs`,
      way: 'Uno de los caminos más cortos desde la página de inicio:',
      linking: (shown, total) => (total > shown
        ? `${shown === 1 ? 'Una' : `Las ${num(shown)} primeras`} de las ${num(total)} páginas que la enlazan (están todas en links.csv):`
        : shown === 1 ? 'La página que la enlaza:' : 'Las páginas que la enlazan:'),
      redirecting: (shown, total) => (total > shown
        ? `Las ${num(shown)} primeras de las ${urls(total)} que redirigen aquí (están todas en pages.csv):`
        : shown === 1 ? 'La URL que redirige aquí:' : 'Las URL que redirigen aquí:'),
      asImage: 'Como imagen',
      withTextHtml: (text) => `Con el texto «${text}»`,
      withNoText: 'Sin texto',
      nofollow: 'nofollow',
    },
    copied: (n) => (n === 1 ? 'Copiada' : `${urls(n)} copiadas`),
    cannotCopy: 'Aquí no se puede copiar',
  };
})();
