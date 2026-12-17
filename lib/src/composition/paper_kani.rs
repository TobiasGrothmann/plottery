use super::*;
use crate::Plottable;

fn any_din_size() -> PaperSize {
    if kani::any() {
        PaperSize::DinA(kani::any())
    } else {
        PaperSize::DinB(kani::any())
    }
}

/// Every DIN number gives a size, numbers above 10 the smallest: portrait is never wider than tall, landscape never taller than wide.
#[kani::proof]
fn din_papers_have_the_asked_orientation() {
    let size = any_din_size();
    let portrait = Paper::new(size, false, Margin::Cm(0.0)).size();
    let landscape = Paper::new(size, true, Margin::Cm(0.0)).size();
    assert!(0.0 < portrait.x && portrait.x <= portrait.y);
    assert!(landscape.x == portrait.y && landscape.y == portrait.x);
}

/// Each DIN size is half the one before: its long side is the short side of the one before.
#[kani::proof]
fn din_sizes_halve() {
    let number: u8 = kani::any();
    kani::assume(number < 10);
    let (a, a_half) = (V2::din_a(number), V2::din_a(number + 1));
    assert!(a_half.max_axis() == a.min_axis() && a_half.min_axis() < a.min_axis());
    let (b, b_half) = (V2::din_b(number), V2::din_b(number + 1));
    assert!(b_half.max_axis() == b.min_axis() && b_half.min_axis() < b.min_axis());
}

/// With a margin of up to half the short side, the frame's inner rect is inside the paper.
#[kani::proof]
fn frame_is_inside_the_paper() {
    let fraction: f32 = kani::any();
    kani::assume((0.0..=0.5).contains(&fraction));
    let paper = Paper::new(any_din_size(), kani::any(), Margin::Fraction(fraction));
    let (inner, rect) = (paper.frame().inner_rect(), paper.rect());
    assert!(rect.contains_point(inner.bl()) && rect.contains_point(inner.tr()));
}
