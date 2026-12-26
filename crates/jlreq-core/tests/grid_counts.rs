// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The counts of a page grid keep their names.

use jlreq_core::PageGrid;

/// The number of arguments that a function takes.
trait Arguments<Signature> {
    const COUNT: usize;
}

impl<F: Fn(A, B) -> R, A, B, R> Arguments<fn(A, B) -> R> for F {
    const COUNT: usize = 2;
}

impl<F: Fn(A, B, C, D) -> R, A, B, C, D, R> Arguments<fn(A, B, C, D) -> R> for F {
    const COUNT: usize = 4;
}

const fn arguments<Signature, F: Arguments<Signature>>(_: &F) -> usize {
    F::COUNT
}

/// A grid takes its character size and one set of named counts.
#[test]
fn a_grid_takes_a_size_and_its_counts() {
    assert_eq!(arguments(&PageGrid::new), 2);
}
