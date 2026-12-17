use super::*;
use crate::kani_inputs::*;

/// The bounding box of a layer is the union of the boxes of its shapes, whatever their order.
/// Sublayers are left to tests: Kani does not get through the iterator that walks them.
#[kani::proof]
#[kani::unwind(5)]
fn bounding_box_is_the_union_of_the_shapes() {
    let (a, b) = (any_rect(), any_rect());
    let bounds = Layer::new_from([a, b]).bounding_box().unwrap();
    assert!(same_rect(bounds, a.union(&b)));
    assert!(same_rect(
        Layer::new_from([b, a]).bounding_box().unwrap(),
        bounds
    ));
    assert!(Layer::new().bounding_box().is_none());
}
