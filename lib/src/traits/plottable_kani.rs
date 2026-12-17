use super::*;
use crate::kani_inputs::*;

/// When the bounding boxes are apart, no point of the shape is inside a rect mask: the early exit of the masks loses nothing.
#[kani::proof]
#[kani::unwind(5)]
fn shapes_that_miss_a_rect_mask_have_no_point_inside() {
    let points = [any_v2(), any_v2(), any_v2()];
    let mask = any_rect();
    kani::assume(misses_mask(&Path::new_from(points), &Shape::Rect(mask)));
    assert!(points.iter().all(|p| !mask.contains_point(*p)));
}
