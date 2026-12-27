//! The texts of the rules in `checks/structured_data.rs`.
//!
//! What they say that Google does is in its documentation:
//! <https://developers.google.com/search/docs/appearance/structured-data/sd-policies>
//! and the page about each type.

use super::{Text, Texts};

pub(crate) const UNREADABLE: Texts = Texts {
    en: Text {
        title: "Structured data that cannot be read",
        meaning: "The page has a JSON-LD block that is not valid JSON. The finding says which \
            block it is, counting from the top of the page, and where it stops making sense. \
            Line 1 is the one of the `<script>` tag.",
        why: "A single mistake spoils the whole block: whoever cannot read it does not know \
            anything it says, and the page cannot get the rich results it was written for. Some \
            programs forgive some mistakes, but it is not something to count on.",
        fix: "Go to that place in the HTML of the page. The usual causes are a quotation mark \
            inside a text, which is written `\\\"`, a line break inside a text, which is written \
            `\\n`, and a comma after the last property. If other pages have the same mistake, \
            it is in the template or in the plugin that writes the block. The lasting solution \
            is to write it with a JSON function, such as `json_encode` or `JSON.stringify`, \
            instead of joining texts.",
    },
    es: Text {
        title: "Datos estructurados que no se pueden leer",
        meaning: "La página tiene un bloque JSON-LD que no es JSON válido. El aviso dice qué \
            bloque es, contando desde el principio de la página, y dónde deja de tener sentido. \
            La línea 1 es la de la etiqueta `<script>`.",
        why: "Un solo error estropea todo el bloque: quien no puede leerlo no se entera de nada \
            de lo que dice, y la página no puede conseguir los resultados enriquecidos para los \
            que se escribió. Algunos programas perdonan algunos errores, pero no conviene \
            confiar en ello.",
        fix: "Ve a ese punto del HTML de la página. Las causas habituales son unas comillas \
            dentro de un texto, que se escriben `\\\"`, un salto de línea dentro de un texto, que \
            se escribe `\\n`, y una coma detrás de la última propiedad. Si otras páginas tienen \
            el mismo error, está en la plantilla o en el plugin que escribe el bloque. Lo que \
            lo arregla para siempre es escribirlo con una función de JSON, como `json_encode` o \
            `JSON.stringify`, en lugar de juntar textos.",
    },
};

pub(crate) const MISSING_PROPERTY: Texts = Texts {
    en: Text {
        title: "Structured data without a required property",
        meaning: "The JSON-LD of the page describes something that Google can show as a rich \
            result, such as a product, a recipe or an event, but it lacks properties that Google \
            requires for it, or they are empty. `offers.price` is the `price` inside `offers`. \
            What Google only recommends is not reported, nor are the types it does not use.",
        why: "Google does not show a rich result, such as the price or the stars, for something \
            that lacks a required property. The page can still appear as a normal result.",
        fix: "Add those properties with the same information that people see on the page. If \
            other pages lack the same, change it in the template or in the plugin that writes \
            it. Do not make anything up to fill them in: if a product has no price and no \
            reviews, for example, it cannot have that rich result and it can stay as it is. \
            Check the change with Google's Rich Results Test.",
    },
    es: Text {
        title: "Datos estructurados sin una propiedad obligatoria",
        meaning: "El JSON-LD de la página describe algo que Google puede mostrar como resultado \
            enriquecido, como un producto, una receta o un evento, pero le faltan propiedades \
            que Google exige, o están vacías. `offers.price` es el `price` que va dentro de \
            `offers`. No se avisa de lo que Google solo recomienda ni de los tipos que no usa.",
        why: "Google no muestra un resultado enriquecido, con el precio o las estrellas por \
            ejemplo, de algo a lo que le falta una propiedad obligatoria. La página puede seguir \
            apareciendo como un resultado normal.",
        fix: "Añade esas propiedades con la misma información que se ve en la página. Si a otras \
            páginas les falta lo mismo, cámbialo en la plantilla o en el plugin que lo escribe. \
            No inventes nada para rellenarlas: si un producto no tiene precio ni reseñas, por \
            ejemplo, no puede tener ese resultado enriquecido y se puede quedar como está. \
            Comprueba el cambio con la prueba de resultados enriquecidos de Google.",
    },
};
