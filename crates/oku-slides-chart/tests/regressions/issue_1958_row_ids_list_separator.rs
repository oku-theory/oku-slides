//! The row ids listed by a refused `rowColors` key were joined with a hard-coded ", " and ", …",
//! even in Japanese and Chinese; `chart-row-ids-next` and `chart-row-ids-more` now say them.

use oku_slides_chart::{ChartErrorKind, check_row_ids, parse_option};
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

#[rstest]
#[case::few("ja", 3, "t1、t2、t3")]
#[case::truncated("ja", 22, "t19、t20ほか2件")]
#[case::truncated_zh("zh-Hans", 21, "t19、t20，另有1个")]
#[case::exactly_twenty_zh(
    "zh-Hans",
    20,
    "行 ID：t1、t2、t3、t4、t5、t6、t7、t8、t9、t10、t11、t12、t13、t14、t15、t16、t17、t18、t19、t20"
)]
fn row_ids_follow_the_locale_list_style(#[case] locale: &str, #[case] rows: usize, #[case] tail: &str) {
    let option = parse_option(&json!({ "data": "d", "series": [{ "type": "bar", "rowColors": { "x": "#abc" } }] }))
        .unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<String> = (1..=rows).map(|i| format!("t{i}")).collect();
    let err = check_row_ids(&option, &ids).err().unwrap_or_else(|| panic!("x names no row"));
    assert_that!(err.kind()).is_equal_to(ChartErrorKind::Inconsistent);
    let message = err.localize(&Localizer::new(Some(locale)));
    assert_that!(message.as_str()).ends_with(tail);
}
