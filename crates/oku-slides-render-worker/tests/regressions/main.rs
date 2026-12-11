//! Regression tests: one file per fixed bug.
//! Numbered `issue_NNNN` after the Oku task.

mod issue_1471_parent_gone;
// `cfg(test)`: its helpers fall under the test rules (`unwrap` allowed).
#[cfg(test)]
mod issue_1690_one_cell_edit_after_render;
// `cfg(test)`: its helpers fall under the test rules (`unwrap` allowed).
#[cfg(test)]
mod issue_2092_worker_memory_across_renders;
// Unix: the test pauses the worker with `SIGSTOP`.
#[cfg(all(test, unix))]
mod issue_2122_starved_render;
