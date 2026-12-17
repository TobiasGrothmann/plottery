use super::*;

/// The steps cover the length: there are at least `length * points_per_unit` of them, so no step is longer than `1 / points_per_unit`, and one step less would not be enough.
#[kani::proof]
fn step_count_covers_the_length() {
    let (length, density): (f32, f32) = (kani::any(), kani::any());
    // up to 100 m at up to 1000 points per unit: below 2^24 steps, where every step count is an exact f32
    kani::assume(length.abs() <= 1e4);
    kani::assume((0.0..=1e3).contains(&density));
    let wanted = length.abs() * density;
    let steps = SampleSettings::new(density).num_points_for_length(length);
    assert!(steps >= 0);
    assert!(steps as f32 >= wanted);
    assert!(steps == 0 || ((steps - 1) as f32) < wanted);
}

/// A step count is never negative, also for a negative density.
#[kani::proof]
fn step_count_is_never_negative() {
    let (length, density): (f32, f32) = (kani::any(), kani::any());
    kani::assume(length.abs() <= 1e4 && density.abs() <= 1e3);
    assert!(SampleSettings::new(density).num_points_for_length(length) >= 0);
}
