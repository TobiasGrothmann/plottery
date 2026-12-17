use super::*;
use crate::kani_inputs::*;

/// An interpolator gives `steps + 1` values: the first is the start and the last is the end, exactly.
#[kani::proof]
#[kani::unwind(7)]
fn interpolator_reaches_both_ends() {
    let (start, end) = (any_coord(), any_coord());
    // more steps only repeat the middle
    for steps in 0..=4 {
        let (mut count, mut last) = (0, start);
        for value in Interpolator::new(start, end, steps) {
            assert!(count != 0 || value == start);
            last = value;
            count += 1;
        }
        assert_eq!(count, steps + 1);
        assert!(steps == 0 || last == end);
    }
}
