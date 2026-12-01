use std::path::{Path, PathBuf};

use speculoos::prelude::*;

use super::relative;

#[test]
fn relative_goes_up_then_down() {
    assert_that!(relative(Path::new("/r/runs"), Path::new("/r/runs/t1/fake"))).is_equal_to(PathBuf::from("t1/fake"));
    assert_that!(relative(Path::new("/r/runs/a"), Path::new("/r/runs/b/fake"))).is_equal_to(PathBuf::from("../b/fake"));
    assert_that!(relative(Path::new("/x/y"), Path::new("/z/w"))).is_equal_to(PathBuf::from("../../z/w"));
    assert_that!(relative(Path::new("/r"), Path::new("/r"))).is_equal_to(PathBuf::new());
}
