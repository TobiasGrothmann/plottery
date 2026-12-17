use super::*;

fn any_channel() -> f32 {
    let channel: f32 = kani::any();
    kani::assume((0.0..=1.0).contains(&channel));
    channel
}

/// `lerp` gives exactly the two colors at 0 and 1.
#[kani::proof]
fn lerp_reaches_both_colors() {
    let from = ColorRgb::new(any_channel(), any_channel(), any_channel());
    let to = ColorRgb::new(any_channel(), any_channel(), any_channel());
    let (start, end) = (from.lerp(to, 0.0), from.lerp(to, 1.0));
    assert!(start.r == from.r && start.g == from.g && start.b == from.b);
    assert!(end.r == to.r && end.g == to.g && end.b == to.b);
}
