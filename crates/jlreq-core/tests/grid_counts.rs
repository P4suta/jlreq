// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The counts of a page grid keep their names.

use jlreq_core::{GridCounts, PageGrid, WritingMode};

/// The names carry each count to its dimension, whatever order the caller writes them in.
#[test]
fn each_count_reaches_its_own_dimension() {
    let counts = GridCounts {
        columns: 2,
        lines_per_column: 17,
        characters_per_line: 25,
    };
    let grid = PageGrid::new(10, counts).expect("three positive counts");
    assert_eq!(grid.em(), 10);
    assert_eq!(grid.characters_per_line(), 25);
    assert_eq!(grid.lines_per_column(), 17);
    assert_eq!(grid.columns(), 2);
    assert_eq!(grid.line_extent().units(), 250);
    assert_eq!(grid.dimensions(WritingMode::HorizontalTb), (500, 170));
    assert_eq!(grid.dimensions(WritingMode::VerticalRl), (170, 500));
}
