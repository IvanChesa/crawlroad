//! What is answered: the errors, with their texts, and the bodies.

use std::io::{self, Write};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt, Full};
use hyper::body::{Body, Frame};
use hyper::header::{ALLOW, CONTENT_TYPE, HeaderValue};
use hyper::{Response, StatusCode};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::mpsc;

pub type Reply = Response<UnsyncBoxBody<Bytes, io::Error>>;

/// Every error: its code, its status and what is said to the person. They are a
/// contract with the application, and `docs/API.md` has them all.
#[rustfmt::skip]
pub const ERRORS: &[(&str, u16, &str, &str)] = &[
    ("bad_request", 400, "The application and the program do not understand each other. Close Crawlroad and open it again.", "La aplicación y el programa no se entienden. Cierra Crawlroad y vuelve a abrirlo."),
    ("no_key", 401, "This page is not connected to Crawlroad. Open it again from the program.", "Esta página no está conectada con Crawlroad. Vuelve a abrirla desde el programa."),
    ("ticket_unknown", 401, "This address is not of the Crawlroad that is open now. Open it again from the program.", "Esta dirección no es del Crawlroad que está abierto ahora. Vuelve a abrirla desde el programa."),
    ("ticket_too_old", 401, "This address was not used in time. Open it again from the program.", "Esta dirección no se usó a tiempo. Vuelve a abrirla desde el programa."),
    ("ticket_used", 401, "This address had already been used, and it only works once. If it was not you, somebody else on this computer has tried to come in: that page has been disconnected. Open it again from the program.", "Esta dirección ya se había usado, y solo sirve una vez. Si no fuiste tú, alguien más en este ordenador ha intentado entrar: esa página ha quedado desconectada. Vuelve a abrirla desde el programa."),
    ("foreign_page", 403, "Another page has tried to use Crawlroad, and it cannot.", "Otra página ha intentado usar Crawlroad, y no puede."),
    ("not_found", 404, "There is nothing at this address.", "No hay nada en esta dirección."),
    ("no_crawl", 404, "This crawl is not in the folder any more.", "Este rastreo ya no está en la carpeta."),
    ("wrong_method", 405, "The application and the program do not understand each other. Close Crawlroad and open it again.", "La aplicación y el programa no se entienden. Cierra Crawlroad y vuelve a abrirlo."),
    ("crawling", 409, "There is a crawl running. Wait for it to finish, or stop it.", "Hay un rastreo en marcha. Espera a que termine o páralo."),
    ("not_crawling", 409, "That crawl is not running any more.", "Ese rastreo ya no está en marcha."),
    ("already_kept", 409, "This crawl is already in the folder.", "Este rastreo ya está en la carpeta."),
    ("not_recycled", 409, "It could not be moved to the Recycle Bin, and nothing has been deleted. It can be deleted for ever, without a way back.", "No se ha podido mover a la papelera, y no se ha borrado nada. Se puede borrar para siempre, sin vuelta atrás."),
    ("too_large", 413, "It is too large.", "Es demasiado grande."),
    ("wrong_type", 415, "The application and the program do not understand each other. Close Crawlroad and open it again.", "La aplicación y el programa no se entienden. Cierra Crawlroad y vuelve a abrirlo."),
    ("wrong_address", 421, "Crawlroad only answers at its own address. Open it from the program.", "Crawlroad solo contesta en su propia dirección. Ábrelo desde el programa."),
    ("bad_value", 422, "This value is not valid.", "Este valor no es válido."),
    ("no_address", 422, "The address of the site is missing.", "Falta la dirección del sitio."),
    ("bad_address", 422, "This is not the address of a site. It is written like this: example.com", "Esto no es la dirección de un sitio. Se escribe así: example.com"),
    ("two_passwords", 422, "There is a user or a password and also an Authorization header, and only one of them can be sent.", "Hay un usuario o una contraseña y también una cabecera Authorization, y solo se puede enviar una de las dos cosas."),
    ("bad_pattern", 422, "This pattern is not a valid regular expression.", "Este patrón no es una expresión regular válida."),
    ("bad_header", 422, "This line is not a header that can be added. It is written as Name: value, once each, and Crawlroad sets by itself the ones that say how the request is made, such as Host or Accept.", "Esta línea no es una cabecera que se pueda añadir. Se escribe Nombre: valor, cada una una vez, y Crawlroad pone por su cuenta las que dicen cómo se hace la petición, como Host o Accept."),
    ("bad_list", 422, "This line of the list is not a URL such as https://example.com/about, nor a path such as /about.", "Esta línea de la lista no es una URL como https://example.com/sobre, ni una ruta como /sobre."),
    ("list_elsewhere", 422, "This line of the list is of another site. A list is for one site.", "Esta línea de la lista es de otro sitio. Una lista es para un solo sitio."),
    ("empty_list", 422, "There is no URL in the list.", "No hay ninguna URL en la lista."),
    ("not_with_this", 422, "This option is only for crawling the whole site.", "Esta opción solo sirve para rastrear el sitio entero."),
    ("bad_config", 422, "The file crawlroad.toml of this site has something that is not understood.", "El archivo crawlroad.toml de este sitio tiene algo que no se entiende."),
    ("unreadable", 422, "This is not a crawl that can be read.", "Esto no es un rastreo que se pueda leer."),
    ("unknown_rule", 422, "This crawl has no problem of that kind.", "Este rastreo no tiene ningún problema de ese tipo."),
    ("nothing_before", 422, "There is no earlier crawl of this site to compare with.", "No hay ningún rastreo anterior de este sitio con el que comparar."),
    ("other_site", 422, "They are crawls of two different sites, and only two of the same one can be compared.", "Son rastreos de dos sitios distintos, y solo se pueden comparar dos del mismo."),
    ("nothing_extracted", 422, "This crawl did not take any field from the pages.", "Este rastreo no sacó ningún campo de las páginas."),
    ("no_sitemap", 422, "A sitemap only comes from a crawl of the whole site, that found pages that can be indexed, and 50,000 at most.", "Un sitemap solo sale de un rastreo del sitio entero que haya encontrado páginas que se pueden indexar, y como mucho 50.000."),
    ("no_folder", 500, "The folder could not be opened.", "No se ha podido abrir la carpeta."),
    ("failed", 500, "Something has gone wrong.", "Algo ha ido mal."),
    ("closing", 503, "Crawlroad is closing.", "Crawlroad se está cerrando."),
];

/// An error on its way to the page.
#[derive(Debug)]
pub struct Refusal {
    code: &'static str,
    /// What accompanies it: which field, which line, the identifier of a crawl.
    more: Vec<(&'static str, Value)>,
}

impl Refusal {
    pub fn new(code: &'static str) -> Self {
        let more = Vec::new();
        Self { code, more }
    }

    pub fn with(mut self, name: &'static str, value: impl Into<Value>) -> Self {
        self.more.push((name, value.into()));
        self
    }

    /// The option of a crawl that it is about.
    pub fn of(code: &'static str, field: &str) -> Self {
        Self::new(code).with("field", field)
    }

    /// Something that went wrong on this side. Its words are in English, and
    /// some of them are of the system.
    pub fn failed(error: impl std::fmt::Display) -> Self {
        Self::new("failed").with("detail", error.to_string())
    }

    fn known(&self) -> &'static (&'static str, u16, &'static str, &'static str) {
        let known = ERRORS.iter().find(|known| known.0 == self.code);
        known.expect("every error is in the list")
    }

    pub fn into_json(self) -> Value {
        let (code, _, en, es) = self.known();
        let mut error = json!({"code": code, "message": {"en": en, "es": es}});
        for (name, value) in self.more {
            error[name] = value;
        }
        error
    }

    pub fn into_reply(self) -> Reply {
        let status = self.status();
        let mut reply = json(&json!({"error": self.into_json()}));
        *reply.status_mut() = status;
        reply
    }

    fn status(&self) -> StatusCode {
        StatusCode::from_u16(self.known().1).expect("it is a status")
    }

    /// For what the browser shows by itself, such as the address of a report
    /// that is not there any more.
    pub fn into_text(self) -> Reply {
        let (_, _, en, es) = self.known();
        let mut reply = whole(format!("{en}\n\n{es}\n"), "text/plain; charset=utf-8");
        *reply.status_mut() = self.status();
        reply
    }
}

pub fn wrong_method(allowed: &'static str) -> Reply {
    let mut reply = Refusal::new("wrong_method").into_reply();
    reply
        .headers_mut()
        .insert(ALLOW, HeaderValue::from_static(allowed));
    reply
}

pub fn whole(body: impl Into<Bytes>, kind: &'static str) -> Reply {
    let body = Full::new(body.into()).map_err(|never| match never {});
    with_body(body, kind)
}

pub fn json(value: &Value) -> Reply {
    whole(value.to_string(), "application/json")
}

pub fn with_body(
    body: impl Body<Data = Bytes, Error = io::Error> + Send + 'static,
    kind: &'static str,
) -> Reply {
    let mut reply = Response::new(body.boxed_unsync());
    reply
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    reply
}

/// A body that is sent as it is made. If there is an error, the connection is
/// cut, so that half a file does not look like a whole one.
pub struct Piped(pub mpsc::Receiver<io::Result<Bytes>>);

impl Body for Piped {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        let next = self.0.poll_recv(cx);
        next.map(|piece| piece.map(|piece| piece.map(Frame::data)))
    }
}

/// A writer for [`Piped`], for the threads that can wait. What it holds in
/// memory is a few pieces, however slow the other side is, and it does not wait
/// for ever.
pub struct Pipe {
    to: mpsc::Sender<io::Result<Bytes>>,
    piece: Vec<u8>,
    runtime: Handle,
}

const PIECE: usize = 64 * 1024;
const PATIENCE: Duration = Duration::from_secs(60);

impl Pipe {
    /// From inside the runtime.
    pub fn new() -> (Self, Piped) {
        let (to, from) = mpsc::channel(4);
        let runtime = Handle::current();
        let piece = Vec::with_capacity(PIECE);
        (Self { to, piece, runtime }, Piped(from))
    }

    fn send(&mut self, piece: io::Result<Bytes>) -> io::Result<()> {
        let sent = tokio::time::timeout(PATIENCE, self.to.send(piece));
        match self.runtime.block_on(sent) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(io::ErrorKind::BrokenPipe.into()),
            Err(_) => Err(io::ErrorKind::TimedOut.into()),
        }
    }

    /// The end, that is only one if everything went well.
    pub fn finish(mut self, written: anyhow::Result<()>) {
        let written = written.map_err(io::Error::other);
        if let Err(error) = written.and_then(|()| self.flush()) {
            let _ = self.send(Err(error));
        }
    }
}

impl Write for Pipe {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.piece.extend_from_slice(bytes);
        if self.piece.len() >= PIECE {
            self.flush()?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.piece.is_empty() {
            return Ok(());
        }
        let piece = std::mem::replace(&mut self.piece, Vec::with_capacity(PIECE));
        self.send(Ok(piece.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_can_be_said() {
        for (i, (code, status, en, es)) in ERRORS.iter().enumerate() {
            assert!(ERRORS[..i].iter().all(|other| other.0 != *code), "{code}");
            assert!((400..600).contains(status), "{code}");
            assert!(
                en.ends_with(['.', 'm']) && es.ends_with(['.', 'm']),
                "{code}"
            );
            assert_ne!(en, es, "{code}");
        }
    }
}
