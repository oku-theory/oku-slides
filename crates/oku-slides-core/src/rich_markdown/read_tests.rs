use oku_slides_i18n::{Localize, Localizer, english};
use proptest::prelude::*;
use speculoos::prelude::*;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

use super::*;
use crate::rich_markdown::paragraphs_to_markdown;
use crate::{HeadingLevel, ListKind, OpError, OpErrorKind, RICH_BYTES_MAX, Run, encode_link_url};

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    markdown: String,
    paragraphs: Vec<Paragraph>,
    #[serde(default)]
    reread: Option<Vec<Paragraph>>,
}

fn fixture(file: &str) -> serde_json::Value {
    let path = format!("{}/../../fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("fixture {path} unreadable: {e}"));
    serde_json::from_str(&json).unwrap()
}

fn cases(key: &str) -> Vec<Case> {
    serde_json::from_value(fixture("markdown.json")[key].clone()).unwrap()
}

fn read(text: &str) -> Vec<Paragraph> {
    markdown_to_paragraphs(text).unwrap_or_else(|e| panic!("{text:?} refused: {e}"))
}

fn runs(text: &str) -> Vec<Run> {
    read(text).into_iter().flat_map(|p| p.runs).collect()
}

/// Text of each paragraph, its runs joined.
fn texts(paras: &[Paragraph]) -> Vec<String> {
    paras.iter().map(|p| p.runs.iter().map(|r| r.t.as_str()).collect()).collect()
}

/// Each character with its format, counted only on letters and digits (as `formatOfLetters` in TS).
fn format_of_letters(runs: &[Run]) -> Vec<(char, String)> {
    runs.iter()
        .flat_map(|r| {
            let format = format!(
                "{}{}{}|{}",
                r.bold,
                r.italic,
                r.link.as_deref().unwrap_or(""),
                r.highlight.map_or(String::new(), |h| h.to_string())
            );
            r.t.chars().map(move |c| {
                let letter =
                    matches!(c.general_category_group(), GeneralCategoryGroup::Letter | GeneralCategoryGroup::Number);
                (c, if letter { format.clone() } else { String::new() })
            })
        })
        .collect()
}

#[test]
fn markdown_corpus_matches_core_reader() {
    for c in cases("cases") {
        asserting(&c.name).that(&read(&c.markdown)).is_equal_to(c.paragraphs);
    }
    for c in cases("lossy") {
        let reread = c.reread.unwrap_or_else(|| panic!("lossy case {} has no reread", c.name));
        asserting(&c.name).that(&read(&c.markdown)).is_equal_to(reread);
    }
}

#[test]
fn markdown_corpus_runs_read_back_with_their_letters_formatted() {
    let corpus: Vec<serde_json::Value> =
        serde_json::from_value(fixture("markdown-corpus.json")["cases"].clone()).unwrap();
    for (i, c) in corpus.into_iter().enumerate() {
        let written: Vec<Run> = serde_json::from_value(c["runs"].clone()).unwrap();
        let markdown = c["markdown"].as_str().unwrap();
        let read = markdown_to_runs(markdown).unwrap_or_else(|e| panic!("case {i} refused: {e}"));
        asserting(&format!("case {i}: {markdown}"))
            .that(&format_of_letters(&read))
            .is_equal_to(format_of_letters(&written));
    }
}

#[test]
fn markdown_corpus_has_required_cases() {
    let names: Vec<String> = cases("cases").into_iter().chain(cases("lossy")).map(|c| c.name).collect();
    for name in ["emphasis_flanking_punctuation", "highlight_in_link_text", "link_leading_lt", "link_backslash"] {
        assert_that!(names).contains(name.to_owned());
    }
}

/// Characters that matter to the editing markdown, plus those Rust and Lezer class apart.
const CHARS: &[char] = &[
    'a',
    'b',
    'é',
    '上',
    '1',
    ' ',
    '\t',
    '\u{a0}',
    '\u{feff}',
    '\u{85}',
    '!',
    '"',
    '*',
    '_',
    '=',
    '[',
    ']',
    '(',
    ')',
    '{',
    '}',
    '\\',
    '#',
    '-',
    '.',
    '<',
    '>',
    '&',
    '`',
    '~',
    '|',
    'Ⓐ',
    '😀',
    '\u{1F130}',
    '2',
];

fn any_run() -> impl Strategy<Value = Run> {
    let text = proptest::collection::vec(proptest::sample::select(CHARS), 1..6).prop_map(String::from_iter);
    let link = proptest::option::weighted(0.2, proptest::sample::select(&["https://a.b/x", "x(y) z\\", "<a"][..]));
    let highlight = proptest::option::weighted(0.25, any::<u8>());
    (text, any::<bool>(), any::<bool>(), link, highlight).prop_map(|(t, bold, italic, link, highlight)| Run {
        bold,
        italic,
        link: link.map(str::to_owned),
        highlight,
        ..Run::plain(t)
    })
}

fn any_paragraph() -> impl Strategy<Value = Paragraph> {
    let list = proptest::option::of(prop_oneof![Just(ListKind::Bullet), Just(ListKind::Number)]);
    let heading = proptest::option::weighted(0.2, (1u8..=6).prop_map(|h| HeadingLevel::new(h).unwrap()));
    (proptest::collection::vec(any_run(), 1..6), list, heading).prop_map(|(runs, list, heading)| Paragraph {
        runs,
        list: if heading.is_some() { None } else { list },
        heading,
    })
}

proptest! {
    #[test]
    fn rewrite_then_parse_keeps_text(paras in proptest::collection::vec(any_paragraph(), 1..4)) {
        let read = markdown_to_paragraphs(&paragraphs_to_markdown(&paras)).unwrap();
        prop_assert_eq!(texts(&read), texts(&paras));
        for (back, written) in read.iter().zip(&paras) {
            prop_assert_eq!(back.heading, written.heading);
            prop_assert_eq!(back.list, written.list);
            // A link reads back as written: encoded (t-630).
            let encoded: Vec<Run> = written
                .runs
                .iter()
                .map(|r| Run { link: r.link.as_deref().map(encode_link_url), ..r.clone() })
                .collect();
            prop_assert_eq!(format_of_letters(&back.runs), format_of_letters(&encoded));
        }
    }

    #[test]
    fn rewrite_of_reread_is_a_fixed_point(paras in proptest::collection::vec(any_paragraph(), 1..4)) {
        let markdown = paragraphs_to_markdown(&paras);
        let reread = markdown_to_paragraphs(&markdown).unwrap();
        prop_assert_eq!(paragraphs_to_markdown(&reread), markdown);
    }
}

#[rstest::rstest]
#[case::html("a <b>x</b> &amp; <!-- c -->")]
#[case::autolink("<https://a.b>")]
#[case::code_span("`x` and ``y``")]
#[case::fenced_code("```rust")]
#[case::table("| a | b |")]
#[case::quote("> not a quote")]
#[case::nested_list("  - nested")]
#[case::plus_list("+ item")]
#[case::rule("---")]
#[case::indented("    code")]
#[case::reference("[a]: https://a.b")]
#[case::strike("~~x~~")]
fn unsupported_syntax_is_kept_as_text(#[case] line: &str) {
    assert_that!(read(line)).is_equal_to(vec![Paragraph::plain(line)]);
}

#[test]
fn unsupported_image_keeps_its_bang_and_link_like_lezer() {
    let link = Run { link: Some("https://a.b/i.png".into()), ..Run::plain("a") };
    assert_that!(runs("![a](https://a.b/i.png)")).is_equal_to(vec![Run::plain("!"), link]);
}

#[rstest::rstest]
#[case::title("[a](https://a.b \"t\")")]
#[case::angle("[a](<https://a.b>)")]
#[case::empty("[a]()")]
#[case::shortcut("[a]")]
fn link_the_writer_never_writes_is_kept_as_text(#[case] line: &str) {
    assert_that!(read(line)).is_equal_to(vec![Paragraph::plain(line)]);
}

#[test]
fn emphasis_rule_of_three_counts_what_is_left_like_lezer() {
    // CommonMark counts the whole `***` (3 + 1): Lezer what is left of it (2 + 1).
    let bold = |t: &str, italic: bool| Run { bold: true, italic, ..Run::plain(t) };
    assert_that!(runs("***a*!*!***")).is_equal_to(vec![bold("a", true), bold("!", false), bold("!", true)]);
}

#[test]
fn interleaved_delimiters_pair_like_lezer() {
    // The first closer wins; a `*` left inside its highlight is text.
    let highlight = Run { highlight: Some(1), ..Run::plain("a *b") };
    assert_that!(runs("==a *b== c*")).is_equal_to(vec![highlight, Run::plain(" c*")]);
}

#[test]
fn brackets_without_address_hold_their_emphasis_like_lezer() {
    // `[a*]` is a link for Lezer: its `*` cannot close the one before it.
    assert_that!(runs("*[a*]")).is_equal_to(vec![Run::plain("*[a*]")]);
}

#[test]
fn link_edge_spaces_read_back_and_rewrite_the_same() {
    let link = Some("https://a.b".to_owned());
    let written = vec![Paragraph {
        runs: vec![Run { bold: true, link: link.clone(), ..Run::plain(" a ") }],
        list: None,
        heading: None,
    }];
    let markdown = paragraphs_to_markdown(&written);
    assert_that!(markdown).is_equal_to("[ **a** ](https://a.b)".to_owned());
    let reread = read(&markdown);
    let space = Run { link: link.clone(), ..Run::plain(" ") };
    let bold = Run { bold: true, link, ..Run::plain("a") };
    assert_that!(reread[0].runs).is_equal_to(vec![space.clone(), bold, space]);
    assert_that!(paragraphs_to_markdown(&reread)).is_equal_to(markdown);
}

#[rstest::rstest]
#[case::space_in_parens("[a](x(y))")]
#[case::backslash("[a](x\\_y)")]
fn link_address_not_written_as_is_is_refused(#[case] line: &str) {
    assert_that!(markdown_to_paragraphs(line)).is_equal_to(Err(RichFault::Link));
}

#[test]
fn rich_over_bytes_is_refused_before_parse() {
    // A bad highlight first: the size is checked before anything is read.
    let text = format!("==a=={{999}}{}", "x".repeat(RICH_BYTES_MAX));
    assert_that!(markdown_to_paragraphs(&text)).is_equal_to(Err(RichFault::Size));
    assert_that!(markdown_to_paragraphs(&"x".repeat(RICH_BYTES_MAX))).is_ok();
}

#[test]
fn deep_nesting_does_not_overflow() {
    let deep = || {
        assert_that!(markdown_to_paragraphs(&">".repeat(100_000))).is_equal_to(Err(RichFault::Size));
        let half = RICH_BYTES_MAX / 2 - 1;
        for text in [
            ">".repeat(RICH_BYTES_MAX),
            "[".repeat(RICH_BYTES_MAX),
            format!("{}a{}", "*".repeat(half), "*".repeat(half)),
            "==a ".repeat(RICH_BYTES_MAX / 4),
        ] {
            let read = markdown_to_paragraphs(&text).unwrap();
            assert_that!(read.len()).is_equal_to(1);
        }
        let nested = format!("{}a{}", "*a ".repeat(2000), " a*".repeat(2000));
        assert_that!(texts(&read(&nested))).is_equal_to(vec![nested.replace('*', "")]);
    };
    std::thread::Builder::new().stack_size(256 * 1024).spawn(deep).unwrap().join().unwrap();
}

#[rstest::rstest]
#[case("==a=={256}")]
#[case("==a=={999}")]
fn highlight_index_over_255_is_refused(#[case] text: &str) {
    assert_that!(markdown_to_paragraphs(text)).is_equal_to(Err(RichFault::Highlight));
}

#[rstest::rstest]
#[case("==a=={0001}")]
#[case("==a=={99999999999999999999999}")]
fn highlight_index_huge_digits_is_refused(#[case] text: &str) {
    assert_that!(markdown_to_paragraphs(text)).is_equal_to(Err(RichFault::Highlight));
}

#[rstest::rstest]
#[case("==a=={0}", 0)]
#[case("==a=={255}", 255)]
#[case::leading_zero("==a=={01}", 1)]
#[case("==a==", 1)]
fn highlight_index_in_range_is_read(#[case] text: &str, #[case] color: u8) {
    assert_that!(runs(text)).is_equal_to(vec![Run { highlight: Some(color), ..Run::plain("a") }]);
}

#[test]
fn braces_not_after_a_highlight_stay_as_text() {
    assert_that!(runs("a {999} ==b=={x}")).is_equal_to(vec![
        Run::plain("a {999} "),
        Run { highlight: Some(1), ..Run::plain("b") },
        Run::plain("{x}"),
    ]);
}

#[test]
fn rich_markdown_refusal_is_localized() {
    let err: OpError = RichFault::Highlight.into();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::RichMarkdown(RichFault::Highlight));
    assert_that!(err.localize(english()))
        .is_equal_to("Invalid rich text: a highlight color is a number from 0 to 255".to_owned());
    assert_that!(err.localize(&Localizer::new(Some("fr"))))
        .is_equal_to("Texte riche invalide : la couleur d’une pastille est un nombre de 0 à 255".to_owned());
    for fault in [RichFault::Link, RichFault::Size] {
        let fr = OpError::from(fault).localize(&Localizer::new(Some("fr")));
        assert_that!(fr.as_str()).starts_with("Texte riche invalide : ");
        assert_that!(fr.as_str()).does_not_contain("rich-markdown-invalid");
    }
}
