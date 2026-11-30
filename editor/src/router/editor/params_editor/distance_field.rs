use dioxus::prelude::*;
use plottery_runtime::{
    distance_unit::DistanceUnit, project_param_value::ProjectParamValue, Distance,
};

use crate::router::editor::params_editor::{
    params_editor::LeafProps,
    widgets::{
        dropdown::Dropdown, format_number, number_input::NumberInput, slider_input::SliderInput,
    },
};

/// A number, or a slider with `#[range]`, in the chosen unit; the value stays in cm.
#[component]
pub fn DistanceField(props: LeafProps) -> Element {
    let leaf = props.use_handle();
    let (cm, unit, bounds) = match props.param.value {
        ProjectParamValue::Distance { cm, unit } => (cm, unit, None),
        ProjectParamValue::DistanceRanged { cm, unit, min, max } => (cm, unit, Some((min, max))),
        _ => return rsx! { p { "unexpected value type" } },
    };
    let shown = |cm: f32| unit.from_distance(Distance::from_cm(cm));
    let commit = move |value: f32| {
        let new_cm = unit.to_distance(value).cm();
        let new_cm = bounds.map_or(new_cm, |(min, max)| new_cm.clamp(min, max));
        leaf.edit(|param| set_cm(param, new_cm));
    };
    // value while the slider is dragged, so the label follows before the commit
    let mut live = use_signal(|| None::<f32>);
    let unit_index = DistanceUnit::ALL.iter().position(|u| *u == unit);

    rsx! {
        div { class: "DistanceField",
            div { class: "distance-value",
                div { class: "reset-target", ondoubleclick: move |_| leaf.reset(),
                    if let Some((min, max)) = bounds {
                        SliderInput {
                            value: shown(cm),
                            min: shown(min),
                            max: shown(max),
                            label: "{format_number(live().unwrap_or(shown(cm)))}",
                            oninput: move |value: f32| live.set(Some(value)),
                            oncommit: move |value: f32| {
                                // a click that moved nothing doesn't rerun the project
                                if live.take().is_some() {
                                    commit(value);
                                }
                            },
                        }
                    } else {
                        NumberInput {
                            value: shown(cm),
                            placeholder: "value",
                            aria_label: props.param.formatted_name(),
                            oncommit: commit,
                        }
                    }
                }
            }
            div { class: "distance-unit",
                Dropdown {
                    options: DistanceUnit::ALL.iter().map(|u| u.short_name().to_string()).collect(),
                    selected: unit_index,
                    onselect: move |index: usize| leaf.edit(|param| {
                        if let ProjectParamValue::Distance { unit, .. }
                        | ProjectParamValue::DistanceRanged { unit, .. } = param
                        {
                            *unit = DistanceUnit::ALL[index];
                        }
                    }),
                }
            }
        }
    }
}

fn set_cm(param: &mut ProjectParamValue, value: f32) {
    if let ProjectParamValue::Distance { cm, .. } | ProjectParamValue::DistanceRanged { cm, .. } =
        param
    {
        *cm = value;
    }
}
