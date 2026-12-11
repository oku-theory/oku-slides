use speculoos::prelude::*;

use super::*;

fn close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1e-5
}

#[test]
fn noise_add_samples_pools_squared_deviations_and_degrees_of_freedom() {
    let mut noise = Noise::default();
    noise.add_samples(&[3.0, 3.2]);
    noise.add_samples(&[2.0, 2.0, 2.3]);
    // 0.02 from the first range, 0.06 from the second; 1 + 2 degrees of freedom.
    assert_that!(close(noise.judge_ss, 0.08)).is_true();
    assert_that!(noise.judge_df).is_equal_to(3);
    assert_that!(noise.samples).is_equal_to(2);
}

#[test]
fn noise_range_var_is_judge_variance_of_a_mean_when_replay_is_steadier() {
    let mut noise = Noise::default();
    noise.add_samples(&[3.0, 3.4]);
    noise.add_samples(&[3.0, 3.4]);
    noise.set_replay_pairs(&[(3.0, 3.0)]);
    // Sample variance 0.08, over 2 samples: 0.04.
    assert_that!(close(noise.range_var(), 0.04)).is_true();
}

#[test]
fn noise_range_var_is_replay_variance_when_larger() {
    let mut noise = Noise::default();
    noise.add_samples(&[3.0, 3.0]);
    noise.set_replay_pairs(&[(3.0, 3.4), (2.0, 2.2)]);
    // (0.16 / 2 + 0.04 / 2) / 2 agents.
    assert_that!(close(noise.range_var(), 0.05)).is_true();
}

#[test]
fn noise_margin_is_z_standard_errors_of_the_difference_of_means() {
    let mut noise = Noise::default();
    noise.add_samples(&[3.0, 3.0]);
    noise.set_replay_pairs(&[(3.0, 3.4)]);
    // var 0.08 · (1 + 1/2) / 2 agents = 0.06; 2 · √0.06.
    let margin = noise.margin(&Margin { z: 2.0, min: 0.0, new_runs: 1, best_runs: 2, agents: 2 });
    assert_that!(close(margin, 2.0 * 0.06_f32.sqrt())).is_true();
}

#[test]
fn noise_margin_is_never_below_the_minimum() {
    let noise = Noise::default();
    let margin = noise.margin(&Margin { z: 1.645, min: 0.1, new_runs: 1, best_runs: 1, agents: 1 });
    assert_that!(close(margin, 0.1)).is_true();
}

#[test]
fn noise_more_runs_behind_the_best_narrow_the_margin() {
    let mut noise = Noise::default();
    noise.set_replay_pairs(&[(3.0, 3.4)]);
    let at = |best_runs| noise.margin(&Margin { z: 1.645, min: 0.0, new_runs: 1, best_runs, agents: 1 });
    assert_that!(at(2)).is_less_than(at(1));
}
