use super::*;
use crate::kani_inputs::*;

/// Counting one edge never divides by zero and creates no NaN: Kani checks every arithmetic step.
/// An edge is only counted when the point's height is between its ends.
#[kani::proof]
fn ray_cast_of_an_edge_has_no_nan() {
    let (from, to, point) = (any_v2(), any_v2(), any_v2());
    if ray_cast_inside(std::iter::once((&from, &to)), point) {
        assert!((from.y > point.y) != (to.y > point.y));
    }
}
