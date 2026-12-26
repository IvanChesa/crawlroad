//! The texts of the rules in `checks/sitemaps.rs`.

use super::{Text, Texts};

pub(crate) const NOINDEX_IN_SITEMAP: Texts = Texts {
    en: Text {
        title: "Sitemap lists a noindex page",
        meaning: "The sitemap lists this page, which asks search engines not to index it \
            (noindex).",
        why: "The two messages contradict each other: the sitemap offers the page for \
            search results and the page itself declines. Search engines obey the noindex, so \
            the page will not appear.",
        fix: "Decide which one is right. If the page should appear in search results, remove \
            the noindex. If not, take it out of the sitemap.",
    },
    es: Text {
        title: "Página con noindex incluida en el sitemap",
        meaning: "El sitemap incluye esta página, que pide a los buscadores que no la indexen \
            (noindex).",
        why: "Son dos mensajes contradictorios: el sitemap propone la página para los \
            resultados de búsqueda y la propia página dice que no. Los buscadores hacen caso \
            al noindex, así que no aparecerá.",
        fix: "Decide cuál de los dos vale. Si la página debe aparecer en los resultados, \
            quita el noindex. Si no, sácala del sitemap.",
    },
};

pub(crate) const SITEMAP_NON_200: Texts = Texts {
    en: Text {
        title: "Sitemap lists a URL that does not answer 200",
        meaning: "The sitemap lists a URL that is not a working page: it redirects, answers \
            with an error or could not be fetched.",
        why: "A sitemap is the list of pages you want search engines to visit. Each entry \
            that does not work costs them a visit and makes the list less reliable.",
        fix: "Replace redirected URLs with their final address and remove the ones that no \
            longer exist. If the sitemap is generated automatically, correct the tool that \
            writes it so that they do not come back. If the page should be working, repair \
            the page instead.",
    },
    es: Text {
        title: "URL del sitemap que no responde 200",
        meaning: "El sitemap incluye una URL que no lleva a una página: redirige, da error o \
            no responde.",
        why: "El sitemap es la lista de páginas que quieres que visiten los buscadores. Cada \
            URL que no funciona les hace perder una visita y resta fiabilidad a la lista.",
        fix: "Cambia las URL que redirigen por su dirección final y quita las que ya no \
            existen. Si el sitemap se genera solo, corrige la herramienta que lo crea para \
            que no vuelvan a aparecer. Si la página debería funcionar, arregla la página.",
    },
};

pub(crate) const NOT_IN_SITEMAP: Texts = Texts {
    en: Text {
        title: "Indexable page missing from the sitemap",
        meaning: "The page can appear in search results, but the sitemap does not list it.",
        why: "Search engines can still find it through links. The sitemap helps them to \
            discover it sooner and to notice when it changes.",
        fix: "Add the page to the sitemap, or have the sitemap generated automatically so \
            that it is always complete. If the page should not appear in search results, \
            give it a noindex instead.",
    },
    es: Text {
        title: "Página indexable que no está en el sitemap",
        meaning: "La página puede aparecer en los resultados de búsqueda, pero no está en el \
            sitemap.",
        why: "Los buscadores pueden encontrarla igualmente por los enlaces. El sitemap les \
            ayuda a descubrirla antes y a enterarse de cuándo cambia.",
        fix: "Añade la página al sitemap, o haz que el sitemap se genere solo para que esté \
            siempre completo. Si la página no debe aparecer en los resultados, ponle un \
            noindex.",
    },
};

pub(crate) const NO_SITEMAP: Texts = Texts {
    en: Text {
        title: "No XML sitemap found",
        meaning: "No XML sitemap could be read. The crawler tries the addresses given in \
            robots.txt or, if there are none, `/sitemap.xml`.",
        why: "Search engines can find pages by following links, but a sitemap helps them to \
            discover new pages and the ones with few links.",
        fix: "Generate a sitemap with the pages that should appear in search results, and \
            add a `Sitemap:` line with its full address to robots.txt. If there is one \
            already, check that the address in robots.txt is right and that it answers 200.",
    },
    es: Text {
        title: "No se ha encontrado ningún sitemap XML",
        meaning: "No se ha podido leer ningún sitemap XML. El rastreador prueba las \
            direcciones que indica el robots.txt o, si no hay ninguna, `/sitemap.xml`.",
        why: "Los buscadores pueden encontrar las páginas siguiendo enlaces, pero el sitemap \
            les ayuda a descubrir las nuevas y las que tienen pocos enlaces.",
        fix: "Genera un sitemap con las páginas que deben aparecer en los resultados de \
            búsqueda y añade al robots.txt una línea `Sitemap:` con su dirección completa. Si \
            ya tienes uno, comprueba que la dirección del robots.txt es correcta y que \
            responde 200.",
    },
};
