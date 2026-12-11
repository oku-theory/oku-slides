//! The workspace and agent stack that `serve` and `replay` both run on.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use color_eyre::eyre::{Result, eyre};
use oku_slides_agent::{Stack, Voices};
use oku_slides_i18n::Localize;
use oku_slides_platform::Platform;
use oku_slides_render::Fonts;
use oku_slides_session::Workspace;
use oku_slides_session::agent::{AgentWorkspace, Sessions, UnavailableApp};
use oku_slides_stt::{Speaker, Stt};

/// Time left to requests in flight at shutdown, then to the runtime to end its tasks.
pub(crate) const GRACE: Duration = Duration::from_secs(5);

/// How [`Host::start`] builds the workspace.
pub(crate) struct HostOptions<'a> {
    pub fonts: Fonts,
    /// A deck file opened in the first tab.
    pub input: Option<&'a Path>,
    /// `Some`: the tabs' state goes in a new folder under it (`Workspace::new_in`).
    pub dir: Option<&'a Path>,
    /// Gives the stack a read-aloud voice.
    pub speaker: bool,
}

/// A workspace, its agent stack and dictation, on one tokio runtime.
///
/// The field order matters: the stack and the workspace drop before the runtime.
/// No `Drop` impl: callers end it with [`Host::shutdown`] on every path; one
/// dropped without it only skips the orderly stack shutdown. Shut down or drop a
/// `Host` from synchronous code only: dropping a tokio `Runtime` inside an async
/// context panics.
pub(crate) struct Host {
    pub stack: Arc<Stack>,
    pub workspace: Arc<Mutex<Workspace>>,
    pub stt: Stt,
    pub runtime: tokio::runtime::Runtime,
}

impl Host {
    /// Starts the runtime, the workspace and the agent stack (the dev server is no app: `UnavailableApp`).
    ///
    /// The caller attaches its own sink with `Stack::forward` (once only) and takes
    /// the data bases lease itself.
    pub(crate) fn start(platform: &Platform, opts: HostOptions<'_>) -> Result<Self> {
        let HostOptions { fonts, input, dir, speaker } = opts;
        let opened = match dir {
            Some(dir) => Workspace::new_in(fonts, platform, input, dir),
            None => Workspace::new(fonts, platform, input),
        };
        // The localized message says the cause (a render's timeout, memory, crash or diagnostics).
        let workspace = opened.map_err(|e| eyre!(e.localize(&platform.localizer)))?;
        let workspace = Arc::new(Mutex::new(workspace));
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
        let stt = Stt::new(platform);
        let sessions: Arc<dyn Sessions> = workspace.clone();
        let focus: Arc<dyn AgentWorkspace> = workspace.clone();
        // One read-aloud voice for the process; without a run loop, its watchdog ends each speech (R40).
        let speaker = speaker.then(|| Speaker::for_platform(platform, Some(stt.clone())));
        let voices = Voices { stt: Some(stt.clone()), speaker };
        let stack = Stack::start(sessions, platform, voices, focus, Arc::new(UnavailableApp), runtime.handle().clone());
        Ok(Self { stack, workspace, stt, runtime })
    }

    /// Stops the stack while the runtime that carries it still runs, then the runtime.
    ///
    /// `block_on` is allowed here: call it from synchronous code only.
    pub(crate) fn shutdown(self) {
        let Self { stack, workspace, stt, runtime } = self;
        runtime.block_on(stack.shutdown());
        drop(stack);
        drop(workspace);
        drop(stt);
        runtime.shutdown_timeout(GRACE);
    }
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod host_tests;
