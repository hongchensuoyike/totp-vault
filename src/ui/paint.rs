//! Small drawing helpers shared by cards and controls.

use rune::{canvas_with, Color, El, Shape};

pub fn lighten(c: Color, dark: bool) -> Color {
    let [l, a, b, alpha] = c.to_oklab();
    let step = if dark { 0.06 } else { -0.05 };
    Color::from_oklab([(l + step).clamp(0.0, 1.0), a, b, alpha])
}

/// A countdown arc: `remaining / period` of a circle.
pub fn countdown_ring(remaining: f32, total: f32, size: f32, color: Color, track: Color) -> El {
    let fraction = (remaining / total.max(1.0)).clamp(0.0, 1.0);
    let n = 48usize;
    let all: Vec<[f32; 2]> = (0..=n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / n as f32;
            [
                size / 2.0 + (size * 0.38) * a.cos(),
                size / 2.0 + (size * 0.38) * a.sin(),
            ]
        })
        .collect();
    let end = ((fraction * n as f32).round() as usize).min(n);
    let active = all[..=end].to_vec();
    canvas_with(move |_, _| {
        let mut shape =
            Shape::new().stroke_with(all.clone(), false, 2.6, rune::LineCap::Round, track);
        if end > 0 {
            shape = shape.stroke_with(active.clone(), false, 2.6, rune::LineCap::Round, color);
        }
        shape
    })
    .size(size, size)
    .a11y_hidden()
}
