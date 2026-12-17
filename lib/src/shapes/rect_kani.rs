use super::*;
use crate::kani_inputs::*;

/// The guarantee documented on the fields of [`Rect`].
fn corners_ordered(rect: &Rect) -> bool {
    rect.bot_left.x <= rect.top_right.x && rect.bot_left.y <= rect.top_right.y
}

#[kani::proof]
fn new_orders_corners() {
    assert!(corners_ordered(&Rect::new(any_v2(), any_v2())));
}

#[kani::proof]
fn new_from_center_orders_corners() {
    assert!(corners_ordered(&Rect::new_from_center(any_v2(), any_v2())));
}

#[kani::proof]
fn square_around_orders_corners() {
    assert!(corners_ordered(&Rect::square_around(any_v2(), any_coord())));
}

#[kani::proof]
#[kani::unwind(4)]
fn from_points_orders_corners() {
    let rect = Rect::from_points([any_v2(), any_v2(), any_v2()]).unwrap();
    assert!(corners_ordered(&rect));
}

/// Also when shrinking by more than the size, see [`Rect::shrink`].
#[kani::proof]
fn expand_orders_corners() {
    assert!(corners_ordered(&any_rect().expand_2d(any_v2())));
}

#[kani::proof]
fn union_orders_corners() {
    assert!(corners_ordered(&any_rect().union(&any_rect())));
}

/// Translating, scaling (also by negative factors), mirroring and quarter turns.
#[kani::proof]
fn transforms_order_corners() {
    let rect = any_rect();
    assert!(corners_ordered(&rect.translate(any_v2())));
    assert!(corners_ordered(&rect.scale_2d(any_v2())));
    assert!(corners_ordered(&rect.mirror_x()));
    assert!(corners_ordered(&rect.mirror_y()));
    assert!(corners_ordered(&rect.rotate_90()));
    assert!(corners_ordered(&rect.rotate_180()));
    assert!(corners_ordered(&rect.rotate_270()));
}

#[kani::proof]
fn contains_its_corners_and_center() {
    let rect = any_rect();
    let [bl, tl, tr, br] = rect.corners();
    assert!(rect.contains_point(bl) && rect.contains_point(tl));
    assert!(rect.contains_point(tr) && rect.contains_point(br));
    assert!(rect.contains_point(rect.center()));
}

#[kani::proof]
fn contains_no_nan_point() {
    let rect = any_rect();
    assert!(!rect.contains_point(V2::new(f32::NAN, any_coord())));
    assert!(!rect.contains_point(V2::new(any_coord(), f32::NAN)));
}

/// A point inside a rect is inside every rect grown from it, by a union or by expanding.
#[kani::proof]
fn growing_keeps_points_inside() {
    let (rect, point, by) = (any_rect(), any_v2(), any_v2());
    kani::assume(rect.contains_point(point));
    kani::assume(by.x >= 0.0 && by.y >= 0.0);
    assert!(rect.union(&any_rect()).contains_point(point));
    assert!(rect.expand_2d(by).contains_point(point));
}

/// The union contains both rects and doesn't depend on their order.
#[kani::proof]
fn union_contains_both() {
    let (a, b) = (any_rect(), any_rect());
    let union = a.union(&b);
    assert!(rect_inside(union, a) && rect_inside(union, b));
    assert!(same_rect(union, b.union(&a)));
}

/// `overlaps` doesn't depend on the order and is true exactly when the rects share a point.
#[kani::proof]
fn overlaps_means_a_shared_point() {
    let (a, b, point) = (any_rect(), any_rect(), any_v2());
    assert_eq!(a.overlaps(&b), b.overlaps(&a));
    if a.contains_point(point) && b.contains_point(point) {
        assert!(a.overlaps(&b));
    }
    if a.overlaps(&b) {
        let shared = a.bl().max(b.bl());
        assert!(a.contains_point(shared) && b.contains_point(shared));
    }
}

/// Edges crossing or not: the proof holds for both answers.
fn any_answer(_: &Rect, _: &Rect) -> bool {
    kani::any()
}

/// `contains_rect` is `Full` exactly when the four corners of the other rect are inside, and then every point of it is.
#[kani::proof]
#[kani::stub(Rect::intersects_rect, any_answer)]
fn contains_rect_is_full_for_rects_inside() {
    let (outer, inner, point) = (any_rect(), any_rect(), any_v2());
    let full = outer.contains_rect(&inner) == Containment::Full;
    let [bl, tl, tr, br] = inner.corners();
    let corners_inside = outer.contains_point(bl)
        && outer.contains_point(tl)
        && outer.contains_point(tr)
        && outer.contains_point(br);
    assert_eq!(full, corners_inside);
    if full && inner.contains_point(point) {
        assert!(outer.contains_point(point));
    }
    assert!(outer.contains_rect(&outer) == Containment::Full);
}

/// A point inside a rect stays inside when both are mirrored or turned by quarter turns.
/// Moving and scaling are left to tests: Kani needs a minute to see that one float addition keeps the order of two numbers.
#[kani::proof]
fn mirrors_and_turns_keep_points_inside() {
    let (rect, point) = (any_rect(), any_v2());
    kani::assume(rect.contains_point(point));
    assert!(rect.mirror_x().contains_point(point.mirror_x()));
    assert!(rect.mirror_y().contains_point(point.mirror_y()));
    assert!(rect.rotate_90().contains_point(point.rotate_90()));
    assert!(rect.rotate_180().contains_point(point.rotate_180()));
    assert!(rect.rotate_270().contains_point(point.rotate_270()));
}

/// A half turn around a pivot turns the corners of a rect like points, so a rect and its outline as a path stay on each other.
#[kani::proof]
fn half_turn_around_a_pivot_turns_the_corners() {
    let (rect, pivot) = (any_rect(), any_v2());
    let corners_turned = Rect::new(
        rect.bl().rotate_180_around(pivot),
        rect.tr().rotate_180_around(pivot),
    );
    assert!(same_rect(rect.rotate_180_around(pivot), corners_turned));
}

/// A pen without width fills nothing: the result has finite points, and getting it does not panic.
/// The distance of the lines for a real pen is left to tests: Kani does not finish with the divisions behind it.
#[kani::proof]
#[kani::unwind(7)]
fn criss_cross_filling_handles_a_pen_width_of_zero() {
    let filled = Rect::new(V2::zero(), V2::new(2.0, 1.0)).filled_criss_cross(0.0);
    assert!(filled.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
}
