use super::*;
use crate::kani_inputs::*;

/// `new` puts the smaller value first, whatever the order of the arguments.
#[kani::proof]
fn new_orders_min_and_max() {
    let floats = Range::new(any_coord(), any_coord());
    assert!(floats.min <= floats.max);
    let integers = Range::<i32>::new(kani::any(), kani::any());
    assert!(integers.min <= integers.max);
}

/// A clamped value is in the range, and a value in the range stays as it is.
#[kani::proof]
fn clamp_stays_in_the_range() {
    let floats = Range::new(any_coord(), any_coord());
    let value: f32 = kani::any();
    kani::assume(!value.is_nan());
    assert!(floats.contains(floats.clamp(value)));
    assert!(!floats.contains(value) || floats.clamp(value) == value);

    let integers = Range::<i32>::new(kani::any(), kani::any());
    let value: i32 = kani::any();
    assert!(integers.contains(integers.clamp(value)));
    assert!(!integers.contains(value) || integers.clamp(value) == value);
}

/// The span of any integer range can be computed and is not negative.
#[kani::proof]
fn span_of_integers_does_not_overflow() {
    let range = Range::<i32>::new(kani::any(), kani::any());
    assert!(range.span() >= 0);
}

/// `lerp` gives exactly `min` at 0 and `max` at 1.
#[kani::proof]
fn lerp_reaches_min_and_max() {
    let range = Range::new(any_coord(), any_coord());
    assert!(range.lerp(0.0) == range.min);
    assert!(range.lerp(1.0) == range.max);
}
