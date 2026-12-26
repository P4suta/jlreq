// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! How a caller starts a layout, a trace, a region plan, and a document.

use std::sync::Arc;

use jlreq::{
    FontLibrary, FontSize, GridCounts, LayoutError, LayoutOptions, OptionKind, PageFormat,
    RegionPlan,
};

fn fonts() -> Result<FontLibrary, LayoutError> {
    let mut fonts = FontLibrary::new();
    fonts.register_font(Arc::<[u8]>::from(font_test_data::NOTO_SANS_JP_CFF))?;
    Ok(fonts)
}

/// The option that each division refuses, for a layout without text and a layout of one page.
fn refused_options() -> Result<Vec<Option<OptionKind>>, LayoutError> {
    let counts = GridCounts {
        characters_per_line: 4,
        lines_per_column: 2,
        columns: 1,
    };
    let options = LayoutOptions::for_pages(PageFormat::try_new(FontSize::try_new(16.0)?, counts)?);
    let plan = RegionPlan::builder(64.0)?.build()?;
    let mut refused = Vec::new();
    for text in ["", "日本語の組版"] {
        let layout = jlreq::layout(text, &fonts()?, options.clone())?;
        for flow in [
            layout.flow(&plan),
            layout.flow_breaking_before(&plan, &[0_usize]),
        ] {
            refused.push(
                if let Err(LayoutError::InvalidOption { option, .. }) = flow {
                    Some(option)
                } else {
                    None
                },
            );
        }
    }
    Ok(refused)
}

#[test]
fn a_borrowed_trace_starts_a_traced_layout() {
    let example = include_str!("../examples/explain.rs");
    assert_eq!(example.matches("layout_traced").count(), 0);
}

#[test]
fn a_layout_with_pages_refuses_a_region_plan() {
    let refused = refused_options().expect("both layouts fit the page grid");
    assert_eq!(refused, [Some(OptionKind::PageFormat); 4]);
}
