//! The turn router in a tab's agent: which target, simple or complex, runs a turn.
//!
//! The stack builds one [`Routing`] when the settings' targets differ: one router for every tab,
//! and the simple target's link (the complex link itself when both targets share a preset, each
//! target then on a session of its own, see [`Lane::agent`]). A deck tab's turn is classified
//! before it connects; any other tab's turn, and any turn the router cannot decide in time, goes
//! to the complex target, as does a turn whose simple target cannot start (recorded as a
//! fallback). A simple target that failed to start is not tried again in this app run: its later
//! simple turns go to complex at once, recorded as the same fallback. The user's text stays in
//! the process: logs carry the route and its reason only.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use agent_client_protocol::schema::v1::StopReason;
use oku_slides_core::{ROUTE_FALLBACK_PREFIX, UsageRoute};
use oku_slides_router::{APP_BUDGET, Role, Route, RouteReason, Router, TurnFacts};
use oku_slides_session::{DocumentKind, Platform};
use tokio::sync::mpsc;

use crate::AgentEvent;
use crate::choice::AgentChoice;
use crate::config::{Launch, SIMPLE_PROCESS_DIR};
use crate::events::as_text;
use crate::link::Link;
use crate::recap::TurnLog;
use crate::tab_agent::{Command, Ctx, Instruction};

/// What routes a tab's turns: the router and the simple target.
#[derive(Debug, Clone)]
pub struct Routing {
    /// The router, shared by every tab.
    pub(crate) router: Router,
    /// The simple target's link; the complex link itself when both targets share a preset.
    pub(crate) simple: Link,
    /// The model the simple target's sessions ask; `None`: the agent's.
    simple_model: Option<String>,
    /// The probability of "simple" above which a turn goes to the simple target.
    threshold: f32,
    /// Set once the simple target failed to start, for every tab and for the app run.
    simple_unusable: Arc<AtomicBool>,
}

impl Routing {
    /// Routes with `router` at `threshold` to `simple`, whose sessions ask `simple_model`.
    #[must_use]
    pub fn new(router: Router, simple: Link, simple_model: Option<String>, threshold: f32) -> Self {
        Self { router, simple, simple_model, threshold, simple_unusable: Arc::default() }
    }

    /// Whether the simple target failed to start in this app run.
    pub(crate) fn simple_unusable(&self) -> bool {
        self.simple_unusable.load(Ordering::Acquire)
    }

    /// Marks the simple target unusable for the app run; `true` only for the first call.
    pub(crate) fn give_up_simple(&self) -> bool {
        !self.simple_unusable.swap(true, Ordering::AcqRel)
    }

    /// The routing the settings ask, `None` when both targets are the same: no router then, so
    /// nothing is downloaded.
    ///
    /// `complex` is the stack's complex link. A simple target on another preset gets a link of
    /// its own, with its own process folder: the two agents may run at once.
    pub(crate) fn from_settings(platform: &Platform, complex: &Link) -> Option<Self> {
        let agent = &platform.settings.agent;
        if !agent.routed() {
            return None;
        }
        let target = agent.simple();
        let simple = if target.preset == agent.complex().preset {
            complex.clone()
        } else {
            // The settings check each target names a preset: this is only a guard.
            let Some(preset) = agent.preset(&target.preset) else {
                tracing::warn!(preset = %target.preset, "router: the simple target names no preset, turns not routed");
                return None;
            };
            let process_dir = platform.settings.paths.data().join(SIMPLE_PROCESS_DIR);
            let launch = Launch { process_dir, ..AgentChoice::launch_of(preset, platform) };
            Link::for_preset(&target.preset, launch, target.model.clone(), platform.storage.clone())
        };
        let router =
            Router::start(platform.settings.paths.models(), platform.settings.models.clone(), platform.storage.clone());
        Some(Self::new(router, simple, target.model.clone(), agent.router_threshold()))
    }
}

/// The target a turn runs on.
#[derive(Debug)]
pub(crate) struct Lane {
    /// Its link.
    pub link: Link,
    /// The model the turn asks of its session; `None`: the session's.
    pub model: Option<String>,
    /// The fingerprint its session is kept under, and its name in the tab's turn log: the
    /// link's [`Link::agent_id`], or [`Link::simple_agent_id`] for a simple target sharing the
    /// complex link, so each target keeps a session of its own on its own model.
    pub agent: String,
    /// The router's choice, recorded with the turn's usage; `None` when the tab is not routed.
    pub route: Option<UsageRoute>,
    /// The recap of the turns the target missed, sent before the turn's guides.
    pub recap: Option<String>,
    /// The complex lane that runs the turn when this simple target cannot start, recorded as
    /// a fallback; `None` on any other lane.
    pub instead: Option<Box<Lane>>,
}

impl Lane {
    /// The lane of `link`, asking `model`, unrouted.
    fn of(link: &Link, model: Option<String>) -> Self {
        Self { link: link.clone(), model, agent: link.agent_id(), route: None, recap: None, instead: None }
    }

    /// The simple target's lane, unrouted: on the complex link, under a key of its own.
    pub(crate) fn simple(routing: &Routing, complex: &Link) -> Self {
        let mut lane = Self::of(&routing.simple, routing.simple_model.clone());
        if routing.simple.shares(complex) {
            lane.agent = routing.simple.simple_agent_id();
        }
        lane
    }
}

/// What routing made of a turn.
#[derive(Debug)]
pub(crate) enum Routed {
    /// The turn runs on this lane.
    Run(Lane),
    /// A command came while the router decided: the turn is dropped, its route too, and the
    /// command, if any, plays next.
    Dropped(Option<Command>),
}

/// Routes turn `turn` of `instruction` in the tab of `ctx`: on `complex` when `routing` is `None`.
///
/// The router answers within [`APP_BUDGET`]; meanwhile any command drops the turn. `log` is the
/// tab's turn log: empty, the turn is the tab's first.
pub(crate) async fn route(
    ctx: &Ctx,
    complex: &Link,
    routing: Option<&Routing>,
    log: &TurnLog,
    (turn, instruction): (u32, &Instruction),
    rx: &mut mpsc::UnboundedReceiver<Command>,
) -> Routed {
    let Some(routing) = routing else { return Routed::Run(Lane::of(complex, complex.wanted_model())) };
    let (tab, source, deck) = (ctx.tab.clone(), ctx.instructions.clone(), ctx.kind == DocumentKind::Deck);
    let read = tokio::task::spawn_blocking(move || {
        let slides = if deck { tab.with(|s| s.deck().slides.len()).ok() } else { None };
        (slides, source.router().into_owned(), source.recap().into_owned())
    });
    let (slides, template, framing) = match read.await {
        Ok(read) => read,
        Err(e) => {
            tracing::warn!(tab = %ctx.tab.tab(), error = %e, "router: blocking task lost, turn goes complex");
            return Routed::Run(Lane::of(complex, complex.wanted_model()));
        }
    };
    let facts = TurnFacts {
        text: instruction.text.clone(),
        attachments: instruction.attachments.len(),
        slides,
        first: log.is_empty(),
        tune: instruction.tune,
        deck,
    };
    let classify = routing.router.classify(facts, template, routing.threshold, APP_BUDGET);
    tokio::pin!(classify);
    let route = tokio::select! {
        route = &mut classify => route,
        cmd = rx.recv() => {
            tracing::info!(tab = %ctx.tab.tab(), turn, "router: turn dropped by a command before its route");
            ctx.emit(AgentEvent::TurnEnded { turn, stop: as_text(&StopReason::Cancelled) });
            ctx.emit(AgentEvent::idle());
            return Routed::Dropped(cmd.filter(|c| !matches!(c, Command::Cancel)));
        }
    };
    let p_simple = match route.reason {
        RouteReason::Decided { p_simple } => Some(p_simple),
        RouteReason::Rule(_) | RouteReason::Fallback(_) => None,
    };
    let recorded = usage_route(&route);
    tracing::info!(tab = %ctx.tab.tab(), turn, route = %recorded.role, reason = %recorded.reason, ?p_simple, "router: turn routed");
    let complex_lane = |route: UsageRoute| {
        let mut lane = Lane::of(complex, complex.wanted_model());
        lane.recap = log.recap_for(&lane.agent, &framing);
        lane.route = Some(route);
        lane
    };
    let fallback =
        || UsageRoute { role: as_text(&Role::Complex), reason: format!("{ROUTE_FALLBACK_PREFIX}{SIMPLE_UNAVAILABLE}") };
    let lane = match route.role {
        // Not tried again: a target that hangs in its handshake would delay every simple turn.
        Role::Simple if routing.simple_unusable() => complex_lane(fallback()),
        Role::Simple => {
            let mut lane = Lane::simple(routing, complex);
            lane.recap = log.recap_for(&lane.agent, &framing);
            lane.route = Some(recorded);
            // A simple target of its own may fail to start: the complex one runs the turn then.
            if !routing.simple.shares(complex) {
                lane.instead = Some(Box::new(complex_lane(fallback())));
            }
            lane
        }
        Role::Complex => complex_lane(recorded),
    };
    Routed::Run(lane)
}

/// The fallback cause of a turn the simple target could not start.
const SIMPLE_UNAVAILABLE: &str = "simple_unavailable";

/// The route as the usage ledger records it: `simple`/`complex`, and `decided:<p_simple>` (two
/// decimals), `rule:<rule>` or `fallback:<cause>`.
pub(crate) fn usage_route(route: &Route) -> UsageRoute {
    let role = as_text(&route.role);
    let reason = match route.reason {
        RouteReason::Decided { p_simple } => format!("decided:{p_simple:.2}"),
        RouteReason::Rule(hard) => format!("rule:{}", as_text(&hard)),
        RouteReason::Fallback(cause) => format!("{ROUTE_FALLBACK_PREFIX}{}", as_text(&cause)),
    };
    UsageRoute { role, reason }
}

#[cfg(test)]
#[path = "routing_tests.rs"]
mod routing_tests;
