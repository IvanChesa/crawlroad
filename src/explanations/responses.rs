//! The texts of the rules in `checks/responses.rs`.

use super::{Text, Texts};

pub(crate) const BROKEN_PAGE: Texts = Texts {
    en: Text {
        title: "Internal URL answers with a 4xx or 5xx error",
        meaning: "A URL of this site answers with an error instead of content. A 404 or 410 \
            means there is nothing at that address, a 401 or 403 that access is refused, and \
            a 5xx that the server failed.",
        why: "Visitors who follow a link to it reach a dead end, and search engines remove \
            pages that keep answering with errors. Links that point to it are wasted.",
        fix: "If the page has moved, redirect the old URL to the new one with a 301 and \
            update the links. If it is gone for good, remove the links to it. For a 5xx, look \
            at the server logs. If the page opens normally in a browser, the server may be \
            refusing crawlers or limiting how fast they go: crawl again more slowly.",
    },
    es: Text {
        title: "URL interna que responde con un error 4xx o 5xx",
        meaning: "Una URL de esta web responde con un error en vez de con su contenido. Un \
            404 o un 410 indican que ahí no hay nada; un 401 o un 403, que el acceso está \
            denegado; un 5xx, que ha fallado el servidor.",
        why: "Quien sigue un enlace hasta ella acaba en un callejón sin salida, y los \
            buscadores sacan de su índice las páginas que siguen dando error. Los enlaces que \
            le llegan no sirven de nada.",
        fix: "Si la página ha cambiado de dirección, redirige la URL antigua a la nueva con \
            un 301 y actualiza los enlaces. Si ya no existe, quita los enlaces que apuntan a \
            ella. Si es un 5xx, mira los logs del servidor. Si en el navegador se abre bien, \
            puede que el servidor rechace a los rastreadores o limite su velocidad: repite el \
            rastreo más despacio.",
    },
};

pub(crate) const FETCH_ERROR: Texts = Texts {
    en: Text {
        title: "Internal URL could not be fetched",
        meaning: "The crawler asked for this URL and got no valid answer. The request timed \
            out, the connection failed, the domain name did not resolve or the security \
            certificate was not accepted. The detail of each URL says which.",
        why: "There is not even an error page to show. Visitors wait and get nothing, and \
            search engines cannot read the page.",
        fix: "Open the URL in a browser to see whether it always fails. If it does, check the \
            host name in the link, the certificate and the server. If it only fails for the \
            crawler, look for a firewall that blocks it or a server that cannot keep up, and \
            crawl again more slowly.",
    },
    es: Text {
        title: "URL interna sin respuesta",
        meaning: "El rastreador pidió esta URL y no recibió una respuesta válida: se agotó el \
            tiempo de espera, falló la conexión, no se encontró el dominio o no se aceptó el \
            certificado de seguridad. El detalle de cada URL dice cuál fue el motivo.",
        why: "Ni siquiera hay una página de error que enseñar. Quien la visita espera para \
            nada, y los buscadores no pueden leerla.",
        fix: "Abre la URL en el navegador para ver si falla siempre. Si es así, revisa el \
            dominio del enlace, el certificado y el servidor. Si solo le falla al rastreador, \
            puede que lo bloquee un firewall o que el servidor no dé abasto: repite el \
            rastreo más despacio.",
    },
};

pub(crate) const BROKEN_EXTERNAL_LINK: Texts = Texts {
    en: Text {
        title: "External link target answers with an error",
        meaning: "This site links to an address on another site that answers with an error \
            or does not answer at all. External links are only checked with \
            `--check-external`.",
        why: "Visitors who follow the link find nothing, and whatever the link was meant to \
            support is left without its source.",
        fix: "Open the address in a browser first, because some sites refuse crawlers and \
            work for people. If it really is broken, link to the new address or to another \
            source, or remove the link.",
    },
    es: Text {
        title: "Enlace externo que da error",
        meaning: "Esta web enlaza a una dirección de otra web que da error o no responde. Los \
            enlaces externos solo se comprueban con `--check-external`.",
        why: "Quien sigue el enlace no encuentra nada, y lo que el enlace respaldaba se queda \
            sin su fuente.",
        fix: "Antes de nada, abre la dirección en el navegador: hay webs que rechazan a los \
            rastreadores y funcionan bien para las personas. Si de verdad está rota, enlaza a \
            la dirección nueva o a otra fuente, o quita el enlace.",
    },
};

pub(crate) const HTTP_PAGE: Texts = Texts {
    en: Text {
        title: "Page served over plain HTTP",
        meaning: "The page is served over `http://`, without encryption. Pages on your own \
            computer (`localhost`, `127.0.0.1`) are not reported: going without HTTPS is \
            normal there.",
        why: "Browsers mark the page as not secure, what visitors type can be read on the \
            way, and search engines prefer the HTTPS version of a page when there is one.",
        fix: "Install a certificate, which many hosting companies include for free. Then \
            redirect every `http://` URL to its `https://` version with a 301, and update \
            the links and the sitemap.",
    },
    es: Text {
        title: "Página servida por HTTP, sin cifrar",
        meaning: "La página se sirve por `http://`, sin cifrar. Las de tu propio ordenador \
            (`localhost`, `127.0.0.1`) no se cuentan: ahí es normal no usar HTTPS.",
        why: "El navegador la marca como no segura, lo que se escribe en ella se puede leer \
            por el camino y los buscadores prefieren la versión HTTPS cuando existe.",
        fix: "Instala un certificado: muchos hostings lo incluyen gratis. Después, redirige \
            cada URL `http://` a su versión `https://` con un 301 y actualiza los enlaces y el \
            sitemap.",
    },
};

pub(crate) const SLOW_RESPONSE: Texts = Texts {
    en: Text {
        title: "Server took more than {slow_ms} to answer",
        meaning: "The server took more than {slow_ms} to start answering when the crawler \
            asked for this page.",
        why: "Visitors wait all that time before anything appears. When a server is slow, \
            search engines also visit fewer pages.",
        fix: "This is a single measurement, and the crawl itself puts some load on the \
            server, so first crawl again with a lower `--concurrency`. If the page is still \
            slow, whoever runs the server should look at its cache, its database queries and \
            its load.",
    },
    es: Text {
        title: "El servidor tardó más de {slow_ms} en responder",
        meaning: "El servidor tardó más de {slow_ms} en empezar a responder cuando el \
            rastreador pidió esta página.",
        why: "Durante ese tiempo, quien visita la página no ve nada. Además, si el servidor \
            es lento, los buscadores visitan menos páginas.",
        fix: "Es una sola medición, y el propio rastreo carga un poco el servidor: primero \
            repítelo con un `--concurrency` más bajo. Si la página sigue siendo lenta, quien \
            lleve el servidor debería revisar la caché, las consultas a la base de datos y la \
            carga.",
    },
};

pub(crate) const UNREADABLE_ANSWER: Texts = Texts {
    en: Text {
        title: "Page whose answer cannot be read",
        meaning: "The server says that all is well (200), but the page does not get there \
            whole: it is compressed in a way that cannot be undone, or the connection breaks \
            half-way. The detail of each URL says which. Nothing else is said of the page: \
            what seems to be missing may be in the part that was lost.",
        why: "Visitors may see an error, a blank page or half of one, and search engines cannot \
            index what they cannot read.",
        fix: "Open the page in a browser. If it looks fine there, the server may be compressing \
            it in a way that the crawler did not ask for: it accepts gzip, Brotli and deflate, \
            and the server has to choose from what each visitor accepts. If not, check that \
            nothing compresses it twice or says `Content-Encoding` without compressing it: the \
            application, the server and the CDN can all do it. If the connection breaks or \
            the time runs out, look at the server logs.",
    },
    es: Text {
        title: "Página cuya respuesta no se puede leer",
        meaning: "El servidor dice que todo va bien (200), pero la página no llega entera: \
            viene comprimida de una forma que no se puede deshacer, o la conexión se corta a la \
            mitad. El detalle de cada URL dice cuál es el motivo. No se dice nada más de la \
            página: lo que parece que le falta puede estar en la parte perdida.",
        why: "Quien la visita puede ver un error, una página en blanco o solo la mitad, y los \
            buscadores no pueden indexar lo que no pueden leer.",
        fix: "Abre la página en el navegador. Si ahí se ve bien, puede que el servidor la \
            comprima de una forma que el rastreador no ha pedido: acepta gzip, Brotli y \
            deflate, y el servidor tiene que elegir entre lo que acepta cada visitante. Si no, \
            comprueba que nada la comprima dos veces ni envíe `Content-Encoding` sin \
            comprimirla: pueden hacerlo la aplicación, el servidor y la CDN. Si la conexión se \
            corta o se agota el tiempo, mira los logs del servidor.",
    },
};

pub(crate) const NO_404_STATUS: Texts = Texts {
    en: Text {
        title: "Addresses that do not exist do not answer 404",
        meaning: "The crawler asked for one address that does not exist, the one shown here, and \
            the server did not say so: it answered 200, as if there were a page, or \
            redirected to one. The right answer is a 404 or a 410.",
        why: "Any mistyped or old link looks like a good page. Search engines spend their visits \
            on addresses with nothing in them and may index them, and nobody finds out about \
            broken links: this crawler cannot tell them either.",
        fix: "Make the server answer 404 when there is nothing at an address, with a page that \
            helps visitors to go on. In an application that draws its pages with JavaScript, the \
            server usually sends the same file for every address: it has to know which ones \
            exist or, failing that, the error page has to add a `noindex`. Do not redirect to \
            the start page every address that does not exist: only the ones that have moved, \
            and to their new address.",
    },
    es: Text {
        title: "Las direcciones que no existen no responden 404",
        meaning: "El rastreador ha pedido una dirección que no existe, la que se ve aquí, y el \
            servidor no lo ha dicho: ha respondido 200, como si hubiera una página, o ha \
            redirigido a otra. La respuesta correcta es un 404 o un 410.",
        why: "Cualquier enlace antiguo o mal escrito parece una página buena. Los buscadores \
            gastan visitas en direcciones donde no hay nada y pueden indexarlas, y nadie se \
            entera de los enlaces rotos: este rastreador tampoco puede distinguirlos.",
        fix: "Haz que el servidor responda 404 cuando no haya nada en una dirección, con una \
            página que ayude a seguir. En una aplicación que pinta sus páginas con JavaScript, el \
            servidor suele enviar el mismo archivo para cualquier dirección: tiene que saber \
            cuáles existen o, si no es posible, la página de error tiene que añadir un \
            `noindex`. No redirijas a la portada todas las direcciones que no existen: solo las \
            que han cambiado, y a su dirección nueva.",
    },
};
