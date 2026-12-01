//! Answering the agent's questions during a replay, from the scenario's answer rules.
//!
//! [`Ask::from_surface`] reads a question surface as the session builds it (`ask_choice`, a
//! confirmation, a permission); [`Answerer::decide`] picks the answer, as the action the UI would
//! send. The wire contract (surface shapes) is tested in the CLI crate against the real builders.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use snafu::ensure;

use crate::error::{ChoiceNotOfferedSnafu, RuleKindMismatchSnafu, UnansweredAskSnafu};
use crate::{AnswerRule, ChoiceDefault, Defaults, ReplayError, Toggle};

/// Kind keywords a rule's `match` may be, answering every ask of that kind.
const KEYWORDS: [&str; 4] = ["confirm", "choice", "text", "permission"];

/// What an ask expects as an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskKind {
    /// Yes or no.
    Confirm,
    /// One of the options; the agent's own questions also take a typed reply.
    Choice {
        /// A reply typed as text answers it too.
        allows_text: bool,
    },
    /// A typed reply, no option.
    Text,
    /// An ACP permission.
    Permission,
}

impl AskKind {
    fn keyword(self) -> &'static str {
        match self {
            Self::Confirm => KEYWORDS[0],
            Self::Choice { .. } => KEYWORDS[1],
            Self::Text => KEYWORDS[2],
            Self::Permission => KEYWORDS[3],
        }
    }
}

/// An option of an ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskOption {
    /// The id the UI sends back (a choice's id; a permission's index).
    pub id: String,
    /// The label shown.
    pub label: String,
    /// A permission option's kind (`allow_once`, `allow_always`, `reject_once`, `reject_always`, `other`);
    /// `None` for a choice.
    pub kind: Option<String>,
}

/// A question the agent put to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// A2UI id of the surface.
    pub surface: String,
    /// What it expects.
    pub kind: AskKind,
    /// The question as shown.
    pub question: String,
    /// The options, in the agent's order (a permission's: by index).
    pub options: Vec<AskOption>,
}

impl Ask {
    /// Reads a question surface (the session's `Surface` as JSON).
    ///
    /// `None` for a surface that asks nothing (a report, a render, an answered question). Ids are
    /// `ask-` (the agent's `ask_*`), `confirm-` (a guarded confirmation) or `permission-`; a
    /// question with another id, or a malformed body, is logged and read as `None`, so the step's
    /// timeout reports it.
    #[must_use]
    pub fn from_surface(surface: &Value) -> Option<Self> {
        let id = surface.get("id")?.as_str()?;
        if surface.get("question") != Some(&Value::Bool(true)) {
            return None;
        }
        let components = components(surface);
        let ask = if id.starts_with("permission-") {
            permission_ask(id, &components)
        } else if id.starts_with("ask-") || id.starts_with("confirm-") {
            confirm_or_choice_ask(id, &components)
        } else {
            None
        };
        if ask.is_none() {
            tracing::warn!(surface = id, "question surface not understood, left unanswered");
        }
        ask
    }
}

/// The components of the surface's `updateComponents` messages.
fn components(surface: &Value) -> Vec<&Value> {
    let messages = surface.get("messages").and_then(Value::as_array).into_iter().flatten();
    messages.filter_map(|m| m.get("updateComponents")?.get("components")?.as_array()).flatten().collect()
}

fn component<'a>(components: &[&'a Value], id: &str) -> Option<&'a Value> {
    components.iter().copied().find(|c| c.get("id").and_then(Value::as_str) == Some(id))
}

fn text_of(components: &[&Value], id: &str) -> Option<String> {
    Some(component(components, id)?.get("text")?.as_str()?.to_owned())
}

fn event_name(button: &Value) -> Option<&str> {
    button.get("action")?.get("event")?.get("name")?.as_str()
}

fn confirm_or_choice_ask(id: &str, components: &[&Value]) -> Option<Ask> {
    if let Some(yes) = component(components, "yes") {
        (event_name(yes) == Some("confirm")).then_some(())?;
        let question = text_of(components, "message")?;
        return Some(Ask { surface: id.to_owned(), kind: AskKind::Confirm, question, options: Vec::new() });
    }
    let chips = component(components, "options")?;
    let options = chips
        .get("options")?
        .as_array()?
        .iter()
        .map(|o| {
            Some(AskOption {
                id: o.get("id")?.as_str()?.to_owned(),
                label: o.get("label")?.as_str()?.to_owned(),
                kind: None,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let kind = if options.is_empty() { AskKind::Text } else { AskKind::Choice { allows_text: id.starts_with("ask-") } };
    Some(Ask { surface: id.to_owned(), kind, question: text_of(components, "question")?, options })
}

/// The kinds a permission button's `kind` may carry (`PermissionKind::as_str` in the session).
const PERMISSION_KINDS: [&str; 5] = ["allow_once", "allow_always", "reject_once", "reject_always", "other"];

/// A permission: its buttons are `option-<index>`, each carrying its `index` and `kind` in its
/// action context. A button without a known kind makes the surface unreadable.
fn permission_ask(id: &str, components: &[&Value]) -> Option<Ask> {
    let mut buttons: Vec<(usize, &Value)> = components
        .iter()
        .copied()
        .filter(|c| c.get("id").and_then(Value::as_str).is_some_and(|i| i.starts_with("option-")))
        .map(|c| Some((usize::try_from(button_context(c)?.get("index")?.as_u64()?).ok()?, c)))
        .collect::<Option<Vec<_>>>()?;
    buttons.sort_by_key(|(index, _)| *index);
    // The options are addressed by position: the indices must be exactly 0..n.
    buttons.iter().enumerate().all(|(i, (index, _))| i == *index).then_some(())?;
    let mut options = Vec::with_capacity(buttons.len());
    for (index, button) in buttons {
        (event_name(button) == Some("permission")).then_some(())?;
        let kind = button_context(button)?.get("kind")?.as_str().filter(|k| PERMISSION_KINDS.contains(k))?;
        let label = button.get("label")?.as_str()?.to_owned();
        options.push(AskOption { id: index.to_string(), label, kind: Some(kind.to_owned()) });
    }
    Some(Ask { surface: id.to_owned(), kind: AskKind::Permission, question: text_of(components, "title")?, options })
}

fn button_context(button: &Value) -> Option<&Value> {
    button.get("action")?.get("event")?.get("context")
}

/// The answer given to an ask: the UI action to send, and how it was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    /// A2UI id of the surface answered.
    pub surface: String,
    /// The action name: `choose`, `answer`, `confirm` or `permission`.
    pub action: String,
    /// The action's context.
    pub context: Map<String, Value>,
    /// No rule answered: a default did, and the step is flagged.
    pub flagged: bool,
    /// The index of the rule that answered, if any.
    pub rule: Option<usize>,
    /// The answer in a few words, for reports.
    pub summary: String,
}

/// Decides the answer to each ask of a replay from the scenario's rules and defaults.
#[derive(Debug)]
pub struct Answerer {
    rules: Vec<AnswerRule>,
    used: Vec<bool>,
    defaults: Defaults,
}

impl Answerer {
    /// An answerer over `rules` (a text-matched rule answers once) with `defaults` for the rest.
    #[must_use]
    pub fn new(rules: Vec<AnswerRule>, defaults: Defaults) -> Self {
        let used = vec![false; rules.len()];
        Self { rules, used, defaults }
    }

    /// The answer to `ask`.
    ///
    /// The first unused rule whose `match` is the keyword of the ask's kind, or (folded) a
    /// substring of the question, answers; a keyword rule is reusable, a text-matched one is used
    /// once. Without a rule, the defaults answer and the decision is flagged.
    ///
    /// # Errors
    /// [`crate::ReplayErrorKind::RuleKindMismatch`] when the rule's field does not suit the ask,
    /// [`crate::ReplayErrorKind::ChoiceNotOffered`] when its choice is not among the options,
    /// [`crate::ReplayErrorKind::UnansweredAsk`] when no rule and no default answers.
    pub fn decide(&mut self, ask: &Ask) -> Result<Decision, ReplayError> {
        let folded = oku_slides_i18n::fold(&ask.question);
        let found = self.rules.iter().enumerate().find(|(i, rule)| {
            let keyword = KEYWORDS.contains(&rule.pattern.as_str());
            if keyword {
                rule.pattern == ask.kind.keyword()
            } else {
                !self.used[*i] && folded.contains(&oku_slides_i18n::fold(&rule.pattern))
            }
        });
        let Some((index, rule)) = found else { return self.default_answer(ask) };
        let decision = answer_with(rule, index, ask)?;
        if !KEYWORDS.contains(&rule.pattern.as_str()) {
            self.used[index] = true;
        }
        Ok(decision)
    }

    fn default_answer(&self, ask: &Ask) -> Result<Decision, ReplayError> {
        match ask.kind {
            AskKind::Confirm => {
                let confirmed = self.defaults.confirm == Toggle::Accept;
                Ok(confirm_decision(ask, confirmed, None))
            }
            AskKind::Choice { .. } => {
                ensure!(
                    self.defaults.choice == ChoiceDefault::Flag,
                    UnansweredAskSnafu { question: ask.question.clone() }
                );
                let first = ask.options.first();
                let option = first.ok_or_else(|| unanswered(ask))?;
                Ok(choose_decision(ask, option, None))
            }
            AskKind::Text => Err(unanswered(ask)),
            AskKind::Permission => {
                let wanted = if self.defaults.permission == Toggle::Accept { "allow_once" } else { "reject_once" };
                let index = ask.options.iter().position(|o| o.kind.as_deref() == Some(wanted));
                let index = index.ok_or_else(|| unanswered(ask))?;
                Ok(permission_decision(ask, index, None))
            }
        }
    }
}

fn unanswered(ask: &Ask) -> ReplayError {
    UnansweredAskSnafu { question: ask.question.clone() }.build().into()
}

fn answer_with(rule: &AnswerRule, index: usize, ask: &Ask) -> Result<Decision, ReplayError> {
    let rule_ref = Some(index);
    match ask.kind {
        AskKind::Confirm => {
            let confirmed = rule.confirm.ok_or_else(|| mismatch(rule, ask))?;
            Ok(confirm_decision(ask, confirmed, rule_ref))
        }
        AskKind::Permission => {
            let wanted = rule.choice.as_deref().ok_or_else(|| mismatch(rule, ask))?;
            let position = find_option(ask, wanted)?;
            Ok(permission_decision(ask, position, rule_ref))
        }
        AskKind::Choice { allows_text } => match (&rule.choice, &rule.text) {
            (Some(wanted), _) => {
                let position = find_option(ask, wanted)?;
                Ok(choose_decision(ask, &ask.options[position], rule_ref))
            }
            (None, Some(text)) if allows_text => Ok(text_decision(ask, text, rule_ref)),
            _ => Err(mismatch(rule, ask)),
        },
        AskKind::Text => {
            let text = rule.text.as_deref().ok_or_else(|| mismatch(rule, ask))?;
            Ok(text_decision(ask, text, rule_ref))
        }
    }
}

/// The option whose folded label equals `wanted`, or the one at the 0-based index `wanted`.
fn find_option(ask: &Ask, wanted: &str) -> Result<usize, ReplayError> {
    let folded = oku_slides_i18n::fold(wanted.trim());
    let by_label = ask.options.iter().position(|o| oku_slides_i18n::fold(&o.label) == folded);
    let by_index = wanted.trim().parse::<usize>().ok().filter(|i| *i < ask.options.len());
    by_label.or(by_index).ok_or_else(|| {
        ChoiceNotOfferedSnafu {
            question: ask.question.clone(),
            labels: ask.options.iter().map(|o| o.label.clone()).collect::<Vec<_>>(),
        }
        .build()
        .into()
    })
}

/// The rule gives a field the ask cannot take (the first field the rule sets, `none` if empty).
fn mismatch(rule: &AnswerRule, ask: &Ask) -> ReplayError {
    let field = if rule.confirm.is_some() {
        "confirm"
    } else if rule.choice.is_some() {
        "choice"
    } else if rule.text.is_some() {
        "text"
    } else {
        "none"
    };
    RuleKindMismatchSnafu { question: ask.question.clone(), rule: rule.pattern.clone(), field, ask: ask.kind.keyword() }
        .build()
        .into()
}

fn decision(ask: &Ask, action: &str, key: &str, value: Value, rule: Option<usize>, summary: String) -> Decision {
    let context = Map::from_iter([(key.to_owned(), value)]);
    Decision {
        surface: ask.surface.clone(),
        action: action.to_owned(),
        context,
        flagged: rule.is_none(),
        rule,
        summary,
    }
}

fn confirm_decision(ask: &Ask, confirmed: bool, rule: Option<usize>) -> Decision {
    decision(ask, "confirm", "confirmed", json!(confirmed), rule, format!("confirm: {confirmed}"))
}

fn choose_decision(ask: &Ask, option: &AskOption, rule: Option<usize>) -> Decision {
    decision(ask, "choose", "choice", json!(option.id), rule, format!("choice: {}", option.label))
}

fn text_decision(ask: &Ask, text: &str, rule: Option<usize>) -> Decision {
    decision(ask, "answer", "text", json!(text), rule, format!("text: {text}"))
}

fn permission_decision(ask: &Ask, position: usize, rule: Option<usize>) -> Decision {
    let label = &ask.options[position].label;
    decision(ask, "permission", "index", json!(position), rule, format!("permission: {label}"))
}

#[cfg(test)]
#[path = "ask_tests.rs"]
mod ask_tests;
