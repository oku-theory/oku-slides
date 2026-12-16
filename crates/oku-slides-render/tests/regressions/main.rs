//! Regression tests: one file per fixed bug.
//! Numbered by issue (`issue_NNNN`), the task id when there is one.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

#[path = "../common/mod.rs"]
mod common;

mod issue_0001_asset_id_escaping_or_injecting;
mod issue_0002_chart_small_frame_or_huge_data;
mod issue_0003_numbered_list_counts_up;
mod issue_0176_cjk_text_without_font;
mod issue_0325_couverture_sans_texte_ancree_en_bas;
mod issue_0544_chart_text_scaled_with_box;
mod issue_0554_police_graphiques_du_theme;
mod issue_0609_tableau_haut_partage_la_hauteur;
mod issue_0645_tableau_occupe_toute_la_largeur;
mod issue_0841_encre_carte_mise_en_avant;
mod issue_0969_hand_written_schema_set_aside_alone;
mod issue_1036_image_box_follows_its_row;
mod issue_1057_trust_follows_content;
mod issue_1293_unknown_theme_color_falls_back;
mod issue_1385_table_row_overflow_takes_slack_first;
mod issue_1414_render_stays_offline;
mod issue_1690_cell_text_is_not_typst;
mod issue_1927_style_weight_reaches_typst_as_integer;
mod issue_1951_slide_tone;
mod issue_1953_chart_group_space_the_font_draws;
mod issue_1970_body_fills_the_slide;
mod issue_1975_structure_widgets;
mod issue_2013_cover_title_holds_descenders;
mod issue_2038_title_count_ranks_and_native_digits;
mod issue_2043_new_widgets_on_painted_slides;
mod issue_2044_key_figures;
mod issue_2045_stack_weights_align;
mod issue_2046_callout;
mod issue_2047_bar;
mod issue_2048_flow;
mod issue_2049_compare;
mod issue_2050_stack_hero;
mod issue_2051_device;
mod issue_2090_stretched_cards_converge;
mod issue_2091_stack_without_clear_body_fill;
mod issue_2129_params_lint_bound_lists;
mod issue_2142_tone_palettes;
mod issue_2152_empty_device_screen;
mod issue_2179_empty_body;
mod issue_2187_essentiel_layout_variants;
mod issue_2188_recolor_failure_shown;
mod issue_2189_visual_data;
mod issue_2190_stat_fills_its_region;
mod issue_2192_empty_body_gaps;
mod issue_2196_theme_fonts_all_known;
