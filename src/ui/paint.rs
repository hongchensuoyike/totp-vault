//! Small drawing helpers shared by cards and controls.

use rune::{Color, El};
use rune_kit::{Kit, ProgressCircle};

pub fn lighten(c: Color, dark: bool) -> Color {
    let [l, a, b, alpha] = c.to_oklab();
    let step = if dark { 0.06 } else { -0.05 };
    Color::from_oklab([(l + step).clamp(0.0, 1.0), a, b, alpha])
}

/// A countdown ring: `remaining / period` of a circle (kit `ProgressCircle`).
pub fn countdown_ring(
    k: &Kit,
    remaining: f32,
    total: f32,
    size: f32,
    color: Color,
    track: Color,
) -> El {
    let fraction = (remaining / total.max(1.0)).clamp(0.0, 1.0);
    ProgressCircle::new(fraction)
        .size(size)
        .thickness(2.6)
        .color(color)
        .track_color(track)
        .build(k)
}
