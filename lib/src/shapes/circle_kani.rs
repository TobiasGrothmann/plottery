use super::*;

/// A circle keeps a radius of at least 0 under any scale factor, also a negative one.
#[kani::proof]
fn scale_keeps_radius_non_negative() {
    let (radius, factor): (f32, f32) = (kani::any(), kani::any());
    kani::assume((0.0..=1e6).contains(&radius));
    kani::assume(factor.abs() <= 1e6);
    let scaled = Circle::new(V2::zero(), radius).scale(factor);
    assert!(scaled.radius >= 0.0);
}
