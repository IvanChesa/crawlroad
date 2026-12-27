//! The texts of the rules in `checks/indexing.rs`.

use super::{Text, Texts};

pub(crate) const CANONICAL_BROKEN: Texts = Texts {
    en: Text {
        title: "Canonical points to a URL that is not a 200 page",
        meaning: "The page names another URL as its main version (its canonical), but that \
            URL redirects, answers with an error, could not be fetched or is blocked by \
            robots.txt. Only canonicals that point to a URL seen in this crawl are checked.",
        why: "A canonical asks search engines to show the other URL instead of this one. If \
            they cannot use that URL, they may ignore the request and choose for themselves, \
            or show neither.",
        fix: "Point the canonical to the final address of a page that answers 200 and can be \
            indexed. If this page is the main version, its canonical should be its own URL.",
    },
    es: Text {
        title: "Canonical que apunta a una URL que no responde 200",
        meaning: "El canonical de la página señala otra URL como versión principal, pero esa \
            URL redirige, da error, no responde o está bloqueada por robots.txt. Solo se \
            comprueban los canonicals que apuntan a una URL vista en este rastreo.",
        why: "Con el canonical pides a los buscadores que muestren la otra URL en lugar de \
            esta. Si no pueden usarla, puede que no te hagan caso y elijan por su cuenta, o \
            que no muestren ninguna de las dos.",
        fix: "Apunta el canonical a la dirección final de una página que responda 200 y sea \
            indexable. Si la versión principal es esta, su canonical debe ser su propia URL.",
    },
};

pub(crate) const MULTIPLE_CANONICALS: Texts = Texts {
    en: Text {
        title: "More than one canonical",
        meaning: "The page has more than one canonical link, the tag that names its main \
            version, or the ones in its HTML and in its `Link` HTTP header are different. \
            Several tags are reported even when they all give the same URL.",
        why: "If the canonicals name different URLs, search engines are likely to ignore them \
            all and choose the main version themselves. If they agree nothing is wrong yet, \
            but a change in only one of them would create the conflict.",
        fix: "Keep one `<link rel=\"canonical\">` in the `<head>`, with the right URL. The \
            usual cause is that two parts of the site write it, such as the theme and an SEO \
            plugin, or a plugin and the server: switch it off in one of them.",
    },
    es: Text {
        title: "Más de un canonical",
        meaning: "La página tiene más de un canonical, la etiqueta que señala su versión \
            principal, o el de su HTML y el de su cabecera HTTP `Link` son distintos. Si hay \
            varias etiquetas, aparece aquí aunque todas indiquen la misma URL.",
        why: "Si los canonicals señalan URL distintas, lo más probable es que los buscadores \
            los ignoren todos y elijan la versión principal por su cuenta. Si coinciden, \
            todavía no pasa nada, pero bastaría con cambiar uno para crear el conflicto.",
        fix: "Deja un solo `<link rel=\"canonical\">` en el `<head>`, con la URL correcta. Lo \
            habitual es que lo escriban dos partes de la web, como el tema y un plugin de \
            SEO, o un plugin y el servidor: desactívalo en una de ellas.",
    },
};

pub(crate) const MISSING_CANONICAL: Texts = Texts {
    en: Text {
        title: "Page without a canonical",
        meaning: "Neither the HTML of the page nor its `Link` HTTP header has a canonical, \
            which names the main version of a page.",
        why: "The same page can often be opened at several addresses, for example with \
            tracking parameters at the end. Without a canonical, search engines decide which \
            one is the main one.",
        fix: "Add a `<link rel=\"canonical\">` to the `<head>` with the full, clean URL of \
            the page itself. Most content management systems and SEO plugins can do it for \
            every page.",
    },
    es: Text {
        title: "Página sin canonical",
        meaning: "Ni el HTML de la página ni su cabecera HTTP `Link` tienen canonical, que \
            señala la versión principal de una página.",
        why: "Una misma página se suele poder abrir desde varias direcciones, por ejemplo con \
            parámetros de seguimiento al final. Sin canonical, son los buscadores quienes \
            deciden cuál es la principal.",
        fix: "Añade al `<head>` un `<link rel=\"canonical\">` con la URL completa y limpia de \
            la propia página. La mayoría de los CMS y de los plugins de SEO pueden ponerlo en \
            todas las páginas.",
    },
};

pub(crate) const CANONICALISED: Texts = Texts {
    en: Text {
        title: "Canonical points to a different URL",
        meaning: "The page names a different URL as its main version (its canonical). Any \
            difference counts, such as a final slash, `www` or `http://` instead of \
            `https://`.",
        why: "The page is asking search engines to show the other URL in its place. That is \
            right for filtered, sorted or tracking versions of a page, and a problem if this \
            page should appear in search results itself.",
        fix: "Check that each of these pages is meant to give way to the other one. If this \
            page is the main version, change its canonical to its own URL, exactly as it is \
            written here.",
    },
    es: Text {
        title: "Canonical que apunta a otra URL",
        meaning: "El canonical de la página señala otra URL como versión principal. Cuenta \
            cualquier diferencia: una barra final, `www` o `http://` en lugar de `https://`.",
        why: "La página pide a los buscadores que muestren la otra URL en su lugar. Es lo \
            correcto en versiones filtradas, ordenadas o con parámetros de seguimiento, y un \
            problema si es esta la que debería aparecer en los resultados.",
        fix: "Comprueba que cada una de estas páginas debe ceder el sitio a la otra. Si la \
            versión principal es esta, cambia su canonical a su propia URL, escrita \
            exactamente como aparece aquí.",
    },
};

pub(crate) const NOINDEX: Texts = Texts {
    en: Text {
        title: "Page is noindex",
        meaning: "The page asks search engines not to show it in their results, with a \
            robots meta tag or an `X-Robots-Tag` header.",
        why: "That is right for a shopping basket, an internal search or a thank-you page. \
            On a page that people should be able to find, it is a mistake that keeps it out \
            of search results.",
        fix: "Look through the list. Where a page should appear in search results, remove the \
            noindex. The rest can stay as they are.",
    },
    es: Text {
        title: "Página con noindex",
        meaning: "La página pide a los buscadores que no la muestren en sus resultados, con \
            una etiqueta meta robots o una cabecera `X-Robots-Tag`.",
        why: "Es lo correcto en un carrito, en un buscador interno o en una página de \
            agradecimiento. En una página que la gente debería poder encontrar, es un error \
            que la deja fuera de los resultados.",
        fix: "Repasa la lista. Si alguna página debe aparecer en los resultados, quítale el \
            noindex. Las demás pueden quedarse como están.",
    },
};

pub(crate) const BLOCKED_BY_ROBOTS: Texts = Texts {
    en: Text {
        title: "Linked internally but blocked by robots.txt",
        meaning: "This site links to this URL, but its robots.txt does not let the crawler \
            visit it, so it was not requested. If robots.txt itself answers with a 5xx error, \
            every URL counts as blocked.",
        why: "Blocking is useful for areas with nothing to offer in search, such as a \
            shopping basket. But it does not guarantee that a URL stays out of search \
            results: it can still appear, without a description, if other pages link to it.",
        fix: "Check that each block is intended, and remove the rule from robots.txt where it \
            is not. To keep a page out of search results, let search engines visit it and add \
            a noindex, because they cannot see a noindex on a page they may not open.",
    },
    es: Text {
        title: "URL enlazada, pero bloqueada por robots.txt",
        meaning: "Esta web enlaza a esta URL, pero su robots.txt no deja que el rastreador la \
            visite, así que no se ha pedido. Si el propio robots.txt responde con un error \
            5xx, todas las URL cuentan como bloqueadas.",
        why: "Bloquear sirve para las zonas que no aportan nada en buscadores, como el \
            carrito. Pero no garantiza que la URL quede fuera de los resultados: puede \
            aparecer, sin descripción, si otras páginas la enlazan.",
        fix: "Comprueba que cada bloqueo es intencionado y quita del robots.txt la regla que \
            no lo sea. Para que una página no salga en los resultados, deja que los \
            buscadores la visiten y ponle un noindex: si no pueden abrirla, no lo ven.",
    },
};

pub(crate) const NO_ROBOTS_TXT: Texts = Texts {
    en: Text {
        title: "No robots.txt found",
        meaning: "The site has no robots.txt: asking for `/robots.txt` gives a 4xx error, \
            such as a 404.",
        why: "It is not a problem in itself, because it means that crawlers may visit \
            everything. But it is the usual place to say where the sitemap is, and to keep \
            crawlers away from areas with nothing to offer in search.",
        fix: "Publish a text file at `/robots.txt` with a `Sitemap:` line and only the blocks \
            you need. Without any `Disallow:` rule, everything stays open.",
    },
    es: Text {
        title: "La web no tiene robots.txt",
        meaning: "La web no tiene robots.txt: al pedir `/robots.txt` responde con un error \
            4xx, como un 404.",
        why: "Por sí solo no es un problema: significa que los rastreadores pueden visitarlo \
            todo. Pero es el sitio habitual para decir dónde está el sitemap y para \
            mantenerlos lejos de las zonas que no aportan nada en buscadores.",
        fix: "Publica un archivo de texto en `/robots.txt` con una línea `Sitemap:` y solo \
            los bloqueos que necesites. Sin ninguna regla `Disallow:`, todo queda abierto.",
    },
};
