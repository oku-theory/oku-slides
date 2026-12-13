//! `title_count`: a title announcing a count ("Five problems") its body does not show.
//!
//! Number words, measures and labels are the deck language's own Fluent forms
//! (`lint-count-*`, [`own_forms`]); digits are read in any language.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use oku_slides_core::params::{ParamValue, Params};
use oku_slides_core::{Deck, Slide};
use oku_slides_i18n::{own_forms, shipped};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::{Finding, FindingKind, LintThresholds};

/// Element kinds whose count lives in their data: a slide holding one is not checked.
const DATA_KINDS: [&str; 2] = ["base/chart", "base/table"];

/// Signs that make a number next to them an amount or a rate.
const AMOUNT_SIGNS: &[char] =
    &['%', '‰', '％', '$', '€', '£', '¥', '₹', '₽', '₩', '₺', '₫', '฿', '¢', '₴', '₦', '₱', '₪', '＄', '￥', '￡'];

/// Characters joining two digit runs into one number, range or date.
const JOINERS: &[char] = &['.', ',', '/', ':', '-', '–', '—', '\'', '’'];

/// One locale's forms, parsed once.
struct Words {
    /// The forms of each number.
    numbers: Vec<(u32, Vec<String>)>,
    /// Number stems of forms written without spaces (`二` of `二大`): such a form right after
    /// one is part of a larger number (`二十个`).
    stems: Vec<String>,
    /// Words making a number next to them a measure, unit, currency or date.
    measures: Vec<String>,
    /// Words making a number right after them a label ("step 2").
    labels: Vec<String>,
    /// Words making a number right after them a ranking ("top 5"), not a count.
    ranks: Vec<String>,
    /// Counters of forms written without spaces (`つ` of `五つ`), which a digit may carry (`5つ`).
    counters: Vec<String>,
}

static WORDS: LazyLock<Mutex<HashMap<&'static str, Arc<Words>>>> = LazyLock::new(Mutex::default);

fn words(code: &'static str) -> Arc<Words> {
    let mut cache = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(cache.entry(code).or_insert_with(|| Arc::new(Words::of(code))))
}

impl Words {
    fn of(code: &str) -> Self {
        let numbers: Vec<(u32, Vec<String>)> =
            (2..=10).map(|n| (n, own_forms(code, &format!("lint-count-{n}")))).collect();
        let split: Vec<(String, String)> = numbers
            .iter()
            .flat_map(|(n, forms)| forms.iter().map(move |f| (*n, f)))
            .filter(|(_, f)| f.chars().next().is_some_and(unspaced))
            .map(|(n, f)| {
                let stem = stem(f, numbers.iter().filter(|(m, _)| *m != n).flat_map(|(_, fs)| fs));
                let counter = f[stem.len()..].to_owned();
                (stem, counter)
            })
            .filter(|(stem, _)| !stem.is_empty())
            .collect();
        let stems = split.iter().map(|(stem, _)| stem.clone()).collect();
        let counters: BTreeSet<String> = split.into_iter().map(|(_, c)| c).filter(|c| !c.is_empty()).collect();
        Self {
            numbers,
            stems,
            ranks: own_forms(code, "lint-count-ranks"),
            counters: counters.into_iter().collect(),
            measures: own_forms(code, "lint-count-measures"),
            labels: own_forms(code, "lint-count-labels"),
        }
    }
}

/// `form` less the longest suffix it shares with one of `others` (its counter).
fn stem<'a>(form: &str, others: impl Iterator<Item = &'a String>) -> String {
    let shared =
        others.map(|o| form.chars().rev().zip(o.chars().rev()).take_while(|(a, b)| a == b).count()).max().unwrap_or(0);
    let keep = form.chars().count() - shared;
    form.chars().take(keep).collect()
}

/// One finding per count the title of a slide announces that no group of its body has, in
/// the deck's language (else `lang`); none when neither is shipped.
pub(super) fn check(deck: &Deck, lang: Option<&str>, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    let Some(tag) = deck.params.lang.as_deref().or(lang) else {
        tracing::debug!("title count lint skipped: no language");
        return;
    };
    let Some(code) = shipped(tag) else {
        tracing::debug!(tag, "title count lint skipped: language not shipped");
        return;
    };
    let words = words(code);
    for slide in &deck.slides {
        check_slide(slide, &words, thresholds, out);
    }
}

fn check_slide(slide: &Slide, words: &Words, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    let Some(title) = slide.params.get("title").and_then(plain) else { return };
    let title: String =
        title.chars().take(thresholds.max_title_chars).collect::<String>().to_lowercase().nfc().collect();
    let said = counts(&title, words, thresholds);
    if said.is_empty() {
        return;
    }
    let mut groups = Groups::default();
    groups.params(&slide.params);
    if groups.data || groups.sizes.is_empty() {
        return;
    }
    let shown = groups.sizes.iter().max().copied().unwrap_or(0);
    let shown = u32::try_from(shown).unwrap_or(u32::MAX);
    for said in said {
        if !usize::try_from(said).is_ok_and(|n| groups.sizes.contains(&n)) {
            out.push(Finding { slide: slide.id.clone(), element: None, kind: FindingKind::TitleCount { said, shown } });
        }
    }
}

/// The text of a plain or rich title.
fn plain(value: &ParamValue) -> Option<String> {
    match value {
        ParamValue::Text(s) => Some(s.clone()),
        ParamValue::Rich(paragraphs) => Some(
            paragraphs
                .iter()
                .map(|p| p.runs.iter().map(|r| r.t.as_str()).collect::<String>())
                .collect::<Vec<_>>()
                .join(" "),
        ),
        _ => None,
    }
}

/// The group sizes a slide's body shows, and whether it holds data.
#[derive(Default)]
struct Groups {
    sizes: BTreeSet<usize>,
    data: bool,
}

impl Groups {
    /// Its values' groups, and its slots holding something as one group (three columns).
    fn params(&mut self, params: &Params) {
        let mut filled = 0;
        for (_, value) in params.iter() {
            filled += usize::from(matches!(value, ParamValue::Slot(elements) if !elements.is_empty()));
            self.value(value);
        }
        self.add([filled]);
    }

    fn value(&mut self, value: &ParamValue) {
        match value {
            ParamValue::Slot(elements) => {
                let mut kinds: HashMap<&str, usize> = HashMap::new();
                for e in elements {
                    self.data |= DATA_KINDS.contains(&e.kind.as_str());
                    *kinds.entry(e.kind.as_str()).or_default() += 1;
                    self.params(&e.params);
                }
                self.add(kinds.into_values());
            }
            ParamValue::List(items) => {
                self.add([items.len()]);
                for item in items {
                    self.params(&item.values);
                }
            }
            ParamValue::Rich(paragraphs) => {
                let runs = paragraphs.chunk_by(|a, b| is_item(a) == is_item(b));
                self.add(runs.filter(|run| run.first().is_some_and(is_item)).map(<[_]>::len));
            }
            ParamValue::Text(_) | ParamValue::Value(_) => {}
        }
    }

    fn add(&mut self, sizes: impl IntoIterator<Item = usize>) {
        self.sizes.extend(sizes.into_iter().filter(|n| *n >= 2));
    }
}

fn is_item(p: &oku_slides_core::Paragraph) -> bool {
    p.list.is_some() && p.heading.is_none()
}

/// The counts `title` (lowercased) announces, each once; none if one of them is labelled.
fn counts(title: &str, words: &Words, thresholds: &LintThresholds) -> BTreeSet<u32> {
    let range = thresholds.min_title_count..=thresholds.max_title_count;
    let mut found = BTreeSet::new();
    for (start, end, value) in candidates(title, words) {
        let (before, after) = (&title[..start], &title[end..]);
        if ends_with_word(before.trim_end(), &words.labels) {
            return BTreeSet::new();
        }
        if ends_with_word(before.trim_end(), &words.ranks) {
            continue;
        }
        let measured =
            starts_with_word(after.trim_start(), &words.measures) || ends_with_word(before.trim_end(), &words.measures);
        if !measured && range.contains(&value) {
            found.insert(value);
        }
    }
    found
}

/// Number words and standalone digit runs of `title`: byte range and value.
fn candidates(title: &str, words: &Words) -> Vec<(usize, usize, u32)> {
    let mut out = Vec::new();
    for (n, forms) in &words.numbers {
        for form in forms {
            for (start, _) in title.match_indices(form.as_str()) {
                let end = start + form.len();
                if word_at(title, start, end, words) {
                    out.push((start, end, *n));
                }
            }
        }
    }
    let mut chars = title.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        let Some(first) = digit(c) else { continue };
        let mut value = u64::from(first);
        let mut end = start + c.len_utf8();
        while let Some(d) = chars.peek().and_then(|(_, c)| digit(*c)) {
            value = value.saturating_mul(10).saturating_add(u64::from(d));
            end = chars.next().map_or(end, |(i, c)| i + c.len_utf8());
        }
        let value = u32::try_from(value).unwrap_or(u32::MAX);
        let after = &title[end..];
        if let Some(counter) = words.counters.iter().find(|c| after.starts_with(c.as_str())) {
            // "5つ": the counter makes the digits a count. What follows is another word of an
            // unspaced script ("5つの", "5个问题"; a compound is a `measures` word), but never a
            // letter, joined digits, an ordinal or an amount glued to it ("5个A", "5个3.5").
            let rest = &after[counter.len()..];
            let continues = match rest.chars().next() {
                Some(c) if unspaced(c) => true,
                Some(c) if digit(c).is_some() => false,
                _ => standalone("", rest),
            };
            // A word of an unspaced script right before the digits is no glue ("課題は5つ"), a
            // letter of another script is ("A5つ").
            if continues && standalone(title[..start].trim_end_matches(unspaced), "") {
                out.push((start, end + counter.len(), value));
            }
        } else if standalone(&title[..start], after) {
            out.push((start, end, value));
        }
    }
    out
}

/// Whether the form at `start..end` stands as a word.
fn word_at(title: &str, start: usize, end: usize, words: &Words) -> bool {
    let (before, after) = (&title[..start], &title[end..]);
    let form = &title[start..end];
    let left = if form.chars().next().is_some_and(unspaced) {
        before.chars().next_back().is_none_or(|c| digit(c).is_none())
            && !words.stems.iter().any(|s| before.ends_with(s.as_str()))
    } else {
        !before.chars().next_back().is_some_and(word_char)
    };
    let right = form.chars().next_back().is_some_and(unspaced) || !after.chars().next().is_some_and(word_char);
    left && right
}

/// Whether a digit run between `before` and `after` is a number of its own: not glued to a
/// letter or a hyphen, joined to another digit run, an ordinal (`3.`), an amount or a rate.
fn standalone(before: &str, after: &str) -> bool {
    let glued = |c: Option<char>| c.is_some_and(|c| word_char(c) && digit(c).is_none());
    let joined = |next: Option<char>, then: Option<char>| {
        next.is_some_and(|c| JOINERS.contains(&c) || c == ' ') && then.and_then(digit).is_some()
    };
    let mut back = before.chars().rev();
    let mut ahead = after.chars();
    let (b1, b2) = (back.next(), back.next());
    let (a1, a2) = (ahead.next(), ahead.next());
    let amount = before.trim_end().ends_with(AMOUNT_SIGNS) || after.trim_start().starts_with(AMOUNT_SIGNS);
    !(glued(b1) || glued(a1) || joined(b1, b2) || joined(a1, a2) || (a1 == Some('.') && a2.is_some()) || amount)
}

/// Whether `s` starts with one of `words`, ending on a word edge.
fn starts_with_word(s: &str, words: &[String]) -> bool {
    words.iter().any(|w| {
        s.strip_prefix(w.as_str()).is_some_and(|rest| {
            let last = w.chars().next_back();
            !last.is_some_and(|c| word_char(c) && !unspaced(c)) || !rest.chars().next().is_some_and(word_char)
        })
    })
}

/// Whether `s` ends with one of `words`, starting on a word edge.
fn ends_with_word(s: &str, words: &[String]) -> bool {
    words.iter().any(|w| {
        s.strip_suffix(w.as_str()).is_some_and(|rest| {
            let first = w.chars().next();
            !first.is_some_and(|c| word_char(c) && !unspaced(c)) || !rest.chars().next_back().is_some_and(word_char)
        })
    })
}

/// A character inside a word: letters, digits, marks, hyphens and apostrophes.
fn word_char(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c) || matches!(c, '-' | '‐' | '\'' | '’')
}

/// A character of a script written without spaces between words: Han, kana, Thai.
fn unspaced(c: char) -> bool {
    matches!(c as u32,
        0x0E00..=0x0E7F | 0x3040..=0x30FF | 0x31F0..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF
        | 0xF900..=0xFAFF | 0xFF66..=0xFF9F | 0x20000..=0x2FA1F)
}

/// The first code point (the zero) of each Unicode decimal digit block: ASCII, Arabic-Indic,
/// Devanagari, Bengali, Thai, fullwidth and the other native digit sets.
const ZEROS: &[u32] = &[
    0x30, 0x660, 0x6F0, 0x7C0, 0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66, 0xDE6, 0xE50, 0xED0,
    0xF20, 0x1040, 0x1090, 0x17E0, 0x1810, 0xFF10,
];

/// The value of a decimal digit of any script.
fn digit(c: char) -> Option<u32> {
    ZEROS.iter().find(|zero| (**zero..**zero + 10).contains(&(c as u32))).map(|zero| c as u32 - zero)
}

#[cfg(test)]
#[path = "title_count_tests.rs"]
mod title_count_tests;
