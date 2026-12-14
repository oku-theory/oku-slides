//! Tests de non-régression : un fichier par bogue corrigé.
//! Numérotation `issue_NNNN` : identifiant de tâche Oku quand il existe, locale sinon.
//!
//! `issue_0164` (taille de l'enum `ElementBody`) a disparu avec l'enum : les
//! éléments v2 sont génériques (`{id, kind, params}`).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

#[path = "../common/mod.rs"]
mod common;

mod issue_0001_asset_id_escaping_or_injecting;
mod issue_0223_deep_plain_value_snapshot;
mod issue_0263_undo_reorder_loses_slides;
mod issue_0292_grid_hides_blocks;
mod issue_0527_rich_list_links;
mod issue_0528_list_size_bounds;
mod issue_0591_set_kind_revalide_host;
mod issue_0652_undo_remove_vs_peer_move;
mod issue_0677_bundle_dedups_before_normalizing;
mod issue_0693_unique_ids_keeps_its_names;
mod issue_0694_move_across_slots_keeps_concurrent_edit;
mod issue_0694_undo_remove_vs_peer_move_in_tree;
mod issue_0694_undo_tree_moves_keep_elements;
mod issue_0746_move_between_slides_keeps_concurrent_edit;
mod issue_0746_undo_deck_tree_moves_keep_slides_and_elements;
mod issue_0747_undo_remove_keeps_the_peer_move_and_edit;
mod issue_0776_undo_add_keeps_moved_subtree;
mod issue_0809_deep_tree_chain;
mod issue_0865_inscribed_slot_keys;
mod issue_0866_hidden_depth_refused_on_save;
mod issue_0965_widget_text_too_long;
mod issue_1068_namespace_pinned_under_both_kinds;
mod issue_1104_manifest_errors_are_localized;
mod issue_1381_widget_names_and_values_capped;
mod issue_1690_compaction_of_truncated_data;
mod issue_1773_query_merged_states;
mod issue_1773_rename_captured;
mod issue_1801_tag_frontier_before_op;
mod issue_1806_previous_after_first_edit_tag;
mod issue_1850_lift_column_cap;
mod issue_1856_rich_cell_links;
mod issue_1875_v12_deck_opens;
mod issue_1895_data_lost_second_merge;
mod issue_1954_row_colors_on_bound_chart;
mod issue_1959_stale_row_colors;
mod issue_1972_key_figure_not_number;
mod issue_2007_stored_key_figure_not_number;
mod issue_2060_key_figure_list_cell;
mod issue_2189_chart_annotations;
