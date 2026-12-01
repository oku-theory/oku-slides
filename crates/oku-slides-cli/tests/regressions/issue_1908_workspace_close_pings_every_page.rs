//! t-1908: closing a deck tab left a browser data canvas page on a stale graph.
//!
//! A data canvas page in another window has no App of its deck tab: it rereads the view only when
//! the dev server pings `workspace`. An `/api/workspace` close pinged nothing, so the page never
//! learned its deck tab, and its own canvas tab, had closed.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Stdio;
use std::time::{Duration, Instant};

use speculoos::prelude::*;

use crate::common::{FIXTURE, http, oku_slides, serve, workdir};

#[test]
fn serve_workspace_close_pings_every_page_to_reread_the_view() {
    let dir = workdir("close-ping");
    let served = serve(
        oku_slides(&dir, "en")
            .env("OKU_SLIDES_PATHS__MODELS", dir.join("models"))
            .args(["serve", FIXTURE])
            .stderr(Stdio::null()),
    );
    let port = served.port;
    // A second tab: closing the first leaves the window one.
    let (status, view) = http(port, "POST", "/api/workspace", r#"{"cmd":"new_tab","window":"w-1"}"#);
    assert_that!(status).named(&view).is_equal_to(200);

    let mut events = TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|e| panic!("connect: {e}"));
    write!(events, "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n")
        .unwrap_or_else(|e| panic!("request: {e}"));
    events.set_read_timeout(Some(Duration::from_millis(200))).unwrap_or_else(|e| panic!("timeout: {e}"));
    let mut head = [0u8; 12];
    events.read_exact(&mut head).unwrap_or_else(|e| panic!("stream: {e}"));
    assert_that!(&head).is_equal_to(b"HTTP/1.1 200");

    let (status, reply) = http(port, "POST", "/api/workspace", r#"{"cmd":"close","tab":"t-1","discard":true}"#);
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
