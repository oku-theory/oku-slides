use crate::{HeadingLevel, ListKind, Paragraph, Run};
use speculoos::prelude::*;

use super::*;

fn run(t: &str) -> Run {
    Run::plain(t)
}

fn bold(t: &str) -> Run {
    Run { bold: true, ..Run::plain(t) }
}

fn italic(t: &str) -> Run {
    Run { italic: true, ..Run::plain(t) }
}

#[test]
fn runs_to_markdown_shared_italic_stays_open() {
    let runs = [Run { italic: true, ..bold("X") }, italic("Y")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("***X**Y*".to_owned());
}

#[test]
fn runs_to_markdown_bold_inside_italic_nests() {
    let runs = [italic("a"), Run { bold: true, ..italic("b") }, italic("c")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("*a**b**c*".to_owned());
}

#[test]
fn runs_to_markdown_bold_highlight_glued_to_letters_keeps_both() {
    let runs = [run("上"), Run { highlight: Some(2), ..bold("a") }, run("です")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("上==**a**=={2}です".to_owned());
}

#[test]
fn runs_to_markdown_space_at_bold_edge_moves_outside() {
    let runs = [run("a"), bold(" x "), run("b")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("a **x** b".to_owned());
}

#[test]
fn runs_to_markdown_punctuation_glued_to_letter_moves_outside() {
    let runs = [run("a"), italic("\"x\""), run("b")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("a\"*x*\"b".to_owned());
}

#[test]
fn runs_to_markdown_punctuation_between_emphases_loses_bold() {
    let runs = [bold("-"), italic("a")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("-*a*".to_owned());
}

#[test]
fn runs_to_markdown_space_only_highlight_is_plain() {
    let runs = [run("a"), Run { highlight: Some(2), ..run(" ") }, run("b")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("a b".to_owned());
}

#[test]
fn runs_to_markdown_spaces_in_link_stay_in_brackets() {
    let runs = [Run { link: Some("https://a.b".into()), ..bold(" x ") }];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("[ **x** ](https://a.b)".to_owned());
}

#[test]
fn runs_to_markdown_italic_highlight_between_italics_closes_italic() {
    let runs = [italic("a"), Run { highlight: Some(1), ..italic("b") }, run("c")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("*a*==*b*==c".to_owned());
}

#[test]
fn runs_to_markdown_bom_at_bold_edge_moves_outside() {
    let runs = [bold("x\u{feff}"), run("!")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("**x**\u{feff}!".to_owned());
}

#[test]
fn runs_to_markdown_bom_at_bold_edge_inside_link_moves_outside_the_marks() {
    let runs = [Run { link: Some("https://a.b".into()), ..bold("x\u{feff}") }];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("[**x**\u{feff}](https://a.b)".to_owned());
}

#[test]
fn runs_to_markdown_circled_letter_is_punctuation_like_lezer() {
    // Ⓐ is a letter for Rust but a symbol (\p{S}) for Lezer: `a**Ⓐ**` would stay literal.
    let runs = [run("a"), bold("Ⓐ")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("aⒶ".to_owned());
}

#[test]
fn runs_to_markdown_astral_symbol_is_a_letter_like_lezer() {
    // Lezer reads half a UTF-16 pair next to the delimiter: neither space nor punctuation.
    let runs = [bold("!"), run("😀")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("!😀".to_owned());
}

#[test]
fn runs_to_markdown_next_line_char_is_not_a_space_for_lezer() {
    // U+0085 is Unicode white space but not a JS `\s`.
    let runs = [bold("!"), run("\u{85}")];
    assert_that!(runs_to_markdown(&runs)).is_equal_to("!\u{85}".to_owned());
}

#[test]
fn escape_inline_underscore_between_circled_letters_is_escaped() {
    assert_that!(escape_inline("Ⓐ_Ⓑ")).is_equal_to("Ⓐ\\_Ⓑ".to_owned());
}

/// Deterministic generator (SplitMix64): the corpus depends on no crate.
pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((z ^ (z >> 31)) % n as u64).unwrap()
    }
}

/// Letters, digits, spaces and all the punctuation that matters in markdown,
/// plus the characters Rust and Lezer used to class differently: Ⓐ and 🄰
/// (letters for Rust, symbols), 😀 (outside the basic plane) and U+0085.
pub(super) const ALPHABET: &[char] = &[
    'a',
    'b',
    'é',
    '上',
    '1',
    '2',
    ' ',
    ' ',
    '\t',
    '\u{a0}',
    '\u{feff}',
    '!',
    '"',
    '*',
    '_',
    '=',
    '[',
    ']',
    '{',
    '}',
    '\\',
    '#',
    '-',
    '.',
    '(',
    ')',
    '<',
    '`',
    '~',
    '|',
    'Ⓐ',
    '\u{1F130}',
    '😀',
    '\u{85}',
];

pub(super) fn corpus() -> Vec<Vec<Run>> {
    let mut rng = Rng(180);
    (0..1000)
        .map(|_| {
            (0..=rng.below(6))
                .map(|_| {
                    let t: String = (0..=rng.below(6)).map(|_| ALPHABET[rng.below(ALPHABET.len())]).collect();
                    Run {
                        bold: rng.below(3) == 0,
                        italic: rng.below(3) == 0,
                        link: (rng.below(5) == 0).then(|| ["https://a.b/x", "https://a.b/y"][rng.below(2)].to_owned()),
                        highlight: (rng.below(4) == 0).then(|| 1 + u8::try_from(rng.below(3)).unwrap()),
                        ..Run::plain(t)
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn runs_to_markdown_corpus_matches_fixture() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/markdown-corpus.json");
    let cases: Vec<String> = corpus()
        .iter()
        .map(|runs| serde_json::json!({ "runs": runs, "markdown": runs_to_markdown(runs) }).to_string())
        .collect();
    let json = format!(
        "{{\n  \"_comment\": \"Generated by crates/oku-slides-core/src/rich_markdown/write_tests.rs (UPDATE_CORPUS=1 rewrites it); read back by read_tests.rs and markdown.test.ts.\",\n  \"cases\": [\n    {}\n  ]\n}}\n",
        cases.join(",\n    ")
    );
    if std::env::var_os("UPDATE_CORPUS").is_some() {
        std::fs::write(path, &json).unwrap();
    }
    let expected = std::fs::read_to_string(path).unwrap_or_default();
    asserting("corpus up to date (UPDATE_CORPUS=1 rewrites it)").that(&(json == expected)).is_true();
}

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    markdown: String,
    paragraphs: Vec<Paragraph>,
}

fn fixture() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/markdown.json");
    let json = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("fixture {path} unreadable: {e}"));
    serde_json::from_str(&json).unwrap()
}

fn cases(key: &str) -> Vec<Case> {
    serde_json::from_value(fixture()[key].clone()).unwrap()
}

#[test]
fn paragraphs_to_markdown_fixture_cases_give_their_markdown() {
    for c in cases("cases") {
        asserting(&c.name).that(&paragraphs_to_markdown(&c.paragraphs)).is_equal_to(c.markdown);
    }
}

#[test]
fn paragraphs_to_markdown_lossy_cases_give_their_markdown() {
    for c in cases("lossy") {
        asserting(&c.name).that(&paragraphs_to_markdown(&c.paragraphs)).is_equal_to(c.markdown);
    }
}

#[test]
fn paragraphs_to_markdown_link_with_space_and_parentheses_encodes_them() {
    let run = Run { link: Some("https://w.org/A (b)".into()), ..Run::plain("w") };
    let paras = [Paragraph { runs: vec![run], list: None, heading: None }];
    assert_that!(paragraphs_to_markdown(&paras)).is_equal_to("[w](https://w.org/A%20%28b%29)".to_owned());
}

#[test]
fn paragraphs_to_markdown_adjacent_runs_with_same_format_are_merged() {
    let bold = |t: &str, color: Option<&str>| Run { bold: true, color: color.map(Into::into), ..Run::plain(t) };
    let paras = [Paragraph {
        runs: vec![bold("a", Some("accent")), bold("b", None), Run::plain("")],
        list: None,
        heading: None,
    }];
    assert_that!(paragraphs_to_markdown(&paras)).is_equal_to("**ab**".to_owned());
}

#[test]
fn paragraphs_to_markdown_heading_and_list_writes_the_heading() {
    let p = Paragraph { runs: vec![Run::plain("x")], list: Some(ListKind::Bullet), heading: HeadingLevel::new(2) };
    assert_that!(paragraphs_to_markdown(&[p])).is_equal_to("## x".to_owned());
}

#[rstest::rstest]
#[case("# x", "\\# x")]
#[case("###### x", "\\###### x")]
#[case("####### x", "####### x")]
#[case("#x", "#x")]
fn paragraphs_to_markdown_plain_text_like_a_heading_is_escaped(#[case] t: &str, #[case] expected: &str) {
    assert_that!(paragraphs_to_markdown(&[Paragraph::plain(t)])).is_equal_to(expected.to_owned());
}
