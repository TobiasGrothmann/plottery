//! Inputs and comparisons shared by the Kani proofs in the `*_kani.rs` files.

// full paths instead of imports: `#[kani::stub(V2::dist, ..)]` can't resolve a name that two glob imports bring in
use crate::Plottable as _;

/// Finite coordinates up to 10 km, so sums and products stay finite.
pub(crate) const MAX_COORD: f32 = 1e6;

pub(crate) fn any_coord() -> f32 {
    let value: f32 = kani::any();
    kani::assume(value.abs() <= MAX_COORD);
    value
}

pub(crate) fn any_v2() -> crate::V2 {
    crate::V2::new(any_coord(), any_coord())
}

pub(crate) fn any_rect() -> crate::Rect {
    crate::Rect::new(any_v2(), any_v2())
}

/// A fixed pivot for proofs that compare two ways to turn a path: with any pivot they take minutes.
pub(crate) const PIVOT: crate::V2 = crate::V2 { x: 3.0, y: -2.0 };

/// A circle with a radius from 0 to [`MAX_COORD`].
pub(crate) fn any_circle() -> crate::Circle {
    let radius = any_coord();
    kani::assume(radius >= 0.0);
    crate::Circle::new(any_v2(), radius)
}

/// Equality without the tolerance of `V2 == V2`.
pub(crate) fn same_point(a: crate::V2, b: crate::V2) -> bool {
    a.x == b.x && a.y == b.y
}

pub(crate) fn same_rect(a: crate::Rect, b: crate::Rect) -> bool {
    same_point(a.bl(), b.bl()) && same_point(a.tr(), b.tr())
}

/// True if all of `inner` is inside `outer`.
pub(crate) fn rect_inside(outer: crate::Rect, inner: crate::Rect) -> bool {
    outer.contains_point(inner.bl()) && outer.contains_point(inner.tr())
}
