use std::path::Path;

use speculoos::prelude::*;

use oku_slides_i18n::english;

use super::*;

#[test]
fn escape_quotes_and_angles() {
    assert_that!(escape("<a href=\"x\">'&'</a>").as_str())
        .is_equal_to("&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;");
}

#[test]
fn escape_plain_text_is_unchanged() {
    assert_that!(escape("Slide 2: titre éè").as_str()).is_equal_to("Slide 2: titre éè");
}

#[test]
fn page_wraps_body_with_escaped_title_and_inline_css() {
    let html = page("<b>t</b>", "<p>x</p>", english());
    assert_that!(html.as_str()).contains("<title>&lt;b&gt;t&lt;/b&gt;</title>");
    assert_that!(html.as_str()).contains("<p>x</p>");
    assert_that!(html.as_str()).contains("<style>");
    assert_that!(html.as_str()).does_not_contain("<script");
}

#[test]
fn page_csp_allows_relative_and_file_images_and_blocks_scripts_and_external_urls() {
    let html = page("t", "", english());
    let csp = html
        .split("http-equiv=\"Content-Security-Policy\" content=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("no CSP meta"));
    let directives: Vec<&str> = csp.split(';').map(str::trim).collect();
    assert_that!(directives.contains(&"default-src 'none'")).is_true();
    assert_that!(directives.contains(&"img-src 'self' file:")).is_true();
    assert_that!(directives.contains(&"style-src 'unsafe-inline'")).is_true();
    // No script source, no wildcard, no remote scheme anywhere: scripts and external URLs stay blocked.
    assert_that!(csp).does_not_contain("script-src");
    assert_that!(csp).does_not_contain("*");
    assert_that!(csp).does_not_contain("http");
    assert_that!(csp).does_not_contain("data:");
}

#[test]
fn rel_url_encodes_each_name_and_keeps_slashes() {
    let url = rel_url(Path::new("step-001/slides/01-a b\"<>.png"), false);
    assert_that!(url).is_equal_to(Some("step-001/slides/01-a%20b%22%3C%3E.png".to_owned()));
}

#[test]
fn rel_url_refuses_absolute_dot_and_parent_names_unless_allowed() {
    assert_that!(rel_url(Path::new("/etc/passwd"), false)).is_none();
    assert_that!(rel_url(Path::new("a/../b.png"), false)).is_none();
    assert_that!(rel_url(Path::new(""), false)).is_none();
    assert_that!(rel_url(Path::new("../run/a.png"), true)).is_equal_to(Some("../run/a.png".to_owned()));
    assert_that!(rel_url(Path::new("/abs/a.png"), true)).is_none();
}
