//! The local application: this same program, serving to the browser of this
//! same computer.
//!
//! It only listens on the loopback address, and only answers to the pages that
//! it opened itself: see [`guard`] and [`secret`]. What the application can ask
//! for is in `docs/API.md`.
//!
//! The crawl belongs to the program, not to the page. Closing the page stops
//! nothing: it can be opened again and goes on from where things are.

mod api;
mod browser;
mod files;
mod guard;
mod instance;
mod job;
mod links;
mod options;
mod reply;
mod secret;
mod stream;

use std::convert::Infallible;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, Semaphore, watch};
use tokio::task::JoinSet;

use crate::config::Config;
use crate::kept::{Kept, Listing, Problem};
use instance::{Held, Turn};
use job::{Job, Stop, ring};
use links::Links;
use reply::Refusal;
use secret::{Door, Secret};

pub use browser::{open as open_browser, open_folder};
pub use instance::default_state;
pub use reply::ERRORS;
pub use stream::Pace;

/// The usual port. It is not taken by anything known, and it is better that it
/// is always the same: the browser keeps the preferences of the page by port.
pub const PORT: u16 = 7623;

/// A browser uses six for each address.
const CONNECTIONS_MAX: usize = 128;
/// For the whole of the headers of a request.
const HEADERS_PATIENCE: Duration = Duration::from_secs(10);
/// For what is being sent when the program closes.
const LAST_WORDS: Duration = Duration::from_secs(3);

pub struct Options {
    pub kept: Kept,
    /// Without one, the usual one, or any other if it is taken.
    pub port: Option<u16>,
    /// The private folder of [`default_state`].
    pub state: PathBuf,
    pub pace: Pace,
    /// How the folder of the crawls is shown to the person: [`open_folder`].
    pub open_folder: fn(&Path) -> Result<()>,
}

pub enum Started {
    Here(Server),
    /// There is one open already with the same folder: the address of a new
    /// page of it.
    Elsewhere(String),
}

pub struct Server {
    app: Arc<App>,
    listener: TcpListener,
    _turn: Held,
}

/// What everything here shares.
struct App {
    kept: Arc<Kept>,
    /// `127.0.0.1:7623`
    host: String,
    origin: String,
    pace: Pace,
    open_folder: fn(&Path) -> Result<()>,
    door: Mutex<Door>,
    /// For a second program, that only asks for tickets.
    helper: Secret,
    links: Mutex<Links>,
    job: Mutex<Option<Arc<Job>>>,
    /// It rings when there is something to tell the pages.
    bell: Arc<watch::Sender<u64>>,
    /// It goes up when the list of crawls changes.
    crawls: AtomicU64,
    /// There may be summaries and comparisons to make.
    behind: Notify,
    /// Crawls that are read at the same time.
    heavy: Arc<Semaphore>,
    /// No more crawls: it is closing as soon as the one there is ends.
    leaving: AtomicBool,
    closed: watch::Sender<bool>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub async fn start(options: Options) -> Result<Started> {
    let kept = options.kept;
    let root = kept.root();
    std::fs::create_dir_all(root)
        .with_context(|| format!("could not create the folder {}", root.display()))?;
    let turn = match instance::take(&options.state, root).await? {
        Turn::Ours(held) => held,
        Turn::Taken(address) => return Ok(Started::Elsewhere(address)),
    };

    // Nobody else has this folder: what is half written is of a program that
    // was killed.
    let kept = Arc::new(kept);
    let cleaning = kept.clone();
    tokio::task::spawn_blocking(move || cleaning.clean()).await?;

    let listener = listen(options.port).await?;
    let port = listener.local_addr()?.port();
    // Browsers leave out the port of `http`.
    let host = match port {
        80 => Ipv4Addr::LOCALHOST.to_string(),
        _ => format!("{}:{port}", Ipv4Addr::LOCALHOST),
    };
    let app = Arc::new(App {
        kept,
        origin: format!("http://{host}"),
        host,
        pace: options.pace,
        open_folder: options.open_folder,
        door: Mutex::default(),
        helper: Secret::new(),
        links: Mutex::default(),
        job: Mutex::default(),
        bell: Arc::new(watch::Sender::new(0)),
        crawls: AtomicU64::new(1),
        behind: Notify::new(),
        heavy: Arc::new(Semaphore::new(1)),
        leaving: AtomicBool::new(false),
        closed: watch::Sender::new(false),
    });
    turn.tell(port, &app.helper)?;
    Ok(Started::Here(Server {
        app,
        listener,
        _turn: turn,
    }))
}

/// Only this computer can reach it.
async fn listen(port: Option<u16>) -> Result<TcpListener> {
    let at = |port| TcpListener::bind((Ipv4Addr::LOCALHOST, port));
    match port {
        Some(port) => {
            let bound = at(port).await;
            bound.with_context(|| format!("could not use the port {port}"))
        }
        None => match at(PORT).await {
            Ok(listener) => Ok(listener),
            Err(_) => at(0).await.context("could not use any port"),
        },
    }
}

/// To close a server that is running.
#[derive(Clone)]
pub struct Closer(Arc<App>);

impl Closer {
    /// The crawl that is running is stopped and kept.
    pub fn close(&self) {
        let _ = self.0.close(Some(Stop::Keep));
    }

    pub fn is_crawling(&self) -> bool {
        self.0.running().is_some()
    }
}

impl Server {
    /// Without anything secret.
    pub fn address(&self) -> &str {
        &self.app.origin
    }

    /// An address to open a page, that works once.
    pub fn new_page(&self) -> String {
        let ticket = self.app.door().new_ticket();
        format!("{}/#{}", self.app.origin, ticket.told())
    }

    pub fn closer(&self) -> Closer {
        Closer(self.app.clone())
    }

    /// Until somebody closes it.
    pub async fn run(self) {
        let app = &self.app;
        let catching = tokio::spawn(catch_up(app.clone()));
        let mut closed = app.closed.subscribe();
        let room = Arc::new(Semaphore::new(CONNECTIONS_MAX));
        let mut connections = JoinSet::new();
        loop {
            let place = room.clone().acquire_owned();
            let accepted = tokio::select! {
                _ = closed.wait_for(|closed| *closed) => break,
                Some(_) = connections.join_next() => continue,
                accepted = async { (place.await, self.listener.accept().await) } => accepted,
            };
            let (Ok(place), Ok((stream, _))) = accepted else {
                // Too many files open, for example. It passes.
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            };
            let app = app.clone();
            connections.spawn(async move {
                serve(app, stream).await;
                drop(place);
            });
        }
        drop(self.listener);
        let last_words = async { while connections.join_next().await.is_some() {} };
        let _ = tokio::time::timeout(LAST_WORDS, last_words).await;
        connections.shutdown().await;
        let _ = catching.await;
    }
}

async fn serve(app: Arc<App>, stream: TcpStream) {
    let _ = stream.set_nodelay(true);
    let mut closed = app.closed.subscribe();
    let service = service_fn(|request| {
        let app = app.clone();
        async move { Ok::<_, Infallible>(api::answer(app, request).await) }
    });
    let connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADERS_PATIENCE)
        .serve_connection(TokioIo::new(stream), service);
    tokio::pin!(connection);
    tokio::select! {
        // An error is of the other side.
        _ = connection.as_mut() => return,
        _ = closed.wait_for(|closed| *closed) => {}
    }
    connection.as_mut().graceful_shutdown();
    let _ = connection.await;
}

/// Make the summaries and the comparisons that are missing, one thing at a
/// time and without anybody waiting for it.
async fn catch_up(app: Arc<App>) {
    let mut closed = app.closed.subscribe();
    loop {
        let working = app.clone();
        let done = tokio::task::spawn_blocking(move || {
            let go_on = || !working.leaving.load(Ordering::Relaxed);
            working.kept.catch_up(go_on)
        });
        // If the folder cannot be read, the list says it.
        let _ = done.await;
        app.crawls_changed();
        tokio::select! {
            () = app.behind.notified() => {}
            _ = closed.wait_for(|closed| *closed) => return,
        }
    }
}

impl App {
    fn door(&self) -> MutexGuard<'_, Door> {
        locked(&self.door)
    }

    fn links(&self) -> MutexGuard<'_, Links> {
        locked(&self.links)
    }

    fn job(&self) -> Option<Arc<Job>> {
        locked(&self.job).clone()
    }

    fn running(&self) -> Option<Arc<Job>> {
        self.job().filter(|job| job.is_running())
    }

    fn crawls_version(&self) -> u64 {
        self.crawls.load(Ordering::Relaxed)
    }

    fn crawls_changed(&self) {
        self.crawls.fetch_add(1, Ordering::Relaxed);
        ring(&self.bell);
    }

    /// The crawls are not the same ones: there may be others to compare.
    fn look_again(&self) {
        self.crawls_changed();
        self.behind.notify_one();
    }

    fn is_closing(&self) -> bool {
        *self.closed.borrow()
    }

    /// The disk is not waited for where everything else runs.
    async fn with_kept<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Kept) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Refusal> {
        let kept = self.kept.clone();
        let done = tokio::task::spawn_blocking(move || work(&kept)).await;
        done.map_err(Refusal::failed)?.map_err(files::refusal)
    }

    async fn listing(&self) -> Result<Listing, Refusal> {
        self.with_kept(|kept| Ok(kept.list()?)).await
    }

    /// Start a crawl, if there is none.
    fn begin(self: &Arc<Self>, cfg: Config) -> Result<Arc<Job>, Refusal> {
        let mut current = locked(&self.job);
        if self.leaving.load(Ordering::SeqCst) {
            return Err(Refusal::new("closing"));
        }
        if let Some(job) = current.as_ref().filter(|job| job.is_running()) {
            return Err(Refusal::new("crawling").with("job", job.id.clone()));
        }
        let job = Arc::new(Job::new(&cfg, self.bell.clone()));
        *current = Some(job.clone());
        drop(current);
        ring(&self.bell);
        let (app, running) = (self.clone(), job.clone());
        tokio::spawn(async move {
            running.run(cfg, app.kept.clone()).await;
            app.look_again();
        });
        Ok(job)
    }

    /// Close the program, when the crawl that there is has ended. Without
    /// saying what to do with it, it does not close.
    fn close(self: &Arc<Self>, how: Option<Stop>) -> Result<(), Refusal> {
        let current = locked(&self.job);
        let running = current.clone().filter(|job| job.is_running());
        match (&running, how) {
            (Some(job), None) => {
                return Err(Refusal::new("crawling").with("job", job.id.clone()));
            }
            (Some(job), Some(how)) => {
                job.stop(how);
            }
            (None, _) => {}
        }
        self.leaving.store(true, Ordering::SeqCst);
        drop(current);
        let app = self.clone();
        tokio::spawn(async move {
            let mut bell = app.bell.subscribe();
            while app.running().is_some() {
                let _ = bell.changed().await;
            }
            app.closed.send_replace(true);
            ring(&app.bell);
        });
        Ok(())
    }
}
