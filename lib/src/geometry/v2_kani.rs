use super::*;
use crate::kani_inputs::*;

/// Mirroring twice, four quarter turns and two half turns give back the same point.
#[kani::proof]
fn mirrors_and_turns_undo_themselves() {
    let point = any_v2();
    assert!(same_point(point.mirror_x().mirror_x(), point));
    assert!(same_point(point.mirror_y().mirror_y(), point));
    assert!(same_point(point.rotate_180().rotate_180(), point));
    assert!(same_point(point.rotate_90().rotate_270(), point));
    assert!(same_point(
        point.rotate_90().rotate_90().rotate_90().rotate_90(),
        point
    ));
    assert!(same_point(point.translate(V2::zero()), point));
    assert!(same_point(point.scale(1.0), point));
}

/// Two quarter turns are a half turn, three are the turn the other way.
#[kani::proof]
fn quarter_turns_add_up() {
    let point = any_v2();
    assert!(same_point(
        point.rotate_90().rotate_90(),
        point.rotate_180()
    ));
    assert!(same_point(
        point.rotate_180().rotate_90(),
        point.rotate_270()
    ));
}

/// The pivot of a turn or a scale stays where it is.
#[kani::proof]
fn pivot_stays_in_place() {
    let (pivot, factor, angle) = (any_v2(), any_coord(), Angle::from_rad(any_coord()));
    assert!(same_point(pivot.rotate_90_around(pivot), pivot));
    assert!(same_point(pivot.rotate_180_around(pivot), pivot));
    assert!(same_point(pivot.rotate_270_around(pivot), pivot));
    assert!(same_point(pivot.scale_around(pivot, factor), pivot));
    assert!(same_point(pivot.rotate_around(pivot, angle), pivot));
}

/// The hand-written quarter turns around a pivot are: move the pivot to the origin, turn, move back.
#[kani::proof]
fn quarter_turns_around_a_pivot_match_the_default() {
    let (point, pivot) = (any_v2(), any_v2());
    assert!(same_point(
        point.rotate_90_around(pivot),
        point.translate(-pivot).rotate_90().translate(pivot)
    ));
    assert!(same_point(
        point.rotate_270_around(pivot),
        point.translate(-pivot).rotate_270().translate(pivot)
    ));
}

/// The hand-written `translate_mut` changes the point into what `translate` gives.
/// `scale_mut` and `transform_mut` are left to tests: Kani does not finish proofs that compare two products.
#[kani::proof]
fn translate_mut_matches_translate() {
    let (point, by) = (any_v2(), any_v2());
    let mut translated = point;
    translated.translate_mut(by);
    assert!(same_point(translated, point.translate(by)));
}

/// `lerp` gives exactly the two points at 0 and 1, and with it `Line::point_at` and the `lerp_iter`s.
#[kani::proof]
fn lerp_reaches_both_points() {
    let (from, to) = (any_v2(), any_v2());
    assert!(same_point(from.lerp(to, 0.0), from));
    assert!(same_point(from.lerp(to, 1.0), to));
}
