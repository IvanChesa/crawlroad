//! The texts of the rules in `checks/metadata.rs`.

use super::{Text, Texts};

pub(crate) const MISSING_TITLE: Texts = Texts {
    en: Text {
        title: "Page without a <title>",
        meaning: "The page has no `<title>` in its `<head>`, or the title is empty.",
        why: "The title is normally the headline of the page in search results, and the text \
            of its browser tab. Without it, search engines have to make one up from the rest \
            of the page.",
        fix: "Add a `<title>` that says what this page is about, different from the title of \
            every other page. Between {title_min} and {title_max} characters is a good length.",
    },
    es: Text {
        title: "Página sin <title>",
        meaning: "La página no tiene `<title>` en el `<head>`, o lo tiene vacío.",
        why: "El title suele ser el titular de la página en los resultados de búsqueda y el \
            texto de su pestaña en el navegador. Si falta, los buscadores tienen que \
            inventarse uno a partir del resto de la página.",
        fix: "Añade un `<title>` que diga de qué trata esta página y que no se repita en \
            ninguna otra. Una buena longitud es entre {title_min} y {title_max} caracteres.",
    },
};

pub(crate) const DUPLICATE_TITLE: Texts = Texts {
    en: Text {
        title: "Same <title> on several indexable pages",
        meaning: "Two or more pages that can appear in search results have the same title. \
            Capital letters are ignored in the comparison. The pages of one list (`/blog`, \
            `/blog?page=2`…) can share it.",
        why: "Neither people nor search engines can tell the pages apart by their title, so \
            the result that appears may not be the page you would choose.",
        fix: "Give each page a title that names what is different about it. If the pages are \
            really the same, keep one and redirect the others to it, or make it their \
            canonical.",
    },
    es: Text {
        title: "Mismo <title> en varias páginas indexables",
        meaning: "Dos o más páginas que pueden aparecer en los resultados de búsqueda tienen \
            el mismo title. Al comparar no se distinguen mayúsculas y minúsculas. Las páginas de \
            un mismo listado (`/blog`, `/blog?page=2`…) pueden compartirlo.",
        why: "Ni las personas ni los buscadores pueden distinguir esas páginas por el title, \
            así que en los resultados puede salir una que no es la que tú elegirías.",
        fix: "Pon en cada página un title que diga qué tiene de distinto. Si en realidad son \
            la misma página, quédate con una y redirige las demás a ella, o ponla como su \
            canonical.",
    },
};

pub(crate) const DUPLICATE_DESCRIPTION: Texts = Texts {
    en: Text {
        title: "Same meta description on several indexable pages",
        meaning: "Two or more pages that can appear in search results have the same meta \
            description. Capital letters are ignored in the comparison. The pages of one list \
            (`/blog`, `/blog?page=2`…) can share it.",
        why: "The description can appear under the title in search results. One that is \
            repeated does not say what each page offers, and search engines often replace it \
            with text from the page.",
        fix: "Write a description for each page, starting with the most important ones. For \
            the rest, no description is better than a repeated one: search engines will pick \
            a passage from the page.",
    },
    es: Text {
        title: "Misma meta description en varias páginas indexables",
        meaning: "Dos o más páginas que pueden aparecer en los resultados de búsqueda tienen \
            la misma meta description. Al comparar no se distinguen mayúsculas y minúsculas. Las \
            páginas de un mismo listado (`/blog`, `/blog?page=2`…) pueden compartirla.",
        why: "La meta description puede aparecer debajo del title en los resultados de \
            búsqueda. Si se repite, no dice qué ofrece cada página, y los buscadores suelen \
            cambiarla por un texto de la propia página.",
        fix: "Escribe una para cada página, empezando por las más importantes. En las demás \
            es mejor no poner ninguna que repetirla: los buscadores elegirán un fragmento de \
            la página.",
    },
};

pub(crate) const MULTIPLE_TITLES: Texts = Texts {
    en: Text {
        title: "More than one <title>",
        meaning: "The page has more than one `<title>` in its `<head>`.",
        why: "Only one can be used. Browsers show the first, and search engines may not \
            choose the one you meant.",
        fix: "Keep one `<title>` and remove the rest. The usual cause is that two parts of \
            the site write it, such as the theme and an SEO plugin: switch it off in one of \
            them.",
    },
    es: Text {
        title: "Más de un <title>",
        meaning: "La página tiene más de un `<title>` en el `<head>`.",
        why: "Solo se puede usar uno. Los navegadores muestran el primero, y los buscadores \
            quizá no elijan el que tú querías.",
        fix: "Deja un solo `<title>` y quita los demás. Lo habitual es que lo escriban dos \
            partes de la web, como el tema y un plugin de SEO: desactívalo en una de ellas.",
    },
};

pub(crate) const MULTIPLE_DESCRIPTIONS: Texts = Texts {
    en: Text {
        title: "More than one meta description",
        meaning: "The page has more than one meta description.",
        why: "You cannot know which one search engines will use, and they may use neither.",
        fix: "Keep one and remove the rest. The usual cause is that two parts of the site \
            write it, such as the theme and an SEO plugin: switch it off in one of them.",
    },
    es: Text {
        title: "Más de una meta description",
        meaning: "La página tiene más de una meta description.",
        why: "No puedes saber cuál usarán los buscadores, y puede que no usen ninguna.",
        fix: "Deja una sola y quita las demás. Lo habitual es que la escriban dos partes de \
            la web, como el tema y un plugin de SEO: desactívala en una de ellas.",
    },
};

pub(crate) const MISSING_DESCRIPTION: Texts = Texts {
    en: Text {
        title: "Page without a meta description",
        meaning: "The page has no meta description, or it is empty.",
        why: "Search engines will take a passage from the page to show under its title. That \
            often works well, but you lose the chance to say in your own words why the page \
            is worth a visit.",
        fix: "Write one for the pages that matter most in search, between {description_min} \
            and {description_max} characters long. For large groups of similar pages, build it \
            from a template with the details of each one.",
    },
    es: Text {
        title: "Página sin meta description",
        meaning: "La página no tiene meta description, o la tiene vacía.",
        why: "Los buscadores mostrarán debajo del title un fragmento de la página. Muchas \
            veces queda bien, pero pierdes la ocasión de explicar con tus palabras por qué \
            merece la visita.",
        fix: "Escribe una para las páginas que más te importan en buscadores, de entre \
            {description_min} y {description_max} caracteres. Si tienes muchas páginas \
            parecidas, genérala con una plantilla que incluya los datos de cada una.",
    },
};

pub(crate) const MISSING_LANG: Texts = Texts {
    en: Text {
        title: "No lang attribute on <html>",
        meaning: "The page does not say what language it is in: its `<html>` tag has no \
            `lang` attribute, or it is empty.",
        why: "Screen readers use it to choose the right pronunciation, and browsers to offer \
            a translation. It matters more for accessibility than for search, because search \
            engines mostly work out the language from the text.",
        fix: "Add the language of the page to the tag, for example `<html lang=\"en\">` for \
            English. In most sites it is a single change in the template.",
    },
    es: Text {
        title: "Etiqueta <html> sin atributo lang",
        meaning: "La página no dice en qué idioma está: la etiqueta `<html>` no tiene \
            atributo `lang`, o lo tiene vacío.",
        why: "Los lectores de pantalla lo usan para pronunciar bien el texto, y los \
            navegadores, para ofrecer la traducción. Importa más por accesibilidad que por \
            SEO, porque los buscadores suelen deducir el idioma del propio texto.",
        fix: "Añade a la etiqueta el idioma de la página, por ejemplo `<html lang=\"es\">` si \
            está en español. En la mayoría de las webs es un solo cambio en la plantilla.",
    },
};

pub(crate) const MISSING_VIEWPORT: Texts = Texts {
    en: Text {
        title: "No viewport meta tag (not mobile-friendly)",
        meaning: "The page has no viewport tag, the one that tells phones to fit the page to \
            their screen.",
        why: "Without it, phones draw the page as if for a computer screen and shrink it, so \
            the text is too small to read. Google uses the mobile version of a site for its \
            results.",
        fix: "Add `<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">` \
            to the `<head>`, usually in the template. Then check the page on a phone, because \
            the design may need changes too.",
    },
    es: Text {
        title: "Página sin etiqueta viewport (no adaptada al móvil)",
        meaning: "La página no tiene la etiqueta viewport, la que indica a los móviles que la \
            ajusten a su pantalla.",
        why: "Sin ella, el móvil dibuja la página como si fuera para un ordenador y la \
            encoge, así que el texto queda demasiado pequeño para leerlo. Google usa la \
            versión móvil de las webs para sus resultados.",
        fix: "Añade `<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">` \
            al `<head>`, normalmente en la plantilla. Después, revisa la página en un móvil, \
            porque quizá también haya que adaptar el diseño.",
    },
};

pub(crate) const TITLE_TOO_LONG: Texts = Texts {
    en: Text {
        title: "Title longer than {title_max} characters",
        meaning: "The title of the page has more than {title_max} characters.",
        why: "Search results have limited room and usually cut long titles, so people may \
            not see the end. The exact point depends on the width of the letters and on the \
            screen.",
        fix: "Put the important words first. If what gets cut is needed to understand the \
            title, shorten it. If it is only the name of the site, it can stay.",
    },
    es: Text {
        title: "Title de más de {title_max} caracteres",
        meaning: "El title de la página tiene más de {title_max} caracteres.",
        why: "En los resultados de búsqueda hay poco sitio y un title largo suele salir \
            cortado, así que puede que el final no se vea. El punto exacto depende del ancho \
            de las letras y de la pantalla.",
        fix: "Pon lo importante al principio. Si lo que se corta hace falta para entender el \
            title, acórtalo. Si solo es el nombre de la web, puedes dejarlo.",
    },
};

pub(crate) const TITLE_TOO_SHORT: Texts = Texts {
    en: Text {
        title: "Title shorter than {title_min} characters",
        meaning: "The title of the page has fewer than {title_min} characters.",
        why: "A title such as \"Home\" or \"Services\" does not tell people who see it in \
            search results what they will find, or whose page it is.",
        fix: "Add what makes the page specific: the product, the subject, the place or the \
            name of the business. If the title is already clear, it can stay.",
    },
    es: Text {
        title: "Title de menos de {title_min} caracteres",
        meaning: "El title de la página tiene menos de {title_min} caracteres.",
        why: "Un title como «Inicio» o «Servicios» no le dice a quien lo ve en los resultados \
            de búsqueda qué va a encontrar ni de quién es la página.",
        fix: "Añade lo que hace única a la página: el producto, el tema, el lugar o el nombre \
            del negocio. Si el title ya se entiende, puedes dejarlo.",
    },
};

pub(crate) const DESCRIPTION_TOO_LONG: Texts = Texts {
    en: Text {
        title: "Meta description longer than {description_max} characters",
        meaning: "The meta description of the page has more than {description_max} characters.",
        why: "Search results usually cut long descriptions, often in the middle of a \
            sentence.",
        fix: "Say the most important thing within the first {description_max} characters. What comes after \
            does no harm, but people may not see it.",
    },
    es: Text {
        title: "Meta description de más de {description_max} caracteres",
        meaning: "La meta description de la página tiene más de {description_max} caracteres.",
        why: "En los resultados de búsqueda, las largas suelen salir cortadas, a menudo a \
            mitad de frase.",
        fix: "Cuenta lo más importante en los primeros {description_max} caracteres. Lo que venga después \
            no hace daño, pero quizá no se vea.",
    },
};

pub(crate) const DESCRIPTION_TOO_SHORT: Texts = Texts {
    en: Text {
        title: "Meta description shorter than {description_min} characters",
        meaning: "The meta description of the page has fewer than {description_min} characters.",
        why: "There is room to say more, and search engines may replace a very short \
            description with text from the page.",
        fix: "Use the space to say what visitors will find on the page and why it is useful \
            to them.",
    },
    es: Text {
        title: "Meta description de menos de {description_min} caracteres",
        meaning: "La meta description de la página tiene menos de {description_min} caracteres.",
        why: "Queda sitio para contar más, y los buscadores pueden cambiar una tan corta por \
            un texto de la página.",
        fix: "Aprovecha el espacio para decir qué hay en la página y por qué le sirve a quien \
            la visita.",
    },
};
