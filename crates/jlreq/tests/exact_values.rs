// SPDX-FileCopyrightText: 2026 jlreq contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Each length of a result has an exact form with the suffix `_26_6`.

use std::sync::Arc;

use jlreq::{
    DocumentBuilder, Flow, FontLibrary, FontSize, LayoutError, LayoutOptions, LineExtent,
    RegionPlan, TextLayout,
};

/// A line that holds a ruby and a comma, and its division into one region.
fn divided_line() -> Result<(TextLayout, Flow), LayoutError> {
    let mut fonts = FontLibrary::new();
    fonts.register_font(Arc::<[u8]>::from(font_test_data::NOTO_SANS_JP_CFF))?;
    let mut builder = DocumentBuilder::new("日、本");
    builder.mono_ruby(0..3, "に")?;
    let options = LayoutOptions::new(LineExtent::try_new(64.0)?, FontSize::try_new(16.0)?);
    let layout = jlreq::layout_document(&builder.build()?, &fonts, options)?;
    let flow = layout.flow(&RegionPlan::builder(64.0)?.build()?)?;
    Ok((layout, flow))
}

/// Compare each exact value with its `f32` form, which counts units of 64.
fn assert_exact(values: &[(i32, f32)]) {
    for (exact, value) in values {
        assert_eq!(
            f64::from(*exact).to_bits(),
            (f64::from(*value) * 64.0).to_bits()
        );
    }
}

/// How often a source calls an accessor that the common suffix replaces.
fn old_calls(source: &str) -> usize {
    ["as_26_6()", "_fixed()", "geometry_26_6()", "amount_f32()"]
        .iter()
        .map(|name| source.matches(name).count())
        .sum()
}

#[test]
fn no_source_calls_an_old_accessor() {
    let sources = [
        include_str!("../src/engine/result.rs"),
        include_str!("../src/flow.rs"),
        include_str!("../src/verify.rs"),
        include_str!("../examples/editing.rs"),
        include_str!("../examples/render_svg.rs"),
    ];
    assert_eq!(sources.map(old_calls), [0; 5]);
}

#[test]
fn an_exact_value_is_its_f32_form_times_64() {
    let (layout, flow) = divided_line().expect("the text fits the extent");
    let region = &flow.regions()[0];
    let line = &layout.lines()[0];
    let trim = &line.trims()[0];
    let bounds = line.bounds();
    assert_exact(&[
        (bounds.x_26_6(), bounds.x()),
        (bounds.y_26_6(), bounds.y()),
        (bounds.width_26_6(), bounds.width()),
        (bounds.height_26_6(), bounds.height()),
        (line.inline_extent_26_6().units(), line.inline_extent()),
        (line.block_extent_26_6().units(), line.block_extent()),
        (trim.amount_26_6(), trim.amount_f32()),
        (region.block_extent_26_6().units(), region.block_extent()),
        (region.offered_26_6().units(), region.offered()),
    ]);
    for glyph in line.glyphs() {
        assert_exact(&[
            (glyph.font_size_26_6().units(), glyph.font_size()),
            (glyph.inline_size_26_6().units(), glyph.inline_size()),
        ]);
    }
}
