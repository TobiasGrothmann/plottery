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

/// Two steps for every segment at 1 point per unit.
fn dist_of_two(_: &V2, _: V2) -> f32 {
    2.0
}

/// Oversampling only adds points between the corners of a path, the corners stay exactly where they are.
#[kani::proof]
#[kani::stub(V2::dist, dist_of_two)]
#[kani::unwind(5)]
fn oversampling_keeps_the_corners() {
    let corners = [any_v2(), any_v2()];
    let points = Path::new_from(corners).points_oversampled(SampleSettings::new(1.0));
    assert_eq!(points.len(), 3);
    assert!(same_point(points[0], corners[0]));
    assert!(same_point(points[2], corners[1]));
}
