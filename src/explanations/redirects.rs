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

pub(crate) const META_REFRESH_LOOP: Texts = Texts {
    en: Text {
        title: "Meta refresh that never ends",
        meaning: "This page has a `<meta http-equiv=\"refresh\">` that sends the visitor on at \
            once, and following it leads back to the same page, directly or through others. \
            Each loop is reported once.",
        why: "The browser loads page after page without stopping and nobody gets to read any of \
            them. Search engines do not find a page to show either.",
        fix: "Follow the steps shown for the URL and take out the `<meta>` that sends people \
            back, so that the way ends in a page that can be read. If a page reloads itself to \
            wait for something, such as a cookie, let it show its content without that.",
    },
    es: Text {
        title: "Meta refresh que no termina nunca",
        meaning: "Esta página tiene un `<meta http-equiv=\"refresh\">` que envía al visitante a \
            otra dirección al momento y, al seguirlo, se vuelve a la misma página, directamente \
            o pasando por otras. Cada bucle aparece una sola vez.",
        why: "El navegador carga una página tras otra sin parar y nadie llega a leer ninguna. Los \
            buscadores tampoco encuentran una página que mostrar.",
        fix: "Sigue los pasos que aparecen junto a la URL y quita el `<meta>` que vuelve atrás, \
            para que el recorrido termine en una página que se pueda leer. Si una página se \
            recarga a la espera de algo, como una cookie, haz que muestre su contenido también \
            sin ello.",
    },
};

pub(crate) const META_REFRESH: Texts = Texts {
    en: Text {
        title: "Meta refresh that sends to another URL",
        meaning: "This page has a `<meta http-equiv=\"refresh\">` that takes the visitor to \
            another address, at once or after some seconds. The pages that go to the same place \
            are reported together. A page that only reloads itself is not reported.",
        why: "It is a slower redirect, because the page has to load first, and a less clear one. \
            Google treats it as permanent when it does not wait and as temporary when it does, \
            and recommends redirecting from the server. With a wait, the page also changes while \
            people are still reading.",
        fix: "Use a redirect of the server instead, 301 if the change is permanent, and link \
            straight to the final address. If your hosting does not allow redirects, leave the \
            `<meta>` without a wait (`0`). If it is there to close a session after a long time \
            without activity, it can stay.",
    },
    es: Text {
        title: "Meta refresh que lleva a otra URL",
        meaning: "Esta página tiene un `<meta http-equiv=\"refresh\">` que lleva al visitante a \
            otra dirección, al momento o pasados unos segundos. Las páginas que van al mismo \
            sitio aparecen juntas. Si una página solo se recarga a sí misma, no se avisa.",
        why: "Es una redirección más lenta, porque antes tiene que cargarse la página, y menos \
            clara. Google la trata como permanente si no espera y como temporal si espera, y \
            recomienda redirigir desde el servidor. Además, si hay espera, la página cambia \
            mientras la gente todavía está leyendo.",
        fix: "Usa en su lugar una redirección del servidor, 301 si el cambio es definitivo, y \
            enlaza directamente a la dirección final. Si tu alojamiento no permite redirecciones, \
            deja el `<meta>` sin espera (`0`). Si sirve para cerrar la sesión tras mucho tiempo \
            sin actividad, puede quedarse.",
    },
};
