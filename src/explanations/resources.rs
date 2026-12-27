//! The texts of the rules in `checks/resources.rs`.

use super::{Text, Texts};

pub(crate) const MIXED_CONTENT: Texts = Texts {
    en: Text {
        title: "HTTPS page loads resources over HTTP",
        meaning: "This page is served over HTTPS, but its HTML loads images, scripts, \
            styles, frames, audio or video from `http://` addresses.",
        why: "Browsers block insecure scripts, styles and frames, so parts of the page may \
            not work. Insecure images, audio and video may not load, or the browser may stop \
            showing the page as secure.",
        fix: "Change those addresses to `https://`. If the other server does not support \
            HTTPS, host the file on your own site or remove it.",
    },
    es: Text {
        title: "Página HTTPS que carga recursos por HTTP",
        meaning: "Esta página se sirve por HTTPS, pero su HTML carga imágenes, scripts, \
            estilos, iframes, audio o vídeo desde direcciones `http://`.",
        why: "Los navegadores bloquean los scripts, los estilos y los iframes inseguros, así \
            que puede haber partes de la página que no funcionen. Las imágenes, el audio y el \
            vídeo pueden no cargarse, o hacer que el navegador deje de mostrar la página como \
            segura.",
        fix: "Cambia esas direcciones a `https://`. Si el otro servidor no admite HTTPS, sube \
            el archivo a tu web o quítalo.",
    },
};

pub(crate) const BROKEN_RESOURCE: Texts = Texts {
    en: Text {
        title: "CSS, script or font that does not load",
        meaning: "A page asks for this style sheet, script or font and does not get it: there \
            is an error, no answer at all, or a web page instead of the file. Fonts are the ones \
            named in the style sheets of this site.",
        why: "Without its style sheet a page is hard to read, and without a script some of it \
            may not work, or not even appear. Google also loads these files to see the page. A \
            missing font only changes how the text looks. Each file is told once, with the pages \
            that use it.",
        fix: "Put the file back, or correct its address where it is used. When it stops working \
            after an update, the page may still ask for the old version: clear the cache of the \
            site. If nothing needs the file any more, remove the line that loads it.",
    },
    es: Text {
        title: "CSS, script o fuente que no se carga",
        meaning: "Una página pide esta hoja CSS, este script o esta fuente y no lo recibe: da \
            error, no responde o llega una página web en lugar del archivo. Las fuentes son las \
            que piden las hojas CSS de esta web.",
        why: "Sin su CSS, una página se lee mal; sin un script, puede que una parte no funcione \
            o ni siquiera aparezca. Google también carga estos archivos para ver la página. Si \
            falta una fuente, solo cambia el aspecto del texto. Cada archivo aparece una vez, \
            con las páginas que lo usan.",
        fix: "Vuelve a poner el archivo o corrige su dirección donde se usa. Si dejó de \
            funcionar tras una actualización, puede que la página siga pidiendo la versión \
            antigua: vacía la caché de la web. Si ya no hace falta, quita la línea que lo carga.",
    },
};

pub(crate) const HEAVY_IMAGE: Texts = Texts {
    en: Text {
        title: "Image over {image_kb}",
        meaning: "A page shows this image, and more than {image_kb} have to be downloaded to see \
            it. Only the images in `<img src>` are looked at.",
        why: "Heavy images are the usual reason why a page takes long to appear, above all on a \
            phone, and they use up people's data. If it is the main image of the page, it also \
            makes its loading time worse, which Google measures.",
        fix: "Save it at the size it is shown at, and in WebP or AVIF: photos usually end up well \
            below this limit with no visible difference. Offer smaller versions for phones with \
            `srcset`.",
    },
    es: Text {
        title: "Imagen de más de {image_kb}",
        meaning: "Una página muestra esta imagen, y para verla hay que descargar más de \
            {image_kb}. Solo se miran las imágenes de `<img src>`.",
        why: "Las imágenes pesadas son la causa habitual de que una página tarde en verse, sobre \
            todo en el móvil, y gastan los datos de la gente. Si es la imagen principal de la \
            página, también empeora su tiempo de carga, que Google mide.",
        fix: "Guárdala al tamaño al que se muestra y en WebP o AVIF: las fotos suelen quedar muy \
            por debajo de este límite sin que se note. Ofrece versiones más pequeñas para el \
            móvil con `srcset`.",
    },
};

pub(crate) const NO_COMPRESSION: Texts = Texts {
    en: Text {
        title: "Text sent without compression",
        meaning: "The server sends pages, style sheets or scripts of {uncompressed_kb} or more \
            as they are, although the crawler says that it accepts them compressed. It is told \
            once for each kind of file and server, on the heaviest one.",
        why: "Compressed, this kind of file usually takes up less than a third. Without \
            compression everything takes longer to arrive, above all on a phone.",
        fix: "Turn on gzip or Brotli in the server, in the hosting panel or in the CDN, for HTML, \
            CSS and JavaScript. It is one setting for the whole site. Images and WOFF2 fonts are \
            already compressed and do not need it.",
    },
    es: Text {
        title: "Texto enviado sin comprimir",
        meaning: "El servidor envía tal cual páginas, hojas CSS o scripts de {uncompressed_kb} o \
            más, aunque el rastreador dice que los acepta comprimidos. Aparece una vez por tipo \
            de archivo y servidor, en el que más pesa.",
        why: "Comprimidos, estos archivos suelen ocupar menos de un tercio. Sin compresión todo \
            tarda más en llegar, sobre todo en el móvil.",
        fix: "Activa gzip o Brotli en el servidor, en el panel del alojamiento o en la CDN para \
            HTML, CSS y JavaScript. Es un solo ajuste para toda la web. Las imágenes y las \
            fuentes WOFF2 ya van comprimidas y no lo necesitan.",
    },
};

pub(crate) const SHORT_CACHE: Texts = Texts {
    en: Text {
        title: "CSS or scripts kept for less than {cache_days}",
        meaning: "The server tells browsers to keep style sheets or scripts for less than \
            {cache_days}, or does not say for how long. It is told once for each kind of file \
            and server, on the one that is kept for the shortest time.",
        why: "Whoever comes back to the site has to ask for the same files again, and the page \
            takes longer to appear. It does not change what search engines index.",
        fix: "If the address of a file changes when its content does, such as `main.4f2a.css` or \
            `main.css?v=12`, send `Cache-Control: max-age=31536000, immutable`. If it does not \
            change, leave the time short: otherwise people would keep the old version.",
    },
    es: Text {
        title: "CSS o scripts que se guardan menos de {cache_days}",
        meaning: "El servidor pide a los navegadores que guarden las hojas CSS o los scripts \
            menos de {cache_days}, o no dice cuánto tiempo. Aparece una vez por tipo de archivo \
            y servidor, en el que se guarda menos tiempo.",
        why: "Quien vuelve a la web tiene que pedir otra vez los mismos archivos, y la página \
            tarda más en verse. No cambia lo que indexan los buscadores.",
        fix: "Si la dirección del archivo cambia cuando cambia su contenido, como \
            `main.4f2a.css` o `main.css?v=12`, envía `Cache-Control: max-age=31536000, \
            immutable`. Si no cambia, deja un tiempo corto: si no, la gente seguiría viendo la \
            versión antigua.",
    },
};

pub(crate) const NO_STORE_PAGE: Texts = Texts {
    en: Text {
        title: "Page that browsers are told not to keep",
        meaning: "The server sends pages meant for search results with `Cache-Control: \
            no-store`, which forbids browsers to keep any copy. It is told once for each server.",
        why: "With it, the back button usually has to load the page again instead of showing it \
            at once. It is right for private pages, such as an account or a basket, and serves \
            no purpose on the public ones.",
        fix: "Send `Cache-Control: no-cache` on the public pages: the browser can keep them, but \
            asks whether there is a newer version. In PHP the usual cause is a session opened on \
            every page: open it only where it is needed.",
    },
    es: Text {
        title: "Página que el navegador no puede guardar",
        meaning: "El servidor envía páginas pensadas para los buscadores con `Cache-Control: \
            no-store`, que prohíbe a los navegadores guardar ninguna copia. Aparece una vez por \
            servidor.",
        why: "Con esa cabecera, el botón de volver suele tener que cargar otra vez la página en \
            lugar de mostrarla al momento. Es lo correcto en páginas privadas, como una cuenta o \
            un carrito, y no sirve de nada en las públicas.",
        fix: "Envía `Cache-Control: no-cache` en las páginas públicas: el navegador puede \
            guardarlas, pero pregunta si hay una versión nueva. En PHP, lo habitual es que se \
            abra una sesión en todas las páginas: ábrela solo donde haga falta.",
    },
};

pub(crate) const MISSING_HSTS: Texts = Texts {
    en: Text {
        title: "HTTPS site without HSTS",
        meaning: "The site works over HTTPS, but does not send the `Strict-Transport-Security` \
            header, or sends it with `max-age=0`. It is told once for each host.",
        why: "With that header, browsers remember to always use HTTPS. Without it, whoever types \
            the address or follows an old `http://` link may make a first request that is not \
            secure and that can be intercepted. It is about security: it does not change \
            positions in search.",
        fix: "When the whole site works over HTTPS, send `Strict-Transport-Security: \
            max-age=86400` and, if nothing fails, raise it to `max-age=31536000`. Browsers \
            remember it: do not turn it on if you might go back to HTTP. Add `includeSubDomains` \
            only if every subdomain has HTTPS.",
    },
    es: Text {
        title: "Web HTTPS sin HSTS",
        meaning: "La web funciona por HTTPS, pero no envía la cabecera \
            `Strict-Transport-Security`, o la envía con `max-age=0`. Aparece una vez por \
            dominio o subdominio.",
        why: "Con esa cabecera, los navegadores recuerdan que deben usar siempre HTTPS. Sin \
            ella, quien escribe la dirección o sigue un enlace antiguo con `http://` puede hacer \
            una primera petición sin cifrar que alguien podría interceptar. Es una cuestión de \
            seguridad: no cambia las posiciones en buscadores.",
        fix: "Cuando toda la web funcione por HTTPS, envía `Strict-Transport-Security: \
            max-age=86400` y, si nada falla, súbelo a `max-age=31536000`. Los navegadores lo \
            recuerdan: no lo actives si es posible que vuelvas a HTTP. Añade `includeSubDomains` \
            solo si todos los subdominios tienen HTTPS.",
    },
};
