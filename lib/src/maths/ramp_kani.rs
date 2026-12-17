use super::*;
use crate::kani_inputs::*;

/// What a linear easing gives: Kani has no model of the `powf` in [`Easing::apply`].
fn linear(_: &Easing, x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// A ramp gives exactly `from` at 0 and `to` at 1.
#[kani::proof]
#[kani::stub(Easing::apply, linear)]
fn ramp_reaches_both_ends() {
    let ramp = Ramp::new(any_coord(), any_coord());
    assert!(ramp.at(0.0) == ramp.from);
    assert!(ramp.at(1.0) == ramp.to);
}
