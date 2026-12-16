// Copyright (c) The datatest-stable Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

// This harness exists so that integration.rs can check that a failing test
// makes the binary exit with a nonzero code. The binary is marked `test =
// false` in Cargo.toml, so it only runs when selected explicitly with `--test
// always_fails`.

use camino::Utf8Path;
use datatest_stable::Result;

fn always_fails(path: &Utf8Path) -> Result<()> {
    Err(format!("this test always fails (path: {path})").into())
}

datatest_stable::harness! {
    { test = always_fails, root = "tests/files", pattern = r"^b\.txt$" },
}
