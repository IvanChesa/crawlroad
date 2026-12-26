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
