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
        meaning: "The page has no main heading (`<h1>`) with text in it. A heading that \
            contains only an image, such as a logo, is reported too.",
        why: "The main heading tells visitors and search engines what the page is about. \
            People who use a screen reader often move through a page by its headings.",
        fix: "Add an `<h1>` with the subject of the page at the start of its content. If the \
            page already shows a large heading, it may only need the right tag.",
    },
    es: Text {
        title: "Página sin <h1>",
        meaning: "La página no tiene un encabezado principal (`<h1>`) con texto. También \
            aparece aquí si dentro del `<h1>` solo hay una imagen, como un logotipo.",
        why: "El encabezado principal dice a las personas y a los buscadores de qué trata la \
            página. Quien usa un lector de pantalla suele moverse por ella de encabezado en \
            encabezado.",
        fix: "Añade un `<h1>` con el tema de la página al principio del contenido. Si ya se \
            ve un titular grande, quizá solo le falte la etiqueta correcta.",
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
