// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Page grids that a test writes as four numbers.

use jlreq_core::{GridCounts, InputError, PageGrid};

/// A page grid from numbers in one fixed order.
pub(crate) trait GridOfCells: Sized {
    /// Take the character size, the characters in a line, the lines in a column, and the columns.
    fn of_cells(em: i32, characters: i32, lines: i32, columns: i32) -> Result<Self, InputError>;
}

impl GridOfCells for PageGrid {
    fn of_cells(em: i32, characters: i32, lines: i32, columns: i32) -> Result<Self, InputError> {
        let counts = GridCounts {
            characters_per_line: characters,
            lines_per_column: lines,
            columns,
        };
        Self::new(em, counts)
    }
}
