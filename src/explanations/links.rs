//! The texts of the rules in `checks/links.rs`.

use super::{Text, Texts};

pub(crate) const ORPHAN_PAGE: Texts = Texts {
    en: Text {
        title: "In the sitemap, but no page links to it",
        meaning: "The sitemap lists this page, but the crawler found no way to reach it by \
            following links from the start page.",
        why: "Visitors who browse the site will not find it, and search engines take the \
            lack of links as a sign that it matters little. Sometimes it is an old page that \
            nobody remembered to remove.",
        fix: "If the page is useful, link to it from the section where it belongs. If not, \
            delete it and take it out of the sitemap. If you can see a link to it in the \
            browser, that link is probably added with JavaScript, which this crawler does \
            not run.",
    },
    es: Text {
        title: "Página huérfana: está en el sitemap, pero ninguna la enlaza",
        meaning: "El sitemap incluye esta página, pero el rastreador no ha encontrado ningún \
            camino de enlaces que lleve hasta ella desde la página de inicio.",
        why: "Quien navegue por la web no la encontrará, y para los buscadores la falta de \
            enlaces es señal de que importa poco. A veces es una página antigua que nadie se \
            acordó de quitar.",
        fix: "Si la página es útil, enlázala desde la sección que le corresponda. Si no, \
            bórrala y sácala del sitemap. Si en el navegador ves un enlace hacia ella, lo más \
            probable es que se añada con JavaScript, que este rastreador no ejecuta.",
    },
};

pub(crate) const DEEP_PAGE: Texts = Texts {
    en: Text {
        title: "More than {deep_clicks} away from the start page",
        meaning: "The shortest way from the start page to this one takes more than {deep_clicks}.",
        why: "Few visitors go that far, and search engines tend to visit distant pages less \
            often and to consider them less important.",
        fix: "If the page matters, link to it from a page closer to the start: a category, a \
            guide or a list of related pages. The usual cause is a long list split into many \
            pages.",
    },
    es: Text {
        title: "Página a más de {deep_clicks} de la página de inicio",
        meaning: "El camino más corto desde la página de inicio hasta esta tiene más de {deep_clicks}.",
        why: "Poca gente llega tan lejos, y los buscadores suelen visitar menos las páginas \
            alejadas y darles menos importancia.",
        fix: "Si la página importa, enlázala desde otra más cercana al inicio: una categoría, \
            una guía o una lista de páginas relacionadas. La causa habitual es un listado \
            largo repartido en muchas páginas.",
    },
};

pub(crate) const LINK_WITHOUT_TEXT: Texts = Texts {
    en: Text {
        title: "Internal links without text",
        meaning: "Some pages link to this one without a word: the link has no text, its images \
            have no `alt` and it has no `aria-label` or `title` either. If the same page has \
            another link here that does say something, it is not reported.",
        why: "Search engines use the text of a link, or the `alt` of its image, to know what the \
            page it leads to is about. People who use a screen reader only hear the address, or \
            just \"link\".",
        fix: "If the link is an image, describe in its `alt` where it leads: the name of the \
            product, or of the site in a logo. If it is an icon, put a text in the link, which \
            can be visible only to screen readers. When many pages have it, it is usually in a \
            template: one change fixes them all.",
    },
    es: Text {
        title: "Enlaces internos sin texto",
        meaning: "Algunas páginas enlazan a esta sin decir nada: el enlace no tiene texto, sus \
            imágenes no tienen `alt` y tampoco hay un `aria-label` ni un `title`. Si la misma \
            página tiene otro enlace hacia aquí que sí dice algo, no se avisa.",
        why: "Los buscadores usan el texto de un enlace, o el `alt` de su imagen, para saber de \
            qué trata la página a la que lleva. Quien usa un lector de pantalla solo oye la \
            dirección, o nada más que «enlace».",
        fix: "Si el enlace es una imagen, describe en su `alt` adónde lleva: el nombre del \
            producto, o el de la web si es el logotipo. Si es un icono, pon un texto dentro del \
            enlace; puede ser visible solo para lectores de pantalla. Cuando está en muchas \
            páginas suele venir de una plantilla: con un cambio se arreglan todas.",
    },
};

pub(crate) const GENERIC_LINK_TEXT: Texts = Texts {
    en: Text {
        title: "Link text that does not say where it leads",
        meaning: "Some pages link to this one with a text such as \"click here\" or \"read \
            more\", or with a lone sign such as an arrow. The usual ones in English and in \
            Spanish are recognised. It is not reported if the `alt`, `aria-label` or `title` of \
            the link, or another link of the same page, does say what is here, nor in the links between \
            the pages of a list.",
        why: "The text of a link tells people and search engines what they will find. \"Read \
            more\" could lead anywhere, so this page loses a chance to say what it is about.",
        fix: "Write the link so that it makes sense on its own: \"see the winter boots\" instead \
            of \"click here\". In a list of articles or products, make the title of each one a \
            link too.",
    },
    es: Text {
        title: "Texto de enlace que no dice adónde lleva",
        meaning: "Algunas páginas enlazan a esta con un texto como «haz clic aquí» o «leer más», \
            o con un signo suelto, como una flecha. Se reconocen los habituales en español y en \
            inglés. No se avisa si el `alt`, el `aria-label` o el `title` del enlace, u otro \
            enlace de la misma página, sí dicen qué hay aquí, ni en los enlaces entre las \
            páginas de un listado.",
        why: "El texto de un enlace dice a las personas y a los buscadores qué van a encontrar. \
            «Leer más» puede llevar a cualquier sitio, así que esta página pierde una ocasión de \
            explicar de qué trata.",
        fix: "Escribe el enlace de forma que se entienda por sí solo: «ver las botas de \
            invierno» en vez de «haz clic aquí». En una lista de artículos o de productos, haz \
            que el título de cada uno también sea un enlace.",
    },
};

pub(crate) const FEW_INLINKS: Texts = Texts {
    en: Text {
        title: "Indexable page linked from fewer than {inlinks_min}",
        meaning: "Search engines can index this page, but fewer than {inlinks_min} of the site \
            link to it. Links with nofollow do not count. The ones that go through a redirect \
            do. Pages with a link on the start page, the later pages of a list and sites with \
            fewer than {inlinks_site_min} to index are left out.",
        why: "The links of the site are how search engines and visitors find a page, and a sign \
            of how much it matters. One with hardly any looks secondary, and is lost if the only \
            page that links to it changes.",
        fix: "Go through the list and pick the pages that matter. Link to them from others on \
            the same subject: an article, a category, a list of related products. The rest can \
            stay as they are. If other pages link to a different address of this same page, \
            change those links to this one.",
    },
    es: Text {
        title: "Página indexable enlazada desde menos de {inlinks_min}",
        meaning: "Los buscadores pueden indexar esta página, pero en la web la enlazan menos de \
            {inlinks_min}. Los enlaces con nofollow no cuentan. Los que pasan por una \
            redirección, sí. Quedan fuera las páginas que se enlazan desde la de inicio, las \
            siguientes páginas de un listado y las webs con menos de {inlinks_site_min} \
            indexables.",
        why: "Los enlaces de la web son el camino por el que los buscadores y las personas \
            llegan a una página, y una señal de cuánto importa. Si casi no tiene, parece \
            secundaria, y se pierde en cuanto cambia la única página que la enlaza.",
        fix: "Repasa la lista y quédate con las páginas que importan. Enlázalas desde otras del \
            mismo tema: un artículo, una categoría, una lista de productos relacionados. Las \
            demás pueden quedarse como están. Si otras páginas enlazan a una dirección distinta \
            de esta misma página, cambia esos enlaces por esta.",
    },
};

pub(crate) const ONLY_NOFOLLOW_LINKS: Texts = Texts {
    en: Text {
        title: "Indexable page with only nofollow links",
        meaning: "Search engines can index this page, but every link to it in this site says \
            nofollow: in its `rel`, or in the meta robots or `X-Robots-Tag` of the page it is on.",
        why: "It gives two opposite orders. Search engines generally do not follow those links, \
            so they may not find the page or may take it for an unimportant one. And nofollow \
            does not keep it out of search results either.",
        fix: "If the page should be found, remove the nofollow from the links that lead to it. \
            If it should not, as with a login page or a filter, use a noindex to keep it out of \
            search results, or robots.txt so that it is not crawled.",
    },
    es: Text {
        title: "Página indexable a la que solo llegan enlaces nofollow",
        meaning: "Los buscadores pueden indexar esta página, pero todos los enlaces que tiene en \
            la web llevan nofollow: en su `rel`, o en la meta robots o la cabecera \
            `X-Robots-Tag` de la página en la que están.",
        why: "Son dos órdenes contrarias. Los buscadores no suelen seguir esos enlaces, así que \
            pueden no encontrar la página o tomarla por poco importante. Y el nofollow tampoco \
            la deja fuera de los resultados.",
        fix: "Si la página debe encontrarse, quita el nofollow de los enlaces que llevan a ella. \
            Si no debe, como una página de acceso o un filtro, usa un noindex para que no salga \
            en los resultados, o robots.txt para que no se rastree.",
    },
};

pub(crate) const PAGINATED_CANONICAL: Texts = Texts {
    en: Text {
        title: "Later page of a list with its canonical on the first",
        meaning: "By its address, this is the second page of a list or a later one, and its \
            canonical points to the first. The content of the two is not the same.",
        why: "A canonical is for pages with the same content. This one asks search engines to \
            keep only the first page, so they may ignore this one and the links to the articles \
            or products that are only here.",
        fix: "Give each page of the list its own address as canonical: that is what Google asks \
            for. Link each page to the next one with a normal `<a href>`. They can all have the \
            same title. `rel=\"next\"` and `rel=\"prev\"` do no harm, but Google no longer uses \
            them.",
    },
    es: Text {
        title: "Página 2 o siguiente de un listado con canonical a la primera",
        meaning: "Por su dirección, esta es la segunda página de un listado, o una posterior, y \
            su canonical apunta a la primera. El contenido de las dos no es el mismo.",
        why: "El canonical es para páginas con el mismo contenido. Este pide a los buscadores \
            que se queden solo con la primera página, así que pueden pasar por alto esta y los \
            enlaces a los artículos o productos que solo están aquí.",
        fix: "Pon como canonical de cada página del listado su propia dirección: es lo que pide \
            Google. Enlaza cada página con la siguiente con un `<a href>` normal. Todas pueden \
            tener el mismo title. `rel=\"next\"` y `rel=\"prev\"` no hacen daño, pero Google ya \
            no los usa.",
    },
};
