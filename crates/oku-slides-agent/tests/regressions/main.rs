//! Tests de non-régression : un fichier par bogue corrigé (`issue_<tâche>`).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

// `regressions` est sa propre cible de test : l'outillage commun est inclus par chemin.
#[path = "../common/mod.rs"]
mod common;

mod issue_0273_test_dirs_never_removed;
mod issue_0611_memory_lost_only_on_refused_resume;
mod issue_0612_late_load_replay_ignored;
mod issue_0811_prompt_queued_before_tab_closed;
mod issue_1000_new_conversation_keeps_turn;
mod issue_1413_agent_config_persists;
mod issue_1413_cwd_outside_deck;
mod issue_1522_spoken_answers_kept;
mod issue_1779_stale_cancel_ignored;
mod issue_1823_prompt_kept_when_the_turn_fails;
mod issue_2066_simple_lane_never_reuses_the_complex_session;
mod issue_2243_cancel_during_the_judge;
mod issue_2245_failed_turn_records_its_cost;
