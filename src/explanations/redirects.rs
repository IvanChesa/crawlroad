//! The texts of the rules in `checks/redirects.rs`.

use super::{Text, Texts};

pub(crate) const REDIRECT_LOOP: Texts = Texts {
    en: Text {
        title: "Redirect that never ends",
        meaning: "This URL redirects to itself, or to others that lead back to an address \
            already visited. No page is ever reached. Each loop is reported on the \
            first URL that leads into it or, when none does, on one of its own.",
        why: "Browsers give up and show an error, and search engines have nothing to index.",
        fix: "Follow the chain shown for the URL and correct the redirect that sends it back, \
            so that it ends in a page that answers 200. The usual cause is two rules that \
            contradict each other, such as one that adds the final slash and another that \
            removes it. A URL that redirects to itself may be waiting for a cookie, which \
            crawlers normally do not keep: let it answer without one.",
    },
    es: Text {
        title: "Redirección que no termina nunca",
        meaning: "Esta URL redirige a sí misma o a otras que acaban volviendo a una dirección \
            ya visitada. Nunca se llega a ninguna página. Cada bucle aparece una sola vez: en \
            la primera URL que lleva hasta él o, si no hay ninguna, en una de las suyas.",
        why: "El navegador se rinde y muestra un error, y los buscadores no tienen nada que \
            indexar.",
        fix: "Sigue los saltos que aparecen junto a la URL y corrige la redirección que \
            vuelve atrás, para que el recorrido termine en una página que responda 200. Lo \
            habitual es que haya dos reglas que se contradicen: por ejemplo, una añade la \
            barra final y otra la quita. Si la URL redirige a sí misma, puede que esté \
            esperando una cookie, y los rastreadores no suelen guardarlas: haz que responda \
            también sin ella.",
    },
};

pub(crate) const REDIRECT_CHAIN: Texts = Texts {
    en: Text {
        title: "Redirect chain (two or more hops)",
        meaning: "This URL redirects to another one that also redirects: it takes two or \
            more redirects to get to the end. Each chain is reported once, on its first URL.",
        why: "Every redirect adds a wait before the page appears, and search engines may \
            give up on very long chains.",
        fix: "Redirect the first URL straight to the final one, and do the same with the \
            ones in between. Then update the links that still use the old addresses.",
    },
    es: Text {
        title: "Cadena de redirecciones (dos o más saltos)",
        meaning: "Esta URL redirige a otra que también redirige: hacen falta dos o más saltos \
            para llegar al final. Cada cadena aparece una sola vez, en su primera URL.",
        why: "Cada salto retrasa la carga de la página, y los buscadores pueden abandonar las \
            cadenas muy largas.",
        fix: "Redirige la primera URL directamente a la final y haz lo mismo con las \
            intermedias. Después, actualiza los enlaces que siguen usando las direcciones \
            antiguas.",
    },
};

pub(crate) const INTERNAL_REDIRECT_LINK: Texts = Texts {
    en: Text {
        title: "Internal links point to a URL that redirects",
        meaning: "Pages of this site link to this URL, which redirects to a different \
            address.",
        why: "The links work, but each click and each visit from a search engine takes an \
            extra step. It usually means that a page moved and the links to it were not \
            updated.",
        fix: "Change the links so that they point to the final address. When the link is in \
            a menu or a footer, one change in the template corrects every page. If the \
            redirect is there on purpose, for example to choose a language, the links can \
            stay as they are.",
    },
    es: Text {
        title: "Enlaces internos que apuntan a una URL que redirige",
        meaning: "Hay páginas de esta web que enlazan a esta URL, y esta URL redirige a otra \
            dirección.",
        why: "Los enlaces funcionan, pero cada clic y cada visita de un buscador da un paso \
            de más. Suele significar que una página cambió de dirección y nadie actualizó los \
            enlaces.",
        fix: "Cambia los enlaces para que apunten a la dirección final. Si el enlace está en \
            un menú o en el pie, basta un cambio en la plantilla para corregir todas las \
            páginas. Si la redirección es intencionada, por ejemplo para elegir el idioma, \
            puedes dejar los enlaces como están.",
    },
};
