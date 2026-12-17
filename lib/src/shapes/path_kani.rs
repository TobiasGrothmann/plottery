use super::*;
use crate::kani_inputs::*;

/// An arc with finite angles and radius creates no NaN and has only finite points, also without sweep or radius.
#[kani::proof]
#[kani::unwind(3)]
fn arc_points_are_finite() {
    let (from, to, radius): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
    kani::assume(from.abs() <= 100.0 && to.abs() <= 100.0);
    kani::assume((0.0..=1e3).contains(&radius));
    // an arc length of up to 1 cm at 1 point per cm: no segment or one, longer arcs only repeat the step
    kani::assume((to - from).abs() * radius <= 1.0);
    let arc = Path::arc(
        Angle::from_rad(from),
        Angle::from_rad(to),
        V2::zero(),
        radius,
        SampleSettings::new(1.0),
    );
    assert!(arc.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
}

/// The bounding box contains every point and has a point on each of its sides.
#[kani::proof]
#[kani::unwind(5)]
fn bounding_box_is_tight_around_the_points() {
    let points = [any_v2(), any_v2(), any_v2()];
    let bounds = Path::new_from(points).bounding_box().unwrap();
    assert!(points.iter().all(|p| bounds.contains_point(*p)));
    assert!(points.iter().any(|p| p.x == bounds.bl().x));
    assert!(points.iter().any(|p| p.y == bounds.bl().y));
    assert!(points.iter().any(|p| p.x == bounds.tr().x));
    assert!(points.iter().any(|p| p.y == bounds.tr().y));
    assert!(Path::new().bounding_box().is_none());
}

/// Mirroring or turning a path by quarter turns and taking its bounding box gives the mirrored or turned bounding box.
/// Moving and scaling are left to tests, see `mirrors_and_turns_keep_points_inside` of the rect.
#[kani::proof]
#[kani::unwind(5)]
fn bounding_box_follows_mirrors_and_turns() {
    let path = Path::new_from([any_v2(), any_v2(), any_v2()]);
    let bounds = path.bounding_box().unwrap();
    let bounds_of = |path: Path| path.bounding_box().unwrap();
    assert!(same_rect(bounds_of(path.mirror_x()), bounds.mirror_x()));
    assert!(same_rect(bounds_of(path.mirror_y()), bounds.mirror_y()));
    assert!(same_rect(bounds_of(path.rotate_90()), bounds.rotate_90()));
    assert!(same_rect(bounds_of(path.rotate_180()), bounds.rotate_180()));
    assert!(same_rect(bounds_of(path.rotate_270()), bounds.rotate_270()));
}

fn same_points(a: &Path, b: &Path) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same_point(*a, *b))
}

/// True if `in_place` changes the path into what `returning` gives.
fn twins_match(
    path: &Path,
    returning: impl Fn(&Path) -> Path,
    in_place: impl Fn(&mut Path),
) -> bool {
    let mut changed = path.clone();
    in_place(&mut changed);
    same_points(&changed, &returning(path))
}

/// The hand-written `_mut` transforms give what their returning twins give.
/// Left to tests: scaling and matrices (Kani does not finish proofs that compare two products) and `rotate` (two calls of `sin` are two unknown values to it).
#[kani::proof]
#[kani::unwind(4)]
fn mut_moves_match_their_returning_twins() {
    let path = Path::new_from([any_v2(), any_v2()]);
    let by = any_v2();
    assert!(twins_match(
        &path,
        |p| p.translate(by),
        |p| p.translate_mut(by)
    ));
    assert!(twins_match(&path, |p| p.mirror_x(), |p| p.mirror_x_mut()));
    assert!(twins_match(&path, |p| p.mirror_y(), |p| p.mirror_y_mut()));
}

/// Like [`mut_moves_match_their_returning_twins`], for the quarter and half turns.
#[kani::proof]
#[kani::unwind(4)]
fn mut_turns_match_their_returning_twins() {
    let path = Path::new_from([any_v2(), any_v2()]);
    assert!(twins_match(&path, |p| p.rotate_90(), |p| p.rotate_90_mut()));
    assert!(twins_match(
        &path,
        |p| p.rotate_180(),
        |p| p.rotate_180_mut()
    ));
    assert!(twins_match(
        &path,
        |p| p.rotate_270(),
        |p| p.rotate_270_mut()
    ));
    assert!(twins_match(
        &path,
        |p| p.rotate_90_around(PIVOT),
        |p| p.rotate_90_around_mut(PIVOT)
    ));
    assert!(twins_match(
        &path,
        |p| p.rotate_180_around(PIVOT),
        |p| p.rotate_180_around_mut(PIVOT)
    ));
    assert!(twins_match(
        &path,
        |p| p.rotate_270_around(PIVOT),
        |p| p.rotate_270_around_mut(PIVOT)
    ));
}

/// The outline of a rect as a path: [`Path::contains_point`] agrees with the rect for points off the border.
#[kani::proof]
#[kani::unwind(7)]
fn rect_outline_contains_what_the_rect_contains() {
    let (rect, point) = (any_rect(), any_v2());
    let (bl, tr) = (rect.bl(), rect.tr());
    let on_border = point.x == bl.x || point.x == tr.x || point.y == bl.y || point.y == tr.y;
    kani::assume(!on_border);
    let outline = rect.to_path(SampleSettings::default());
    assert_eq!(outline.contains_point(point), rect.contains_point(point));
}

/// Like [`rect_outline_contains_what_the_rect_contains`], for points on the border, which a rect contains.
#[kani::proof]
#[kani::unwind(7)]
fn rect_outline_contains_its_border() {
    let (rect, point) = (any_rect(), any_v2());
    let (bl, tr) = (rect.bl(), rect.tr());
    let on_border = point.x == bl.x || point.x == tr.x || point.y == bl.y || point.y == tr.y;
    kani::assume(on_border && rect.contains_point(point));
    let outline = rect.to_path(SampleSettings::default());
    assert!(outline.contains_point(point));
}
