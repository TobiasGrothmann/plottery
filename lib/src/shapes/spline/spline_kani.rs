use super::*;
use crate::kani_inputs::*;
use crate::Line;

/// `locate` finds a segment for every `t`, also NaN and out of range, without indexing outside the spline.
/// For a real `t` the position on the segment is from 0 to 1, with the ends of the spline at the ends of its first and last segment.
#[kani::proof]
#[kani::unwind(5)]
fn locate_stays_on_the_spline() {
    let t: f32 = kani::any();
    // more segments only make the list longer
    for len in 1..=3 {
        let line = Segment::Line(Line::new(any_v2(), any_v2()));
        let spline = Spline::from_segments(vec![line; len], false);
        let (segment, local) = spline.locate(t).unwrap();
        if !t.is_nan() {
            assert!((0.0..=1.0).contains(&local));
        }
        if t <= 0.0 {
            assert!(std::ptr::eq(segment, &spline.segments[0]) && local == 0.0);
        }
        if t >= 1.0 {
            assert!(std::ptr::eq(segment, &spline.segments[len - 1]) && local == 1.0);
        }
    }
    assert!(Spline::default().locate(t).is_none());
}
