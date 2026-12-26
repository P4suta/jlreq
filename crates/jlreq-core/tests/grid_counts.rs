// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The counts of a page grid keep their names.

/// The number of direct constructor calls in each proof file, in the order of the changes.
#[test]
fn the_proofs_build_their_grids_through_the_helper() {
    let calls = [
        include_str!("../src/region/grid/kani_laws.rs"),
        include_str!("../src/region/grid/labels/kani_laws.rs"),
        include_str!("../src/region/grid/footnotes/kani_laws.rs"),
        include_str!("../src/region/grid/illustration/kani_laws.rs"),
        include_str!("../src/region/grid/cursor/kani_laws.rs"),
        include_str!("../src/region/grid/cursor/elements/kani_laws.rs"),
        include_str!("../src/region/grid/parallel/area/kani_laws.rs"),
        include_str!("../src/region/page_plan/footnotes/kani_laws.rs"),
        include_str!("../src/region/page_plan/spanning/kani_laws.rs"),
        include_str!("../src/region/page_plan/endnote/kani_laws.rs"),
        include_str!("../src/region/page_plan/tables/kani_laws.rs"),
        include_str!("../src/region/page_plan/wrapping/kani_laws.rs"),
        include_str!("../src/region/page_plan/relative/kani_laws.rs"),
        include_str!("../src/pipeline/composition/pagination/kani_laws.rs"),
    ]
    .map(|source| source.matches("PageGrid::new(").count());
    assert_eq!(calls, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2]);
}
