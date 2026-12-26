//! The texts of the rules in `checks/hreflang.rs`.
//!
//! What they say that Google does is in its documentation:
//! <https://developers.google.com/search/docs/specialty/international/localized-versions>

use super::{Text, Texts};

pub(crate) const INVALID_CODE: Texts = Texts {
    en: Text {
        title: "hreflang with a code that is not valid",
        meaning: "The page names versions of itself for other languages, but some of the codes \
            it gives them do not exist or are not written the right way.",
        why: "Search engines read the code to know who each version is for. If they do not \
            recognise it, they may ignore it in part or altogether. In `en-UK`, for example, \
            Google ignores the region.",
        fix: "Write the language with its two-letter ISO 639-1 code and, if you need it, a \
            hyphen and the two-letter ISO 3166-1 code of the country: `es`, `es-MX`, `en-GB`. \
            A country alone is not valid, nor are areas such as `EU` or `419`. The version \
            for everybody else is `x-default`.",
    },
    es: Text {
        title: "hreflang con un código no válido",
        meaning: "La página indica sus versiones para otros idiomas, pero algunos de los \
            códigos que les da no existen o están mal escritos.",
        why: "Los buscadores usan el código para saber a quién va dirigida cada versión. Si no \
            lo reconocen, puede que lo ignoren en parte o del todo. En `en-UK`, por ejemplo, Google \
            ignora la región.",
        fix: "Escribe el idioma con su código ISO 639-1 de dos letras y, si hace falta, un \
            guion y el código ISO 3166-1 de dos letras del país: `es`, `es-MX`, `en-GB`. No \
            vale un país solo ni zonas como `EU` o `419`. La versión para todos los demás es \
            `x-default`.",
    },
};

pub(crate) const BROKEN_TARGET: Texts = Texts {
    en: Text {
        title: "hreflang points to a URL that cannot be indexed",
        meaning: "Other pages name this URL in their hreflang as a version for another \
            language, but it redirects, answers with an error, could not be fetched, is \
            blocked by robots.txt or has a noindex. Only URLs seen in this crawl are checked. \
            An `x-default` with a temporary redirect is not reported: it may be sending each \
            visitor to their language.",
        why: "hreflang asks search engines to show this URL to the people who speak its \
            language. They cannot show a URL that they cannot index, so those people get \
            another version or none.",
        fix: "In the pages that name it, change the hreflang to the final address of a page \
            that answers 200 and can be indexed. If that version no longer exists, remove it \
            from all of them. If it should be working, repair the page.",
    },
    es: Text {
        title: "hreflang que apunta a una URL que no se puede indexar",
        meaning: "Otras páginas indican esta URL en su hreflang como versión para otro idioma, \
            pero redirige, da error, no responde, está bloqueada por robots.txt o tiene un \
            noindex. Solo se comprueban las URL vistas en este rastreo. No se avisa de un \
            `x-default` con una redirección temporal: puede estar llevando a cada visitante a \
            su idioma.",
        why: "Con hreflang pides a los buscadores que muestren esta URL a quien habla su \
            idioma. No pueden mostrar una URL que no pueden indexar, así que esas personas \
            verán otra versión o ninguna.",
        fix: "En las páginas que la indican, cambia el hreflang por la dirección final de una \
            página que responda 200 y sea indexable. Si esa versión ya no existe, quítala de \
            todas. Si debería funcionar, arregla la página.",
    },
};

pub(crate) const MISSING_RETURN: Texts = Texts {
    en: Text {
        title: "hreflang without a link back",
        meaning: "Other pages name this one in their hreflang as a version for another \
            language, but this page does not name them in its own. The HTML, the HTTP headers \
            and the sitemaps are all taken into account.",
        why: "The link has to go both ways, so that nobody can claim another site's page as a \
            version of theirs. When it does not, Google may ignore the hreflang between the \
            two pages.",
        fix: "Give this page the same list of versions as the others, itself included. If it \
            is not a version of those pages, remove it from their hreflang. The usual cause is \
            a template that names the start page of the other language instead of the same page \
            in that language.",
    },
    es: Text {
        title: "hreflang sin enlace de vuelta",
        meaning: "Otras páginas indican esta en su hreflang como versión para otro idioma, \
            pero esta no las indica a ellas en el suyo. Se tienen en cuenta el HTML, las \
            cabeceras HTTP y los sitemaps.",
        why: "El enlace tiene que ir en los dos sentidos, para que nadie pueda presentar una \
            página ajena como versión de la suya. Si falta uno, puede que Google ignore el \
            hreflang entre las dos páginas.",
        fix: "Pon en esta página la misma lista de versiones que en las demás, incluida ella \
            misma. Si no es una versión de esas páginas, quítala de su hreflang. La causa \
            habitual es una plantilla que indica la portada del otro idioma en lugar de la \
            misma página en ese idioma.",
    },
};

pub(crate) const CANONICALISED: Texts = Texts {
    en: Text {
        title: "hreflang and canonical contradict each other",
        meaning: "This page is named in hreflang as the version for a language, but its \
            canonical says that the main version is another URL, which is not in the same \
            language or is not named for it. Two versions in the same language, such as \
            `de-AT` and `de-DE`, are not reported.",
        why: "hreflang asks search engines to show this page and the canonical asks them to \
            show the other one instead. If they follow the canonical, this version does not \
            appear in the results of its language.",
        fix: "If this page is a version of its own, its canonical should be its own URL: a \
            translation is not a copy. If the main version is the other URL, name that one in \
            the hreflang of all the versions.",
    },
    es: Text {
        title: "hreflang y canonical se contradicen",
        meaning: "hreflang indica esta página como la versión para un idioma, pero su canonical \
            dice que la versión principal es otra URL, que no está en el mismo idioma o que \
            hreflang no indica para él. No se avisa de dos versiones en el mismo idioma, como \
            `de-AT` y `de-DE`.",
        why: "hreflang pide a los buscadores que muestren esta página y el canonical, que \
            muestren la otra en su lugar. Si hacen caso al canonical, esta versión no aparece \
            en los resultados de su idioma.",
        fix: "Si esta página es una versión con entidad propia, su canonical debe ser su propia \
            URL: una traducción no es una copia. Si la versión principal es la otra URL, \
            indica esa en el hreflang de todas las versiones.",
    },
};

pub(crate) const MISSING_SELF: Texts = Texts {
    en: Text {
        title: "hreflang does not include the page itself",
        meaning: "The page names its versions for other languages, but it is not in the list \
            itself.",
        why: "Google asks every version to list itself as well as the others. Without it, the \
            page does not say which language or region it is for.",
        fix: "Add the page to its own hreflang, with its code and its exact address. It is \
            easiest when all the versions carry the same complete list.",
    },
    es: Text {
        title: "hreflang que no incluye la propia página",
        meaning: "La página indica sus versiones para otros idiomas, pero ella misma no está en \
            la lista.",
        why: "Google pide que cada versión se incluya a sí misma además de las otras. Si \
            falta, la página no dice para qué idioma o región es.",
        fix: "Añade la página a su propio hreflang, con su código y su dirección exacta. Lo más \
            fácil es que todas las versiones lleven la misma lista completa.",
    },
};

pub(crate) const MISSING_X_DEFAULT: Texts = Texts {
    en: Text {
        title: "hreflang without x-default",
        meaning: "The page names its versions for some languages, but not the one for everybody \
            else, which is `x-default`.",
        why: "It is optional. With it, you choose what people see when none of your versions \
            is in their language. Without it, search engines choose.",
        fix: "Add an entry with `hreflang=\"x-default\"` to all the versions. It can point to a \
            page where people choose their language or to the version that most of them will \
            understand.",
    },
    es: Text {
        title: "hreflang sin x-default",
        meaning: "La página indica sus versiones para algunos idiomas, pero no la que es para \
            todos los demás: `x-default`.",
        why: "Es opcional. Con ella eliges qué ve quien no tiene ninguna versión en su idioma. \
            Sin ella, eligen los buscadores.",
        fix: "Añade una entrada con `hreflang=\"x-default\"` en todas las versiones. Puede \
            apuntar a una página para elegir idioma o a la versión que entienda más gente.",
    },
};
