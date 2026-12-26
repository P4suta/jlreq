// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The counts of a page grid keep their names.

/// The crate root and the region module both list the type of the counts.
#[test]
fn the_crate_exports_the_counts_of_a_grid() {
    let exports = [
        include_str!("../src/lib.rs"),
        include_str!("../src/region.rs"),
    ]
    .map(|source| source.matches("GridCounts").count());
    assert_eq!(exports, [1, 1]);
}
