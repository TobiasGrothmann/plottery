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

/// A larger margin never leaves a larger inner rect, also when it is more than half the size.
#[kani::proof]
fn larger_margin_leaves_no_larger_inner_rect() {
    let frame = any_frame();
    let larger = any_v2();
    kani::assume(larger.x >= frame.margin.x && larger.y >= frame.margin.y);
    let inner = frame.inner_rect();
    let inner_of_larger = Frame::new_at(frame.bottom_left, frame.size, larger).inner_rect();
    assert!(inner_of_larger.width() <= inner.width());
    assert!(inner_of_larger.height() <= inner.height());
}
