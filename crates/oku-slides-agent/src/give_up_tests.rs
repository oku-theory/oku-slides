use speculoos::prelude::*;

use super::*;

#[test]
fn give_up_first_call_is_true_then_false() {
    let latch = GiveUp::default();
    assert_that!(latch.given_up()).is_false();
    assert_that!(latch.give_up()).is_true();
    assert_that!(latch.give_up()).is_false();
    assert_that!(latch.given_up()).is_true();
}

#[test]
fn give_up_clones_share_state() {
    let latch = GiveUp::default();
    let other = latch.clone();
    assert_that!(other.give_up()).is_true();
    assert_that!(latch.given_up()).is_true();
    assert_that!(latch.give_up()).is_false();
}

#[test]
fn rearm_lets_the_next_give_up_count_again() {
    let latch = GiveUp::default();
    latch.give_up();
    latch.rearm();
    assert_that!(latch.given_up()).is_false();
    assert_that!(latch.give_up()).is_true();
}
