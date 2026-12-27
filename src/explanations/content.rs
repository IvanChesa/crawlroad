//! The texts of the rules in `checks/content.rs`.

use super::{Text, Texts};

pub(crate) const DUPLICATE_CONTENT: Texts = Texts {
    en: Text {
        title: "Identical text on several indexable pages",
        meaning: "Two or more pages that can appear in search results have exactly the same \
            text, menus and footers included.",
        why: "Search engines usually show only one of the copies, and it may not be the one \
            you want. Links to the page are also spread over several addresses.",
        fix: "Choose the version you want to keep. Redirect the others to it or, if they \
            have to stay online, make it their canonical. If the pages look different in a \
            browser, their content is probably added with JavaScript, which this crawler \
            does not run: check that the server sends the text of each page.",
    },
    es: Text {
        title: "Texto idéntico en varias páginas indexables",
        meaning: "Dos o más páginas que pueden aparecer en los resultados de búsqueda tienen \
            exactamente el mismo texto, incluidos los menús y el pie.",
        why: "Los buscadores suelen mostrar solo una de las copias, y puede que no sea la que \
            quieres. Además, los enlaces se reparten entre varias direcciones.",
        fix: "Elige la versión que quieres conservar. Redirige las demás a ella o, si tienen \
            que seguir publicadas, ponla como su canonical. Si en el navegador se ven \
            distintas, lo más probable es que su contenido se añada con JavaScript, que este \
            rastreador no ejecuta: comprueba que el servidor envía el texto de cada página.",
    },
};

pub(crate) const MISSING_H1: Texts = Texts {
    en: Text {
        title: "Page without an <h1>",
        meaning: "The page has no main heading (`<h1>`) with text in it. If there is only an \
            image inside, such as a logo, its `alt` counts as text.",
        why: "The main heading tells visitors and search engines what the page is about. \
            People who use a screen reader often move through a page by its headings.",
        fix: "Add an `<h1>` with the subject of the page at the start of its content. If the \
            page already shows a large heading, it may only need the right tag or, if it is an \
            image, an `alt`.",
    },
    es: Text {
        title: "Página sin <h1>",
        meaning: "La página no tiene un encabezado principal (`<h1>`) con texto. Si dentro \
            solo hay una imagen, como un logotipo, cuenta como texto su `alt`.",
        why: "El encabezado principal dice a las personas y a los buscadores de qué trata la \
            página. Quien usa un lector de pantalla suele moverse por ella de encabezado en \
            encabezado.",
        fix: "Añade un `<h1>` con el tema de la página al principio del contenido. Si ya se \
            ve un titular grande, quizá solo le falte la etiqueta correcta o, si es una imagen, \
            el `alt`.",
    },
};

pub(crate) const IMAGE_MISSING_ALT: Texts = Texts {
    en: Text {
        title: "Images without an alt attribute",
        meaning: "Some images on the page have no `alt` attribute, the text that describes \
            an image to those who cannot see it. An empty one (`alt=\"\"`) is correct for \
            decoration and is not reported.",
        why: "People who use a screen reader do not know what the image shows, or hear its \
            file name instead. Search engines also use this text to understand the image.",
        fix: "Describe in a few words what each image shows. If it is only decoration, add \
            an empty `alt=\"\"` so that screen readers skip it.",
    },
    es: Text {
        title: "Imágenes sin atributo alt",
        meaning: "Hay imágenes en la página sin atributo `alt`, el texto que las describe a \
            quien no puede verlas. Un `alt` vacío (`alt=\"\"`) es correcto en las imágenes \
            decorativas y no aparece aquí.",
        why: "Quien usa un lector de pantalla no sabe qué muestra la imagen, o escucha el \
            nombre del archivo. Los buscadores también usan este texto para entenderla.",
        fix: "Describe en pocas palabras lo que muestra cada imagen. Si solo es decorativa, \
            ponle un `alt=\"\"` vacío para que los lectores de pantalla se la salten.",
    },
};

pub(crate) const MULTIPLE_H1: Texts = Texts {
    en: Text {
        title: "More than one <h1>",
        meaning: "The page has more than one main heading (`<h1>`) with text in it.",
        why: "It is allowed, and search engines can handle it. But when several headings \
            claim to be the main one, the subject of the page is less clear, above all to \
            people who use a screen reader.",
        fix: "Keep one `<h1>` for the subject of the page and turn the others into `<h2>`. \
            If the page is organised that way on purpose, it can stay.",
    },
    es: Text {
        title: "Más de un <h1>",
        meaning: "La página tiene más de un encabezado principal (`<h1>`) con texto.",
        why: "Está permitido y los buscadores saben interpretarlo. Pero si varios encabezados \
            dicen ser el principal, cuesta más saber de qué trata la página, sobre todo con \
            un lector de pantalla.",
        fix: "Deja un `<h1>` para el tema de la página y convierte los demás en `<h2>`. Si la \
            página está organizada así a propósito, puedes dejarla como está.",
    },
};

pub(crate) const SOFT_404: Texts = Texts {
    en: Text {
        title: "Page that says it does not exist, but answers 200",
        meaning: "The page tells visitors that what they are looking for is not there, but the \
            server says that all is well (200) instead of 404. It is known by what its title, \
            its heading or its text say, in English or in Spanish, or because the site gives \
            the same page to an address that does not exist.",
        why: "Search engines work out that it is an error page and leave it out, after visiting \
            it as many times as a good one. And as it does not look like an error, the links that \
            lead to it stay broken without anybody noticing.",
        fix: "Make the address answer 404 or 410. If the content has moved, redirect it with a \
            301 to its new address. Then remove or update the links that point to it, and take \
            it out of the sitemap.",
    },
    es: Text {
        title: "Página que dice que no existe, pero responde 200",
        meaning: "La página avisa de que lo que se busca no está, pero el servidor dice que todo \
            va bien (200) en vez de responder 404. Se sabe por lo que dicen su title, su \
            encabezado o su texto, en español o en inglés, o porque la web da esa misma página \
            en una dirección que no existe.",
        why: "Los buscadores acaban deduciendo que es una página de error y la descartan, después \
            de visitarla tanto como a una buena. Y como no parece un error, los enlaces que \
            llevan a ella siguen rotos sin que nadie se dé cuenta.",
        fix: "Haz que esa dirección responda 404 o 410. Si el contenido ha cambiado de sitio, \
            redirígela con un 301 a la dirección nueva. Después quita o actualiza los enlaces que \
            apuntan a ella y sácala del sitemap.",
    },
};

pub(crate) const NEAR_DUPLICATE_CONTENT: Texts = Texts {
    en: Text {
        title: "Almost the same text as another page",
        meaning: "At least {near_duplicate_percent} of the text of this page is in another one \
            that can also appear in search results, and the other way round. Menus, footers and \
            whatever most pages of the site repeat do not count. Pages with exactly the same \
            text, those of one list and those that hreflang joins are not reported here.",
        why: "Search engines usually choose one of the pages that say the same and leave out the \
            others, and it may not be the one you want. It is common in pages made from a \
            template that only change a city or a colour.",
        fix: "If the pages are for different things, give each one what only it can say. If they \
            are the same one with small changes, keep the best and redirect the others to it, or \
            make it their canonical.",
    },
    es: Text {
        title: "Texto casi igual al de otra página",
        meaning: "Al menos el {near_duplicate_percent} del texto de esta página está en otra que \
            también puede aparecer en los resultados de búsqueda, y al revés. No cuentan los \
            menús, los pies ni lo que repite la mayoría de las páginas. Las que tienen \
            exactamente el mismo texto, las de un mismo listado y las que une hreflang no \
            aparecen aquí.",
        why: "Entre las páginas que dicen lo mismo, los buscadores suelen elegir una y descartar \
            las demás, y puede que no sea la que quieres. Es habitual en páginas hechas con una \
            plantilla en las que solo cambia una ciudad o un color.",
        fix: "Si las páginas son para cosas distintas, da a cada una lo que solo ella puede \
            contar. Si son la misma con pequeños cambios, quédate con la mejor y redirige las \
            demás a ella, o ponla como su canonical.",
    },
};

pub(crate) const THIN_CONTENT: Texts = Texts {
    en: Text {
        title: "Page with fewer than {words_min} words of its own",
        meaning: "Without its menus, its footer and whatever most pages of the site repeat, the \
            page has fewer than {words_min} words.",
        why: "There is no minimum to appear in search results, and a contact page or a gallery \
            can do its job with a few words. But a page that hardly says anything seldom answers \
            what somebody was looking for.",
        fix: "Ask yourself what somebody who arrives from a search needs to find on the page. If \
            it is not there, add it, or join the page with another one. If the page is useful but \
            not for search results, a `noindex` is enough. If you see much more text in a \
            browser, it is added with JavaScript, which this crawler does not run: check that \
            the server sends it.",
    },
    es: Text {
        title: "Página con menos de {words_min} palabras propias",
        meaning: "Sin sus menús, su pie y lo que repite la mayoría de las páginas de la web, la \
            página tiene menos de {words_min} palabras.",
        why: "No hay un mínimo para salir en los buscadores, y a una página de contacto o a una \
            galería les pueden bastar unas pocas. Pero una página que apenas dice nada rara vez \
            responde a lo que alguien estaba buscando.",
        fix: "Piensa qué necesita encontrar quien llega desde un buscador. Si no está, añádelo o \
            une la página con otra. Si es útil, pero no para los buscadores, basta con un \
            `noindex`. Si en el navegador se ve mucho más texto, se añade con JavaScript, que \
            este rastreador no ejecuta: comprueba que el servidor lo envía.",
    },
};
