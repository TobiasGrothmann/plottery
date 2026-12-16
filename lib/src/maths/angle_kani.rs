use super::*;

/// Up to about 16 turns either way.
const MAX_RAD: f32 = 100.0;

fn any_angle() -> Angle {
    let rad: f32 = kani::any();
    kani::assume(rad.abs() <= MAX_RAD);
    Angle::from_rad(rad)
}

/// `with_smallest_rotation_to` ends at most half a turn from `other`, however many turns apart they start.
#[kani::proof]
fn smallest_rotation_is_at_most_half_a_turn() {
    let (angle, other) = (any_angle(), any_angle());
    let turns = (angle.with_smallest_rotation_to(other) - other).to_rotations();
    assert!(turns.abs() <= 0.5 + 1e-3);
}
