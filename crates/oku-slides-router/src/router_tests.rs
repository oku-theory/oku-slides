use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use speculoos::prelude::*;

use super::*;
use crate::decide::{Fallback, Role, RouteReason};
use crate::error::TokenizerSnafu;
use crate::facts::HardRule;

const THRESHOLD: f32 = 0.168;
const BUDGET: Duration = Duration::from_secs(5);

fn facts() -> TurnFacts {
    TurnFacts {
        text: "make the title bigger".to_owned(),
        attachments: 0,
        slides: Some(5),
        first: false,
        tune: false,
        deck: true,
    }
}

/// A backend that answers `answer` after `delay`, counting its calls.
struct Fake {
    answer: Result<(f32, f32), String>,
    delay: Duration,
    calls: Arc<AtomicUsize>,
}

impl Fake {
    fn new(answer: (f32, f32)) -> (Self, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        (Self { answer: Ok(answer), delay: Duration::ZERO, calls: calls.clone() }, calls)
    }
}

impl Backend for Fake {
    fn logits(&mut self, _prompt: &str) -> Result<(f32, f32), RouterError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.delay);
        self.answer.clone().map_err(|message| TokenizerSnafu { message }.build().into())
    }
}

/// A router whose download-and-load takes `load`, then gives `backend`; counts the provisions.
fn slow_router(load: Duration, backend: Fake) -> (Router, Arc<AtomicUsize>) {
    let provisions = Arc::new(AtomicUsize::new(0));
    let seen = provisions.clone();
    let router = Router::with_provisioner(move || {
        seen.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(load);
        Ok(Box::new(backend) as Box<dyn Backend>)
    });
    (router, provisions)
}

fn role_and_reason(route: Route) -> (Role, RouteReason) {
    (route.role, route.reason)
}

#[tokio::test]
async fn classify_before_ready_is_not_ready_and_warms() {
    let (fake, _) = Fake::new((5.0, 0.0));
    let (router, provisions) = slow_router(Duration::from_millis(50), fake);
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::NotReady)));
    router.ready().await.unwrap();
    assert_that!(provisions.load(Ordering::SeqCst)).is_equal_to(1);
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(route.role).is_equal_to(Role::Simple);
    assert_that!(matches!(route.reason, RouteReason::Decided { .. })).is_true();
}

#[tokio::test]
async fn classify_hard_rule_skips_the_backend_but_warms() {
    let (fake, calls) = Fake::new((5.0, 0.0));
    let (router, provisions) = slow_router(Duration::ZERO, fake);
    let first = TurnFacts { first: true, ..facts() };
    let route = router.classify(first, String::new(), THRESHOLD, BUDGET).await;
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Rule(HardRule::First)));
    router.ready().await.unwrap();
    assert_that!(provisions.load(Ordering::SeqCst)).is_equal_to(1);
    // Only the warm-up reached the backend, not the turn.
    assert_that!(calls.load(Ordering::SeqCst)).is_equal_to(1);
}

#[tokio::test]
async fn classify_never_waits_for_a_slow_download() {
    let (fake, _) = Fake::new((5.0, 0.0));
    let (router, _) = slow_router(Duration::from_millis(600), fake);
    let started = Instant::now();
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(started.elapsed() < Duration::from_millis(300)).is_true();
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::NotReady)));
    // Still loading: the next turn is not held either.
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(route.reason).is_equal_to(RouteReason::Fallback(Fallback::NotReady));
    assert_that!(started.elapsed() < Duration::from_millis(300)).is_true();
}

#[tokio::test]
async fn classify_over_budget_is_too_slow() {
    let (mut fake, _) = Fake::new((5.0, 0.0));
    fake.delay = Duration::from_millis(50);
    let router = Router::with_backend(fake);
    let route = router.classify(facts(), String::new(), THRESHOLD, Duration::from_millis(10)).await;
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::TooSlow)));
}

#[tokio::test]
async fn classify_backend_error_is_failed() {
    let (mut fake, _) = Fake::new((0.0, 0.0));
    fake.answer = Err("boom".to_owned());
    let router = Router::with_backend(fake);
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::Failed)));
}

#[tokio::test]
async fn classify_non_finite_logit_is_failed() {
    for answer in [(f32::NAN, 0.0), (0.0, f32::INFINITY), (f32::NEG_INFINITY, 0.0)] {
        let (fake, _) = Fake::new(answer);
        let router = Router::with_backend(fake);
        let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
        assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::Failed)));
    }
}

#[tokio::test]
async fn classify_with_a_backend_ready_decides() {
    let (fake, calls) = Fake::new((0.0, 5.0));
    let router = Router::with_backend(fake);
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(route.role).is_equal_to(Role::Complex);
    assert_that!(matches!(route.reason, RouteReason::Decided { .. })).is_true();
    assert_that!(calls.load(Ordering::SeqCst)).is_equal_to(1);
}

#[tokio::test]
async fn warm_twice_downloads_once() {
    let (fake, _) = Fake::new((5.0, 0.0));
    let (router, provisions) = slow_router(Duration::from_millis(20), fake);
    router.warm();
    router.warm();
    router.clone().warm();
    router.ready().await.unwrap();
    router.warm();
    assert_that!(provisions.load(Ordering::SeqCst)).is_equal_to(1);
}

#[tokio::test]
async fn ready_resolves_after_load() {
    let (fake, _) = Fake::new((5.0, 0.0));
    let (router, _) = slow_router(Duration::from_millis(30), fake);
    let started = Instant::now();
    assert_that!(router.ready().await.is_ok()).is_true();
    assert_that!(started.elapsed() >= Duration::from_millis(30)).is_true();
}

#[tokio::test]
async fn ready_reports_a_download_failure_and_turns_fail() {
    let router = Router::with_provisioner(|| Err(TokenizerSnafu { message: "no network".to_owned() }.build().into()));
    let err = router.ready().await.unwrap_err();
    assert_that!(err.to_string()).contains("no network");
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::Failed)));
}

/// Run by hand: `OKU_ROUTER_MODEL_DIR=<folder with the GGUF and tokenizer.json> cargo test -p
/// oku-slides-router real_model -- --ignored --nocapture`.
#[tokio::test]
#[ignore = "needs the downloaded model: set OKU_ROUTER_MODEL_DIR"]
async fn real_model_classifies_a_short_edit_as_simple() {
    let dir = std::env::var("OKU_ROUTER_MODEL_DIR").expect("OKU_ROUTER_MODEL_DIR");
    let started = Instant::now();
    let router =
        Router::with_provisioner(move || Ok(Box::new(Model::load(std::path::Path::new(&dir))?) as Box<dyn Backend>));
    router.ready().await.expect("the model loads and warms up");
    println!("load and warm-up {:?}", started.elapsed());
    let template = include_str!("../../oku-slides-agent/src/instructions/router.md").to_owned();
    for _ in 0..2 {
        let started = Instant::now();
        let route = router.classify(facts(), template.clone(), THRESHOLD, Duration::from_secs(10)).await;
        println!("{route:?} in {:?}", started.elapsed());
        assert_that!(route.role).is_equal_to(Role::Simple);
        assert_that!(matches!(route.reason, RouteReason::Decided { .. })).is_true();
    }
}

#[tokio::test]
async fn load_warms_the_model_up_before_any_turn() {
    let (fake, calls) = Fake::new((5.0, 0.0));
    let (router, _) = slow_router(Duration::ZERO, fake);
    router.ready().await.unwrap();
    assert_that!(calls.load(Ordering::SeqCst)).is_equal_to(1);
}

#[tokio::test]
async fn a_failing_warm_up_fails_the_load() {
    let (mut fake, _) = Fake::new((0.0, 0.0));
    fake.answer = Err("no kernel".to_owned());
    let (router, _) = slow_router(Duration::ZERO, fake);
    assert_that!(router.ready().await.is_err()).is_true();
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(route.reason).is_equal_to(RouteReason::Fallback(Fallback::Failed));
}

#[tokio::test]
async fn a_panic_while_loading_fails_the_router() {
    let router = Router::with_provisioner(|| panic!("metal init"));
    let err = tokio::time::timeout(Duration::from_secs(5), router.ready()).await.expect("ready does not hang");
    assert_that!(err.is_err()).is_true();
    let route = router.classify(facts(), String::new(), THRESHOLD, BUDGET).await;
    assert_that!(role_and_reason(route)).is_equal_to((Role::Complex, RouteReason::Fallback(Fallback::Failed)));
}

/// A backend that marks `dropped` when it goes away.
struct Dropped {
    dropped: Arc<std::sync::atomic::AtomicBool>,
}

impl Backend for Dropped {
    fn logits(&mut self, _prompt: &str) -> Result<(f32, f32), RouterError> {
        Ok((5.0, 0.0))
    }
}

impl Drop for Dropped {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn dropping_the_last_router_clone_ends_the_thread_and_frees_the_model() {
    let dropped = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = dropped.clone();
    let router = Router::with_provisioner(move || Ok(Box::new(Dropped { dropped: flag }) as Box<dyn Backend>));
    let clone = router.clone();
    assert_that!(router.ready().await.is_ok()).is_true();
    drop(router);
    drop(clone);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !dropped.load(Ordering::SeqCst) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_that!(dropped.load(Ordering::SeqCst)).is_true();
}
