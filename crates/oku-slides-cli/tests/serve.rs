//! The dev server (`oku-slides serve`), run for real: API, limits, shutdown.
//!
//! Each test has its own data directory (`OKU_SLIDES_PATHS__DATA`).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{FIXTURE, Served, Workdir, http, oku_slides, request, serve, workdir};
use rstest::rstest;
use speculoos::prelude::*;

#[test]
fn serve_answers_the_api_the_dictation_and_static_files() {
    let dir = workdir("serve");
    let ui = dir.join("ui");
    std::fs::create_dir_all(&ui).unwrap();
    std::fs::write(ui.join("index.html"), "<h1>Oku Slides</h1>").unwrap();
    std::fs::write(dir.join("secret.txt"), "privé").unwrap();
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve", FIXTURE, "--ui"])
            .arg(&ui)
            .stderr(Stdio::null()),
    );
    let port = served.port;

    let (status, snapshot) = http(port, "POST", "/api", r#"{"tab":"t-1","req":{"cmd":"snapshot"}}"#);
    assert_that!(status).is_equal_to(200);
    let snapshot: serde_json::Value = serde_json::from_str(&snapshot).unwrap();
    assert_that!(snapshot["slides"].as_array().map(Vec::len)).is_equal_to(Some(8));

    let (status, error) = http(port, "POST", "/api", r#"{"tab":"t-1","req":{"cmd":"slide","id":"absente"}}"#);
    assert_that!(status).is_equal_to(400);
    assert_that!(error).contains("Slide introuvable : absente");

    let (status, error) = http(port, "POST", "/api", "pas du json");
    assert_that!(status).is_equal_to(400);
    assert_that!(error).contains("requête invalide");

    // Un deuxième onglet : vierge, distinct du premier.
    let (status, view) = http(port, "POST", "/api/workspace", r#"{"cmd":"new_tab","window":"w-1"}"#);
    assert_that!(status).is_equal_to(200);
    assert_that!(view.as_str()).contains(r#""id":"t-2""#);
    let (status, blank) = http(port, "POST", "/api", r#"{"tab":"t-2","req":{"cmd":"snapshot"}}"#);
    assert_that!(status).is_equal_to(200);
    let blank: serde_json::Value = serde_json::from_str(&blank).unwrap();
    assert_that!(blank["slides"].as_array().map(Vec::len)).is_equal_to(Some(2));
    let (status, error) = http(port, "POST", "/api", r#"{"tab":"t-9","req":{"cmd":"snapshot"}}"#);
    assert_that!(status).is_equal_to(400);
    assert_that!(error).is_equal_to(r#"{"error":"Cet onglet n'est plus ouvert."}"#.to_owned());
    // Une page web d'une autre origine ne pilote pas le serveur.
    let local = format!("localhost:{port}");
    let with = |host: &str, origin: Option<&str>, body: &str| {
        let mut headers = vec![("Host", host), ("Content-Type", "application/json")];
        headers.extend(origin.map(|o| ("Origin", o)));
        request(port, "POST", "/api/workspace", &headers, body).0
    };
    let evil = with(&local, Some("http://evil.example"), r#"{"cmd":"new_window"}"#);
    assert_that!(evil).is_equal_to(403);
    // DNS rebinding : un nom étranger qui pointe sur 127.0.0.1.
    let rebound = with("evil.example", None, r#"{"cmd":"view"}"#);
    assert_that!(rebound).is_equal_to(403);
    let same = with(&local, Some(&format!("http://localhost:{port}")), r#"{"cmd":"view"}"#);
    assert_that!(same).is_equal_to(200);
    // Le proxy de Vite (`just web`, port 5173) garde l'en-tête `Host` du navigateur.
    let vite = with("localhost:5173", Some("http://localhost:5173"), r#"{"cmd":"view"}"#);
    assert_that!(vite).is_equal_to(200);
    // Les requêtes refusées n'ont rien changé : toujours une fenêtre, deux onglets.
    let (status, view) = http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#);
    assert_that!(status).is_equal_to(200);
    let view: serde_json::Value = serde_json::from_str(&view).unwrap();
    let windows = view["windows"].as_array().unwrap();
    assert_that!(windows.len()).is_equal_to(1);
    let tabs: Vec<&str> = windows[0]["tabs"].as_array().unwrap().iter().filter_map(|t| t["id"].as_str()).collect();
    assert_that!(tabs).is_equal_to(vec!["t-1", "t-2"]);

    let (status, stt) = http(port, "POST", "/api/stt", r#"{"cmd":"status"}"#);
    assert_that!(status).is_equal_to(200);
    assert_that!(stt).contains("\"state\":\"idle\"");

    let (status, page) = http(port, "GET", "/", "");
    assert_that!(status).is_equal_to(200);
    assert_that!(page).contains("Oku Slides");

    let (status, _) = http(port, "GET", "/../secret.txt", "");
    assert_that!(status).is_equal_to(404);
}

/// Le serveur de développement n'a pas de fenêtre native à quitter : fermer
/// la seule fenêtre est refusé (409, `{error}`), sans rien fermer.
#[test]
fn serve_close_window_on_the_only_window_answers_409_and_keeps_it() {
    let dir = workdir("serve-close-window");
    let ui = dir.join("ui");
    std::fs::create_dir_all(&ui).unwrap_or_else(|e| panic!("dossier ui : {e}"));
    std::fs::write(ui.join("index.html"), "<h1>Oku Slides</h1>").unwrap_or_else(|e| panic!("index.html : {e}"));
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve", "--ui"])
            .arg(&ui)
            .stderr(Stdio::null()),
    );
    let port = served.port;

    let (status, reply) = http(port, "POST", "/api/workspace", r#"{"cmd":"close_window","window":"w-1"}"#);
    assert_that!(status).is_equal_to(409);
    let reply: serde_json::Value = serde_json::from_str(&reply).unwrap_or_else(|e| panic!("réponse illisible : {e}"));
    assert_that!(reply["error"].as_str().is_some_and(|m| !m.is_empty())).is_true();

    let (status, view) = http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#);
    assert_that!(status).is_equal_to(200);
    let view: serde_json::Value = serde_json::from_str(&view).unwrap_or_else(|e| panic!("vue illisible : {e}"));
    assert_that!(view["windows"].as_array().map(Vec::len)).is_equal_to(Some(1));
    assert_that!(view["windows"][0]["label"].as_str()).is_equal_to(Some("w-1"));
}

/// Un corps de plus de 64 Mio est refusé (413) sans être traité ; le
/// serveur répond ensuite normalement. Un vrai corps, en « chunked » : sans
/// `Content-Length`, la limite tient pendant la lecture (l'annonce d'un
/// `Content-Length` trop grand est couverte par le test suivant).
#[test]
fn serve_body_over_64_mib_answers_413() {
    let dir = workdir("serve-body-cap");
    let ui = dir.join("ui");
    std::fs::create_dir_all(&ui).unwrap_or_else(|e| panic!("dossier ui : {e}"));
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve", "--ui"])
            .arg(&ui)
            .stderr(Stdio::null()),
    );
    let port = served.port;

    // Le serveur est prêt.
    assert_that!(http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#).0).is_equal_to(200);
    let size = 64 * 1024 * 1024 + 1;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connexion : {e}"));
    let head = format!(
        "POST /api/workspace HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
         Transfer-Encoding: chunked\r\n\r\n{size:x}\r\n"
    );
    // La réponse se lit en parallèle de l'envoi : le serveur répond 413 sans lire
    // la suite du corps, puis ferme la connexion (remise à zéro possible), et
    // l'envoi s'arrête là.
    let mut reader = s.try_clone().unwrap_or_else(|e| panic!("connexion : {e}"));
    reader.set_read_timeout(Some(Duration::from_secs(30))).unwrap_or_else(|e| panic!("délai : {e}"));
    let reply = std::thread::spawn(move || {
        let mut head = [0u8; 12];
        reader.read_exact(&mut head).map(|()| head)
    });
    std::io::Write::write_all(&mut s, head.as_bytes()).unwrap_or_else(|e| panic!("requête : {e}"));
    let chunk = vec![b' '; 1024 * 1024];
    let mut left = size;
    while left > 0 {
        let n = left.min(chunk.len());
        if std::io::Write::write_all(&mut s, &chunk[..n]).is_err() {
            break;
        }
        left -= n;
    }
    let head = reply.join().unwrap_or_else(|_| panic!("lecture")).unwrap_or_else(|e| panic!("réponse : {e}"));
    assert_that!(&head).is_equal_to(b"HTTP/1.1 413");
    let (status, _) = http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#);
    assert_that!(status).is_equal_to(200);
}

/// A server on the fixture, on its own fresh data and decks folders.
fn capped_server(name: &str) -> (Workdir, u16, Served) {
    let dir = workdir(name);
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .env("OKU_SLIDES_PATHS__DECKS", dir.join("decks"))
            .args(["serve", FIXTURE])
            .stderr(Stdio::null()),
    );
    let port = served.port;
    // Le serveur est prêt.
    assert_that!(http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#).0).is_equal_to(200);
    (dir, port, served)
}

/// `json` followed by spaces up to `bytes` bytes.
fn padded(json: &str, bytes: usize) -> String {
    format!("{json}{}", " ".repeat(bytes - json.len()))
}

/// The status of a POST to `path` with `body`; with none, of its head alone announcing `bytes`.
fn status_of(port: u16, path: &str, bytes: usize, body: Option<&str>) -> u16 {
    use std::io::Write as _;
    let Some(body) = body else {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connexion : {e}"));
        let head = format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
             Content-Length: {bytes}\r\n\r\n"
        );
        s.write_all(head.as_bytes()).unwrap_or_else(|e| panic!("requête : {e}"));
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap_or_else(|e| panic!("délai : {e}"));
        let mut buf = [0u8; 12];
        s.read_exact(&mut buf).unwrap_or_else(|e| panic!("pas de réponse sans le corps : {e}"));
        let head = String::from_utf8_lossy(&buf).to_string();
        return head.trim_start_matches("HTTP/1.1 ").trim().parse().unwrap_or_else(|e| panic!("{head}: {e}"));
    };
    http(port, "POST", path, body).0
}

/// The apply routes take a body of 8 MiB, not one byte more (413).
#[rstest]
#[case::tab_at_cap("/api", r#"{"tab":"t-1","req":{"cmd":"snapshot"}}"#, 8 * 1024 * 1024, 200)]
#[case::tab_over_cap("/api", r#"{"tab":"t-1","req":{"cmd":"snapshot"}}"#, 8 * 1024 * 1024 + 1, 413)]
#[case::workspace_at_cap("/api/workspace", r#"{"cmd":"view"}"#, 8 * 1024 * 1024, 200)]
#[case::workspace_over_cap("/api/workspace", r#"{"cmd":"view"}"#, 8 * 1024 * 1024 + 1, 413)]
fn http_apply_body(#[case] path: &str, #[case] json: &str, #[case] bytes: usize, #[case] status: u16) {
    let (_dir, port, _server) = capped_server("serve-apply-cap");
    let body = padded(json, bytes);
    let sent = (status == 200).then_some(body.as_str());
    assert_that!(status_of(port, path, bytes, sent)).is_equal_to(status);
}

/// The 8 MiB cap is the apply routes' own: dictation still takes a longer body.
#[test]
fn http_body_limit_does_not_apply_to_other_routes() {
    let (_dir, port, _server) = capped_server("serve-other-cap");
    let body = padded(r#"{"cmd":"status"}"#, 8 * 1024 * 1024 + 1);
    let (status, reply) = http(port, "POST", "/api/stt", &body);
    assert_that!(status).is_equal_to(200);
    assert_that!(reply).contains("\"state\":\"idle\"");
}

/// `[serve] header_timeout_ms` et `max_connections` viennent des réglages : une
/// connexion muette est fermée après le délai, une connexion de trop aussitôt.
#[test]
fn serve_applies_the_connection_limits_of_the_settings() {
    use std::io::Write as _;
    let dir = workdir("serve-limits");
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .env("OKU_SLIDES_SERVE__HEADER_TIMEOUT_MS", "500")
            .env("OKU_SLIDES_SERVE__MAX_CONNECTIONS", "1")
            .args(["serve"])
            .stderr(Stdio::null()),
    );
    let port = served.port;
    // Le serveur est prêt.
    assert_that!(http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#).0).is_equal_to(200);

    let closed_within = |s: &mut std::net::TcpStream, within: Duration| {
        // macOS refuse de régler une connexion déjà remise à zéro : fermée.
        if s.set_read_timeout(Some(within)).is_err() {
            return true;
        }
        let mut buf = [0u8; 64];
        match s.read(&mut buf) {
            Ok(0) => true,
            Ok(_) => false,
            Err(e) => !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut),
        }
    };
    // La place de la requête précédente se libère un instant après sa réponse.
    std::thread::sleep(Duration::from_millis(200));
    let mut mute = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connexion : {e}"));
    let since = Instant::now();
    // Seule place prise : une autre connexion est fermée sans réponse.
    let mut extra = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connexion : {e}"));
    let _ = write!(extra, "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    assert_that!(closed_within(&mut extra, Duration::from_millis(400))).named("connexion de trop").is_true();
    // La connexion muette, elle, est fermée après le délai des en-têtes.
    assert_that!(closed_within(&mut mute, Duration::from_secs(5))).named("connexion muette").is_true();
    assert_that!(since.elapsed() >= Duration::from_millis(400)).named("pas avant le délai").is_true();
}

/// Un `Content-Length` de plus de 64 Mio est refusé (413, texte) sans
/// attendre le corps.
#[test]
fn serve_announced_body_over_64_mib_answers_413_at_once() {
    use std::io::Write as _;
    let dir = workdir("serve-body-announced");
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve"])
            .stderr(Stdio::null()),
    );
    let port = served.port;
    // Le serveur est prêt.
    assert_that!(http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#).0).is_equal_to(200);

    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connexion : {e}"));
    let head = format!(
        "POST /api/workspace HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n",
        64 * 1024 * 1024 + 1
    );
    s.write_all(head.as_bytes()).unwrap_or_else(|e| panic!("requête : {e}"));
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap_or_else(|e| panic!("délai : {e}"));
    let mut buf = [0u8; 1024];
    let n = s.read(&mut buf).unwrap_or_else(|e| panic!("pas de réponse sans le corps : {e}"));
    let reply = String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase();
    assert_that!(reply.as_str()).starts_with("http/1.1 413");
    assert_that!(reply.as_str()).contains("content-type: text/plain; charset=utf-8");
}

/// Fermer le dernier onglet de la seule fenêtre viderait l'espace de travail :
/// l'interface resterait sur « chargement ». Refusé (409), rien n'est fermé.
#[test]
fn serve_close_last_tab_of_the_only_window_answers_409_and_keeps_it() {
    let dir = workdir("serve-close-last-tab");
    let ui = dir.join("ui");
    std::fs::create_dir_all(&ui).unwrap_or_else(|e| panic!("dossier ui : {e}"));
    std::fs::write(ui.join("index.html"), "<h1>Oku Slides</h1>").unwrap_or_else(|e| panic!("index.html : {e}"));
    let served = serve(
        oku_slides(&dir, "fr")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve", "--ui"])
            .arg(&ui)
            .stderr(Stdio::null()),
    );
    let port = served.port;

    // Deux onglets : le premier se ferme normalement.
    let (status, _) = http(port, "POST", "/api/workspace", r#"{"cmd":"new_tab","window":"w-1"}"#);
    assert_that!(status).is_equal_to(200);
    let (status, _) = http(port, "POST", "/api/workspace", r#"{"cmd":"close","tab":"t-1","discard":true}"#);
    assert_that!(status).is_equal_to(200);

    // Le dernier : refusé.
    let (status, reply) = http(port, "POST", "/api/workspace", r#"{"cmd":"close","tab":"t-2","discard":true}"#);
    assert_that!(status).is_equal_to(409);
    let reply: serde_json::Value = serde_json::from_str(&reply).unwrap_or_else(|e| panic!("réponse illisible : {e}"));
    assert_that!(reply["error"].as_str().is_some_and(|m| !m.is_empty())).is_true();

    let (status, view) = http(port, "POST", "/api/workspace", r#"{"cmd":"view"}"#);
    assert_that!(status).is_equal_to(200);
    let view: serde_json::Value = serde_json::from_str(&view).unwrap_or_else(|e| panic!("vue illisible : {e}"));
    assert_that!(view["windows"].as_array().map(Vec::len)).is_equal_to(Some(1));
    assert_that!(view["windows"][0]["tabs"][0]["id"].as_str()).is_equal_to(Some("t-2"));
}

#[cfg(unix)]
#[test]
fn serve_stops_cleanly_on_sigterm() {
    let dir = workdir("sigterm");
    let mut served = serve(
        oku_slides(&dir, "en").env("OKU_SLIDES_PATHS__MODELS", dir.join("models")).arg("serve").stderr(Stdio::null()),
    );
    let (port, child) = (served.port, &mut served.server.0);
    let (status, _) = http(port, "POST", "/api", r#"{"tab":"t-1","req":{"cmd":"snapshot"}}"#);
    assert_that!(status).is_equal_to(200);

    let killed = Command::new("kill").args(["-TERM", &child.id().to_string()]).status().unwrap();
    assert_that!(killed.success()).is_true();
    let deadline = Instant::now() + Duration::from_secs(10);
    let exit = loop {
        if let Some(exit) = child.try_wait().unwrap() {
            break exit;
        }
        assert_that!(Instant::now() < deadline).is_true();
        std::thread::sleep(Duration::from_millis(50));
    };
    // Bounded: a process that inherited serve's stdout must not hang the test.
    let printed: Vec<String> = std::iter::from_fn(|| served.lines.recv_timeout(Duration::from_secs(10)).ok()).collect();
    assert_that!(exit.success()).is_true();
    assert_that!(printed.last().map(String::as_str)).is_equal_to(Some("server stopped"));
}

/// Un flux d'évènements ouvert ne retient pas l'arrêt : SIGTERM termine le
/// serveur (code 0) en quelques secondes.
#[cfg(unix)]
#[test]
fn serve_stops_on_sigterm_with_an_open_event_stream() {
    use std::io::Write as _;
    let dir = workdir("sigterm-sse");
    let mut served = serve(
        oku_slides(&dir, "en").env("OKU_SLIDES_PATHS__MODELS", dir.join("models")).arg("serve").stderr(Stdio::null()),
    );
    let (port, child) = (served.port, &mut served.server.0);
    assert_that!(http(port, "POST", "/api", r#"{"tab":"t-1","req":{"cmd":"snapshot"}}"#).0).is_equal_to(200);

    let mut events = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connexion : {e}"));
    write!(events, "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n")
        .unwrap_or_else(|e| panic!("requête : {e}"));
    events.set_read_timeout(Some(Duration::from_secs(5))).unwrap_or_else(|e| panic!("délai : {e}"));
    let mut head = [0u8; 12];
    events.read_exact(&mut head).unwrap_or_else(|e| panic!("flux : {e}"));
    assert_that!(&head).is_equal_to(b"HTTP/1.1 200");

    let killed = Command::new("kill").args(["-TERM", &child.id().to_string()]).status();
    assert_that!(killed.is_ok_and(|k| k.success())).is_true();
    // Bien en deçà de `GRACE` (5 s) : le flux est clos, pas abandonné à l'échéance.
    let deadline = Instant::now() + Duration::from_secs(3);
    let exit = loop {
        if let Some(exit) = child.try_wait().unwrap_or_else(|e| panic!("attente : {e}")) {
            break exit;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("le serveur ne s'arrête pas avec un flux ouvert");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_that!(exit.code()).is_equal_to(Some(0));
}
