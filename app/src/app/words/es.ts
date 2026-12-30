// Las palabras de la aplicación en español. Son las mismas que en en.ts, donde se explica cómo van.
import type { AppWords } from './words';

const num = (n: number): string => n.toLocaleString('es-ES');
const count = (n: number, one: string, many = `${one}s`): string =>
  `${num(n)} ${n === 1 ? one : many}`;
const urls = (n: number): string => `${num(n)} URL`;

export const es: AppWords = {
  somethingWrong: 'Algo ha ido mal en esta página. Vuelve a cargarla.',
  skipToBox: 'Saltar a la casilla abierta',
  close: 'Cerrar',

  top: {
    sites: 'Sitios',
    settings: 'Ajustes',
    crawlAgain: 'Rastrear otra vez',
    pickCrawl: 'Rastreo',
    crawlingNow: 'Rastreando',
    notKept: 'Sin guardar',
    crawlName: (date, n, cut, note) =>
      `${date}, ${urls(n)}${cut ? ` (${cut === 'limit' ? 'límite' : 'detenido'})` : ''}${note ? `, ${note}` : ''}`,
    closedTitle: 'Crawlroad está cerrado.',
    closedText:
      'Lo que hay en esta página se puede seguir leyendo. Abre Crawlroad otra vez para continuar: esta página se dará cuenta.',
    closedLost: 'El rastreo que estaba en marcha se ha perdido: solo se escribe al terminar.',
    lostTitle: 'Crawlroad no responde.',
    lostText:
      'Puede que se haya cerrado. Lo que hay en esta página se puede seguir leyendo, y lo sigue intentando.',
    outTitle: 'Esta página no está conectada.',
    outText:
      'Está abierto otra vez, pero esta página es del que se cerró. Ve a la página que ha abierto, o ejecuta `crawlroad ui` otra vez.',
    connect: 'Intentar conectar',
    connected: 'Conectado otra vez.',
    closedFirst: 'Crawlroad está cerrado: ábrelo otra vez para hacer esto.',
  },

  door: {
    entering: 'Conectando con Crawlroad',
    title: 'Esta página no está conectada con Crawlroad',
    nobody: 'Crawlroad no responde. Lo más probable es que esté cerrado.',
    how: 'Cómo se abre',
    steps: [
      'Si Crawlroad está cerrado, ábrelo: en una terminal, `crawlroad ui`.',
      'Si está abierto, ejecuta `crawlroad ui` otra vez: abre otra página del mismo programa.',
    ],
    safe: 'Tus rastreos están en su carpeta, pase lo que pase con esta página.',
    tryAgain: 'Probar otra vez',
  },

  home: {
    title: '¿Qué sitio?',
    address: 'Dirección del sitio',
    crawl: 'Rastrear',
    change: 'Cambiar esto',
    fold: 'Plegar las opciones',
    starting: 'Empezando…',
    waits: (site) => `Empezará cuando termine ${site}, si esta página sigue abierta.`,
    wrongScheme: (scheme) =>
      `Crawlroad lee sitios web. La dirección tiene que empezar por https:// o http://, no por ${scheme}//.`,
    notAnAddress: (text) =>
      `«${text}» no es la dirección de un sitio. Debería ser como example.com o https://example.com/tienda/.`,
    wrongLine: (n) => `Línea ${n}: `,
    between: (least, most) => ` Va de ${num(least)} a ${num(most)}.`,
    ahead: 'Qué va a pasar',
    aheadSteps: (checks) => [
      {
        title: 'Pide las páginas, una a una',
        text: 'Lee robots.txt y el sitemap, y después sigue todos los enlaces. Lo ves mientras pasa, y puedes pararlo.',
      },
      {
        title: `Hace ${checks} comprobaciones`,
        text: 'Enlaces rotos, títulos, redirecciones, lo que los buscadores pueden indexar. Cada problema dice qué significa, por qué importa y cómo se arregla.',
      },
      {
        title: 'La próxima vez, dice qué ha cambiado',
        text: 'Rastrea el sitio otra vez después de los arreglos: qué se ha resuelto y qué es nuevo.',
      },
      {
        title: 'Entregas un informe',
        text: 'Un solo archivo que se abre en cualquier sitio, en español o en inglés, y los datos para una hoja de cálculo.',
      },
    ],
    stays: (folder) =>
      `Todo se queda en este equipo, en \`${folder}\`. Crawlroad no tiene cuentas y no envía nada a nadie: solo habla con el sitio que rastreas.`,
    repeat: {
      list: 'Ese rastreo fue de una lista de direcciones, y la lista no se guarda. Vuelve a escribirla para repetirlo.',
      password:
        'Ese rastreo usó un usuario o una contraseña, que nunca se guardan. Vuelve a escribirlos.',
      headers: (names) =>
        `Ese rastreo envió estas cabeceras, y sus valores nunca se guardan: ${names}. Vuelve a escribirlas.`,
      config:
        'Ese rastreo usó un `crawlroad.toml` que no está en la carpeta de este sitio. Sin él, las comprobaciones no serán las mismas.',
    },
  },

  options: {
    summary: {
      what: {
        site: 'El sitio entero',
        list: 'Solo las direcciones de una lista',
        sitemap: 'Solo las direcciones del sitemap',
      },
      upTo: (n) => `hasta ${urls(n)}`,
      atOnce: (n) => `${count(n, 'petición', 'peticiones')} a la vez`,
      gentle: 'una petición cada medio segundo',
      own: (n, ms) => `${num(n)} a la vez, cada ${num(ms)} ms`,
      only: (text) => `solo lo que contiene «${text}»`,
      skip: (text) => `sin lo que contiene «${text}»`,
      patterns: 'con los patrones exactos de ese rastreo',
      subdomains: 'con sus subdominios',
      depth: (n) => `hasta ${count(n, 'clic')}`,
      robots: 'Respeta robots.txt.',
      noRobots: 'No hace caso de robots.txt.',
      also: (what) => ` Comprueba también ${what}.`,
      resources: 'CSS, scripts y fuentes',
      external: 'enlaces a otros sitios',
      and: ' y ',
    },
    what: 'Qué se rastrea',
    site: 'El sitio entero',
    siteText: 'Desde esta dirección, siguiendo todos los enlaces.',
    sitemap: 'Solo el sitemap',
    sitemapText: 'Lo que el sitio dice que tiene, sin seguir enlaces.',
    list: 'Una lista de direcciones',
    listText: 'Pégalas, una por línea.',
    listLabel: 'Direcciones, una por línea',
    notWhole: 'Las comprobaciones que necesitan el sitio entero no se hacen.',
    howFar: 'Hasta dónde',
    maxUrls: 'Parar al llegar a este número de URL',
    depth: 'Clics desde el inicio',
    noLimit: 'sin límite',
    only: 'Solo direcciones que contengan',
    skip: 'Dejar fuera las que contengan',
    patterns: 'Patrones exactos de ese rastreo',
    patternsText: (include, exclude) =>
      [include && `Solo: ${include}`, exclude && `Fuera: ${exclude}`].filter(Boolean).join('. '),
    forgetPatterns: 'No usarlos',
    subdomains: 'Incluir subdominios',
    howFast: 'A qué ritmo',
    normal: 'Normal',
    normalText: (n) => `${count(n, 'petición', 'peticiones')} a la vez.`,
    gentle: 'Suave',
    gentleText: 'Una cada medio segundo, para un servidor pequeño.',
    own: 'A tu medida',
    atOnce: 'A la vez',
    pause: 'Pausa, en ms',
    timeout: 'Espera por cada respuesta, en segundos',
    whatElse: 'Qué más se comprueba',
    resources: 'CSS, scripts y fuentes',
    resourcesText: 'Que responden, y cómo se guardan en caché.',
    external: 'Enlaces a otros sitios',
    externalText: 'Una petición a cada uno, para ver que responde.',
    robots: 'Respetar robots.txt',
    robotsText: 'Desactívalo solo en tu propio sitio.',
    userAgent: 'Cómo dice quién es',
    userAgentText:
      'Vacío, dice que es Crawlroad. Algunos servidores solo dejan entrar a nombres conocidos.',
    private: 'Un sitio que no es público',
    user: 'Usuario',
    password: 'Contraseña',
    headers: 'Cabeceras, una por línea',
    secret:
      'Se envían solo a este sitio y nunca se escriben en el disco: el siguiente rastreo los vuelve a pedir.',
    file: 'Para este sitio, en un archivo',
    fileText:
      'Los límites de las comprobaciones, las que están apagadas y los campos que se extraen están en un archivo que se llama `crawlroad.toml`. Lo usan todos los rastreos del sitio, si está en esta carpeta:',
    fileRead: 'Este sitio tiene uno, y se va a usar.',
    command: 'Lo mismo en la línea de comandos:',
    commandFile: 'Con estos ajustes en `crawlroad.toml`:',
  },

  live: {
    answered: (n) => (n === 1 ? 'URL respondida' : 'URL respondidas'),
    phase: {
      start: 'Leyendo robots.txt y el sitemap',
      pages: 'Siguiendo los enlaces',
      named: 'Pidiendo las direcciones',
      unlinked: 'Pidiendo lo que solo está en el sitemap',
      resources: 'Pidiendo el CSS, los scripts y las fuentes',
      checks: 'Haciendo las comprobaciones y guardando el rastreo',
      end: 'Terminado',
      stopping: 'Parando',
    },
    atLeast: (n) => `quedan al menos ${num(n)}`,
    nothingLeft: 'no queda nada que conozca',
    soFar: (n, left) => `${urls(n)} por ahora, quedan al menos ${num(left)}.`,
    stop: 'Parar',
    title: (site) => `Rastreando ${site}`,
    crawling: (site) => `Rastreando ${site}.`,
    wait: (seconds) =>
      `Si el servidor no responde en ${count(seconds, 'segundo')}, Crawlroad deja de esperar.`,
    mapText: 'Cada marca es una URL, en la fila de los clics que hacen falta para llegar.',
    mapTextNamed: 'Cada marca es una URL, en el orden en que responden.',
    lastAnswers: 'Últimas respuestas',
    running: 'en marcha',
    soFarOnly: 'las que hay hasta ahora',
    asItArrives: 'Según llega',
    whenItEnds: 'Al terminar',
    checks: 'comprobaciones',
    checksText:
      'Necesitan ver cómo se enlazan las páginas, así que esperan a que termine el rastreo. Los problemas saldrán aquí.',
    handOver: 'cuando termine',
    watch: (site) => `Ver el rastreo de ${site}`,
    chip: 'rastreando',
    oneWaiting: ', uno en espera',
    finished: 'terminado',
    failed: 'no se ha podido rastrear',
    stillRunning:
      'El rastreo sigue en marcha: los problemas de esta URL y los enlaces que llevan a ella saldrán cuando termine.',
    done: (errors, warnings, notices) => `Rastreo terminado: ${errors}, ${warnings}, ${notices}.`,
    thrownAway: 'Rastreo parado. No se ha guardado nada.',
    lost: 'Crawlroad se cerró en mitad de un rastreo, y ese rastreo se ha perdido: solo se escribe al terminar.',
    waitingFor: (site) => `Esperando su turno: ${site}.`,
    doNotWait: 'No rastrearlo',
    watchIt: 'Verlo',
    now: 'Rastreando ahora',
  },

  stop: {
    title: '¿Parar el rastreo?',
    text: 'Crawlroad hace las comprobaciones sobre lo que ha pedido hasta ahora, y guarda el rastreo.',
    more: 'No se puede seguir más tarde desde donde paró. Las comprobaciones que necesitan el sitio entero, como las páginas a las que nadie enlaza, no se hacen.',
    goOn: 'Seguir rastreando',
    keep: 'Parar y guardarlo',
    throwAway: 'Parar y tirarlo',
  },

  shut: {
    strip: 'no ha empezado',
    nothing: 'Aquí no hay nada porque no se ha leído ninguna página.',
    whatToTry: 'Qué se puede probar',
    again: 'Probar otra vez',
    change: 'Cambiar la dirección o las opciones',
    exact: 'El error exacto',
    notKept: 'Este intento no se guarda con los rastreos.',
    failed: (site) => `El rastreo de ${site} no ha podido terminar`,
    failedNotKept: 'No se ha guardado nada.',
    openInBrowser:
      'Abre la dirección en el navegador: si ahí tampoco se abre, el sitio está caído.',
    no_such_domain: {
      title: (site) => `No hay ningún sitio en ${site}`,
      text: 'El nombre no lleva a ningún servidor.',
      todo: [
        'Mira cómo está escrita la dirección.',
        'Si el dominio es nuevo, puede tardar unas horas en funcionar en todas partes.',
        'Comprueba que este equipo tiene conexión a internet.',
      ],
    },
    refused: {
      title: (site) => `${site} no responde`,
      text: 'En esa dirección hay un equipo, pero ningún servidor web contesta.',
      todo: ['Si es un sitio de pruebas de tu equipo, arráncalo y comprueba el número del puerto.'],
    },
    timed_out: {
      title: (site) => `${site} tarda demasiado en responder`,
      text: (seconds) => `Crawlroad ha esperado ${count(seconds, 'segundo')} y no ha llegado nada.`,
      todo: [
        'Prueba otra vez dentro de unos minutos: puede que el servidor esté ocupado.',
        'Si el sitio es lento, dale más tiempo en las opciones, en «A qué ritmo».',
        'Algunas protecciones dejan a los robots sin respuesta. Quien lleve el servidor puede dejar entrar a Crawlroad.',
      ],
    },
    cut: {
      title: (site) => `${site} ha cortado la respuesta a medias`,
      text: 'La primera página empezó a llegar y no llegó hasta el final.',
      todo: ['Prueba otra vez: puede haber sido un momento de la conexión.'],
    },
    no_answer: {
      title: (site) => `${site} no responde`,
      text: 'La conexión falló antes de que llegara la primera página.',
      todo: ['Comprueba que este equipo tiene conexión a internet.'],
    },
    certificate: {
      title: (site) => `El certificado de ${site} no es válido`,
      text: 'Ha caducado, o es de otro sitio, o nadie se fía de él. Los navegadores también detienen a sus visitantes, y eso es lo primero que hay que arreglar.',
      todo: [
        'Abre la dirección en el navegador: el candado dice qué le pasa al certificado.',
        'Si es un sitio de pruebas, prueba con http:// al principio de la dirección.',
      ],
    },
    status: {
      title: (site) => `${site} no deja entrar a Crawlroad`,
      text: (status) =>
        `Responde ${status} a la primera página. Muchos sitios lo hacen con todos los robots que no conocen.`,
      todo: [
        'Pide a quien lleve el servidor o su protección (Cloudflare, por ejemplo) que deje entrar a este nombre:',
        'Si el sitio pide contraseña, escríbela en las opciones.',
      ],
      note: 'Crawlroad siempre dice quién es y no busca la manera de saltarse un bloqueo.',
    },
    error: {
      title: (site) => `La primera página de ${site} no funciona`,
      text: (status) => `Responde ${status}, y sin ella no hay nada que seguir.`,
      todo: [
        'Mira cómo está escrita la dirección.',
        'Si el sitio está caído, prueba otra vez cuando funcione.',
      ],
    },
    robots: {
      title: (site) => `${site} pide a los robots que no lo rastreen`,
      text: 'Su robots.txt prohíbe esta página, y Crawlroad lo respeta. Si este es el sitio de verdad, los buscadores tampoco pueden leerlo, y eso es lo primero que hay que arreglar.',
      todo: [
        'Si la línea está ahí por error, quítala de robots.txt: `Disallow: /`',
        'Si es tu sitio y está cerrado a propósito, una copia de pruebas por ejemplo, desactiva «Respetar robots.txt» en las opciones.',
      ],
    },
    elsewhere: {
      title: (site) => `${site} lleva a otro sitio`,
      text: (to) => `La primera página redirige a ${to}, y un rastreo es de un solo sitio.`,
      todo: ['Si ese es el sitio que quieres, rastrea ese.'],
      crawl: (site) => `Rastrear ${site}`,
    },
    not_a_page: {
      title: 'En esta dirección no hay una página web',
      text: 'Responde, pero con un archivo o con algo que no es HTML, y no hay enlaces que seguir.',
      todo: ['Empieza por la primera página del sitio.'],
    },
  },

  strip: {
    label: 'El rastreo, casilla a casilla',
    crawl: 'El rastreo',
    map: 'mapa de profundidad',
    namedMap: 'mapa de las URL',
    onUrls: (n, pages) => (pages ? `${num(n)} en ${urls(pages)}` : num(n)),
    lookedAt: 'visto',
    none: 'Ningún problema en esta ruta.',
    otherChecks: 'Las otras comprobaciones',
    quiet: 'No han encontrado nada',
    notRun: 'No se han hecho',
    notRunText: 'necesitan el sitio entero',
    notRunOther: 'aquí no tenían qué mirar',
    back: 'La tira',
    boxOf: (n, total) => `Casilla ${num(n)} de ${num(total)}`,
    urls: 'buscar y filtrar',
    changes: 'Qué ha cambiado',
    since: (date) => `páginas indexables, desde ${date}`,
    compare: 'compáralo con otro rastreo',
    fresh: (n) => count(n, 'nuevo'),
    finish: 'Entregarlo',
    finishText: 'informe y archivos',
  },

  crawl: {
    reading: 'Leyendo el rastreo',
    gone: 'Este rastreo no está aquí',
    cannotRead: 'Este rastreo no se puede leer',
    toSites: 'Ir a los sitios',
    limitTitle: (n) => `Paró en su límite de ${urls(n)}.`,
    limitText: 'El sitio tiene más, y nadie las ha mirado.',
    higherLimit: 'Rastrear otra vez con un límite más alto',
    stoppedTitle: (n) => `Lo paraste con ${urls(n)}.`,
    stoppedText: 'Lo que hay aquí es correcto, pero no es el sitio entero.',
    crawlWhole: 'Rastrearlo entero',
    clean:
      'Las comprobaciones no han encontrado nada. Queda entregar el informe, o rastrearlo otra vez después del próximo cambio.',
    seeChecks: (n) => `Ver las ${num(n)} comprobaciones`,
    first: 'Empezar por el primer problema',
    next: 'Seguir con el siguiente problema',
    answers: 'Respuestas',
    problems: 'Problemas',
    made: 'Cómo se hizo este rastreo',
  },

  problem: {
    on: (n) => (n ? `En ${urls(n)}.` : 'En el sitio en conjunto.'),
    explain: 'Qué es y cómo se arregla',
    copyTask: 'Copiar como tarea',
    taskCopied: 'Copiado: qué es, cómo se arregla y las URL.',
    onMap: 'Ver en el mapa',
    inTable: 'Ver en la tabla',
    since: (date, fresh, solved) =>
      `Desde ${date}: ${[fresh && count(fresh, 'nuevo'), solved && count(solved, 'resuelto')].filter(Boolean).join(', ')}.`,
    fresh: 'nuevo',
    previousBox: 'Casilla anterior',
    nextBox: 'Casilla siguiente',
    looked: 'Visto, siguiente',
    lookAgain: 'Volver a dejarlo pendiente',
    left: (n) => (n ? `Quedan ${num(n)}.` : 'Era el último.'),
    leftAgain: 'Pendiente otra vez.',
    gone: 'Este rastreo no tiene este problema',
    quietText: 'Se han hecho sobre todas las URL de este rastreo y todo estaba en orden.',
    notRunTitle: (n) =>
      n === 1 ? '1 comprobación no se ha hecho' : `${num(n)} comprobaciones no se han hecho`,
    notRunCut: 'Solo aciertan con el sitio entero delante, y este rastreo se quedó a medias.',
    notRunNamed:
      'Solo aciertan con el sitio entero delante, y este rastreo solo pidió algunas direcciones.',
    notRunOther:
      'Lo que miran no estaba en este rastreo, como un sitemap, o no se pidió, como los enlaces a otros sitios.',
    notRunOff: 'Algunas están apagadas en el `crawlroad.toml` de este sitio.',
  },

  sites: {
    title: 'Tus sitios',
    sites: (n) => count(n, 'sitio'),
    crawls: (n) => count(n, 'rastreo'),
    cutShort: ', a medias',
    lookedAt: (n, total) =>
      `${num(n)} de ${count(total, 'problema')} ${total === 1 ? 'visto' : 'vistos'}`,
    crawlAgain: (site) => `Rastrear otra vez ${site}`,
    order: 'Orden',
    orders: {
      last: 'Los últimos rastreados',
      errors: 'Los que tienen más errores',
      name: 'Por nombre',
    },
    noneCalled: 'Ningún sitio se llama así.',
    crawlsOf: (site) => `Rastreos de ${site}`,
    crawl: 'Rastreo',
    urls: () => 'URL',
    problems: 'Problemas',
    took: 'Duró',
    onDisk: 'En el disco',
    actions: 'Acciones',
    atLimit: (n) => `Paró en su límite de ${num(n)}.`,
    byHand: 'Detenido a mano.',
    addNote: 'Añadir una nota',
    addNoteTo: (crawl) => `Añadir una nota a ${crawl}`,
    changeNote: 'Cambiar',
    changeNoteOf: (crawl) => `Cambiar la nota de ${crawl}`,
    whatChanged: 'Qué cambió',
    whatChangedIn: (crawl) => `Qué cambió en ${crawl}`,
    delete: 'Borrar',
    deleteOne: (crawl) => `Borrar ${crawl}`,
    add: 'Añadir un rastreo de la línea de comandos',
    adding: 'Añadiéndolo…',
    added: 'Añadido a tus sitios.',
    tooLarge: (size) => `Ese archivo es demasiado grande: el máximo es ${size}.`,
    pending: (n) => `Leyendo ${count(n, 'rastreo')} que se han copiado a la carpeta…`,
    unreadable: (n) =>
      n === 1
        ? 'Hay una carpeta con un rastreo que no se puede leer. Nadie la ha tocado.'
        : `Hay ${num(n)} carpetas con rastreos que no se pueden leer. Nadie las ha tocado.`,
  },

  note: {
    title: 'Una nota para este rastreo',
    label: 'Para reconocerlo más adelante',
    example: 'Antes del rediseño',
    leave: 'Dejarlo como estaba',
    save: 'Guardar la nota',
  },

  delete: {
    title: '¿Borrar este rastreo?',
    text: (size) =>
      `Ocupa ${size}. Va a la papelera, así que todavía se puede recuperar desde allí.`,
    only: 'Es el único rastreo de este sitio: no habrá con qué comparar el siguiente.',
    keep: 'Conservarlo',
    yes: 'Borrar el rastreo',
    done: 'Rastreo borrado. Está en la papelera.',
    foreverTitle: '¿Borrarlo para siempre?',
    foreverYes: 'Borrarlo para siempre',
    foreverDone: 'Rastreo borrado para siempre.',
  },

  quit: {
    title: '¿Salir con un rastreo en marcha?',
    text: (site) =>
      `El rastreo de ${site} solo se escribe al terminar. Crawlroad puede hacer las comprobaciones sobre lo que ha pedido hasta ahora, guardarlo y después cerrarse.`,
    goOn: 'Seguir rastreando',
    keep: 'Guardarlo y salir',
    lose: 'Salir y perderlo',
    closing: 'Crawlroad se cierra cuando haya guardado el rastreo.',
    kept: 'El rastreo está guardado. Abre Crawlroad otra vez para verlo.',
  },

  table: {
    filters: 'Filtros de la tabla',
    columns: 'Columnas',
    onScreen: 'Columnas a la vista',
    extra: {
      size: {
        label: 'Tamaño',
        asc: 'las más pequeñas primero',
        desc: 'las más grandes primero',
      },
      words: { label: 'Palabras', asc: 'de menos a más', desc: 'de más a menos' },
      score: { label: 'Valor', asc: 'de menos a más', desc: 'de más a menos' },
      desc: { label: 'Descripción', asc: 'de la A a la Z', desc: 'de la Z a la A' },
      type: { label: 'Tipo', asc: 'de la A a la Z', desc: 'de la Z a la A' },
    },
    shown: (n, total) => (n === total ? urls(total) : `${num(n)} de ${urls(total)}`),
    sortedBy: (column, how) => `por ${column}, ${how}`,
    asTheyCame: 'en el orden en que llegaron',
    more: (n) =>
      `${n === 1 ? 'Ha llegado' : 'Han llegado'} ${num(n)} más: ${n === 1 ? 'verla' : 'verlas'}`,
    save: 'Guardar esta lista en CSV',
    fileName: 'lista',
    help: 'Las flechas arriba y abajo cambian de fila. Intro abre la ficha de la URL.',
    milliseconds: 'Tiempo (ms)',
    bytes: 'Tamaño (bytes)',
  },

  changes: {
    title: 'Qué ha cambiado',
    with: 'Comparado con',
    choose: 'Elige un rastreo',
    chooseText: 'Elige con qué rastreo se compara este.',
    reading: 'Comparando los dos rastreos',
    cannot: 'No se pueden comparar',
    openReport: 'Abrir el informe de cambios',
    fresh: 'Lo nuevo',
    solved: 'Lo resuelto',
    pages: 'Páginas que se pueden indexar',
    seeAll: (n) => `Ver las ${num(n)}`,
    seeProblems: (n) => `Ver los ${count(n, 'problema')}`,
    fewer: 'Ver menos',
    inSheet: 'Qué cambió',
  },

  finish: {
    title: 'Entregarlo',
    left: (n, total) =>
      `${n === 1 ? 'Queda' : 'Quedan'} ${count(n, 'problema')} de ${num(total)} por mirar.`,
    lookFirst: 'Mirar el primero',
    allLooked: 'Has mirado todos los problemas.',
    toSend: 'Para enviar',
    language: 'Idioma de los informes',
    toSendText:
      'Cada uno es un solo archivo: adjúntalo a un mensaje y se abre en cualquier navegador, sin Crawlroad y sin conexión.',
    open: 'Abrir',
    save: 'Guardar',
    openFile: (name) => `Abrir ${name}`,
    saveFile: (name) => `Guardar ${name}`,
    report: 'Informe del rastreo',
    reportText: (errors, warnings, notices) =>
      `${errors}, ${warnings} y ${notices}, explicados, con el mapa y todas las URL.`,
    changes: 'Informe de lo que ha cambiado',
    changesText: (date) => `Desde ${date}: qué se ha resuelto y qué es nuevo.`,
    spreadsheet: 'Para una hoja de cálculo',
    issues: 'Problemas',
    issuesText: 'Una fila por cada problema en cada URL.',
    pages: 'URL',
    pagesText: 'Una fila por URL, con todo lo que se sabe de ella.',
    links: 'Enlaces',
    linksText: 'Una fila por enlace: desde dónde, hacia dónde y con qué texto.',
    extracted: 'Campos extraídos',
    changesTable: 'Lo que ha cambiado',
    changesTableText: 'Una fila por cada cambio desde el rastreo anterior.',
    saveAll: 'Guardar todo en una carpeta',
    saving: (n, total) => `Guardando ${num(n)} de ${num(total)}…`,
    savedAll: (n, folder) =>
      `${count(n, 'archivo')} ${n === 1 ? 'guardado' : 'guardados'} en ${folder}.`,
    machines: 'Para las máquinas',
    sitemap: 'Sitemap',
    sitemapText: (n) =>
      n === 1
        ? 'La página que se puede indexar, lista para subir.'
        : `Las ${num(n)} páginas que se pueden indexar, listas para subir.`,
    sitemapCut: 'No sale de un rastreo a medias: faltarían páginas.',
    sitemapNamed: 'No sale de un rastreo de una lista o de un sitemap: faltarían páginas.',
    sitemapEmpty: 'No hay ninguna página que se pueda indexar.',
    sitemapLarge: (n) =>
      `Sus ${count(n, 'página')} no caben en un archivo. En la línea de comandos, \`--save-sitemap\` hace varios.`,
    crawl: 'El rastreo completo',
    crawlText: 'Lo que guarda Crawlroad. Otra copia de Crawlroad lo puede abrir.',
  },

  settings: {
    title: 'Ajustes',
    language: 'Idioma',
    languageText: 'De la aplicación. Cada informe pregunta por el suyo.',
    appearance: 'Aspecto',
    likeComputer: 'Como el equipo',
    light: 'Claro',
    dark: 'Oscuro',
    done: 'Hecho',
    folder: 'Dónde se guardan los rastreos',
    folderText: (n, size) =>
      `${count(n, 'rastreo')}, ${size}. Nada de esta carpeta sale del equipo, y Crawlroad no borra nada por su cuenta.`,
    openFolder: 'Abrir la carpeta',
    otherFolder: 'Para usar otra carpeta, cierra Crawlroad y ábrelo con `crawlroad ui --folder`.',
    program: 'Cerrar esta página no cierra el programa. Esto sí:',
    quit: 'Salir de Crawlroad',
  },
};
