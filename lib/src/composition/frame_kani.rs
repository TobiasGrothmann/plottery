use super::*;
use crate::kani_inputs::*;

/// A frame with a size and margins that are not negative.
fn any_frame() -> Frame {
    let (size, margin) = (any_v2(), any_v2());
    kani::assume(size.x >= 0.0 && size.y >= 0.0 && margin.x >= 0.0 && margin.y >= 0.0);
    Frame::new_at(any_v2(), size, margin)
}

/// With margins of up to half the size, the inner rect is inside the outer rect.
#[kani::proof]
fn inner_rect_is_inside_the_outer_rect() {
    let frame = any_frame();
    kani::assume(frame.margin.x * 2.0 <= frame.size.x && frame.margin.y * 2.0 <= frame.size.y);
    assert!(rect_inside(frame.outer_rect(), frame.inner_rect()));
}

/// The inner rect of a frame, and that of the same frame with margins that are at least as large.
/// Both around the same point, any point: what is proven holds wherever the center is.
fn inner_rects_of_a_margin_and_a_larger_one() -> (Rect, Rect) {
    let (frame, larger, point) = (any_frame(), any_v2(), any_v2());
    kani::assume(larger.x >= frame.margin.x && larger.y >= frame.margin.y);
    let of_larger = Frame::new_at(frame.bottom_left, frame.size, larger);
    (
        frame.inner_rect_around(point),
        of_larger.inner_rect_around(point),
    )
}

// A larger margin never leaves a larger inner rect: it is inside the one of the smaller margin.
// One proof per side: Kani does not finish two sides in one proof, nor a comparison of the widths.

#[kani::proof]
fn larger_margin_keeps_the_left_side_inside() {
    let (inner, inner_of_larger) = inner_rects_of_a_margin_and_a_larger_one();
    assert!(inner.bl().x <= inner_of_larger.bl().x);
}

#[kani::proof]
fn larger_margin_keeps_the_right_side_inside() {
    let (inner, inner_of_larger) = inner_rects_of_a_margin_and_a_larger_one();
    assert!(inner_of_larger.tr().x <= inner.tr().x);
}

#[kani::proof]
fn larger_margin_keeps_the_bottom_side_inside() {
    let (inner, inner_of_larger) = inner_rects_of_a_margin_and_a_larger_one();
    assert!(inner.bl().y <= inner_of_larger.bl().y);
}

#[kani::proof]
fn larger_margin_keeps_the_top_side_inside() {
    let (inner, inner_of_larger) = inner_rects_of_a_margin_and_a_larger_one();
    assert!(inner_of_larger.tr().y <= inner.tr().y);
}
