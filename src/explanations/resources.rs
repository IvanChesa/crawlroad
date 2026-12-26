//! The texts of the rules in `checks/resources.rs`.

use super::{Text, Texts};

pub(crate) const MIXED_CONTENT: Texts = Texts {
    en: Text {
        title: "HTTPS page loads resources over HTTP",
        meaning: "This page is served over HTTPS, but its HTML loads images, scripts, \
            styles, frames, audio or video from `http://` addresses.",
        why: "Browsers block insecure scripts, styles and frames, so parts of the page may \
            not work. Insecure images, audio and video may not load, or the browser may stop \
            showing the page as secure.",
        fix: "Change those addresses to `https://`. If the other server does not support \
            HTTPS, host the file on your own site or remove it.",
    },
    es: Text {
        title: "Página HTTPS que carga recursos por HTTP",
        meaning: "Esta página se sirve por HTTPS, pero su HTML carga imágenes, scripts, \
            estilos, iframes, audio o vídeo desde direcciones `http://`.",
        why: "Los navegadores bloquean los scripts, los estilos y los iframes inseguros, así \
            que puede haber partes de la página que no funcionen. Las imágenes, el audio y el \
            vídeo pueden no cargarse, o hacer que el navegador deje de mostrar la página como \
            segura.",
        fix: "Cambia esas direcciones a `https://`. Si el otro servidor no admite HTTPS, sube \
            el archivo a tu web o quítalo.",
    },
};
