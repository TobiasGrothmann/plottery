use super::*;

fn any_inheritable<T: Clone>(value: T) -> Inheritable<T> {
    if kani::any() {
        Inheritable::Specified(value)
    } else {
        Inheritable::Inherit
    }
}

fn any_color() -> ColorRgb {
    ColorRgb::new(kani::any(), kani::any(), kani::any())
}

fn same_color(a: ColorRgb, b: ColorRgb) -> bool {
    a.r.to_bits() == b.r.to_bits()
        && a.g.to_bits() == b.g.to_bits()
        && a.b.to_bits() == b.b.to_bits()
}

/// Under fully specified props, every child's props are fully specified: the `unwrap`s of the SVG export can't panic below its default root.
/// A child's specified value wins, the rest comes from the parent.
#[kani::proof]
fn specified_props_stay_specified() {
    let (parent_color, parent_pen): (ColorRgb, f32) = (any_color(), kani::any());
    let parent = LayerPropsInheritable {
        color: Inheritable::Specified(parent_color),
        pen_width: Inheritable::Specified(parent_pen),
    };
    let (child_color, child_pen): (ColorRgb, f32) = (any_color(), kani::any());
    let child_props = LayerPropsInheritable {
        color: any_inheritable(child_color),
        pen_width: any_inheritable(child_pen),
    };
    let child = any_inheritable(child_props.clone());

    let props = parent.overwrite_with(&child);
    let from_child = matches!(child, Inheritable::Specified(_));
    let color_wins = from_child && matches!(child_props.color, Inheritable::Specified(_));
    let pen_wins = from_child && matches!(child_props.pen_width, Inheritable::Specified(_));
    let expected_color = if color_wins {
        child_color
    } else {
        parent_color
    };
    let expected_pen = if pen_wins { child_pen } else { parent_pen };
    assert!(same_color(props.color.unwrap(), expected_color));
    assert!(props.pen_width.unwrap().to_bits() == expected_pen.to_bits());
}
