use super::*;
use crate::kani_inputs::*;

/// Moving, mirroring and turning a circle keeps its radius as it is.
#[kani::proof]
fn rigid_transforms_keep_the_radius() {
    let circle = any_circle();
    let (by, pivot, angle) = (any_v2(), any_v2(), Angle::from_rad(any_coord()));
    let radius = circle.radius;
    assert!(circle.translate(by).radius == radius);
    assert!(circle.mirror_x().radius == radius);
    assert!(circle.mirror_y().radius == radius);
    assert!(circle.rotate(angle).radius == radius);
    assert!(circle.rotate_around(pivot, angle).radius == radius);
    assert!(circle.rotate_90().radius == radius);
    assert!(circle.rotate_180().radius == radius);
    assert!(circle.rotate_270().radius == radius);
    assert!(circle.rotate_90_around(pivot).radius == radius);
    assert!(circle.rotate_180_around(pivot).radius == radius);
    assert!(circle.rotate_270_around(pivot).radius == radius);
}

/// Scaling by a negative factor mirrors a circle, its radius is not negative after it.
#[kani::proof]
fn scale_keeps_the_radius_non_negative() {
    let (circle, factor, pivot) = (any_circle(), any_coord(), any_v2());
    assert!(circle.scale(factor).radius >= 0.0);
    assert!(circle.scale_around(pivot, factor).radius >= 0.0);
}

/// The bounding box contains the center.
/// The outline is left to tests: Kani can't bound the product of `cos` and the radius.
#[kani::proof]
fn bounding_box_contains_the_center() {
    let circle = any_circle();
    assert!(circle.bounding_box().unwrap().contains_point(circle.center));
}

/// For quarter turns around a pivot the center moves like a point.
#[kani::proof]
fn quarter_turns_around_a_pivot_move_the_center_like_a_point() {
    let (circle, pivot) = (any_circle(), any_v2());
    let center = circle.center;
    assert!(same_point(
        circle.rotate_90_around(pivot).center,
        center.rotate_90_around(pivot)
    ));
    assert!(same_point(
        circle.rotate_270_around(pivot).center,
        center.rotate_270_around(pivot)
    ));
}

/// Like [`quarter_turns_around_a_pivot_move_the_center_like_a_point`], for a half turn.
#[kani::proof]
fn half_turn_around_a_pivot_moves_the_center_like_a_point() {
    let (circle, pivot) = (any_circle(), any_v2());
    assert!(same_point(
        circle.rotate_180_around(pivot).center,
        circle.center.rotate_180_around(pivot)
    ));
}

/// A pen without width fills nothing: the result has finite points, and getting it does not panic.
#[kani::proof]
#[kani::unwind(11)]
fn criss_cross_filling_handles_a_pen_width_of_zero() {
    let filled = Circle::new(V2::zero(), 1.0).filled_criss_cross(0.0, SampleSettings::low_res());
    assert!(filled.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
}
