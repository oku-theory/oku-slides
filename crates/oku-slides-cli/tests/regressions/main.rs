//! Tests de non-régression : un fichier par bogue corrigé (`issue_<tâche>`).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

// `regressions` est sa propre cible de test : l'outillage commun est inclus par chemin.
#[path = "../common/mod.rs"]
mod common;

mod issue_0181_serve_obeys_foreign_origins;
mod issue_0193_serve_exposed_requires_a_token;
mod issue_0273_stale_test_dirs;
mod issue_0355_cli_valide_avec_le_pack_du_deck;
mod issue_0419_serve_answers_a_burst_of_keep_alive_connections;
mod issue_1828_knowledge_export_paths;
mod issue_1848_cli_save_warns_a_tag_base_left_out;
mod issue_1853_cli_lifts_inline_lists;
mod issue_1899_deck_edit_pings_every_page;
mod issue_1908_workspace_close_pings_every_page;
mod issue_2014_render_json_deck_loads_packs;
mod issue_2065_replay_adopts_current_packs_by_default;
