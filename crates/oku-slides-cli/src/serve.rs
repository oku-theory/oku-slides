//! `oku-slides serve` : l'interface et l'API dans un navigateur, sans Tauri.

use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, HttpBody};
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, SET_COOKIE, WWW_AUTHENTICATE};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use color_eyre::eyre::Result;
use oku_slides_agent::{AgentCommand, ReportFrom, Stack};
use oku_slides_platform::{Limits, Platform, serve_connections};
use oku_slides_render::Fonts;
use oku_slides_session::{
    AGENT_WINDOW_LABEL, Localize, MAX_APPLY_BYTES, Workspace, WorkspaceOutcome, WorkspaceRequest, check_agent_request,
    check_agent_workspace,
};
use oku_slides_stt::Stt;

use crate::guard::{self, Access, Refusal, Token};
use crate::host::{GRACE, Host, HostOptions};
use crate::out::Out;
use crate::sse::Clients;

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        "json" => "application/json",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    }
}

/// Une requête d'onglet : le corps de `POST /api`.
#[derive(serde::Deserialize)]
struct TabRequest {
    tab: String,
    req: oku_slides_session::Request,
}

/// Parent of each server's own tab-state folder in the data dir (t-1413).
const SERVE_DIR: &str = "serve";

/// Taille maximale du corps d'une requête `/api*` : au-delà, 413.
const MAX_BODY: u64 = 64 * 1024 * 1024;

/// The routes whose requests may apply ops: their body stops at `MAX_APPLY_BYTES`, not `MAX_BODY`.
const APPLY_ROUTES: [&str; 2] = ["/api", "/api/workspace"];

/// The header naming the page's window, for page reports (`ReportFrom`); the app reads its label.
const WINDOW_HEADER: &str = "x-oku-window";

/// The longest window label read from [`WINDOW_HEADER`], in bytes; a longer one names no window.
const WINDOW_LABEL_MAX: usize = 64;

/// The window a page names in [`WINDOW_HEADER`], if valid text within [`WINDOW_LABEL_MAX`].
///
/// No host window exists here: the page says which one it is, the trust level of the
/// page-reported focus (`FocusSource::PageReported`), which danger confirmations refuse.
fn page_window(headers: &axum::http::HeaderMap) -> Option<String> {
    let label = headers.get(WINDOW_HEADER)?.to_str().ok()?;
    (label.len() <= WINDOW_LABEL_MAX).then(|| label.to_owned())
}

/// Les routes de l'API servies en POST.
const API: [&str; 5] = ["/api", "/api/workspace", "/api/stt", "/api/agent", "/api/close-decision"];

/// The longest close decision id read, in bytes: a UUID is 36.
const CLOSE_ID_MAX: usize = 64;

/// The page's `/api/close-decision` body: the id from the agent's close event.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CloseDecisionRequest {
    id: String,
}

/// `req` ferme le dernier onglet de la seule fenêtre : plus rien à afficher.
fn would_empty(ws: &Mutex<Workspace>, req: &WorkspaceRequest) -> bool {
    let WorkspaceRequest::Close { tab, .. } = req else { return false };
    match Workspace::lock(ws).view().windows.as_slice() {
        [only] => matches!(only.tabs.as_slice(), [last] if last.id == *tab),
        _ => false,
    }
}

/// Tells `after` each owner deck a deck-pack forward changed since the last call.
///
/// The interface re-reads the workspace after each command: no view to emit.
fn drain_owners(ws: &Mutex<Workspace>, after: impl FnMut(&str)) {
    Workspace::drain_touched(ws, || {}, after);
}

/// 413 : corps de requête trop long.
fn too_large() -> Response {
    (StatusCode::PAYLOAD_TOO_LARGE, [(CONTENT_TYPE, "text/plain; charset=utf-8")], "").into_response()
}

/// Une réponse JSON.
fn json(status: StatusCode, body: String) -> Response {
    (status, [(CONTENT_TYPE, "application/json")], body).into_response()
}

/// La réponse à une requête que la garde refuse : 401 sans jeton, 403 sinon.
fn refused(reason: Refusal, l: &oku_slides_i18n::Localizer) -> Response {
    if reason == Refusal::Token {
        let body = serde_json::json!({ "error": l.tr("cli-unauthorized") }).to_string();
        let headers = [(CONTENT_TYPE, "application/json"), (WWW_AUTHENTICATE, "Bearer")];
        return (StatusCode::UNAUTHORIZED, headers, body).into_response();
    }
    json(StatusCode::FORBIDDEN, serde_json::json!({ "error": l.tr("cli-forbidden") }).to_string())
}

/// 303 vers `location` en posant le cookie du jeton : l'URL affichée perd le jeton.
fn exchange(set_cookie: String, location: String) -> Response {
    let headers = [(SET_COOKIE, set_cookie), (LOCATION, location), (CACHE_CONTROL, "no-store".to_owned())];
    (StatusCode::SEE_OTHER, headers).into_response()
}

/// L'URL à ouvrir pour un serveur exposé : le nom que la garde accepte pour
/// `host` (la boucle locale pour une adresse « partout »), puis le jeton.
fn token_url(host: &str, port: u16, token: &Token) -> String {
    let host = match host {
        "0.0.0.0" | "::" | "[::]" => "localhost",
        other => other,
    };
    let host = if host.contains(':') && !host.starts_with('[') { format!("[{host}]") } else { host.to_owned() };
    format!("http://{host}:{port}/?token={}", token.secret())
}

/// Ce que partagent les requêtes du serveur.
struct Shared {
    /// L'espace de travail, partagé avec l'agent (`Sessions`).
    workspace: Arc<Mutex<Workspace>>,
    stack: Arc<Stack>,
    stt: Stt,
    clients: Clients,
    platform: Platform,
    ui: PathBuf,
    /// L'adresse d'écoute (`[serve] host`), pour la garde d'origine.
    host: String,
    /// Le jeton exigé quand l'écoute est joignable depuis le réseau (t-193).
    token: Option<Token>,
    /// Une requête `/api*` à la fois, dans l'ordre d'arrivée (verrou FIFO,
    /// pris côté async : aucun fil bloquant n'attend) : la vérification de
    /// `would_empty` ne peut pas être devancée entre elle et `apply`.
    one_at_a_time: Arc<tokio::sync::Mutex<()>>,
}

impl Shared {
    /// `check` on the workspace when the page names itself the agent window; `Ok` otherwise.
    ///
    /// The same allowlist as the app's (t-1469), on the window the page names.
    fn agent_check(
        &self,
        from_agent: bool,
        check: impl FnOnce(&Workspace) -> oku_slides_session::Result<()>,
    ) -> oku_slides_session::Result<()> {
        if !from_agent {
            return Ok(());
        }
        check(&Workspace::lock(&self.workspace))
    }

    /// Runs `req` on tab `tab`, an `/api` request the agent check let through.
    fn tab_request(&self, tab: &str, req: oku_slides_session::Request) -> oku_slides_session::Result<String> {
        let changes_deck = req.changes_deck();
        let ((result, changed), closed) = Workspace::closed_by(&self.workspace, |ws| Workspace::request(ws, tab, req));
        // A changed tab info (title, dirty, data revision) or deck pings every page: the sender
        // rereads after its own commands, but another page of this tab (a data canvas in another
        // window, or the deck page a canvas edits) learns it only this way. A deck change may move
        // only the dirty revision, which leaves `changed` false.
        if changed || (result.is_ok() && changes_deck) {
            self.clients.send("workspace", "{}");
        }
        // A deck-pack tab its owner refused, set aside by this request: its agent stops.
        for gone in &closed {
            self.stack.tab_closed(gone);
        }
        if result.is_ok() && changes_deck {
            self.stack.after_change(tab);
        }
        result
    }

    /// Traite une requête `/api*` : statut et corps JSON. Bloquant.
    ///
    /// `window`: the window the page names ([`page_window`]), for its page reports.
    fn api(&self, url: &str, body: &[u8], window: Option<&str>) -> (StatusCode, String) {
        let l = &self.platform.localizer;
        let bad_request = |e: serde_json::Error| {
            let reason = e.to_string();
            let error = l.tr_with("cli-bad-request", &[("reason", reason.into())]);
            (StatusCode::BAD_REQUEST, serde_json::json!({ "error": error }).to_string())
        };
        let refused = |e: oku_slides_session::SessionError| {
            tracing::warn!(error = %e.one_line(), "requête refusée");
            (StatusCode::BAD_REQUEST, serde_json::json!({ "error": e.localize(l) }).to_string())
        };
        let last_window =
            || (StatusCode::CONFLICT, serde_json::json!({ "error": l.tr("session-last-window") }).to_string());
        // The page names itself the agent window: only its allowlist, as in the app (t-1469).
        let from_agent = window == Some(AGENT_WINDOW_LABEL);
        let reply = match url {
            "/api" => match serde_json::from_slice::<TabRequest>(body) {
                Ok(TabRequest { tab, req }) => {
                    if let Err(e) = self.agent_check(from_agent, |ws| check_agent_request(ws, &tab, &req)) {
                        refused(e)
                    } else {
                        match self.tab_request(&tab, req) {
                            Ok(json) => (StatusCode::OK, json),
                            Err(e) => refused(e),
                        }
                    }
                }
                Err(e) => bad_request(e),
            },
            "/api/workspace" => match serde_json::from_slice::<WorkspaceRequest>(body) {
                // Fermer la seule fenêtre, ou son dernier onglet : ce serveur
                // n'a pas de fenêtre native à quitter, il refuse (409) sans
                // rien fermer. Les requêtes passent une à une : la
                // vérification ne peut pas être devancée.
                Ok(r) => match self.agent_check(from_agent, |ws| check_agent_workspace(ws, &r)) {
                    Err(e) => refused(e),
                    Ok(()) if would_empty(&self.workspace, &r) => last_window(),
                    Ok(()) => {
                        let changed_deck = r.changed_deck().map(str::to_owned);
                        let (outcome, closed) = Workspace::closed_by(&self.workspace, |ws| Workspace::apply(ws, r));
                        // Onglets fermés (ou vierges remplacés) : leur agent s'arrête.
                        for gone in &closed {
                            self.stack.tab_closed(gone);
                        }
                        // Closed tabs ping every page: a data canvas page of a closed deck, in
                        // another window, has no other way to learn its tab went.
                        if !closed.is_empty() {
                            self.clients.send("workspace", "{}");
                        }
                        match outcome {
                            Ok(WorkspaceOutcome::Applied(json)) => {
                                // A paste changed its target deck: the agent's orphan notes close.
                                if let Some(tab) = &changed_deck {
                                    self.stack.after_change(tab);
                                }
                                (StatusCode::OK, json)
                            }
                            // Un onglet importé à fine-tuner : son tour part, puis la vue, comme un fichier ouvert.
                            Ok(WorkspaceOutcome::Tune { json, tab }) => {
                                // The tab itself says why an unusable agent did not start.
                                let _started = self.stack.tune(&tab);
                                (StatusCode::OK, json)
                            }
                            Ok(WorkspaceOutcome::LastWindow(_)) => last_window(),
                            Err(e) => refused(e),
                        }
                    }
                },
                Err(e) => bad_request(e),
            },
            "/api/agent" => match serde_json::from_slice::<AgentCommand>(body) {
                Ok(cmd) => {
                    // The same holder check as the app's, on the window the page names.
                    let from = ReportFrom::of(&self.workspace, &cmd, window);
                    match self.stack.handle_from(cmd, &from) {
                        Ok(()) => (StatusCode::OK, "{}".to_owned()),
                        Err(e) => (StatusCode::BAD_REQUEST, serde_json::json!({ "error": e }).to_string()),
                    }
                }
                Err(e) => bad_request(e),
            },
            // Taken once, by the window the decision targets; any other asks again (`null`).
            "/api/close-decision" => match serde_json::from_slice::<CloseDecisionRequest>(body) {
                Ok(CloseDecisionRequest { id }) => {
                    let decision = window
                        .filter(|_| id.len() <= CLOSE_ID_MAX)
                        .and_then(|w| self.stack.take_close_decision(w, &id));
                    match serde_json::to_string(&decision) {
                        Ok(json) => (StatusCode::OK, json),
                        // Cannot happen with these fields; the page then asks, as with no decision.
                        Err(e) => {
                            tracing::warn!(error = %e, "close decision not serialized");
                            (StatusCode::OK, "null".to_owned())
                        }
                    }
                }
                Err(e) => bad_request(e),
            },
            _ => match serde_json::from_slice::<oku_slides_stt::SttRequest>(body) {
                Ok(r) => (StatusCode::OK, serde_json::to_string(&self.stt.handle(r)).unwrap_or_default()),
                Err(e) => bad_request(e),
            },
        };
        // A deck-pack tab's save reached its owner deck (an agent turn's at the next request).
        if url != "/api/stt" {
            drain_owners(&self.workspace, |owner| self.stack.after_change(owner));
        }
        reply
    }

    /// Un fichier de l'interface (`index.html` pour `/`). Bloquant.
    fn static_file(&self, url: &str) -> Response {
        let rel = url.trim_start_matches('/');
        let rel = if rel.is_empty() { "index.html" } else { rel };
        let path = self.ui.join(rel);
        // Un chemin qui remonte (`..`) ou sort du dossier n'est même pas lu.
        match stays_inside(rel).then(|| self.platform.storage.read(&path).ok()).flatten() {
            Some(bytes) => ([(CONTENT_TYPE, content_type(&path))], bytes).into_response(),
            None => (StatusCode::NOT_FOUND, self.platform.localizer.tr("cli-not-found")).into_response(),
        }
    }
}

/// Une écoute sur `ip` est joignable depuis le réseau : ni la boucle locale,
/// ni une adresse IPv6 qui la représente (`::ffff:127.0.0.1`). La garde
/// d'origine n'authentifie pas (ADR-0003) : un client du réseau qui forge
/// `Host` serait servi.
fn reachable_from_network(ip: IpAddr) -> bool {
    !ip.to_canonical().is_loopback()
}

/// `rel` (chemin d'URL non décodé, sans `/` de tête) reste sous le dossier de
/// l'interface : que des noms, ni `..`, ni `.` de tête, ni racine, ni préfixe
/// de lecteur ou de partage (Windows, où `\` sépare aussi).
fn stays_inside(rel: &str) -> bool {
    Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))
}

/// The body of a request; `None` past `max` bytes.
async fn read_body(mut body: Body, max: u64) -> Result<Option<Vec<u8>>, axum::Error> {
    let mut bytes = Vec::new();
    while let Some(frame) = std::future::poll_fn(|cx| Pin::new(&mut body).poll_frame(cx)).await {
        if let Ok(data) = frame?.into_data() {
            bytes.extend_from_slice(&data);
            if bytes.len() as u64 > max {
                return Ok(None);
            }
        }
    }
    Ok(Some(bytes))
}

/// Toute requête passe ici : la garde d'origine d'abord, puis la route.
async fn handle(State(shared): State<Arc<Shared>>, req: Request) -> Response {
    let (parts, body) = req.into_parts();
    let l = &shared.platform.localizer;
    match guard::check(&parts.method, &parts.uri, &parts.headers, &shared.host, shared.token.as_ref()) {
        Ok(Access::Granted) => {}
        Ok(Access::Exchange { set_cookie, location }) => return exchange(set_cookie, location),
        Err(reason) => {
            // `debug` : une page hostile ou un client du réseau pourrait sinon remplir le journal.
            tracing::debug!(method = %parts.method, ?reason, "requête refusée par la garde");
            return refused(reason, l);
        }
    }
    let url = parts.uri.path().to_owned();
    let window = page_window(&parts.headers);
    if parts.method == Method::GET && url == "/api/events" {
        return match shared.clients.subscribe() {
            Some(events) => {
                let headers = [(CONTENT_TYPE, "text/event-stream"), (CACHE_CONTROL, "no-cache")];
                (headers, Body::new(events)).into_response()
            }
            // `MAX_SSE_CLIENTS` sont déjà servis.
            None => {
                json(StatusCode::SERVICE_UNAVAILABLE, serde_json::json!({ "error": l.tr("cli-sse-full") }).to_string())
            }
        };
    }
    let worker = Arc::clone(&shared);
    let done = if parts.method == Method::POST && API.contains(&url.as_str()) {
        let max = if APPLY_ROUTES.contains(&url.as_str()) { MAX_APPLY_BYTES as u64 } else { MAX_BODY };
        // `Content-Length` annonce déjà trop : refusé sans attendre le corps.
        if body.size_hint().lower() > max {
            tracing::warn!(url, "corps de requête trop long");
            return too_large();
        }
        let body = match read_body(body, max).await {
            Ok(Some(body)) => body,
            Ok(None) => {
                tracing::warn!(url, "corps de requête trop long");
                return too_large();
            }
            Err(e) => {
                // Client parti, ou corps mal encodé : rien à traiter.
                tracing::debug!(error = %e, "requête illisible");
                let error = l.tr_with("cli-bad-request", &[("reason", e.to_string().into())]);
                return json(StatusCode::BAD_REQUEST, serde_json::json!({ "error": error }).to_string());
            }
        };
        let one = Arc::clone(&shared.one_at_a_time).lock_owned().await;
        // Le traitement bloque (rendu, disque) : hors des fils du runtime.
        tokio::task::spawn_blocking(move || {
            let _one = one;
            let (status, reply) = worker.api(&url, &body, window.as_deref());
            json(status, reply)
        })
        .await
    } else {
        tokio::task::spawn_blocking(move || worker.static_file(&url)).await
    };
    done.unwrap_or_else(|e| {
        tracing::error!(error = %e, "requête interrompue");
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    })
}

/// Sert l'interface et l'API, pour le développement seulement.
///
/// Onglets : `POST /api` (`{ tab, req }`) ; espace de travail : `POST
/// /api/workspace` ; dictée : `POST /api/stt` ; agent : `POST /api/agent`
/// (chaque commande nomme son onglet) et le flux `GET /api/events`. Une
/// requête qui ne vient pas de l'interface locale est refusée (403, voir
/// `guard`) ; hors de la boucle locale, sans le jeton du lancement aussi (401).
///
/// Chaque connexion a `[serve] header_timeout_ms` pour envoyer ses en-têtes ;
/// au-delà de `[serve] max_connections` connexions simultanées, une nouvelle
/// est fermée aussitôt (voir `listen`).
///
/// Ctrl-C, SIGTERM ou SIGHUP arrêtent le serveur proprement : les requêtes en
/// cours reçoivent leur réponse (`GRACE` au plus), les flux d'évènements se
/// terminent, la pile de l'agent s'arrête, puis `serve` rend la main (code de
/// sortie 0).
pub fn serve(
    out: &mut Out<'_>,
    input: Option<&Path>,
    port: Option<u16>,
    ui: &Path,
    fonts: Fonts,
    platform: &Platform,
) -> Result<()> {
    // The given file opens in the first tab, `t-1`. The workspace is shared by
    // the server and the agent (`Sessions`). Its tabs write in a random folder
    // of `<data>/serve` of this process only, removed at exit and never read
    // back: each tab's agent works in an empty folder there (t-1413).
    let dir = platform.settings.paths.data().join(SERVE_DIR);
    // Le serveur, les outils MCP et l'agent : un seul runtime tokio.
    let host = Host::start(platform, HostOptions { fonts, input, dir: Some(&dir), speaker: true })?;
    // The server's state and leases are gone when `run` returns, before the stack stops, on every path.
    let result = run(out, &host, port, ui, platform);
    host.shutdown();
    result?;
    out.line("cli-stopped", &[])?;
    Ok(())
}

/// Everything `serve` does once the host runs: bases lease, bind, token, signal handler, the server.
fn run(out: &mut Out<'_>, host: &Host, port: Option<u16>, ui: &Path, platform: &Platform) -> Result<()> {
    let settings = &platform.settings;
    let (addr, port) = (settings.serve.host.as_str(), port.unwrap_or(settings.serve.port));
    let runtime = &host.runtime;
    // The tabs lease their data bases: the lease file is kept fresh while the server runs.
    let _leases = platform.bases()?.spawn_refresh(runtime.handle());
    let listener = runtime.block_on(tokio::net::TcpListener::bind((addr, port)))?;
    let bound = listener.local_addr()?;
    // Joignable depuis le réseau : un jeton par lancement, exigé par la garde (t-193).
    let token = if reachable_from_network(bound.ip()) {
        tracing::warn!("{}", platform.localizer.tr_with("cli-exposed", &[("host", addr.into())]));
        Some(Token::generate(bound.port())?)
    } else {
        None
    };
    let stop = Arc::new(tokio::sync::Notify::new());
    {
        let stop = Arc::clone(&stop);
        ctrlc::set_handler(move || stop.notify_one())?;
    }
    out.line("cli-serving", &[("host", addr.into()), ("port", bound.port().into())])?;
    if let Some(token) = &token {
        out.line("cli-serving-token", &[("url", token_url(addr, bound.port(), token).into())])?;
    }
    out.line("cli-models-dir", &[("dir", host.stt.models_dir().display().to_string().into())])?;
    let clients = Clients::default();
    Workspace::on_results(&host.workspace, results_landed(clients.clone()));
    {
        let c = clients.clone();
        host.stack.forward(move |name, json| c.send(name, &json));
    }
    let shared = Arc::new(Shared {
        workspace: host.workspace.clone(),
        stack: host.stack.clone(),
        stt: host.stt.clone(),
        clients: clients.clone(),
        platform: platform.clone(),
        ui: ui.to_owned(),
        host: addr.to_owned(),
        token,
        one_at_a_time: Arc::new(tokio::sync::Mutex::new(())),
    });
    let app = Router::new().fallback(handle).with_state(shared);
    // Les flux d'évènements ne finissent jamais d'eux-mêmes : l'arrêt les clôt,
    // sinon ils occuperaient toute la grâce.
    let shutdown = async move {
        stop.notified().await;
        clients.close();
    };
    let limits = Limits::new(settings.serve.header_timeout(), settings.serve.max_connections.get());
    // Une requête longue ne retient pas l'arrêt plus de `GRACE` (voir `serve_connections`).
    if runtime.block_on(serve_connections(listener, app, limits, GRACE, shutdown)) {
        tracing::warn!("arrêt : requêtes en cours abandonnées");
    }
    Ok(())
}

/// The sink told when query results land in a tab: the tab's page reads its snapshot and the
/// workspace view again, as for the agent's `McpEvent::Changed` (Tauri re-emits the view). Every
/// page gets it: a data canvas page rereads its view on any tab's `changed`.
fn results_landed(clients: Clients) -> impl Fn(&str) + Send + Sync + 'static {
    move |tab| {
        let changed = serde_json::json!({ "tab": tab, "event": { "kind": "changed" } });
        clients.send("mcp", &changed.to_string());
    }
}

#[cfg(test)]
#[path = "serve_tests.rs"]
mod serve_tests;
