use super::*;

/// The bias values [`Easing::apply`] can reach with its clamped amount.
fn any_bias() -> f32 {
    let bias: f32 = kani::any();
    kani::assume((0.01..=0.99).contains(&bias));
    bias
}

/// The bias curve, which the S-curve is built from too, starts at 0 and ends at 1 for every amount.
#[kani::proof]
fn bias_keeps_the_ends() {
    let bias = any_bias();
    assert!(schlick_bias(0.0, bias) == 0.0);
    assert!(schlick_bias(1.0, bias) == 1.0);
}

/// The bias curve never divides by zero and creates no NaN: Kani checks every arithmetic step.
#[kani::proof]
fn bias_never_divides_by_zero() {
    let x: f32 = kani::any();
    kani::assume((0.0..=1.0).contains(&x));
    assert!(schlick_bias(x, any_bias()) >= 0.0);
}
