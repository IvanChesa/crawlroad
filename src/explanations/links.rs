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
