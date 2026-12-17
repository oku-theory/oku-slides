//! Fake ACP agent: follows a JSON script (`--script <file>`), logs every message it receives
//! (`--log <file>`, one JSON line per message, `turn/end` once a prompt is answered) and can call
//! the MCP tools the client injects.
//!
//! Scenario: `{ "http": true, "turns": [ { "plan": [{"content","status"}],
//! "tool_calls": [{"id","title","input","output","status","before"}], "mcp": [{"tool","args"}], "chunks": ["…"],
//! "wait_cancel": false, "crash": false, "delay_ms": 0, "error": null, "parallel": false,
//! "ask_permission": false } ], "sessions": { "<n>": [ <turns> ] }, "crash_on_session": null }`; the
//! n-th prompt of a session plays turn n of that session (modulo the number of turns of
//! `sessions.<n>` when present for its number, else of `turns`). `<n>` is the session number
//! (numbered as `crash_on_session`, 1 = the first created), as a JSON key (a string).
//! Each session keeps its own MCP server (received with its `session/new`), turn count and
//! cancel (`session/cancel` wakes that session only). `delay_ms` makes a turn wait before its
//! reply; `crash_on_session` (1 = the first session created) exits the process on the first
//! prompt of the n-th session, as `crash` does.
//! `error` answers the prompt with a JSON-RPC error carrying that message (the agent goes on).
//! `parallel` runs the turn's MCP calls at once (parallel questions); their results are logged
//! in the scenario's order. Each MCP call's result is logged (`mcp/result`: `session`, `tool`,
//! `out`), never told: as with a real agent, the turn's text is only its `chunks` (the fallback
//! receipt takes its first sentence). `ask_permission` sends `session/request_permission`
//! before the turn's chunks, waits for the answer and logs its outcome
//! (`session/request_permission`). `"hang_initialize": true` (scenario level) never answers
//! `initialize` (a stuck start); `init_delay_ms` delays its reply. `load_session` / `resume`
//! (bool) announce and accept `session/load` / `session/resume`;
//! `unknown_sessions` (bool) makes them fail; `replay` (a list of texts) is replayed as
//! `agent_message_chunk` by `session/load`; `by_prompt` (`{ "<text>": Turn }`) plays that turn
//! when the prompt is exactly that text, before the choice by number, without moving the other
//! turns' numbering. Both requests are logged.
//! `new_session_delay_ms` delays the `session/new` reply (a slow open), `load_delay_ms` the
//! `session/load` one. `late_replay_ms` (a non-conforming agent) sends the `session/load`
//! replay after its reply, after that delay.
//! `models` (`[{ "id", "name" }]`) offers these models in a `model` select option of every
//! session reply (the first one in use); `session/set_config_option` is logged, switches the
//! session's model and answers its options, or fails for a value not offered.
//! `no_options_on_reopen` leaves the options out of the `session/load` and `session/resume` replies.
//! A turn's `usage` (`[total, input, output]`) goes in its prompt reply; its `cost`
//! (`{ "amount", "currency" }`) is sent as is, as the session's cumulative cost, in a
//! `usage_update` after its chunks: the scenario writes the running total, never a turn's share.
//! A cost with `after_reply` is sent after the prompt reply instead (background work).
//! In a step's `mcp` args, `${NAME}` in a string becomes that environment variable (an unset one
//! stays as written): a path under the run's fresh `OKU_SLIDES_PATHS__DECKS`, say.
//! `by_prefix` (`{ "<prefix>": Turn }`) plays that turn when no `by_prompt` matches and the prompt
//! starts with the prefix (the longest one wins), outside the numbering too; in its `mcp` args
//! `${ARG}` becomes the rest of the prompt, trimmed: a tab id the scenario cannot know ahead.
//! `by_contains` (`{ "<text>": Turn }`) plays that turn when no `by_prompt` matches and the prompt
//! holds the text (the longest one wins), before `by_prefix`, outside the numbering too: a
//! fulfilment judge's prompt, say.

use std::collections::HashMap;
use std::io::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_client_protocol::schema::v1::{
    AgentCapabilities, CancelNotification, CloseSessionRequest, CloseSessionResponse, ContentBlock, ContentChunk, Cost,
    InitializeRequest, InitializeResponse, LoadSessionRequest, LoadSessionResponse, McpCapabilities, McpServer,
    NewSessionRequest, NewSessionResponse, PermissionOption, PermissionOptionKind, Plan, PlanEntry, PlanEntryPriority,
    PlanEntryStatus, PromptCapabilities, PromptRequest, PromptResponse, RequestPermissionRequest, ResumeSessionRequest,
    ResumeSessionResponse, SessionCapabilities, SessionCloseCapabilities, SessionConfigOption,
    SessionConfigOptionCategory, SessionConfigSelectOption, SessionId, SessionNotification, SessionResumeCapabilities,
    SessionUpdate, SetSessionConfigOptionRequest, SetSessionConfigOptionResponse, StopReason, TextContent, ToolCall,
    ToolCallStatus, ToolCallUpdate, ToolCallUpdateFields, Usage, UsageUpdate,
};
use agent_client_protocol::{Agent, Client, ConnectionTo, Responder, Stdio};
use oku_slides_mcp::McpCaller;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Notify;

#[derive(Debug, Deserialize)]
#[expect(clippy::struct_excessive_bools, reason = "independent flags of the JSON scenario, read as they are")]
struct Script {
    #[serde(default = "yes")]
    http: bool,
    #[serde(default)]
    turns: Vec<Turn>,
    /// Number (1 = the first created) of the session whose first prompt crashes the process.
    #[serde(default)]
    crash_on_session: Option<usize>,
    /// A session's own scenario (key: its number, as `crash_on_session`, as a string);
    /// replaces `turns` for it when present.
    #[serde(default)]
    sessions: HashMap<String, Vec<Turn>>,
    /// Announces `promptCapabilities.image` (image blocks in a prompt).
    #[serde(default)]
    prompt_image: bool,
    /// Never answer `initialize`: a start that never ends.
    #[serde(default)]
    hang_initialize: bool,
    /// Wait before answering `initialize`, in milliseconds (a slow start).
    #[serde(default)]
    init_delay_ms: Option<u64>,
    /// Announces `session/load` and handles it.
    #[serde(default)]
    load_session: bool,
    /// Announces `session/resume` and handles it.
    #[serde(default)]
    resume: bool,
    /// `session/load` and `session/resume` answer with an error (unknown session).
    #[serde(default)]
    unknown_sessions: bool,
    /// Texts replayed (as `agent_message_chunk`) by `session/load`.
    #[serde(default)]
    replay: Vec<String>,
    /// Turn played when the prompt's text is exactly this key (before the choice by number).
    #[serde(default)]
    by_prompt: HashMap<String, Turn>,
    /// Turn played when the prompt starts with this key, `${ARG}` in its args the rest of it.
    #[serde(default)]
    by_prefix: HashMap<String, Turn>,
    /// Turn played when the prompt holds this key, the longest one, before `by_prefix`.
    #[serde(default)]
    by_contains: HashMap<String, Turn>,
    /// Wait before answering `session/new`, in milliseconds.
    #[serde(default)]
    new_session_delay_ms: u64,
    /// Wait before answering `session/load`, in milliseconds.
    #[serde(default)]
    load_delay_ms: u64,
    /// Replay sent after the `session/load` reply, after this delay (milliseconds).
    #[serde(default)]
    late_replay_ms: Option<u64>,
    /// Models offered in every session's `model` option; empty: no config option.
    #[serde(default)]
    models: Vec<FakeModel>,
    /// `session/load` and `session/resume` replies carry no config options (they are optional).
    #[serde(default)]
    no_options_on_reopen: bool,
}

/// A model the fake agent offers.
#[derive(Debug, Deserialize)]
struct FakeModel {
    id: String,
    name: String,
}

impl Script {
    /// The scenario when `--script` is unreadable: an empty turn, HTTP MCP announced.
    fn fallback() -> Self {
        Script {
            http: true,
            turns: vec![Turn::default()],
            crash_on_session: None,
            sessions: HashMap::new(),
            prompt_image: false,
            hang_initialize: false,
            init_delay_ms: None,
            load_session: false,
            resume: false,
            unknown_sessions: false,
            replay: Vec::new(),
            by_prompt: HashMap::new(),
            by_prefix: HashMap::new(),
            by_contains: HashMap::new(),
            new_session_delay_ms: 0,
            load_delay_ms: 0,
            late_replay_ms: None,
            models: Vec::new(),
            no_options_on_reopen: false,
        }
    }
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize)]
#[expect(clippy::struct_excessive_bools, reason = "a script's switches are independent, each read as written")]
struct Turn {
    #[serde(default)]
    plan: Vec<Step>,
    #[serde(default)]
    tool_calls: Vec<ToolStep>,
    #[serde(default)]
    mcp: Vec<McpStep>,
    #[serde(default)]
    chunks: Vec<String>,
    #[serde(default)]
    wait_cancel: bool,
    /// Exit the process instead of replying (after the cancel with `wait_cancel`).
    #[serde(default)]
    crash: bool,
    /// Delay before answering the turn, after the plan and before the MCP calls.
    #[serde(default)]
    delay_ms: u64,
    /// Answer the prompt with a JSON-RPC error carrying this message, after the turn's `cost`
    /// (unless sent after the reply).
    #[serde(default)]
    error: Option<String>,
    /// Run the turn's MCP calls at once (parallel questions), not one after the other.
    #[serde(default)]
    parallel: bool,
    /// End-of-turn usage `[total, input, output]`, sent in the prompt reply.
    #[serde(default)]
    usage: Option<[u64; 3]>,
    /// The session's cumulative cost, sent as `usage_update` after the chunks.
    #[serde(default)]
    cost: Option<FakeCost>,
    /// Ask the client's permission for a tool before the chunks, and log its answer.
    #[serde(default)]
    ask_permission: bool,
}

/// A cumulative session cost of the scenario.
#[derive(Debug, Clone, Deserialize)]
struct FakeCost {
    amount: f64,
    currency: String,
    /// Sent after the prompt reply, not before it.
    #[serde(default)]
    after_reply: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct Step {
    content: String,
    status: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ToolStep {
    id: String,
    title: String,
    /// Arguments sent as `raw_input`.
    #[serde(default)]
    input: Option<Value>,
    /// Result sent as `raw_output`.
    #[serde(default)]
    output: Option<Value>,
    /// `failed`: the call fails; otherwise it succeeds.
    #[serde(default)]
    status: Option<String>,
    /// The agent's text sent just before the call (it becomes a timeline note).
    #[serde(default)]
    before: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct McpStep {
    tool: String,
    #[serde(default)]
    args: Value,
}

struct State {
    script: Script,
    log: Option<Mutex<std::fs::File>>,
    /// Sessions created so far (numbered `sess-{n}`, 1 = the first).
    sessions: AtomicUsize,
    /// URL and `Authorization` header of each session's MCP server, by `SessionId`.
    mcp: Mutex<HashMap<String, (String, String)>>,
    /// Turns played, by session.
    turns: Mutex<HashMap<String, usize>>,
    /// Cancel notifier by session; `session/cancel` wakes its own only.
    wait_cancel: Mutex<HashMap<String, Arc<Notify>>>,
    /// The model each session uses, once changed by `session/set_config_option`.
    model: Mutex<HashMap<String, String>>,
}

impl State {
    /// The initial state, read from the command line.
    ///
    /// The scenario from `--script` (otherwise [`Script::fallback`]) and the log from `--log`.
    fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
        let script: Script = flag("--script")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(Script::fallback);
        let log = flag("--log")
            .and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok())
            .map(Mutex::new);
        Self {
            script,
            log,
            sessions: AtomicUsize::new(0),
            mcp: Mutex::new(HashMap::new()),
            turns: Mutex::new(HashMap::new()),
            wait_cancel: Mutex::new(HashMap::new()),
            model: Mutex::new(HashMap::new()),
        }
    }

    /// Records the `method` reopening of `session`, which keeps its MCP server.
    ///
    /// `method` is `session/load` or `session/resume`, with request `value`. False if the
    /// scenario refuses unknown sessions.
    fn reopen(&self, method: &str, value: &Value, session: &SessionId, mcp: &[McpServer]) -> bool {
        self.log(method, value);
        if self.script.unknown_sessions {
            return false;
        }
        self.remember_mcp(&session.0, mcp);
        true
    }

    /// Replays the scenario's `replay` texts into `session`, as `agent_message_chunk`.
    fn replay(&self, cx: &ConnectionTo<Client>, session: &SessionId) -> agent_client_protocol::Result<()> {
        for text in &self.script.replay {
            cx.send_notification(chunk(session, text.clone()))?;
        }
        Ok(())
    }

    /// Answers `initialize`: the scenario's capabilities, after its optional delay.
    async fn initialize(&self, req: InitializeRequest) -> InitializeResponse {
        self.log("initialize", &serde_json::to_value(&req).unwrap_or_default());
        self.log("pid", &serde_json::json!(std::process::id()));
        // Where the host started it: the tests check it is never the app's own folder.
        let cwd = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        self.log("cwd", &serde_json::json!(cwd));
        if self.script.hang_initialize {
            std::future::pending::<()>().await;
        }
        if let Some(ms) = self.script.init_delay_ms {
            tokio::time::sleep(Duration::from_millis(ms)).await;
        }
        let sessions = SessionCapabilities::new().close(SessionCloseCapabilities::new());
        let sessions = if self.script.resume { sessions.resume(SessionResumeCapabilities::new()) } else { sessions };
        InitializeResponse::new(req.protocol_version).agent_capabilities(
            AgentCapabilities::new()
                .mcp_capabilities(McpCapabilities::new().http(self.script.http))
                .load_session(self.script.load_session)
                .prompt_capabilities(PromptCapabilities::new().image(self.script.prompt_image))
                .session_capabilities(sessions),
        )
    }

    /// The config options of `session`: its `model` select, `None` without scenario models.
    fn config_options(&self, session: &str) -> Option<Vec<SessionConfigOption>> {
        let first = self.script.models.first()?;
        let model = self.model.lock().unwrap_or_else(PoisonError::into_inner);
        let current = model.get(session).cloned().unwrap_or_else(|| first.id.clone());
        let values: Vec<_> =
            self.script.models.iter().map(|m| SessionConfigSelectOption::new(m.id.clone(), m.name.clone())).collect();
        let option =
            SessionConfigOption::select("model", "Model", current, values).category(SessionConfigOptionCategory::Model);
        Some(vec![option])
    }

    /// The config options of a reopened `session`; none if the scenario leaves them out.
    fn reopen_options(&self, session: &str) -> Option<Vec<SessionConfigOption>> {
        if self.script.no_options_on_reopen { None } else { self.config_options(session) }
    }

    /// Answers `session/set_config_option`: the session's new options, `None` for an unknown value.
    fn set_config_option(&self, req: &SetSessionConfigOptionRequest) -> Option<Vec<SessionConfigOption>> {
        self.log("session/set_config_option", &serde_json::to_value(req).unwrap_or_default());
        let value = req.value.as_value_id()?.0.to_string();
        if req.config_id.0.as_ref() != "model" || !self.script.models.iter().any(|m| m.id == value) {
            return None;
        }
        let session = req.session_id.0.to_string();
        self.model.lock().unwrap_or_else(PoisonError::into_inner).insert(session.clone(), value);
        self.config_options(&session)
    }

    /// Answers `session/new`: a numbered `sess-<n>` session, which keeps its MCP server.
    async fn new_session(&self, req: &NewSessionRequest) -> NewSessionResponse {
        self.log("session/new", &serde_json::to_value(req).unwrap_or_default());
        if self.script.new_session_delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.script.new_session_delay_ms)).await;
        }
        let n = self.sessions.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("sess-{n}");
        self.remember_mcp(&id, &req.mcp_servers);
        let options = self.config_options(&id);
        NewSessionResponse::new(id).config_options(options)
    }

    /// The turn that prompt `req` plays.
    ///
    /// Picked by its text (`by_prompt`, `by_contains`, `by_prefix`), otherwise by its rank in the session. Exits the
    /// process if the scenario crashes this session.
    fn pick_turn(&self, req: &PromptRequest) -> Turn {
        let session_key = req.session_id.0.to_string();
        let said = req.prompt.iter().rev().find_map(|b| match b {
            ContentBlock::Text(t) => Some(t.text.as_str()),
            _ => None,
        });
        let by_prompt = said.and_then(|t| {
            self.script
                .by_prompt
                .get(t)
                .cloned()
                .or_else(|| holding_turn(&self.script.by_contains, t))
                .or_else(|| prefixed_turn(&self.script.by_prefix, t))
        });
        // A turn picked by its text stays out of the other turns' numbering.
        let index_in_session = {
            let mut turns = self.turns.lock().unwrap_or_else(PoisonError::into_inner);
            let count = turns.entry(session_key.clone()).or_insert(0);
            let i = *count;
            if by_prompt.is_none() {
                *count += 1;
            }
            i
        };
        let rank = State::session_index(&session_key);
        if index_in_session == 0 && self.script.crash_on_session == Some(rank) {
            std::process::exit(3);
        }
        let turns_script = self.script.sessions.get(&rank.to_string()).unwrap_or(&self.script.turns);
        match by_prompt {
            Some(t) => t,
            None => match turns_script.len() {
                0 => Turn::default(),
                n => turns_script[index_in_session % n].clone(),
            },
        }
    }

    fn log(&self, method: &str, params: &Value) {
        if let Some(file) = &self.log {
            let mut f = file.lock().unwrap_or_else(PoisonError::into_inner);
            // One write per line: the judge's agent and the tabs' append to the same log.
            let line = format!("{}\n", serde_json::json!({ "method": method, "params": params }));
            let _ = f.write_all(line.as_bytes());
        }
    }

    /// Notes that the prompt of `session` was answered (`stop`): what the e2e `waitForTool` waits on.
    fn log_turn_end(&self, session: &SessionId, stop: &str) {
        self.log("turn/end", &serde_json::json!({ "session": session.0.as_ref(), "stop": stop }));
    }

    /// The result of one of the scenario's MCP tool calls (`mcp/result`).
    fn log_result(&self, session: &str, step: &McpStep, out: &str) {
        self.log("mcp/result", &serde_json::json!({ "session": session, "tool": step.tool, "out": out }));
    }

    /// A fresh cancel notifier for `session` once its turn has played: a cancel that reached
    /// a turn not waiting for one is not stored for the next turn.
    fn fresh_notify(&self, session: &str) {
        let mut map = self.wait_cancel.lock().unwrap_or_else(PoisonError::into_inner);
        map.insert(session.to_owned(), Arc::new(Notify::new()));
    }

    /// The session's notifier, created when needed.
    fn notify_for(&self, session: &str) -> Arc<Notify> {
        let mut map = self.wait_cancel.lock().unwrap_or_else(PoisonError::into_inner);
        map.entry(session.to_owned()).or_insert_with(|| Arc::new(Notify::new())).clone()
    }

    /// Keeps the HTTP MCP server of `session` (URL and `Authorization`).
    fn remember_mcp(&self, session: &str, servers: &[McpServer]) {
        let http = servers.iter().find_map(|s| match s {
            McpServer::Http(h) => {
                let auth = h.headers.iter().find(|x| x.name == "Authorization").map(|x| x.value.clone())?;
                Some((h.url.clone(), auth))
            }
            _ => None,
        });
        if let Some(http) = http {
            self.mcp.lock().unwrap_or_else(PoisonError::into_inner).insert(session.to_owned(), http);
        }
    }

    /// Number of the n-th session created (`sess-{n}` -> `n`), or `0` for an unexpected format.
    fn session_index(session: &str) -> usize {
        session.strip_prefix("sess-").and_then(|n| n.parse().ok()).unwrap_or(0)
    }
}

/// One of the scenario's MCP tool calls, on the session's server (`mcp`: URL and `Authorization`) if any.
async fn run_step(mcp: Option<&(String, String)>, step: &McpStep) -> String {
    match mcp {
        Some((url, auth)) => call_tool(url, auth, &step.tool, &step.args).await,
        None => "no mcp server".to_owned(),
    }
}

/// The `by_contains` turn whose key the prompt `said` holds (the longest key).
fn holding_turn(by_contains: &HashMap<String, Turn>, said: &str) -> Option<Turn> {
    by_contains.iter().filter(|(k, _)| said.contains(k.as_str())).max_by_key(|(k, _)| k.len()).map(|(_, t)| t.clone())
}

/// The `by_prefix` turn the prompt `said` starts with (the longest prefix), `${ARG}` filled in.
fn prefixed_turn(by_prefix: &HashMap<String, Turn>, said: &str) -> Option<Turn> {
    let (prefix, turn) = by_prefix.iter().filter(|(p, _)| said.starts_with(p.as_str())).max_by_key(|(p, _)| p.len())?;
    let arg = said[prefix.len()..].trim();
    let mut turn = turn.clone();
    for step in &mut turn.mcp {
        step.args = with_arg(&step.args, arg);
    }
    Some(turn)
}

/// Every string in `value`, each `${ARG}` replaced by `arg`.
fn with_arg(value: &Value, arg: &str) -> Value {
    match value {
        Value::String(s) => Value::String(s.replace("${ARG}", arg)),
        Value::Array(items) => Value::Array(items.iter().map(|v| with_arg(v, arg)).collect()),
        Value::Object(fields) => Value::Object(fields.iter().map(|(k, v)| (k.clone(), with_arg(v, arg))).collect()),
        other => other.clone(),
    }
}

/// Every string in `value`, each `${NAME}` replaced by that environment variable.
fn expand_env(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::String(expand_str(s)),
        Value::Array(items) => Value::Array(items.iter().map(expand_env).collect()),
        Value::Object(fields) => Value::Object(fields.iter().map(|(k, v)| (k.clone(), expand_env(v))).collect()),
        other => other.clone(),
    }
}

/// `s` with each `${NAME}` replaced by that environment variable; an unset one stays as written.
fn expand_str(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some((before, after)) = rest.split_once("${") {
        out.push_str(before);
        let Some((name, tail)) = after.split_once('}') else {
            out.push_str("${");
            rest = after;
            break;
        };
        if let Ok(value) = std::env::var(name) {
            out.push_str(&value);
        } else {
            out.push_str("${");
            out.push_str(name);
            out.push('}');
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// Calls an MCP tool and returns its result as JSON text, on the shared HTTP client (t-1796).
async fn call_tool(url: &str, auth: &str, tool: &str, args: &Value) -> String {
    let caller = match McpCaller::connect(url, Some(auth.to_owned())).await {
        Ok(c) => c,
        Err(e) => return format!("mcp start failed: {e}"),
    };
    let args = expand_env(args);
    let out = match caller.call_tool(tool, args.as_object().cloned().unwrap_or_default()).await {
        Ok(r) => serde_json::to_string(&r).unwrap_or_default(),
        Err(e) => format!("mcp call failed: {e}"),
    };
    let _ = caller.close().await;
    out
}

fn chunk(session: &SessionId, text: String) -> SessionNotification {
    SessionNotification::new(
        session.clone(),
        SessionUpdate::AgentMessageChunk(ContentChunk::new(ContentBlock::Text(TextContent::new(text)))),
    )
}

async fn play(
    state: &State,
    cx: &ConnectionTo<Client>,
    session: &SessionId,
    turn: Turn,
) -> agent_client_protocol::Result<StopReason> {
    if !turn.plan.is_empty() {
        let entries = turn
            .plan
            .iter()
            .map(|s| {
                let status = match s.status.as_str() {
                    "completed" => PlanEntryStatus::Completed,
                    "in_progress" => PlanEntryStatus::InProgress,
                    _ => PlanEntryStatus::Pending,
                };
                PlanEntry::new(s.content.clone(), PlanEntryPriority::Medium, status)
            })
            .collect();
        cx.send_notification(SessionNotification::new(session.clone(), SessionUpdate::Plan(Plan::new(entries))))?;
    }
    for t in &turn.tool_calls {
        if let Some(text) = &t.before {
            let chunk = ContentChunk::new(ContentBlock::Text(TextContent::new(text.clone())));
            cx.send_notification(SessionNotification::new(session.clone(), SessionUpdate::AgentMessageChunk(chunk)))?;
        }
        let status =
            if t.status.as_deref() == Some("failed") { ToolCallStatus::Failed } else { ToolCallStatus::Completed };
        let call = ToolCall::new(t.id.clone(), t.title.clone())
            .status(status)
            .raw_input(t.input.clone())
            .raw_output(t.output.clone());
        cx.send_notification(SessionNotification::new(session.clone(), SessionUpdate::ToolCall(call)))?;
    }
    if turn.delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(turn.delay_ms)).await;
    }
    let session_key = session.0.to_string();
    let mcp = state.mcp.lock().unwrap_or_else(PoisonError::into_inner).get(&session_key).cloned();
    // In sequence, each result is logged before the next call: a call waiting for the user
    // (a question) does not hold back the earlier results.
    if turn.parallel {
        let calls: Vec<_> = turn
            .mcp
            .iter()
            .map(|step| {
                // `spawn` wants owned values: each task has its own copy.
                let (mcp, step) = (mcp.clone(), step.clone());
                tokio::spawn(async move { run_step(mcp.as_ref(), &step).await })
            })
            .collect();
        for (step, call) in turn.mcp.iter().zip(calls) {
            let out = call.await.unwrap_or_else(|e| format!("mcp call failed: {e}"));
            state.log_result(&session_key, step, &out);
        }
    } else {
        for step in &turn.mcp {
            let out = run_step(mcp.as_ref(), step).await;
            state.log_result(&session_key, step, &out);
        }
    }
    if turn.ask_permission {
        ask_permission(state, cx, session).await?;
    }
    for text in &turn.chunks {
        cx.send_notification(chunk(session, text.clone()))?;
    }
    send_cost(cx, session, turn.cost.as_ref().filter(|c| !c.after_reply))?;
    let stop = if turn.wait_cancel {
        state.notify_for(&session_key).notified().await;
        StopReason::Cancelled
    } else {
        StopReason::EndTurn
    };
    state.fresh_notify(&session_key);
    Ok(stop)
}

impl Turn {
    /// The token usage its prompt reply carries.
    fn reply_usage(&self) -> Option<Usage> {
        self.usage.map(|[total, input, output]| Usage::new(total, input, output))
    }
}

/// Asks the client's permission to read a file for `session`, and logs its outcome.
async fn ask_permission(
    state: &State,
    cx: &ConnectionTo<Client>,
    session: &SessionId,
) -> agent_client_protocol::Result<()> {
    let call = ToolCallUpdate::new("perm-1", ToolCallUpdateFields::new().title("Read secret.txt"));
    let options = vec![
        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
        PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
    ];
    let answer = cx.send_request(RequestPermissionRequest::new(session.clone(), call, options)).block_task().await?;
    state.log("session/request_permission", &serde_json::to_value(&answer.outcome).unwrap_or_default());
    Ok(())
}

/// The session's cumulative `cost`, if any, sent as a `usage_update`.
fn send_cost(
    cx: &ConnectionTo<Client>,
    session: &SessionId,
    c: Option<&FakeCost>,
) -> agent_client_protocol::Result<()> {
    let Some(c) = c else { return Ok(()) };
    let update = UsageUpdate::new(0, 200_000).cost(Cost::new(c.amount, c.currency.clone()));
    cx.send_notification(SessionNotification::new(session.clone(), SessionUpdate::UsageUpdate(update)))
}

/// Answers `session/load`: replays the session, after its reply when `late_replay_ms` is set.
async fn load_session(
    s5: &Arc<State>,
    req: LoadSessionRequest,
    responder: Responder<LoadSessionResponse>,
    cx: ConnectionTo<Client>,
) -> agent_client_protocol::Result<()> {
    let value = serde_json::to_value(&req).unwrap_or_default();
    if !s5.reopen("session/load", &value, &req.session_id, &req.mcp_servers) {
        return responder.respond_with_internal_error("unknown session");
    }
    if s5.script.load_delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(s5.script.load_delay_ms)).await;
    }
    let loaded = LoadSessionResponse::new().config_options(s5.reopen_options(&req.session_id.0));
    let Some(late) = s5.script.late_replay_ms else {
        s5.replay(&cx, &req.session_id)?;
        return responder.respond(loaded);
    };
    responder.respond(loaded)?;
    let (state, session) = (s5.clone(), req.session_id.clone());
    cx.spawn({
        let cx = cx.clone();
        async move {
            tokio::time::sleep(Duration::from_millis(late)).await;
            state.replay(&cx, &session)
        }
    })
}

#[tokio::main]
async fn main() -> agent_client_protocol::Result<()> {
    let state = Arc::new(State::from_args());
    let (s1, s2, s3, s4) = (state.clone(), state.clone(), state.clone(), state.clone());
    let (s5, s6, s7, s8) = (state.clone(), state.clone(), state.clone(), state.clone());
    Agent
        .builder()
        .name("oku-slides-fake-agent")
        .on_receive_request(
            async move |req: InitializeRequest, responder, _cx: ConnectionTo<Client>| {
                responder.respond(s1.initialize(req).await)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: NewSessionRequest, responder, _cx: ConnectionTo<Client>| {
                responder.respond(s2.new_session(&req).await)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: PromptRequest, responder, cx: ConnectionTo<Client>| {
                s3.log("session/prompt", &serde_json::to_value(&req).unwrap_or_default());
                let turn = s3.pick_turn(&req);
                if let Some(message) = &turn.error {
                    send_cost(&cx, &req.session_id, turn.cost.as_ref().filter(|c| !c.after_reply))?;
                    s3.log_turn_end(&req.session_id, "error");
                    return responder.respond_with_internal_error(message);
                }
                if turn.crash && turn.mcp.is_empty() && !turn.wait_cancel {
                    std::process::exit(3);
                }
                let state = s3.clone();
                cx.spawn({
                    let cx = cx.clone();
                    async move {
                        let stop = play(&state, &cx, &req.session_id, turn.clone()).await?;
                        if turn.crash {
                            std::process::exit(3);
                        }
                        state.log_turn_end(&req.session_id, &format!("{stop:?}"));
                        responder.respond(PromptResponse::new(stop).usage(turn.reply_usage()))?;
                        send_cost(&cx, &req.session_id, turn.cost.as_ref().filter(|c| c.after_reply))
                    }
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: LoadSessionRequest, responder, cx: ConnectionTo<Client>| {
                load_session(&s5, req, responder, cx).await
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: ResumeSessionRequest, responder, _cx: ConnectionTo<Client>| {
                let value = serde_json::to_value(&req).unwrap_or_default();
                if !s6.reopen("session/resume", &value, &req.session_id, &req.mcp_servers) {
                    return responder.respond_with_internal_error("unknown session");
                }
                responder.respond(ResumeSessionResponse::new().config_options(s6.reopen_options(&req.session_id.0)))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: CloseSessionRequest, responder, _cx: ConnectionTo<Client>| {
                s8.log("session/close", &serde_json::to_value(&req).unwrap_or_default());
                responder.respond(CloseSessionResponse::new())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: SetSessionConfigOptionRequest, responder, _cx: ConnectionTo<Client>| match s7
                .set_config_option(&req)
            {
                Some(options) => responder.respond(SetSessionConfigOptionResponse::new(options)),
                None => responder.respond_with_internal_error("unknown config value"),
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_notification(
            async move |n: CancelNotification, _cx: ConnectionTo<Client>| {
                s4.log("session/cancel", &serde_json::to_value(&n).unwrap_or_default());
                s4.notify_for(n.session_id.0.as_ref()).notify_one();
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .connect_to(Stdio::new())
        .await
}
