//! The texts of the rules in `checks/addresses.rs`.

use super::{Text, Texts};

pub(crate) const CASE_DUPLICATE: Texts = Texts {
    en: Text {
        title: "Same page with upper and lower case in its URL",
        meaning: "This page answers at two addresses that only differ in upper and lower case, \
            such as `/Shoes` and `/shoes`, and search engines can index both. It is reported \
            once for the whole site, with how many URLs are repeated. Upper case in a URL that \
            is not repeated is not a problem and is not reported.",
        why: "To a search engine they are two different URLs. It visits both, divides the links \
            between them and shows only one, which may not be the one you want.",
        fix: "Choose one way of writing the URLs, usually all in lower case, and redirect the \
            others to it with a 301. One rule in the server is normally enough. If you cannot \
            redirect, set the good address as the canonical of both. Then change the links that \
            use the other one.",
    },
    es: Text {
        title: "La misma página con mayúsculas y minúsculas en su URL",
        meaning: "Esta página responde en dos direcciones que solo se diferencian en las \
            mayúsculas, como `/Zapatos` y `/zapatos`, y los buscadores pueden indexar las dos. \
            Se avisa una vez para toda la web, con cuántas URL están repetidas. Las mayúsculas \
            de una URL que no está repetida no son un problema y no aparecen aquí.",
        why: "Para un buscador son dos URL distintas. Visita las dos, reparte los enlaces entre \
            ellas y muestra solo una, que puede no ser la que quieres.",
        fix: "Elige una forma de escribir las URL, normalmente todo en minúsculas, y redirige las \
            demás a ella con un 301. Suele bastar con una regla en el servidor. Si no puedes \
            redirigir, pon la dirección buena como canonical de las dos. Después, cambia los \
            enlaces que usan la otra.",
    },
};

pub(crate) const TRAILING_SLASH_DUPLICATE: Texts = Texts {
    en: Text {
        title: "Same page with and without a slash at the end of its URL",
        meaning: "This page answers with a slash at the end of its address and without it, such \
            as `/shoes/` and `/shoes`, and search engines can index both. It is reported once \
            for the whole site, with how many URLs are repeated. If one of them redirects to the \
            other, all is well.",
        why: "To a search engine they are two different URLs. It visits both, divides the links \
            between them and shows only one, which may not be the one you want.",
        fix: "Choose one of the two, whichever the site uses most, and redirect the other to it \
            with a 301. It is usually one setting of the server or of the content manager. If \
            you cannot redirect, set the good address as the canonical of both. Then change the \
            links that use the other one.",
    },
    es: Text {
        title: "La misma página con y sin barra al final de su URL",
        meaning: "Esta página responde con una barra al final de su dirección y sin ella, como \
            `/zapatos/` y `/zapatos`, y los buscadores pueden indexar las dos. Se avisa una vez \
            para toda la web, con cuántas URL están repetidas. Si una redirige a la otra, está \
            bien.",
        why: "Para un buscador son dos URL distintas. Visita las dos, reparte los enlaces entre \
            ellas y muestra solo una, que puede no ser la que quieres.",
        fix: "Elige una de las dos, la que más use la web, y redirige la otra a ella con un 301. \
            Suele ser un solo ajuste del servidor o del gestor de contenidos. Si no puedes \
            redirigir, pon la dirección buena como canonical de las dos. Después, cambia los \
            enlaces que usan la otra.",
    },
};

pub(crate) const PARAMETER_DUPLICATE: Texts = Texts {
    en: Text {
        title: "Same page with different parameters in its URL",
        meaning: "This page answers at several addresses that only differ in the order of their \
            parameters, or in parameters that do not change it, and search engines can index \
            them all. Those are the ones of campaigns (`utm_source`, `gclid`…), the ones of a \
            session, and any other when the page without it has exactly the same text. It is \
            reported once for the whole site.",
        why: "Each combination is one more URL to a search engine. It spends its visits on \
            copies, divides the links between them and may show the one with the parameter.",
        fix: "Give all of them the address without those parameters as their canonical, and use \
            that address in the links of the site too. Keep the session in a cookie, not in the \
            URL. If the page does look different with the parameter in a browser, its content is \
            probably added with JavaScript, which this crawler does not run: check that the \
            server sends the text of each one.",
    },
    es: Text {
        title: "La misma página con distintos parámetros en su URL",
        meaning: "Esta página responde en varias direcciones que solo se diferencian en el orden \
            de sus parámetros, o en parámetros que no la cambian, y los buscadores pueden \
            indexarlas todas. Son los de campañas (`utm_source`, `gclid`…), los de sesión y \
            cualquier otro si la página sin él tiene exactamente el mismo texto. Se avisa una \
            vez para toda la web.",
        why: "Para un buscador, cada combinación es una URL más. Gasta sus visitas en copias, \
            reparte los enlaces entre ellas y puede acabar mostrando la que lleva el parámetro.",
        fix: "Pon en todas, como canonical, la dirección sin esos parámetros, y úsala también en \
            los enlaces de la web. Guarda la sesión en una cookie, no en la URL. Si en el \
            navegador la página sí cambia con el parámetro, lo más probable es que su contenido \
            se añada con JavaScript, que este rastreador no ejecuta: comprueba que el servidor \
            envía el texto de cada una.",
    },
};

pub(crate) const TRACKED_INTERNAL_LINK: Texts = Texts {
    en: Text {
        title: "Internal links with campaign parameters",
        meaning: "Pages of this site link to others of the same site with parameters made to \
            measure campaigns, such as `utm_source` or `gclid`. It is reported once for the \
            whole site, on the URL that has links from more pages.",
        why: "Those parameters say where a visit comes from. Inside the site, analytics tools \
            can replace the real origin, such as a search or an ad, with the one in the link. \
            They also give search engines more URLs of the same page to visit.",
        fix: "Take those parameters out of the internal links, and leave them for the links that \
            you put in other places: emails, ads, social networks. To know which banner or \
            button people use, measure the click as an event. To find all the links, look for \
            the name of the parameter in `links.csv`.",
    },
    es: Text {
        title: "Enlaces internos con parámetros de campaña",
        meaning: "Hay páginas de esta web que enlazan a otras de la misma web con parámetros \
            pensados para medir campañas, como `utm_source` o `gclid`. Se avisa una vez para \
            toda la web, en la URL que se enlaza desde más páginas.",
        why: "Esos parámetros dicen de dónde viene una visita. Dentro de la web, las \
            herramientas de analítica pueden cambiar el origen real, como una búsqueda o un \
            anuncio, por el que pone el enlace. Además, dan a los buscadores más URL de la misma \
            página que visitar.",
        fix: "Quita esos parámetros de los enlaces internos y déjalos para los que pones en otros \
            sitios: correos, anuncios, redes sociales. Para saber qué banner o qué botón se usa, \
            mide el clic como un evento. Para encontrar todos los enlaces, busca el nombre del \
            parámetro en `links.csv`.",
    },
};
