# Plottery Runtime

Part of [**Plottery**](https://github.com/TobiasGrothmann/plottery), a generative art engine for pen-plotters.

What a **Plottery** project compiles against besides [`plottery_lib`](https://crates.io/crates/plottery_lib): the parameter types, the `PlotteryParams` and `PlotteryEnum` derives and `run_project`, the entry point of the project's binary. Creating, building and running projects is [`plottery_project`](https://crates.io/crates/plottery_project).

Complete example projects with rendered previews are in [`examples/`](https://github.com/TobiasGrothmann/plottery/tree/main/examples).

## Generate

`src/generate.rs` turns a `Params` struct into a `Layer`:

```rust
use plottery_lib::*;
use plottery_runtime::*;

#[derive(PlotteryParams)]
pub struct Params {
    pub paper: Paper,
}

pub fn generate(params: Params) -> Layer {
    let frame = params.paper.frame();
    let mut l = Layer::new();
    l.push(frame.outer_rect());
    l.with_name("root").optimize_recursive()
}
```

`src/main.rs` hands it to `run_project`, which the editor and CLI call. Run directly, `cargo run svg` opens the result as `.svg` and `cargo run -- --help` lists the other commands.

```rust,ignore
fn main() -> Result<(), Box<dyn std::error::Error>> {
    plottery_runtime::run_project(generate)
}
```

## Parameters

Every field of `Params` shows up in the editor:

```rust
use plottery_lib::*;
use plottery_runtime::*;

#[derive(PlotteryEnum)]
pub enum Style {
    #[default]
    Circles,
    Squares,
}

#[derive(PlotteryParams)]
pub struct Params {
    paper: Paper,
    style: Style,

    #[section("Points")]
    num_points: i32,
    /// distance between neighboring points in cm
    #[value(2.0)]
    #[range(0.5, 10.0)]
    points_distance: f32,
}
```

- `#[value(..)]` sets the default.
- `#[range(min, max)]` turns a number into a slider and bounds a `Range`, a `Percent` (given in percent) an `Angle` (given as angles, e.g. `#[range(Angle::from_degrees(-45.0), Angle::from_degrees(45.0))]`) or a `Distance` (given as distances, e.g. `#[range(Distance::from_mm(1.0), Distance::from_cm(5.0))]`), also inside an `Option`.
- `#[section("Name")]` starts a collapsible section. It holds this field and all following ones until the next `#[section]`. The struct stays flat.
- `#[no_pick]` removes the buttons that pick a `V2` or the corners of a `Rect` on the drawing, for a `V2` that isn't a position, like a size or a scale.
- `///` doc comments are shown as tooltips on the param labels.
- Field names show lowercase with spaces (`circle_size` → "circle size"). Enum variants split CamelCase (`SomeVariant` → "some variant").

Field types and their widgets:

| Field type | Editor widget |
|---|---|
| `f32`, `i32` | number box; slider with `#[range]` |
| `bool` | switch |
| `String` | multi-line text box |
| `Paper` | DIN A/B or custom size, orientation, margin in cm or as a fraction |
| `Range<f32>`, `Range<i32>` | min and max boxes, clamped to `#[range]` |
| `Angle` | dial to drag (shift snaps to 15°, alt slows it down) and a number with a deg/rot/rad unit switch, clamped to `#[range]` |
| `Distance` | number with a mm/cm/m unit dropdown, slider with `#[range]`; `cm()` gives the value in cm whatever unit is shown |
| `Percent` | slider from 0 % to 100 %, or over its `#[range]`; `fraction()` gives 0..1 |
| `V2`, `V2i` | x and y boxes; a `V2` can also be picked by clicking the drawing, unless `#[no_pick]` |
| `Rect` | x and y of the bottom left and top right corner, each also picked by clicking the drawing; defaults to a 10 cm square at the origin |
| `Seed` | number, dice button, recent seeds |
| `Easing` | power, bias or s-curve, slider, curve preview |
| `Ramp` | its own section: from, to and an easing between them; `#[range]` turns from and to into sliders; `at(t)` and `steps(n)` give the values |
| `ColorRgb` | color picker and hex code |
| `NoiseSettings` | its own section: perlin/simplex/worley, frequency, octaves |
| `BundledFont` | picker for the bundled single-line fonts, with previews |
| `SystemFont` | picker for the fonts installed on this machine and their styles; `load()` gives the `Font` |
| `ImagePath`, `SvgPath` | file picker; copies the file into `resources/` or links the original |
| `Curve2DNorm` | curve editor on 0..1, double-click adds or removes points |
| `Curve2D` | same curve plus the x and y range it maps to |
| enum deriving `PlotteryEnum` (`#[default]` on one variant) | buttons up to four variants, dropdown beyond |
| the same enum with fields on its variants | the selector, below it the fields of the selected variant |
| struct deriving `PlotteryParams` | its own collapsible section |
| `Option<T>` | switch beside the widget, or in the section header for a struct; off hides it |
| `Vec<T>` | list with add/remove; new items start at `T`'s default (a struct's `#[value]`s) |

`Option<Option<T>>`, `Vec<Option<T>>` and `Vec<Vec<T>>` don't compile. `Option<Vec<T>>` works.

A double-click on a param's name sets it back to its default, the `#[value]` or the type's own. Sliders and the angle dial also reset on a double-click on the widget.

### Enums with fields

A mode that needs its own params carries them in its variant. The editor shows only the fields of the selected variant, and every variant remembers its values while another one is selected.

```rust
use plottery_runtime::*;

#[derive(PlotteryParams)]
pub struct ScatterParams {
    #[value(100)]
    count: i32,
}

#[derive(PlotteryEnum)]
pub enum Pattern {
    #[default]
    Grid {
        #[value(4)]
        #[range(1, 20)]
        cols: i32,
        /// distance between the rows in cm
        #[value(1.0)]
        row_distance: f32,
    },
    Scatter(ScatterParams),
    Blank,
}

fn describe(pattern: &Pattern) -> String {
    match pattern {
        Pattern::Grid { cols, row_distance } => format!("{cols} columns, {row_distance} cm apart"),
        Pattern::Scatter(scatter) => format!("{} points", scatter.count),
        Pattern::Blank => "nothing".to_string(),
    }
}
```

Named fields take the same attributes as the fields of a `PlotteryParams` struct. A tuple variant holds exactly one `PlotteryParams` struct. On the command line the variant is `--set pattern=Scatter` and a field of the selected variant `--set pattern.count=50`.
