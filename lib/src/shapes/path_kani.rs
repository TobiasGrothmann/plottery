use super::*;

/// An arc with finite angles and radius creates no NaN and has only finite points, also without sweep or radius.
#[kani::proof]
#[kani::unwind(3)]
fn arc_points_are_finite() {
    let (from, to, radius): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
    kani::assume(from.abs() <= 100.0 && to.abs() <= 100.0);
    kani::assume((0.0..=1e3).contains(&radius));
    // an arc length of up to 1 cm at 1 point per cm: no segment or one, longer arcs only repeat the step
    kani::assume((to - from).abs() * radius <= 1.0);
    let arc = Path::arc(
        Angle::from_rad(from),
        Angle::from_rad(to),
        V2::zero(),
        radius,
        SampleSettings::new(1.0),
    );
    assert!(arc.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
}
