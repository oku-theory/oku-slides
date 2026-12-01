//! t-1899: a deck page kept a stale strip after its data canvas page's undo.
//!
//! A browser page rereads the view, and its App its snapshot, only when the dev server pings
//! `workspace`. A tab request that changed the deck but no shown tab info (a second edit of an
//! unsaved deck: only its dirty revision moves) pinged nothing, so the deck's other pages never
//! learned it changed.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Stdio;
use std::time::{Duration, Instant};

use speculoos::prelude::*;

use crate::common::{FIXTURE, http, oku_slides, serve, workdir};

/// A tab request setting slide `s-constat`'s kicker to `text`.
fn kicker(text: &str) -> String {
    format!(
        r#"{{"tab":"t-1","req":{{"cmd":"apply","label":"edit","ops":[{{"op":"set_param","target":{{"slide":"s-constat"}},"param":"kicker","value":"{text}"}}]}}}}"#
    )
}

#[test]
fn serve_deck_edit_of_unsaved_deck_pings_every_page() {
    let dir = workdir("deck-edit-ping");
    let served = serve(
        oku_slides(&dir, "en")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve", FIXTURE])
            .stderr(Stdio::null()),
    );
    let port = served.port;
    // The first edit makes the deck unsaved: its tab info changes, which pings already.
    let (status, reply) = http(port, "POST", "/api", &kicker("Un"));
    assert_that!(status).named(&reply).is_equal_to(200);

    let mut events = TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connect: {e}"));
    write!(events, "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n")
        .unwrap_or_else(|e| panic!("request: {e}"));
    events.set_read_timeout(Some(Duration::from_millis(200))).unwrap_or_else(|e| panic!("timeout: {e}"));
    let mut head = [0u8; 12];
    events.read_exact(&mut head).unwrap_or_else(|e| panic!("stream: {e}"));
    assert_that!(&head).is_equal_to(b"HTTP/1.1 200");

    let (status, reply) = http(port, "POST", "/api", &kicker("Deux"));
    assert_that!(status).named(&reply).is_equal_to(200);

    let mut read = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline && !String::from_utf8_lossy(&read).contains("event: workspace") {
        let mut chunk = [0u8; 1024];
        match events.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => read.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => panic!("stream: {e}"),
        }
    }
    assert_that!(String::from_utf8_lossy(&read).into_owned()).contains("event: workspace");
}
