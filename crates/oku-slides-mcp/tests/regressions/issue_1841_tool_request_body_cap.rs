//! t-1841: a chart option's `waterfall.rowColors` map is deserialized before its entry count is
//! checked, so every agent write must be bounded in bytes first. The tool server answers a body
//! past `MAX_TOOL_REQUEST_BYTES` with 413, before any JSON is read.

use std::time::Duration;

use oku_slides_mcp::MAX_TOOL_REQUEST_BYTES;
use rstest::rstest;
use speculoos::prelude::*;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::common::start;

/// The status line answering an authorized `POST /mcp` of `len` bytes.
async fn status_of_post(len: usize) -> String {
    let h = start().await;
    let addr = h.server.url().trim_start_matches("http://").trim_end_matches("/mcp").to_owned();
    let mut stream = TcpStream::connect(&addr).await.unwrap_or_else(|e| panic!("connect: {e}"));
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nAuthorization: {}\r\nAccept: application/json, text/event-stream\r\nContent-Type: application/json\r\nContent-Length: {len}\r\n\r\n",
        h.server.authorization()
    );
    stream.write_all(head.as_bytes()).await.unwrap_or_else(|e| panic!("write head: {e}"));
    // The server may answer and close before the whole body is sent: a failed write is fine.
    let _ = stream.write_all(&vec![b' '; len]).await;
    let mut status = [0u8; 12];
    tokio::time::timeout(Duration::from_secs(10), stream.read_exact(&mut status))
        .await
        .unwrap_or_else(|_| panic!("status line expected"))
        .unwrap_or_else(|e| panic!("read status: {e}"));
    String::from_utf8_lossy(&status).into_owned()
}

#[rstest]
#[case::at_cap(MAX_TOOL_REQUEST_BYTES, false)]
#[case::over_cap(MAX_TOOL_REQUEST_BYTES + 1, true)]
#[tokio::test(flavor = "multi_thread")]
async fn tool_request_body_over_cap_is_answered_413(#[case] len: usize, #[case] refused: bool) {
    let status = status_of_post(len).await;
    assert_that!(status == "HTTP/1.1 413").named(&status).is_equal_to(refused);
}
