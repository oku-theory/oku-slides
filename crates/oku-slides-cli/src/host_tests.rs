use speculoos::prelude::*;

use std::path::Path;

use oku_slides_platform::Platform;
use oku_slides_render::Fonts;
use oku_slides_session::{Settings, Workspace};

use super::{Host, HostOptions};

fn platform_on(data: &Path) -> Platform {
    platform_with(data, |_| {})
}

fn platform_with(data: &Path, tweak: impl FnOnce(&mut Settings)) -> Platform {
    let mut settings = Settings::defaults().unwrap_or_else(|e| panic!("settings: {e}"));
    settings.paths.data = Some(data.to_owned());
    settings.paths.decks = Some(data.join("decks"));
    settings.i18n.locale = Some("fr".into());
    tweak(&mut settings);
    Platform::with_settings(settings).unwrap_or_else(|e| panic!("platform: {e}"))
}

fn options<'a>() -> HostOptions<'a> {
    HostOptions { fonts: Fonts::default(), input: None, dir: None, speaker: false }
}

#[test]
fn host_start_opens_one_deck_tab() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let h = Host::start(&platform_on(data.path()), options()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(Workspace::lock(&h.workspace).tab_ids().len()).is_equal_to(1);
    h.shutdown();
}

#[test]
fn host_start_in_a_folder_opens_one_deck_tab() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let dir = data.path().join("own");
    let opts = HostOptions { dir: Some(&dir), ..options() };
    let h = Host::start(&platform_on(data.path()), opts).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(Workspace::lock(&h.workspace).tab_ids().len()).is_equal_to(1);
    h.shutdown();
}

#[test]
fn host_start_failed_render_reports_its_localized_cause() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    // Too short for any compile: the open render times out.
    let platform = platform_with(data.path(), |s| s.render.timeout_ms = 1);
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/roadmap.json");
    let opts = HostOptions { input: Some(&input), ..options() };
    let Err(e) = Host::start(&platform, opts) else { panic!("the open render should time out") };
    let timeout = platform.localizer.tr_with("render-timeout", &[("seconds", 1u64.into())]);
    assert_that!(e.to_string()).is_equal_to(timeout);
}

#[test]
fn host_dropped_without_shutdown_does_not_panic() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let h = Host::start(&platform_on(data.path()), options()).unwrap_or_else(|e| panic!("{e}"));
    drop(h);
}

#[test]
fn serve_bind_failure_still_shuts_host_down() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap_or_else(|e| panic!("{e}"));
    let port = taken.local_addr().unwrap_or_else(|e| panic!("{e}")).port();
    let platform = platform_on(data.path());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut out = crate::out::Out::new(&platform.localizer);
        let result = crate::serve::serve(&mut out, None, Some(port), Path::new("."), Fonts::default(), &platform);
        let _ = tx.send(result.is_err());
    });
    let failed = rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap_or_else(|e| panic!("serve hung: {e}"));
    assert_that!(failed).is_true();
}
