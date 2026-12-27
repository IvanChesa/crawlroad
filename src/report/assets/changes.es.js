// The words of the change report in Spanish: see changes.en.js.
const TEXT = (() => {
  'use strict';
  const whole = new Intl.NumberFormat('es');
  const oneDecimal = new Intl.NumberFormat('es', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const num = (x) => whole.format(x);
  const count = (x, one, many) => `${num(x)} ${x === 1 ? one : many}`;
  const pages = (n) => count(n, 'página', 'páginas');
  const urls = (n) => count(n, 'URL', 'URL');
  // "y" becomes "e" before the sound of an i.
  const and = (word) => (/^h?i(?!e)/i.test(word) ? 'e' : 'y');
  const list = (parts) => (parts.length < 2 ? parts.join('') : `${parts.slice(0, -1).join(', ')} ${and(parts.at(-1))} ${parts.at(-1)}`);
  const MONTHS = ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'];
  const SEVERITY = { error: ['error', 'errores'], warning: ['aviso', 'avisos'], notice: ['nota', 'notas'] };

  return {
    lang: 'es',
    num,
    urls,
    pages,
    list,
    ms: (v) => (v >= 1000 ? `${oneDecimal.format(v / 1000)}\u00a0s` : `${v}\u00a0ms`),
    duration: (s) =>
      s < 60 ? `${s < 10 ? oneDecimal.format(s) : Math.round(s)}\u00a0s`
      : s < 3600 ? `${Math.floor(s / 60)}\u00a0min ${Math.floor(s % 60)}\u00a0s`
      : `${Math.floor(s / 3600)}\u00a0h ${Math.floor((s % 3600) / 60)}\u00a0min`,
    date: (d) => `${d.day} de ${MONTHS[d.month - 1]} de ${d.year}, ${d.time}${d.zone ? ` (${d.zone})` : ''}`,
    fromTo: (from, to) => `Del ${from} al ${to}`,

    pageHtml: {
      skip: 'Saltar al informe',
      brand: 'Informe de cambios de <b>{tool}</b>',
      titlePrefix: 'Qué ha cambiado en ',
      navPages: 'Páginas',
      navProblems: 'Problemas',
      navChanges: 'Los cambios',
      navAbout: 'Los rastreos',
      pagesTitle: 'Páginas que se pueden indexar',
      problemsTitle: 'Problemas',
      changesTitle: 'Todos los cambios',
      search: 'Buscar',
      show: 'Mostrar',
      fieldFilter: 'Qué ha cambiado',
      empty: 'Ninguna URL cumple estos filtros.',
      clear: 'Quitar los filtros',
      onPaper: 'Esta tabla no se imprime. Está en el archivo, con buscador y filtros, y en <code>changes.csv</code>.',
      previous: 'Anterior',
      next: 'Siguiente',
      aboutTitle: 'Los dos rastreos',
      aboutLede: 'Cuáles son, cómo se hicieron y qué cuenta como un cambio.',
      footTool: 'es un rastreador SEO de código abierto para la línea de comandos:',
      footOffline: 'Este informe es un solo archivo. Funciona sin conexión y no carga nada de la red.',
      close: 'Cerrar',
      openUrl: 'Abrir esta URL en otra pestaña',
      copyUrl: 'Copiar la URL',
    },
    pageLabels: {
      sections: 'Apartados del informe',
      tablePages: 'Páginas de la tabla de cambios',
      searchHint: 'Parte de una URL o de un title',
    },
    documentTitle: (host) => `${host}: qué ha cambiado`,

    // ---------------------------------------------------------- masthead
    firstTitle: 'Mira primero',
    farTitle: 'Los dos rastreos no miraron la web de la misma manera',
    scoreCaption: 'Problemas encontrados, por gravedad',
    scoreHeads: ['Nuevos', 'Resueltos', 'Siguen ahí'],
    scoreCell: (n, sev, column) => {
      const one = n === 1, feminine = sev === 'notice';
      const how = feminine ? [['nueva', 'nuevas'], ['resuelta', 'resueltas']] : [['nuevo', 'nuevos'], ['resuelto', 'resueltos']];
      return ` ${SEVERITY[sev][one ? 0 : 1]} ${column === 2 ? (one ? 'que sigue ahí' : 'que siguen ahí') : how[column][one ? 0 : 1]}`;
    },
    severity: {
      error: { one: 'error', title: 'Errores' },
      warning: { one: 'aviso', title: 'Avisos' },
      notice: { one: 'nota', title: 'Notas' },
    },
    sev: (n, sev) => count(n, ...SEVERITY[sev]),

    // ---------------------------------------------------------- the road
    roadLede: 'Se lee hacia abajo, del primer rastreo al segundo. Una página sale de la carretera cuando los buscadores ya no la pueden indexar, y entra cuando sí pueden.',
    roadLedeStill: 'Ninguna página ha salido de la carretera y ninguna ha entrado.',
    total: (n) => `total ${num(n)}`,
    startCount: (n) => (n === 1 ? 'página' : 'páginas'),
    startText: (n, side) => `El primer rastreo encontró ${urls(n)}.${side}`,
    endText: (n, side) => `El segundo rastreo encontró ${urls(n)}.${side}`,
    cutNote: (limit) => (limit ? ` Se paró en su límite de ${urls(limit)}.` : ' Se interrumpió.'),
    startTitle: (n) => `${pages(n)} se ${n === 1 ? 'podía' : 'podían'} indexar`,
    endTitle: (n) => `${pages(n)} se ${n === 1 ? 'puede' : 'pueden'} indexar`,
    changedTitle: (n) => `${pages(n)} ${n === 1 ? 'sigue' : 'siguen'} ahí, con algo cambiado`,
    changedParts: (parts) => `Ha cambiado: ${list(parts)}.`,
    straightTitle: (n) => `${pages(n)} ${n === 1 ? 'siguió' : 'siguieron'} recto`,
    straightText: 'La misma respuesta, title, descripción, encabezado principal y canonical que antes.',
    fields: {
      status: (n) => count(n, 'respuesta', 'respuestas'),
      redirect: (n) => count(n, 'redirección', 'redirecciones'),
      index: (n) => count(n, 'motivo para no indexarse', 'motivos para no indexarse'),
      canonical: (n) => count(n, 'canonical', 'canonicals'),
      title: (n) => count(n, 'title', 'titles'),
      description: (n) => count(n, 'descripción', 'descripciones'),
      heading: (n) => count(n, 'encabezado principal', 'encabezados principales'),
    },
    stays: (n) => (n === 1 ? 'sigue' : 'siguen'),
    besideTitle: (n) => `Junto a la carretera: ${urls(n)}`,
    besideLede: 'Redirecciones, imágenes, archivos y páginas que no se podían indexar en ninguno de los dos rastreos. También han cambiado, pero la cuenta de arriba no va de ellas.',
    besideLedeFar: 'Redirecciones, imágenes, archivos y páginas que no se podían indexar, y que solo miró uno de los rastreos. No se pueden comparar.',
    besideFar: (n) => (n === 1 ? 'Otra más solo la miró uno de los rastreos y no se puede comparar.' : `Otras ${num(n)} solo las miró uno de los rastreos y no se pueden comparar.`),
    showMore: (n) => `Mostrar ${num(n)} más`,
    listInTable: (n) => (n === 1 ? 'Verla en la tabla' : `Ver las ${num(n)} en la tabla`),
    before: 'Antes',
    now: 'Ahora',
    state: {
      absent: 'El rastreo no la encontró',
      unreached: 'Este rastreo no llegó a ella',
      unchecked: 'Este rastreo no la comprobó',
      robots: 'Bloqueada por robots.txt',
      noAnswer: 'Sin respuesta',
      indexable: 'se puede indexar',
      noindex: 'con un noindex',
      canonicalTo: 'canonical a',
      noCanonical: 'Sin canonical',
      to: 'a',
      unreadable: 'no se puede leer hasta el final',
      refresh: 'un meta refresh lleva a otra parte',
      ownCanonical: 'Esta misma URL',
      none: 'No hay',
    },
    reasons: {
      200: 'OK', 301: 'Redirección permanente', 302: 'Redirección temporal', 307: 'Redirección temporal', 308: 'Redirección permanente', 400: 'Petición incorrecta', 401: 'Pide identificarse', 403: 'Acceso prohibido',
      404: 'No encontrada', 410: 'Eliminada', 429: 'Demasiadas peticiones', 500: 'Error interno del servidor', 502: 'Puerta de enlace incorrecta', 503: 'Servicio no disponible', 504: 'La puerta de enlace no responde',
    },
    what: { status: 'Respuesta', canonical: 'Canonical', title: 'Title', description: 'Descripción', heading: 'Encabezado principal' },

    // ---------------------------------------------------------- problems
    problemsLede: (f) => {
      const unsure = (n) => n && `${num(n)} que no se ${n === 1 ? 'puede' : 'pueden'} comparar`;
      if (f.still === f.was && f.still === f.now) return f.was === 1 ? 'Los dos rastreos encontraron el mismo problema.' : `Los dos rastreos encontraron los mismos ${num(f.was)} problemas.`;
      const added = [f.new && count(f.new, 'nuevo', 'nuevos'), unsure(f.unsureNow)].filter(Boolean);
      if (!f.was) return `El primer rastreo no encontró ningún problema. El segundo encontró ${num(f.now)}: ${list(added)}.`;
      const parts = [
        f.solved && `${num(f.solved)} se ${f.solved === 1 ? 'ha' : 'han'} resuelto`,
        f.left && `${num(f.left)} ${f.left === 1 ? 'desapareció' : 'desaparecieron'} con su página`,
        f.unsureWas && `${num(f.unsureWas)} no se ${f.unsureWas === 1 ? 'puede' : 'pueden'} comparar`,
        f.still ? `${num(f.still)} ${f.still === 1 ? 'sigue' : 'siguen'} ahí` : 'ninguno sigue ahí',
      ].filter(Boolean);
      return `El primer rastreo encontró ${count(f.was, 'problema', 'problemas')}: ${list(parts)}. ${added.length ? `Con ${list(added)}, ahora hay ${num(f.now)}.` : 'No hay ninguno nuevo.'}`;
    },
    noProblems: 'Ninguno de los dos rastreos encontró problemas.',
    fate: {
      new: { title: 'Problemas nuevos', none: 'Ninguno. Nada de lo que antes estaba bien está mal ahora.' },
      solved: { title: 'Resueltos', none: 'Ninguno.' },
      left: { title: (parts) => `Desaparecieron con su página: ${parts}`, text: 'No se han resuelto. Su página ya no está o ya no se puede indexar, así que las comprobaciones ya no la miran.' },
      unsure: { title: 'No se puede comparar', text: 'Ni nuevos ni resueltos: los dos rastreos no miraron esto de la misma manera.' },
      still: { title: (parts) => `Siguen ahí, como antes: ${parts}`, text: 'Los encontraron los dos rastreos. El informe del segundo explica cada uno y tiene todas sus URL.' },
    },
    side: ['solo en el primer rastreo', 'solo en el segundo rastreo'],
    meaning: 'Qué significa',
    whyItMatters: 'Por qué importa',
    howToFix: 'Cómo se arregla',
    whatItMeant: 'Qué era',
    tagNew: 'página nueva',
    tagBack: 'ya se puede indexar',
    tagGone: 'página desaparecida',
    tagLost: 'ya no se indexa',
    copyUrls: (n) => `Copiar ${n === 1 ? 'la URL' : `las ${num(n)} URL`}`,
    copied: (n) => (n === 1 ? 'Copiada' : `${urls(n)} copiadas`),
    cannotCopy: 'Aquí no se puede copiar',
    shownOf: (n, total) => `Se ${n === 1 ? 've' : 'ven'} ${num(n)} de ${num(total)}.`,

    // ---------------------------------------------------------- every change
    changesLede: (n, same) => `${urls(n)} con algo distinto, lo más grave primero.${same ? (same === 1 ? ' La otra está igual que antes y no sale aquí.' : ` Las otras ${num(same)} están igual que antes y no salen aquí.`) : ''}`,
    noChanges: (n) => (n === 1 ? 'Ninguno. La URL de los dos rastreos está igual.' : `Ninguno. Las ${num(n)} URL de los dos rastreos están igual.`),
    kinds: {
      all: 'Todas',
      lost: 'Ya no se pueden indexar',
      back: 'Ya se pueden indexar',
      added: 'Páginas nuevas',
      changed: 'Siguen ahí, con cambios',
      beside: 'Otras URL',
      far: 'No se pueden comparar',
    },
    change: {
      broken: 'Da error ahora',
      noindex: 'Tiene ahora un noindex',
      blocked: 'robots.txt la bloquea ahora',
      canonical: 'Señala otra como la original',
      unreadable: 'Ya no se puede leer',
      refresh: 'Lleva ahora a otra parte',
      notapage: 'Ya no es una página web',
      redirect: 'Redirige ahora',
      gone: 'Ya no se encuentra',
      away: 'Esta vez no se llegó a ella',
      outunknown: 'Quizá ya estaba así',
      back: 'Ya se puede indexar',
      added: 'Página nueva',
      appeared: 'La primera vez no se llegó a ella',
      inunknown: 'Quizá sigue como antes',
      changed: 'Sigue ahí, con cambios',
      besideNew: 'Nueva',
      besideGone: 'Ya no se encuentra',
      besideChanged: 'Ha cambiado',
      besideFar: 'Solo la miró un rastreo',
    },
    columns: { url: 'URL', what: 'Qué ha pasado', pair: 'Antes y ahora', found: 'Problemas' },
    sortable: 'Se puede ordenar',
    orders: { url: ['por URL, de la A a la Z', 'por URL, de la Z a la A'], what: ['con lo más grave primero', 'con lo menos grave primero'], found: ['con menos problemas nuevos primero', 'con más problemas nuevos primero'] },
    anyField: 'Cualquier cosa',
    tableStatus: (n, total, from, to, order) => `${n === total ? urls(n) : `${num(n)} de ${urls(total)} ${n === 1 ? 'cumple' : 'cumplen'} los filtros`}.${from ? ` Se ven de la ${num(from)} a la ${num(to)}.` : ''} Orden: ${order}.`,
    pageOf: (n, total) => `Página ${num(n)} de ${num(total)}`,
    plusNew: (n) => count(n, 'nuevo', 'nuevos'),
    minusSolved: (n) => count(n, 'resuelto', 'resueltos'),
    alsoChanged: (parts) => `También: ${list(parts)}`,
    fieldNames: { status: 'respuesta', redirect: 'redirección', index: 'indexación', canonical: 'canonical', title: 'title', description: 'descripción', heading: 'encabezado principal' },

    // ---------------------------------------------------------- about
    twin: {
      first: 'Primer rastreo',
      second: 'Segundo rastreo',
      started: 'Empezó',
      took: 'Duró',
      urls: 'URL de la web',
      pages: 'Páginas',
      indexable: 'Se pueden indexar',
      sitemap: 'URL en los sitemaps',
      checks: 'Comproba\u00adciones hechas',
      end: 'Llegó al final',
      yes: 'Sí',
      cut: (limit) => (limit ? `No: límite de ${urls(limit)}` : 'No: se interrumpió'),
      found: 'Problemas encontrados',
      different: 'distinto',
    },
    aboutRead: 'Cómo leerlo',
    notes: [
      'De cada URL se compara lo que responde el servidor, a dónde redirige, si se puede indexar y por qué no, su canonical, title, descripción y encabezado principal. Los tiempos de respuesta, los tamaños y el resto del texto cambian de un rastreo a otro y no cuentan.',
      'Una URL es la misma en los dos rastreos cuando su dirección es exactamente la misma.',
      'Un problema es el mismo cuando la misma comprobación lo encuentra en la misma URL o, si trata de algo más grande, como un servidor o un grupo de páginas, sobre lo mismo.',
      '«Peor» quiere decir que hay páginas que ya no se pueden indexar o errores nuevos. «Mejor», que hay páginas que vuelven a poder indexarse o errores resueltos. Los avisos, las notas, las redirecciones y las páginas nuevas no lo deciden.',
      'Una página que ya no se encuentra puede seguir existiendo. Este informe compara dos rastreos: no vuelve a preguntar a la web.',
    ],
    aboutAgain: 'Repetirlo',
    againDiff: 'El comando que hace este informe, con las carpetas de los dos rastreos:',
    againCrawl: 'Para volver a comparar más adelante, repite el segundo rastreo con los mismos ajustes:',
    againKeep: 'Con otros ajustes se pierde parte de la comparación: el informe dirá cuál.',

    // ---------------------------------------------------------- sheet
    sheet: {
      changed: 'Qué ha cambiado',
      nothing: 'En esta URL no ha cambiado nada',
      all: 'Todo lo demás',
      fact: 'Dato',
      facts: { state: 'Respuesta', canonical: 'Canonical', title: 'Title', description: 'Descripción', heading: 'Encabezado principal', sitemap: 'En el sitemap', clicks: 'Clics desde el inicio', linked: 'Enlazada desde', words: 'Palabras', time: 'Tiempo de respuesta' },
      yes: 'Sí',
      no: 'No',
      newP: (n) => `${count(n, 'problema nuevo', 'problemas nuevos')} en esta URL`,
      solvedP: (n) => count(n, 'resuelto', 'resueltos'),
      leftP: (n) => `${num(n)} ${n === 1 ? 'desapareció' : 'desaparecieron'} con la página`,
      unsureP: (n) => `${num(n)} que no se ${n === 1 ? 'puede' : 'pueden'} comparar`,
      stillP: (n) => `${num(n)} ${n === 1 ? 'sigue' : 'siguen'} ahí`,
      position: (n, total) => `${num(n)} de ${num(total)}`,
    },
  };
})();
