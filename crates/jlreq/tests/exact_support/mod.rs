// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The exact numbers of a cell as one value.

use jlreq::Rect;

/// A cell whose four numbers a test compares together.
pub(crate) trait Exact {
    /// The left edge, the top edge, the width, and the height in 26.6 units.
    fn exact(self) -> (i32, i32, i32, i32);
}

impl Exact for Rect {
    fn exact(self) -> (i32, i32, i32, i32) {
        (
            self.x_26_6(),
            self.y_26_6(),
            self.width_26_6(),
            self.height_26_6(),
        )
    }
}
