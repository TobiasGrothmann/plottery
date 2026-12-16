use super::*;

/// Finite coordinates up to 10 km, so sums and products stay finite.
const MAX_COORD: f32 = 1e6;

fn any_coord() -> f32 {
    let value: f32 = kani::any();
    kani::assume(value.abs() <= MAX_COORD);
    value
}

fn any_v2() -> V2 {
    V2::new(any_coord(), any_coord())
}

fn any_rect() -> Rect {
    Rect::new(any_v2(), any_v2())
}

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
