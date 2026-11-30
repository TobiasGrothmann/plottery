# {{project-name}} – Plottery Project

A generative artwork for pen plotters. `generate(params: Params) -> Layer` returns the drawing.

## How the user works with this project

The user mostly works in the Plottery editor, not in the code:

- The project browser shows all projects as tiles with their latest drawing.
- An open project shows the drawing, a Parameters panel, a Layers panel and a Console.
- The Parameters panel has one widget per `Params` field: sliders, switches, dropdowns, curve editors,
  file pickers. `#[section]`s and nested structs fold, `///` comments show as tooltips. A `V2` can also
  be set by clicking the drawing.
- Every param change re-runs `generate`, so keep it fast.
- With Hot reload on, saving a file in `src/` rebuilds and redraws. The Run button does it once.
- The Layers panel shows the layer tree: one row per sublayer with its name from `with_name`, its
  shape count and its pen. The user hides layers there or shows a single one, and the editor
  remembers that across runs by layer name.
- The Console shows build output and anything the project prints with `println!` or `eprintln!`.
- From the editor the user sends the visible layers to the pen plotter.

So `Params` are the user's controls. Whatever they would want to tune while looking at the drawing
should be a param with a fitting widget, range and tooltip, not a constant they have to ask you to change.

The plotter ignores color and pen width; they only affect the preview and svg. For several pens, put
each pen into its own named sublayer. The user plots them one after another by hiding the others.
See [Layers](#layers).

## Layout

- `{{project-name}}/src/generate.rs`: `Params` and `generate`. Start here.
- `{{project-name}}/Cargo.toml`: depends on `plottery_lib` (geometry) and `plottery_runtime` (params, runner).
- `{{project-name}}.plottery`: project config. The `plottery` CLI finds it from any folder inside the project.
- `resources/images/`, `resources/svgs/`: files the user picked for `ImagePath` and `SvgPath` params,
  copied in by the editor. The params hold paths relative to the project root.
- `resources/latest_editor.*`: the user's param values (`.plotp`), plot settings (`.plots`) and the
  layer of the last run (`.plotl`). Binary, don't edit them by hand.
- `variations/`: the results of `plottery roll`, one `.plotp`, `.plotl` and `.png` per roll. Not
  committed, it ignores itself.
- The project root is its own git repository. Commit there, not in Plottery. Everything else in the
  folder is committed, `Cargo.lock` and `resources/` included. Previews and builds are not in the
  folder, they live in the editor's cache.

## Build and render with the `plottery` CLI

Run it anywhere inside the project, it finds `{{project-name}}.plottery` upwards (or pass `-p <path>`):

```sh
plottery build                                    # compile, shows warnings
plottery params                                   # the user's param values
plottery render /tmp/{{project-name}}.png         # render to look at, prints stats
plottery render /tmp/a.png /tmp/a.svg --set size=12 --set glow.radius=2   # try other values
plottery set size=12 glow.radius=2                # change the user's values, like the editor
plottery run                                      # like the editor's Run button
plottery animate /tmp/a.mp4 --every 5             # video of how the drawing comes about, see `snapshot`
plottery roll seed size -n 24 --open              # 24 random variations, shown in the editor as they finish
plottery pick 7                                   # make roll 7 the user's values and the editor's drawing
plottery roll size spread --similar 20            # variations near the user's values
plottery roll size mirror --permute 5             # every combination of 5 sizes and mirror on/off
```

`plottery --help` lists all commands. If `plottery` is missing or lacks a command, install the version
matching `plottery_runtime`: `cargo install plottery_cli`, or `cargo install --path <checkout>/cli`.

The CLI works like the editor. It builds in release mode into the target directory the editor shares,
and runs with the user's param values, so a render shows what the user sees.

- `plottery params` prints one line per param: `name: type = value   (range or variants, default)   doc`.
  Each name and value is valid for `--set NAME=VALUE`; nested fields are `glow.radius`, list items
  `points.0`, fields of an enum's selected variant `pattern.cols` (select it first: `pattern=Grid`). Angles are `45deg`, distances `5mm`, `1.2cm` or `0.5m`, vectors `1.5,2`, ranges `2..5`, colors `#rrggbb`, paper `A3 landscape`,
  options `on`/`off`. File paths are relative to the project root.
- `--set` and `--defaults` (the code's `#[value]`s) apply to that one command and never change the
  user's saved values. Use `params --set ...` to check an override before rendering.
- `plottery set NAME=VALUE...` changes the user's saved values and prints the changed lines. Use it only
  when the user asks for new values, not to try things out. An open editor with hot reload on picks
  them up and reruns. `set --reset` resets all params to the code's `#[value]`s.
- `render` writes `.png` (white, `--size` px on the long side, default 1600) and `.svg` files and prints
  shape count, draw and travel length, and the bounds against the paper frame.
- `plottery run` and `render --update-editor` write the result into `resources/` for the editor.
  Don't use them to try things out: they replace what the user sees.
- `animate` writes an `.mp4` or `.gif` with one frame per `snapshot` call of the project (`--every N`
  keeps every N-th) and the finished drawing as the last frame. Takes `--set`, `--defaults` and `--size`
  like `render`, plus `--fps` and `--hold`. Needs ffmpeg and a `Paper` param. To check single frames,
  take stills out of the video with ffmpeg.
- `roll PARAM... -n N` gives the named params N uniform random values: within their `#[range]`, seeds
  100 to 999, angles within their `#[range]` or over the full turn, bools, enums and options among their choices. Other params
  fail with the list of rollable ones. Roll 0 is the start params (the user's values, or `--set` and
  `--defaults` like `render`). It prints one line per roll with its values and png. The results replace
  the last ones in `variations/`; the user's values don't change. The first failed run ends the roll.
  `--open` shows them in the editor while they come in. Use it when the user asks for variations.
  `--similar PERCENT` rolls near the start instead: numbers move at most PERCENT of their range,
  everything else stays. For variations of roll N, `pick N` first.
  `--permute SAMPLES` rolls a grid instead of `-n` random values: SAMPLES evenly spaced values per
  number from one end of its range to the other, every choice of bools, enums and options, SAMPLES
  seeds from the start seed on. Every combination is one roll. `--keep PERCENT` rolls only that share of
  them, always the same ones. There is no limit on the count, it grows fast: keep SAMPLES and the
  number of params small.
- `pick N` makes roll N the user's values and its drawing the editor's, like `set` plus `run`. Only when the user picks.
- Compiler errors show paths relative to `{{project-name}}/`, e.g. `src/generate.rs` is
  `{{project-name}}/src/generate.rs`.

Cargo in `{{project-name}}/` behaves differently:

- It builds into a separate `{{project-name}}/target/` and compiles every dependency again.
- `cargo run -- svg <path>` renders the `#[value]` defaults and ignores the user's param values.

Use cargo only for what the CLI doesn't do, such as `cargo add` or `cargo clippy`.

**Done** means `plottery build` shows no warnings, you looked at a rendered png, and the bounds in
the stats are where you meant the drawing to be.

## Plottery source

Read the source instead of guessing APIs. `{{project-name}}/Cargo.toml` shows where it is:

- `path = ".../lib"`: a local Plottery checkout with `lib/`, `runtime/` and `runtime/runtime_macros/`.
- a version: `~/.cargo/registry/src/*/plottery_lib-<version>/`, same for `plottery_runtime` and `plottery_runtime_macros`.
- online: https://docs.rs/plottery_lib, https://docs.rs/plottery_runtime, https://github.com/TobiasGrothmann/plottery

## What Plottery already has

Check here before writing your own helper. Paths are in `plottery_lib/src/`; the docs there explain usage.

| Need | Where |
|------|-------|
| `Circle`, `Rect`, `Path`, arcs, rounded corners, the `Shape` enum | `shapes/` |
| hatched fills: spiral, criss-cross, towards the center | `filled_*` on `Rect` and `Circle` |
| fill closed shapes with border-following zigzags, holes included: `.hatch(&Hatch)` on shapes and layers | `effects/hatch.rs` |
| smooth curves: Bézier, Hobby splines through points, a spline builder | `shapes/spline/` |
| intersection and containment tests | `intersects_*` and `contains_*` in `shapes/`, `geometry/line.rs` |
| per shape: clip by a mask, resample, dash, distort, reduce points | `traits/plottable.rs`, implemented by every shape |
| per layer: map, filter, distort, dash, combine shapes, reduce points, optimize, flatten, color, pen width | `composition/layer.rs` |
| out-of-focus look: scatter strokes into fuzzy fragments and dots, `.blur(&Blur)` on shapes and layers | `effects/blur.rs` |
| loading an svg as a `Layer` | `Layer::new_from_svg` in `composition/layer_svg.rs` |
| translate, rotate, scale, mirror, fit into a rect, bounding box, closest point | `traits/` |
| `V2`, `V2i`, `Line`, `TransformMatrix`; `.sum()` and `.average()` over points | `geometry/` |
| fast neighbor queries over many points: all within a radius, nearest; instead of comparing all pairs | `SpatialGrid` in `geometry/spatial_grid.rs` |
| `Paper` (DIN A/B, custom, landscape, margin), `Frame` | `composition/paper.rs`, `composition/frame.rs` |
| grids, hex grids, colors and color names | `composition/` |
| `Angle` with constants like `golden_angle`, `Range`, `Ramp`, easing | `maths/` |
| float helpers: `lerp`, `linlin`, `sin01`, `cos01`, `clamp01`; evenly spaced steps `fractions`, `linspace` | `maths/float.rs` |
| perlin, simplex and worley noise, per cm or across a length | `maths/noise.rs` |
| random helpers and seeding | `maths/random.rs`, `maths/global_rng.rs` |
| evenly spaced random points (blue noise), uniform or following a density function | `PoissonDisk` in `generate/poisson_disk.rs` |
| Voronoi diagrams with relaxation | `generate/voronoi.rs` |
| contour lines of a 2D function (marching squares) | `generate/func_2d/` |
| a video of how the drawing comes about: `snapshot` in the loop that builds it, then `plottery animate` | `composition/snapshot.rs` |
| images as brightness or darkness fields, histograms, equalizing | `sampling/` |
| text layout, bundled and system fonts | `text/`; the bundled list is `BundledFont` in `plottery_fonts` |

## Parameters

Expose what an artist wants to tweak while watching the result. Keep derived values and implementation
constants in code. Where to find out what is possible, all in `plottery_runtime`:

- **Field types, attributes and the widget each gets:** the Parameters section of `README.md`.
- **Field types:** `src/project_params/param_field.rs`. Every `impl ParamField for T` is a usable field
  type. Types with `impl RangedParamField` also accept `#[range(min, max)]`.
- **Attributes:** the docs on `PlotteryParams` and `PlotteryEnum` in `plottery_runtime_macros/src/lib.rs`.
- **Using a value:** each type's own docs and methods. Project-only types like `Seed`, `Percent`, `Distance`, the
  curves and the image and svg paths live in `src/project_params/`, the rest in `plottery_lib`.
- **Example:** `cargo_project_template/src/generate.rs` in `plottery_project`, the code every new project starts from.

Choosing well:

- Use the most specific type: `Angle` instead of an `f32` in radians, `Distance` instead of an `f32`
  in cm for a length the user sets (pen width, margin, spacing), `Percent` instead of an `f32`
  from 0 to 1 for a share or probability, `Range` for a random min/max, `Ramp` for a value that goes
  from one number to another across the drawing, `V2` for a position, `Rect`
  for a region (`Option<Rect>` when the default is the whole frame), `Seed` for randomness,
  `BundledFont` for a font, a `PlotteryEnum` for modes. `SystemFont` picks an installed outline font
  instead.
- Give numbers a `#[range]` of values that give sensible results. Without one the user gets a bare
  number box instead of a slider.
- A feature that can be switched off is an `Option`, not a `bool` next to the params it gates.
  `Option<GlowParams>` gets a switch in its section header and hides the fields while off.
  `Option<Easing>` gets a switch beside its widget. In code: `if let Some(glow) = &params.glow`.
- When an `Option` that's off by default is switched on, it starts from the inner type's default. For
  a struct that's its `#[value]`s. For a bare number it's 0, clamped into its `#[range]`. Wrap the
  value in a struct, or give it `#[value(Some(..))]`.
- Params that belong together go into a nested `#[derive(PlotteryParams)]` struct: one section, one
  argument for a helper, reusable (one struct per pen). Group flat fields with `#[section("..")]`,
  not `// ---`.
- Modes are a `PlotteryEnum`. When the modes share their params, use unit variants and keep the
  params as fields beside it. When a mode needs params of its own, they go into its variant, not
  beside the enum: `Grid { cols: i32 }` with the usual field attributes, or `Grid(GridParams)` for a
  `PlotteryParams` struct. The editor shows only the selected variant's fields, and each variant
  keeps its values while another is selected. In code: `match &params.pattern { Pattern::Grid { cols } => .. }`.
  On/off is still an `Option`, not an enum with an `Off` variant.
- A list the user grows (arms, pens, layers) is `Vec<ItemParams>`. `#[range]` doesn't reach into a
  `Vec`, so even a list of numbers gets an item struct with a ranged field.
- Name fields the way the label should read: `circle_size` shows as "circle size". Describe every
  param with `///` and give its unit; it shows as a tooltip.

The user's values are kept across code changes while a field's name and type stay the same.
Changing `#[value]` doesn't touch a kept value, so the user won't see a new default. Renaming a field or
changing its type resets it to the default. Moving it to another section keeps it. Also:

- Adding, changing or removing `#[range]` keeps the value and clamps it into the new range.

- Wrapping a field in `Option` changes its type, so it resets.
- Inside a nested struct the rules apply per field, and an `Option` around it keeps its on/off state.
- An enum keeps its variant while that variant exists. The fields of its variants follow the rules
  per field, also in the variants that are not selected.
- A `Vec` keeps its items only while the item type is unchanged. One field added to its item struct
  resets the whole list.

## Layers

The Layers panel is where the user reads how the drawing is built, hides parts of it and plots pen by
pen. The layer tree you return is that panel, so build it for the user, not for the code:

- Every part the user would look at, hide or plot on its own is a sublayer named with `with_name`,
  after what it shows: `hills`, `sky hatching`, `title`, `frame`. An unnamed layer shows as "layer 3".
- With several pens, the pens are the top level: one sublayer per pen with `with_color` and
  `with_pen_width`, which its sublayers inherit, and the parts drawn with that pen below it.
- A layer holds either shapes or sublayers. Shapes pushed next to sublayers, also in the root, end up
  in a nameless "shapes" row.
- Names are unique among siblings and the same in every run. The editor finds hidden layers again by
  name, unnamed ones only by their position.
- A sublayer is a part of the drawing, not a step of the algorithm. Don't make one per shape, grid
  cell or iteration: each is a row in the panel. Shapes that repeat go into one layer.
- `flatten`, `optimize`, `push_layer_flat` and the `mask_*_flattened` methods give one layer without
  sublayers. Apply them to a single part and name the result. On the tree use `optimize_recursive`
  and the other `_recursive` methods, they keep sublayers and names.

## Conventions

- Units are centimeters. The origin is bottom-left and y points up; the svg export flips it.
- `Paper` defaults to A4 portrait with a 10% margin. `params.paper.frame()` has two rects:
  `outer_rect()` is the paper edge, where an optional cut line goes (a `draw_frame: bool` param);
  `inner_rect()` is the drawing area, and the margin between them is the only gap. Lay the drawing
  out for the inner rect, then `fit_inside_mut(frame.inner_rect(), Alignment::Center)` the finished
  layer to catch overhangs. Don't add padding or extra border params.
- The cut line, a paper-size border as a cut guide, generally goes first in the plot: push it as the
  first sublayer, named `frame`. Sublayers plot in the order they were pushed, and
  `optimize_recursive` only reorders the shapes inside each layer.
- Pen plotters only draw lines. Fills are hatching, and overlapping strokes are drawn twice.
- Plot time matters. Every pen lift costs time, many tiny segments are slow, and the pen slows at
  corners. Join paths with `combine_shapes_recursive`, thin them with `reduce_points_recursive`, and
  return the root layer through `optimize_recursive()` so paths are reordered for plotting.
- With a `Seed` param, call `params.seed.apply()` first. Then use Plottery's random helpers
  (`maths/random.rs`) and `Range::sample` instead of the `rand` crate, so results are reproducible.
  `NoiseSettings::noise()` and `noise_across()` also draw their seed from there, so create noise after applying the seed.
- A drawing that comes about over iterations (growth, a simulation, relaxation, strokes added one
  after another) calls `snapshot(|| layer)` once per iteration, with the whole picture at that moment.
  Add it without being asked: it costs nothing in normal runs, the closure only runs for
  `plottery animate`, which turns the snapshots into a video. The closure must not use the random
  helpers, or the drawing changes. Leave it out where nothing is built up in steps.
- For text, prefer single-line fonts (`Font::is_single_line`, `is_stroke`). Outline fonts draw both
  contours of every stroke. A `SystemFont` is an outline font of this machine: `load()` fails where
  it is not installed, so handle the error or fall back to a bundled font.
- Use idiomatic Rust: iterator chains, builders. `shape.rotate(a)` returns a copy, `shape.rotate_mut(a)` edits in place.
